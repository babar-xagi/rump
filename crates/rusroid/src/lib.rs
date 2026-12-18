//! Rusroid's experimental offline Android builder. All public APIs are experimental.
//! Start with a [Screen], then call [App::validate] to share one [Model] between
//! the terminal preview and the Android compiler.
//!
//! ```
//! use rusroid::{Action, App, Screen};
//! let model = App::new(Screen::new("dev.example.books", "Reading")
//!     .counter(10)
//!     .button("Five more", Action::Add(5)))
//!     .validate()?;
//! let bytes = model.unsigned_apk();
//! assert!(bytes.starts_with(b"PK"));
//! # Ok::<(), rusroid::Diagnostic>(())
//! ```
#![forbid(unsafe_code)]

mod binary;
mod dex;
mod hash;
mod manifest;
mod model;
mod package;
mod preview;
mod sign;

use binary::{pad, patch, put, u16le};
pub use model::{Action, App, Diagnostic, Model, Screen};

impl Model {
    /// Compile a deterministic, unsigned APK in memory.
    pub fn unsigned_apk(&self) -> Vec<u8> {
        package::unsigned(&manifest::build(self), &dex::build(self))
    }

    /// Compile with a fresh disposable identity. Never use this for distribution.
    pub fn demo_apk(&self) -> Result<Vec<u8>, Diagnostic> {
        package::demo(&manifest::build(self), &dex::build(self)).map_err(|_| {
            Diagnostic::new(
                "E301",
                "sign",
                "demo",
                "temporary signing failed",
                "Check /dev/urandom on Linux or WSL2, or build unsigned.",
            )
        })
    }
}

#[cfg(test)]
fn sample() -> Model {
    App::new(
        Screen::new("dev.example.test", "Sample")
            .counter(0)
            .button("Add", Action::Add(1)),
    )
    .validate()
    .unwrap()
}
