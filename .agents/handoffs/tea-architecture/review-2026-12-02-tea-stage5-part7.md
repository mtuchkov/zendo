---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 7 (slice S10): 864474e (the messages of the link to the agent), 0f6e257 (the models of the agent group under `Agent`), db4b657 and 7210e37 (`Agent::update` and the links inside the group), a6a67a7 (the handoff)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 7 of the move to The Elm Architecture

The review covers the link to the agent as a component (`AgentLink::update`), the move of eight
models into the agent group (`src/core/agent.rs`), and the routing of the messages of the link,
the transcript, the waiting view, the board, the terminals, the names and the titles through
`Agent::update`. The code was compared line by line with 5455339 (for 864474e) and with b6dd60f
(for the rest). The product keeps its behaviour. The group does its own links at once and gives
the root its outs in order, so the order of the effects stays the same. The flash of a late turn
still comes after the start of Claude Code. The reload of a held turn still comes before the hold
ends, and `reload` only queues `LoadNotes`, so it does not read the hold or the queue. The flash of
an API error still shows once and before the answer goes on. `Ready` sets the name and the images
in one message. The `asked` values of `names_said` and `titles_said` match `names_msg` and
`titles_msg`. The commands of the link still wait in `link.out`, which `take_out` adds after
`files.asks` and `App.out`. `PutInto` and `Full`, whose outs were dropped before and are routed
now, give no outs. Board `Reply` gives only `Replied`. 0f6e257 is mechanical. One test lost its
meaning, the decisions of the group have few tests, and three links of the group are still
outside `Agent::update`.

## Scope

Reviewed: `git diff b6dd60f a6a67a7` in `src/` and `tests/`, `git show 864474e`, `git show 0f6e257`
(checked for lines that change more than the path `app.agent.*`), the S10 entries of
`.agents/handoffs/tea-architecture/progress.md`, COMP-1 to COMP-11 in
`docs/zendo/internals/components.md`, the commit messages and versions of 864474e..a6a67a7.

Not reviewed: b6dd60f itself (the fixes of part 6, reviewed there); a run of the TUI in a real
terminal; a run with a real Claude agent.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S10-21 | medium | `tests/board.rs:297`; `src/runtime/driver_steps.rs:69` | `a_post_survives_a_restart` no longer quits the first zendo. The test calls `a.agent_msg(..Msg::Quit)` on the `Driver` through `DerefMut`, which does not settle. `board_msg` was a `settled!` method that ran the quit command. The `Unbeat` command now stays in `App.out` and is dropped. | BOARD-29 | fixed |
| S10-22 | medium | `src/core/agent.rs:113`; `src/core/agent_tests.rs` | No test checks whether the reply to a question goes to the board or to the agent. A mutation that also sends `Cmd::Reply` to the agent after the board took the reply passes all 1430 tests at a6a67a7. The same mutation of `board_reply` passes at b6dd60f. | COMP-4, BOARD-10 | fixed |
| S10-23 | low | `src/core/agent.rs:96`, `:134`; `src/core/work/names.rs:78`; `src/core/work/title.rs:62` | Four more decisions have no test, and each mutation passes all tests: the hold cancels through the link (Cancel sent as Forget), the model goes before the image prompt (Model dropped), `names_said` says that it asked (`false`), and `Gone` counts as asked (`false`). The last two gate `recap_tick`. | COMP-4, HANDOFF-4, NAMES-12 | fixed |
| S10-24 | low | `src/core/app/events.rs:89`, `:52` | Two links inside the group still go through the root. The transcript's `Queued` goes to the chat input there. Both are children of `Agent`, and the hold start (`TakeQueue`) makes this link inside the group. The root also calls `agent.chat.set_commands` directly. | COMP-7, COMP-8, COMP-11 | fixed |
| S10-25 | low | `src/core/app/board.rs:44`; `tests/note_to_spec.rs:126`, `:175` | Three calls still go past `Agent::update`: `board_posts_context` calls `agent.board.update(Context)` from the root, and two tests call `a.agent.titles.update` and drop its outs. `board_said` drops `Out::Context`, so the board can answer this query only through the bypass. | COMP-5 | fixed |
| S10-26 | low | `src/core/app/link_tests.rs:28` | `the_agent_is_ready_with_its_name_and_leaves_a_reason_when_it_goes` names only ADR 0008 and no requirement ID. 864474e changed it to check that `Ready` sets the name and the images together. | COMP-4, CLAUDE-39 | fixed |

### S10-21: the restart test no longer quits

Experiment: after the quit line, assert that the heartbeat file `zendo-<pid>.json` is gone from
the board folder. At b6dd60f (`a.board_msg(Quit)`) the test passes. At a6a67a7
(`a.agent_msg(Msg::Board(Quit))`) it fails: the `Cmd::Board { asks: [Unbeat] }` never reached the
runtime. The second app then starts beside the heartbeat of a zendo that never quit. The test
still passes, but it no longer checks BOARD-29 after a real quit.

Suggested fix: add `fn agent_msg(&mut self, msg: crate::core::agent::Msg);` to `settled!` in
`src/runtime/driver_steps.rs`, in place of the removed `board_msg`. Then check that the other tests
that call `agent_msg` on a `Driver` still pass, because they will settle too. Or call `settle()`
after the quit in this test only.

### S10-22: the reply decision has no test

Suggested fix: add a group test to `src/core/agent_tests.rs`. Start the link with
`LinkMsg::Start`, put a board question (`request >= BOARD_REQUEST`) and a question of the agent
into a thread, and answer each with `transcript::Msg::Choose`. Check that the board question
leaves no `Cmd::Reply` in `link.take_out()`, and that the agent question leaves one. Name COMP-4
and BOARD-10.

### S10-23: more decisions of the group without a test

Suggested fix: in `agent_tests.rs`, check that `hold::Msg::Again` within 5 s gives
`Cmd::Cancel { key }` in the link queue. Check also that `images::Out::Ask` with a name model gives
`Cmd::Model`, then `Cmd::Prompt`, in that order. For the gating, add a test where a question for a
name went in the same tick and no recap is asked (NAMES-10, WORK-*), and do the same for a title.

### S10-24: links of the group decided at the root

Suggested fix: add `ChatPane::put_back(n, text)`, and have `transcript_said` route `Queued` to it
inside the group. `TakeQueue` carries the session for a thread key that is not a session key,
which the root knows (`state.session`). Add `agent::Msg::Commands(list)` for the slash commands.
The handoff lists the chat inputs as left for S10. This finding adds the `Queued` link, which
db4b657 says it moved.

### S10-25: calls past the parent of the group

Suggested fix: give `Agent` a query `posts_context(n, now) -> String`, or let `agent_step` return
the `Board(Context)` out to its caller. In `tests/note_to_spec.rs`, send
`Msg::Titles(Closed { .. })` through `a.agent_msg`.

### S10-26: a link test without a requirement

Suggested fix: name COMP-4 and the requirement that `images` serves (CLAUDE-39: an agent that takes
no images keeps the label), or the requirement of the readiness of the agent, in the comment of
the test.

## Fix review

The critic re-checked the fixes in a new clone at da073ce. a0d9168 and f1667b2, between a6a67a7
and da073ce, are not part of this re-check.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S10-21 | da073ce | critic with a new context | accepted | `agent_msg` is in `settled!`. The test waits for the heartbeat, then asserts that the quit removes it (`has_beat`). With `agent_msg` removed from `settled!`, `a_post_survives_a_restart` fails. |
| S10-22 | da073ce | critic with a new context | accepted | `an_answer_goes_to_the_board_or_to_the_agent` fails when the reply always goes to the agent. Note: the test names ACT-5 (the status line). ACT-4 (the answer goes to the agent) is the requirement that it verifies; change the ID in a later commit. |
| S10-23 | da073ce | critic with a new context | accepted | `the_group_asks_the_agent_in_order` fails when `Cancel` becomes `Forget`, and when the `Model` command is dropped. `a_question_that_goes_counts_as_asked` fails when `names_said` returns false for `Ask`, and when `Gone` returns false. |
| S10-24 | da073ce | critic with a new context | accepted | `Queued` of a session key goes to the input in `transcript_said`; dropping it fails four tests. `agent::Msg::Commands` sets the slash commands; dropping it fails `slash_commands_come_from_the_agent_and_go_to_it_as_typed`. The root still writes `agent.chat.composer_mut` for the fallback key (`events.rs:92`), which the handoff lists for S10 (COMP-11). |
| S10-25 | da073ce | critic with a new context | accepted | `board_posts_context` sends `Msg::Board(Context)` through `Agent::update` and takes `Out::Board(Context)`. `note_to_spec.rs` sends `agent::Msg::Titles`, and its titles outs now go through the root; both tests pass. |
| S10-26 | da073ce | critic with a new context | accepted | The test names COMP-4, CLAUDE-1 and CLAUDE-37; the traceability test passes. |

## Checks run

- At a6a67a7: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1430 passed,
  3 skipped; `cargo test --doc` ok.
- Experiment S10-21, `a_post_survives_a_restart` with a check that the heartbeat is gone after the
  quit: passes at b6dd60f, fails at a6a67a7.
- Mutations at a6a67a7, full `cargo nextest run` each:
  - The reply always goes to the agent: all pass. The same mutation at b6dd60f: all pass.
  - The reply never goes to the agent: 2 tests fail (`activity`).
  - The hold sends `Forget` for `Cancel`: all pass.
  - No `Model` before the image prompt: all pass.
  - `names_said` returns false for `Ask`: all pass. The same mutation of `names_msg` at b6dd60f:
    all pass.
  - `titles_said` returns false for `Gone`: all pass.
  - A held turn gives no `Reload`: `the_waiting_view_and_the_transcript_talk_in_the_group` fails.
  - The hold start does not take the queue: `queued_questions_go_to_the_input` fails.
- Re-check at da073ce: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run`
  1435 passed, 3 skipped; `cargo test --doc` ok. Mutations that each fail at least one test now:
  - reply always to the agent;
  - `Cancel` as `Forget`;
  - no `Model` before the image prompt;
  - `names_said` false for `Ask`;
  - `Gone` false;
  - `Queued` dropped in the group;
  - `Commands` dropped;
  - `agent_msg` not settled.
- The versions rise in each commit (0.139.14 to 0.139.19). Each commit has the user as author and
  no AI attribution. The refactor commits have `Motivation:`, `Modifications:` and `Result:`.
