---
status: "completed"
date: "2026-12-22"
scope: "2816fa9c..f822d006 on refactor/link-throwaway (PR #424, #314), wrap-up after rounds 1 to 5, focus on f822d006"
reviewer: "wrap-up critic with a new context (critic-314e-wrapup)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2816fa9c..f822d006 (#314, wrap-up)

This wrap-up checks that each finding of rounds 1 to 5 is fixed in the code or handled in the
description of PR #424, checks f822d006 (the fix of R5-1), and checks the description against the
code and #314. Every finding of rounds 1 to 5 is fixed or handled. f822d006 is a real positive
control: with `|| !idle` removed from `settle.rs`, its test is the only lib test of the code that
fails. One new low finding concerns the wording of the PR description. Verdict: **ACCEPT**.

## Scope

Reviewed: `git show f822d006`; `src/core/agent/settle.rs`, `settle_tests.rs`,
`src/core/recaps.rs::next`, `src/testing.rs::now`; the reports `critic-314e-1.md` to
`critic-314e-5.md`; a grep at f822d006 for the residue of each finding; the diff of
`tests/graph-baseline.toml` and `tests/snapshots` over the range; `gh pr view 424`, `gh issue view
314`.

Not reviewed: the design of the range again (rounds 1 to 4 traced it), the full nextest suite and
the integration tests.

## Rounds 1 to 5

| Finding | Outcome | As verified at f822d006 |
| ------- | ------- | ----------------------- |
| R-1 | fixed | fff7ac54: no file of `src/core/app` or `src/core/ui` calls `light_ready`, `takes_job()` or `idle()`; the group decides in `agent/settle.rs` from `agent::Msg::Settle(Settle)`. The remaining root decisions from group queries are listed in the PR body under "Open, without a ticket". |
| R-2 | fixed | `core/jobs` names no `titles::` type; `TitleJob` is in `core/shared/title_job.rs`. |
| R-3 | fixed | `no_fork_why` is private in `agent/lift.rs`; the refusal is `Out::SideRefused(why)`. |
| R-4 | fixed | fff7ac54: `board_link::Msg::Sessions` and the copy in the model are gone; one `Msg::Tick { sessions, offline }`. |
| R-5 | fixed | One `Agent::key_of_id` (`agent.rs:353`). The two left uses of root re-exports in the group (`lift.rs` `app::SESSIONS`, `event_tests.rs` `app::session_key`) are older than the range. |
| R-6 | fixed | With R2-4 (da6a2407). |
| R-7 | fixed | Board tests send messages; the only `transcript::update(&mut ...)` in `agent/` is production code (`event.rs:73`). |
| R-8 | fixed | No `board_slot`, `board_state_name` or `zendo_ids` in `src/core/app`. |
| R-9 | fixed | No file of `src/core/app` or `src/core/ui`, tests included, names `link::`, `board_link::` or `images::`. |
| R2-1 | no change needed | Round 2 asked to drop `Closes` while R-1 and R-4 were open. They are fixed now, and round 4 judged `Closes #314` defensible; f822d006 and the PR body say `Closes #314`. |
| R2-2 | fixed | No public `link_said` or `image_said` in `agent/`. |
| R2-3 | fixed | Round 3 verified; no `core::app::Outgoing` in `agent/` tests. |
| R2-4 | fixed | `a_session_whose_question_waits_takes_the_board_only_in_claude_code`. |
| R2-5 | fixed | Round 3 verified: the test-only constructors left carry their reason. |
| R3-1 | fixed | No test or code line names BOARD-22 for a board state; the PR body states that no requirement covers the board state of a session. BOARD-22 stays only on the heartbeat lines, an older pattern that the round scoped out. |
| R3-2 | fixed | `light_pending` is `#[cfg(test)]` (`reads.rs:72`). |
| R3-3 | fixed | Round 4 verified. |
| R4-1 | fixed | `a_recap_waits_while_the_agent_answers`, made a real control by f822d006 (R5-1). |
| R4-2 | no change needed | In the code: the facts that #398 accepted stay. The PR body, "Open, without a ticket", names `takes_worktree_recap`, `asks_title`, `titles().waits()`/`live()` and the draws in `after.rs`, `info.rs`, `wake.rs`, `ui/status.rs`, and says that the claim of the settle commit holds for the ticks only. |
| R4-3 | fixed | `the_names_ask_only_for_a_told_conversation` (`names_tests.rs:135`). |
| R4-4 | fixed | One `Msg::Tick` literal in `board_link_tests.rs`, in `tick_with`. |
| R4-5 | fixed | `the_light_model_asks_a_title_before_a_name` (`settle_tests.rs:256`). |
| R5-1 | fixed | f822d006, see below. |

### f822d006

- The test now asks only the recap (no review), so an idle agent starts it in the same settle:
  the positive arm asserts `Out::Jobs(jobs::Out::Do(_))` for the idle group, the negative arm
  asserts no such out for the same group with session 1 busy.
- Mutant M1 (`|| !idle` removed, `settle.rs:109`): built in an export of f822d006,
  `cargo test --lib` gives 2 failures out of 3498: `a_recap_waits_while_the_agent_answers`
  ("the chat answers") and `setup::doctor::tests::this_checkout_is_the_zendo_repo`. The second
  fails on the unmutated export too: an archive has no `.git`, so it is no defect of the code.
- Requirement IDs kept: WORK-2, WORK-9, COMP-3, all in requirement tables
  (`docs/zendo/work.md`, `docs/zendo/internals/components.md`).
- No time dependence: an asked recap leaves the queue by `pop_front` in `recaps::next`, with no
  clock check; both arms use the same `at()`. No sleep, no shared state.
- Test-only change (23 lines); `settle_tests.rs` has 272 lines. No version bump: VERSION.md
  (ADR 0041) changes the version only in a release commit.

### PR description against the code

The keys table matches `tests/graph-baseline.toml` (base 2816fa9c = `docs/pillars-spec`). No
snapshot changes. `RecapJob` is in `core/jobs/job.rs`, `TitleJob` in `core::shared`,
`app/work_image_names.rs` is gone, `Msg::image_pasted`, `sends_image_as_link`, `asks_title`,
`agent::Sub::Board` held as `Sub::Agent`, `Out::SideRefused` and NAMES-15/16 in `asks_tests.rs`
exist as described. One wording difference: R6-1.

### #314

The root no longer asks the light model or a throwaway session itself: `ask_name` and
`send_title` only build the prompt and send `agent::Msg::ask_name`/`ask_title`, and the group
decides where it goes. The ticks, the image check and the fork and side-chat refusals are
decisions of the group. No root file names a type of the group's children. Two parts of the
issue's "Expected" are not met in full, and both are handled: the facts that #398 accepted (PR
body, "Open, without a ticket") and the rise of `tea_flat_messages` 26 → 27, which the user
accepted as a gate. With those, `Closes #314` is right.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R6-1 | low | PR #424 description, "One settle message per step" | It names `agent::Msg::Settle { float, unnamed, offline }`, a struct variant. The code has the tuple variant `Settle(Settle)` with the struct `agent::Settle { float, unnamed, offline }` (`agent.rs:98`, `agent/settle.rs:14`). | - | skipped |

### R6-1: shape of the settle message

Suggested fix: write `agent::Msg::Settle(Settle { float, unnamed, offline })` in the PR body. The
code needs no change. Skipped here because a wrap-up critic does not edit the PR; it is left to
the author.

## Checks run

In `/data0/tmp-s4/critic-314e-w` (export of f822d006, own target):

- `cargo test --lib -- core::agent::settle`: 9 passed.
- M1 mutant, `cargo test --lib`: 3496 passed, 2 failed (the test above, and the doctor test that
  needs a git checkout).
- Guard restored (diff against f822d006 is empty); `cargo clippy --all-targets -- -D warnings`:
  clean.
