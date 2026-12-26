# Critic review: S6 documents pillar, pass 8 (branch s6-docs8, 36bcd19a..aecc1967)

My clone is `/data0/tmp-s4/s6/crit-docs8c`, at aecc1967 and clean at the end. My logs are in
`/data0/tmp-s4/s6/crit-docs8c-logs/`:

- the full check: `full.log`, `clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`;
- the mutations: `mut/summary.txt` and `mut/M*-test.log`;
- the gate experiment: `gate-exp.log` and `gate-exp-clippy.log`.

I did not change the implementer's clone.

## Verdict

**Fixes needed (one medium finding).** The tip is green, and no baseline number rose. Every
finding of critic 7 and of the squash critic is fixed or honestly recorded. All 6 mutations are
killed.

One problem remains. The pass keeps 22 test-only facts of the editor at the level of `Docs`,
behind `cfg(any(test, feature = "testing"))`, and it keeps the gate on the old plain fact
`recaps_laid`. Its stated reason is that a plain `pub` fact raises `graph_cross_edges`. I measured
this: it holds for only 2 of the 22 facts (D1).

## Gates

| Check | Result |
|---|---|
| Full check of the tip (common.md) | clippy=0. nextest=0: 5636 run, 5636 passed, 14 skipped. doc=0. fmt (1.100.1)=0. HEAD aecc1967; the tree was clean before and after |
| `.githooks/baseline-check.sh --base 36bcd19a` | 0. No number of the 5 baselines is above the base, and no named exception is new. Diff: `graph_core_cross_edges` 293→281 and `graph_root_fan_out` 28→26, as claimed |
| Snapshots, `docs/book`, `Cargo.toml` | not changed |
| Commit messages (10) | all pass `.githooks/commit-msg`. The author is the user. There is no AI attribution and no Co-Authored-By line |
| Names of `docs/mod.rs` | 15 = 14 `pub use` + `Docs`. None is under `cfg(test)` |
| Names below the groups in the non-test code of the docs group | only `storage::logs` (`LogsMsg`; also `msg.rs`) and `navigation::{find, library}` (`navigation_facts.rs`), as the record says. `msgs/find.rs` takes `FromCode` from `shared::find_io` |
| Moves to base | `tree_view::TreeView` is the old `tree::View` struct, field for field, and `FileTree::view` still builds it. `backup::{Window, window, last_scroll}` is verbatim (diff of the code is empty), and its tests moved with it |
| New doors, re-exports, exceptions | none. Pass 8 adds no `testing` gate: it only removes or narrows gates (diff of the gate lines) |

## Findings of the earlier critics

| Id | Result |
|---|---|
| L1 | fixed. The 4 accessors of `Editing` and the 4 of `Docs` are gone. The tests read plain `cfg(test)` facts (`large_*`, `base_moves`, `visit_path`), as critic 7 suggested. One group assert was dropped; see D2 |
| L2 | recorded in the plan |
| L3 | fixed. `a_new_note_before_its_first_save_is_prose` kills the prose mutation (my M4) |
| I1, I3 | fixed (comment placement; wrap to 100 columns) |
| I2 | fixed. The plan lists what the docs group still names below the groups |
| I4 | recorded as a trade for the user |
| F1 | fixed |
| F2 | fixed. "Retired identifiers are never reused." is back, and the status stays `draft` |
| F3 | fixed in the message of 36bcd19a |
| F5 | partly fixed. `mode`/`mode_in`, `float_rect`, `edit_selection_at` and `edit_file` no longer pass through `testing`. I checked the equivalence of the replacements: `Mode` has two values, so `writing()` is the same as `mode()==Write`; `float_rect_in(Front)`, `edit_selection()` and `edit_path()` read the same front draft. What is left is D1 |

## The `testing` gates in `core/docs`

There are 8 at 280f6ab7, 25 at 36bcd19a and 20 at aecc1967. My judgement of each of the 20:

- **Not new, or not visible outside the pillar.**
  - `with_large_margin` (registry, `Editing`, `Docs` and the gated `use` of `Editing`) existed at
    280f6ab7, as `app::testing::large_docs`, and it is still needed: without the gate, clippy
    reports the constructors as dead code.
  - The gates on leaf methods (`Geometry::renders/live_renders`, `Writer::renders/geometries/float_number`,
    `Seen::float_number`, `Reader::cursor_y`, `table_cols`, `writer_active::live_renders`,
    `annotations_asked`, `Work::recaps_laid`, the `doc_facts` module of the writer) and on the
    editing-level `editor_doc_queries` and `recaps_laid` are on types that are private to the
    pillar. Most of these facts were plain `pub` at 280f6ab7. The gates narrow the program's API;
    they expose nothing.
- **Test-only facts visible outside the pillar, which is what S6 calls a `testing` hook.**
  - The `Docs`-level module `docs/editor_doc_queries.rs` adds 22 new pillar-level names that only
    the flow tests read. Before pass 1, these tests read the same data through the plain `pub`
    `Docs::writer()`, so no data is newly exposed, but by the letter of the rule the names are new
    hooks.
  - `Docs::recaps_laid` was a plain `pub` fact at 280f6ab7. It is now a test-only fact.

  See D1.

Gate experiment. I removed all 20 gates and ran the graph tests of `zendo-checks`, then reverted
with `git checkout HEAD --` on each literal path:

- `graph_cross_edges` 1189→1191 and `graph_core_cross_edges` 281→283, and nothing else.
- The only new edges come from two facts: `document_kept` (→ `text::markdown::Kept`, at the
  `Docs` and `Editing` levels) and `read_rows` (→ `editing::editor::Geometry`, at both levels).
- With the gates removed, `cargo clippy -p zendo-core -- -D warnings` fails only on the two
  `with_margin` constructors. The 22 facts and `recaps_laid` compile as plain facts.

## Findings

| Id | Location | Severity | Rule | What | Suggested fix |
|---|---|---|---|---|---|
| D1 | `crates/zendo-core/src/core/docs/mod.rs:119` (module gate of `editor_doc_queries`), `docs/editor_doc_queries.rs`, `docs/work_queries.rs:61` (`recaps_laid`), and the gates under them in `editing/` | medium | S6: no `testing` hook (a test-only fact visible outside the pillar); honesty of the record (report and plan, pass 8) | The pass keeps 22 `Docs` facts plus `recaps_laid` as test-only facts visible outside the pillar. The report and the plan give the reason "a plain `pub` fact raises `graph_cross_edges`". The measurement shows that this holds for only 2 facts: `document_kept` and `read_rows`, each +1 `graph_cross_edges` and +1 `graph_core_cross_edges`. The other 20 facts and `recaps_laid` can be plain pillar facts with no rise, and they compile. For the 2 that remain, the gate also hides real reads of child types (`Kept`, `Geometry`) from the graph, because the graph check skips `any(test, feature="testing")` | Remove the `testing` gate from the 20 facts and `recaps_laid` (and the gates of the methods under them), so that they are plain pillar-level facts. For `document_kept` and `read_rows`, either give the flow tests plain answers (what they assert of `Kept` and of the rows), or keep the 2 gates and record them in the plan as a trade for the user, like `LogsMsg`. Correct the stated reason in the report and the plan |
| D2 | `crates/zendo-core/src/core/docs/mod_tests.rs:1677` (`the_commands_and_the_news_of_the_editor_go_through_the_group`) | low | Tests keep their strength; COMP-4 | The assert that the editor took the room is dropped. The test's comment still says that the group gives the news to the editor, but the test now only checks that `update` returns no outs. Mutation M1 (the group drops `News::Editor(Spare)`) passes every core test. Only the flow test `write_mode_copies::the_first_save_of_a_large_document_takes_room_made_off_the_loop` kills it. The editor's alone test does not cover the group's routing | Add a `cfg(test)` group fact (for example `spare_wanted() -> Option<usize>`, like the `large_*` facts) and restore the assert |
| D3 | `docs/large_queries.rs` (`cfg(test)` impl), `docs/work_queries.rs` (`base_moves`, `visit_path`) | info | COMP-4 (spirit) | There are 13 new `cfg(test)` facts with `pub(in crate::core)` visibility, read by the unit tests of the root `app/`. They are plain answers, not models, and they follow critic 7's suggestion for L1. They are not `testing` hooks | None. Optionally, later move the root's large-doc tests into `editing` alone tests |
| D4 | `editing/editor/writer_facts.rs:18` (`writing`) | info | test strength | M5 (`writing` reads `Pass::Screen`) is killed only by the editor's unit test `the_editor_tells_its_mode_and_its_float`. The ~95 flow sites that now read `writing()` do not tell the screen from the front in their scenarios. The old `mode()` read the front too, so this is not a weakening by the pass | None |

## Mutations (6 planted, 6 killed)

Each mutation ran on `cargo nextest run --workspace` with a filter on the affected tests. Each was
reverted with `git checkout HEAD -- <literal path>`. `git status --short` was empty after the run.

| # | Mutation | Filter | Result |
|---|---|---|---|
| M1 | `docs/mod.rs` `news`: `News::Editor(Spare(_)) => Vec::new()` (the room news is dropped) | spare, room, go_through_the_group, first_save | killed by 1 flow test (`write_mode_copies::the_first_save_of_a_large_document_takes_room_made_off_the_loop`). No core test catches it (D2) |
| M2 | `zendo-base shared/backup.rs` `last_scroll`: `n - room` | backup, conflict, window, scroll | killed (5): base `backup::tests::the_window_of_the_list…`, 2 conflicts tests in core, 2 `write_conflicts` flow tests |
| M3 | `navigation/tree/view.rs`: `worktree_view: false` | tree, worktree, snapshot, tab_, files | killed (2): `worktree::file_actions_in_a_worktree_ask_first…`, `worktree::the_worktree_recap_refreshes…` |
| M4 | `app/write.rs` both lines: `is_none_or` → `is_some_and` (critic 7's M7) | text_input, prose, new_note, date, list | killed by `text_input::a_new_note_before_its_first_save_is_prose` |
| M5 | `writer_facts.rs:18` `writing`: `Pass::Front` → `Pass::Screen` | float | killed by `writer::facts::tests::the_editor_tells_its_mode_and_its_float` (D4) |
| M6 | `editing/editor_queries.rs:31` `edit_path`: `Pass::Front` → `Pass::Screen` | float, new_note, links, code_nav | killed (11 float and note_to_spec flow tests, `find::a_note_from_the_float_is_recent`) |

## Evidence

- Gate counts: `git grep -c 'cfg(any(test, feature = "testing"))' <rev> -- crates/zendo-core/src/core/docs`.
  The results are 8 (280f6ab7), 25 (36bcd19a) and 20 (aecc1967). Facts with that gate and their
  readers outside the core: every fact has at least one reader in `tests/`, `src/`,
  `crates/zendo-runtime` or `crates/zendo-test-support`. `with_large_margin` is read through
  `app::testing::docs_with_large_margin` (runtime `range_read_tests`).
- The graph check skips `#[cfg(test)]` and `#[cfg(any(test, feature = "testing"))]` items
  (`crates/zendo-checks/tests/governance/core_update.rs:177` `of_tests`). This predicate already
  existed at 280f6ab7.
- Gate experiment output: `crit-docs8c-logs/gate-exp.log` (the panic message of
  `the_numbers_of_the_graph_of_the_app_only_go_down` names the 4 new edges) and
  `gate-exp-clippy.log`.
- I did not repeat the per-commit checks; the implementer's logs are `docs8-logs/check0..8.log`.
