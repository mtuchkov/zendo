---
status: "draft"
date: "2026-12-23"
note: "Auto-approved for the final review of the user: the word of the user of 2026-12-23 is that nothing waits for the user before the acceptance. Step C0 of the plan of real boundaries (#177); D3 (a crate below the core) and D4 (the top folder `crates/`) taken with their defaults on the word of the user of 2026-12-23. It changes the layers of ADR 0045 and the crates of #191; see Consequences. The rules of the test-only items and of the tests that start a program came with step C3, 2026-12-24, on the same word; the version from `main`, the build values in doctor, the files in memory of the tests of the core, the end of the guard of the layers and the timings of C5 came with step C5, 2026-12-24, on the same word; the own keys of base and their seam in the runtime came with step K1, 2026-12-24, on the same word; the end of the source checks that the compiler and clippy replace (C6), the bans that clippy took over from them, and the timings of C7 came with steps C6 and C7, 2026-12-24, on the same word; the platform crate below the runtime pillars (principle 9 of the user, 2026-12-24) came with step P1, 2026-12-25, on the same word; the end of the five limits of the doc-test and forbid checks, and the refusal of code from outside `src`, came with part 1 of step R1, 2026-12-25, on the same word; the end of the seven forms that its review found came with the fixes of that review, and the rules on the structure of a rule of a macro came with the reviews after it, 2026-12-25, on the same word."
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

A one-line edit rebuilds the whole crate. Best of three of `cargo check` and `cargo nextest run
--no-run` on a busy machine (method in the C0 details):

| One-line edit in | check, C0 | no-run, C0 | check, C7 | no-run, C7 |
| ---------------- | --------: | ---------: | --------: | ---------: |
| `text`           | 10.8 s    | 53.4 s     | 11.1 s    | 34.8 s     |
| `core`           | 10.6 s    | 54.3 s     | 8.0 s     | 29.1 s     |
| `runtime`        | 11.6 s    | 62.0 s     | 4.2 s     | 21.5 s     |

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. One crate and source checks (today) | No move | A wrong dependency builds |
| B. Core with text, runtime, demo (#191) | Fewer crates | The runtime libraries need the whole core |
| C. Base, core, runtime, root, demo (D3) | The libraries depend on base; the cycle breaks | One more crate; an edit in base rebuilds every crate |
| D. One crate for each pillar | The compiler checks the pillars | 56 of 139 files of `core/app` touch two pillars |

## Decision

Option C. D is decided again after the seams.

### Layers

| Crate | Holds | Normal dependencies |
| ----- | ----- | ------------------- |
| `zendo` (root) | `main`, the mocks, `setup::doctor`, the build values, re-exports, `tests/` | every crate |
| `zendo-runtime` | IO: `runtime`, the libraries, `docs`, `setup` without doctor, the clipboard IO | platform, core, base |
| `zendo-platform` | `runtime::platform` and `atomic`: the event loop, the executor, the file layer; it names neither the core nor a pillar | base |
| `zendo-core` | `core` without `shared`, `responsiveness` | base |
| `zendo-base` | `core::shared`, `text`, `keys`, `testing` | none |
| `zendo-tea-demo` | `tea_demo` | none |
| `zendo-checks` | `tests/governance` | none |
| `zendo-test-support` | the test folder and the shared test helpers; never shipped | none |

The crates shall live in `crates/<name>/`, with only the normal zendo dependencies of their row; any
crate may take `zendo-test-support` as a dev-dependency. `zendo-base` and `zendo-core` shall have no
direct normal dependency on an IO crate (U6 of #191). Base shall have no crate of the terminal
(crossterm, rustix, mio, signal-hook) in its tree on any target (K1): its keys and mouse events are
its own types; one function of the runtime converts those of crossterm and drops the state of the
keypad and lock keys, which nothing reads. `libc`, which `sha2` brings on aarch64, is no terminal.

### Version and build values

The version of the root package shall stay the one version of zendo. A member crate shall have the
version `0.0.0` and `publish = false`, and shall not read `CARGO_PKG_VERSION` or a build value
(`ZENDO_*` of `build.rs`). The root shall read them and pass them down: to the runtime at start
(`main` gives the version to each service), and to the core in `Machine` (CORE-6).

### Visibility

- An item shall be `pub(crate)` or narrower unless a crate above names it.
- The public interface of `zendo-core` shall be what the runtime calls (C4): `init`, `update`,
  the subscriptions, the view, the wake, read-only queries and the value types of `Msg`, `Cmd` and
  the config; a model stays opaque (ADR 0048).
- The root shall re-export each moved module by name, never a glob (#304), and a crate shall keep
  the module paths of the root.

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
threads, the clock (also `chrono`), the environment, the network and the standard streams, also in
their tests: a test reaches them only through `zendo-test-support`. The file of the core shall also
forbid the terminal (crossterm, ratatui). Their `lib.rs` shall forbid, in the lib, the only target
of these crates, with no doc tests, the lints of the bans and of the stream macros, so no `allow`
turns one off; a test may print. Each file shall repeat the root keys.

## Consequences

- **ADR 0045** gets a draft revision: a layer below the core, its pillars under `crates/`.
- **#191**: base takes text, `keys` and `shared`; C0 to C7 replace P1 to W4.
- The paths in the code, the checks and `AGENTS.md` follow each move; the project structure gains
  `crates/` (D4).
- C6 removed each source check that the compiler or clippy replaces, with a planted mistake as
  proof (D5); the app graph stayed until ADR 0051.
- Limitations: a call that no list names passes clippy. The stream lints read the outermost macro
  call, so a print macro inside a local `macro_rules!` passes. CI lints only unix targets, so code
  under `cfg(not(unix))` gets no lint; the two such blocks of base (`lsp/position.rs`) only convert
  paths to bytes and back. The checks of the source read only the Rust files of `src`, so the checks
  of base and the core deny, by rules on tokens stricter than rustc and rustdoc: `include` in
  `include!`, a `use`, a `macro_rules!` or the arguments of a macro call; a `#[path]` out of `src`
  or to a file that is not `.rs`; a doc form that can hold a doc test, also in the unit tests; and,
  in a rule of a macro, a `#` or a `!` that a metavariable can join to what the rule gets, a
  repetition whose separator is several tokens (`=>`, `::`, a lifetime), which these rules do not
  read, and a `macro_rules!` inside a rule. A token check does not see what a macro of another crate
  or a proc macro writes. `include_str!` and `include_bytes!` stay: they carry data, no tokens (the
  keymaps, the syntaxes and the prompts).
- Limitations of the tests: the guard of the unit tests that start a program
  (`no_unit_test_below_the_runtime_starts_a_program` in `external_programs.rs`) does not read the
  unit tests of `zendo-runtime`, while some of them start a program and need an item that only the
  crate reaches; it reads the text of a test, so a test that starts a program only through the code
  under test, such as `clipboard_tests.rs` of the platform, is not seen.

## Verification

- `workspace.rs` reads the layer table and the dependency rules above in `cargo metadata`, and
  the tree of base in `cargo tree --target all`.
- A planted `use` of a higher crate fails the build; a planted `std::fs::read` in base or core
  fails clippy.
- A planted path of the core or of a runtime pillar in `zendo-platform` fails the build (E0433),
  and a planted dependency on `zendo-core` fails the layer table.
- `zendo-checks` finds no read of the version or a build value under `crates/`.
- Each step runs the same tests as before.
