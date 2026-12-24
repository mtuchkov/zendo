---
status: "draft"
date: "2026-12-23"
note: "Auto-approved for the final review of the user: the word of the user of 2026-12-23 is that nothing waits for the user before the acceptance. Step C0 of the plan of real boundaries (#177); D3 (a crate below the core) and D4 (the top folder `crates/`) taken with their defaults on the word of the user of 2026-12-23. It changes the layers of ADR 0045 and the crates of #191; see Consequences. The rules of the test-only items and of the tests that start a program came with step C3, 2026-12-24, on the same word; the version from `main`, the build values in doctor, the files in memory of the tests of the core, the end of the guard of the layers and the timings of C5 came with step C5, 2026-12-24, on the same word; the own keys of base and their seam in the runtime came with step K1, 2026-12-24, on the same word."
sources:
  - "The user, 2026-12-23: the plan of real boundaries, decisions D3, D4, D5 and D7; nothing waits for the user before the acceptance"
  - "#191 (the plan of the workspace, findings F1 to F11, decisions U1 to U8)"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0041-versions-on-release-tags-and-a-branch-up-to-date-with-main.md"
  - "0045-pillars-over-a-shared-platform.md"
  - "0048-opaque-modules-and-decisions-with-their-data.md"
  - "../../zendo/internals/core-and-runtime.md (CORE-1, CORE-3, CORE-6, CORE-8)"
---

# 0049 Crates by layer, with a base below the core

## Context

zendo is one crate. 15 of its top modules form one cycle, and only source checks hold the boundary
of ADR 0028: a wrong `use` builds. The libraries name `core` mostly for `core::shared`.

A one-line edit rebuilds the whole crate. Method (C0 details): own target, `CARGO_INCREMENTAL=0`,
warm; one literal changed; best of three of `cargo check` and `cargo nextest run --no-run`; a busy
machine; one crate at C0, the crates at C5:

| One-line edit in | check, C0 | no-run, C0 | check, C5 | no-run, C5 |
| ---------------- | --------: | ---------: | --------: | ---------: |
| `text`           | 10.8 s    | 53.4 s     | 9.7 s     | 32.8 s     |
| `core`           | 10.6 s    | 54.3 s     | 7.2 s     | 28.1 s     |
| `runtime`        | 11.6 s    | 62.0 s     | 3.4 s     | 19.2 s     |

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. One crate and source checks (today) | No move | A wrong dependency builds |
| B. Core with text, runtime, demo (#191) | Fewer crates | The runtime libraries need the whole core |
| C. Base, core, runtime, root, demo (D3) | The libraries depend on base; the cycle breaks | One more crate; an edit in base rebuilds every crate |
| D. One crate for each pillar | The compiler checks the pillars | 56 of 139 files of `core/app` touch two pillars |

## Decision

Option C, a proposal for the review of the user. D is decided again after the seams.

### Layers

| Crate | Holds | Normal dependencies |
| ----- | ----- | ------------------- |
| `zendo` (root) | `main`, the mocks, `setup::doctor`, the build values, re-exports, `tests/` | every crate |
| `zendo-runtime` | all IO: `runtime`, the libraries, `docs`, `setup` without doctor, the clipboard IO | core, base |
| `zendo-core` | `core` without `shared`, `responsiveness` | base |
| `zendo-base` | `core::shared`, `text`, `keys`, `testing` | none |
| `zendo-tea-demo` | `tea_demo` | none |
| `zendo-checks` | `tests/governance` | none |
| `zendo-test-support` | the test folder and the shared test helpers; never shipped | none |

The crates shall live in `crates/<name>/`, each with only the normal zendo dependencies of its
row; any crate may take `zendo-test-support` as a dev-dependency. `zendo-base` and `zendo-core`
shall have no direct normal dependency on an IO crate (U6 of #191). Base shall have no crate of
the terminal (crossterm, rustix, mio, signal-hook) in its tree on any target (K1): its keys and
mouse events are its own types; one function of the runtime converts those of crossterm and drops
the state of the keypad and lock keys, which nothing reads. `libc`, which `sha2` brings on
aarch64, is no terminal.

### Version and build values

The version of the root package shall stay the one version of zendo. A member crate shall have the
version `0.0.0` and `publish = false`, and shall not read `CARGO_PKG_VERSION` or a build value
(`ZENDO_*` of `build.rs`). The root shall read them and pass them down: to the runtime at start
(`main` gives the version to each service), and to the core in `Machine` (CORE-6).
The build values are in `setup::doctor::version`.

### Visibility

- An item shall be `pub(crate)` or narrower unless a crate above names it.
- The public interface of `zendo-core` shall be what the runtime calls (C4): `init`, `update`,
  the subscriptions, the view, the wake, read-only queries and the value types of `Msg`, `Cmd` and
  the config; a model stays opaque (ADR 0048).
- The root shall re-export each moved module by name, never a glob (#304), and a crate shall keep
  the module paths of the root, so that the paths of `tests/` stay.

### Tests

- A unit test shall stay beside its code and may use its crate, the crates below, and
  `zendo-test-support`; a test that uses a higher layer moves up (C1).
- The integration tests and the snapshots shall stay in the root `tests/`.
- The checks shall run from `zendo-checks` in the root `cargo test`.
- A crate shall have no test-only item that a crate above needs: a budget count is always on (it
  is no state); a test helper for its types is in its module `testing`, behind its feature
  `testing`, which only a dev-dependency turns on (`core::app::testing`, `atomic::meet_halfway`);
  a shipped enum has no test-only variant.
- A test of the core keeps its files in memory (`docs::fake_disk`).
- A test that starts a program, such as `git` or `sh`, shall be in the root `tests/`.

### The standard library

The `clippy.toml` of `zendo-base` and of `zendo-core` shall each forbid the files, processes,
threads, the clock (also `chrono`), the environment, the network and the standard streams, also
in their tests, with no `allow`: a test reaches them only through `zendo-test-support`. The file
of the core shall also forbid the terminal (crossterm, ratatui), which only the core reaches
(Layers). Each file shall repeat the root keys.

## Consequences

- **ADR 0045** gets a draft revision: a layer below the core, its pillars under `crates/`.
- **#191**: base takes text, `keys` and `shared`; C0 to C7 replace P1 to W4.
- **ADR 0041** stays: only the root has a version.
- The paths in the code, the checks and `AGENTS.md` follow each move; the project structure gains
  `crates/` (D4).
- A source check that the compiler or clippy replaces goes with a planted mistake as proof (D5,
  C6); the app graph stays. The guard of the layers went at C5: `workspace.rs` checks the layer
  table in `cargo metadata`.
- Limitations: a call that no list names passes clippy.

## Verification

- `cargo metadata` shows the dependencies of the layer table, no direct normal dependency on an IO
  crate in base and core, and `zendo-test-support` only as a dev-dependency.
- `cargo tree --target all` of base holds no crate of the terminal (Layers) on any target,
  `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin` and `aarch64-unknown-linux-gnu` too.
- A planted `use` of a higher crate fails the build; a planted `std::fs::read` in base or core
  fails clippy.
- `zendo-checks` finds no read of the version or a build value under `crates/`.
- Each step runs the same tests as before.
- Build time: C7 repeats the method of the Context on the moved paths.
