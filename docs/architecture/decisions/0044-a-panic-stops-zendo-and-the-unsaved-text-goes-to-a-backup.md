---
status: "approved"
approved: "2026-12-15"
date: "2026-12-15"
note: "From the review of step 4a of issue #319, which found that a panic caught on the thread of the loop left zendo running with no screen, and from the decision of the user of 2026-12-15: a failure is safer than a run on a state that a panic left. It replaces the part of ADR 0042 on the guard of a safe command; COMMAND-10 is retired."
sources:
  - "../../zendo/failures.md (FAIL-1, FAIL-2, FAIL-7, FAIL-8)"
  - "../../zendo/internals/commands.md (COMMAND-2, COMMAND-5, COMMAND-10)"
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-19, WRITE-23, WRITE-26)"
  - "../../zendo/internals/file-writes/file-writes.md (WRITE-30)"
  - "0042-a-command-answers-its-failure-and-a-safe-command-cannot-fail.md"
---

# 0044 A panic stops zendo, and the unsaved text goes to a backup

## Context

A panic is a defect of the code of zendo. It is not the failure of a dependency, which FAIL-1
covers.

Before 2026-12-03 a panic of a command ended only the thread of the commands in order. zendo ran
on, the screen worked, and each later write was lost with no message. The fix of that day
(`src/runtime/guard.rs`) catches the panic, sends it to the core as the failure of the command, and
lets the thread go on. No requirement and no decision record stated that choice; it read COMMAND-2
and FAIL-1 to cover a panic. COMMAND-10 (ADR 0042) took the guard to the thread of the loop.

The guard has three costs:

- The state that a panic leaves is not known. A lock that the thread held can guard data that is
  half changed, and the next write can put a wrong text into a file of the user.
- The code has two habits for a poisoned lock: `src/agent` panics again at each later lock, the
  rest of the runtime takes the data as it is. Neither is stated.
- Each path needs its own guard, and a missing or wrong one is silent. On the thread of the loop
  the panic hook gives the terminal back (FAIL-8) before the guard catches the panic, so zendo runs
  on with no screen.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. Catch each panic and go on (today) | The text in the editor stays; one failed command does not end the work | A run on a state that is not known; a guard on each path; a rule for each lock |
| B. A panic ends its thread only (before 2026-12-03) | No code | Writes are lost with no message |
| C. A panic stops zendo; no last save | The simplest; nothing runs after the defect | The text since the last save is lost |
| D. A panic stops zendo; before the end, the unsaved text goes to `name~~` | Nothing writes a file of the user after the defect; the text is not lost; the next start asks which version stays | One last step runs after the defect, and it must be small |

## Decision

Option D.

- If any thread of zendo panics, then zendo shall stop: it shall perform no further command and
  shall start no further write of a file of the user.
- Before it ends, zendo shall keep the text of each document that the editor holds and that is not
  saved in the backup `name~~` beside its file (WRITE-19). It shall not write the file itself.
- A backup that is there already shall stay as it is (WRITE-30). zendo shall then name the file
  whose text it could not keep in the failure that it prints.
- zendo shall give the terminal back, then print the panic and the backups that it wrote (FAIL-8),
  and shall end with an exit status that is not zero.
- If the last save panics or fails, then zendo shall end at once, with no second try.
- At the next start, the look of the backups finds each `name~~` and asks which version stays
  (WRITE-23, WRITE-26). This needs no new code.
- The runtime shall have one place that catches a panic: the top of the loop, which runs the last
  save and ends. No other code shall call `catch_unwind`.
- A panic on another thread shall reach the loop through the panic hook, as a stop that the loop
  takes before any other message.
- A lock that a panic poisoned shall panic at its next use (`lock().unwrap()`), so that no thread
  goes on with its data. Only the last save may read the text of the editor after a panic.

COMMAND-2 keeps its text: a panic is no result of a command. COMMAND-10 is retired, and its
identifier is not used again. The specification of the failures gets the requirements above with
new identifiers, and states that FAIL-1 covers a dependency, not a panic.

## Consequences

- `src/runtime/guard.rs` loses `guarded`, `caught` and `safe`; the function that names a command
  for a failure of a dependency stays. `Executor::safely` goes.
- Each `unwrap_or_else(PoisonError::into_inner)` of `src` becomes `lock().unwrap()`. A check in
  `cargo test` counts `catch_unwind` and `into_inner` of a poisoned lock in `src`: one and zero.
- The last save reads the model after a panic. When the panic came from `update`, the model can be
  half changed; the text goes only to a backup, never to the file, and the user chooses at the
  next start. This is the reason for a backup in place of a save.
- The tests that expect the failure of a command after a panic change: they expect the stop, the
  backup and the exit status.
- A test seam is needed for a panic on each kind of thread: the loop, a command in order, a
  command on a thread of its own, a worker of a service.
- The acceptance test `a_safe_command_gets_no_answer` (COMMAND-9) stays. ADR 0042 stays valid in
  all other parts.

## Verification

- A panic in `update`, in a command in order, in a command on its own thread, and in a worker:
  each ends zendo with the terminal given back, the panic printed, and an exit status that is not
  zero.
- With an unsaved text in the editor, each of these leaves `name~~` with that text and the file as
  it was; the next start shows the question of the two versions.
- With a `name~~` that was there, the backup stays as it was, and the printed failure names the
  file.
- A panic in the last save ends zendo, and the file is as it was.
- No command is performed and no file of the user is written after the panic: a write that waits
  in the lane is not started.
- The check of `catch_unwind` and of poisoned locks passes with no exception.
