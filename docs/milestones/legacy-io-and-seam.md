---
status: "draft"
date: "2026-12-16"
version: "0.165.118"
parent: "structural-refactor.md"
spec: "../zendo/internals/core-and-runtime.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "Phase 3 of the structural refactor, from the plan of issue #188 that the user approved on 2026-12-16 with its decisions D1, D2 and D3. The numbers are from the branch of the first pull request of the phase at 0.165.118. The version is the one of that branch; it changes to the version of main when the milestone completes."
---

# Milestone: legacy IO and the seam of the runtime

Phase 3 of [the structural refactor](structural-refactor.md), planned in
[issue #188](https://github.com/mtuchkov/zendo/issues/188). The core still names the modules that
do IO, and the runtime and the tests still call functions of the core past `update`. This
milestone moves that IO out of the core and closes the seam, so that the core and the runtime can
become crates of their own in phase 6. It changes the structure of the code, not what the user
sees: no snapshot changes.

## Scope

In scope:

- The types and the pure functions that the core takes from `docs`, `setup`, `agent`, `lsp`,
  `session`, `board`, `procs` and `telemetry` move into the component that owns them, or into
  `core::shared`; their IO stays in its module or moves to `src/runtime` (CORE-1).
- The runtime calls the core only through `init`, `update`, the view, the subscriptions and the
  queries: free functions that read a model and change nothing (CORE-3). The exit, the loop and
  the test driver send messages; a request of the runtime, such as to open a file or to end a
  visit, is a new message of the child that owns the work (decision D3).
- The unit tests of the runtime and the integration tests drive the app with the messages and the
  keys of the user, and read the model through the queries (step 7 of the plan):
  - the pure helpers of the core that they call and that read no model (`session_key`,
    `fork_key`, `spec_question`, `ui::occurrence_bg`, `selection_bg` and
    `cursor_map::shown_to_source_in`) leave the core, as step 2 did for the helpers that the
    runtime called;
  - the counters of the view that they read (`made`, `lines_hashed` and `bytes_hashed` of
    `ui::memo`, and `ink::rows_colored`) leave the core with their thread-local cells;
  - the direct calls of `attention_msg` (`perform_tests.rs`) and of `files::open_file` with
    `step::finish` (`range_read_tests.rs`, `large_save_tests.rs`) become messages.
- `App` gets one query for each of its 25 public fields, and the fields become private.
- Each function that performs the commands of a component returns the answer typed by its owner
  ([ADR 0043](../architecture/decisions/0043-the-runtime-answers-a-command-through-a-function-typed-by-its-owner.md),
  COMP-6).

Out of scope:

- `src/runtime/guard.rs` and the panic hook of the terminal.
- `Agent::board_mut`, the last door of a parent, which the fuse test of the board uses: issue #160
  removes it (decision D2).
- The Cargo workspace of phase 6, which starts when the counters of this milestone reach their
  targets and issue #160 is closed (decision D2).

## The counters

Each key only goes down, and each pull request of the phase lowers its numbers in the same
commit.

| Key | Baseline | Counts | Start | Target |
| --- | -------- | ------ | ----: | -----: |
| `graph_core_to_io` | `tests/graph-baseline.toml` | Distinct pairs from `src/core` into the modules that do IO (CORE-1). | 371 | 0 |
| `tea_runtime_past_update` | `tests/graph-baseline.toml` | Paths of the program files of `src/runtime` into the core past the seam (CORE-3). | 38 | 0 |
| `tea_tests_past_update` | `tests/graph-baseline.toml` | Calls of free functions of the core past the same seam in the unit tests of `src/runtime` and in the integration tests of `tests/`; a helper of the core that reads no model counts, a type or a constant counts not (CORE-3). | 159 | 0 |
| `parent_doors` | `tests/core-baseline.toml` | Public fields of the parents and their functions that give a `&mut` (COMP-11). | 26 | 1 |

`tests/governance/app_graph.rs` computes the three keys of the graph, and
`tests/governance/core_update.rs` computes `parent_doors`. The report `tests/app-graph.md` lists
each item of the graph keys.

## Temporary behavior

Until the end of the phase:

- The keys above 0 are exceptions with an item in the table `[numbers]` of their baseline (#229).
  `tea_tests_past_update` is a new exception (decision D1), which raised `governance_exceptions`
  by 1.
- The item of `parent_doors` ends at 1 (decision D2): its reason names the 25 fields of `App` and
  the last door, `Agent::board_mut`, which serves the fuse test of the board.
- The test driver keeps its methods, each a send of a message or of a key. Step 4 changed
  `composer` to return `()`, since the outs of the chat input do not come back through `update`,
  and `tests/editor/note_to_spec.rs` reads the input through a query. It moved `docs_msg` and
  seven methods to step 5: `docs::Msg` is not `Send`.
- Step 5 sends the steps of the docs group in `docs::News::Plain`, the one news that is no answer
  of a command. Its `PlainMsg` carries only the messages of the children that the driver sends,
  and no fit of the read view, whose rows stay in an `Rc`. A root variant would raise
  `graph_core_cross_edges`, and a variant of `docs::Msg` `tea_flat_messages`.
- Step 6 sends keys, or requests of the child that owns the work (`tree::Msg::ShowView`,
  `transcript::Msg::OpenStepFile`, `editor::Msg::WriteNew`). Four tests of `document_text.rs`
  keep `alone`: they read the view before the fit of a change.

No temporary requirement gets an ID.

## Acceptance

The milestone is accepted when:

- `graph_core_to_io`, `tea_runtime_past_update` and `tea_tests_past_update` are 0, have left
  `tests/graph-baseline.toml`, and their checks are strict;
- `parent_doors` is 1, for `Agent::board_mut`;
- `governance_exceptions` has gone down by the items of the three keys of the graph; the item of
  `tea_tests_past_update` goes with the last step of #188, and the item of `parent_doors` stays
  for `Agent::board_mut`;
- `graph_cross_edges` is not above 1230, its value at the start of the phase;
- each function that performs the commands of a component returns its typed answer, and the doc
  test with `compile_fail` of ADR 0043 passes;
- the acceptance test `the_runtime_does_only_what_the_core_asks` of
  [the core and the runtime](../zendo/internals/core-and-runtime.md) passes (CORE-3);
- no snapshot of `tests/snapshots/` changes;
- the full check of `AGENTS.md` passes on Linux and on macOS.

## Open items

The items of `tea_tests_past_update` and `parent_doors` have the end `by_design = "2026-12-16"` in
place of an issue, because the user forbade new issues: #188 ends the first, and #160 ends the
last door of the second. The body of the pull request approves both
(`Exception approved: numbers.tea_tests_past_update`, `Exception approved: numbers.parent_doors`).

On 2026-12-16 the user chose the default of each decision of the plan of #188:

- D1: the key `tea_tests_past_update` counts the calls of the tests into the core, and raises
  `governance_exceptions` by 1 until it reaches 0.
- D2: the phase ends with `parent_doors = 1`.
- D3: the requests of the runtime become new messages of the child that owns the work, with no
  change of the screen.

## Completion record

Not complete.
