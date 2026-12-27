---
status: "draft"
date: "2026-12-26"
note: "The user, 2026-12-26 (part 12b of the plan of step R1 of the plan of real boundaries, #177): the graph machinery goes after graph_component_cycle_cut is fixed. The status changes of the records that this record replaces in part wait for the final review of the user."
sources:
  - "The user, 2026-12-26: \"fix graph_component_cycle_cut and drop the graph machinery after that, we will rely on CLAUDE.md with instructions and arch documents instead.\""
  - "0040-code-size-the-files-of-a-folder-and-formatting.md"
  - "0045-pillars-over-a-shared-platform.md"
  - "0047-a-weight-for-the-edges-of-the-app-graph-and-the-pairs-that-close-its-cycles.md"
  - "0048-opaque-modules-and-decisions-with-their-data.md"
  - "0049-crates-by-layer-with-a-base-below-the-core.md"
  - "0050-the-compiler-holds-the-rules-of-the-core.md"
  - "../../guides/templates/architecture-note.md"
---

# 0051 The compiler, the instructions and review hold the architecture

## Context

ADR 0040 added a graph of the types of the app: a reader of the source in
`crates/zendo-checks/tests/governance` that counted the edges between the components of the core,
the split structs, the public fields of the models, the decisions outside their owner, the cycles,
the TEA shape of each component and the guards of the pillars of ADR 0045, with a baseline of
numbers that only went down, a report, and a comment of each pull request. ADR 0047 weighted its
edges and cut its cycles. The graph reads the source with no types of its own: each review found a
form that it missed or counted wrongly, and a lower count often came from such a form, not from a
better design. Since ADR 0049 and ADR 0050, the crates, the visibility of the pillars, the private
fields of the models, the bans of the clippy files and the type pins hold the form of most of these
rules, and the architecture note of each pull request states how the change stands against them.

## Options

| Option | Benefit | Cost or constraint |
| -- | -- | -- |
| Keep the graph and its baseline | Each counted form fails; the numbers show a trend. | A reader of the source that is never complete; numbers that a form of the code lowers with no change of the design; about 33,000 lines to keep. |
| The compiler, the instructions and review | A break of a form fails the build; the rest is stated once, in AGENTS.md and the architecture documents, and reviewed per pull request. | What the compiler cannot hold shows only in review. |

## Decision

The second option (the user, 2026-12-26). The compiler holds the architecture where it can: the
crates and their dependencies (ADR 0049), the visibility `pub(in …)` of the pillars and the private
fields of each model, the bans of the clippy files, and the type pins of the core (ADR 0050). The
instructions (`AGENTS.md`, section Architecture, and the skill `tea-component`) and the
architecture documents state the rest. Review holds it for each pull request: the architecture
note, part I of the boyscout review, and the critics.

The project shall have no graph of the types of the app, no baseline of its numbers, and no check
that reads the source to count the edges between modules. Each architecture rule shall be held by
a compiler form where one exists, and else by a statement in AGENTS.md or an architecture document
that the architecture note of each pull request reviews.

## Consequences

- Deleted: `app_graph.rs` and `app_graph/`, `graph_changes.rs`, `.githooks/graph-changes.sh`, the
  workflow Graph changes, `tests/graph-baseline.toml`, `tests/app-graph.md`,
  `tests/app-graph.dot` and `tests/app-graph-top.dot`; with them `core_source.rs`,
  `core_update.rs` and `tests/core-baseline.toml` (ADR 0050).
- `governance_exceptions` moves to `tests/lists-baseline.toml`; `.githooks/baseline-check.sh`
  knows no table whose items are no exceptions.
- The keys of the graph are no gate any more. A key that held a rule now rests on its compiler
  form or on review: COMP-1, COMP-2, COMP-4, COMP-7, COMP-8, CORE-3 and the rules of ADR 0048 on
  review and the private fields; PILLAR-6 on the place of `shared` in base (ADR 0050); PILLAR-18
  on the dependencies of `zendo-platform`; PILLAR-7 retires.
- The verification parts of ADR 0040 (the graph), ADR 0045 (guards 2 to 4), ADR 0047 and ADR 0048
  (its keys) name checks that are gone; this record replaces them.
- A trend of the coupling is no longer measured. A measure of it, if one is wanted, is a report,
  not a gate.

## Verification

- `git grep` finds no `app_graph`, `graph-baseline`, `app-graph`, `graph_changes`,
  `ZENDO_UPDATE_GRAPH`, `core_source`, `core_update` or `core-baseline` outside the handoffs and
  the history text of the decision records and the milestones.
- The full check of AGENTS.md and `actionlint` pass; each pull request to `main` has its
  architecture note (`.githooks/pr-requirements.sh`).
