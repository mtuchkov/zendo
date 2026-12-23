---
status: "draft"
date: "2026-12-22"
note: "Auto-approved for the final review of the user (2026-12-22). From the decision of the user of 2026-12-22: the middle way between the strict component rules of ADR 0028 and idiomatic Elm. The rows of COMP-2, COMP-3 and COMP-5 in the specification change only after the review of the user."
sources:
  - "The user, 2026-12-22: the middle way for the rules of The Elm Architecture in zendo; update the criteria of TEA and Elm purity"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0045-pillars-over-a-shared-platform.md (PILLAR-4)"
  - "0047-a-weight-for-the-edges-of-the-app-graph-and-the-pairs-that-close-its-cycles.md"
  - "../../zendo/internals/components.md (COMP-2, COMP-3, COMP-5)"
  - "../../guides/elm-refactoring.md (pattern 4)"
  - "tests/governance/app_graph.rs, tests/graph-baseline.toml, tests/app-graph.md"
---

# 0048 Opaque modules, and decisions with their data

## Context

ADR 0028 made the TUI a core that decides and a runtime that does. The component rules of
[Components](../../zendo/internals/components.md) go further than Elm: any read of the model of
another component is debt (COMP-2), each change between components goes through an out-message
(COMP-3), and the check of COMP-5 counts each variant of a parent that wraps no message of a child.

The app graph counts these reads: `tea_edges_past_the_parent` 260 and `graph_foreign_reads` 486 on
2026-12-22. Elm treats a read through the functions of a module as normal: the type is opaque, and
its module decides what others may see. The defects that the reviews of #290 and #314 found were of
another kind: a decision about data taken outside the module that owns the data, such as a parent
that read a getter of its child and chose the command itself.

The decision needed: rules and checks that count that defect and leave a read through a function
alone, with the Rust compiler as the guard where it can be.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| Keep COMP-1 to COMP-8 as they are | No change of rules. | A read through a query is debt; a nested `Model`, `Msg` and `update` for each part only to pass the checks; 746 items that miss the real defect. |
| Idiomatic Elm: opaque modules only | Rust privacy enforces it; no check needed. | A decision outside its data stays invisible. |
| The middle way: opaque modules, decisions with their data, nesting only for local state | The compiler guards the fields; a check counts the decisions outside their owner. | Two new keys; the old read keys become information; the specification needs a review. |

## Decision

The user chose the middle way on 2026-12-22. This record is the draft of the rules, for the review
of the user.

1. **Opaque modules.** A module that owns state shall keep the fields of its model private and
   shall expose `pub fn`s. Any module may call them: a read through a function is no debt. This is
   the opaque type of Elm, enforced by Rust privacy, and it matches PILLAR-4.
2. **Decisions live with their data.** A function that returns a `Cmd`, a `Msg` or an out-message
   from the state of module X shall live in X.
3. **Nested components only for local state.** A nested model, `Msg` and `update` with
   out-messages shall be used only for truly local state, such as a picker, a dropdown or a
   terminal. Other parts shall be modules called from one `update`. The existing groups stay, and
   new code shall not add a group only for the rules.

Unchanged: CORE-1 (no IO in the core; effects as `Cmd` and results as `Msg`), MODEL-2 and MODEL-3,
the tickets of COMP-6, KEYMAP-5, the one stack of the overlays, and `Msg` grouped by feature, so
that each `match` stays exhaustive.

This record supersedes in part three requirements that come from ADR 0028:

- **COMP-2**, the words "shall not read" and "or of a sibling": a component may read the model of
  another component through the `pub fn`s of the module that owns it, and may name the type that
  it calls. It still shall not change that model, read its fields, or name a type of its parent.
- **COMP-3**, the whole sentence, for a part that is no component: a module called from one
  `update` gives its result back to that `update`, with no out-message. COMP-3 holds between
  components.
- **COMP-5**, the clause "The message of a parent shall wrap the message of each child", where it
  is read as "each variant of a parent shall wrap a message of a child": a group may have messages
  of its own. A parent still gives the message of a child to that child and does nothing more with
  it.

## Consequences

The checks of `tests/governance/app_graph/`:

- New key `graph_public_model_fields`: each field of the state of `src/core` (a model and the
  types of its component that it holds) that is visible outside the module that declares it,
  also where it reaches no further than the component: rule 1 holds for each module. It starts at
  249 (2026-12-23), goal 0.
- New key `graph_decisions_outside_owner`: each pair of a function of `src/core` and a component
  X other than its own, where the function gives a `Cmd`, a `Msg` or an out-message, also through
  a `&mut` sink such as `Commands`, and reads the state of X through a field or a method. A call of
  a decision of X is a forward, and no read. It starts at 249 and only goes down.
- `tea_edges_past_the_parent` and `graph_foreign_reads` stay in the report `tests/app-graph.md` as
  information: the table `[information]` of `tests/graph-baseline.toml` names them, with no
  number that `.githooks/baseline-check.sh` compares.
- `tea_flat_messages` and its kept list go (rule 3). Its line stays at 0 and its table empty
  until the base holds them so.
- The two new keys are new numbers above 0: each needs its item in `[numbers]` and the line
  `Exception approved:` of the user (#229).
- The remaining work of #177 (#363, steps 2 to 6) goes on under these rules.
- Limitations: the key counts a message and a read in one function also where the message does
  not depend on the read; a read that the graph misses (#251, #254) is in no decision.

## Verification

- Tests on small sources (`tests/governance/app_graph/`): a public field of a model counts, a
  private one does not; a decision outside its owner through a query counts; a read for the view
  and a read through a `pub fn` that gives no command do not count.
- The test of the graph fails when a gating key differs from `tests/graph-baseline.toml`, and
  when the items of the report, the information keys too, differ from the code.
- `tests/governance/baseline_check.rs`: a key that moves into `[information]` leaves the gate.
