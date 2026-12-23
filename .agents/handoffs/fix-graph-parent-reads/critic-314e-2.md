---
status: "draft"
date: "2026-12-22"
scope: "2816fa9c..fe41f926 on refactor/link-throwaway, focus on the fixes after d82fe2fb (772cf39f, 0d206b73, cc979d80, c0dcc304, fe41f926), #314"
reviewer: "critic with a new context (critic-314e-2)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2816fa9c..fe41f926 (#314, round 2)

This review checks the fixes of round 1 (`.agents/handoffs/fix-graph-parent-reads/critic-314e-1.md`)
against AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, the code limits, the tests),
`.skills/tea-component/SKILL.md` section 11, and issue #314. R-2, R-3, R-5, R-7, R-8 and R-9 are
fixed. R-6 is fixed except for one branch. I found no behavior change, and the graph drops come
from real changes of the design. One medium finding blocks: commit d82fe2fb, which is in this
range, still says `Closes #314`, but R-1 and R-4 are open and the handoff says that #314 stays
open. Verdict: **REJECT** until that commit message is reworded.

## Scope

Reviewed: `git log -p 2816fa9c..fe41f926`, mostly the five fix commits; the code that they call
(`agent.rs`, `agent/asks.rs`, `agent/board.rs`, `agent/lift.rs`, `agent/reads.rs`, `agent/wrap.rs`,
`agent/cmd.rs`, `app/forks.rs`, `app/side_chat.rs`, `app/fork_pending.rs`,
`terms_io/terminals_shells.rs::zendo_id`, `text/session_ids.rs`); the `tests/graph-baseline.toml`
diff and the graph report; issue #314; the commit messages of the whole range.

Not reviewed again: the decisions of 511139f5..d82fe2fb that round 1 found correct. R-1 and R-4
are known to be outside this range and are not findings here.

### Behavior checks (no finding)

- `TitleJob` to `core::shared` (772cf39f): the type is unchanged. It is a real shared value, not a
  move only to drop a number: `titles::Msg` and `titles::Out` carry it, the `titles` model queues
  it, `jobs::Job.title` holds it, and the root passes it from one to the other. The edge
  `core/jobs -> core/titles` (2) is gone from `tests/app-graph-top.dot`.
- `Agent::key_of_slot` now calls `key_of_id(cli.zendo_id(n))`. The result is the same for every
  slot: `zendo_id(n) == n` for `n < SESSIONS + TERMINALS`, and fork ids are `>= 100`
  (`session_ids::fork`), so they never fall below `SESSIONS`.
- Fork refusal (cc979d80): `side_chats::Msg::AskNumber` has one sender (`app/forks.rs::open_fork`).
  `fork_pending::Waits::update(Wait)` always answers `Asked`. On a refusal the root ends the wait at
  once (`Answered(ticket)`), puts back `q.shown` and flashes the same reason, in the same order
  as before. The only change is that a ticket number is used up. Tickets only need to be unique,
  so nothing the user sees changes. The side-chat refusal text moved into the group unchanged.
- `asks::link_said` and `asks::image_said` (0d206b73): the bodies moved from `agent.rs`
  unchanged.
- Root tests (c0dcc304): the removed wrapping checks of `board_link::Msg`, `link::News` and
  `link::Cmd` are covered in `agent/wrap_tests.rs`. `chat_tests` now sends the image name through
  `link::News::Answer` and not through `images::Msg::Answer` directly. That runs more of the path,
  and the test passes. No root file of `src/core/app` or `src/core/ui`, tests included, names
  `link::`, `board_link::` or `images::` (`git grep`).
- Requirement IDs: every ID on a removed line of `d82fe2fb..fe41f926` is on an added line, except
  `FORK-3`. `FORK-3` left with the removed forwarder `side_info::zendo_ids` and is still named in
  `agent/board.rs`, `app/side_info.rs` and `tests/tree_worktrees/forks.rs`.
- Code limits: the largest changed file is `app/side_chat.rs` with about 296 code lines, and
  `code_size` passes.

## Round 1 findings

| Finding | State | Note |
| ------- | ----- | ---- |
| R-1 | not in range | known; waits for the key rise |
| R-2 | fixed | 772cf39f; jobs → titles edge gone; type is shared data |
| R-3 | fixed | cc979d80; `no_fork_why` is private; `Out::SideRefused(why)` for both |
| R-4 | not in range | known |
| R-5 | fixed | 0d206b73; one `Agent::key_of_id`; group imports `shared`/`transcript`. See R2-3 for test code |
| R-6 | fixed in part | fe41f926; the "question waits" branch has no test (R2-4) |
| R-7 | fixed | fe41f926; board tests send messages only |
| R-8 | fixed | 0d206b73; `board_slot`, `board_state_name`, `zendo_ids` forwarders gone |
| R-9 | fixed | c0dcc304; the claim is now true for test files too (see R2-5) |

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R2-1 | medium | commit message of d82fe2fb | The range still claims `Closes #314`. R-1 and R-4 are open, and the handoff (`fix-graph-parent-reads.md:64,199`) says #314 stays open with `Refs`. A merge that keeps this commit closes the issue. | #314 | |
| R2-2 | low | `src/core/agent/asks.rs:51`, `src/core/agent/asks.rs:56` | `asks::link_said` and `asks::image_said` are 1:1 wrappers of private methods of the same module, added only so that `agent.rs` can call them. | tea §11 | |
| R2-3 | low | `src/core/agent/board_tests.rs:5` | New group test code imports `Outgoing` through the root re-export `crate::core::app::Outgoing`, the pattern that R-5 removed from production code. | COMP-2, COMP-4 | |
| R2-4 | low | `src/core/agent/board.rs:52`, `src/core/agent/board.rs:71` | R-6 in part: no group test covers a session whose question waits (`asking()`). Such a session does not take the board unless Claude Code runs it, and its state is `"waits"`. | BOARD-3, BOARD-22, COMP-4 | |
| R2-5 | low | `src/core/agent/wrap.rs:150`, `src/core/agent/cmd.rs:34` | The `cfg(test)` constructors (`light_found`, `light_checked`, `image_named`) and queries (`to_agent`, `light_prompt`, `checks_light`) exist only so that root tests do not name link types. They hide that dependency and do not remove it: the root tests still drive and assert link behavior. No key moved, and they read commands, not a model, so this is no hidden read under §11. | COMP-4 | |

### R2-1: "Closes #314" in the range

Suggested fix: reword d82fe2fb with `Refs #314` or `Part of #314` (a rebase that changes only the
message), and keep `Refs #314` in the pull request description, with R-1 and R-4 listed as open
(#419).

### R2-2: 1:1 wrappers in asks.rs

Suggested fix: make `Agent::link_said` and `Agent::image_said` `pub(super)` and call
`self.link_said(..)` and `self.image_said(..)` in `Agent::route`. Then delete the two free
functions. The older `lift::transcript_said` has the same form and could go the same way.

### R2-3: root re-export in a group test

Suggested fix: `use crate::core::shared::Outgoing;`.

### R2-4: the waiting question has no test

Suggested fix: add a group test with a thread that has a waiting question (`asking()` is some),
sent by messages. Check that its session does not claim a board message, that it does claim one
while its terminal runs, and that `session_state` gives `"waits"`.

### R2-5: test-only facade for root tests

Suggested fix: say in the pull request that these are test-only constructors and queries with no
key change. Or move the link assertions of those root tests (light-model routing, `CheckApi`) into
the group tests, and let the root tests check only what the root does.

## Checks run

- Read-only git in the worktree. No cargo ran there.
- Built and tested `git archive fe41f926` in `/data0/tmp-s4/critic-314e-2` (separate target,
  `CARGO_INCREMENTAL=0`), then deleted it:
  `cargo nextest run --lib --test governance`. Result: 3948 passed, 1 failed, 12 skipped.
  - The one failure, `setup::doctor::tests::this_checkout_is_the_zendo_repo`, comes from the
    archive: it has no `.git`, and `is_zendo_repo` calls `repo::is_repo`. It is not a defect of
    the change.
  - `app_graph::the_numbers_of_the_graph_of_the_app_only_go_down`, `code_size`, `traceability`
    and the other governance tests pass at the lowered baseline. So the drops
    (`graph_core_cross_edges` 715 → 708, `graph_foreign_reads` 585 → 582,
    `graph_component_cycle_cut` 17 → 14, `tea_edges_past_the_parent` 343 → 336,
    `tea_components_without_alone_test` 4 → 3, `graph_cross_edges` 1060 → 1059) are what the
    graph measures.
- Not run: clippy, doc tests, the integration tests other than governance.
