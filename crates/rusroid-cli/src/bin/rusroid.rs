#![forbid(unsafe_code)]
use rusroid::Diagnostic;
use std::{env, fs, io, path::Path, process::ExitCode};

#[path = "../../../../examples/study-sessions/src/app.rs"]
mod sample;

const NEW_USAGE: &str = "  rusroid new DIRECTORY [--template study-sessions|hello|reading|urdu]";

fn project_id(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let slug: String = name
        .chars()
        .take(80)
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    format!("dev.rusroid.app_{slug}")
}

fn new_project(path: &Path, template: &str) -> Result<(), Diagnostic> {
    macro_rules! example {
        ($name:literal) => {
            include_str!(concat!("../../../../examples/", $name, "/src/app.rs"))
        };
    }
    let (source, original_id) = match template {
        "study-sessions" => (example!("study-sessions"), "dev.babar.rusroid"),
        "reading" => (example!("reading"), "dev.example.reading"),
        "hello" => (example!("hello"), "dev.example.hello"),
        "urdu" => (example!("urdu"), "dev.example.urdu"),
        _ => return Err(usage()),
    };
    let source = source.replacen(original_id, &project_id(path), 1);
    fs::create_dir(path).map_err(|err| {
        if err.kind() == io::ErrorKind::AlreadyExists {
            Diagnostic::new(
                "E002",
                "new",
                "destination",
                "destination already exists",
                "Choose a new directory. Existing files have been preserved.",
            )
        } else {
            Diagnostic::new(
                "E003",
                "new",
                "destination",
                "cannot create project",
                "Choose a writable parent directory that already exists.",
            )
        }
    })?;
    let write_error = |_| {
        Diagnostic::new(
            "E004",
            "new",
            "destination",
            "project creation was interrupted",
            "Check free space and permissions before retrying in a new directory.",
        )
    };
    fs::create_dir(path.join("src")).map_err(write_error)?;
    fs::write(path.join("src/app.rs"), source).map_err(write_error)?;
    // Embed only the library targets. A generated app never needs the checkout
    // or the generator binary to build from an empty Cargo cache.
    macro_rules! copy {
        ($from:literal, $to:literal, $($file:literal),+ $(,)?) => {
            $(fs::write(path.join(concat!($to,$file)),
                include_bytes!(concat!($from,$file))).map_err(write_error)?;)+
        };
    }
    copy!(
        "../../../../templates/app/",
        "",
        "Cargo.toml",
        "Cargo.lock",
        ".gitignore",
        ".rusroid-project",
        "README.md",
        "src/main.rs"
    );
    for name in ["rusroid", "rusroid-cli"] {
        fs::create_dir_all(path.join("framework").join(name).join("src")).map_err(write_error)?;
    }
    copy!(
        "../../../rusroid/",
        "framework/rusroid/",
        "Cargo.toml",
        "src/lib.rs",
        "src/model.rs",
        "src/preview.rs",
        "src/binary.rs",
        "src/dex.rs",
        "src/hash.rs",
        "src/manifest.rs",
        "src/package.rs",
        "src/sign.rs"
    );
    // The project ships the runner library only. Exclude the generator's bin target.
    let manifest = include_str!("../../Cargo.toml")
        .split("[[bin]]")
        .next()
        .unwrap_or_default();
    fs::write(path.join("framework/rusroid-cli/Cargo.toml"), manifest).map_err(write_error)?;
    copy!(
        "../../",
        "framework/rusroid-cli/",
        "src/lib.rs",
        "src/output.rs"
    );
    println!("Created a Rusroid app. Edit src/app.rs, then run cargo run --frozen -- preview in the new directory.");
    Ok(())
}

fn usage() -> Diagnostic {
    Diagnostic::new(
        "E001",
        "cli",
        "arguments",
        "invalid project name or template",
        NEW_USAGE,
    )
}

// Only run an app from its own root. The marker keeps unrelated Cargo projects
// from being executed by a command intended for a generated Rusroid project.
fn run_project(args: &[&str]) -> Result<ExitCode, Diagnostic> {
    let format = fs::read_to_string(".rusroid-project").unwrap_or_default();
    if format.trim() != "1"
        || !Path::new("Cargo.toml").is_file()
        || !Path::new("src/app.rs").is_file()
    {
        return Err(Diagnostic::new(
            "E005",
            "cli",
            "project",
            "unsupported or incomplete project",
            "Run inside a generated Rusroid project with format 1, Cargo.toml and src/app.rs.",
        ));
    }
    eprintln!("Running the local Rusroid app in the current directory.");
    let status = std::process::Command::new("cargo")
        .args(["run", "--quiet", "--frozen", "--"])
        .args(args)
        .status()
        .map_err(|_| {
            Diagnostic::new(
                "E006",
                "cli",
                "cargo",
                "could not start Cargo",
                "Check that Cargo is installed and available on PATH.",
            )
        })?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let args = args
        .iter()
        .map(|arg| arg.to_str().unwrap_or(""))
        .collect::<Vec<_>>();
    let result = match args.as_slice() {
        [] | ["--help" | "-h" | "help"] => {
            println!("{}\n{NEW_USAGE}", rusroid_cli::USAGE);
            return ExitCode::SUCCESS;
        }
        ["new", name] | ["new", name, "--template", _]
            if !name.trim().is_empty() && !name.starts_with('-') =>
        {
            new_project(
                Path::new(name),
                args.get(3).copied().unwrap_or("study-sessions"),
            )
        }
        ["new", ..] => Err(usage()),
        ["preview" | "model" | "unsigned" | "build"] | ["build", "--demo" | "--unsigned"]
            if Path::new(".rusroid-project").exists() =>
        {
            return run_project(&args).unwrap_or_else(|error| {
                eprintln!("{error}");
                ExitCode::FAILURE
            });
        }
        _ => return rusroid_cli::run(sample::app),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
