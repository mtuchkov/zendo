---
status: draft
date: "2026-12-23"
scope: "commits 0f348056 and 8eaf3131 on refactor/pillars-platform (657c7f62..8eaf3131): the move of the platform of the runtime into src/runtime/platform (#363, ADR 0045)"
reviewer: "critic with a new context (round 1)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the platform of the runtime (round 1)

The review checks that the two commits are a pure move of the 35 platform modules of the
milestone and of `tree_tests` into `src/runtime/platform/`, that every path follows, and that the
changes of `.githooks/perf-compare.sh` and `.githooks/boyscout.sh` are right, tested, and do not
weaken the checks. Result: the move is pure and complete; three low findings, none of them blocks.
Verdict: ACCEPT.

## Scope

Reviewed: `git diff -M 657c7f62 8eaf3131` (343 files): `src/runtime/mod.rs`,
`src/runtime/platform/mod.rs`, every changed line of the moved modules, the pillar handlers,
`main`, `main_run`, `zendo-mock-panic`, `setup`, `text`, `core` doc comments, the integration
tests, the governance lists and `tests/lists-baseline.toml`, the two scripts and their tests,
`project-structure.toml`, the handoff, ADR 0035, two skills and seven specs, `tests/app-graph.md`.

Not reviewed: each line of `tests/app-graph.dot` (the `.md` was compared after the mapping
`runtime::` → `runtime::platform::`: only the order of names in a cell changed, which follows
from the new names); the PILLAR-5 gaps, which the brief leaves for guard 1.

What holds:

- Visibility: no `pub(super)` is left in any top-level module of the platform; each became
  `pub(in crate::runtime)`, the same scope. Each private module of the old runtime is
  `pub(super)` in `platform/mod.rs` (visible in `crate::runtime`, as before); each `pub` and
  `pub(crate)` module kept its visibility; `pub(super) mod steps` of `driver` became
  `pub(in crate::runtime)`, the same scope. `#[path]` children keep their `pub(super)`, whose
  parent did not change.
- `super::<pillar>::…` paths of the moved code became `crate::runtime::<pillar>::…` imports; no
  logic changed. The only changed lines that are not paths, visibility or rewrapped comments are
  R-2.
- `src/runtime` holds only `mod.rs`, `platform/` and the six pillar folders (PILLAR-1).
- `pub use crate::test_folder` is gone; `src/lib.rs` has `pub mod test_folder;` with no `cfg`,
  so `crate::test_folder` / `zendo::test_folder` is the same item. No caller names
  `runtime::test_folder` (the hits are `tea_demo::runtime::test_folder`, another module).
- No stale path: a search for `runtime::<moved module>` and `runtime/<moved module>` outside
  `.agents`, `.boyscout` and the graph finds only the intended fallbacks of the scripts, the
  pre-move fixtures of their tests, synthetic fixtures of `core_source` and `app_graph`, and R-1.
  The book names no moved path.
- `project-structure.toml`: the entry `src/runtime/platform` is word for word the one of
  `.agents/handoffs/fix-graph-parent-reads/pillars-structure.diff`, at the same place.
- No snapshot, no number of any baseline changed; `lists-baseline.toml` renames five keys only.
  The version stays 0.165.118, which VERSION.md asks for a commit that is not a release.
- The cargo filter `terminal::perf::` selects the same tests as `runtime::terminal::perf`: the
  only `mod perf` is in `terminal.rs`, and `data`, `reference`, `steps`, `user` are its children.
- `boyscout.sh` reads the table of the head at the new path and falls back to `src/runtime` only
  for a commit that does not have the new file; a commit with neither still gives no table, as
  before. `perf-compare.sh` picks the folder of each tree and moves an overlay between layouts;
  the checkout check, the copy check and the overlay all use that folder. Neither check is
  weaker.
- Both commit messages pass `.githooks/commit-msg`; the author is the user; no AI attribution.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `tests/governance/user_data_writes.rs:2` | The module doc still names the writer `runtime/writer.rs`; the file is now `runtime/platform/writer.rs`. | - | |
| R-2 | low | `src/core/docs/editor_view_tests.rs:9,134` | A change that is no part of the move: `ratatui::text::Line` became `text::Line` with `use ratatui::{Terminal, text}` (the short-paths tool ran over a file that the move does not touch). Harmless, but the commit states a pure move. | - | |
| R-3 | low | `src/core/app/new.rs:130` | The rename lengthened a doc comment line that was already over 100 columns (131 → 141); the other comments that the rename lengthened were rewrapped. | - | |

### R-1: a stale path in a doc comment

Suggested fix: write `runtime/platform/writer.rs` in the doc comment of
`tests/governance/user_data_writes.rs`.

### R-2: an unrelated path shortening

Suggested fix: revert the two lines in `src/core/docs/editor_view_tests.rs`, or keep them and say
in the commit message that the short-paths tool also shortened one path outside the move.

### R-3: a long doc comment line

Suggested fix: rewrap the doc comment of `src/core/app/new.rs` around line 130 at 100 columns,
like the other comments that the rename pushed out.

## Fix review

No fix yet.

## Checks run

On `git archive 8eaf3131` in `/data0/tmp-s4/critic-363p` (`CARGO_INCREMENTAL=0`, own target):

- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo nextest run --no-fail-fast`: 5324 run, 5323 passed, 1 failed, 16 skipped. The failure,
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, comes from the archive: it is no git
  checkout (after `git init` the repository assertion passes, and the version line still has no
  commit, because the build had none). It is not caused by the change.
- `cargo test --doc`: ok. `cargo fmt --check`: ok.
- The four new script tests with the scripts of `657c7f62` put back: all four fail; with the
  scripts of `8eaf3131`: all four pass. The other boyscout and perf-compare tests pass in the full
  run.
- `.githooks/commit-msg` on both messages: ok.

## Follow-up

None.
