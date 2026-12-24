---
status: "draft"
date: "2026-12-23"
note: "Auto-approved for the final review of the user: the word of the user of 2026-12-23 is that nothing waits for the user before the acceptance. Step C0 of the plan of real boundaries (#177); D3 (a crate below the core) and D4 (the top folder `crates/`) taken with their defaults on the word of the user of 2026-12-23. It changes the layers of ADR 0045 and the crates of #191; see Consequences."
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

zendo is one crate. 15 of its top modules form one dependency cycle, and only checks of the source
text hold the boundary of ADR 0028: a wrong `use` builds. The libraries name `core` mostly for the
plain types of `core::shared`. #191 and ADR 0045 put text and core in one crate.

A build today (method in Verification); one crate rebuilds whole, so the rows differ by noise:

| One-line edit in | `cargo check` | `cargo nextest run --no-run` |
| ---------------- | ------------: | ---------------------------: |
| `src/text`       | 10.8 s        | 53.4 s                       |
| `src/core`       | 10.6 s        | 54.3 s                       |
| `src/runtime`    | 11.6 s        | 62.0 s                       |

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. One crate and source checks (today) | No move | A wrong dependency builds |
| B. Core with text, runtime, demo (#191) | Fewer crates | The libraries of the runtime depend on the whole core |
| C. Base, core, runtime, root, demo (D3) | The libraries depend on base; the cycle breaks | One more crate; an edit in base rebuilds everything |
| D. One crate for each pillar | The compiler checks the pillars | 56 of 139 files of `core/app` touch two pillars |

## Decision

Option C, a proposal for the review of the user. D is decided again after the seams.

### Layers

| Crate | Holds | Normal dependencies |
| ----- | ----- | ------------------- |
| `zendo` (root) | `main`, the mocks, `setup::doctor`, the build values, re-exports, `tests/` | every crate |
| `zendo-runtime` | all IO: `runtime` with `Driver`, the libraries, `docs`, `setup` without doctor, the IO of the clipboard | core, base |
| `zendo-core` | `core` without `shared`, `responsiveness` | base |
| `zendo-base` | `core::shared`, `text` without IO, `keys`, the view cache, `Setting` | none |
| `zendo-tea-demo` | `tea_demo` | none |
| `zendo-checks` | `tests/governance` | none |
| `zendo-test-support` | the test folder and the shared test helpers; never shipped | none |

The crates shall live in `crates/<name>/`, each with only the normal zendo dependencies of its
row; any crate may take `zendo-test-support` as a dev-dependency. `zendo-base` and `zendo-core`
shall have no direct normal dependency on an IO crate (U6 of #191), such as `tokio` or `rustix`.

### Version and build values

The version of the root package shall stay the one version of zendo. A member crate shall have the
version `0.0.0` and `publish = false`, and shall not read `CARGO_PKG_VERSION` or a build value
(`ZENDO_COMMIT`, `ZENDO_DIRTY`, `ZENDO_SRC`, `ZENDO_DEV_BUILD`, `ZENDO_RELEASE`). The root shall read
them and pass them down: to the runtime at start, and to the core in `Machine`, the facts that
`init` takes (CORE-6).

### Visibility

- An item shall be `pub(crate)` or narrower unless a crate above names it.
- The public interface of `zendo-core` shall be what the runtime calls (C4): `init`, `update`,
  the subscriptions, the view, the wake, read-only queries, and the value types of `Msg`, `Cmd`
  and the config. A model stays opaque (ADR 0048). The tests of the runtime build the app through
  `init`.
- If the interface needs more than about a quarter of the 784 `pub(crate)` lines of the core
  (non-test, without `shared` and the view cache), then the move shall stop for the user.
- The root `lib.rs` shall re-export each moved module under its old name, and `zendo-core` shall
  re-export `shared`, so that the paths of `tests/` stay. A re-export shall name a module, never a
  glob (#304).

### Tests

- A unit test shall stay beside its code and may use its crate, the crates below, and
  `zendo-test-support`. A test that uses a higher layer today shall move up to the crate of that
  layer or to the root `tests/` in step C1.
- The integration tests and the snapshots shall stay in the root `tests/`, beside the mocks
  (`CARGO_BIN_EXE_*` serves one package).
- The checks shall run from `zendo-checks` in the root `cargo test` and read `src` and
  `crates/*/src`.

### The standard library

`zendo-base` and `zendo-core` shall each have a `clippy.toml` with
`disallowed-methods` and `disallowed-types` for the file system, processes, threads, the clock
(also `chrono`), the environment, the network and the standard streams. Clippy reads only the
nearest `clippy.toml`, so each crate file shall repeat the root keys; a check compares them.

The lists bind the tests of base and core too, with no `allow`: such a test shall reach the clock,
the environment and the files only through `zendo-test-support`, which has no list.

## Consequences

- **ADR 0045** gets a draft revision: a layer below the core, `shared` out of the core, and its
  folders (`src/core/<pillar>/`, `src/runtime/platform/`) and `pillars.rs` paths under `crates/`.
- **#191**: text, `keys` and `shared` go to base; of `text::clipboard`, base keeps `base64` and
  `osc52`; `docs::delta` stays in `docs` (no core file names it); `zendo-test-folder` becomes
  `zendo-test-support`; this record is its "ADR 0047"; C0 to C7 replace P1 to W4.
- **ADR 0041** stays: a commit raises only the root version, which `release-check.sh` reads.
- An edit in base rebuilds every crate, one in the runtime not the core. After C2, CI makes one
  cold build per cache key.
- The root package keeps the name `zendo` and its binaries: the install commands and scripts stay.
- The `include_str!` paths, the lists, the scripts and `src/testing/waits.rs` in `AGENTS.md`
  follow each move. The project structure gains `crates/` (D4); C2 shows the diff.
- A source check that the compiler or clippy replaces goes, each with a planted mistake as proof
  (D5, C6). The app graph checks links inside the core and stays.
- Limitations: a call that no list names passes clippy; IO crates come in through dependencies
  (F9); crates do not make the core smaller.

## Verification

- `cargo metadata` shows the dependencies of the layer table, no IO crate in base and core, and
  `zendo-test-support` only as a dev-dependency.
- A planted `use` of a higher crate fails the build; a planted `std::fs::read` in base and in core
  fails `cargo clippy --all-targets -- -D warnings`.
- `zendo-checks` finds no `env!` or `option_env!` of `CARGO_PKG_VERSION` or a build value under
  `crates/`.
- Each step runs the same tests as before, except the checks that C6 removes with their proof.
- Build time: own target, `CARGO_INCREMENTAL=0`, warm; change one string literal in
  `src/text/answers.rs`, `src/core/app/chat.rs`, `src/runtime/docs/large_save.rs`; time
  `cargo check`, then `cargo nextest run --no-run`; best of three. Measured 2026-12-23 on 64
  shared, busy cores (load 9 to 51): approximate. C7 repeats it on the moved paths here.
