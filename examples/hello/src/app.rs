use rusroid::Screen;

pub fn app() -> Screen {
    Screen::new("dev.example.hello", "Hello")
        .background(0x14213d)
        .text("Hello from Rust", 32, 0xffffff)
        .text("My first Rusroid screen", 18, 0xfca311)
}
