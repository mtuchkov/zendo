---
status: "draft"
date: "2026-12-22"
scope: "refactor/editor-draws, commit e7976cb8 (#290, round 3: the draw of write mode), branch range f822d006..e7976cb8"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: #290, e7976cb8

The review covers the commit that gives the editor the draw of write mode (`Writer::draw_write`,
relayed by `Docs::draw_write`, called by `ui::write::draw_write`), moves the window of write mode
into the editor, lets `update` read plain answers (`written_rows_in`, `written_words_in`,
`title_line_in`; `RowSpan` and `WrittenRows` in `core::shared::row_span`), and fixes R-1 to R-6 of
critic-290e-3. Each finding of round 3 is fixed, the behaviour on screen is unchanged, and
`Closes #290` now holds. Three low test gaps remain.

Verdict: ACCEPT (the findings below are low and do not block).

## Scope

Reviewed: `git show e7976cb8` (src, tests, graph files), the snapshot files of the whole branch
range, issue #290, against AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, code limits, tests,
Visual evidence), `.skills/tea-component/SKILL.md` sections 4, 6 and 11, and BUDGET-1.

Not reviewed: the commits before e7976cb8 (critic-290e-1 to critic-290e-3), the pull request text
(none yet).

What holds:

- Snapshots: `f57315ca` is not an ancestor of e7976cb8 (it is the main-side twin of `7042d459`);
  the merge base is `f822d006`. `git diff --stat f822d006..e7976cb8 -- tests/snapshots` is empty:
  no `.frames` file changed in the 9 commits of the branch.
- Behaviour of the write draw, value by value against the old `ui::write::draw_write` +
  `write_shown`: `seen.reader().scroll()`, `seen.editor()` row/col and `.lines` are exactly
  `read_scroll_in`, `cursor_in`, `lines_in` (`writer_pass_facts.rs:59-116`); the window is built
  with the same key, live line, head, scroll, height and `fr.decor()`; `spans_of`, `title_line`,
  `selected_rows`, the say row (`window.line_rows`, as `WriteRows::line_row` had), the raw cursor
  row (`!code`, `row < total`), the row precedence (raw, head, body), `screen_rows`, the wide rect,
  the gutter and the cursor condition are the old code moved. `occurrence_marks` is the old
  `write_marks` mapping on the same spans. `confusing_lines` + `confusing_in` is the old
  `confusing_rows`. `selection_bg(t, false)` = `mix(bg, acc2, 0.42)` = the old
  `delta::mix(t.bg, t.acc2, 0.42)` for RGB colours (no theme has a non-RGB colour). Words and the
  row over the limit: `written_words_in` applies the same `block_of_line(live.cursor)` guard as
  `window()`, so it gives `(0, None)` exactly where the old placeholder did. The spec buttons now
  take the head rows without the raw substitution; the raw row is a title row, the button looks for
  the row that starts with the date, so the result is the same. Draw order changes only for
  disjoint cells (spec button inside `col`, gutter left of it, arrow at `col.x - 2`).
- The deviation (write-mode screen checks read drawn text; `write_screen_is_whole` skips the
  cursor row): the old helper compared `plan.shown.row(vrow)`, the row of the live block in the
  window, which the screen never shows in prose (the draw replaces it with the span's source); the
  whole render that it compares with is markdown only (`render_live_blocks`), so no code file runs
  through it. What the skip gives up is a row that the user cannot see; every other row is now
  checked on the drawn screen, so a defect of the draw path (scroll offset, paint, occurrences,
  the window copy) is caught where the old helper could not see it. The drawn cursor row is
  checked by `tests/editor/write_keys.rs:168` `the_cursor_row_keeps_its_words` (the cursor row
  shows `**architecture**`, the only row that differs from read mode). So no user-visible
  cursor-row defect passes because of the skip; see R-1 for the editor-alone tests.
- BUDGET-1: the old draw built one window (`write_plan_lit` -> `write_shown` -> `window`); the new
  draw builds one (`draw_write` -> `written_in`); `written_words_in` builds none (sums of the
  blocks). Per row the draw allocates as before (one `Row::line` per shown row, the raw line
  cloned once); the head rows of the spec button are now made from `head`, not again through
  `line_at`. Per frame there is one more small `Vec` (the occurrence list before its mapping),
  sized by the occurrences, not by the rows. `update` (`write_plan`) builds one window as before.
- `counts::windowed`: one thread-local add per read window (per draw), as the existing
  `row_colored` counter (one add per row). Negligible.
- R-5: each removed `pass` reached only `held_lines`, which ignored it (checked in
  `f5bfca4a:src/core/ui/{read,read_plan,find}.rs` and `fit_model.rs`): no behaviour change; the
  compiler rules out a hidden use.
- `core::shared::row_span`: plain data (`RowSpan`, `WrittenRows`) and pure functions of their
  parameters; no model, no state. `core::shared` names no `crate::docs`, `runtime`, `core::app`
  or `core::ui` any more (R-6).
- Section 4/11: the new queries take `&self` and facts and give facts (`WrittenRows`, numbers, an
  option); the draw takes `Rect`, `bool`, numbers, `&[Line]`, `&Theme`, `&Decor`, `&[usize]`,
  `&[Mark]`, as the read draw that critic-290e-3 accepted. No root module outside `docs` and
  `editor` reads `.writer()`, `.seen(`, a document, a reader or a window; root's edges into
  `core/editor` are `Body, Change, Comments, Mode, Msg, Out, Pass, Say, TextPlace` and
  `geometry::map::fn` (`shown_to_source_in`, used by `update` in `shown_text.rs`, not for the
  frame). Baseline drops (`tea_edges_past_the_parent` 265 -> 260, `graph_split_structs` 56 -> 55,
  etc.) follow from the removed code, with no hidden form of section 11.
- Code limits: new files 58 to 321 physical lines; `view_write_window.rs` has 321 lines but under
  300 lines of code as `tests/governance/code_size.rs` counts them (it passes); clippy clean.

## Earlier findings (critic-290e-3)

| Finding | State |
| ------- | ----- |
| R-1 | fixed: write mode drawn by `Writer::draw_write` via `Docs::draw_write`; window in `editor/view_write_window.rs`; `update` reads `WrittenRows`; `write_shown -> Seen, Writer` gone |
| R-2 | fixed: `read_view_is` draws the frame and compares the drawn note column with the model; `read_mode_draws_only_the_window` bounds the copied rows (`rows_windowed <= 150`) |
| R-3 | fixed: `the_editor_draws_a_selection_in_a_table`, `the_editor_draws_the_head_and_the_rows_from_the_scroll`, `the_editor_draws_no_rows_of_another_key` |
| R-4 | fixed: `view_window` private; the root tests that used it moved into the editor |
| R-5 | fixed: no pass in `held_lines` and its cascade; no behaviour change |
| R-6 | fixed: `shared::ink` owns the delta factors and uses `theme::mix`; `docs::delta` lost them |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `src/core/editor/view_write_tests.rs:72-90`, `src/core/docs/editor_view_tests.rs` (`the_group_draws_write_mode_and_tells_its_rows`) | The editor-alone checks of "the cursor row as its source" put the cursor on plain text (`three`, `one two`), whose source equals its rendered row, so a draw that lost the raw cursor row still passes them; only the app test `the_cursor_row_keeps_its_words` sees it. | COMP-4, NOTE-32 | |
| R-2 | low | `tests/tree_worktrees/page_moves.rs:415` (`text_on_screen`) | The write branch now reads the drawn cursor row as source while `write_screen_is_whole` skips it; `moved` compares rows exactly, so `up_is_continuous` in write mode holds only while each cursor row's source equals its rendered text (true for its note), and a note with markup on the cursor row would fail it falsely. | - | |
| R-3 | low | `tests/common/mod.rs:370-380` (`read_view_is`) | The drawn check skips the rows at and past `model.len()`, so a draw that left rows below the end of the text (stale or doubled rows) passes. | DOC-10 | |

### R-1: cursor row source not discriminated in editor-alone tests

Suggested fix: in `the_editor_draws_write_mode_under_the_head` put the cursor on `one **two**`
and assert the drawn row is `one **two**` (and the row below it `three` as read mode shows it).

### R-2: the cursor row in the write-mode screen helper of page_moves

Suggested fix: let `text_on_screen` blank the cursor row in write mode (it returns its index
already), or compare in `moved` without the cursor rows, so the helper reads the same rows as
`write_screen_is_whole`.

### R-3: rows past the end not checked

Suggested fix: assert that each drawn row at `i >= model.len()` is empty.

## Checks run

On an archive of e7976cb8 in `/data0/tmp-s4/critic-290e-4` (own target, deleted after):

- `cargo clippy --all-targets -- -D warnings`: clean (exit 0).
- `cargo nextest run --no-fail-fast`: 5266 run, 5265 passed, 16 skipped, 1 failed:
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which needs a `.git` that an archive
  does not have (cause outside the change, as in the three earlier reviews). Snapshot, graph,
  baseline, traceability, `code_size` and the new tests pass.
- `cargo test --doc`: not run (no doc test changed).
- Mutation for R-1 and the deviation: with the raw cursor row turned off in `view_write.rs`
  (`.filter(.. && !code && false)`), `the_editor_draws_write_mode_under_the_head` and
  `the_group_draws_write_mode_and_tells_its_rows` pass, `write_keys::the_cursor_row_keeps_its_words`
  fails, and the four write-mode `page_moves` tests pass. So the cursor-row source is guarded by one
  app test only; the skip in `write_screen_is_whole` adds no hole beyond that.
- By hand: no file under `tests/snapshots/` changed in `f822d006..e7976cb8`; no `.writer()` /
  `.seen(` in root code outside `docs` and `editor`; each removed pass fed only `held_lines`.
