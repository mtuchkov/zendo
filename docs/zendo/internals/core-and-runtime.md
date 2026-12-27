---
status: "implemented"
approved: "2026-11-29"
revision: "1"
date: "2026-11-21"
parent: "internals.md"
next: "messages.md"
level: "the division of the TUI into a core that decides and a runtime that does"
note: "From the chapter Core and Runtime of the zendo book, the target architecture (User, 2026-11-20), and from the decisions of the user of 2026-11-21 on the start. On 2026-12-08 the user asked for its acceptance tests; with them in the code, the status is implemented. Step C6 of the plan of real boundaries (#177, 2026-12-24) changed the acceptance tests of CORE-1 and CORE-8 to read the clippy files and the crates, not the source; the requirements did not change. Part 12a of step R1 (2026-12-26) retired the source checks of the core that the compiler and the crates hold (ADR 0050); the requirements did not change. The new steps are auto-approved for the final review of the user."
---

# Core and runtime

Sources: the chapter [Core and Runtime](../../book/01-decide-and-do.md) of the zendo book.

Parent: [Internals of the TUI](internals.md).

## Two parts

**The core decides.** It holds all the state of the application: the open document, the cursor,
the chats, the mode. When an event occurs, the core decides how the state changes and what zendo
does outside. The core does nothing outside itself: it reads no file, uses no network, and reads no
clock.

**The runtime does.** It reads the keyboard, writes to the disk, talks to the agent, and draws on
the screen. It makes no decision of its own: it does what the core tells it. The services (the
agent, the PTY sessions, git, find, the disk, the music, the board) do the IO for the runtime.

The division gives two qualities:

- The core never waits for a slow operation, because no slow operation runs in the core. The disk
  and the network cannot stop the screen.
- A test of the core gives it an event and checks the result. It needs no temporary folder, no
  mock agent and no delay.

## The start

The runtime reads the config synchronously: this is the one read before the screen (User,
2026-11-21). Then `init` gives the first model and the first commands, with no IO:

```rust
fn init(config: Config) -> (Model, Vec<Cmd>)
```

The first frame draws from that model. Each other thing comes through a command, after the first
frame: the saved state, the last document, the file tree, the connection to Claude. zendo does not
wait for Claude. If Claude does not answer, the status bar shows the failure (ZENDO-2), as the
[failure default](../failures.md) says.

The form of an event is in [Messages](messages.md), the form of an order to the runtime in
[Commands](commands.md), and the loop of the runtime in [Async IO](async-io.md).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| CORE-1 | Ubiquitous | The core shall do no IO: it shall not use the file system, the network, a clock, a process or the asynchronous runtime. | User, 2026-11-20 |
| CORE-2 | Ubiquitous | The core shall hold all the state of the application and shall make each decision: how the state changes when an event occurs, and what the runtime does outside. | User, 2026-11-20 |
| CORE-3 | Ubiquitous | The runtime shall make no decision of its own: it shall call a service only for a command or a subscription of the core, and shall give each result to the core. | User, 2026-11-20 |
| CORE-4 | Ubiquitous | The core shall be testable with values only: a test shall give a model and an event, and shall check the new model and the orders to the runtime, with no file, no agent and no wait. | User, 2026-11-20 |
| CORE-6 | Event | When zendo starts, the runtime shall read the config synchronously, and `init` shall give the first model and the first commands from the config, with no IO. | User, 2026-11-21 |
| CORE-7 | Ubiquitous | The first frame shall not wait for Claude, for the saved state or for a document: each of them shall come through a command. | User, 2026-11-21; Design |
| CORE-8 | Ubiquitous | The core and its tests shall not name the runtime. | User, 2026-11-28 |

### Acceptance tests

**`the_core_uses_no_io`** (unit test, `crates/zendo-checks/tests/governance/clippy_files.rs`; verifies CORE-1)

- Given the clippy files of base and of the core and their `lib.rs`.
- When the test reads what they forbid.
- Then they forbid the file system, the network, a clock, a process, a thread and the standard
  streams, and their `lib.rs` forbid these lints in the lib, the only target of these crates, with
  no doc tests (`workspace::base_and_the_core_have_only_a_lib`,
  `doc_tests::base_and_the_core_have_no_doc_test`), so clippy fails each call of base or the core
  that a list names and no `allow` turns it off; the build fails each path to tokio.
  Clippy does not see a print macro in the body of a local `macro_rules!`, nor code that a unix
  build does not compile (ADR 0049).

**`a_key_gives_a_new_model_and_an_order`** (unit test; verifies CORE-2, CORE-4)

- Given a model with the file tree, the file `notes/a.md` selected, and no folder on the disk.
- When the test gives the keys of the delete and of its confirmation to the core.
- Then the core returns the order to delete `notes/a.md`, the model shows that the delete runs, and
  the test touched no file and waited for nothing.

**`the_runtime_does_only_what_the_core_asks`** (scenario test with fake services, `crates/zendo-runtime/src/runtime/terminal_scenario_tests.rs`; verifies CORE-3)

- Given the runtime with fake services that record each call.
- When a scenario of keys, answers and events runs.
- Then each recorded call belongs to a command or a subscription that the core returned in the
  scenario, and each answer of a service came to the core.

**`the_first_frame_does_not_wait`** (scenario test with fake services; verifies CORE-6, CORE-7)

- Given a config, a fake agent that gives no answer, and a fake disk that holds each read.
- When zendo starts.
- Then `init` returns the first model and the commands of the connection and of the reads, the
  first frame draws, and the status bar shows that Claude does not answer after its time limit.

**`the_core_does_not_name_the_runtime`** (unit test, `crates/zendo-checks/tests/governance/workspace.rs`; verifies CORE-8)

- Given the crates of the workspace, as `cargo metadata` gives them.
- When the test reads the dependencies of the core and of the crates that it and its tests take.
- Then none depends on the runtime or the root, so the compiler refuses each path to them.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| CORE-5 | Ubiquitous | A service shall talk to the core only through the runtime: it gets commands, and it gives messages. | Design |
