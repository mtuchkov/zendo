---
status: "completed"
date: "2026-11-30"
scope: "branch tea-architecture, stage 3 (subscriptions, deadlines, no tick): 38f9855..bc90ac6 and 2dfe622, at head 29b1601"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 3 of the move to the core and the runtime

The review covers the subscriptions, the timed changes of the model and the loop without a tick.
The critic rejected the stage: the hint of the tree view had no end in the real program, the loop
still polls its services, and three smaller defects; each one is proven by an experiment. Five
findings are fixed, and the critic accepted each fix; the poll waits for stage 8.

## Scope

Reviewed: `src/app/sub.rs`, `src/app/wake.rs`, `src/app/step.rs`, the timed steps of `settle`,
`src/runtime/{sources,driver,driver_steps,executor,services}.rs`, `src/tui/mod.rs`,
`src/session/{screen,mod,pty}.rs`, `src/docs/disk.rs`, `src/docs/tree/scan.rs`,
`src/app/files_disk.rs`, the tests of the stage, and the real program in a pseudo-terminal with an
instrumented loop.

Not reviewed: the processes on macOS, the music service, the telemetry ticks, the label of the
notes sync, `src/tea_demo`.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| S3-1 | medium | `src/app/wake.rs:66` | The end of the hint of the tree view was in no wake and no frame wait: the hint stayed until another message came. | FILES-74, VIEW-9 | fixed |
| S3-2 | low | `src/tui/mod.rs:119` | The loop still asks its services for news each 250 ms, also with no terminal. | ASYNC-1, ASYNC-3 | skipped |
| S3-3 | low | `src/tui/mod.rs:154` | Each frame of an animation called `update` with `Msg::Drawn`. | VIEW-10 | fixed |
| S3-4 | low | `src/app/files.rs:181` | A look of the core for new paths had the number of the subscription: a change after it could stay unseen by the source of the disk. | SUB-3, TICKET-1 | fixed |
| S3-5 | low | `src/session/pty.rs:264` | A terminal that does not show woke the loop on each output. | SUB-2 | fixed |
| S3-6 | low | `src/runtime/sources.rs:111` | Found in the re-check of S3-4: when the source looks with the new number before the late look of the core, a change after both stays unseen. | SUB-3, TICKET-1 | fixed |

### S3-1: the hint of the tree view has no end

Suggested fix: the end of the hint is a wake of the model, and a test checks `next_wake`, not a
draw of the test runtime.

### S3-2: the loop polls its services

Suggested fix: the end of a program, the hook state and the messages of Claude Code, the busy
state of a shell, the output of the music, the telemetry and the sync label come as pushed events,
and the 250 ms interval goes.

### S3-3: a frame of an animation calls `update`

Suggested fix: only the draw after messages tells the core that it ended.

### S3-4: a look of the core hides a change from the source

Suggested fix: each look of the core takes a number of its own, which the subscription then
carries, so the next look of the source is new to it.

### S3-5: a hidden terminal wakes the loop

Suggested fix: the reader thread of a terminal wakes the loop only while the model watches its
screen.

### S3-6: a late look of the core hides a change from the source

Suggested fix: the looks of the core and of the source make one sequence of facts, and the source
compares the disk with the last fact of that sequence.

## Fixes

- S3-1: `Files::view_hint_ends_at` is in `App::next_wake`. Test:
  `tests/tree_views.rs::the_end_of_the_view_hint_is_a_wake`.
- S3-3: `src/tui/frame.rs`: `Redraw::{Messages, Frame}`; only `Redraw::Messages` gives
  `Msg::Drawn`. Test: `tui::frame::tests::only_a_draw_after_messages_calls_update`; the source
  check of `tests/responsiveness.rs` names the new file.
- S3-4: `look_for_new_paths` takes `next_look()`. Test:
  `tests/core_messages.rs::a_look_of_the_core_does_not_hide_a_change_from_the_source`.
- S3-6: `Sources::look_now` does a look of the core; `Executor::run` gives `Cmd::LookAtDisk` to
  it. The source and the looks of the core store the last fact in one `Told` and send it under its
  lock. Test: `runtime::executor::tests::a_look_of_the_core_and_the_source_of_the_disk_tell_one_sequence`.
- S3-5: each `Cli` has a `watched` flag that the reader thread reads; `Sessions::watch` sets it.
  Test: `session::tests::only_a_watched_terminal_wakes_the_loop`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S3-1 | 403af64 | the critic of the review | accepted | its core test and its test of the program pass; the loop log ends the hint with one timer message and no wake after it |
| S3-3 | 403af64 | the critic of the review | accepted | 16 frames of an animation give 0 `update`; each draw after messages still gives `Msg::Drawn` |
| S3-4 | 403af64 | the critic of the review | accepted | the reported case passes; the re-check found S3-6 |
| S3-5 | 403af64 | the critic of the review | accepted | a hidden shell with 100 lines a second gives 0 wakes; a terminal that shows again shows its output |
| S3-2 skip | - | the critic of the review | accepted | the core still gets news only when it changes; the plan names task 8.5 |
| S3-6 | f5a143c | the critic of the review | accepted | its test through the executor fails at 403af64 and passes at f5a143c; a slow look cannot block the loop, which never takes the lock |

## Checks run

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,356 tests passed at f5a143c; the critic ran 1,357 with its own test.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S3-2 | Each of four services needs a pushed event of its own; stage 8 replaces the loop with the frame writer. The core still gets news only when it changes (SUB-3). | Handoff, section 7.3, stage 8 |
