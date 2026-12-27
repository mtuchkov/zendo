---
status: "draft"
date: "2026-12-08"
version: "0.128.0"
spec: "../zendo/internals/internals.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "The user decided on 2026-11-29: the move is in place, one mechanism at a time, and it reaches main as one commit. Not reviewed by the user."
---

# Milestone: the core and the runtime for all of zendo

The TUI of zendo moves to the architecture of the zendo book
([ADR 0028](../architecture/decisions/0028-a-core-that-decides-and-a-runtime-that-does.md)): a
core that decides and does no IO, and a runtime that does. The rules were approved on 2026-11-29,
and [the tea demo](tea-demo.md) shows each of them in code. For the user, the screen then never
waits for the disk, for git or for the agent, and a write loses no text.

Children: [the structural refactor](structural-refactor.md), [Visual evidence](visual-evidence.md).

## Scope

In scope: each requirement of [Internals of the TUI](../zendo/internals/internals.md) and its
children, for the code of `src/app`, `src/ui`, `src/tui` and the way that they use the services
(the agent, the terminals, the documents, find, the board, the music, the processes).

Out of scope, with no milestone planned: a change of what a service does inside; the commands of
`zendo` that open no screen (`setup`, `doctor`, `upgrade`, `mcp`).

The move has eight stages. Each stage moves one mechanism in all of the TUI, and the tests pass
after each one.

| Stage | Mechanism | Requirements |
| ----- | --------- | ------------ |
| 1 | Each event is a message of one enum, and the time comes in the message. | MSG, CORE-2 |
| 2 | Each effect is a command; the start does no IO before the first frame. | COMMAND, CORE, ASYNC, TICKET |
| 3 | Each source of events is a subscription; the poll every 250 ms goes. | SUB, VIEW-8 to VIEW-11 |
| 4 | The layout is a pure function, the view changes no state, a click goes through the hit map. | LAYOUT, MOUSE, VIEW |
| 5 | The model is a tree of components; one active panel; the overlays are a stack; the keymap is data. | COMP, ACTIVE, OVERLAY, KEYMAP |
| 6 | The document has its geometry in the model and its decoration in the cache. | DOC |
| 7 | The writes are in place with a backup, with a queue for each path and a conflict dialog. | WRITE, FAIL-2, FAIL-7 |
| 8 | A writer thread writes the frames, and the runtime measures the budget. | FRAME, BUDGET, FAIL-8 |

## Temporary behavior

The stages are not releases: `main` gets the whole move as one commit (User, 2026-11-29). So no
behavior is temporary for the user. Between the stages, on the branch of the move:

- The model has an outbox for its commands until stage 5, where each component returns its own.
- `tests/core-baseline.toml` holds the number of each old pattern that is still in the code: files
  of the core that do IO, reads of a clock, changes of state in the draw, reads of the last frame,
  keys in the code, methods of the one large state. A count can only go down, and each is 0 at
  the end or names its reason.

## Acceptance

The milestone is accepted when:

- each acceptance test that a specification of the internals names is a test function and passes;
- the source checks of the demo pass for the core of zendo: no IO, no clock, no name of the
  runtime, no neighbor named by a component, only `update` changes a component, no key in the
  code;
- `cargo test` has no failure that `main` did not have before the move;
- each stage has a code review whose findings have outcomes;
- the terminal checks pass on a real terminal at 80 × 24 and at 200 × 60: the start, a note that
  is edited and saved, a chat turn, a terminal session, find, a conflict of a write, the exit.

## Open items

| Open item | Affected | Needed from |
| --------- | -------- | ----------- |
| The merge of a conflict (WRITE-12, WRITE-20 to WRITE-22) has no example in the demo. | stage 7 | Design |
| A terminal gives the core a snapshot of its screen and not its bytes: the specification has no requirement for it yet. | ASYNC-7, stage 2 | User |
| The acceptance with real Claude. | stages 2 and 3 | User |

## Completion record

Not completed: the user has not reviewed this record.

- The work: 637 commits on the branch `tea-architecture` after `main` at `3fc64d73`.
- Specifications: 16 of the 21 specifications of the internals are implemented, and
  `the_specifications_and_the_tests_agree` of `crates/zendo-checks/tests/governance/traceability.rs` finds no gap. Four
  wait for scenario tests with fake services: `async-io`, `core-and-runtime`, `messages`, and
  `model`, whose test needs a copy of the model; their parent `internals.md` waits with them.
- Source checks: `crates/zendo-checks/tests/governance/core_source.rs` and `crates/zendo-checks/tests/governance/core_update.rs` pass. Each
  number left in `tests/core-baseline.toml` names its reason: the 25 public fields of `App`, the
  wrapper of the view, two writes of tests, and two cells that are no models.
- `cargo test`: 2,668 tests passed and 8 skipped on the last tree.
- Code reviews: each stage has a report whose findings have outcomes; the reviews of stage 8 go on.
- Terminal checks: in tmux at 120 × 40 and 200 × 60, the start, edits and saves, the float, the
  terminals and the exit. The checks at 80 × 24 and the acceptance with real Claude did not run.

Open for the user: the time budget on very large notes and lines, and on `main` the open of the
chat on a long transcript and of every folder of a large tree, each over the 8 ms of BUDGET-1;
the choices of the measurements; the questions of ADR 0035 on the terminal of the frame writer;
the words for Enter inside an indent; the text of the open question of ATTN-1; a run where zendo
ignored every key, not reproduced; the numbers of the core baseline; the four specifications and
their parent.
