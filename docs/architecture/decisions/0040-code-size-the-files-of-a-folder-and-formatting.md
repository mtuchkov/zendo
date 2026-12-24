---
status: "completed"
approved: "2026-12-13"
date: "2026-12-11"
note: "From issue #180 and the plan v12 of issue #177. Measured on a copy of main at 0.163.8 (31f37065) with rustfmt 1.11.0 and clippy 0.1.100 of Rust 1.100.1. On 2026-12-12 the user approved the defaults of the decision table in chat, with the plan of issue #177. Changed by the user on 2026-12-13: an app-wide cohesion test replaces the folder limit (issue #223). Completed with issue #210 on 2026-12-22: the list of the unformatted files is empty and gone, with its script and its check, and CI checks the format with `cargo +1.100.1 fmt --all -- --check`."
sources:
  - "AGENTS.md (Code)"
  - "tests/code_size.rs, clippy.toml, Cargo.toml [lints.clippy]"
  - "../../milestones/structural-refactor.md (phase 4)"
  - "ADR 0028 (a core that decides and a runtime that does)"
---

# 0040 Code size, the cohesion of the app, and formatting

## Context

The `Code` section of `AGENTS.md` limits a source file to 300 lines and a function to 70.
`tests/code_size.rs` counts raw lines: each line of a file, and each line from the signature of a
function to its last brace. Clippy (`too_many_lines = 70`) counts the lines of a function without
blank lines and comments. The code has never been formatted with `rustfmt`: 5,736 lines of the
non-test files of `src/` are longer than 100 columns, the longest 404, and the code fits the limits
only because it is not formatted.

Phase 4 of the [structural refactor](../../milestones/structural-refactor.md) formats the code and
checks how the code holds together. Formatting makes the code longer. Before it starts, this record
decides how the size is counted, the width, the cohesion check, which tool is pinned, and where the
format check runs.

## Measurements

A copy of `main` at 0.163.8, formatted with `cargo fmt --all`, edition 2024, no `rustfmt.toml`;
the widths 120 and 140 with `--config max_width`:

| Measure | Now | Width 100 | Width 120 | Width 140 |
| ------- | --- | --------- | --------- | --------- |
| Lines of the 714 non-test files of `src/` | 97,479 | 134,769 | 125,268 | 118,396 |
| Files above 300 raw lines | 0 | 145 | 115 | 96 |
| Files above 300 lines of code | 0 | 56 | 32 | 22 |
| Functions above 70 raw lines (`tests/code_size.rs`) | 0 | 79 | Not measured | Not measured |
| Functions that `too_many_lines` reports | 0 | 140 | Not measured | Not measured |

- A line of code is a line that is not blank and is not only a comment.
- `rustfmt` changes 1,205 of the 1,248 `.rs` files of `src/`, `tests/` and `build.rs`.
- Of the 140 reports of `too_many_lines`, 66 are in non-test files of `src/`, 40 in `*_tests.rs`
  files and 34 in `tests/`.
- Formatting adds 3 warnings of `dropping_copy_types`: `rustfmt` puts the arm `=> drop(..)` into a
  block, and the lint ignores only the bare arm.

CI already runs Rust 1.100.1 on `main` (the job `lint` of 31f37065).

## Options

| Decision | Options | Default | What the numbers say |
| -------- | ------- | ------- | -------------------- |
| How the 300-line limit counts | Raw lines; lines of code | Lines of code | Raw lines put 145 files over the limit, more than about 100; lines of code put 56. Clippy already counts a function without blank lines and comments, so both limits then count the same way. |
| Width | 100, no `rustfmt.toml`; another width in a `rustfmt.toml` at the root | 100 | Width 120 puts 32 files over the limit, not 56, but needs a `rustfmt.toml` and differs from each other Rust project. |
| Cohesion | A limit of files in a folder; a graph of the types of `src/` | The graph (the user, 2026-12-13) | A count of files says nothing of the links that COMP-2 and CORE-1 limit; the graph counts them. |
| What is pinned | `rustfmt` only; the whole toolchain in `rust-toolchain.toml` | `rustfmt` only, of Rust 1.100.1 | CI goes on with the newest stable compiler and clippy, as today; only the formatting stays fixed. |
| Where the format check runs | CI only; also in `cargo test` | CI, and a script of `.githooks/` that runs it by hand | `cargo test` would fail on each machine without the pinned `rustfmt`. |

The pinned version is a recent stable release, not the `rust-version = "1.89"` of `Cargo.toml`.

## Decision

The user chose the default of each row of the table:

- The code-size check shall count lines of code: a non-test file of `src/` shall have at most 300,
  and a function at most 70.
- The test `crates/zendo-checks/tests/governance/app_graph.rs` shall build a graph of the types of `src/` on each run.
  Its nodes are the structs, the enums and the traits outside the unit tests, and the free code of
  each module; its edges are has (a field type), uses (a type that a function names), reads (a
  field chain through `self` or a parameter, by the declared field types) and implements; its groups
  are the module, the top module of `src/` and the component of `crates/zendo-core/src/core`. Each key of
  `tests/graph-baseline.toml` shall only go down: `graph_cross_edges`, `graph_core_cross_edges`,
  `graph_split_structs` (LCOM4 > 1), `graph_foreign_reads` and `graph_core_to_io`; the TEA keys
  `tea_*` count on it what breaks COMP-1, COMP-2, COMP-4, COMP-5, COMP-7, COMP-8 and CORE-3. A key
  at 0 leaves the file and its check turns strict. `ZENDO_UPDATE_GRAPH=1` writes its metrics into
  `tests/app-graph.md` and `tests/app-graph.dot`.
- The code shall have the default format of `rustfmt`, width 100, with no `rustfmt.toml`.
- CI shall check each file of `src/`, `tests/` and `build.rs` with `rustfmt` of Rust 1.100.1:
  `cargo +1.100.1 fmt --all -- --check` shall find no file that it changes. `cargo +1.100.1 fmt`
  formats the code.
- If the pinned `rustfmt` is missing, then the check shall fail and name the toolchain that it
  needs.

## Consequences

- This record changes no rule yet. Refactor 4.1 changes the `Code` section of `AGENTS.md` and
  `tests/code_size.rs`, and adds the allowlist, the baseline and the check.
- The code grows by about 38 %, and the files above the limit get split as they are formatted. The
  allowlist lets each pull request format only the files that it touches.
- A pull request that formats one of the 3 files with `=> drop(..)` replaces the drop, or clippy
  fails.
- The pinned version changes only by hand. A new compiler or clippy can still fail CI, as today.

## Verification

- Refactor 4.1: a test of `tests/code_size.rs` counts a file with comments and blank lines by its
  lines of code, and the format check fails on a file that `rustfmt` changes.
- Refactor 4.2: tests on small sources check each edge kind, LCOM4 and the groups, and the test of
  the graph fails when a key differs from `tests/graph-baseline.toml`.
- Issue #210: `crates/zendo-checks/tests/governance/workflows.rs` checks that the list of the unformatted files, its
  script and its check are gone, and that the job `format` of CI runs
  `cargo +1.100.1 fmt --all -- --check`.
