---
status: "approved"
approved: "2026-12-15"
date: "2026-12-15"
note: "From the review of step 4a of issue #319, which found that a panic caught on the thread of the loop left zendo running with no screen, and from the decisions of the user of 2026-12-15: a failure is safer than a run on a state that a panic left, and after a panic zendo does as little as it can with data that was good before the panic. The first text of this record chose a last save of the unsaved text to a backup; the user replaced that choice on the same day, before any code. It replaces the part of ADR 0042 on the guard of a safe command; COMMAND-10 is retired."
sources:
  - "../../zendo/failures.md (FAIL-1, FAIL-2, FAIL-7, FAIL-8)"
  - "../../zendo/internals/commands.md (COMMAND-2, COMMAND-5, COMMAND-10)"
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-23, WRITE-26)"
  - "0042-a-command-answers-its-failure-and-a-safe-command-cannot-fail.md"
---

# 0044 A panic stops zendo at once

## Context

A panic is a defect of the code of zendo. It is not the failure of a dependency, which FAIL-1
covers.

Before 2026-12-03 a panic of a command ended only the thread of the commands in order, and each
later write was lost with no message. The fix of that day (`src/runtime/guard.rs`) catches the
panic, sends it to the core as the failure of the command, and lets the thread go on. No
requirement stated that choice. COMMAND-10 (ADR 0042) took the guard to the thread of the loop.

The guard has three costs:

- The state that a panic leaves is not known. A lock that the thread held can guard data that is
  half changed, and the next write can put a wrong text into a file of the user.
- The code has two habits for a poisoned lock: `src/agent` panics again at each later lock, the
  rest of the runtime takes the data as it is.
- Each path needs its own guard, and a missing or wrong one is silent: on the thread of the loop
  the hook gives the terminal back (FAIL-8) before the guard catches, so zendo runs on with no
  screen.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. Catch each panic and go on (today) | The text in the editor stays; one failed command does not end the work | A run on a state that is not known; a guard on each path; a rule for each lock |
| B. A panic stops zendo at once; a report says what happened | Nothing touches the data of the user after the defect; the least code runs on a state that is not known | The text since the last save is lost |
| C. A panic stops zendo; before the end, the unsaved text goes to `name~~` | The text is not lost | Code reads the model and writes beside the files of the user after the defect; the text can be half changed; a command in flight can still run during the save |

## Decision

Option B.

- If any thread of zendo panics, then zendo shall end at once: it shall perform no further
  command, and shall not write, move or delete a file of the user or a backup.
- zendo shall not save the unsaved text of the editor. The text since the last save is lost; the
  message of the panic says so.
- The end is in the panic hook, on the thread that panicked: zendo gives the terminal back
  (FAIL-8), writes the report, prints the message, and ends the process with an exit status that is
  not zero. No thread unwinds further, so no other thread sees a poisoned lock or goes on.
- The message shall say in plain words that zendo stopped by a defect of its own, that the saved
  files are as they were, that the text since the last save is lost, and where the report is.
- The report shall be a file of zendo itself, not user data: the text of the panic, its place in
  the code, the name of the thread, the version of zendo, and the trace of the stack. zendo shall
  add each report to the file and shall keep earlier reports.
- If the write of the report fails, then zendo shall still print the message, with the text of
  the panic, and end.
- No code of `src` shall call `catch_unwind`.
- A lock that a panic poisoned shall panic at its next use (`lock().unwrap()`): no code recovers
  the data of a poisoned lock.
- A write of user data that runs when the panic comes stops with the process. FAIL-7 holds: its
  backup keeps the content before the write, and the next start asks which version stays
  (WRITE-23, WRITE-26).

COMMAND-2 keeps its text: a panic is no result of a command. COMMAND-10 is retired. The
specification of the failures gets the requirements above with new identifiers.

## Consequences

- The user loses the text since the last save when zendo has a defect.
- `src/runtime/guard.rs` loses `guarded`, `caught` and `safe`; a function that names a command
  for a failure of a dependency stays only where a caller needs it. `Executor::safely` goes, and
  so does the `catch_unwind` of the journal worker of the board.
- Each `unwrap_or_else(PoisonError::into_inner)` of `src` becomes `lock().unwrap()`. A check in
  `cargo test` counts `catch_unwind` and `into_inner` of a poisoned lock in the code of `src`
  that is not a test: zero and zero.
- The panic hook holds all of the end. A panic inside the hook aborts the process.
- The tests that expect the failure of a command after a panic change or go: a test of the
  library cannot let the process end, so the end is tested through the program
  `zendo-mock-panic`, and the parts of the hook (the message, the report) as functions.
- ADR 0042 stays valid in all other parts.

## Verification

- A panic on the thread of the loop, in a command in order, in a command on its own thread, and in
  a worker: each ends the program with the terminal given back, the message printed, and an exit
  status that is not zero.
- After the panic, the folder of the test is as it was: no file and no backup is new, changed or
  gone, and a write that waits in the lane is not started.
- The report holds the text of the panic, the thread, the version and a trace; a second panic of a
  later run adds a second report.
- With a report file that cannot be written, the message still shows the text of the panic.
- The check of `catch_unwind` and of poisoned locks passes with no exception.
