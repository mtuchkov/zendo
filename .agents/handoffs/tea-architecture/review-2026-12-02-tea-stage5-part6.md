---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 6 (slice S10): 8c27495 (the names of pasted images) and 4f0d30c..5455339 (c37860b the recaps, 24f25ef 742d389 bc461cc 5455339 the transcript of the chat threads)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 6 of the move to The Elm Architecture

The review covers three parts that became components in S10: the names of pasted images
(`src/core/images.rs`), the recaps (`src/core/recaps.rs`) and the transcript of the chat threads
(`src/core/transcript.rs`, `src/core/transcript_cli.rs`). The code of each part was compared
line by line with the code before it (d129dca for the images, 4f0d30c for the rest). The image
names keep their behaviour: the API first, else a throwaway session only while the agent runs
and takes images, the model of the name before the prompt, `Forget` at the end of the turn, a
label only after a turn without an error and only while the chip is in an input. The recaps keep
their behaviour: the order of the checks of `recap_now` and its flashes, the queue that goes
first, the read of the input that holds the work, the `free` flag of `recap_input` (equal to
`agent_free` after the read is taken), the rest after "no file", the count of the hour, and the
gating in `recap_tick`. The transcript keeps the order of the end of a turn (`chat_turn_ended`,
board, reload, next dispatch; a held turn reloads and ends its hold), the news of a busy thread,
`/new` with a queue, a removed thread against an empty one, the open of a session, the late turn,
and the Claude Code messages. One behaviour changed: the first prompt of a thread now carries the
session ID that the thread has, not the one that the state kept before the prompt.

## Scope

Reviewed: the diff of `d129dca..8c27495` and `4f0d30c..5455339` in `src/` and `tests/`, the S10
entries of `.agents/handoffs/tea-architecture/progress.md`, COMP-1 to COMP-11 in
`docs/zendo/internals/components.md`, CLAUDE-5 and CLAUDE-40 in `docs/zendo/threads.md`, WORK-1 to
WORK-13 in `docs/zendo/work.md`, the commit messages and versions of the range.

Not reviewed: 4f0d30c (the fixes of part 5, reviewed there); a run of the TUI in a real terminal;
the answer of a real Claude agent to a `LoadSession` of a session without messages.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S10-15 | medium | `src/core/app/events.rs:62`, `:75`; `src/core/transcript.rs:181` | The prompt reads `known` from the state after `Out::KeepSession` wrote the session of the thread into it; at 4f0d30c `dispatch` read `known` before `keep_session`. The first prompt of a thread whose session was opened but got no question now carries that session ID, where it carried none (or the older kept one). | CLAUDE-40 | fixed |
| S10-16 | medium | `src/core/app/questions.rs:59`, `:75`, `:99`; `src/core/app/steps.rs:11`; `src/core/app/files_apply.rs:151` | The app still writes the content of a thread outside the transcript: the picks, the step and `done` of a question of the agent, the open state of a tool step, and the key of a thread at a move. The commit message of 5455339 says that only the transcript writes the content of a thread. | COMP-11 | fixed |
| S10-17 | low | `src/core/work/recap.rs:18`; `src/core/recaps_tests.rs:11`, `:28` | Two decisions lost their tests in the move out of `work_tests.rs`: a recap whose file is the job of the agent is not asked again (`in_work`), and the rest after "no file" ends after `AUTO_REST`. A mutation of each (`in_work = false`; `rests = self.rested.is_some()`) passes all 1426 tests at 5455339; the old tests `a_recap_waits_in_the_queue_or_in_the_job` and `no_file_for_an_automatic_recap_gives_a_rest` caught them. | COMP-4, WORK-2, WORK-9 | fixed |
| S10-18 | low | `src/core/recaps_tests.rs:8`, `:48` | `a_recap_on_request_waits_once_and_goes_first` and `the_answer_is_the_recap` name only COMP-4, not the feature requirement that they verify (WORK-9 for the recap on request; WORK-2 and WORK-9 for the recap that is kept). | WORK-2, WORK-9 | fixed |
| S10-19 | low | `src/core/transcript.rs:6`, `:87` | The transcript is a free function over `crate::app::Threads`, a type of the parent that also holds the view state of the chat pane (the cursor, `pinned`, `scroll`, `freeze`, `shown`, `asked`). It names the types of the parent `Threads`, `Item`, `Outgoing`, `ToolUse` and `At`, and has no model of its own. | COMP-1, COMP-2 | skipped |
| S10-20 | low | 8c27495, bc461cc | The commit messages of 8c27495 (18 files) and bc461cc (7 files, a new message kind and its test) have no body. The other commits of the range have `Motivation:`, `Modifications:` and `Result:`. | - | skipped |

### S10-15: the first prompt carries a session that was not kept

At 4f0d30c `App::dispatch` read `known = state.session(key)` first, then called `keep_session`,
then sent `Cmd::Prompt { known }`. At 5455339 `transcript::send` returns
`[Out::KeepSession, Out::Prompt]`, and `transcript_msg` reads `known` in the `Out::Prompt` arm,
after `keep_session` wrote the session of the thread into the state. The two values differ when
the thread has a session that the state does not hold: a session that the chat opened
(`Cmd::Open`) and that got no question (CLAUDE-40), or a new session after a resume that failed
while no turn ran.

While the agent has the key open, the runtime ignores `known` (`src/agent/acp.rs:224`). After the
agent process ends (`Event::Exited`) and starts again, the threads keep their `session`, and the
first question sends `known = Some(<unkept id>)`: `open_session` then tries `LoadSession` of a
session without messages. If that fails, the thread shows "could not resume the earlier thread,
so this is a new one"; if it succeeds, it shows "resumed the earlier thread". At 4f0d30c the
prompt went with `known = None` and a new session started without a line.

Proof: an experiment test in a clone (`src/core/app/chat_pane_tests.rs`): `App::default()`,
`link.start(..)`, `threads.entry(chat).session = Some("opened-x")`, `dispatch(chat, out)`, then
the `known` of the `Cmd::Prompt` in `link.take_out()`. It is `None` at 4f0d30c (the test passes)
and `Some("opened-x")` at 5455339 (the test fails).

Suggested fix: let `dispatch` read `known` before it sends `Msg::Send`, and carry it through
`Msg::Send { known }` into `Out::Prompt { known }`, so the order "read, keep, prompt" of 4f0d30c
stays. Add the experiment as a test of the parent, and assert in
`a_question_waits_or_goes_to_the_agent` that `Out::Prompt` carries the `known` of the message.

### S10-16: the app still writes the content of a thread

`question_key` and `answer_question` change `Ask::cursor`, `picks`, `at` and `done` of the item
of the thread; `cancel_question` sets `done`; `toggle_step` sets `ToolUse::open`;
`files_apply` renames a thread. The progress note names only the view state of the chat pane
(shown, pinned, cursor, scroll) as direct calls that stay.

Suggested fix: add transcript messages for the answer of a question (`Msg::Pick`, `Msg::Answer`,
`Msg::Cancel` with an `Out::Reply { request, picks }`), the open of a step and the rename of a
thread, or record these calls next to the view state in the progress note and correct the commit
claim in the next commit message.

### S10-17: tests lost in the move of the recaps

Suggested fix: in `recaps_tests.rs` assert that `Msg::Ask { in_work: true, .. }` gives the flash
"the recap is on its way" and queues nothing, and that `Msg::Next(t + AUTO_REST)` gives
`Out::Auto` after the rest of "no file". Add a parent test (or a `work_tests.rs` assertion) that
`recap_now` sets `in_work` from the job of the agent.

### S10-18: the recap tests name no feature requirement

Suggested fix: name WORK-9 in the comment of `a_recap_on_request_waits_once_and_goes_first`,
and WORK-2 and WORK-9 in the comment of `the_answer_is_the_recap`.

### S10-19: the transcript has no model of its own

Suggested fix: record the transcript with S10-13 and S10-4 (the models of the agent group move
with the agent parent): when `Threads` splits into the content of the threads and the view of the
chat pane, give the transcript the content alone as its model, and move `Item`, `Outgoing` and
`ToolUse` with it.

### S10-20: commit bodies

Suggested fix: no rewrite of the history is needed; keep the body for each commit of many files
or of a new message kind, as the progress note of part 5 states.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S10-15 | b6dd60f | a critic with a new context that did not write the fix | accepted | `dispatch` reads `known` from the state before `Msg::Send`; `Msg::Send { known }` gives `Out::Prompt { known }`, and the parent no longer reads the state after `Out::KeepSession`. `dispatch` is the only sender of `Msg::Send`. The experiment of the review, adapted to `app.agent` and `link_msg`, passes at b6dd60f (`known = None` for a session that the thread opened and the state did not keep). Test `the_prompt_resumes_the_session_that_was_kept` (CLAUDE-5, CLAUDE-40). |
| S10-16 | b6dd60f | a critic with a new context that did not write the fix | accepted | `Msg::Choose { key, choice }` (`src/core/transcript_ask.rs`) moves the cursor, toggles, answers and cancels the question of the agent as `question_key`, `answer_question` and `cancel_question` did at 5455339; `Out::Reply` goes to `board_reply`, else to the agent, as before (a mutation of that routing fails `assign_without_a_target_asks_the_user`). `Msg::Step` and `Msg::Rename` keep the code of `toggle_step` and `keys_moved`. questions.rs, steps.rs and files_apply.rs no longer write a thread. Two differences without a visible effect: `question_key` and `toggle_step` read the thread with `get`, so a key no longer creates an empty thread for the active key; and an answer key on a question with no current part no longer empties the chat input. Test `the_question_of_the_agent_takes_the_choices_of_the_user` (ACT-4, ACT-5). |
| S10-17 | b6dd60f | a critic with a new context that did not write the fix | accepted | `a_recap_on_request_waits_once_and_goes_first` asserts the flash and the empty queue of `in_work: true`; `automatic_recaps_wait_for_an_idle_user_and_the_hour` asserts `Out::Auto` at `later + AUTO_REST`. The two mutations of the review now fail these tests. The parent expression `in_work = work.job().is_some_and(..)` in `recap_now` stays without a test (its mutation passes all 1428 tests); it is one read of the job, and the decision is in the component. |
| S10-18 | b6dd60f | a critic with a new context that did not write the fix | accepted | The two tests name WORK-9, and WORK-2 and WORK-9. |

## Checks run

In a clone at 5455339: `cargo clippy --all-targets -- -D warnings` passes; `cargo nextest run`:
1426 tests run, 1426 passed, 3 skipped; `cargo test --doc` passes. The largest changed files
have 292 lines (`src/core/app/input.rs`) and 270 lines (`src/core/transcript.rs`). Each commit
of the range raises the version (0.139.7 to 0.139.13), each message passes
`.githooks/commit-msg`, and no message names an AI tool.

Experiments: the test of S10-15 passes at 4f0d30c and fails at 5455339. The two mutations of
S10-17 pass the whole suite at 5455339.

In a new clone at b6dd60f (after 864474e and 0f6e257): `cargo clippy --all-targets -- -D warnings`
passes; `cargo nextest run`: 1428 tests run, 1428 passed, 3 skipped; `cargo test --doc` passes.
`src/core/transcript.rs` has 286 lines, `src/core/transcript_ask.rs` 84. The message of b6dd60f
passes `.githooks/commit-msg` and has a body; the version goes from 0.139.15 to 0.139.16. The
experiment of S10-15 passes; the mutations of S10-17 in `src/core/recaps.rs` fail the recap tests.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S10-19 | The reason of S10-13: `Threads` still holds the view state of the chat pane. It becomes the model of the transcript when that view state leaves it, in the work of the agent parent that 0f6e257 starts. | the S10 entries of `.agents/handoffs/tea-architecture/progress.md`, with S10-4 and S10-13 |
| S10-20 | The commits are in the past, and the branch is squashed into one commit at the end. Later commits of many files carry a Motivation/Modifications/Result body, as b6dd60f does. | the progress note of part 5 |
