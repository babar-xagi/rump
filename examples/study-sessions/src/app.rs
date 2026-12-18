// Rust evaluates this screen definition at build time.
use rusroid::{Action::*, Screen};

pub fn app() -> Screen {
    Screen::new("dev.babar.rusroid", "Rusroid")
        .background(0x10243a)
        .text("FOCUS   /   01", 15, 0x72e1cc)
        .text("Study sessions", 30, 0xffffff)
        .counter(0)
        .button("Add session", Add(1))
        .button("Undo one", Add(-1))
        .button("Start over", Reset)
}
