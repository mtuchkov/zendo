---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 22 (plan 6.3d): 4b984960"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 22 of the move to The Elm Architecture

The review covers 4b984960 (plan 6.3d), without its fixes of part 21, which the fix review of
part 21 covers. The open now renders only the window at the place of the open. `Cmd::OpenDocument`
carries `Visible`, and `Kept::open` renders the screen and the margin there. A code file also gets
the highlight state of each line (`skim_rest`). A jump skims the blocks above its window: they get
their state and their words with no render, and keep one row for each source line until they
render (`kept_skim.rs`). `document_opened` takes the model with no render of a window. The open at
each place shows the screen and the cursor of the whole render. In read mode, a scroll up from `G`
or from an open at a line shows the screens of the whole render. Two defects come from the rows
above a jump. In write mode, a key that scrolls up can move the text by up to 12 rows (D22-1). In
read mode, a cursor on a table row can move one row the wrong way (D22-2). The lazy open also moves
work from the runtime to the loop of the UI. Each render of a window builds the rows of the whole
document again, so `G` and the first pages through a 1.2 MB note cost up to 17 ms (D22-3). Two
parts of the change have no test that fails without them (D22-4, D22-5).

## Scope

Reviewed: the diff of 4b984960 in `cmd.rs`, `files.rs`, `files_open.rs`, `fit.rs`, `reader.rs`,
`geometry.rs`, `perform.rs`, `perform_files.rs`, `fence.rs`, `split.rs`, and in `text/markdown`:
`kept.rs`, `kept_skim.rs`, `kept_render.rs`, `kept_lines.rs`, `kept_sums.rs`, `kept_walk.rs`,
`kept_window.rs`, `kept_view.rs` and `kept_words.rs`. The changed tests were reviewed too:
`kept_tests.rs`, `kept_window_tests.rs`, `kept_code_tests.rs`, `write_window_tests.rs`,
`tests/document_text.rs`, `tests/page_moves.rs`, `tests/text_input.rs` and `tests/worktree.rs`.
They were checked against DOC-9, DOC-12, DOC-14, DOC-17, DOC-25, FILES-50, FILES-54 and BUDGET-1,
and against the rules of `AGENTS.md`.

Not reviewed: the fixes of D21-1 to D21-4, which the fix review of part 21 covers. Also not
reviewed: the open of a code file, which still highlights every line in the runtime. That cost is
the same as at the parent, and the plan records it as left over.

Each finding was reproduced with a probe or a mutation in a copy of the repository, at 4b984960
and at its parent. The probes are not in the repository. Most probes run two apps side by side:
one opens the note as the user does, and in the other every block is rendered first by page downs.
After each key, the probe compares the two screens and the places of the two cursors.

Probes that found no defect:

- The open at a place. A step of the transcript at lines 101, 401 and 600 of a note of 300 wrapped
  paragraphs shows the screen and the cursor of the whole render, from another document and in the
  open document (`probe_step_*_opens_as_the_whole`). A find hit takes the same `Place::Line`. The
  last place of a session document, after 400 and 900 moves down in wrapped paragraphs, and also
  after a resize while away, shows the same 27 rows and the same cursor
  (`probe_session_place_with_wrapped_rows`). A new width while a document opens at a step line
  (DOC-14) asks again with the line 400, the lead 3 and the new height
  (`probe_rewrap_keeps_the_line`). For a missing document the runtime gives no blocks, and
  `document_opened` does not touch the model (read, not probed).
- Read mode after `G` on the note of 300 wrapped paragraphs, against the whole render: 400 `Up`
  keys, 60 `PageUp` keys, 300 `shift+Up` keys (a selection across the skimmed rows), 400 wheel
  steps, and a click on the top row after every seventh wheel step. The screens, with the scroll
  bar column, and the cursors are the same at each step. The same holds after an open at line 401
  (`PageUp` and `Up`), and for a code file of 800 lines with block comments and long lines
  (`PageUp` and 400 `Up` from `G`, with the line numbers of the gutter). The say mark keeps its
  source line and gets its row from the model on each draw.
- On a note of 2,500 lines of the project documents (fences, tables, lists), an open at line 800
  followed by 120 `PageDown` keys shows the screens of the whole render.
- Mutations. Rendering no rows above the place in `Kept::open` fails
  `an_open_renders_only_the_window_of_its_place`. `skim_from` that keeps the fence of the start
  fails `an_edit_with_a_limit_keeps_the_rest` and `the_window_is_write_mode_of_the_whole`.
  `visible_of` that opens a `Place::Line` at the top fails
  `an_open_at_a_line_renders_only_the_screen_there`. A jump lead of 30 rows fails
  `a_jump_puts_the_row_in_the_view` and `the_left_place_keeps_the_screen_row_the_head_and_its_document`.
  `row_of_line` that gives the first row of the block in place of the row of the line passes all
  tests. Blocks of one paragraph make that change almost always the same, so it is not a finding.
- The property tests of the windows (`the_window_is_write_mode_of_the_whole`, the `kept` and
  `kept::window` property tests) pass with `PROPTEST_SEED` 1 to 14 in release.

Differences older than this commit, which the probes give at 4b984960~1 too:

- `G` in read mode puts the cursor on the first row of the last line when that line wraps, while
  with every block rendered it goes to the last row.
- From a step at line 301, page downs to the end give a last page other than the one of the whole
  render.
- `the_read_window_is_read_mode_of_the_whole` fails with `PROPTEST_SEED` 1, 6 and 10 as well as 11
  and 13 (the say row is off by one), at both commits.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| D22-1 | medium   | `src/core/app/fit_model.rs:88`, `src/core/editor/geometry.rs:82` | In write mode after a jump, a scroll up renders the skimmed blocks above the screen, and the scroll keeps its row number, so one key moves the text by up to 12 rows. | DOC-25 | fixed (8b79cfc9, e1a6fa99) |
| D22-2 | low      | `src/core/app/fit.rs:205` | In read mode, a render of the blocks above the screen while the cursor is on a table row moves the text one row the wrong way, and the screen stays one row off the whole render. | DOC-4, DOC-25 | fixed (8b79cfc9) |
| D22-3 | medium   | `src/core/editor/geometry.rs:135` | Each render of a window builds the rows of the whole document again; with the open no longer rendering the whole, `G` and the first scroll through a note pay it on the loop of the UI, up to 17 ms on 1.2 MB. | BUDGET-1 | fixed (8b79cfc9) |
| D22-4 | low      | `src/text/markdown/kept_skim.rs:93` | No test fails when the shift of the limit by the rows of a skimmed gap is removed; without it a jump renders 673 blocks in place of 17. | DOC-25, BUDGET-1 | fixed (8b79cfc9) |
| D22-5 | low      | `src/core/app/files_open.rs:38` | No test fails when the open of a session document at its place renders the top in place of its place. | DOC-9, FILES-54 | fixed (8b79cfc9) |

### D22-1: write mode moves the text when the rows above it render

After `G` and `i`, or after a move of the cursor far down, the blocks between the last current
block and the window of the cursor are skimmed. Each of them counts one row for each source line.
A scroll up brings them into the window, and `written_rows_current` renders them. Their rows
change, so every row below them moves. Read mode puts its cursor back on its place in the text
after such a render (`keep_text_place`). Write mode keeps its scroll as a row number. The text
under it moves by the rows that the rendered blocks gained or lost.

Failure scenario, probe `probe_write_g_i_moves`: a note of the first 2,500 lines of the project
documents, at 120 by 30, read mode, `G`, `i`, then 1,500 `Up` keys. The probe measures how far
the text column moves on each key.

| Commit | Moves by 0 rows | by 1 row | by 2 | by 3 | by 6 | by 12 | changed rows (the cursor block) |
| ------ | --------------- | -------- | ---- | ---- | ---- | ----- | ------------------------------- |
| 4b984960~1 | 15 | 724 | 0 | 0 | 0 | 0 | 761 |
| 4b984960, every block rendered first | 15 | 724 | 0 | 0 | 0 | 0 | 761 |
| 4b984960 | 176 | 479 | 75 | 4 | 1 | 2 | 763 |

One `Up` at line 1785 moves the text 12 rows down. `probe_write_page_up_after_jump_to_end` shows
other screens than the whole render from the second `PageUp` on. Its scroll is 2,468 against
3,419, and the text is two rows off. The tests that were changed to compare from the row of the
cursor line (`write_screen_is_whole`, `the_window_is_write_mode_of_the_whole`) cannot see this.
They move the whole render by the shift of the cursor line, so a screen that jumps with its cursor
passes.

Suggested fix: when a render of a window in write mode changes the rows above the scroll, move the
scroll by the same number of rows. The model knows them: the row of the first block on the screen
before and after the render. Then the text stays where it was, as read mode keeps its text place.
Add a test that moves up line by line after `G` and `i` and checks that each key moves the text by
at most one row, against the whole render.

### D22-2: a cursor on a table row moves the wrong way

`keep_text_place` puts the read cursor back on its place in the text after a render that changed
rows at or above it. The place of a row of a table has no start in the text (`starts` is `None`),
and the round trip from the row to the text and back lands one row off. Before this commit, the
rows above the cursor rarely rendered again in read mode. Now every scroll up from a jump or from
an open at a place renders them.

Failure scenario, probe `probe_docs_up_is_continuous_lazy`: the note of 2,500 lines of the project
documents, opened at line 1,200 by a step of the transcript, then 600 `Up` keys. At key 548 the
cursor is on screen row 3, on a row of a table. The key moves the text one row up, where it should
stay or move down. The cursor stays on screen row 3, so it lands one row lower in the table. The
same probe with every block rendered first, and the same probe at 4b984960~1, have no such key. In
`probe_docs_step_then_page_up` (an open at line 2,000, then `PageUp`), 114 of 120 screens are one
row off the whole render from the sixth page on.

Suggested fix: when the cursor row has no place in the text, keep the view by the first row of the
screen that has one, or move the scroll by the rows that the render added above the screen, as in
D22-1.

### D22-3: the rows of the whole document are built on each render of a window

`Document::geometry` builds `Geometry` again after each change of the model. `make` copies the
text, the rows, the words, the starts and the code flags of every row. Before this commit the open
rendered the whole document in the runtime. The first pass through a note then rendered nothing,
and the geometry stayed. Now each page down and each page up from `G` renders a window and builds
the geometry again. In 40 page downs from the top of the 1.2 MB note there were 39 builds (key
3.9 ms, draw 1.6 ms on average; one `Kept::text()` alone is 1.05 ms).

Failure scenario, probe `probe_bench_all`, release, 120 by 50, three runs at each commit. The open
is the open and its tick. `G` is right after the open. The page keys are 40 page downs from the
top, then `G`, then 40 page ups, then 100 `Up` keys.

| Note | Commit | Open | `G` + draw | Page down, mean / max | Page up after `G`, mean / max | `Up`, mean / max |
| ---- | ------ | ---- | ---------- | --------------------- | ----------------------------- | ---------------- |
| 340 KB prose | 4b984960~1 | 93 first, 49-51 | 3.0-5.0 | 1.2-1.5 / 1.9-2.8 | 1.2-1.5 / 2.3-3.1 | 1.4 / 2.8-3.3 |
| 340 KB prose | 4b984960 | 42-45 | 5.3-8.8 | 2.4-3.3 / 2.8-5.6 | 2.0-2.9 / 3.8-5.2 | 1.3-1.5 / 2.6-4.4 |
| 1.2 MB prose | 4b984960~1 | 185-191 | 7.0-9.4 | 1.3-1.4 / 2.7-3.5 | 1.3-2.1 / 2.6-3.8 | 1.2-2.0 / 2.5-3.9 |
| 1.2 MB prose | 4b984960 | 153-170 | 10.7-16.7 | 5.1-7.6 / 6.2-10.9 | 3.6-5.6 / 8.1-13.0 | 1.3-1.5 / 4.5-6.8 |
| 317 KB rust | 4b984960~1 | 1,326-1,361 first, 40 | 5.0-6.7 | 5.0-5.1 / 5.2-6.7 | 5.0-5.2 / 5.4-6.8 | 5.0-5.1 / 6.6-6.9 |
| 317 KB rust | 4b984960 | 1,332-1,390 first, 27-30 | 8.3-8.9 | 7.2-7.3 / 9.7-10.0 | 7.5-8.4 / 8.8-10.4 | 7.2-8.1 / 9.4-11.2 |

The open is cheaper, and it runs away from the loop of the UI. The keys on the loop cost more:
`G` on 1.2 MB and the slowest page keys on 1.2 MB and in the rust file are over the 8 ms of
BUDGET-1, where the parent stayed under it except for `G` on 1.2 MB. The probe does not reproduce
the 40 ms of `G` after an open at the parent that the commit message names. In this probe the
parent wrapped the whole note at the open, and `G` cost 3 to 5 ms on 340 KB.

Suggested fix: build the geometry from the first row that the render changed. `Geometry::kept`
already names that row, so the rows above it can be shared. Or let the read view draw the window
from the blocks (the rest of 6.3e3). Until then, record the keys over the budget in the plan, with
the numbers of the 1.2 MB note and of the rust file.

### D22-4: the shift of the limit after a skim has no test

`skim_part` sets `pass.shift`, the rows that the skim of the gap added or removed. `limit_now`
moves the end of the window by it, so the window keeps its size in the new rows. Mutation: `shift`
is always 0. All 1,801 tests pass. The tests of the skim use paragraphs of one row, whose skimmed
rows equal their rendered rows, so the shift is close to 0.

Failure scenario, probe `probe_a_jump_past_a_gap_of_wrapped_rows`: 2,000 paragraphs of 30 words at
width 40, a fence opened at the top with a limit of 100 rows, then `extend(6000..6100)`. The jump
renders 17 blocks. With the mutation it renders 673: the end of the window stays in the old rows,
which are many more than the new ones.

Suggested fix: add the probe as a test of `kept_window_tests.rs`, with a gap whose old rows are
many more than its source lines, and assert the count of renders and the rows of the window.

### D22-5: the open of a session document at its place has no test

`visible_of` gives a `Place::At` the source line of the cursor and the screen row of the cursor as
the lead. Mutation: `Place::At` gives `(0, 0)`, the top. All 1,801 tests pass. The session document
then opens with the top rendered in the runtime. The place applies after the answer, and the loop
of the UI renders the window there. The screen is right, so only the work moves, and no test
counts it for this path. The changed tests in `tests/worktree.rs` compare the place that the user
sees, which is correct.

Suggested fix: count the renders of the loop when a session document opens again at a place far
down, as `an_open_at_a_line_renders_only_the_screen_there` does for a step, so that the mutation
fails.

## Fix review

Reviewed: 8b79cfc9, the fixes of D22-1 to D22-5 (and of D21-1, see part 21), in a new copy of the
repository and in a copy of its parent 8b79cfc9~1. Each new test was run under the mutation of its
fix against the whole suite. The probes of this report were written again (not in the repository):
two apps side by side, one lazy and one with every block rendered first, on a note of the first
2,500 lines of the project documents (264 table lines) and on a code file of 816 lines, at 120 by
30; after each key they compare the screen, the screen row of the cursor and, in write mode, the
line of the cursor. In read mode each probe also checks that the rows of the geometry are the head
and the rows of the model. On the clean copy: `cargo clippy --all-targets -- -D warnings` gives no
warning, `cargo nextest run` runs 1,830 tests, all pass, 4 skipped, and `cargo test --doc` has no
failure. `fit.rs` has 300 lines, the limit. The version goes from 0.139.295 to 0.139.296, and the
commit message passes `.githooks/commit-msg` and names no tool.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D22-1 | 8b79cfc9 | a critic with a new context that did not write the fix | rejected | The key up is fixed; page up is not. Up: after a step at line 2,000 of the documents note, `i` and 1,500 `Up` keys show the screens and lines of the whole render at every key (the parent: 531 of 1,501 screens differ, by up to 23 rows). The same holds for 600 `shift+Up` and 300 wheel steps in write mode, and for the code file. After `G` the screens stay one row off the whole render, but so they do at the parent: that is the older difference of `G` named under "Differences older than this commit". Mutation: no scroll move in `written_rows_current` fails `up_in_write_mode_after_a_jump_keeps_the_text` and `page_ups_in_write_mode_after_a_jump_show_the_screens_of_the_whole`, and no other test. Page up: after the step at line 2,000, `i` and 40 `PageUp` keys, 5 of 41 screens differ from the whole render (the parent: 40 of 41). At page 7 the cursor lands on line 1,866 against 1,864, and the text is 2 rows off; at page 19 it is 3 rows off. After `G`, 10 of 41 screens differ, and at pages 13 to 19 the cursor is two lines off (2,230 against 2,228), which the `G` difference does not explain. So the probe of this finding (`probe_write_page_up_after_jump_to_end`) still fails. Cause, from an instrumented copy: before the page up from line 1,878 (the top of a table of 17 rows), `reach` checks the view rows 1,868..1,900 as rows of the model (`written_rows_current`, `fit_model.rs:134`), but the head has 3 rows. The first current row of the model is 1,868, so nothing renders. `write_vertical` then stops at the first span of the plan (`write_rows.rs:96`, span 12 to 0 lazy, span 15 to 0 whole). Above the rendered rows, that span is at another place of the text. With the check moved by the head rows, 2 of 41 screens still differ (the cursor one screen row off at pages 10 and 37). The new tests use paragraphs with no table and no head difference, so they cannot see it. Suggested change: check the rows that a page reaches as rows of the model (without the head), and render the rows of the plan above the cursor before the move, so that the first span of the plan is a rendered row. Add the documents-note page-up comparison (tables, lists, headings) as a test. |
| D22-2 | 8b79cfc9 | same | accepted | `read_places` takes the places of the cursor and the other end on current blocks (`Kept::place_of_row`), and after the render `keep_read_places` puts them on the new rows of the same places and moves the scroll by the same rows. No row goes to the text and back. Mutation: no `keep_read_places` fails `up_in_read_mode_after_a_jump_keeps_the_text`, and no other test. Probes on the documents note, against the whole render: an open at line 1,200 and 600 `Up` keys, 0 of 601 screens differ (the parent: 385); an open at line 2,000 and 40 `PageUp` keys, 0 of 41 (the parent: 33); 40 `PageDown` keys from line 1,200, and 300 wheel steps up from line 2,000, none differ. After `G`, each of 2,500 `Up` keys moves the text by 0 or 1 row and the cursor one row up in the text (the parent: 71 keys break it, by up to 7 rows), and so do 1,500 `shift+Up` keys (the parent: 19). The code file gives the same. `a_row_has_a_place_that_a_render_above_keeps` checks the round trip of each row of a note with tables. |
| D22-3 | 8b79cfc9 | same | accepted | `Document::make` takes the rows at the start and at the end that equal the rows of the geometry before (`patched`, `geometry.rs:184`). It moves them when no reader holds that geometry, and `fit_screen` drops its copy before the next render. `send_read` sends no lines under the same key and path. The prefix and suffix compare is bounded by the shorter length, so they do not overlap; hand cases with rows removed and added in the middle give the new rows. Mutation: `patched` never takes the base fails `a_window_render_keeps_the_rows_of_the_geometry_before` (the pointer check), and no other test. The read probes above check after every key that the rows of the geometry are the head and the rows of the model, and none fails. The rows, words, starts and code flags of the geometry are still built whole on each render, and only the text is patched. Release, a 1.2 MB note of prose at 120 by 50, three runs at each commit, with the draw: `G` 8.2 to 14.1 ms at the parent and 5.7 to 6.2 ms now; 40 page downs, mean 2.4 to 3.3 ms and max 2.6 to 5.4 ms at the parent, now mean 1.9 to 2.6 ms and max 2.3 to 4.0 ms; 40 page ups after `G`, mean 2.2 to 2.6 ms, now 1.7 to 2.3 ms. The absolute numbers of the commit (16 to 7.5 ms) are from another note and machine; the gain is in the same direction and close to the same ratio, and `G` is now under the 8 ms of BUDGET-1. The page keys of the rust file are left over, as the handoff says. |
| D22-4 | 8b79cfc9 | same | accepted | `a_jump_past_a_gap_of_wrapped_rows_renders_only_its_window` is the probe of the finding: 2,000 wrapped paragraphs at width 40, a fence at the top with a limit of 100 rows, then `extend(6000..6100)`. It asserts at most 30 renders and a window of 100 to 130 current rows. Mutation: `limit_now` adds 0 in place of `pass.shift` (`kept_skim.rs:63`). The test fails on the count of renders (`kept_window_tests.rs:211`), and no other test of 1,830 fails. |
| D22-5 | 8b79cfc9 | same | accepted | `a_session_document_opens_again_with_only_its_place_rendered` leaves a document of 2,000 paragraphs at its end in session 1, opens another document in session 2, and goes back. It checks the place that the user sees and at most 36 renders in the loop. Mutation: `visible_of` gives `Place::At` the line 0 and the lead 0 (`files_open.rs:38`). The test fails, and no other test fails. |
| D22-1 | e1a6fa99 | a critic with a new context that did not write the fix | accepted | `written_rows_current` now checks and renders rows of the model, the view rows without the head, and the scroll keeps the line of the cursor on its screen row while the cursor is on the screen, else the top row (`written_anchor`, `fit_model.rs:164`). The probes of the rejected row, on the documents note against the whole render: after a step at line 2,000, `i` and 40 `PageUp` keys, 0 of 41 screens differ (5 at 8b79cfc9), and the cursor lands on the same lines. 1,500 `Up` keys, 600 `shift+Up` keys and 300 wheel steps also show no difference. After `G`, 2 of 41 page-up screens differ (pages 1 and 2, one row); the same probe gives the same 2 screens at 4b984960~1, where the open renders the whole note, so the windows of the open do not cause it. It is the older `G` difference: after `G` and `i` the cursor is on line 2,480 with a lazy open and on line 2,481 after page downs to the end, also at 4b984960~1; `probe_write_g_up_vs_whole` and `probe_read_page_up_after_g` fail on it with the same numbers at both commits. The probes `probe_write_g_i_moves`, `probe_write_step_up_moves` and `probe_write_g_type_then_up` expect too much: they ask that each screen is the screen before moved by 0 or 1 row, but write mode shows the source of the line of the cursor, so a key that enters or leaves a table changes other rows. Their histograms are the same at 4b984960~1 and at e1a6fa99, key for key, and the comparison with the whole render shows no difference. New probes near the anchor, after the step at line 2,000 in write mode, against the whole render: a typed key before each of 40 page ups; a resize between 120 and 100 columns before each of 40 page ups; two `shift+Up` keys before each page up; four wheel steps up, then `Up`, 150 times (the cursor leaves the screen, so the top row is the anchor); Enter, a key and three `Up` keys, 200 times. None differs. Mutations: no head rows subtracted, and the top row always the anchor, each fails `page_ups_in_write_mode_through_tables_show_the_screens_of_the_whole` and no other test of `page_moves`, `document_text` and `text_input`; no move of the scroll fails that test and the two write tests of 8b79cfc9. On the clean copy: clippy gives no warning, `cargo nextest run` runs 1,847 tests, all pass, 4 skipped, `cargo test --doc` has no failure. `fit_model.rs` has 188 lines; the version goes from 0.139.298 to 0.139.299; the commit message passes `.githooks/commit-msg` and names no tool. |

## Checks run

On a clean copy of 4b984960:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,801 tests run, all pass, 3 skipped. This includes `code_size`,
  `traceability`, `doc_limits` and `user_data_writes`.
- `cargo test --doc`: no failure.
- Sizes: `kept.rs` 291 lines, `kept_skim.rs` 128, `kept_lines.rs` 63, `kept_render.rs` 41,
  `kept_walk.rs` 164, `kept_sums.rs` 144, `files_open.rs` 104, `fit.rs` 297. The tests are in
  `*_tests.rs` or in `tests/`, and the new tests name their requirements. The version goes from
  0.139.291 to 0.139.292. The commit message passes `.githooks/commit-msg` and names no tool.

With the probes added to the copy:

- The probes of the open at a place, of read mode after `G`, of the session document and of DOC-14
  pass. See "Probes that found no defect".
- `probe_write_g_i_moves`, `probe_write_up_after_jump_to_end` and
  `probe_write_page_up_after_jump_to_end` fail at 4b984960 and pass at 4b984960~1 (D22-1).
- `probe_docs_up_is_continuous_lazy`, `probe_docs_step_then_page_up` and
  `probe_docs_step_then_up` fail at 4b984960 and pass at 4b984960~1 (D22-2).
- `probe_bench_all` and `probe_bench_split` in release at both commits: the table of D22-3.
- `probe_a_jump_past_a_gap_of_wrapped_rows` passes, and fails with the mutation of D22-4.
- Mutations: see "Probes that found no defect", D22-4 and D22-5.
