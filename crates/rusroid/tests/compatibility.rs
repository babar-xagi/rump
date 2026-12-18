use rusroid::{Action, App, Model, Screen};

#[path = "../../../fixtures/0.1/counter.rs"]
mod original;

fn compile(s: Screen) -> Model {
    App::new(s).validate().unwrap()
}
fn preview(model: &Model, input: &str) -> String {
    let mut output = Vec::new();
    model.preview(input.as_bytes(), &mut output).unwrap();
    String::from_utf8(output).unwrap()
}
fn trace(model: &Model, input: &str) -> Vec<i32> {
    preview(model, input)
        .lines()
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

#[test]
fn original_counter_preserves_bytes_and_behavior() {
    let model = compile(original::app());
    assert_eq!(
        model.unsigned_apk(),
        include_bytes!("../../../fixtures/0.1/original-unsigned.apk").as_slice()
    );
    assert_eq!(
        trace(&model, "1\n1\n2\n3\n2\n0\n99\nq\n"),
        [0, 1, 2, 1, 0, -1, -1, -1]
    );
    assert_eq!(
        trace(&model, &"1\n".repeat(20)),
        (0..=20).collect::<Vec<_>>()
    );
    assert_eq!(model.dump(), compile(original::app()).dump());
}

#[test]
fn text_only() {
    let model = compile(Screen::new("dev.example.text", "Hello").text("Welcome", 16, 0xffffff));
    assert_eq!(
        preview(&model, "q\n"),
        "Welcome\nEnter button number or q\n"
    );
    assert_eq!(model.unsigned_apk().len(), 3432);
}

#[test]
fn long_unicode() {
    let title = format!("{}😀", "ا".repeat(248));
    assert_eq!(title.len(), 500);
    let model = compile(
        Screen::new("dev.example.unicode", &title)
            .text(&title, 16, 0)
            .counter(5)
            .button("واپس 😀", Action::Reset),
    );
    assert_eq!(trace(&model, "1\nq\n"), [5, 5]);
    let bytes = model.unsigned_apk();
    assert_eq!(bytes, model.unsigned_apk());
    assert_eq!(bytes.len(), 4604);
}

#[test]
fn named_forward_reference_wrapping_and_reset() {
    let model = compile(
        Screen::new("dev.test.app", "Test")
            .button_for("More", "pages", Action::Add(1))
            .named_counter("pages", i32::MAX)
            .button_for("Reset", "pages", Action::Reset),
    );
    assert_eq!(trace(&model, "1\n2\nq\n"), [i32::MAX, i32::MIN, i32::MAX]);
    assert_eq!(model.dump(), "Home Column bg=10243a\nstate pages: i32 = 2147483647\n  Home.items[0] Button #1 Add(1) -> pages\n  Home.items[1] Counter pages\n  Home.items[2] Button #2 Reset -> pages\n");
    let legacy = compile(
        Screen::new("dev.test.app", "Test")
            .button("More", Action::Add(1))
            .counter(i32::MAX)
            .button("Reset", Action::Reset),
    );
    assert_eq!(legacy.unsigned_apk(), model.unsigned_apk());
}

fn invalid(s: Screen, code: &str) {
    let Err(error) = App::new(s).validate() else {
        panic!("expected {code}")
    };
    assert_eq!(error.code, code);
    assert!(!error.suggestion.is_empty());
}

#[test]
fn widget_boundaries() {
    let screen = || Screen::new("dev.test.app", "Test");
    let many = |n| {
        (0..n).fold(screen().counter(1), |s, i| {
            s.button(&i.to_string(), Action::Add(i))
        })
    };
    invalid(screen(), "E104");
    assert!(!compile(many(47)).unsigned_apk().is_empty());
    invalid(many(48), "E104");
    invalid(screen().text("x", 0, 0), "E108");
    invalid(screen().text("x", 1, 0x1000000), "E108");
    invalid(screen().background(0x1000000).counter(1), "E103");
    invalid(screen().counter(1).counter(2), "E106");
    invalid(screen().named_counter("a", 1).named_counter("b", 2), "E107");
    invalid(screen().named_counter("1", 1), "E105");
    invalid(screen().button("x", Action::Reset), "E102");
    for label in [
        "   ",
        "x\0y",
        &"😀".repeat(126),
        &format!("{}x", "ا".repeat(250)),
    ] {
        invalid(screen().text(label, 12, 0), "E109");
        invalid(screen().counter(0).button(label, Action::Reset), "E109");
        invalid(Screen::new("dev.example.app", label).counter(0), "E109");
    }
}

#[test]
fn package_boundaries() {
    for package in [
        "",
        "nodot",
        ".app",
        "dev..app",
        "dev.1app",
        "dev.ایپ",
        "a.b!",
        &format!("a.{}", "b".repeat(159)),
    ] {
        invalid(Screen::new(package, "Test").counter(0), "E101");
    }
    compile(Screen::new(&format!("a.{}", "b".repeat(158)), "Test").counter(0));
}

#[test]
fn diagnostics_locate_errors_without_echoing_user_content() {
    let app = App::new(
        Screen::new("dev.test.secret", "Private title")
            .counter(0)
            .button_for("Private label", "sensitive_key", Action::Reset),
    );
    let Err(error) = app.validate() else {
        panic!("expected an unresolved key")
    };
    assert_eq!(error.location, "Home.items[1]");
    assert_eq!(error.stage, "resolve");
    for s in ["dev.test.secret", "Private", "sensitive_key"] {
        assert!(!error.to_string().contains(s));
    }
}
