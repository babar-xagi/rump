# Rusroid

Build a small Android app in Rust on Linux or WSL2. Rusroid compiles a screen description into Android bytecode and packages it as an APK offline. The phone uses Android's own Views. The build needs Rust, Cargo and a host linker. It uses zero third-party crates.

**0.1.1-dev · Experimental.** The [Study Sessions demo](demo/rusroid-demo.apk) installed and ran on a TECNO BG7 with Android 13. The counter survives a hot resume and resets on rotation. See the [device report](docs/verification/0.1.1.md#p00-device-run) for exact results and coverage gaps.

[User guide](docs/user-guide.md) · [Examples](examples/README.md) · [API reference](docs/api.md) · [Changelog](CHANGELOG.md) · [Roadmap](Rusroid-Implementation-Roadmap.md)

## Try the demo

From the repository root in Ubuntu, run the following.

```bash
cargo run --frozen -- preview
cargo run --frozen -- unsigned
```

In the preview, enter `1`, `1`, `2`, `3`, then `q` on separate lines. Expect **0 → 1 → 2 → 1 → 0**. The second command writes `out/rusroid-unsigned.apk`. Use `build` in place of `unsigned` for a disposable signed test build.

## Create your own app

```bash
cargo run --frozen -- new ../my-reader --template reading
cd ../my-reader
cargo run --frozen -- preview
cargo run --frozen -- build
```

Edit `src/app.rs` in the generated project. Its local `framework/` directory makes the app portable and keeps compiler code separate from your screen. Pick a unique Android application ID before installing alongside another app.

```rust
use rusroid::{Action, Screen};

pub fn app() -> Screen {
    Screen::new("dev.example.books", "My reader")
        .text("Pages read", 28, 0xffffff)
        .named_counter("pages", 10)
        .button_for("Five more", "pages", Action::Add(5))
        .button_for("Back to ten", "pages", Action::Reset)
}
```

The current API supports one scrolling column, text, one optional integer counter and buttons. Rust evaluates the screen definition on your computer. The device runs the generated Android actions. Navigation, storage and general Rust execution on the phone remain future work.

**Demo signing only.** Each signed build creates a new test identity. Rebuilding cannot update a previous install signed with another key. Never use the experimental signer for production or store distribution.

## Repository layout

| Path | Purpose |
|---|---|
| [crates/rusroid](crates/rusroid/src/lib.rs) | Public Rust API, validation, preview and Android compiler |
| [crates/rusroid-cli](crates/rusroid-cli/src/lib.rs) | Host commands, project generation and atomic output |
| [examples](examples/README.md) | Four runnable apps, each with its own Cargo manifest |
| [templates/app](templates/app/README.md) | Files used by the project generator |
| [docs](docs/README.md) | User guide, API, design, Android testing and verification |
| [fixtures/0.1](fixtures/0.1/CHECKS.md) | Original source and APKs for compatibility checks |
| [demo](demo/rusroid-demo.apk) | Signed test APK verified on Android 13 |
| [scripts](scripts/check.sh) | Reproducible host checks |

Run `cargo test --workspace --frozen` for tests or `./scripts/check.sh` for the full host checks. See [Contributing](CONTRIBUTING.md) for the development workflow.
