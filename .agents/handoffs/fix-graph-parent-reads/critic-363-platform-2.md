---
status: completed
date: "2026-12-23"
scope: "commit bdb43975 on refactor/pillars-platform, the fixes of round 1 (R-1 to R-3 of critic-363-platform-1.md), and a last look at the PR range 657c7f62..bdb43975 (#363, ADR 0045)"
reviewer: "critic with a new context (round 2)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the fixes of round 1 of the platform move (round 2)

The review checks that commit `bdb43975` fixes the three low findings of round 1 of the move of
the platform of the runtime into `src/runtime/platform/`, that it changes nothing else, and that
no finding of round 1 is left open in `657c7f62..bdb43975`. Result: each fix is right and the
commit changes only the three lines of the fixes and adds the report of round 1. Verdict: ACCEPT.

## Scope

Reviewed: `git show bdb43975` (4 files); `git diff 657c7f62 bdb43975 --
src/core/docs/editor_view_tests.rs`; the line widths of the changed doc comments at the base and
at the head; a search of the head for a stale path of a moved module; the commit message.

Not reviewed: the lines of the move that round 1 reviewed and that `bdb43975` does not touch. No
cargo run: the brief allows only read-only git commands in the worktree, and the commit changes
only comments and reverts two lines to the base.

What holds:

- `bdb43975` changes `src/core/app/new.rs`, `src/core/docs/editor_view_tests.rs` and
  `tests/governance/user_data_writes.rs` (2 lines each) and adds
  `.agents/handoffs/fix-graph-parent-reads/critic-363-platform-1.md`. Nothing else.
- R-1: the module doc names `runtime/platform/writer.rs`; the paragraph is rewrapped, no line over
  100 columns. No `runtime/writer.rs` or `runtime::writer` is left outside `.agents`, `.boyscout`
  and the graph. The other hits of a search for `runtime/<moved module>` and
  `runtime::<moved module>` without `platform` are the fallbacks of `boyscout.sh` and
  `perf-compare.sh`, the pre-move fixtures of their tests, the synthetic fixtures of
  `core_source` and `app_graph`, and `tea_demo::runtime`, as round 1 listed.
- R-2: `git diff 657c7f62 bdb43975 -- src/core/docs/editor_view_tests.rs` is empty: the file is
  the base again.
- R-3: the doc comment of `init` in `src/core/app/new.rs` is rewrapped at 100 columns (the line of
  131 columns at the base is gone; the text is the same). The only line of the file over 100
  columns, line 79 (103), is the same at the base and is no part of the PR.
- The version stays `0.165.118`, as VERSION.md asks for a commit that is not a release.
- The commit message passes `.githooks/commit-msg`; the author is the user; no AI attribution.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |

No new finding.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| R-1 | `bdb43975` | critic with a new context (round 2) | accepted | fixed: `tests/governance/user_data_writes.rs:2` names `runtime/platform/writer.rs`; no stale writer path left |
| R-2 | `bdb43975` | critic with a new context (round 2) | accepted | fixed: `src/core/docs/editor_view_tests.rs` is identical to `657c7f62` |
| R-3 | `bdb43975` | critic with a new context (round 2) | accepted | fixed: `src/core/app/new.rs:130-131` wrapped at 100 columns, same text |

The report of round 1 in the handoff notes still has empty outcomes and "No fix yet"; the author
can now set R-1 to R-3 to `fixed` and its status to `completed`.

## Checks run

- `git show bdb43975`, `git diff --stat 8eaf3131 bdb43975`: 4 files, the fixes and the report.
- `git diff 657c7f62 bdb43975 -- src/core/docs/editor_view_tests.rs`: empty.
- Line widths over 100 columns of the changed files at `657c7f62` and `bdb43975`: only the
  pre-existing ones; none in a changed line.
- `git grep` of the head for stale paths of the moved modules: only the intended hits above.
- `.githooks/commit-msg` on the message of `bdb43975`: ok.

## Follow-up

None.
