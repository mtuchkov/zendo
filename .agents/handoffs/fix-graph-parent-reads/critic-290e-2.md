---
status: "draft"
date: "2026-12-22"
scope: "refactor/editor-draws, commit 5ecf6cdc (#290, end, part 2: the map of rows and the fit)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: #290 end, 5ecf6cdc

The review covers the commit that moves the map between the rows of read mode and the source
lines from `app/cursor_map.rs` into the editor (`editor/geometry_map.rs`, `writer_map_facts.rs`),
moves the place decisions of `fit_place` (`writer_place_facts.rs`) and the reads of `fit_model`
(`writer_fit_facts.rs`) into the editor, relays them through `docs/editor_fit_queries.rs` and
`docs/editor_map_queries.rs`, and drops the rows from `read::Msg::Fit`. The design change is real
and keeps the behaviour. Two medium gaps remain: the 17 new docs relays have no test of the docs
group alone, and the two new `tea_edges_past_the_parent` items (`fit::fn → Geometry`,
`ui::read_plan::fn → Geometry`) come only from code that the commit could also move to the key
queries.

Verdict: REJECT (R-1, R-2; the other findings are low).

## Scope

Reviewed: `git show 5ecf6cdc` (src, `tests/graph-baseline.toml`, `tests/app-graph.md`), against
AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, code limits, tests) and
`.skills/tea-component/SKILL.md` sections 4 and 11.

Not reviewed: the findings of `/data0/tmp-s4/critic-290e-1.md` (the three commits before), which
are being fixed apart.

What holds:

- Behaviour: each replaced chain gives the same value. `read_rows_current(..) != Some(false)` is
  the old `filter(key).map(current_in)?` + `if current`; `written_current_in` likewise for both
  checks of `written_rows_current`; `written_live_in` is the old `match` on `live()`;
  `read_same_text`, `written_anchor_in` and `written_moved_in` are the old code moved; `to_line`
  keeps `rows.get(line).or(rows.last())`; `source_of` with no document still gives none (no line
  shows as a comment); `code_comments::seen` keeps the order `(shows, has)`. `keep_read_places`
  now builds `RowsMoved` and `Remember` before it sends either, where the old code read `at()`
  after `RowsMoved`: `Reader::rows_moved` (`reader.rs:214`) does not touch `at`, and `RowsMoved`
  gives no out, so `docs_msg` in place of `fit::reader` changes nothing. The fit reads
  `writer.document()` inside `on_screen`, which is the document of the note pane for both passes,
  the same rows that `Fit { rows }` carried (`fit_document`, `read_rows_current` and
  `fit_read_window` all gave the document's geometry). No snapshot file changes.
- BUDGET-1: no new per-frame allocation. `rows_of` clones an `Rc`; `read_marks` and the cursor
  map make the same `shown_key` (one `read_key`) as `fit::shown` did; `say_in_read` drops a
  `Vec<&str>`. `read_places_moved_in` returns a `Vec` of one or two messages only on a render.
- Drops: they come from root code that read `Seen`, `Reader`, `Geometry`, `TextPlace`, `Editor`
  and the map traits and now asks a query by key, not from a form of section 11 that hides a
  read. The graph test, the baseline check and the code-size test pass.
- Rises: honest. `core::app::shown::Shown → core::editor::geometry::map::fn` is a real call past
  the parent; `fit::fn → Geometry` and `ui::read_plan::fn → Geometry` existed in
  `graph_core_cross_edges` before and were exempt as a payload of `read::Msg::Fit`; `Docs →
  read::Msg` (cross edges) is the docs group naming the message of its child.
- CORE-1, MODEL-2/3: the new methods take `&self` and facts and do no IO.
- Code limits: clippy (function length, complexity) is clean; `code_size` passes.
- Editor-alone tests exist for the moved decisions (`writer_map_facts_tests`,
  `writer_place_facts_tests`, `writer_fit_facts_tests`, `geometry_map_tests`, the new
  `read_tests::a_fit_keeps_the_cursor_in_the_rows_of_the_document`); they name requirement IDs.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `src/core/docs/editor_fit_queries.rs:16-84`, `src/core/docs/editor_map_queries.rs:8-58` | The 17 new docs relays (`read_document_key`, `read_rows_current`, `read_same_text`, `written_live_in`, `written_current_in`, `written_anchor_in`, `written_moved_in`, `text_place_in`, `read_places_in`, `read_places_moved_in`, `read_to_source`, `read_to_shown`, `read_line_count`, `say_row_in`, `read_document_path`, `read_shows_comment`, `read_comments`) have no test of the docs group alone; no `docs/*_tests.rs` names any of them. | COMP-4, AGENTS.md Tests (TDD) | |
| R-2 | medium | `src/core/app/fit.rs:202`, `src/core/ui/read_plan.rs:99`, `src/core/ui/back_button.rs:35` | The +2 `tea_edges_past_the_parent` items can be avoided in this commit: after it, `fit::shown` has no caller in `src` (only the programs of `tests/`), and the only other production caller of `ui::read_geometry` is `back_button`, which reads `rows.rows.get(line - 1)` through an `Option` that the graph does not type (a read hidden by section 11). | tea-component §11, COMP-2 | |
| R-3 | low | `src/core/app/shown_text.rs:32`, `src/core/editor/geometry_map.rs:56-130` | The +1 for the transcript is honest, but its reason in the commit ("a pure function over plain slices") is not exact: the map is generic over the editor traits `Texts`, `LineRows`, `Flags`. A pure map that two components share fits `crate::text` (beside `text::align`, which it composes) better than a component. | COMP-2 | |
| R-4 | low | `src/core/editor/writer_place_facts_tests.rs`, `src/core/editor/writer_fit_facts_tests.rs:99-143`, `src/core/editor/writer_map_facts_tests.rs:16-24` | Branches of the moved decisions have no editor-alone test: the window render that keeps the place with only a new key (`kept` in `text_place_in`), a cursor or anchor in the head (`in_head`), the decoration lead (`decorated`), a selection anchor in `read_places_moved_in`, and `written_moved_in` after rows that moved (only "the same rows" is checked). The map test uses rows where the map is the identity, which a map that ignores the rows also passes. | COMP-4 | |
| R-5 | low | `src/core/editor.rs:16`, `src/core/editor/geometry.rs:348` | `say_row` and `source_to_shown_in` are re-exported `pub` from the editor, but outside it only the root test `ui::read_window_tests` uses them; the public interface of the editor grows for a test. | COMP-2 | |
| R-6 | low | `src/core/editor/geometry_map.rs:53`, `src/core/editor/geometry_map.rs:111` | The doc comments say "`shown_to_source` with ..." and "`source_to_shown` with ...", but those functions no longer exist (only as test helpers in `geometry_map_tests.rs`). | - | |
| R-7 | low | commit message of 5ecf6cdc | The message names the transcript's item past the parent but not the other two rises: `fit::fn → Geometry` and `ui::read_plan::fn → Geometry` (past the parent), and `Docs → read::Msg` (cross edges); the reader sees only the net drops. | tea-component §10 | |
| R-8 | low | `src/core/editor/writer_place_facts.rs:20,64`, `src/core/editor/writer_fit_facts.rs:82` | `text_place_in`, `read_places_moved_in` and `written_moved_in` give `read::Msg` values that the root only sends back into the editor; `Msg::Remember` carries `TextPlace`, which the reader model holds, so the value is no fact by section 4. The decision is in the editor now, but the root still carries it back. | tea-component §4 | |

### R-1: untested docs relays

Suggested fix: add `docs/editor_fit_queries_tests.rs` and `docs/editor_map_queries_tests.rs` (or
cases in `editor_queries_tests.rs`) that give the docs group a document of read mode and of write
mode and check each relay for the key and for another key, as the tests of the relays of #420 do.

### R-2: avoidable rise of two items

Suggested fix: make `back_button` ask
`query::docs(app).read_row_of_line(read_key_in(app, pass, pane), line - 1)`, and move `fit::shown`
(the whole rows for the programs of `tests/`) into a test-only helper, or make those tests ask the
key queries; then `read_geometry` and `fit::shown` go, and the two items with them. If a reason
keeps them, say it in the commit and the pull request.

### R-3: home of the shared map

Suggested fix: either correct the reason in the commit ("generic over the row traits of the
editor"), or move the map and its three traits into `crate::text` so that the editor and the
transcript use it without an edge past the parent; say in the commit why the traits belong there,
so that the move is no type moved only to drop a number (§11).

### R-4: branches without a test

Suggested fix: add editor-alone cases for `kept`, `in_head`, the lead, an anchor, a
`written_moved_in` after a render that adds rows above the place, and a map test on a joined
paragraph or a list item where the rows differ from the lines.

### R-5: interface widened for a test

Suggested fix: re-export `say_row` and `source_to_shown_in` as `#[cfg(test)] pub(crate)`, or
move the say-row case of `read_window_tests` into the editor tests.

### R-6: stale doc comments

Suggested fix: describe `shown_to_source_in` and `source_to_shown_in` on their own terms.

### R-7: rises not in the message

Suggested fix: list the three rises with their reason in the commit body (and in the pull request
gates).

### R-8: queries that give messages back

Suggested fix: note in the pull request why the root lends the source lines (BUDGET-1) and so
cannot send one editor message; or follow-up: let the docs group take the lines itself (the held
editor or the text of the library) and handle a `KeepTextPlace` message in `update`.

## Checks run

On an archive of 5ecf6cdc in `/data0/tmp-s4/critic-290e-2` (deleted after):

- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo nextest run --no-fail-fast`: 5237 run, 5236 passed, 1 failed:
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which needs a `.git` that an archive
  has no copy of (cause outside the change). The governance tests (graph, baseline, code size,
  traceability, core source) and the snapshot tests pass.
- `cargo test --doc`: not run.
