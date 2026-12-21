---
status: "approved"
approved: "2026-12-15"
date: "2026-12-15"
note: "From the review of step 4a of issue #319, which found that a panic caught on the thread of the loop left zendo running with no screen, and from the decisions of the user of 2026-12-15: a failure is safer than a run on a state that a panic left, and after a panic zendo does as little as it can with data that was good before the panic. The first text of this record chose a last save of the unsaved text to a backup; the user replaced that choice on the same day, before any code. It replaces the part of ADR 0042 on the guard of a safe command; COMMAND-10 is retired. The review of the code added to the Decision, after the approval and not yet seen by the user: the stop of each start as the first step of the hook, the hook in each command of zendo, the report before the way back of the terminal, the time limit of the end, the join of a thread that panicked, and the message that names the lost text only when zendo held the terminal. The review of the merge added to the Consequences, on 2026-12-21 and not yet seen by the user: the work in the queue of a worker that still runs, and the test program `tests/sessions_term/panic_probe.rs`."
sources:
  - "../../zendo/failures.md (FAIL-1, FAIL-2, FAIL-7, FAIL-8)"
  - "../../zendo/internals/commands.md (COMMAND-2, COMMAND-5, COMMAND-10)"
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-23, WRITE-26)"
  - "0042-a-command-answers-its-failure-and-a-safe-command-cannot-fail.md"
---

# 0044 A panic stops zendo at once

## Context

A panic is a defect of zendo, not the failure of a dependency (FAIL-1).

Since 2026-12-03 a guard (`src/runtime/guard.rs`) catches the panic of a command, sends it to the
core as the failure of the command, and lets the thread go on. No requirement stated that choice.
COMMAND-10 (ADR 0042) took the guard to the thread of the loop.

The guard has three costs:

- The state that a panic leaves is not known: the next write can put a wrong text into a file of
  the user.
- The code has two habits for a poisoned lock: one part panics again, the rest takes the data.
- Each path needs its own guard, and a wrong one is silent: on the thread of the loop the hook
  gives the terminal back (FAIL-8) before the guard catches, so zendo runs on with no screen.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. Catch each panic and go on (today) | The text in the editor stays; one failed command does not end the work | A run on a state that is not known; a guard on each path |
| B. A panic stops zendo at once; a report says what happened | Nothing touches the data of the user after the defect; the least code runs on a state that is not known | The text since the last save is lost |
| C. A panic stops zendo; before the end, the unsaved text goes to `name~~` | The text is not lost | Code reads a model that can be half changed and writes beside the files of the user after the defect |

## Decision

Option B.

- If any thread of zendo panics, then zendo shall end at once: it shall perform no further
  command, and shall not write, move or delete a file of the user or a backup.
- zendo shall not save the unsaved text of the editor: the text since the last save is lost.
- The end is in the panic hook, on the thread that panicked. Each command of zendo sets the hook
  as its first step. The hook first stops each start of a command and of a write in the process;
  then it writes the report, gives the terminal back (FAIL-8), prints the message, and ends the
  process with an exit status that is not zero, with a time limit, also when the terminal takes
  no byte. No thread unwinds, so no thread sees a poisoned lock.
- The message shall say that zendo stopped by a defect of its own, that the saved files are as
  they were, where the report is, and, when zendo held the terminal, that the text since the last
  save is lost.
- The report shall be a file of zendo itself, `.zendo/panic.log`, not user data: the text of the
  panic, its place in the code, the thread, the version of zendo, and the trace of the stack.
  zendo shall add each report to the file.
- If the write of the report fails, then zendo shall still print the message, with the text of
  the panic, and end.
- No code of `src` shall call `catch_unwind`.
- A lock that a panic poisoned, and the join of a thread that panicked, shall panic at the next
  use: no code goes on with either.
- A write of user data that runs when the panic comes stops with the process: its backup keeps
  the content before the write (FAIL-7), and the next start asks which version stays (WRITE-23).

COMMAND-2 keeps its text: a panic is no result of a command. COMMAND-10 is retired. The
specification of the failures gets the requirements above with new identifiers.

## Consequences

- `src/runtime/guard.rs` loses `guarded`, `caught` and `safe`; a function that names a command
  for a failure of a dependency stays only where a caller needs it. `Executor::safely` goes, and
  so does the `catch_unwind` of the journal worker of the board.
- Each recovery of a poisoned lock in `src` becomes `lock().unwrap()`. A check in `cargo test`
  finds `catch_unwind` and each form that goes on after a poisoned lock in the code of `src` that
  is not a test.
- The messages of the core for a command or an ask of the board that ended by a panic go.
- The tests of the failure of a command after a panic go. The end is tested through the program
  `zendo-mock-panic` and `tests/sessions_term/panic_probe.rs`.

The stop covers the commands of the executor and the writes of `zendo::atomic`. Work that a service
or the sync of the notes has in hand, such as a push, goes on until the end. So does a copy, a board
batch or a telemetry record in the queue of its worker: none writes user data or backups. Only the
TUI waits for the end by a panic of another thread before it gives its own exit status.

Open, for the user: the time limit of the end is 5 seconds in the code, and an end at the limit
prints no message; the file of the reports has no size limit, and the text of a panic can hold
text of the user.

## Verification

- A panic on the thread of the loop, in a command in order, in a command on its own thread, and
  on any other thread, which stands for a worker: each ends the program with the terminal
  given back, the message printed, and an exit status that is not zero.
- After the panic, the folder of the test is as it was: no file and no backup is new, changed or
  gone, and a write that waits in the lane is not started.
- The report holds the text of the panic, the thread, the version and a trace; a second panic of a
  later run adds a second report.
- With no file for the report, the message still shows the text of the panic.
- Two threads that panic at once end the program once.
- The check of `catch_unwind` and of poisoned locks passes with no exception.
