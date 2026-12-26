---
status: "draft"
date: "2026-12-26"
note: "Auto-approved for the final review of the user: the word of the user of 2026-12-23 is that nothing waits for the user before the acceptance. Part 12a of the plan of step R1 of the plan of real boundaries (#177), D-R1-13. The dropped checks marked as a decision in Decision are the gate G4 of that plan: the user decides them in the final review. The graph of the app and its numbers are no part of this record; they wait for the gate G1 and part 12b."
sources:
  - "The user, 2026-12-23: the plan of real boundaries; nothing waits for the user before the acceptance"
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0048-opaque-modules-and-decisions-with-their-data.md"
  - "0049-crates-by-layer-with-a-base-below-the-core.md"
  - "../../zendo/internals/core-and-runtime.md (CORE-1, CORE-4, CORE-8)"
  - "../../zendo/internals/model.md (MODEL-2, MODEL-3)"
  - "../../zendo/internals/components.md (COMP-1, COMP-2, COMP-11)"
---

# 0050 The compiler and strict checks hold the rules of the core

## Context

During the move to the core and the runtime (ADR 0028), `core_source.rs` and `core_update.rs` of
`crates/zendo-checks/tests/governance` counted each old pattern of the core, and
`tests/core-baseline.toml` held each count as a ratchet that only goes down. The move is done: each
count is 0, and three of them (`parent_doors`, `model_cells`, `frame_reads`) reached 0 in step R1 of
the plan of real boundaries (#177). Since ADR 0049 the crates and the narrow interfaces of the
pillars hold much of what the counts held. A ratchet at 0 reads a file of numbers for nothing.

## Options

| Option | Benefit | Cost or constraint |
| -- | -- | -- |
| Keep `core-baseline.toml` with its keys at 0 | Nothing changes. | Each check reads a number that can only be 0; a rule that the compiler holds keeps a weaker text search. |
| Strict checks in one home, and the compiler for the rest | Each kept rule asserts no item; each rule that the compiler or a narrow interface holds has no second check. | A rule that only review holds is a decision of the user. |
| Drop all source checks of the core | The least code. | MODEL-2, MODEL-3, CORE-4 and COMP-2 would have no check. |

## Decision

The second option. `crates/zendo-checks/tests/governance/tea_rules.rs` and its children hold the
rules of the core that the compiler does not hold, as strict syntax checks; `tests/core-baseline.toml`,
`core_source.rs`, `core_update.rs` and their numbers retire.

- `tea_rules` shall hold, each check asserting no item, with its key named in its test:
  - MODEL-2: the model holds no handle (`the_model_holds_no_handle`), no command
    (`the_model_holds_no_command`; the table `long_queues` is empty) and no cell
    (`the_models_of_the_core_hold_no_cell`, `model_cells`); the core makes no item of a call and
    reads no JSON text of one (`the_core_keeps_the_item_of_a_call_whole`);
  - MODEL-3: only `update` changes the model (`only_update_changes_the_model`, `model_changers`);
  - CORE-4: the tests of the core wait for nothing;
  - A6W-8: the models outside the core are pure;
  - COMP-2: a component names no neighbour (`a_component_names_no_neighbor`,
    `component_neighbors`), and the shared types name no component;
  - KEYMAP-5: the core names no key but `esc` (`key_literals`);
  - VIEW-1: no function of the view, and no `draw` or `draw_*` function of the core, takes or
    gives `&mut App`, also as `&mut Self` of an `impl App` or under the feature `testing`, and no
    rename or alias names `App` (`the_view_takes_no_mut_app`, `view_takes_mut_app`): a `pub`
    function is no dead code;
  - TICKET-1: each answer of the runtime has a ticket or a reason;
  - PILLAR-6: `shared` holds no model and decides nothing, and names no message by another name
    (`shared_holds_no_model`), both halves of `graph_shared_models_and_decisions`;
  - the guard of step S6: a pillar declares each component visibly, while the graph of the app runs.
- The compiler shall hold:
  - CORE-1 and the edge from the core to IO: the core does not depend on the runtime (a path into
    the runtime is E0433);
  - VIEW-1 for the entries: a type pin of `ui::draw`, `ui::draw_over` and `ui::draw_screen` in a
    unit test of the core; a `&mut App` in an entry, or a call from an entry of a helper that takes
    one, fails (E0308);
  - MSG-2 and the runtime and the tests past `update`, for the root: its handlers, also those
    that a `pub use` gave on, are `pub(in crate::core)`, and `step::run` is in the unit tests of the
    core only, so a call from the runtime or from `tests/` fails (E0603, E0425). Left public:
    `step::update` (the seam), the hooks of the feature `testing`, and `info::flash_red` and
    `info::flash_each`, which the root package calls at the start. The keys
    `tea_runtime_past_update` and `tea_tests_past_update` of the graph hold the rest of the
    interface until part 12b;
  - MODEL-3 `test_arrange`: `Driver::arrange` is gone (E0599). The bodies of the steps of the tests
    (B4D-11, the strict half of the retired writes check): the private fields of the model hold
    their writes, and `tea_tests_past_update` holds their calls until part 12b;
  - the children of a pillar are components: the visibility of step S6 (E0603), with the group scan
    in `tea_rules`;
  - the edge from the platform to a pillar: the platform crate (E0433).
- Dropped by decision, held by review: `frame_reads` and MOUSE-2, `app_methods` (COMP-1), VIEW-4 (the
  view names no renderer), S13B-3 (no root function beside a model of the root), TICKET-2 (each
  answer of a command goes into a `Latest`), and `parent_doors` (COMP-11). PILLAR-1, PILLAR-4,
  PILLAR-11 and PILLAR-17 have no check today.

The agent shall add a rule of the core that the compiler cannot hold as a strict check in
`tea_rules`, and shall not add a baseline of numbers for it.

## Consequences

- AGENTS.md (Architecture), `.skills/tea-component` and `.skills/zendo-boyscout` name `tea_rules`
  and its strict checks in place of the two files and the baseline.
- The acceptance tests of `model.md` and `components.md` keep their names and live in `tea_rules`.
- `baseline-check.sh` reads the baselines that are left. A key of the retired file leaves at 0, so
  the pull request of the removal has a base where each of its keys is 0.
- The graph of the app (`app_graph`, `tests/graph-baseline.toml`) is unchanged by this record. It
  keeps its own keys until part 12b. Before 12b removes it, the public rest of the root named
  above is narrowed, or a strict check in `tea_rules` holds it.
- Limitation: a rule dropped by decision has no check. A change that breaks it shows only in review.

## Verification

- Each kept check of `tea_rules` fails on a planted item of its kind, planted and reverted, as the
  commit of the removal names; fixtures on small sources hold the cells, `shared`, the functions
  of the view and the guard of step S6.
- The type pins of the view: a planted `&mut App` in each entry fails to compile.
- A call of a narrowed handler of the root from the runtime or from `tests/` fails to compile.
