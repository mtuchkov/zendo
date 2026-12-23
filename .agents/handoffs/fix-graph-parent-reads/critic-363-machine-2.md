---
status: "draft"
date: "2026-12-23"
scope: "924b2396 on refactor/pillars-machine (PR #433), the fixes of R-1 to R-4 of critic-363-machine-1.md; last look at refactor/pillars-screen..924b2396 and the PR description"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the fixes of round 1 of the Machine move (#363 step 2)

This review checks commit `924b2396`, which fixes the four low findings of round 1
(`.agents/handoffs/fix-graph-parent-reads/critic-363-machine-1.md`). It also takes a last look
at the PR range and the PR description. All four fixes are correct, the facts they state are true,
and the commit changes nothing else. Three new low findings are cosmetic: two lines that were not
rewrapped, and one sentence of the PR description. Verdict: **ACCEPT**.

## Scope

Reviewed:

- `git show 924b2396`: 7 files, +16/-15. These are the handoff line, the milestone list, the module
  doc and the `no_root_names` doc of `tests/governance/pillars.rs`, the comment in
  `pillars_tests.rs`, and the `use` lines of `src/core/app/codex_hooks_tests.rs`,
  `tests/tree_worktrees/watch_limit.rs` and `tests/ui_panes/upgrade_button.rs`. No other hunk.
- Facts in the fixes:
  - `src/runtime/syntax_load.rs:4` and `:128` name `machine::syntax_watch::Stamp` and
    `::stamp`. Before the move, `syntax_watch` was a root module of the runtime, so the move did
    create the PILLAR-5 gap.
  - `stamp` (`syntax_watch.rs:22`) only reads the folder (`fs::read_dir` and the metadata), so
    the suggested remedy works.
  - "Guard 1 (step 3)" matches the handoff (`:202`, `:228`).
  - `ending` is a root module (`src/core/mod.rs:8`).
  - `the_questions_of_the_machine_pillar_are_components_of_their_own` is in
    `tests/governance/core_update.rs:494`, and it asserts `of(&["machine"]) == None`.
- Milestone length: the rule of `tests/governance/doc_limits.rs` (words with a letter or a digit,
  after the front matter) gives 997 words before the commit and 998 after, so it stays under
  1,000. `doc-limits-baseline.toml` stays at 0.
- `.githooks/commit-msg` accepts the message.
- The range `refactor/pillars-screen..924b2396` has 4 commits and 63 files. The earlier rounds
  reviewed the moves. `cb5acf62` above it adds only the round 1 report.
- The PR description (`gh pr view 433`).

Not reviewed: the moves themselves (round 1 covered them).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-5 | low | `docs/milestones/pillars-move.md:74` | The fix inserted `syntax_load` but did not rewrap the paragraph: line 74 has 111 characters, while the prose of the document wraps at 100. | - | |
| R-6 | low | `tests/governance/pillars.rs:16` | Same in the module doc: the line has 106 characters, while the rest of the doc wraps at 100. No check fails: rustfmt does not wrap comments. | - | |
| R-7 | low | PR #433 description, "Open, for the platform move or guard 1" | The description says the `syntax_load` dependency is "older than the move: a PILLAR-5 gap, recorded in the handoff". A reader takes this to mean that the gap is older than the move. The handoff states it correctly: the dependency is older, and the move makes it a gap, because `syntax_watch` is now in a pillar. The milestone records the gap too now. | PILLAR-5 | |

### R-5 and R-6: rewrap

Suggested fix: rewrap the paragraph of the milestone at 100 characters (no word changes, so the
count stays 998). In `pillars.rs`, move "(`only_declares`)." or "only declares modules" to the next
`//!` line.

### R-7: the PR description

Suggested fix: write "`runtime::syntax_load` (file layer) names
`machine::syntax_watch::{Stamp, stamp}`. The dependency is older, but the move makes it a
PILLAR-5 gap. The handoff and the milestone record it." Note also that the head of the PR on GitHub
is still `92ae2fa9`. `924b2396` and `cb5acf62` are not pushed yet, so the "Checks" section must
name the new head after the push.

## The fixes of round 1

| Finding | Fix in `924b2396` | Result |
| ------- | ----------------- | ------ |
| R-1 | The handoff says that the move left a PILLAR-5 gap, names the pillar's `machine::syntax_watch::{Stamp, stamp}`, says that the platform move or guard 1 (step 3) closes it, and gives two remedies. The milestone list now has `syntax_load` (998 words). | fixed |
| R-2 | The doc of `no_root_names` gives `app`, `ui`, `ending`, all root modules. The module doc names "Screen and input, Machine setup" as the pillars with no group. | fixed (line width: R-6) |
| R-3 | The comment no longer claims "has no group" for this test, and points to the `core_update.rs` test that checks it. | fixed |
| R-4 | The three pairs are merged: `codex_trust::{self, …}`, `watch_limit::{self as core_watch_limit, GRACE}`, `version::{self, RELEASE_BUILD}`. | fixed |

## Checks run

On an archive of `924b2396` in `/data0/tmp-s4/critic-363mc2`, with
`CARGO_TARGET_DIR=/data0/tmp-s4/critic-363mc2/target CARGO_INCREMENTAL=0`:

- `cargo +1.100.1 fmt --all -- --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings` (the crate checked again after `touch src/lib.rs`):
  exit 0.
- `cargo nextest run --test governance -E 'test(/doc_limits|pillars|machine/)'`: 18 run,
  18 passed. This includes the long-document baseline,
  `the_machine_pillar_has_its_four_questions` and
  `the_questions_of_the_machine_pillar_are_components_of_their_own`.
