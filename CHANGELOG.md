# Changelog

## Unreleased · 0.1.1-dev

### Added

- A Cargo workspace with the `rusroid` framework and `rusroid-cli` host tools.
- A validated model, named integer counter bindings, structured diagnostics and a model dump.
- Four runnable examples and project templates for Hello, Study Sessions, Reading and Urdu.
- A portable project generator with an app-owned `src/`, a local `framework/` snapshot and an offline lockfile.
- User and API guides, architecture notes, contribution checks and a [physical device report](docs/verification/0.1.1.md#p00-device-run).

### Changed

- The framework, CLI and demo now use the Rusroid name. The sample package is `dev.babar.rusroid`.
- The editable workspace demo moved to `examples/study-sessions/src/app.rs`. Generated projects still use `src/app.rs`. See [migration steps](docs/user-guide.md#migration-and-upgrades).
- Unknown commands and invalid argument counts fail. Builds validate staged bytes before replacing an existing APK.

### Verified and open

- The original counter still reproduces the stored unsigned package byte for byte.
- The signed demo installed and passed button, hot resume and large text checks on Android 13. Rotation resets the count. Saved state and broader Android coverage remain open.
- The signer creates disposable test identities. Production signing and distribution are unavailable.

## 0.1.0 · Original prototype

The original single-package prototype generated a Study Sessions Activity, terminal preview, binary manifest, DEX and disposable signed APK. The [historical verification record](fixtures/0.1/CHECKS.md) preserves its original scope.
