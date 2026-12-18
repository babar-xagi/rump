use rusroid::{Action, Screen};

pub fn app() -> Screen {
    Screen::new("dev.example.urdu", "مطالعہ")
        .background(0x10342f)
        .text("📚 آج کتنے صفحات پڑھے؟", 24, 0xffffff)
        .named_counter("pages", 0)
        .button_for("ایک صفحہ مزید", "pages", Action::Add(1))
        .button_for("دوبارہ شروع کریں", "pages", Action::Reset)
}
