# Contributing to Rusroid

Use a stable Rust toolchain on Linux or WSL2 with rustfmt and Clippy. The first-party build path uses the Rust standard library and local path dependencies. Each crate forbids unsafe code. Keep Android tooling optional and avoid adding downloaded inputs to the build.

## Check a change

```bash
./scripts/check.sh
```

The script checks formatting, the dependency tree, Clippy, workspace tests, Rust API docs and the model of each example. To repeat with networking disabled on a host supporting unprivileged namespaces, run `unshare -Urn ./scripts/check.sh`.

- For a builder change, add a valid and invalid case in [compatibility tests](crates/rusroid/tests/compatibility.rs). Compare preview traces with expected integers and the generated click interpreter.
- For a CLI change, extend [project tests](crates/rusroid-cli/tests/cli.rs). Test a fresh destination and a failed command that must preserve existing files.
- For a template change, update the embedded file list and template lockfile where necessary. Build a generated app with an empty Cargo cache using `--frozen`.
- For a binary format change, compare unsigned APKs and inspect the manifest, DEX, alignment and signatures independently. Keep the original [fixtures](fixtures/0.1/CHECKS.md) intact.
- For a device-visible change, follow the [Android guide](docs/android-testing.md) and record the tested artifact, model, API level, observations and open cases. Exclude serial numbers, personal logs, credentials and unrelated screen content.

Update the [changelog](CHANGELOG.md), [user guide](docs/user-guide.md) and examples for user-visible changes. Keep experimental features and compatibility claims explicit. No release signing key belongs in this repository.
