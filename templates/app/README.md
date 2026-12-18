# My Rusroid app

Edit `src/app.rs` to change your application ID, screen and actions. Keep your own code in `src/`. The two local Rust dependencies in `framework/` are a snapshot of Rusroid.

```bash
cargo run --frozen -- preview
cargo run --frozen -- model
cargo run --frozen -- unsigned
cargo run --frozen -- build
```

Press a button number followed by Enter in the preview. Type q to quit. The unsigned APK is reproducible. The signed APK in `out/rusroid-demo.apk` uses a new test key each time. Never publish it. Choose a unique package ID and use a clean test device.

To upgrade, back up your app, replace both framework crates together from a trusted Rusroid checkout and run `cargo generate-lockfile --offline`. Review the changes and run the commands again.
