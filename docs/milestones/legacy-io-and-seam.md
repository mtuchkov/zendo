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
become crates in phase 6. It changes the structure of the code, not what the user sees.

## Scope

In scope:

- The types and the pure functions that the core takes from `docs`, `setup`, `agent`, `lsp`,
  `session`, `board`, `procs` and `telemetry` move into the component that owns them, or into
  `core::shared`; their IO stays in its module or moves to `crates/zendo-runtime/src/runtime` (CORE-1).
- The runtime calls the core only through `init`, `update`, the view, the subscriptions and the
  queries: free functions that read a model and change nothing (CORE-3). The exit, the loop and
  the test driver send messages; a request of the runtime, such as to open a file or to end a
  visit, is a new message of the child that owns the work (decision D3).
- The unit tests of the runtime and the integration tests drive the app with the messages and the
  keys of the user, and read the model through the queries (step 7 of the plan):
  - they call no pure helper of the core;
  - the counters of the view leave the core with their thread-local cells (`text::counts`);
  - the direct calls of `attention_msg` (`perform_tests.rs`) and of `files::open_file` with
    `step::finish` (`range_read_tests.rs`, `large_save_tests.rs`) become messages.
- `App` gets a query for 23 of its 25 public fields and `root`, and they become private;
  `responsiveness` becomes private with no query; `keys` waits (KEYMAP-5).
- Each function that performs the commands of a component returns the answer typed by its owner
  ([ADR 0043](../architecture/decisions/0043-the-runtime-answers-a-command-through-a-function-typed-by-its-owner.md),
  COMP-6).

Out of scope:

- The panic hook of the terminal.
- `Agent::board_mut`, the last door of a parent, which the fuse test of the board uses: issue #160
  removes it (decision D2).
- The Cargo workspace of phase 6 (decision D2).

## The counters

Each key only goes down; each pull request lowers its numbers in the same commit.

| Key | Baseline | Counts | Start | Target |
| --- | -------- | ------ | ----: | -----: |
| `graph_core_to_io` | `tests/graph-baseline.toml` | Distinct pairs from `crates/zendo-core/src/core` into the modules that do IO (CORE-1). | 371 | 0 |
| `tea_runtime_past_update` | `tests/graph-baseline.toml` | Paths of the program files of `crates/zendo-runtime/src/runtime` into the core past the seam (CORE-3). | 38 | 0 |
| `tea_tests_past_update` | `tests/graph-baseline.toml` | Calls of free functions of the core past the same seam in the unit tests of `crates/zendo-runtime/src/runtime` and in the integration tests of `tests/`; a helper of the core that reads no model counts, a type or a constant counts not (CORE-3). | 159 | 0 |
| `parent_doors` | `tests/core-baseline.toml` | Public fields of the parents and their functions that give a `&mut` (COMP-11). | 26 | 2 |

`crates/zendo-checks/tests/governance/app_graph.rs` computes the three keys of the graph, and
`crates/zendo-checks/tests/governance/core_update.rs` computes `parent_doors`; `tests/app-graph.md` lists the items.

## Temporary behavior

Until the end of the phase:

- The keys above 0 are exceptions with an item in the table `[numbers]` of their baseline (#229).
  A key at 0 keeps its line at 0 until the merge.
- The item of `parent_doors` ends at 3 (decision D2): `agent` and `Agent::board_mut`,
  for the fuse test (#160), and `keys`, which stays outside the core.
- The test driver keeps its methods, each a send of a message or of a key. Step 4 made
  `composer` return `()`: its outs bypass `update`.
- Step 5 sends the steps of the docs group in `docs::News::Plain`, a request of a test, not a
  fact of the runtime: `PlainMsg` narrows each child to the requests of a test (`TryFrom`) that
  save no text and move no file.
- Step 6 sends keys, or requests of the child that owns the work (`tree::Msg::ShowView`,
  `transcript::Msg::OpenStepFile`, `editor::Msg::WriteNew`).
- Step 7 moves four tests of a change before its fit into the core; unit tests of the runtime
  send requests under `cfg(test)`.
- Step 8 reads `App` through `core::app::query`.
- Step 9 makes 20 fields private; tests set the focus with a message, core unit tests with
  `focus_in`; `root_in` gives the loop tests with two notes their config folders.
- Steps 10 and 11 read `agent` (public for the fuse test) and `docs` through queries; unit
  tests change them with `agent_in` and `docs_in`.
- Steps 12 to 18 move data, pure code and settings into `core::shared` and `text`; tests change `state` with `state_in`.
- Steps 19 to 21 type what `perform` calls for each component; for a command of the root, a function
  gives the data of the message, which `perform` builds. Step 22 types the sinks, which wrap at the
  entry of the loop; the guard stays untyped (ADR 0043). Step 23 types the read of the screen; input
  events stay `Msg`.

No temporary requirement gets an ID.

## Acceptance

The milestone is accepted when:

- `graph_core_to_io` (since S6, the build holds it), `tea_runtime_past_update` and
  `tea_tests_past_update` are 0, have left `tests/graph-baseline.toml`, and their checks are strict;
- `parent_doors` is 3: `agent`, `Agent::board_mut`, `keys`;
- `governance_exceptions` has gone down by the items of the three keys of the graph; the item of
  `tea_tests_past_update` goes with the last step of #188, and the item of `parent_doors` stays
  for the fuse test;
- `graph_cross_edges` is not above 1230, its value at the start of the phase;
- each function that performs the commands of a component returns its typed answer, and the doc
  test with `compile_fail` of ADR 0043 passes;
- the acceptance test `the_runtime_does_only_what_the_core_asks` of
  [the core and the runtime](../zendo/internals/core-and-runtime.md) passes (CORE-3);
- no snapshot of `tests/snapshots/` changes;
- the full check of `AGENTS.md` passes on Linux and on macOS.

## Open items

After the merge, `main` drops the lines at 0 of `tea_runtime_past_update`,
`tea_tests_past_update` and `graph_core_to_io` from `tests/graph-baseline.toml`.

The item of `parent_doors` ends `by_design = "2026-12-16"`, not with an issue: the user forbade
new issues, and #160 ends its last door. The body of the pull request approves it
(`Exception approved: numbers.parent_doors`).

On 2026-12-16 the user chose the default of each decision of the plan of #188: D1, the key
`tea_tests_past_update`, an exception until it reaches 0; D2 and D3, as above.

## Completion record

Not complete.
