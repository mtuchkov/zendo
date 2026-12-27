---
status: "draft"
date: "2026-12-14"
note: "Auto-approved for the final review of the user (2026-12-22): the defaults of issue #307 hold until the user reviews this record. From the chat of the user on 2026-12-14: one model for the links of the code, each part automated. Changed by the user on 2026-12-14: no check reads the history of git. Measured on the head of pull request #306 (99a7d1aa), and on main (31f37065) for the history; the keys start at their values of 2026-12-22. ADR 0051 dropped the graph on 2026-12-26: the status superseded waits for the final review of the user."
sources:
  - "Issue #307 and its first comment, the draft of this record (numbered 0042 there)"
  - "ADR 0040 (code size, the cohesion of the app, and formatting); ADR 0028 (a core that decides and a runtime that does)"
  - "crates/zendo-checks/tests/governance/app_graph.rs, crates/zendo-checks/tests/governance/app_graph/cycles.rs, tests/graph-baseline.toml, tests/app-graph.md"
  - "docs/zendo/internals/components.md (COMP-2, COMP-5, COMP-7); docs/milestones/structural-refactor.md (phase 3)"
  - "V. Khononov, Balancing Coupling in Software Design, 2024: strength and distance"
---

# 0047 A weight for the edges of the app graph, and the pairs that close its cycles

## Context

The graph of the types of `src/`
([ADR 0040](0040-code-size-the-files-of-a-folder-and-formatting.md)) counts distinct pairs, and
each pair counts the same: nothing says which pair of a key to remove first.

The groups of the graph form cycles, which no check counts. A cycle means that no group of it
can be read, tested or moved without the others. This record decides how a pair gets a weight, how
the cycles are counted, and whether the checks read the history of git.

Measured on the head of pull request #306, between two components of `crates/zendo-core/src/core`:

- 1,540 pairs: a parent names its child in 779, a component names `shared` in 379.
- 6 of the 46 components are one cycle: `agent`, `docs`, `editor`, `jobs`, `root`, `transcript`.
  The 27 pairs of a child into the root close it: `agent` 16, `docs` 5, `jobs` 3, `editor` 2,
  `transcript` 1.
- 13 of the 20 top modules are one cycle. The fewest pairs to remove for no cycle are 48, and 33
  without the 393 pairs of `graph_core_to_io`: phase 3 alone leaves the cycle.
- Over the stack from #230 to #306, the fewest pairs of the components went from 117 to 27 and
  never up; those of the top modules rose from 42 to 48 when the music moved the right way (#241),
  and stayed 33 without the pairs of `graph_core_to_io`.
- In the history of `main`, 20 pairs of files of two groups change together 3 times or more, 10 of
  them with `keys/actions.rs`, the table of the action names, and none with a file of `crates/zendo-core/src/core`.

## Options

| Decision           | Options                                                           | Default                           | Evidence                                                                                 |
| ------------------ | ----------------------------------------------------------------- | --------------------------------- | ---------------------------------------------------------------------------------------- |
| Strength of a pair | Each edge the same; three levels by the kind of the edge          | Three levels                      | A delegation is a contract (COMP-5); `reads` goes into a model (COMP-2).                 |
| Distance of a pair | Across a group or not; five levels from the component tree        | Five levels                       | `tea::parents` and the list of the modules that do IO exist.                             |
| Count of cycles    | None; the groups in a cycle; the fewest pairs to remove for none  | The fewest pairs                  | `agent` leaves the cycle only with its last pair: the pairs go down one by one.          |
| History of git     | Changes of a file and pairs that change together; no history      | No history (the user, 2026-12-14) | One file of names makes half of the pairs, and the core has no history yet.              |
| Use of the weight  | One sum as a gate; the order of the report                        | The order of the report           | Each key has its issue and turns strict at 0.                                            |

## Decision

A proposal: the user has approved no row but the history. The defaults are auto-approved for the
final review of the user.

- The strength of an edge shall be 1 for a delegation of a parent to its child, 2 for `has`, `uses`
  and `implements`, and 3 for `reads`. A pair shall have the strength of its strongest edge.
- The distance of a pair shall be 1 between a parent and its child or into `shared`, 2 between two
  children of one parent, 3 between two other components of `crates/zendo-core/src/core`, 4 between two top modules
  of `src/`, 5 from `crates/zendo-core/src/core` into a module that does IO (CORE-1), and 0 inside one group.
- The weight of a pair shall be its strength × its distance. The report `tests/app-graph.md` shall
  list the pairs of each key by their weight, the largest first.
- A cycle is a set of two or more groups that all reach each other through the pairs of the
  graph. The report shall list the cycles of the top modules and of the components of `crates/zendo-core/src/core`.
- Two keys shall count the fewest pairs whose removal leaves no cycle:
  `graph_component_cycle_cut` between the components of `crates/zendo-core/src/core`, and `graph_top_cycle_cut`
  between the top modules of `src/` without the pairs from the core into a module that does IO
  (none since ADR 0049, which makes the build refuse them; `graph_core_to_io` counted them until
  step S6). Each shall only go down, and the report shall list the pairs of one such cut.
- No check of `crates/zendo-checks/tests/governance/` shall read the history of git.

## Consequences

- On 2026-12-22 the keys start at 17 (`agent` 6, `docs` 5, `jobs` 3, `editor` 2, `transcript` 1,
  each into the root) and at 32 (21 from `text` into `core`, 4 from `responsiveness` into `core`,
  7 others), with 14 top modules in one cycle. A method counts for its type wherever its `impl`
  is: the `impl` blocks of `Hue`, `Ink` and `Row` in `core/ui/ink.rs` give 5 of the 32 pairs to
  `text`.
- With all pairs, the fewest cut of the top modules keeps `core` above the modules that do IO,
  against ADR 0028, and goes up when a model moves into the core. So the key sets the pairs from
  the core into a module that does IO aside: `graph_core_to_io` counted them, and since ADR 0049
  the build refuses them.
- The exact search of the fewest pairs grows fast with the size of one cycle: instant for 14
  groups, a clear failure above 20.
- The two keys are new numbers above 0: each has its item in `[numbers]`, #187 for the components
  and #188 for the top modules, and needs the line `Exception approved:` of the user (#229).
- The graph reads the source without the types of the compiler: a pair that it misses (issues
  #251, #254) is in no cycle and in no cut.
- A link that no type shows, such as a name in `keys/actions.rs`, stays outside this model.

## Verification

- Tests on small sources check each level of the strength and of the distance, a cycle of two and
  of three groups, no cycle in a chain, a cycle with one weak edge, a cut that the cheapest arcs
  miss, and the bound (`crates/zendo-checks/tests/governance/app_graph/cycles_tests.rs`, `weight_tests.rs`).
- The test of the graph fails when a key differs from `tests/graph-baseline.toml`, and when the
  cycles or the items of the keys of `tests/app-graph.md`, in their order, differ from the code.
