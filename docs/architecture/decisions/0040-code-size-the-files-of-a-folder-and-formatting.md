---
status: "draft"
date: "2026-12-11"
note: "From issue #180 and the plan v12 of issue #177. Measured on a copy of main at 0.163.8 (31f37065) with rustfmt 1.11.0 and clippy 0.1.100 of Rust 1.100.1. Each row of the decision table holds a default until the user chooses."
sources:
  - "AGENTS.md (Code)"
  - "tests/code_size.rs, clippy.toml, Cargo.toml [lints.clippy]"
  - "../../milestones/structural-refactor.md (phase 4)"
  - "ADR 0028 (a core that decides and a runtime that does)"
---

# 0040 Code size, the files of a folder, and formatting

## Context

The `Code` section of `AGENTS.md` limits a source file to 300 lines and a function to 70.
`tests/code_size.rs` counts raw lines: each line of a file, and each line from the signature of a
function to its last brace. Clippy (`too_many_lines = 70`) counts the lines of a function without
blank lines and comments. The code has never been formatted with `rustfmt`: 5,736 lines of the
non-test files of `src/` are longer than 100 columns, the longest 404, and the code fits the limits
only because it is not formatted.

Phase 4 of the [structural refactor](../../milestones/structural-refactor.md) formats the code and
limits the number of files in a folder. Formatting makes the code longer. Before it starts, this
record decides how the size is counted, the width, the limit of a folder, which tool is pinned, and
where the format check runs.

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

Folders of `src/` with more than 20 non-test `.rs` files: `src/core/app` 160, `src/runtime` 58,
`src/core/ui` 50, `src/core` 43, `src/text/markdown` 34, `src/text` 31, `src/setup/config` 28. The
largest folders below them hold 18 (`src/lsp`) and 16 (`src/session`, `src/core/editor`).

CI already runs Rust 1.100.1 on `main` (the job `lint` of 31f37065).

## Options

| Decision | Options | Default | What the numbers say |
| -------- | ------- | ------- | -------------------- |
| How the 300-line limit counts | Raw lines; lines of code | Lines of code | Raw lines put 145 files over the limit, more than about 100; lines of code put 56. Clippy already counts a function without blank lines and comments, so both limits then count the same way. |
| Width | 100, no `rustfmt.toml`; another width in a `rustfmt.toml` at the root | 100 | Width 120 puts 32 files over the limit, not 56, but needs a `rustfmt.toml` and differs from each other Rust project. |
| Files in one folder | A number | 20 non-test `.rs` files | 7 folders are above 20 and go into the baseline; the next folder holds 18. |
| What is pinned | `rustfmt` only; the whole toolchain in `rust-toolchain.toml` | `rustfmt` only, of Rust 1.100.1 | CI goes on with the newest stable compiler and clippy, as today; only the formatting stays fixed. |
| Where the format check runs | CI only; also in `cargo test` | CI, and a script of `.githooks/` that runs it by hand | `cargo test` would fail on each machine without the pinned `rustfmt`. |

The pinned version is a recent stable release, not the `rust-version = "1.89"` of `Cargo.toml`.

## Decision

Proposed, not accepted: the defaults of the table, until the user chooses one option in each row.
With the defaults:

- The code-size check shall count lines of code: a non-test file of `src/` shall have at most 300,
  and a function at most 70.
- A folder of `src/` shall hold at most 20 non-test `.rs` files. If a folder holds more, then its
  number in `tests/folder-limits-baseline.toml` shall only go down.
- The code shall have the default format of `rustfmt`, width 100, with no `rustfmt.toml`.
- CI shall check each file of `src/`, `tests/` and `build.rs` that is not in
  `tests/unformatted-files.txt` with `rustfmt` of Rust 1.100.1: the output of
  `rustfmt --edition 2024 --emit stdout` for the file shall equal the file.
- If the pinned `rustfmt` is missing, then the script of `.githooks/` shall fail and name the
  command that installs it.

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
- Refactor 4.2: a test fails when a folder of `src/` gets a 21st non-test file, or when a number of
  `tests/folder-limits-baseline.toml` is above the files of its folder.
