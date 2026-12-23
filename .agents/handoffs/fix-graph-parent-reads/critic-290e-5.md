---
status: "draft"
date: "2026-12-22"
scope: "refactor/editor-draws, commit 53265518 (#290, round 4 fixes), branch range f822d006..53265518"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: #290, 53265518

The review covers the test-only commit that fixes R-1 to R-3 of critic-290e-4, and a skim of the
whole branch range for gaps that the four earlier rounds missed. Each of the three fixes holds and
is shown by a mutant; one low side effect of the R-2 fix remains, and `Closes #290` holds.

Verdict: ACCEPT (the one finding is low and does not block).

## Scope

Reviewed: `git show 53265518`; the users of `text_on_screen` and `moved` in
`tests/tree_worktrees/page_moves.rs`; the callers of `read_view_is`; issue #290 against the graph
lists of `tests/app-graph.md` at f822d006 and at 53265518; the version and the commit messages of
each commit of the range; the requirement IDs that the new tests name.

Not reviewed again: the production code of the range line by line (critic-290e-1 to
critic-290e-4 cover it); the pull request text (none yet).

What holds:

- R-1 fixed. `the_cursor_row_shows_its_source` (`src/core/editor/view_write_tests.rs:106`) puts the
  cursor on `one **two**` and checks the source row, the next row as read mode (`three four`), the
  colour of the text and no bold. `the_group_draws_write_mode_and_tells_its_rows` now expects
  `one **two**`. Mutant: with `.filter(|s| s.row < written.window.total && !code && false)` in
  `src/core/editor/view_write.rs:86`, both fail ("the cursor row as its source", "the row of the
  cursor as its source"), as do `write_keys::the_cursor_row_keeps_its_words` and
  `ui_flows::write_mode_keeps_the_char_and_shows_only_the_cursor_line_as_source`.
- R-2 fixed for `moved`. The marker is put only in the write-mode branch of `text_on_screen`, at
  `plan.vrow - scroll`, one row per screen. Read mode returns the model rows with no marker. A drawn
  row cannot hold `\u{0}`, so no real row equals the marker. In `up_is_continuous` the wildcard
  frees at most the cursor row of `before` and of `after`. The row that was the cursor row in
  `before` is compared exactly in the next step, once the cursor has moved on, so each row except
  the last cursor row is still checked against its neighbour screen. No real defect off the cursor
  row passes `moved`. The mask has a side effect on the `==` users; see R-1 below.
- R-3 fixed. `read_view_is` asserts that each drawn row at `i >= model.len()` is empty. Mutant: with
  the read view padding its rows with `"stale"` up to the height (`src/core/editor/view.rs`
  `screen_rows`), `layout::the_rows_of_the_model_follow_the_head_the_text_and_the_width` and
  `layout::update_moves_the_cursor_by_screen_rows` fail with "no row on the screen past the
  text". So at least two callers draw rows past the end, and the new branch runs.
- Requirement names and time: the new test names NOTE-32 (the row shows the source of its own
  words) and DOC-7. DOC-7 is the incremental geometry, but the project cites it for the live block
  (`src/text/markdown/kept_live.rs:1`), so the citation is weak but consistent. No new test reads a
  clock or sleeps: `testing::now()` is fixed, and the page tests count keys.
- `Closes #290`: (1) the editor has a view: `core/editor` is gone from
  `tea_components_without_shape` (19 -> 18), `Writer::draw` and `Writer::draw_write` draw from the
  model. Every `reads` edge from root modules into the editor (`Seen`, `Writer`, `Geometry`,
  `Column`, `Reader`, `Screen`, `TextPlace`, more than 90 lines of `graph_foreign_reads` at
  f822d006) is gone. What is left into the editor is `Pass`, `Out`, `Body` and `geometry::map::fn`
  (`uses`, values), `runtime::perform_docs -> News` and `core::docs::Docs -> Writer` (the relay
  that 26a0a725 added and round 1 accepted). `tea_edges_past_the_parent` 336 -> 260,
  `graph_foreign_reads` 582 -> 486. (2) The editor-alone tests and the move of
  `an_edit_changes_the_text_and_its_version` to `src/core/app/files_apply_tests.rs`, with
  `document.md:78` naming it there, came before the merge base (8415ed0d). `core/editor` is not in
  `tea_components_without_alone_test` at f822d006 or now (3 -> 3), so that key of the issue had
  already dropped. Both expected items hold.
- Out of #290 and older than the range: `core::editor::geometry::fn -> core::ui::memo::fn` and
  `Writer -> core::ui::memo::fn` (the child names a root module) are in
  `tea_edges_past_the_parent` at f822d006 too. The issue does not name them.
- Version: no commit of the range changes `Cargo.toml`. That is right by `VERSION.md` and ADR
  0041 (a version for each release only), and the worktree `AGENTS.md` says the same. Each
  message of the range passes `.githooks/commit-msg`.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `tests/tree_worktrees/page_moves.rs:415-420` (`text_on_screen`) | The cursor-row marker goes into every result of `text_on_screen`, not only into `moved`. So `page_ups_in_write_mode_after_a_jump_show_the_screens_of_the_whole`, `page_ups_in_write_mode_through_tables_show_the_screens_of_the_whole` and the write-mode half of the two `g` landing tests (`landed`) compare `==` without the cursor row. At e7976cb8 they compared the drawn source row, at f822d006 the rendered live row. A defect that draws the cursor row differently in the lazy and the whole render (wrong span, stale live block) now passes them. In `==` the marker equals only itself, and the commit message says it "compares with any row". | DOC-25 | |

### R-1: the cursor-row mask reaches the lazy-against-whole comparisons

Suggested fix: keep the drawn rows in `text_on_screen`. Apply the wildcard only in
`up_is_continuous`/`moved`: give `moved` the cursor indices of `before` and `after` and skip
those two rows. The lazy-against-whole tests then compare the drawn cursor row again. It is the same
in both renders, so it cannot fail falsely there.

## Checks run

On an archive of 53265518 in `/data0/tmp-s4/critic-290e-5` (own target, `CARGO_INCREMENTAL=0`,
deleted after):

- `cargo clippy --all-targets -- -D warnings`: clean (exit 0).
- `cargo nextest run --no-fail-fast`: 5267 run, 5266 passed, 16 skipped, 1 failed:
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`. It needs a `.git` that an archive does
  not have, so the cause is outside the change, as in the four earlier reviews.
- `cargo test --doc`: passed (exit 0).
- Mutants (both at once, then the full suite). The raw cursor row off in `view_write.rs` and stale
  rows past the end in `view.rs` failed the two R-1 tests, the R-3 check in two `layout` tests,
  `write_keys::the_cursor_row_keeps_its_words`, `ui_flows::write_mode_keeps_the_char_...`, the
  read-view editor tests and 12 snapshots. No write-mode `page_moves` test failed, as expected with
  the mask.
- By hand: the graph lists at f822d006 and at 53265518 for the editor; the version line and
  `.githooks/commit-msg` for each commit of the range; the requirement tables for NOTE-32, DOC-7,
  DOC-10 and DOC-25.
