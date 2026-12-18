# Framework architecture

The workspace has two library targets, a generator binary and four independent sample applications. The root manifest selects the framework and CLI as default members. Use `--workspace` to include every example.

```text
App-owned Rust screen
        │
        ▼
  App::validate ──────► Diagnostic on invalid input
        │
        ▼
      Model ──────────► Terminal preview or model dump
        │
        ├─────────────► Binary Android manifest
        └─────────────► DEX 035 Activity and event handlers
                                │
                                ▼
                  Aligned ZIP with optional v2 signature
                                │
                                ▼
                     Verified temporary file → APK
```

## Library

[rusroid](../crates/rusroid/src/lib.rs) is the only dependency needed for in-memory builds. The compiler and packaging modules are private.

| Module | Responsibility |
|---|---|
| [model](../crates/rusroid/src/model.rs) | Builder declarations, validation, state IDs, ordered nodes and bindings |
| [preview](../crates/rusroid/src/preview.rs) | Interpret button numbers against the validated model |
| [dex](../crates/rusroid/src/dex.rs) | Emit sorted tables, constructor, onCreate and onClick |
| [manifest](../crates/rusroid/src/manifest.rs) | Encode package, SDK declarations and launcher in binary XML |
| [binary](../crates/rusroid/src/binary.rs) | Encode and patch little-endian fields and alignment |
| [package](../crates/rusroid/src/package.rs) | Write two aligned entries and optional APK v2 block |
| [hash](../crates/rusroid/src/hash.rs), [sign](../crates/rusroid/src/sign.rs) | Checksums, hashes and temporary test identities |

Android executes the emitted bytecode using platform Views. No native library is bundled. The CLI preview and Android backend use the same validated model but implement events independently. Tests exercise a subset of generated instructions and preserve the original unsigned bytes.

## CLI and generated applications

The [generator binary](../crates/rusroid-cli/src/bin/rusroid.rs) embeds the example screens, [project template](../templates/app/README.md) and the two library targets. It derives a package ID from the directory name. New projects have their own Cargo workspace and lockfile.

The [shared runner](../crates/rusroid-cli/src/lib.rs) invokes the application's builder, validates the result and dispatches a command. [Output handling](../crates/rusroid-cli/src/output.rs) stages and reads back the bytes before a same-directory rename. A marked project runs its own Cargo binary when the standalone CLI is used in its root.

The current emitter still has fixed registers, positional indexes and unchecked binary conversions. Checked writers and symbolic assembly are tracked in P03. The test signer is variable-time, unaudited and unsuitable for production credentials.
