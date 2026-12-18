use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

// Each test owns a new directory, even when multiple cargo processes run together.
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("rusroid-test-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create test directory: {e}"),
            }
        }
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_rusroid"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
    fn fail(&self, args: &[&str], code: &str) {
        let out = self.run(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty());
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(message.starts_with(code), "{message}");
        assert!(!message.contains("private"));
        assert!(!message.contains("panicked"));
    }
    fn cargo(&self, dir: &str, args: &[&str]) -> Vec<u8> {
        let out = Command::new(env!("CARGO"))
            .current_dir(self.0.join(dir))
            .env("CARGO_HOME", self.0.join("empty-cache"))
            .env("CARGO_TARGET_DIR", self.0.join("target"))
            .args(["run", "--frozen", "--quiet", "--"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn cli_rejects_invalid_arguments_without_touching_outputs() {
    let temp = Temp::new();
    let apk = temp.0.join("out/rusroid-unsigned.apk");
    assert!(temp.run(&["unsigned"]).status.success());
    let saved = fs::read(&apk).unwrap();
    for args in [
        &["unknown"][..],
        &["--private"],
        &["new"],
        &["new", "--private"],
        &["new", "private", "extra"],
        &["new", "private", "--template", "unknown"],
        &["preview", "extra"],
        &["build", "--release"],
        &["unsigned", "extra"],
        &["model", "extra"],
    ] {
        temp.fail(args, "E001");
    }
    assert!(!temp.0.join("private").exists());
    fs::create_dir(temp.0.join("private")).unwrap();
    let file = temp.0.join("private/keep");
    fs::write(&file, b"original").unwrap();
    temp.fail(&["new", "private"], "E002");
    temp.fail(&["new", "private/keep"], "E002");
    assert_eq!(fs::read(file).unwrap(), b"original");
    assert_eq!(fs::read(&apk).unwrap(), saved);
    fs::write(&apk, b"stale").unwrap();
    assert!(temp.run(&["build", "--unsigned"]).status.success());
    assert_eq!(fs::read(apk).unwrap(), saved);
}

#[test]
fn failed_writes_preserve_existing_entries_and_clean_up() {
    let temp = Temp::new();
    let out = temp.0.join("out");
    fs::write(&out, b"keep").unwrap();
    temp.fail(&["unsigned"], "E401");
    assert_eq!(fs::read(&out).unwrap(), b"keep");
    fs::remove_file(&out).unwrap();
    let dest = out.join("rusroid-unsigned.apk");
    fs::create_dir_all(&dest).unwrap();
    fs::write(dest.join("keep"), b"keep").unwrap();
    temp.fail(&["unsigned"], "E401");
    assert_eq!(fs::read(dest.join("keep")).unwrap(), b"keep");
    assert_eq!(fs::read_dir(out).unwrap().count(), 1);
}

#[test]
fn two_clean_frozen_builds_match_and_a_consumer_can_change_independently() {
    let build = || {
        let temp = Temp::new();
        assert!(temp.run(&["new", "project"]).status.success());
        assert!(!temp.0.join("empty-cache").exists());
        temp.cargo("project", &["unsigned"]);
        temp
    };
    let a = build();
    let b = build();
    let bytes = |temp: &Temp| fs::read(temp.0.join("project/out/rusroid-unsigned.apk")).unwrap();
    assert_eq!(bytes(&a), bytes(&b));

    let src = a.0.join("project/src/app.rs");
    let edited = fs::read_to_string(&src)
        .unwrap()
        .replace("Add session", "Six more")
        .replace("Add(1)", "Add(6)");
    fs::write(src, edited).unwrap();
    a.cargo("project", &["unsigned"]);
    let changed = bytes(&a);
    assert_ne!(changed, bytes(&b));
    assert!(changed.windows(8).any(|s| s == b"Six more"));
    let dump = a.cargo("project", &["model"]);
    assert!(String::from_utf8_lossy(&dump).contains("Add(6)"));
    let result = Command::new(env!("CARGO_BIN_EXE_rusroid"))
        .current_dir(a.0.join("project"))
        .env("CARGO_HOME", a.0.join("empty-cache"))
        .env("CARGO_TARGET_DIR", a.0.join("target"))
        .arg("model")
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, dump);
    for name in ["rusroid", "rusroid-cli"] {
        let dir = format!("project/framework/{name}/src");
        for entry in fs::read_dir(a.0.join(&dir)).unwrap() {
            let path = entry.unwrap().path();
            let peer = b.0.join(&dir).join(path.file_name().unwrap());
            assert_eq!(fs::read(path).unwrap(), fs::read(peer).unwrap());
        }
    }
}

#[test]
fn templates_are_isolated_applications() {
    let temp = Temp::new();
    for name in ["hello", "study-sessions", "reading", "urdu"] {
        assert!(temp
            .run(&["new", name, "--template", name])
            .status
            .success());
        let project = temp.0.join(name);
        let app = fs::read_to_string(project.join("src/app.rs")).unwrap();
        assert!(app.contains(&format!("dev.rusroid.app_{}", name.replace('-', "_"))));
        assert!(project.join("framework/rusroid/src/lib.rs").is_file());
        assert!(project.join("README.md").is_file());
        assert!(!project.join("src/dex.rs").exists());
    }
}

#[test]
fn invalid_project_marker_never_builds_the_sample() {
    let temp = Temp::new();
    fs::write(temp.0.join(".rusroid-project"), "99").unwrap();
    temp.fail(&["build"], "E005");
    assert!(!temp.0.join("out").exists());
}
