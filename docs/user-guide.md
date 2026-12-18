# Rusroid user guide

This walkthrough builds a page counter with an initial value of ten. The app can add five pages or reset to ten.

## 1. Check the host

Use Ubuntu or WSL2 with a stable Rust toolchain and a working native linker. Rust 1.100.1 was used for verification. Run the commands from the directory containing the workspace's `Cargo.toml`.

```bash
rustc --version
cargo --version
cargo test --workspace --frozen
```

The compiler works offline without Android Studio, Java, Gradle, SDK, NDK or an Android Rust target. ADB is optional for device tests. Demo signing reads `/dev/urandom`. Only build trusted projects because the host executes their Rust code.

## 2. Generate a project

```bash
cargo run --frozen -- new ../my-reader --template reading
cd ../my-reader
```

The destination must be new and its parent must exist. Omit `--template` for Study Sessions. Other choices are `hello`, `reading` and `urdu`. See the [example catalog](../examples/README.md) for behaviors.

```text
my-reader/
├── Cargo.toml
├── Cargo.lock
├── .rusroid-project
├── .gitignore
├── README.md
├── src/
│   ├── main.rs      # Calls the host command runner
│   └── app.rs       # Your screen, labels and actions
└── framework/
    ├── rusroid/     # Rust library
    └── rusroid-cli/ # Shared runner
```

Keep both framework directories, the hidden project marker and the lockfile when copying an app. The generated Android package name comes from the destination directory. For example, `my-reader` becomes `dev.rusroid.app_my_reader`. Change it in `src/app.rs` if two normalized names coincide.

## 3. Preview and edit

```bash
printf '1\n2\nq\n' | cargo run --frozen -- preview
cargo run --frozen -- model
```

The preview displays 10, 15, then 10. The model lists the `pages` state and its two actions. Change `Five more` to `Three more` and `Action::Add(5)` to `Action::Add(3)` in `src/app.rs`. Repeat the two commands. The preview now displays 10, 13, then 10. The model shows `Add(3)`.

The preview handles events and prints text. Android determines actual layout, scrolling and fonts. A Rust loop can create buttons at build time. Only supported actions execute when a user taps a button.

## 4. Build an APK

Run these commands inside the generated app.

```bash
cargo run --frozen -- unsigned
sha256sum out/rusroid-unsigned.apk
cargo run --frozen -- build
```

| Command after `cargo run --frozen --` | Result |
|---|---|
| `preview` | Interactive terminal. Enter a button number, then Enter. Quit with q or EOF. |
| `model` | Deterministic state keys, widgets and actions without label text |
| `unsigned` or `build --unsigned` | Reproducible `out/rusroid-unsigned.apk` for comparison |
| `build` or `build --demo` | Disposable signed `out/rusroid-demo.apk` for device tests |
| `--help` or `--version` | Show commands or the framework version |

The runner validates the screen, writes a temporary file beside the destination, checks the saved bytes and then replaces the destination. An invalid model or a failed write leaves the last good APK in place. Check the command's exit status before using a previous build.

For actual installation, follow [Android testing](android-testing.md). New signatures differ even when unsigned bytes match. Use another application ID to keep an earlier install intact.

## Optional standalone CLI

From the framework checkout, install the local generator if you want a shorter command. Cargo writes to its configured install directory, usually `~/.cargo/bin`.

```bash
cargo install --path crates/rusroid-cli --frozen
rusroid new ../my-counter
cd ../my-counter
rusroid preview
rusroid build --unsigned
```

Run standalone app commands in the generated project root. The marker `.rusroid-project` selects the local app, and the runner invokes Cargo with `--frozen`. Outside a marked project the binary uses the bundled Study Sessions example. Inside the workspace, use `cargo run --frozen -p urdu -- preview` to select a particular example. A standalone installation is optional.

## Migration and upgrades

- **Original 0.1 app.** Generate a fresh project. Copy your old screen definition into its `src/app.rs`, then change `use crate::{Action::*, Screen};` to `use rusroid::{Action::*, Screen};`. Existing `.counter(0)` and `.button("Add", Add(1))` calls still work.
- **Earlier single-package Rusroid checkout.** Your editable file used to be `src/app.rs`. The bundled example now lives in [examples/study-sessions/src/app.rs](../examples/study-sessions/src/app.rs). Move custom definitions to a generated project to upgrade independently.
- **Generated projects.** Back up your project, generate a new app in a different directory with the desired CLI version and compare its `framework/` snapshot with yours. Replace only the two framework directories together. Review any template and project format changes in the [changelog](../CHANGELOG.md). Run `cargo generate-lockfile --offline`, review the lockfile and repeat your preview and unsigned build checks.

An Android package ID is separate from its signing identity. A consistent package ID alone cannot provide a production upgrade path.

## Troubleshooting

| Symptom | Check |
|---|---|
| Cargo cannot find a manifest | Run from the framework root or the generated app folder |
| Frozen build wants a new lockfile | Restore the supplied lockfile or regenerate offline after an intentional dependency change |
| The wrong sample appears | Check the current directory and project marker. Run `cargo run --frozen -- model` in the app root. |
| E102 appears | Compare the key in `named_counter` with the one in `button_for` |
| A negative value appears | Undo at zero intentionally wraps through signed integers. There is no lower bound. |
| The count resets on rotation | The current Activity keeps state in memory. Restoration is planned for P07. |

More [API limits and error codes](api.md) are available in the reference.
