# Rust API reference

The framework API is experimental. Generate the full reference with `cargo doc --workspace --lib --frozen --no-deps` and open `target/doc/rusroid/index.html`. The library has no third-party dependencies.

## Define a screen

Every builder takes ownership of the previous screen and returns the updated one. Call order determines the order of widgets. All references are resolved when you validate the app, so a button can precede its counter.

| Call | Behavior |
|---|---|
| `Screen::new(package, title)` | Set the Android package ID and app label |
| `.background(rgb)` | Set the 24-bit background color, default `0x10243a` |
| `.text(label, sp, rgb)` | Append a static label with a scalable font size |
| `.counter(initial)` | Create an integer state slot named `counter` and display its value |
| `.button(label, action)` | Bind a button to the default counter |
| `.named_counter(key, initial)` | Choose a key for the single integer slot |
| `.button_for(label, key, action)` | Bind a button to the same key |
| `Action::Add(delta)` | Add a signed 32-bit value with wrapping arithmetic |
| `Action::Reset` | Restore the declared initial value |

The counter is optional on text-only screens. The screen is a scrolling column with 1–48 leaves, at most 49 nodes including the root, with a maximum depth of one edge. Keys start with an ASCII letter and contain up to 64 ASCII letters, digits and underscores. Package IDs contain at least two such segments separated by periods, with 160 bytes total. Each segment starts with a letter.

Titles and labels accept 1–500 UTF-8 bytes of nonblank text without NUL. Multi-byte characters count toward that limit. Sizes are 1–255 sp. Colors range from `0x000000` to `0xffffff`. The counter is in memory. Android can discard it when recreating the Activity.

## Compile in your own Rust program

For an app outside this workspace, add a local path dependency on the library crate. Adjust the path to match the checkout.

```toml
[dependencies]
rusroid = { path = "../rusroid/crates/rusroid" }
```

```rust
use rusroid::{Action, App, Screen};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let screen = Screen::new("dev.example.books", "Books")
        .counter(2)
        .button("Add", Action::Add(1))
        .button("Reset", Action::Reset);

    let model = App::new(screen).validate()?;
    let mut output = Vec::new();
    model.preview(&b"1\n2\nq\n"[..], &mut output)?;
    assert!(String::from_utf8(output)?.contains("  3\n"));
    let apk = model.unsigned_apk();
    assert!(apk.starts_with(b"PK"));
    Ok(())
}
```

- `App::validate()` consumes an app and returns a `Result<Model, Diagnostic>`. A validated model is required by both backends.
- `Model::dump()` returns a deterministic review string with state keys, types, properties and event bindings. It omits label text.
- `Model::preview(input, output)` accepts a buffered reader and a writer. Presses are numbered from 1. Unknown numbers leave the value unchanged.
- `Model::unsigned_apk()` returns APK bytes. `Model::demo_apk()` returns a result containing signed bytes or a diagnostic. A new test key is generated each time.
- `rusroid_cli::run(app)` accepts a `fn() -> Screen` and returns a process exit code. This optional runner handles terminal commands and safe file output.

## Diagnostics

Each diagnostic includes a code, stage, location, rule and suggestion. Widget indexes start at zero. For example, `Home.items[3]` is the fourth widget.

| Code | Correction |
|---|---|
| E001–E004 | Check command arguments, template, destination and parent directory permissions |
| E005–E006 | Check the generated project marker, app files and Cargo availability |
| E101 | Use a dotted ASCII package ID |
| E102 | Declare a matching counter key |
| E103–E104 | Correct the background color or widget count |
| E105–E107 | Use a valid key and declare just one counter |
| E108–E109 | Correct text size, RGB color or UTF-8 label content |
| E201 | Check terminal input encoding and output availability |
| E301 | Check signing entropy or request an unsigned build |
| E401 | Check output directory permissions and free space |
