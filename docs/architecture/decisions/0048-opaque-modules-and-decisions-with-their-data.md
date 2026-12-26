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
  - "crates/zendo-checks/tests/governance/app_graph.rs, tests/graph-baseline.toml, tests/app-graph.md"
---

# 0048 Opaque modules, and decisions with their data

## Context

The component rules of [Components](../../zendo/internals/components.md), from ADR 0028, go
further than Elm: any read of another model is debt (COMP-2), each change between components is an
out-message (COMP-3), and the check of COMP-5 counts each variant of a parent that wraps no child.

The app graph counts these reads: `tea_edges_past_the_parent` 260 and `graph_foreign_reads` 486 on
2026-12-22. Elm treats a read through the functions of a module as normal. The defects of the
reviews of #290 and #314 were of another kind: a decision taken outside the component that owns the
data, such as a parent that read a getter of its child and chose the command.

The decision needed: rules and checks that count that defect and leave a read through a function
alone.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| Keep COMP-1 to COMP-8 | No change. | A query read is debt; nesting only for the checks. |
| Idiomatic Elm: opaque modules only | Rust privacy enforces it. | A decision outside its data stays invisible. |
| The middle way | The compiler guards the fields; a check counts decisions outside their owner. | Two new keys; a review. |

## Decision

The user chose the middle way on 2026-12-22; this draft states it for the review of the user.

1. **Opaque modules.** A module that owns state shall keep the fields of its model and of the
   state that the model holds private, and shall expose `pub fn`s. A read through them is no
   decision: rule 2 does not count it. Rule 1 binds each Rust module, so a field visible to the
   rest of its component counts too. This is the opaque type of Elm (PILLAR-4).
2. **Decisions live with their data.** A function that gives a `Cmd`, a `Msg` or an out-message
   from the state of a component X of `crates/zendo-core/src/core` shall live in X, the component that owns the
   data.
3. **Nested components only for local state.** A nested model, `Msg` and `update` with
   out-messages shall be used only for truly local state, such as a picker, a dropdown or a
   terminal. Other parts shall be modules called from one `update`. The existing groups stay, and
   new code shall not add a group only for the rules.

Unchanged: CORE-1 (no IO in the core; effects as `Cmd`, results as `Msg`), MODEL-2, MODEL-3, the
tickets of COMP-6, KEYMAP-5, the one stack of the overlays, and `Msg` grouped by feature for
exhaustive matches.

This record supersedes in part three requirements that come from ADR 0028:

- **COMP-2**, the words "shall not read": a component may read the model of another component
  that it may name through its `pub fn`s. It still shall not change that model, read its fields,
  or name a type of its parent or of a sibling.
- **COMP-3**, the whole sentence, for a part that is no component: a module called from one
  `update` gives its result back to it, with no out-message.
- **COMP-5**, the clause "The message of a parent shall wrap the message of each child", where it
  is read as "each variant of a parent wraps a message of a child": a group may have messages of
  its own.

COMP-7 stays as it is.

## Consequences

The checks of `crates/zendo-checks/tests/governance/app_graph/`:

- New key `graph_public_model_fields`: each field of the state of `crates/zendo-core/src/core` that is visible
  outside the module that declares it, also inside its component. The state is a model and the
  structs of its component or of `shared` that it holds in fields and that own behaviour
  (`&mut self`) or keep a private field; a value record, a message and what only an enum holds
  are no state. It starts at 141 (2026-12-23), goal 0.
- New key `graph_decisions_outside_owner`: each pair of a function of `crates/zendo-core/src/core` and a component
  X other than its own, where the function gives a `Cmd`, a `Msg` or an out-message (also into a
  `&mut` sink such as `Commands`, or wrapped in a result enum), or builds a message of any
  component, and reads the state of X. A call of a forward, whose whole result is the message, is
  no read. It starts at 261 and only goes down.
- `tea_edges_past_the_parent` and `graph_foreign_reads` stay in `tests/app-graph.md` as
  information: the table `[information]` of `tests/graph-baseline.toml` names them, with no
  number that `.githooks/baseline-check.sh` compares.
- Coupling keeps its gates: `component_neighbors` (`tests/core-baseline.toml`, strict at 0)
  forbids a sibling's type, and `graph_core_cross_edges` (`tests/graph-baseline.toml`) counts a
  read through a query by any component but the parent, as do the cycle cuts.
- `tea_flat_messages` and its kept list go (rule 3), at 0 and empty until the base drops them.
- Each new key and each key that enters `[information]` needs its line `Exception approved:` of
  the user (#229).
- The rest of #177 (#363, steps 2 to 6) goes on under these rules.
- Limitations: the decision key counts a message and a read in one function also where the
  message does not depend on the read (a message sent before the read). A read moved into a
  helper that gives no message, a read of a struct of `shared` (state of its
  holder for rule 1, of no component for rule 2), and a read that the graph misses (#251, #254)
  are in no decision. A message is a type named `…Cmd`, `…Msg` or `…Out` of a component, or such
  an enum of `shared`; a record struct of `shared` is none.

## Verification

- Tests on small sources (`crates/zendo-checks/tests/governance/app_graph/`): a public field of the state counts, of
  a record, an enum payload or a message does not; a decision outside its owner through a query,
  `&mut Commands` or a message sent to `update` counts; a forward, a read for the view and a
  `pub fn` that gives no message do not.
- `crates/zendo-checks/tests/governance/baseline_check.rs`: a key that enters `[information]` leaves the gate only
  approved.
