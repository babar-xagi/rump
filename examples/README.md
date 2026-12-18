# Rusroid examples

Each example is a Cargo package. The screen lives in `src/app.rs`, and the shared runner handles the terminal and APK commands.

| Example | What to look for | Preview input | Expected result |
|---|---|---|---|
| [Hello](hello/src/app.rs) | Text, colors and sizes | `q` | Two labels and no buttons |
| [Study Sessions](study-sessions/src/app.rs) | Counter shortcuts, add, undo and reset | `1 1 2 3 q` | 0 → 1 → 2 → 1 → 0 |
| [Reading](reading/src/app.rs) | Named state, increments of five, nonzero reset | `1 2 q` | 10 → 15 → 10 |
| [Urdu](urdu/src/app.rs) | Urdu labels and emoji | `1 2 q` | 0 → 1 → 0 |

Enter each choice on its own line. From the workspace root, replace `reading` with any example directory name.

```bash
cargo run --frozen -p reading -- preview
cargo run --frozen -p reading -- model
cargo run --frozen -p reading -- unsigned
```

The output path is relative to your working directory. To keep builds separate, run Cargo inside each example directory. To start an independent app from an example, run the following from the workspace root.

```bash
cargo run --frozen -- new ../my-reader --template reading
cd ../my-reader
cargo run --frozen -- preview
```

See the [user guide](../docs/user-guide.md) for editing and testing instructions.
