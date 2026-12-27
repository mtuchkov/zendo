---
status: "approved"
approved: "2026-12-15"
date: "2026-12-15"
note: "From issue #319, step 4, and the decision of the user on #226 of 2026-12-15: no exception for the commands with no answer. Revision 2: the owner of the work decides the answer; COMMAND-2 is split into COMMAND-2, COMMAND-8, COMMAND-9 and COMMAND-10 (User, 2026-12-15). Revision 1 was approved on 2026-12-15 and conflicted with TELEM-11, ADR 0035 and COMMAND-2. The check of #226 stays off in #177; typed answers in #188 take its place. The user approved revision 2 on 2026-12-15. ADR 0044 replaces the part on the guard of a panic: a panic ends zendo, and COMMAND-10 is retired (User, 2026-12-15)."
sources:
  - "../../zendo/internals/commands.md (COMMAND-2, COMMAND-5, COMMAND-8 to COMMAND-10)"
  - "../../zendo/internals/components.md (COMP-5, COMP-6)"
  - "../../zendo/internals/tickets-and-cancellations.md (TICKET-1, TICKET-6 to TICKET-8)"
  - "../../zendo/failures.md (FAIL-1, FAIL-6)"
  - "../../zendo/telemetry.md (TELEM-5, TELEM-11)"
  - "../../zendo/attention.md (ATTN-1), ../../zendo/attention-sound.md (ATTN-12)"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0035-the-writer-of-the-frames-has-a-terminal-of-its-own.md"
---

# 0042 A command answers its failure, and a command whose work a worker owns gets no answer

## Context

COMP-6 asks the runtime to give the result of a command as a message of the component that asked.
The check of #226 found commands with no answer. Seven of them are settled here:

| Command | Who owns the result of the work |
| ------- | ------------------------------- |
| `Log(lines)` | the runtime: `log_line` appends to `.zendo/agent.log` and drops the error (#354) |
| `Copy(text)` | the runtime: after OSC 52, `copy_outside` gives the text to pbcopy, wl-copy, xclip or xsel in a detached thread |
| `Record(event)` | the writer of the telemetry: the command only puts the event in memory (TELEM-5); a failed write stays silent (TELEM-11) |
| `Attention(Ring)` | the writer of the frames: the loop puts the bell into the bytes of the next frame (ADR 0035); on macOS the player (`afplay`) owns the sound and falls back to the bell (ATTN-12) |
| `Fonts(Escape)` | the writer of the frames, as the bell |
| `Cancel(task, ticket)` | the memory of the runtime: `Executor::run` aborts the task (TICKET-6 to TICKET-8) |
| `NoteFollowed { asked }` | the memory of the runtime: `Placed::remove` drops a name (NOTE-35) |

The commands of the services (agent, terminals, link, find, language servers, music) answer
through the subscription of their owner; they are not settled here.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. A type with no answer for all seven | The type states the fact | `Log` and `Copy` hide a failure (FAIL-1) |
| B. An answer for each, also on success | COMMAND-2 as it was | Messages that no `update` reads; a second message for each event of the telemetry |
| C. The owner of the work decides: a failure answer where the runtime owns the result and success tells nothing, no answer where the work stays in memory or goes to a worker | Each failure reaches its owner; no traffic on success; workers keep their own specifications | An enum `SafeCmd` per component that has one; COMMAND-2 splits |
| D. A marker `no answer`, or an exception | No code | A list; rejected by #229 |

## Decision

Option C, with the split of COMMAND-2 that the user approved on 2026-12-15.

- When `Log` or `Copy` fails, the runtime shall send a failure message of the owner of the command
  (COMMAND-8), and it shall send no message on success.
- When no clipboard tool takes the text of a `Copy`, the failure shall name the tools and say that
  the copy went only to the terminal (FAIL-6).
- The owner shall show each kind of failure once (FAIL-1).
- The core shall state each command of COMMAND-9 as a variant of an enum `SafeCmd` of its
  component, carried as `Cmd::Safe(SafeCmd)` so that it keeps its place in the order of a step.
- A parent shall wrap the `SafeCmd` of a child in its own, as it wraps a message (COMP-5).
- The first safe commands shall be `app::SafeCmd::{Cancel, NoteFollowed, Record}`,
  `attention::SafeCmd::Ring` and `fonts::SafeCmd::Escape`.
- The work of a safe command shall run under the guard, also where the loop takes it before
  `perform`, so that a panic sends its failure (COMMAND-10). Replaced by
  [ADR 0044](0044-a-panic-stops-zendo-at-once.md).
- A command shall hand its work to a worker with no answer only where no state of the model depends
  on the outcome of the work.

The last rule keeps `Music` out of `SafeCmd`: the model of the music is in the core (#240), so the
outcome of the player comes back through the subscription of its owner.

## Consequences

- `log_line` returns its error, so the fix of #354 also covers the log of `Background`; that
  failure is a message of `background`.
- `copy_outside` keeps the tool on its own thread, so that no write of a document waits behind a
  copy in the lane, and sends the failure through the sink of the executor, as `guard::caught` does.
- A safe command stays in the stream of commands: `NoteFollowed` stays behind its write in
  `lane.rs`, `cmd_order.rs` and `exit.rs` (NOTE-35, FILES-13).
- The matches change in `executor.rs`, `driver.rs`, `driver_steps.rs`, `terminal_effects.rs`,
  `services.rs`, `perform.rs`, `perform_fonts.rs` and the core (`app/attention.rs`,
  `app/fonts.rs`, `task.rs`); `Cmd::Attention` goes with the only variant of `attention::Cmd`.
- The entries of `[tea_flat_messages_kept]` for `Cancel` and `Record` go, and
  `governance_exceptions` drops by 2; `Cmd::Safe` is a new flat variant and `NoteFollowed` leaves,
  so `tea_flat_messages` stays.
- The comments that cite COMMAND-2 for a panic of a safe command cite COMMAND-10. Replaced by
  [ADR 0044](0044-a-panic-stops-zendo-at-once.md).
- A new command must choose: a result (COMMAND-2), a failure answer (COMMAND-8), or `SafeCmd`
  (COMMAND-9).
- The check of #226 does not run in #177. The typed answers of phase 3 (#188, ADR 0043) make the
  choice a type: a function that performs a safe command returns `()`.

## Verification

- The acceptance tests of COMMAND-8 and COMMAND-9 in `commands.md`.
- A missing clipboard tool sends its failure once; a second copy shows nothing new.
- A panic in the work of `Cancel` on the loop thread sends the failure of the guard.
- `crates/zendo-checks/tests/governance/one_arm.rs` and the counts of `[tea_flat_messages_kept]` as stated above.
