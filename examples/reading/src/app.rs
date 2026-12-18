use rusroid::{Action, Screen};

pub fn app() -> Screen {
    Screen::new("dev.example.reading", "Reading")
        .text("Pages read", 28, 0xffffff)
        .named_counter("pages", 10)
        .button_for("Five more", "pages", Action::Add(5))
        .button_for("Back to ten", "pages", Action::Reset)
}
