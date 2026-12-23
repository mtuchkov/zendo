---
status: "draft"
date: "2026-12-22"
scope: "2816fa9c..fff7ac54 on refactor/link-throwaway, focus on d66c65b3 and fff7ac54 (b680fcf5..fff7ac54), #314"
reviewer: "critic with a new context (critic-314e-4)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2816fa9c..fff7ac54 (#314, round 4)

This review checks d66c65b3, which fixes R3-1 to R3-3 of round 3, and fff7ac54, which moves the
light-model tick, the order of the jobs and the board tick from the root into the agent group with
`agent::Msg::Settle` and says `Closes #314`. It checks them against AGENTS.md (CORE-1, MODEL-2/3,
COMP-1 to COMP-8, the code limits, the tests), `.skills/tea-component/SKILL.md` section 11, and
issue #314. I traced the old root code (`api_tick`, `recap_tick`, `board_tick` at b680fcf5 and at
2816fa9c) against `agent/settle.rs` step by step. I found no behavior change, no lost requirement
ID, and no rise of a key other than the accepted `tea_flat_messages` 26 -> 27. `Msg::Settle` is
honest: it carries only data of the root, as plain values. Five low findings remain, and none of
them blocks. Verdict: **ACCEPT**.

## Scope

Reviewed: `git log -p b680fcf5..fff7ac54`. I also read the code that the two commits touch or call:
`agent.rs` (`update`, `route`), `agent/settle.rs`, `agent/asks.rs` (`name_waits`, `title_waits`),
`agent/board.rs`, `agent/reads.rs`, `agent/lift.rs::board_said`, `link.rs` (`StartFor`, `ask_api`),
`link/need.rs`, `link/reads.rs`, `names.rs`, `titles.rs`, `jobs.rs`, `board_link.rs`, `board_link/msg.rs`,
`app/events.rs`, `app/events_said.rs`, `app/files_news.rs::settle`, `app/work_recap.rs`,
`app/work_names.rs`, `app/work_title.rs`, `app/work_review.rs`, `app/chat.rs` (`ensure_agent_for_titles`)
and `app/worktree.rs`. I compared `314-settle.patch` with the committed diff, and read the graph
report diffs, `tests/graph-baseline.toml` and issue #314.

Not reviewed again: the decisions of 511139f5..bf4c2711 that rounds 1 to 3 found correct.

### Round 3 findings

| Finding | State | Note |
| ------- | ----- | ---- |
| R3-1 | fixed | BOARD-22 is gone from the three board tests and from `session_state`. ADR 0021 is named in its place. No test or code line names BOARD-22 for a board state any more. |
| R3-2 | fixed | `light_pending` is `#[cfg(test)]`. `asks_light_model` stays public with its reason: `tests/editor/float.rs:1291` and `tests/sessions_term/session_names.rs:552` read it, and an integration test cannot see `cfg(test)`. That reason is true. |
| R3-3 | fixed | `asks_tests` uses `api()`. The two image tests are now one test, `the_name_of_an_image_reaches_its_chip_in_the_group`, with CLAUDE-37, CLAUDE-38 and CLAUDE-47 and the empty-outs assertion. The reference in `chat_tests.rs` follows the new name. |

### Behavior checks of fff7ac54 (no finding)

- **Light-model phase.** Old: `if light_ready() && !title_tick { name_tick }`. New: `if link.api_ready() && !title_tick { name_tick }`. `light_ready` was `link.api_ready()`.
- **What counts as asked.** The old booleans came from the root handlers. Names `Ask` gave true and `Named` gave false. Titles `AskFloat` gave true through `send_title`, which always gave true. Titles `Ask` gave true in both branches of `ask_for_file`, `Gone` gave true, and every other out gave false. Jobs `ReviewStart` gave true in both branches of `start_review`, `MetaAsk` gave true, and every other out gave false. `title_asked`, `name_asked` and `job_started` match these sets exactly.
- **Job phase.** It keeps the same order: the `takes_job` gate, then `idle`, then review or meta (only while idle), then title or name, then `!idle`, then recap. The `||` short-circuits are the same.
- **Root work between steps.** In the old flow the root handled the outs of each step before the next step ran. In the new flow it handles them after the whole settle. I checked each handler that a step reaches:
  - With a light model, `ask_title` or `ask_name` reaches `link.ask_api`. That only pushes to `link.open` and gives `AskApi`. It changes neither `jobs.takes_job`, nor `threads.any_busy`, nor `api_pending` (the gate of `name_waits`).
  - Without a light model, the throwaway path starts a job. In both old and new code, that path runs only right before a `return`.
  - `names` records `asked` and `titles` records `Titling.asked` or pops `waiting` when they emit, inside their own models. So a second step in the same settle cannot ask twice.
  - The board sessions read only threads of session keys, terminals and forks. A throwaway key (`(recap) …`) is not one of them, so a session that the group builds before the root handles the asks is the same as the one that the root built after them.
- **Order of the commands.** The asks, the jobs outs and the board outs (`BoardCmd`) all go to `rest` in `agent_update` and are handled in order in `agent_said`. So the order of the commands in `cmds.link` and in the step stays the same.
- **`ensure_agent_for_titles` now comes before the light-model phase.** It used to come after it. With a light model ready, `StartFor { Need::Titles }` is a no-op: `needs` is false for `Ready(Some(_))`, `api_ready` is true only for `Ready(Some(_))`, and the false arm gives `vec![]`. With no light model ready, the light-model phase does not run. So the order makes no difference.
- **Data of the root.** `unnamed`, `float` and `offline` are computed once, before the settle. The old code read them when each step ran. Nothing in the settle changes `app.state.names`, the session IDs of the state, or the float.
- **`Check` with an incomplete conversation.** The old root sent no `Check` when `told` was `None`. Now `names` gets `Check` and returns before `due`, with no change to its model.
- **`recap_at`.** `Agent::recap_at` now holds `idle()`, and the root dropped `app.agent.idle()` from `ready`. The result is the same.
- **Board.** `Tick { sessions, offline }` returns to the base form of 2816fa9c. A stirred tick still polls first. The `Sessions` copy is gone: R-4 of round 1 is fixed, and MODEL-2 is better.
- **The sender.** `Msg::Settle` has one sender, `work::agent_settle`, in the same place in `files_news::settle` where `api_tick`, `recap_tick` and `board_tick` were.
- **The patch.** The committed diff equals `314-settle.patch`, except for the d66c65b3 changes, some doc wording, and `Outgoing` now taken from `shared` in `settle_tests.rs`. The conflict resolution in `board_tests.rs` (`ticked` sends `Settle::default()`) and in `app/events.rs` (`agent_msg` = `agent_update` + `agent_said`; `agent_step` and the `jobs_said` re-export are gone) is consistent.
- **The variant is honest.** `Settle { float: Option<(DateTime, String)>, unnamed: Vec<(usize, String)>, offline: bool }` holds plain values that only the root knows: the docs, the session IDs in the repository state, and the config. It holds no borrow, no model and no type of another component. The group decides from its own children. COMP-3 and COMP-7 hold, and MODEL-2/3 and CORE-1 are kept.
- **Keys.** Against b680fcf5, `graph_core_cross_edges` goes 708 -> 706 because the root no longer names `meta::Msg::Next` and `reviews::Msg::Next`. `tea_flat_messages` goes 26 -> 27 (accepted). No other key changes. Against 2816fa9c, every other key is lower.
- **Requirement IDs.** Against b680fcf5, only BOARD-22 (R3-1, intended) and PROFILE-14 drop from the changed lines. PROFILE-14 was in two doc comments of removed root functions, and it is still in `asks.rs` and in the tests (`asks_tests.rs:187`, `:255`). Against 2816fa9c, no ID is lost.
- **Version and commit messages.** No version change is due (VERSION.md, ADR 0041). `.githooks/commit-msg` accepts both messages.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R4-1 | low | `src/core/agent/settle.rs:109`, `src/core/agent/settle_tests.rs:156-167` | No test covers the `!idle` guard before the recap. `a_busy_agent_asks_a_name_but_starts_no_review_and_no_recap` asserts no recap, but a due name is asked first, so the guard is never reached. With `\|\| !idle` removed, this test and the whole lib suite still pass (mutant M1). | WORK-2, COMP-4 | |
| R4-2 | low | commit message of fff7ac54 ("The root decides nothing from the facts of the link or of the jobs"); `src/core/app/worktree.rs:66,75,105`, `src/core/app/work_title.rs:33-38,47` | The claim is too wide. The root still decides when the agent is free for the recap of a worktree from `takes_worktree_recap()` (jobs + link). It decides whether a closed float asks quietly from `asks_title()` (link + jobs), and whether the agent starts for a title from `titles().waits()` and `titles().live()` (a borrow of a child model). #314 lists `app/worktree.rs` and `title_runs`. These are facts that #398 accepted, so `Closes #314` is defensible, but the commit message overstates what changed. | #314, tea section 11 | |
| R4-3 | low | `src/core/names.rs:83-86`, `src/core/names_tests.rs:137` | `names` now decides from `Told` whether the conversation has a question and a complete agent message. No COMP-4 test sends a `Check` with `asked: false` or `complete: false` and checks that no `Ask` goes and nothing is recorded. The old root filter that this replaces had such a check through `told`. | NAMES-1, COMP-4 | |
| R4-4 | low | `src/core/board_link_tests.rs:30-460` | The helper `tick_with` is gone, and the `Msg::Tick { sessions, offline: false }` literal is now written out ten times. | - | |
| R4-5 | low | `src/core/agent/settle_tests.rs` | The order inside the light-model phase (a due title before a due name, and one at a time) has no COMP-4 test. The only light-model test, `the_light_model_asks_a_due_name_while_the_agent_is_down`, has no float. With title and name swapped, the whole lib suite still passes (mutant M2). | ADR 0010, FLOAT-18, COMP-4 | |

### R4-1: the recap guard while the agent answers

Suggested fix: in `a_busy_agent_asks_a_name_but_starts_no_review_and_no_recap`, add a settle after
the name is asked, or one with `unnamed: vec![]`, and assert that the asked recap does not start
while session 1 answers. Break `|| !idle` once and see the test fail.

### R4-2: the claim of the commit message

Suggested fix: in the pull request description, write "the root no longer decides the
light-model tick, the order of the jobs or the board tick". List the facts that stay with their
reason (#398): `takes_worktree_recap` in `worktree.rs`, `asks_title` in `title_on_close`, and
`wants_title` through `titles()`. Do not open a new ticket (#177 rule). Moving them is optional:
the group could take the worktree gate into `Settle`, and could tell by an out that the agent has
to start for a title.

### R4-3: Told in the names

Suggested fix: add to `the_names_ask_when_a_question_is_due` (or a new test) a `Check` with
`complete: false` and one with `asked: false`. Assert that both give no out and that
`asked("s")` stays `None`.

### R4-4: duplicated tick literal

Suggested fix: keep a helper `fn tick_with(b, sessions, offline) -> Vec<Out>` that sends the one
`Msg::Tick`, and call it at the ten sites.

### R4-5: title before name with a light model

Suggested fix: add a test where a light model answers, the float is due and session 0 is due.
The first settle asks the title and not the name, and the second settle asks the name.

## Checks run

- I ran only read-only git commands in the worktree. No cargo ran there.
- `git archive fff7ac54` into `/data0/tmp-s4/critic-314e-4`, built with its own target and
  `CARGO_INCREMENTAL=0`, and deleted afterwards.
  - `cargo clippy --all-targets -- -D warnings`: clean (`Checking zendo` confirmed).
  - `cargo nextest run --lib --test governance --no-fail-fast`: 3953 run, 3952 passed, 1 failed,
    12 skipped. The one failure, `setup::doctor::tests::this_checkout_is_the_zendo_repo`, comes from
    the archive, which has no `.git`, as in rounds 2 and 3. The new `settle_tests` (7) pass, and so
    do the governance tests (graph baseline, traceability, code size).
  - Mutants in `settle.rs`: (M1) remove `|| !idle` before the recap; (M2) swap title and name in
    the light-model phase. Each mutant passes all 7 `agent::settle` tests and the whole lib suite
    (3494 passed, the same 1 archive failure). This is the evidence for R4-1 and R4-5. I did not run
    the integration tests against the mutants.
- `.githooks/commit-msg` accepts the messages of d66c65b3 and fff7ac54.
- I compared the requirement IDs on the removed and added lines of `b680fcf5..fff7ac54` and
  `2816fa9c..fff7ac54`: only BOARD-22 (intended) and PROFILE-14 (only in doc comments, still
  covered) drop.
- I compared `314-settle.patch` with the committed diff.
- Not run: doc tests, and the integration tests other than governance.
