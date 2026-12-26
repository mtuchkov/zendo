---
status: "approved"
approved: "2026-12-15"
date: "2026-12-15"
note: "From issues #226, #319 and #188. On 2026-12-15 the user chose typed answers in phase 3 (#188) in place of the graph check of #226, which stays off in #177, and approved this record. ADR 0044 replaces the part on the guard of a panic: a panic ends zendo, and COMMAND-10 is retired (User, 2026-12-15). The addendum of step S6 (2026-12-25) is auto-approved for the final review of the user."
sources:
  - "../../zendo/internals/components.md (COMP-5, COMP-6)"
  - "../../zendo/internals/commands.md (COMMAND-2, COMMAND-4, COMMAND-8 to COMMAND-10)"
  - "../../zendo/internals/tickets-and-cancellations.md (TICKET-1)"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0042-a-command-answers-its-failure-and-a-safe-command-cannot-fail.md"
---

# 0043 The runtime answers a command through a function typed by its owner

## Context

COMP-6 asks the runtime to give the result of a command as a message of the component that asked.
Today each function of the runtime returns `Msg` or `Vec<Msg>`, so it can build a message of any
component. The check of #226 walks the graph to find an answer that goes to another owner. Its
walk is a heuristic: it starts at `perform`, follows free functions of `crates/zendo-runtime/src/runtime` at most 4
calls deep, and does not read `executor.tell`. A refactor that moves the code of an answer into
such a place drops the number while the defect stays.

Each misroute that the check found began in the core: a command moved to a new owner, and the
runtime still answered the old one (`conflicts` in #284 answered `docs::News::Backup`; `Writes`
answered `app::Msg::NotePlaced`).

In Elm, `Cmd msg` carries the function of its owner that turns the result into a message, and
`Cmd.map` wraps it for the parent; COMP-6 holds by construction. In Rust a closure in a command
breaks COMMAND-4 (a command is data, compared with `PartialEq` in the tests), and a function
pointer cannot hold the wrap of a parent.

Measured at d653b982: 57 functions of the runtime return `Msg`, about 131 places build one, 25 arms
of `perform`, 31 sends through `executor.tell` or a sink, 7 services, 25 test files of the runtime.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. The graph check of #226, made fail-closed | No change of the runtime | A heuristic: each new place that takes a command needs a new rule; false alarms |
| B. A closure of the owner in each command | As in Elm | Breaks COMMAND-4 and each test that compares commands |
| C. The owner in the type of the function that performs the command | The compiler enforces COMP-6; commands stay data | 5 to 8 pull requests of the runtime |

## Decision

Option C, in phase 3 (#188), which already rewrites the calls of the runtime past
`update`.

- The runtime shall perform the commands of each component in a function whose type of return
  holds only the answers of that component: `Vec<News>` for a result (COMMAND-2),
  `Option<Failure>` for a failure answer (COMMAND-8), `()` for a safe command (COMMAND-9).
- The dispatch of `perform` shall wrap the answer of a component once, with `From`, into the
  message of its parent.
- A service shall send through a channel typed by the component that owns its answers, and the
  channel shall wrap the answer at the entry of the loop.
- Where one worker answers several children of a group, its channel shall be typed by the group,
  and the group shall route by its own `update` (COMP-3).
- The guard shall stay one path for the failure of a panic (COMMAND-10), outside the typed return.
  Replaced by [ADR 0044](0044-a-panic-stops-zendo-at-once.md).

## Consequences

- When a command moves to another owner in the core, the runtime stops compiling until it answers
  the new owner.
- The core does not change: `update` returns the same commands, and the tests of a component
  (COMP-4) stay. The `From` chains of COMP-5 exist for most components after #187.
- The tests of the runtime compare the answer of a component, with no wrap.
- The order of commands (`lane.rs`, `cmd_order.rs`, `exit.rs`) does not change.
- A wrong variant of the right owner (`Found::None` for `Found::Both`) is not caught; the tickets
  stay a check at run time (TICKET-1).
- The check of #226 is not needed when the last component moves; until then critics measure it by
  hand for each pull request that moves a command to another owner.

## Verification

- A compile-fail test (`trybuild` is not a dependency; a doc test with `compile_fail`) shows that a
  function of `conflicts` cannot return a message of `docs`.
- `cargo test` passes with no change of the snapshots.

## Addendum: the answers of a closed pillar (step S6, 2026-12-25)

Where the runtime may name only the types of a pillar (step S6), each kind of effect of the pillar
shall have one small type of the pillar for its answers, such as `agent::Scan`, `agent::Stop`,
`agent::LogLines` and `agent::RecapRead`, whose constructors build only the answers of that effect;
the function of the runtime that performs the effect shall return that type, and the dispatch of
`perform` shall wrap it once with `From`. The command of the effect shall carry its data in a
variant of the command of the pillar, so that the dispatch matches it with no `Option` that could
drop a mismatch.

What the compiler then holds: the function of an effect cannot return the answer of another
effect, so a stop cannot answer with a scan, and a source of scans cannot send the answer of a
stop. What it does not hold: a constructor of the answer type may build any answer of its effect,
as the message of the child did; and inside the pillar two answer types may carry the same message
of a child, which the pillar routes by its own `update`. Nor does it hold that each arm of the
dispatch calls the function of its own effect: the dispatch turns each answer into the message of
the pillar, so an arm can return the answer of another effect of the same pillar, as the arm of the
dropped files of the chat inputs can return a list of files. The review of the dispatch checks
that each arm calls the function of its own effect.
