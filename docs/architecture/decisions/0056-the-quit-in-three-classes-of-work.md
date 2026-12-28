---
status: "draft"
date: "2026-12-28"
note: "From issue #73 and pull request #447. The user decided (relayed) that zendo stops taking input at the quit and waits for its background jobs. The split of the work of the quit into three classes, and the notice and the kill as commands of the core, wait for the review of the user."
sources:
  - "The user (relayed): \"zendo should stop accepting user input and wait for background jobs completion\""
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0050-the-compiler-holds-the-rules-of-the-core.md"
  - "../../zendo/internals/file-writes/file-writes.md (WRITE-7)"
  - "../../zendo/internals/file-writes/quit-waits.md (WRITE-41 to WRITE-45, WRITE-49, WRITE-54, WRITE-55)"
  - "../../zendo/internals/file-writes/quit-services.md (WRITE-46 to WRITE-48, WRITE-50 to WRITE-53)"
---

# The quit in three classes of work

## Context

At the quit, zendo waited 2 s for its writes and then gave up what still ran: a save of a large
document could be lost with no word and no backup. Other work runs at the quit too: the agents and
the programs of the terminals, the language servers, the journal of the board, and the watches of
the disk and the tree. Each needs a different end. A write of user data must end, or the user must
see that it did not. A service only needs to stop what it holds. The end of the process only needs
a short limit.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------ | ------------------ |
| One limit for all the work of the quit, as before. | Simple. | A slow write is lost; a service that stops slowly takes the time of the writes. |
| The runtime waits for the writes and stops the services by itself. | No new message. | The runtime decides when and how long (CORE-3); the window of a failed write cannot go back to a working zendo. |
| Three classes, each decided by the core: the writes, then one notice to the services, then the end. | Each class gets its own end; the core decides each step, and the runtime only performs commands and reports facts. | Two commands and one fact more; the core keeps the time of the notice. |

## Decision

The proposal, which waits for the review of the user, is the third option.

- **The foreground ends with the input.** Once the steps of the quit decided it, zendo takes no
  input but for the window of the quit or a question on top, and waits for its writes with no time
  limit. A write that fails, or gives no answer for 10 s, opens the window of the quit.
- **The background gets one notice.** Once no write waits or failed, and the runtime told after the
  last step that returned a change in order, the steps of the quit included, that no change in order
  runs, the core returns the command of the notice: the programs of the terminals get their hang-up,
  the journal of the board takes no new ask, and the subscriptions of the core end, so the watches
  and the language servers stop. The runtime tells the count of what still stops. Two seconds later
  the core returns the command of the kill: what is left is killed, and the ask of the board is
  waited for no longer.
- **The jobs of the end run last.** Then the exit ends the writer of the frames and gives the
  executor its one time limit, as before.

The core shall decide the notice and the kill of the quit, and the runtime shall only perform
them and report what still stops.

## Consequences

- The window of the quit can go back to a working zendo until the notice; after it, the window
  offers only the forced close.
- The router of the runtime still names which commands in order the quit waits for: a known limit
  of CORE-3 in ADR 0050.

## Verification

- `the_exit_waits_for_the_writes` (WRITE-7) and `back_in_the_window_of_the_quit_keeps_the_services`
  (WRITE-46): the quit waits for its writes, and the services get no notice before them.
- `the_notice_and_the_kill_are_commands_of_the_core`, `the_ending_decides_the_notice_and_the_kill`,
  `a_change_in_order_of_the_steps_of_the_quit_comes_before_the_notice`,
  `try_again_of_a_change_in_order_gives_no_notice` and
  `the_exit_tells_the_fact_again_while_the_program_has_it_old`: the core decides the notice after a
  fact of the changes in order that follows its last change in order, and the kill 2 s later.
- The snapshot `tests/snapshots/quit-programs.frames`: the line of the programs that stop, and the
  window that offers only force close.
