# Rusroid Android Framework

## Engineering roadmap from prototype to 1.0

**Baseline** Original 0.1.0 · **Working version** Rusroid 0.1.1-dev · **Revision** 18 December 2026

**Primary development environment** Ubuntu on WSL2, Windows 11 · **Implementation language** Rust

Rusroid aims to let developers describe an Android application in Rust and build an APK offline with a standard Rust toolchain. The framework will provide a documented API for screens, state, actions, navigation and local storage. Rusroid will generate the Android bytecode, manifest and package.

**The first milestone is a verified Android launch.** The signed Rusroid demo installed, launched and processed taps on a physical Android 13 phone. API 24 and recent Android coverage remain open.

**The 1.0 milestone is a reusable framework.** A developer should be able to create a new application in a separate directory, change its behavior through the public API, upgrade Rusroid and run the app without editing the compiler. Two applications will demonstrate this contract.

- **Study Planner** exercises forms, multiple screens, durable records, filters, accessibility and recovery after interrupted writes.
- **Expense Tracker** exercises reuse. A second developer builds it from the documentation using the same framework version. Any required change to the compiler for an app-specific field, label or calculation reveals a gap in the public API.

The Expense Tracker is a proposed acceptance test. The existing Study Sessions counter remains the compatibility fixture throughout development.

### Implementation status

The [verification report](docs/verification/0.1.1.md) records host results, exact APK identities and the open Android checklist. The [user guide](docs/user-guide.md) covers the two-crate workspace, four runnable examples and portable app generator. Run Cargo from the repository root on Ubuntu.

| Phase | Progress | Remaining evidence |
|---|---|---|
| P00 | Original host baseline reproduced. Both signed demos passed v2 checks and ran on a TECNO BG7, API 33. | D01–D08 on API 24 and recent Android. Record lifecycle behavior and any fixes. |
| P01 | Host checks pass for CLI failures, diagnostics, safe writes, Unicode limits and two clean offline builds. | Keep the original unsigned fixture in the regression suite. |
| P02 | The library, CLI and four examples build offline. Preview and Android emission consume the same validated single-column model. | Review the public API and model before extending the backend. |
| P03–P10 | Planned. Rotation reset reproduced for P07. | Start with the checked byte writer and keep the existing fixture comparisons. |
| P11 | Project generation, format marker, local rebuilds and four starter templates work. | Forms, planner, inspection, device commands and independent application acceptance remain open. |

### Contents

1. [Product scope and constraints](#product-scope-and-constraints)
2. [Verified baseline](#verified-baseline)
3. [Framework architecture](#framework-architecture)
4. [Milestone plan](#milestone-plan)
5. [First sprint](#first-sprint)
6. [Compiler and framework foundations](#compiler-and-framework-foundations)
7. [Application features](#application-features)
8. [Developer tools and release](#developer-tools-and-release)
9. [Research tracks](#research-tracks)
10. [Quality and release criteria](#quality-and-release-criteria)
11. [Decisions and implementation queue](#decisions-and-implementation-queue)

## Product scope and constraints

### Who Rusroid serves

The initial audience is a Rust developer building a small, offline Android application. The first supported use cases are forms, counters, lists, progress summaries and app-private data. The developer should be able to inspect the generated package and understand which Android capabilities the app uses.

### What runs on the host and on the phone

The Rust compiler builds a program for the developer’s computer. Running that program evaluates `app()`, which describes screens and supported actions. Rusroid translates this description into Dalvik Executable (DEX) bytecode and Android package metadata. Android Runtime (ART) executes the generated instructions on the device.

A Rust loop in `app()` can create five buttons at build time. A tap on one of those buttons can execute an action that Rusroid knows how to encode. Running an arbitrary Rust closure on the phone would require additional compiler or runtime support. [Research track R2](#r2-general-rust-execution) covers that question.

### Dependency and safety policy

| Boundary | Permitted | Excluded from the default path |
|---|---|---|
| Project source | First-party Rust modules, standard library, local tests | External crates, vendored dependencies, project-owned unsafe blocks and unsafe attributes |
| Host build | Installed Rust toolchain, Cargo, host linker and operating system services | Required Java or Kotlin tools, Gradle, Android Studio, SDK, NDK, AAPT2, D8, online downloads or external signers |
| Android runtime | ART, Android Views and built-in platform classes | Bundled third-party runtimes, handwritten Java or Kotlin, native shared libraries and JNI on the current path |
| Independent testing | Physical devices, emulators, optional Android tools and independent file readers | A hidden requirement to install those tools to generate an APK |
| Release signing | A separately reviewed process with a stable identity | Production credentials in the prototype signer |

The zero-dependency commitment applies to third-party packages in Rusroid and the application build path. The host still needs a Rust toolchain and an operating system. The device still supplies Android and Java platform APIs. The Rust lint applies to project-owned source. It cannot establish the safety of the compiler, standard library or Android.

### What qualifies for 1.0

| Capability | Evidence required |
|---|---|
| Reusable public API | Two independent applications build without changing framework internals |
| Offline development | A clean build with an installed toolchain, an empty Cargo cache and no network access |
| Reproducible packages | Two independent builds from the same inputs produce identical unsigned APKs |
| Predictable state | The reference model, terminal preview and device agree on documented event sequences |
| Reliable storage | Records survive restart, failed writes and a supported schema migration |
| Accessible UI | Forms remain usable with large text, right-to-left layout, a keyboard and a screen reader |
| Android compatibility | Recorded results for the minimum supported API, recent Android and at least one physical phone |
| Maintainability | Versioned API documentation, examples, migration instructions, known limits and a release checklist |

A 1.0 framework release may support generating unsigned packages and disposable demo packages. Production app signing, store distribution, general Rust execution and a custom renderer each require separate evidence.

## Verified baseline

### Existing application

The following example is the renamed [Study Sessions sample](examples/study-sessions/src/app.rs). The [original 0.1 counter](fixtures/0.1/counter.rs) retains the exact historical label, package and imports for regression testing.

```rust
use rusroid::{Action::*, Screen};

pub fn app() -> Screen {
    Screen::new("dev.babar.rusroid", "Rusroid")
        .background(0x10243a)
        .text("FOCUS   /   01", 15, 0x72e1cc)
        .text("Study sessions", 30, 0xffffff)
        .counter(0)
        .button("Add session", Add(1))
        .button("Undo one", Add(-1))
        .button("Start over", Reset)
}
```

This screen supports one signed 32-bit counter. Buttons add a signed value or restore the initial value. The original implementation uses wrapping arithmetic. Tapping **Undo one** at zero produces −1. A screen accepts between 1 and 48 items. The current state lives in memory and can be lost when Android recreates the Activity.

### Evidence and outstanding work

- [x] The archived source matched the working copy during the baseline review.
- [x] The dependency tree contained one root package and zero external crates.
- [x] All 12 host tests passed, including a partial interpreter for the generated click instructions.
- [x] The unsigned sample reproduced the recorded 3,892-byte package and SHA-256 digest.
- [x] An independent verifier accepted the v2 signature of the 5,270-byte bundled demo.
- [x] Verify Rusroid installation, ART execution, launch and real button events on Android 13. See [API 33 results](docs/verification/0.1.1.md#p00-device-run).
- [ ] Verify recreation, accessibility, device performance and compatibility across Android releases.
- [ ] Establish a reviewed signing identity and an update path before distributing production applications.

The click test mocks Android calls. The terminal preview checks event logic. Neither provides evidence that Android can instantiate and display the Activity.

| Baseline artifact | SHA-256 |
|---|---|
| Original archive | `f155f4236e9ab4c8b849981f8bba5995d4266924eaada08c484e715fa703c25d` |
| Original unsigned APK | `8c4d22dc3e135b1494cb80a44ea6ddefdeaec1aeb8a6fee99ff9219c398eaf06` |
| Bundled signed demo | `2f0ac4b90af3a4e79bd495d9091f1e78f7870769d0e423d21e88ad822f27af3c` |

The renamed manifest declares `dev.babar.rusroid`, minimum API 24 and target API 35. The [artifact table](docs/verification/0.1.1.md#artifact-identities) distinguishes the original identity and hashes above from the renamed builds. These values describe the artifact. Device tests determine the supported range. Each demo build generates a fresh identity, so compare **unsigned** digests when checking reproducibility. Preserve the original fixture when an intentional change produces a new digest.

### Source inventory

| Current file | Responsibility | Development direction |
|---|---|---|
| `Cargo.toml`, `Cargo.lock` | Package metadata, Rust 2021, safety lint | Keep dependencies and build inputs inspectable |
| `examples/study-sessions/src/app.rs` | Study Sessions definition | Keep it as a public API client |
| `crates/rusroid-cli/src/` | Commands and atomic APK writes | Preserve existing projects and artifacts on failure |
| `crates/rusroid/src/lib.rs`, `crates/rusroid/src/model.rs`, `crates/rusroid/src/preview.rs` | Experimental library, typed IDs, validation and terminal preview | Extend typed state after backend checks |
| `crates/rusroid/src/binary.rs` | Binary encoding helpers | Replace unchecked conversions and patch sites in P03 |
| `crates/rusroid/src/dex.rs` | DEX 035 tables, constructor, lifecycle and click instructions | Replace manual offsets and fixed registers with checked assembly |
| `crates/rusroid/src/manifest.rs` | Binary XML and launcher metadata | Replace positional constants with named attributes |
| `crates/rusroid/src/hash.rs` | DEX checksums, CRC32 and SHA-256 | Add boundary and known-answer tests |
| `crates/rusroid/src/package.rs` | Aligned ZIP entries and APK v2 block | Validate bounds, duplicate entries and integrity failures |
| `crates/rusroid/src/sign.rs` | Temporary RSA-2048 identity and certificate | Keep isolated from production credentials |
| `fixtures/0.1/`, `demo/rusroid-demo.apk` | Historical fixtures and renamed demo | Maintain [versioned verification](docs/verification/0.1.1.md) |

## Framework architecture

### Proposed build pipeline

```mermaid
flowchart TD
    A["Rust screen builder"] --> B["Validated app model"]
    B --> C["Typed state and actions"]
    C --> D["Host preview"]
    C --> E["DEX emitter"]
    B --> F["Manifest and resources"]
    E --> G["Deterministic APK writer"]
    F --> G
    G --> H["Unsigned APK"]
    H --> I["Temporary demo signing"]
    I --> J["Android runtime tests"]
```

The intermediate representation (IR) is a typed description of the application. A button refers to an action by ID. An action reads and writes named state slots. The preview interprets those operations, while the Android backend generates instructions for them. Both implementations must pass the same independently written behavioral tests.

### Public and private boundaries

| Component | Responsibility | Contract |
|---|---|---|
| Public Rust API | App, screen, widget, state and action declarations | Applications never specify opcodes, register numbers or ZIP offsets |
| Validation and IR | Resolve references, enforce types and check capabilities | Invalid models stop before output is written |
| Preview | Run events and report state changes | Use controlled substitutes for files, time and network calls |
| Android bindings | Map supported operations to platform symbols | Record the minimum API and fallback for each feature |
| DEX assembler | Allocate registers, resolve labels, encode methods | Reject unsupported ranges with a diagnostic |
| Manifest and resources | Encode metadata, permissions and supported resources | Stable identifiers, explicit permissions, deterministic ordering |
| Package writer | Produce aligned ZIP entries and unsigned APKs | No build-directory paths, wall-clock timestamps or signing randomness in unsigned output |
| Demo signer | Produce disposable signed examples | No persistent key import or release mode |
| CLI | Orchestrate builds, previews and user-facing errors | Preserve existing files and return meaningful exit codes |

**Packaging decision.** The Cargo workspace separates [rusroid](crates/rusroid/src/lib.rs) and [rusroid-cli](crates/rusroid-cli/src/lib.rs). [Reading](examples/reading/src/app.rs) and the other examples use local Cargo path dependencies. The `new` command retains the self-contained project workflow. Count first-party packages separately from external packages in the dependency audit.

### API evolution

- Mark every published item as stable, experimental or internal. Expose only the types required to define, validate and build an application.
- Preserve the 0.1 counter’s behavior through an adapter or provide an explicit migration. Avoid silently changing negative values or overflow semantics.
- Use structured error codes with a screen, widget or action location. A developer should be able to correct a bad application without reading the generated DEX.
- Before declaring an API stable, exercise it in two applications. Record any breaking change with an old example, a replacement and a migration test.
- Treat project code as executable host code. Running a build evaluates Rust on the developer’s machine. Package inspection should read bytes without executing the application.

## Milestone plan

Version numbers are proposed release labels. Each phase closes when its acceptance criteria have evidence. Calendar estimates should follow the first device test and a review of engineering capacity.

| Phase | Target | Prerequisite | Demonstrable result |
|---|---|---|---|
| P00 | 0.1.1 | Existing sample | Installation, launch and interaction report |
| P01 | 0.1.2 | P00 host baseline | Deterministic builds and useful diagnostics |
| P02 | 0.2 | P01 | Public library, typed app model and compatibility fixture |
| P03 | 0.3 | P02 | Checked DEX, manifest and APK writers |
| P04 | 0.4 | P03 | Multiple state values and reactive bindings |
| P05 | 0.5 | P04 | Layouts, input, forms and accessible controls |
| P06 | 0.5.1 | P03, P05 | Themes, localization and a defined resource subset |
| P07 | 0.6 | P04, P05 | Navigation, Back behavior and saved state |
| P08 | 0.7 | P07 | Persistent records and a complete offline Study Planner |
| P09 | 0.8 | P05–P08 | Dynamic lists, animations and performance measurements |
| P10 | Optional | P07–P09 | Independently tested platform integrations |
| P11 | 0.9 | P01–P09 | Standalone developer workflow and second application |
| P12 | 1.0 candidate | P00–P09, P11 | Compatibility, recovery and upgrade evidence |
| P13 | 1.0 core | P12 | Versioned framework release and distribution decision |
| R1–R3 | Research | Relevant stable features | Independent experiments with explicit adoption criteria |

If device access is pending, P01 host work can proceed. Leave P00 open until the runtime checks pass. Optional integrations and research do not block the offline core.

## First sprint

### P00 — Verify the existing APK on Android

**Objective.** Establish whether Android accepts, launches and runs the exact sample already in the archive. Keep the first run independent of any refactoring. If a failure occurs, save the smallest reproducible example before fixing it.

#### P00.1 Host baseline

Run the following commands at the repository root on Ubuntu under WSL2. Use an installed Rust toolchain, Cargo and a working host linker. The formatting check also needs rustfmt.

```bash
rustc --version --verbose
cargo --version
cargo tree --workspace --frozen
cargo fmt --all --check
cargo test --workspace --frozen
printf '1\n1\n2\n3\nq\n' | cargo run --frozen -- preview
cargo run --frozen -- unsigned
sha256sum out/rusroid-unsigned.apk
sha256sum demo/rusroid-demo.apk fixtures/0.1/*.apk
```

The expected preview sequence is `0 → 1 → 2 → 1 → 0`. Compare the original fixtures with the baseline table and the renamed APKs with the [verification report](docs/verification/0.1.1.md). The compatibility test rebuilds the original unsigned package byte for byte. Cargo’s `--frozen` flag prevents lockfile changes and Cargo network access. Test the whole build separately with network access disabled.

#### P00.2 Device setup

For the original baseline, use `fixtures/0.1/original-demo.apk` and package `dev.babar.rill` as recorded in the [P00 device report](docs/verification/0.1.1.md#p00-device-run). Follow the [Android test guide](docs/android-testing.md) with the correct artifact and package for each case. If the emulator runs on Windows, open PowerShell in the project folder and use Windows platform-tools. A normal Android package installer can also support a manual test.

Run the renamed demo separately and record its own results.

```powershell
adb devices -l
adb shell getprop ro.build.version.sdk
adb install -R demo/rusroid-demo.apk
adb shell am start -W -n dev.babar.rusroid/.MainActivity
adb shell pidof dev.babar.rusroid
```

With multiple devices connected, use `adb -s SERIAL` to select the intended device for each operation. If another build with the same package ID and a different signature is already installed, use a clean test snapshot. Uninstalling an application can erase its data. Keep that decision explicit.

#### P00.3 Acceptance sheet

| ID | Action | Expected result | Rusroid results |
|---|---|---|---|
| D01 | Install on a clean test device | Android accepts the bundled APK | Passed on API 33 |
| D02 | Open from the launcher | Study sessions, the value 0 and all three buttons are visible | Resolved launcher intent passed on API 33. Manual icon tap pending. |
| D03 | Add twice, undo once, reset | Count changes to 1, 2, 1 and 0 in order | Passed on API 33 |
| D04 | Undo at zero | Original sample displays −1 | Passed on API 33 |
| D05 | Tap Add 20 times | Exactly 20 increments, no duplicate events or crash | Passed on API 33 |
| D06 | Rotate, background and return | No crash. Record whether the count survives each transition | API 33 hot resume preserved 20. Rotation reset 21 to 0. No crash. |
| D07 | Increase font size on a small screen | The last control remains reachable by scrolling | Passed at 200% on API 33 |
| D08 | Repeat the suite on API 24 and recent Android | Record API level, device model and result for each case | API 24 and recent Android pending |

#### P00.4 Failure diagnosis

| Symptom | First checks | Likely files |
|---|---|---|
| Installer rejects APK | Exact installer error, signer mismatch, minimum API, binary XML and ZIP alignment | `manifest.rs`, `package.rs`, `sign.rs` |
| Launcher cannot resolve Activity | Package name, intent filter and DEX class descriptor | `manifest.rs`, `dex.rs` |
| ART reports `VerifyError` | Invoke type, register types, method signatures and jump targets | `dex.rs` |
| Screen is blank | `onCreate`, parent and child order, `setContentView` and insets | `dex.rs` |
| A button does nothing | View ID, listener, state field and text update | `dex.rs`, `main.rs` |
| Count resets on rotation | Record the current lifecycle limitation and reproduce it in P07 | Lifecycle code |

Collect the app-specific exception and relevant stack frames. Remove personal information and unrelated logs before adding evidence to the repository.

- [x] **P00.a** Record the source revision, host versions, package identity and baseline hashes.
- [ ] **P00.b** Finish D01–D08 on API 24 and recent Android. The API 33 report records the original and renamed builds separately.
- [ ] **P00.c** For each defect, add a regression test, apply the smallest fix and repeat the failing device case.
- [ ] **P00.d** Complete the device results in the [verification report](docs/verification/0.1.1.md).

**Exit criteria.** Both Android configurations install and launch the sample, process real taps and pass the basic interaction checks. The report describes the observed lifecycle behavior and any fixes.

## Compiler and framework foundations

### P01 — Reproducible builds and diagnostics

**Objective.** Make failure predictable before adding more functionality. The current binary helpers use direct indexing and unchecked assumptions about conversions. The original CLI returned success on unknown commands. Rusroid now rejects them before evaluating the sample.

- [x] **P01.a** Preserve fixtures for the original counter, a text-only screen and a long Unicode title. Include expected state traces and artifact metadata.
- [x] **P01.b** Validate command names and argument counts. Reject unknown options and existing project destinations with nonzero exit codes. Test that a failed command preserves existing files.
- [x] **P01.c** Introduce structured diagnostics with stage, location, violated rule and a suggested fix. Example — `E102 [resolve] Home.items[3] — button refers to missing state. Declare a counter or select an existing key with button_for.`
- [x] **P01.d** Keep credentials, private user content and unnecessary local paths out of logs. Write diagnostics separately from artifacts.
- [x] **P01.e** Write to a temporary file, validate it and replace the destination on the same filesystem. Preserve the previous valid artifact if writing or validation fails.
- [x] **P01.f** Compare unsigned outputs from two clean directories with an empty Cargo cache. Use isolated temporary directories so tests can run concurrently.

**Boundary tests.** Cover empty screens, 48 and 49 items, zero font size, invalid package IDs, duplicate counters, oversized labels, invalid output paths, unavailable signing entropy and unknown options. Existing string limits count bytes. Include Urdu text and emoji at the boundaries.

**Exit criteria.** The unchanged sample reproduces its original digest. Invalid user input returns a useful error without panicking or leaving a partial APK. Fresh projects pass the offline build.

### P02 — Reusable library and typed application model

**Objective.** Allow a developer to create a new app outside Rusroid’s source tree. The application owns the screen definitions. The framework owns validation, compilation and packaging.

- [x] **P02.a** Define `App`, `ScreenId`, `NodeId`, `StateId`, `ActionId` and source locations. Keep user-facing keys independent of generated numeric IDs.
- [x] **P02.b** Represent the UI as a tree with ordered children, properties and event bindings. Document maximum node count and nesting depth.
- [x] **P02.c** Separate ID collection, reference resolution, type checking and Android capability checks. Reject cycles, duplicate names and unresolved references. The first API enforces integer action types and acyclic structure through Rust types. Validation checks keys, references and the single-counter limit.
- [x] **P02.d** Adapt the legacy `.counter(0)` and `.button(..., Add(1))` calls to the new model. Keep the sample’s observable behavior intact.
- [x] **P02.e** Produce a deterministic model dump for review. Include stable keys and types, and exclude process-specific memory addresses.
- [x] **P02.f** Require both the preview and Android backend to consume the validated model.
- [x] **P02.g** Add the library target and a separate consumer fixture. Build it using only public imports. Verify that editing its labels and actions leaves the framework source unchanged.

**Example.** An increment action reads the `sessions` slot, adds one, writes the result and refreshes the bound label. Compare the preview and emitted behavior against the expected trace.

**Exit criteria.** The original counter still builds. A new consumer can build a different screen without accessing private modules. Invalid references produce structured errors. Identical inputs produce identical normalized models.

### P03 — Checked bytecode and package generation

**Objective.** Make it possible to add a widget without manually recalculating string indices, register numbers or jump offsets.

| Task | Deliverable | Verification |
|---|---|---|
| P03.a | Checked byte writer for lengths, offsets, patch sites, alignment and endianness | Truncated buffers and integer overflow return errors |
| P03.b | Interned symbols for types, methods, fields, strings and prototypes | Test ordering, duplicates, Unicode, modified UTF-8 and index limits |
| P03.c | Typed registers, symbolic labels and checked calls | Reject invalid jumps, incompatible arguments and unsupported opcodes |
| P03.d | Method builders for constructors, lifecycle callbacks and click handlers | Compute register and argument budgets. Test the largest supported method |
| P03.e | Named manifest attributes, namespaces, versions and SDK declarations | An independent reader resolves the expected launcher and metadata |
| P03.f | Deterministic ZIP writer with bounds checks, alignment and content digests | Validate checksums, offsets, duplicate paths and deliberate corruption |

- [ ] **Review 1** — Compare the checked writer and symbol tables against recorded fixtures.
- [ ] **Review 2** — Migrate instruction generation. Compare the original counter’s disassembled event paths and effects.
- [ ] **Review 3** — Migrate manifest and package writers. Repeat independent inspection and the Android launch suite.

Keep the initial target to one DEX file. If an encoding exceeds the supported range, report the limit and the offending method. Add multidex only after a real application demonstrates the need.

**Exit criteria.** Original and boundary fixtures pass host tests, independent readers and device launch. A controlled change to signed content fails verification. Every unsupported range fails before packaging.

## Application features

### P04 — Typed state and reactive updates

**Objective.** Let several controls share state without requiring a developer to update every dependent label manually.

- [ ] **P04.a** Support signed 32-bit integers, Booleans and text with typed defaults. Document their representation in preview values and Activity fields.
- [ ] **P04.b** Add set, add, reset, toggle, comparison, conditional execution and bounded action sequences.
- [ ] **P04.c** Preserve legacy wrapping behavior. Give new counters explicit lower bounds, upper bounds and overflow rules. Use a lower bound of zero in the new planner.
- [ ] **P04.d** Track which views depend on each slot. Calculate and validate a change before committing it, then refresh affected views.
- [ ] **P04.e** Queue nested callbacks and cap event processing steps. Report cycles rather than allowing an unbounded update loop.
- [ ] **P04.f** Test the preview and generated instructions against independently defined expected traces.

**Demo.** Set a goal of five sessions. After five increments, completion is five and the goal indicator is true. Undo changes completion to four and clears the indicator. Reset restores both initial values.

**Exit criteria.** Two counters, a Boolean and derived text work on one screen. An unknown event leaves state unchanged. A deterministic 1,000-event host test passes, and a representative sequence produces the same result on Android.

### P05 — Layouts, forms and accessibility

**Objective.** Deliver a usable data-entry screen with built-in Android Views.

| Batch | Supported features | Demonstration |
|---|---|---|
| A | Rows, columns, scrolling, spacing, dimensions and weights | A summary adapts to narrow and wide displays |
| B | Text, button, divider, image placeholder, visibility and enabled state | A progress summary changes as sessions are completed |
| C | Text field, numeric input, checkbox, switch and validation message | A user creates a topic and sets a goal |
| D | Focus order, accessible labels, keyboard actions and feedback | A user completes the form with a keyboard and screen reader |

- [ ] **P05.a** Use density-independent units for layout and scalable units for text. Account for status bars, navigation bars and the on-screen keyboard.
- [ ] **P05.b** Centralize constructor and property mappings. Reject layout parameters that are invalid for the selected parent.
- [ ] **P05.c** Prevent text listeners from feeding updates back into themselves. Preserve the cursor and composing text during input, including Urdu input.
- [ ] **P05.d** Give interactive controls meaningful names and reachable touch targets. Provide text descriptions of errors and check TalkBack focus order.
- [ ] **P05.e** Test blank input, long labels, pasted text, invalid numbers, keyboard dismissal, rotation and 200% font scaling.

**Exit criteria.** A user can enter a topic and goal, correct an invalid value and submit the form. The final action remains reachable on a small display with large text and the keyboard open.

### P06 — Resources, themes and localization

**Objective.** Move strings and presentation choices out of individual widgets. Document exactly which resource formats the compiler supports.

- [ ] **P06.a** Add shared colors, typography, spacing and semantic roles. Check contrast in light, dark and disabled states.
- [ ] **P06.b** Add string keys, locale selection and a defined fallback language. Use English and Urdu to exercise both writing directions.
- [ ] **P06.c** Normalize relative asset names, reject duplicate or escaping paths, and limit asset sizes. Load an app-owned sample through a platform decoder.
- [ ] **P06.d** Prototype a minimal binary resource table with stable IDs for one string and one launcher icon. Check alignment and resolution independently.
- [ ] **P06.e** Keep the application-level string and raw asset path available. Reject resource references outside the documented subset.

**Exit criteria.** Labels and accessibility descriptions resolve correctly in both languages. Missing translations fall back predictably. Theme changes preserve state. Claim binary resource and icon support only after both an independent reader and the Android launcher resolve them.

### P07 — Navigation, lifecycle and restoration

**Objective.** Support Home → Editor → Summary in one Activity while preserving the current route and unsaved work across recreation.

- [ ] **P07.a** Add typed routes, optional arguments and `push`, `replace` and `pop`. Reject invalid route references at build time.
- [ ] **P07.b** Route system Back and in-app Back through the same navigation action. Check API availability and preserve normal Android behavior at the root.
- [ ] **P07.c** Separate lifecycle events. Attach listeners once per recreated view and release obsolete Activity references.
- [ ] **P07.d** Save small drafts, selected IDs, route data and scroll anchors with stable keys. Restore safe defaults when the saved schema is incompatible.
- [ ] **P07.e** Keep large records in durable storage. Separate temporary screen state, process memory and persistent user data.

| Scenario | Required result |
|---|---|
| Rotate during editing | Restore the route, draft and valid focus |
| Background and return | Avoid duplicate screens and listeners |
| Recreate a background process with saved state | Restore the saved draft and reload durable data |
| Finish and launch again | Recover committed records and follow the documented draft policy |
| Open a missing topic | Offer a safe return path without crashing |

**Exit criteria.** Home → Editor → rotate → Save → Summary → Back preserves the intended data. Record system recreation separately from a force-stop and a fresh launch.


### P08 — Durable storage and the offline Study Planner

**Objective.** Save and recover user records through app-private Android storage. The device implementation calls platform APIs through generated bytecode. Rust file operations in the host preview are only a test mechanism.

| Field | Type | Invariant |
|---|---|---|
| Topic ID | Stable integer | Unique and independent of list position |
| Title | Text | Trimmed, nonempty and within the documented size limit |
| Goal | Integer | Positive and below a validated upper bound |
| Completed | Integer | Between zero and the goal |
| Archived | Boolean | Controls visibility in filtered lists |
| Schema version | Integer | Identifies the persistent format and migration path |

- [ ] **P08.a** Separate settings from record storage. Supply an in-memory preview store with deterministic failure cases.
- [ ] **P08.b** Define versioned, length-prefixed records with explicit encoding, byte order, record count and byte limits. Check lengths before allocating memory.
- [ ] **P08.c** Save through an atomic replacement mechanism in app-private storage. Preserve the previous valid copy on failure and keep blocking I/O off the UI thread.
- [ ] **P08.d** Implement add, edit, increment, archive, restore and confirmed deletion. Prevent duplicate records when the user taps Save repeatedly.
- [ ] **P08.e** Provide recovery options for truncated files, exhausted storage and unknown future versions. Never silently replace unreadable user data with an empty collection.
- [ ] **P08.f** Test the first schema migration from a versioned fixture. Validate the result in a fresh instance and preserve the old copy if migration fails.

**Exit criteria.** In airplane mode, create three topics, edit one, archive another and restart the app. Verify titles, progress, filters and archived state. Simulate an interrupted save and recover the previous records. Delete a topic after confirmation and verify that it stays deleted after restart.

### P09 — Dynamic lists, animation and performance

**Objective.** Handle a growing runtime dataset without generating one static widget per record.

- [ ] **P09.a** Generate the classes required for a platform list and a reusable row adapter. Associate taps with stable record IDs.
- [ ] **P09.b** Add search, active and completed filters, empty states and scroll restoration. Clear stale values and listeners when a row is reused.
- [ ] **P09.c** Add optional fades, translations and progress transitions through platform property animation. Verify correct final state after cancellation, rapid taps or disabled animations.
- [ ] **P09.d** Exercise datasets of 10, 100 and 1,000 runtime records. Verify that the number of stored records does not alter the compiled DEX size.
- [ ] **P09.e** Record startup time, slow frames, peak memory and package size with the device, OS, build mode and sample count.

**Exit criteria.** A 1,000-record dataset scrolls and filters correctly. A recycled row edits the intended record. Interrupting an animation leaves the latest committed state visible. Publish the measurements alongside the test conditions.

### P10 — Optional platform integrations

**Objective.** Offer capabilities individually while keeping the Study Planner functional offline with no requested permissions. Each extension needs its own sample and permission report.

| Task | First deliverable | Required failure cases |
|---|---|---|
| P10.a | Map capabilities to API levels, permissions, callbacks and fallbacks | Missing handler, unavailable API, unsupported hardware |
| P10.b | Import and export through the system document picker | Cancellation, invalid format, oversized file, lost access |
| P10.c | Background HTTPS GET with timeout, response limit and cancellation | Offline device, TLS failure, timeout, error status, stale response |
| P10.d | Optional image preview through a system camera flow | Missing handler, cancellation, recreation, large image |
| P10.e | User-initiated foreground approximate location | Denial, revoked access, disabled provider, stale result |
| P10.f | User-requested study reminder | Disabled notifications, denied permission, duplicate scheduling |

- [ ] Generate only the manifest entries required by enabled capabilities. Verify that removing the last dependent feature also removes its permission.
- [ ] Ask for access when the user initiates the relevant action. Provide a useful fallback after denial.
- [ ] Bind results to the lifetime of the requesting screen. Ignore obsolete responses. Exclude sensitive data from default logs.
- [ ] Retain platform TLS verification. Keep networking independent of the demo signing implementation.

**Exit criteria for each extension.** Record success, cancellation, denial and interruption behavior where applicable. Verify the base application still builds with its original permission set. Leave unverified extensions outside the stable API.

## Developer tools and release

### P11 — CLI, templates and independent application development

**Objective.** Let a developer start a project, edit it, preview it and inspect the resulting APK without navigating the compiler source.

| Available in 0.1 | Proposed CLI | Purpose |
|---|---|---|
| `cargo run --frozen -- new ../example` | `rusroid new example` | Create a project in a new directory |
| `cargo run --frozen -- preview` | `rusroid preview` | Run the host event loop and display state |
| `cargo run --frozen -- unsigned` | `rusroid build --unsigned` | Generate a reproducible APK |
| `cargo run --frozen -- build` | `rusroid build --demo` | Generate a disposable signed sample |
| Manual checks | `rusroid doctor` | Report host prerequisites and optional tools |
| Independent readers | `rusroid inspect app.apk` | Read package entries, metadata and permissions |
| Manual device checks | `rusroid run --device SERIAL` | Deploy explicitly through configured device tooling |

- [x] **P11.a** Define how the CLI finds and rebuilds the current application. Verify that an edit to the consumer’s `app.rs` changes the next output.
- [ ] **P11.b** Detect the project root and format version. Report an invalid working directory and identify which trusted local project will execute.
- [ ] **P11.c** Provide minimal, counter, form and planner templates. Create distinct editable package IDs. Preserve existing directories.
- [ ] **P11.d** Report missing host requirements separately from optional QA tools. A missing ADB installation must leave preview and package generation available.
- [ ] **P11.e** Parse packages with bounded reads and duplicate-entry checks. Report structural inspection and cryptographic verification separately.
- [ ] **P11.f** If a Cargo subcommand proves useful, provide `cargo-rusroid` and document `cargo rusroid`. Keep the standalone command usable.
- [ ] **P11.g** Build the Expense Tracker using only the public API and documentation. Store an amount in integer minor units, assign a category, show a filtered total and reopen persisted records. If a general operation is missing, define and test it in the shared API before using it.

**Exit criteria.** A clean WSL2 environment completes project creation, editing, preview, offline build and inspection. Both sample applications use the same framework revision. A developer can update the framework without overwriting application-owned files. The CLI never silently uninstalls or publishes an app.

### P12 — Release candidate and compatibility review

**Objective.** Turn each supported feature into a claim that another developer can reproduce.

- [ ] **P12.a** Run the compatibility suite on API 24, an intermediate release, API 35 and the recent stable release selected at test time. Record actual configurations and any overlap.
- [ ] **P12.b** Include a physical ARM64 phone and an emulator. Test the launcher, Back, rotation, keyboard, dark mode, large type, right-to-left layout, TalkBack and offline use.
- [ ] **P12.c** Generate valid and invalid models, mixed Unicode, repeated actions and corrupt files from recorded seeds. Preserve every failing seed as a regression fixture.
- [ ] **P12.d** Review source dependencies, lockfile, bundled assets, logs, manifest permissions and recovery behavior. Exclude private signing material from source archives.
- [ ] **P12.e** Rebuild the 0.1 counter and upgrade a separate client project between two Rusroid revisions. Record changes to API calls, saved data and package contents.
- [ ] **P12.f** Freeze the supported scope. Publish known limits, untested device configurations and a list of experimental features.

**Exit criteria.** No unresolved installation or launch blockers, unexplained data loss or critical validation failures remain in the supported scope. The compatibility matrix includes evidence for every advertised configuration.

### P13 — Framework release and application distribution

The framework source release and the distribution of a production Android app have different requirements. Track them independently.

#### P13.a Framework source release

- [ ] Prepare the versioned archive, lockfile, quickstart, public API reference, sample applications, changelog, migration guide, limitations and checksums.
- [ ] Test a fresh extraction and build both applications offline. Label every bundled demo APK and its signing limitations.
- [ ] Record the owner’s license and visibility decisions before public distribution. Preparing the release does not publish it.

#### P13.b Signing and application updates

- [ ] Retain the experimental signer for disposable demonstrations. Its variable-time implementation has not received an independent production review.
- [ ] Define how a release identity is protected, accessed, backed up and recovered. Keep release credentials outside the prototype.
- [ ] If the strict toolchain constraint remains and no reviewed solution exists, leave production signing unavailable. Continue to deliver deterministic unsigned artifacts.
- [ ] If a trusted external signing process is approved later, expose it as a separate release operation. Document any resulting dependency explicitly.
- [ ] Test an update with a compatible signing identity, the same application ID and an increased version code. Confirm that records survive. Record rejection of an incompatible identity.

#### P13.c Google Play distribution

- [ ] Plan Android App Bundle generation separately from APK generation. Define the base module layout, protobuf manifest and resources, bundle metadata and upload-signing workflow.
- [ ] Validate generated device packages with independent bundle tooling and repeat the installation suite.
- [ ] Recheck the current target API, developer verification, data declarations and signing requirements before a submission. The original sample’s target API is a historical setting.

**Exit criteria.** The framework source is reproducible within its declared scope. Mark app distribution complete only for a verified delivery channel with a tested update path. A pending distribution decision remains visible in the release notes.


## Research tracks

Run each research project as a small, isolated experiment. Define the question, reference implementation, measurement and stopping condition before starting. Adopt a result only after it improves a documented use case without breaking the dependency or safety contract.

### R1 General-purpose rendering

**Start after P05.** Determine where custom drawing improves a real screen enough to justify maintaining a renderer.

1. Implement a safe Rust layout calculator on the host. Test rectangles for fixed sizes, padding, rows and columns.
2. Generate an Android custom View that uses Canvas to draw rectangles, text and a progress indicator. Record the remaining dependence on platform graphics and fonts.
3. Add clipping, hit testing, focus, input, accessible semantics, display scaling and redraw regions.
4. Compare the same screen using built-in Views. Measure frame time, memory, package size, text quality and accessibility.
5. If a software rasterizer is still useful, prototype a host-only pixel buffer. Measure the cost of getting pixels onto an Android display before expanding the experiment.

**Adoption criterion.** Use custom drawing for specific components only when the measured improvement justifies the maintenance cost. Retain platform text controls if editing or accessibility regresses.

### R2 General Rust execution

**Start after P03 and P04.** Determine how much developer-defined logic can run on the phone within the current build constraints.

| Approach | Smallest useful proof | Main cost |
|---|---|---|
| Typed expressions compiled to DEX | Calculate a percentage and select a label | Only explicitly supported operations can run |
| Restricted function language | Parameters, local variables, conditionals, bounded loops and return values | Parser, type checker and diagnostics need maintenance |
| Rust compiler backend | Compare one pure numeric Rust function on host and phone | Compiler internals, ownership, memory layout, panics and runtime compatibility |
| Native Rust library | Separate feasibility review if authorized | Native tooling and foreign interfaces may conflict with the current constraints |

**First experiment.** Compile `completed * 100 / goal` through the typed expression model. Define behavior for a zero goal, negative values, integer overflow and rounding. Compare 1,000 deterministic input pairs against a host reference. Include boundary values and record mismatches.

**Adoption criterion.** Stabilize only the operations with documented semantics and matching outputs. Claims of general Rust support require separate evidence for references, ownership, allocation, traits, panic behavior and standard library calls.

### R3 Independent Android tooling

**Start after P11.** Measure whether additional first-party tools materially simplify setup or improve diagnostics.

- Start with read-only package inspection and template validation. Measure correctness against independent readers.
- Evaluate resource compilation, bundle generation and optional device transport as separate projects. Preserve platform authorization and explicit device selection.
- Document the maintenance cost and supported format versions. A complete native SDK or NDK replacement is outside the current DEX pipeline.

**Adoption criterion.** Retain a new tool when it improves a measured developer workflow and passes the relevant compatibility suite.

## Quality and release criteria

### Test schedule

| Frequency | Checks | Evidence |
|---|---|---|
| Every source change | Formatting, frozen build, unit tests and dependency audit | Exact commands, revision and result |
| Every compiler change | Model fixtures, DEX and manifest checks, negative cases and event traces | Normalized diff and any failing seeds |
| Every package change | Clean rebuild, ZIP integrity, independent signature verification and a deliberately altered copy | Digests and verifier output |
| Every Android behavior change | Minimum and recent Android smoke tests | Device, API, action, expected result and actual result |
| Every milestone | Complete user journey, accessibility checks and recovery cases | Signed-off checklist and open defects |
| Release candidate | Fresh install, framework upgrade, app update if supported, offline use, performance and permissions | Versioned report and release decision |

### Performance measurements

- **Build time.** Report cold and warm builds separately. Time Rust compilation, model generation, packaging and temporary key generation independently. Key generation varies across runs.
- **Package size.** Compare the same example under the same settings. Break out DEX, assets and signing overhead. The original 5,270-byte counter is a reference for that sample alone.
- **Startup.** Record the median and slowest of ten comparable cold launches on the same device. Measure warm resume separately.
- **Interaction.** Run the same scroll and animation workload at a recorded display refresh rate. Compare slow frames, peak memory and response to input.
- **Review threshold.** Investigate a repeatable regression above 10% under controlled conditions. This proposed trigger is a review rule, not a measured performance result.

### Risk register

| Risk | Early indication | Response |
|---|---|---|
| A valid-looking APK fails at runtime | ART rejects a method | Reduce the failing fixture and correct its instructions or signature |
| Preview and phone disagree | Same action yields different state | Compare the typed model with an independent expected trace |
| New features corrupt unrelated output | One added string changes an unrelated reference | Use named symbols and checked relocation |
| Maintenance grows faster than app support | Format work repeatedly blocks ordinary features | Narrow the documented subset and record unsupported cases |
| Records disappear | A failed write or migration leaves an empty collection | Preserve the last valid copy and test recovery |
| A developer uses the demo signer for updates | An update is rejected or real credentials enter the sample workflow | Isolate the signer and keep production identity handling separate |
| Device behavior differs from the emulator | Layout or lifecycle errors appear only on hardware | Add the affected configuration to the test matrix |
| Applications depend on compiler internals | A new use case requires edits to generated code | Reproduce it in the second app and extend the public API deliberately |
| Research delays the offline framework | Core milestones depend on an unfinished renderer or backend | Keep R1–R3 independent until their adoption criteria are met |

### Completion checklist for every phase

- [ ] Document supported inputs, behavior, failure modes and known limits.
- [ ] Run successful, invalid-input and applicable recovery tests.
- [ ] Run `cargo fmt --check`, `cargo test --frozen` and `cargo tree --frozen`.
- [ ] Confirm zero external crates, no project-owned unsafe code and no undeclared build tools.
- [ ] Attach Android results for any change to generated behavior.
- [ ] Preserve the smallest reproducible fixture for each fixed defect.
- [ ] Update examples and migration guidance when a public API or CLI changes.
- [ ] Keep untested claims marked pending. Record the evidence required to close them.

## Decisions and implementation queue

### Proposed decisions

| ID | Decision | Revisit when |
|---|---|---|
| D-01 | Use DEX and platform Views as the default backend | A renderer or execution experiment demonstrates a measurable improvement |
| D-02 | Keep the original counter as a compatibility fixture | An intentional breaking release includes a migration path |
| D-03 | Support Linux and WSL2 as the first build hosts | The native Windows linker and temporary signing workflow have been verified |
| D-04 | Use Study Planner as the main application and Expense Tracker as the reuse test | A second independent implementation exposes a better test of the public API |
| D-05 | Keep demo signing disposable | An independent production signing review is complete |
| D-06 | Set delivery dates after the first device test | Device results and engineering capacity are available |
| D-07 | Introduce a first-party library target and separate client fixtures | P02 demonstrates another structure with equal isolation and simpler offline builds |

### Milestone reviews

| Review | Demonstration | Question to answer |
|---|---|---|
| P00–P03 | Original counter and a Unicode example | Can the compiler add a widget without a developer recalculating offsets? |
| P04–P06 | Multiple state values, a form and Urdu labels | Can a developer define a complete accessible form through the public API? |
| P07–P09 | Offline planner, recovery and a large list | Do data and navigation remain consistent after interruption? |
| P10 | A separate sample for each enabled capability | Does removing the feature also remove unnecessary permissions? |
| P11–P13 | Independent client, clean build and upgrade | Can another developer build and maintain an application from the documentation? |

### First implementation queue

| Order | Ticket | Smallest useful result |
|---|---|---|
| 1 | P00.a | Versioned baseline report with artifact identity and host results |
| 2 | P00.b | First install and launch result for the exact bundled APK |
| 3 | P00.c | Minimal failing fixture and correction if a defect is found |
| 4 | P00.d | Completed device report for minimum and recent Android |
| 5 | P01.b | Test proving invalid commands fail with a nonzero exit code |
| 6 | P01.f | Repeatable clean-project test for the unsigned APK |
| 7 | P02.a | Typed identifiers and a normalized model for the original counter |
| 8 | P02.g | Standalone consumer fixture using documented public imports |

The host baseline and API 33 results are recorded. **P00.b** remains open for API 24 and recent Android. Review the single-screen P02 implementation and proceed to the checked writer in P03.a. Complete the remaining tasks in each phase before closing it.

### Progress report template

```markdown
### PXX — Milestone name

- Status — Planned / In progress / Blocked / Verified
- Source revision and date —
- Expected user-visible result —
- Changed files —
- Host commands and results —
- Unsigned artifact digest —
- Device model, Android API and test IDs —
- Expected and actual behavior —
- Unresolved failures and limitations —
- Decision and next task —
```

## Engineering references

These references describe the formats and platform behavior used in the plan. Check policy and distribution requirements again at release time.

- **Bytecode and packaging** — [DEX file format](https://source.android.com/docs/core/runtime/dex-format), [Dalvik bytecode](https://source.android.com/docs/core/runtime/dalvik-bytecode), [APK Signature Scheme v2](https://source.android.com/docs/security/features/apksigning/v2), [APK signature verification](https://developer.android.com/tools/apksigner).
- **Views and resources** — [Edge-to-edge layout](https://developer.android.com/develop/ui/views/layout/edge-to-edge), [Property animation](https://developer.android.com/develop/ui/views/animations/prop-animation), [Custom Android Views](https://developer.android.com/develop/ui/views/layout/custom-views/custom-components), [Android resources](https://developer.android.com/guide/topics/resources/providing-resources).
- **Lifecycle and storage** — [Activity lifecycle](https://developer.android.com/guide/components/activities/activity-lifecycle), [Saving UI state](https://developer.android.com/topic/libraries/architecture/saving-states), [App-specific storage](https://developer.android.com/training/data-storage/app-specific).
- **Platform capabilities** — [Runtime permissions](https://developer.android.com/training/permissions/requesting), [Network operations](https://developer.android.com/develop/connectivity/network-ops/connecting).
- **Signing and distribution** — [App signing](https://developer.android.com/studio/publish/app-signing), [Android App Bundles](https://developer.android.com/guide/app-bundle), [Target API requirements](https://developer.android.com/google/play/requirements/target-sdk), [Developer verification](https://developer.android.com/developer-verification).
- **Rust toolchain and device testing** — [Cargo build flags](https://doc.rust-lang.org/cargo/commands/cargo-build.html), [Rust unsafe code lint](https://doc.rust-lang.org/stable/nightly-rustc/rustc_lint_defs/builtin/static.UNSAFE_CODE.html), [Android targets in Rust](https://doc.rust-lang.org/nightly/rustc/platform-support/android.html), [Android Debug Bridge](https://developer.android.com/tools/adb).
