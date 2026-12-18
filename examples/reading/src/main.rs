#![forbid(unsafe_code)]
mod app;

fn main() -> std::process::ExitCode {
    rusroid_cli::run(app::app)
}
