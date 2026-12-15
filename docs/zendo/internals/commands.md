---
status: "implemented"
approved: "2026-12-15"
revision: "2"
date: "2026-11-21"
parent: "internals.md"
prev: "messages.md"
next: "model.md"
level: "the command as the one output of the core to the outer world, and the way of its result back into the core"
note: "From the chapter Commands (Cmd) of the zendo book, the target architecture (User, 2026-11-20). Revision 2: COMMAND-2 is split by the owner of the work into COMMAND-2, COMMAND-8, COMMAND-9 and COMMAND-10; the user approved the four sentences and the whole revision on 2026-12-15 (ADR 0042)."
---

# Commands

Sources: the chapter [Commands (Cmd)](../../book/03-commands.md) of the zendo book.

Parent: [Internals of the TUI](internals.md). The commands of the command line (`zendo setup`,
`zendo doctor`) are a different topic: see [Commands](../cli/cli.md), with the IDs `CMD`.

## A command is an order

A [message](messages.md) describes what occurred. A command describes what to do. A command is a
value: a description of an action. It does nothing itself. Examples: delete a file, write a file,
send to the agent, copy to the clipboard, ring the bell.

`update` gets a message, changes the model, and returns a list of commands:

```rust
fn update(model: &mut Model, msg: Msg) -> Vec<Cmd>
```

The runtime takes the list and does the commands. All commands are one enum, `Cmd`: it is the full
list of what zendo does with the outer world.

## The loop closes

The result of a command that the runtime does for the core comes back into the core as a new message. For the delete of a file:

1. The user confirms the delete. A message of the key comes.
2. `update` returns the command to delete `notes/a.md`.
3. The runtime deletes the file. During this time, the core is free ([ASYNC-1](async-io.md)).
4. The runtime sends the message that the file is deleted, or the message that the delete failed.
5. `update` removes the file from the tree, or shows the failure.

A failure comes by the same path as each other event. `update` decides what the user sees; the
[failure default](../failures.md) says what that is. The answer can come late or in the wrong
order: see [Tickets and cancellations](tickets-and-cancellations.md).

## Who owns the result

Retired: COMMAND-10 (the failure of the guard for a safe command that panics), because a panic stops
zendo: FAIL-9 of the [failure default](../failures.md) and
[ADR 0044](../../architecture/decisions/0044-a-panic-stops-zendo-and-the-unsaved-text-goes-to-a-backup.md)
(User, 2026-12-15). Retired identifiers are never reused.

The answer of a command depends on who owns the result of its work
([ADR 0042](../../architecture/decisions/0042-a-command-answers-its-failure-and-a-safe-command-cannot-fail.md)):

- The runtime does the work for the core: the core gets the result, a success or a failure
  (COMMAND-2), as for the delete of a file.
- The success tells the core nothing: the core gets only a failure (COMMAND-8), as for a line of
  the log or a copy to the clipboard.
- The command only changes the memory of the runtime, or hands its work over to a worker that owns
  the result: the core gets no answer, and the worker handles a failure as its specification states
  (COMMAND-9), as for the abort of a task, an event of the telemetry or the bell. A failure of the
  work of a worker is no failure of the command: COMMAND-5 covers COMMAND-2 and COMMAND-8.

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| COMMAND-1 | Ubiquitous | Each effect of zendo on the outer world shall be a command: a value that `update` returns and that the runtime does. | User, 2026-11-20 |
| COMMAND-2 | Event | When a command whose work the runtime does for the core ends, the runtime shall send its result to the core as a message, for a success and for a failure. | User, 2026-11-20; User, 2026-12-15 |
| COMMAND-8 | Event | When a command whose success gives the core nothing to learn fails, the runtime shall send the failure to the core as a message, and it shall send no message when the command succeeds. | User, 2026-12-15 |
| COMMAND-9 | Ubiquitous | A command that only changes the memory of the runtime, or hands its work over to a worker that owns the result, shall get no answer; the worker shall handle each failure of that work as its specification states. | User, 2026-12-15 |

### Acceptance tests

**`a_decision_is_a_command`** (unit test; verifies COMMAND-1)

- Given a model with the file tree and the file `notes/a.md` selected, and no folder on the disk.
- When the test gives the messages of the keys of the delete and of its confirmation.
- Then `update` returns one command, the delete of `notes/a.md`, and the tree still shows the file.

**`the_result_of_a_command_comes_back_as_a_message`** (scenario test with fake services, `tests/sessions_term/core_messages.rs`; verifies COMMAND-2)

- Given the runtime with a fake disk that deletes the first file and fails for the second.
- When the user deletes two files.
- Then the tree does not show the first file, shows the second, and the screen shows the failure of
  the second delete once.

**`a_command_whose_success_tells_nothing_answers_only_its_failure`** (unit test of the runtime; verifies
COMMAND-8)

- Given a repository whose `.zendo` is a file, and one whose `.zendo` is a folder.
- When the runtime performs `AgentLog` (`agent_log::Cmd::Append`) in each.
- Then the first sends one failure that names the log file; the second sends nothing.

**`a_safe_command_gets_no_answer`** (unit test of the runtime; verifies COMMAND-9)

- Given a task under a ticket, the placed name of a new note, and a writer of the telemetry.
- When the runtime performs `SafeCmd::Cancel`, `SafeCmd::NoteFollowed` and `SafeCmd::Record`.
- Then the task is aborted, the name is gone, the writer holds the event, and no message comes.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| COMMAND-3 | Ubiquitous | The commands shall be one enum, so that the enum lists each effect of zendo on the outer world. | User, 2026-11-20 |
| COMMAND-4 | Ubiquitous | A command shall hold data only: it shall describe the action and shall not do it. | User, 2026-11-20 |
| COMMAND-5 | Unwanted | If a command fails, then only `update` shall decide what the user sees: the code that asked for the command shall have no other path for the error. | User, 2026-11-20 |
| COMMAND-6 | Ubiquitous | `update` shall return its commands and shall not wait for the result of one. | User, 2026-11-20 |
| COMMAND-7 | Event | When one action of the user saves a note and sends a question to the agent, the runtime shall send the question only after the write of the note ended. | User, 2026-12-01 |
