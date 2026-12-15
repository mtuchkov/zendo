---
status: "approved"
approved: "2026-12-15"
date: "2026-12-15"
note: "From issue #319, step 4, and the decision of the user on #226 of 2026-12-15: no exception for the commands with no answer. On 2026-12-15 the user chose in chat the answer on a failure for four commands and a SafeCmd for the other two, asked that the IO rule of a SafeCmd name the walk that does not check it yet, and approved this record."
sources:
  - "../../zendo/internals/core-and-runtime.md (COMP-5, COMP-6, TICKET-1)"
  - "../../zendo/failures.md (FAIL-1, FAIL-6)"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "AGENTS.md (Architecture: the core and the runtime)"
  - "tests/governance/app_graph/tea_answers.rs (the key tea_answers_to_another_owner, #226)"
  - "src/core/app/cmd.rs, src/runtime/perform.rs, src/runtime/terminal_effects.rs, src/runtime/lane.rs, src/runtime/executor.rs"
---

# 0042 A command answers its failure, and a safe command cannot fail

## Context

COMP-6 asks the runtime to give the result of a command as a message of the component that asked.
The check of #226 (`tea_answers_to_another_owner`) counts a command whose answer goes to another
component, and a command with no answer: no list keeps it out (#229).

Six commands of the core send no answer today:

| Command | What the runtime does | Can it fail outside zendo |
| ------- | --------------------- | ------------------------- |
| `Log(lines)` | appends to `.zendo/agent.log` (TRUST-10); drops the error (#354) | yes: the file |
| `Record(event)` | the service of the telemetry appends one event (TELEM-1) | yes: the file |
| `Copy(text)` | writes OSC 52 to the terminal, then gives the text to a clipboard tool of the system | yes: no tool takes the text |
| `Attention(Ring)` | writes the bell to the terminal (ATTN-1, ATTN-12) | yes: the terminal |
| `Cancel(task, ticket)` | the executor aborts the task in its own memory (TICKET-6, TICKET-7) | no |
| `NoteFollowed { asked }` | removes a name from a map of the runtime in memory (NOTE-35) | no |

`Pointer(ReadScreen)` is not in this list: the loop answers it through `executor.tell` in
`terminal_effects.rs`, which the check does not read yet (#319 step 5, #254).

The check cannot tell "no answer by design" from "a lost answer", and four of the six hide a
failure (FAIL-1).

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. A type `Effect` for all six: no answer, by type | The type states the fact | The core never hears of a failure; FAIL-1 stays broken for four commands |
| B. An answer for each command, also on success | One rule, no new type | Messages that no `update` reads; an arm for each after #318; a second message for each `Record` |
| C. An answer only on a failure for the four that can fail, and a type `SafeCmd` for the two that cannot | The core hears each failure (FAIL-1); no traffic on success; the type states which commands cannot fail | One small enum; the check reads one more rule |
| D. A marker `no answer`, or an exception | No code | A list; rejected by #229 |

## Decision

Option C.

**Commands that can fail.**

- When the runtime performs `Log`, `Record`, `Copy` or `Attention(Ring)` and the work fails, the
  runtime shall send a failure message of the owner of the command, with the error.
- The runtime shall send no message when such a command succeeds.
- When no clipboard tool of the system takes the text of a `Copy`, the runtime shall send the
  failure; the text of the failure shall say that the copy went only to the terminal (FAIL-6).
- The owner shall show each failure of one kind once (FAIL-1): a copy over SSH with no clipboard
  tool fails on each copy and shows once.

**Safe commands.**

- A safe command is a command whose work cannot fail outside zendo: it touches no dependency, only
  the memory of the runtime. A failure of a safe command is a defect of zendo, not a failure of a
  dependency; it does not count.
- The core shall state each safe command as a variant of an enum `SafeCmd` of its component, not
  of its `Cmd`.
- A component shall return a safe command in its commands as `Cmd::Safe(SafeCmd)`, so that it
  keeps its place in the order of the commands of one step; a parent shall wrap the `SafeCmd` of a
  child in its own (COMP-5).
- The runtime shall send no message as the result of a safe command.
- The first safe commands: `app::SafeCmd::Cancel` and `app::SafeCmd::NoteFollowed`.

**The check.** `tea_answers_to_another_owner` shall count:

- a variant of a `Cmd` with no answer of its owner (an answer that only a failure sends is an
  answer);
- a variant of a `SafeCmd` whose work builds a message;
- a variant of a `SafeCmd` whose work calls the file system, a process, the network or a write to
  the terminal.

The work of a command is all the code that the runtime runs for it: from each place that takes a
command (`perform`, `Executor::run`, `terminal_effects`, the services), through calls of functions
and methods, in every module of the crate, at any depth. The walk of #226 starts only at `perform`,
follows only free functions, and stays in `src/runtime`, so it sees neither `Cancel` (taken in
`Executor::run`) nor the work of `NoteFollowed` (the method `Placed::remove`). Until the walk
covers the work (#319 step 5, #254, #251), the rule on the IO of a `SafeCmd` is not checked, and a
pass of the check is no evidence of it.

## Consequences

- The four commands get a failure message each, or one shared failure message per owner; the
  owner shows it as a status line. This fixes #354.
- A `SafeCmd` stays in the stream of commands, so the lanes of `src/runtime/lane.rs` keep their
  order: `NoteFollowed` stays behind the write that placed the note.
- A new command must choose: an answer of its owner, a failure answer, or `SafeCmd` with no IO.
- The key `tea_answers_to_another_owner` drops by 6. With steps 1–3, 5 and 6 of #319 it reaches 0.

## Verification

- Fixture tests of the check: a failure answer passes; a `SafeCmd` with no message and no IO
  passes; a `SafeCmd` that sends a message counts; a `SafeCmd` that writes a file counts, also
  when the write is in a method, in a module outside `src/runtime`, or in a command that
  `Executor::run` takes before `perform`.
- Tests of the four commands: a failed append, a missing clipboard tool and a failed write to the
  terminal each send their failure once; a success sends nothing.
- `tests/graph-baseline.toml`: `tea_answers_to_another_owner = 0`, strict.
