//! Shared host commands for Rusroid applications.
#![forbid(unsafe_code)]

mod output;

use rusroid::{App, Diagnostic, Screen};
use std::{env, io, path::Path, process::ExitCode};

pub const USAGE: &str = "Rusroid — offline Android builder
  rusroid preview             Try button events in the terminal
  rusroid model               Show the validated screen and state bindings
  rusroid unsigned            Write out/rusroid-unsigned.apk
  rusroid build               Write out/rusroid-demo.apk with a disposable identity
  rusroid build --unsigned    Same as unsigned
  rusroid build --demo        Same as build";

enum Command {
    Preview,
    Model,
    Unsigned,
    Demo,
}

fn execute(app: fn() -> Screen) -> Result<(), Diagnostic> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let usage = || {
        Diagnostic::new(
            "E001",
            "cli",
            "arguments",
            "unknown command, option or argument count",
            "Run rusroid --help for usage.",
        )
    };
    let args = args
        .iter()
        .map(|s| s.to_str().ok_or_else(usage))
        .collect::<Result<Vec<_>, _>>()?;
    let cmd = match args.as_slice() {
        [] | ["--help" | "-h" | "help"] => {
            println!("{USAGE}");
            return Ok(());
        }
        ["--version" | "-V"] => {
            println!("rusroid {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ["preview"] => Command::Preview,
        ["model"] => Command::Model,
        ["unsigned"] | ["build", "--unsigned"] => Command::Unsigned,
        ["build"] | ["build", "--demo"] => Command::Demo,
        _ => return Err(usage()),
    };

    let model = App::new(app()).validate()?;
    let (bytes, file, note) = match cmd {
        Command::Preview => {
            return model.preview(io::stdin().lock(), io::stdout().lock()).map_err(|_| {
                Diagnostic::new("E201", "preview", "terminal",
                    "could not read or write the preview",
                    "Use a UTF-8 terminal and check the input stream.")
            })
        }
        Command::Model => {
            print!("{}", model.dump());
            return Ok(())
        }
        Command::Unsigned => (
            model.unsigned_apk(),
            "out/rusroid-unsigned.apk",
            "Unsigned APKs cannot be installed.",
        ),
        Command::Demo => (
            model.demo_apk()?,
            "out/rusroid-demo.apk",
            "Temporary test signature. Each build changes identity. Use a disposable test device only.",
        ),
    };
    output::replace(Path::new(file), &bytes).map_err(|_| {
        Diagnostic::new(
            "E401",
            "write",
            "out",
            "could not save and verify the APK",
            "Check the output directory, available space and permissions.",
        )
    })?;
    println!("{} bytes -> {file}\n{note}", bytes.len());
    Ok(())
}

/// Run preview, model or packaging commands for a trusted application builder.
pub fn run(app: fn() -> Screen) -> ExitCode {
    match execute(app) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
