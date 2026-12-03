---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 19 (plan 6.3e3): 9e30cd2a"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 19 of the move to The Elm Architecture

The review covers 9e30cd2a (plan 6.3e, part e3). Read mode of the note pane now draws a window
from the blocks of the model: the screen and one screen above and below it. Each current block is
styled through the `BlockStore` of the pane from its `at`. The decorations (word limit, confusing
rows, table selection, gutter, the "say it here" arrow, the spec button, the block cursor) read
the offsets of the window. Code files, and a model whose key does not match, cut the window from
the whole render. What read mode shows is correct. A differential probe compared every cell
(symbol, colors, modifiers) and the cursor of 4,500 screen rows between 9e30cd2a^ and 9e30cd2a.
Apart from the clock in the head, the two commits drew the same cells. The speed-up holds: the
first draw of a 327 KB note fell from 38 ms to 0.8 ms in release. The test suite does not pin the
new offsets, though. Four mutations that put the confusing rows, the gutter and the table
selection on the wrong rows pass all 1,757 tests (D19-1). Two smaller findings: a comment in
`fit.rs` is now wrong, and `update` still costs 33 to 52 ms per resize or return from write mode
(D19-2). Each cycle with a recap still hashes the whole note four times (D19-3).

## Scope

Reviewed: the diff of 9e30cd2a (`read_window.rs`, `read_window_tests.rs`, `read_plan.rs`,
`read.rs`, `frame.rs`, `review.rs`, `code_pane.rs`, `write.rs`, `kept_view.rs`, `geometry.rs`,
`tests/common/mod.rs`, `tests/document_text.rs`, `tests/layout.rs`). Also reviewed where the
window depends on them: `Kept::update`, `Kept::view`, `blocks_in`, `block_of_line`,
`block_of_word`, `BlockStore::block` and `trim`, `write_shown` (the shared store), `memo`,
`fit::fit_document`, `fit::shown`, `read_key`, `note_head`, `boxtable::in_table` and `edge`,
`click_task` and the mouse paths that read `fit::shown`. These were checked against DOC-2, DOC-3,
DOC-7, DOC-10, DOC-17, DOC-26, BUDGET-1, VIEW-6, PANES-34, PANES-35, WORK-13, FILES-22, FILES-40,
FILES-45 and FILES-47.

Not reviewed: part e2 (309f897e), which another critic reviews, and parts e4, e5 and 6.3d. The
findings do not count their absence.

Each finding was reproduced with a probe in a copy of the repository. The probes are not in the
repository.

Probes and checks that found no defect:

- Differential dump (`probe_e3.rs`, run at 9e30cd2a^ and 9e30cd2a). It writes each cell of the
  note pane with its fg, bg and modifiers, and the cursor position, after each step. The first
  note has front matter, headings, nested lists, quotes, small tables, `rust` fences, links and
  tags, and a box table of 150 rows. The steps cover `j`, 60 page downs, `G`, page ups and `g`. A
  plain selection starts above the window and grows by 130 rows. A click lands on a table cell
  far down, and a selection grows 140 rows down and back, past `REACH`. They also cover a mouse
  drag, `alt-s` (say it here) with the page downs after it, and a resize to 76 columns. The second
  note has 300 paragraphs with a review that marks lines 3, 61, 121, 201 and 203. It goes over the
  word limit, through 40 page downs and 40 `k`. The third is a code file of 600 lines with long
  wrapped lines, through 30 page downs and `j` with the gutter. The dumps hold 8,300 rows in all,
  and they are the same apart from the time in the date and review rows.
- `say_row` against the whole render for an empty note, a title alone, a blank line, a title and
  a blank line, trailing blank lines, a lone fence and front matter alone: the same row each time.
  The window rows were equal to the whole render in each case.
- The memo key "read-window": `key` is a content hash of the head text, the path, the held text
  and the width. In read mode `fit_document` always updates the model with no limit, so the kept
  blocks are all current, and the blocks of one key are a function of that key. `renders`, the
  block count and `stale` only add misses. The styled head depends only on its text and the
  theme. A write-mode document has the write key, which never equals the read key. No collision
  was found apart from the 64-bit hash itself.
- Model key mismatch: `Driver::draw_at` and the update loop run `fit` before each draw, so a draw
  sees a model of the current key. During a peek, `fit_document` updates the model to the peek
  text (same path, kept reused), and the window draws from it. A missing document goes to
  `draw_no_version`, as before. The cut path renders the current text whole, so where it is used
  it shows the right rows, more slowly. No frame of wrong rows was found.
- The shared `BlockStore`: read blocks use `raw = None`, so they are the same entries as the
  non-cursor blocks of write mode at the same width. `trim` keeps the blocks of the last render
  and `SPARE_ROWS` of the others. A memo hit does not touch the store.
- Table selection: the slice `min - REACH .. max + REACH + 1` covers the `edge` walk of
  `in_table` from the anchor, and the rules between the ends, so the result equals the old one on
  the whole text. The differential probe confirms this past row 500.
- Mouse: clicks, drags and task boxes map rows through `fit::shown` (the whole geometry of the
  model), which this commit does not change. The differential drag steps match.
- Cost, in release, on a 327 KB markdown note at 100x50:

  | Step | 9e30cd2a^ | 9e30cd2a |
  | ---- | --------- | -------- |
  | First draw after the open | 38.1 ms | 0.75 to 0.88 ms |
  | `j` + draw (20) | 0.03 + 0.80 ms | 0.03 + 0.39 to 0.86 ms |
  | Page down through the note (297 pages): draw | avg 1.69, max 2.61 ms | avg 0.56, max 3.0 to 3.4 ms |
  | `G`: draw | 2.55 ms | 0.47 ms |
  | Resize to 60 columns: update + draw | 39.2 + 37.0 ms | 41.6 + 0.56 ms |
  | `Esc` after one typed char: update + draw | 61.3 + 0.9 ms | 52.0 + 0.66 ms |

  On a 327 KB code file, a page down draws in 1.65 ms on average (was 3.29 ms). The first draw
  of that code file takes 2.2 s in release at both commits. That is the whole highlight that part
  e4 removes, not this commit, but the plan should record the number.
- `cargo clippy --all-targets -- -D warnings`, `cargo nextest run` (1,757 passed) and
  `cargo test --doc` pass at 9e30cd2a. The version goes from 0.139.281 to 0.139.282. The new
  source files are under 300 lines, the unit tests are in `read_window_tests.rs`, and the commit
  message has no attribution line.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| D19-1  | medium   | `src/core/ui/read.rs:120`, `:131`, `:149`, `:240`, `:247` | The offsets of the window that `draw_read` hands to the confusing rows, the gutter and the table selection have no test that fails when they are wrong. | WORK-13, FILES-22, PANES-34, PANES-35 | fixed |
| D19-2  | low      | `src/core/app/fit.rs:105` | The comment of `fit_document` says that the model renders with no limit until the view draws from the model, which it now does; `update` still renders every block and builds the whole geometry, 33 to 52 ms per resize or return from write mode. | DOC-10, BUDGET-1 | fixed |
| D19-3  | low      | `src/core/ui/read.rs:80`, `src/core/ui/read_plan.rs:142` | With a recap, each cycle of read mode still hashes the whole note four times through `read_key`, so a draw stays O(n). | BUDGET-1 | fixed |
| D19-4  | low      | `src/core/app/fit.rs:178` (the loop of `keep_text_place` and `fit_read_window`) | Found in the review of 553802bb. A page down that renders the window puts the read cursor back through the text map. A cursor on the label row of a fence (` rust`) moves to the first code row at char 12, so later pages land one or two rows off the whole render. | DOC-4, DOC-25 | fixed |

### D19-1: the offsets of the window are not pinned by a test

The property tests check `confusing_in`, `gutter_rows` and `cut` at the unit level. No test checks
what `draw_read` passes to them, or the table slice. Each mutation below passes all 1,757 tests
at 9e30cd2a:

- M2: `confusing_rows(.., (0, &shown.line_rows), ..)` at `read.rs:120`. Past the first screens,
  the confusing tint lands on the rows of other lines or on none.
- M4: `draw_gutter(.., (0, &shown.line_rows), ..)` at `read.rs:131`. A code file scrolled down
  numbers its lines from 1 again.
- M7: `Some(i)` instead of `i.checked_sub(*first)` at `read.rs:240`. A table selection below row
  100 paints no cell.
- M1: `REACH / 4` in the slice of `table_of` at `read.rs:153`. A selection that starts more than
  25 rows below the top border of a table loses the table (PANES-35 names 100 rows).
- M5: `let n = 0` at `read.rs:247`. The middle rows of a plain selection paint one char.

The progress line of this part already names "the confusing rows at the top edge untested". The
gap is larger than that: none of these offsets is tested on a window that does not start at row
0. AGENTS.md asks for a test that fails first.

Probes (`tests/probe_e3b.rs` of the copy), each passing at 9e30cd2a:

- `probe_gutter_far_down`: a 600-line code file, 10 page downs; the gutter of a row that shows
  `fn fN()` must read `N+1`. Fails with M4.
- `probe_confusing_far_down`: a review marks line 201 of 300 paragraphs. After paging to it, the
  bg of its row must differ from that of paragraph 98. Fails with M2.
- `probe_table_far_down`: 120 paragraphs, then a box table of 150 rows. A click on `row 40`, `v`
  and `J` three times; on the row of `row 41`, the cell must be painted and the left border must
  not. Fails with M7 and with M1.

Suggested fix: add tests like these three to the test files of read mode, naming WORK-13,
FILES-22, PANES-34 and PANES-35, and one for the middle rows of a plain selection far down. Each
should fail with its mutation above. The code file test may also name FILES-22 in
`the_window_of_a_code_file_has_its_rows_and_line_numbers`, which checks line numbers but names
only DOC-8.

### D19-2: the comment of `fit_document` is wrong now, and `update` is still O(n)

`fit.rs:103-106` says: "The read view draws a render of the whole document, so the model renders
all its rows too, with no limit, until the view draws from the model." After this commit the view
draws from the model, but `fit_document` still sends `limit: None`. It also asks for
`d.geometry()`, the whole rows, for `keep_text_place` and `view.fit`. The draw is fast now, so
`update` carries all of the cost in the size of the note. In release on 327 KB, a resize that
changes the width takes 33 to 42 ms of update. `Esc` after one typed char in write mode takes
52 ms, because the blocks after the write-mode limit render again. BUDGET-1 allows 8 ms for the
cycle. This was the same before the commit (39 and 61 ms, plus the draw). It is not a regression,
but the comment now describes a condition that is already met.

Suggested fix: change the comment to say that the model renders all rows until 6.3d gives read
mode a limit (DOC-10, DOC-25). Record in the plan under 6.3d that read mode still costs 33 to
52 ms in `update` on a resize and on `Esc` after an edit, through the render with no limit and the
whole geometry.

### D19-3: a recap still makes each cycle hash the whole note

`read_key` builds the head through `note_head`, and `recap_lines` stamps `note.body` for the
"changed since" flag (`read.rs:80`). Read mode calls `read_key` from `fit_document`,
`read_geometry` and `read_shown`, once each per cycle, plus once in `fit` before a test draw.
Probe `probe_bytes_hashed_per_draw` uses a 350 KB note and the counter `bytes_hashed`. With no
recap, a `j` hashes 81 bytes and its draw 393 bytes. With a recap, a `j` hashes 350,077 bytes and
its draw 1,400,377 bytes, four times the note. The counts at 9e30cd2a^ are the same, so this is
not a regression. It is the part of a draw that is still O(n) once the window is in place. The
plan records the same stamp for write mode (e2, 55 µs a hit), but not for read mode. The progress
line names only "`read_key` still on each draw".

Suggested fix: have the model keep the "changed since" flag of the recap for each held version, or
key the note hash by `held_hash()` as the tags are keyed. Add a check of `bytes_hashed` with a
recap to `read_mode_draws_only_the_window`. If this is left for later, record it in the plan with
the numbers above.

## Fix review

Reviewed: d9ff0c8a, the fix of D19-1 to D19-3, which also fixes parts 18 and 20. The review used
a new copy of the repository and compared it with d9ff0c8a^ (6b92f108). It reran the mutations and
probes of the first review and the differential dump, and added probes for page downs through a
long note, for a resize near the bottom of a note, and for the split hint at the top of a long
note.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D19-1 | d9ff0c8a | a critic with a new context that did not write the fix | accepted | `tests/read_window_marks.rs` covers the gutter, a confusing line, a table selection 40 rows into a 150-row table, and a plain selection. All four tests are far down a note. Each of M1, M2, M4, M5 and M7 fails exactly one of them, and the unmutated code passes all four. The probes of the first review also pass. |
| D19-2 | d9ff0c8a | same | rejected | The comment is corrected. Read mode now has a limit: `Esc` after an edit went from 48.6 to 13.2 ms, and a resize at the top from 43.4 to 2.7 ms (release, 327 KB, a width not seen before). The limit, though, makes page downs skip rows (D19-2a). Two costs remain or moved. A resize far down still takes 42.6 ms (old: 40.0 ms): a width change marks block 0 stale, and the walk renders from there to the screen. `G` after an edit at the top went from 0.05 to 41.4 ms, which the plan records. The resize far down is not in the plan. |
| D19-3 | d9ff0c8a | same | accepted | `probe_bytes_hashed_per_draw` with a recap: a `j` hashes 354 bytes, and its draw (with the fit) 1,308 bytes, against 350,077 and 1,400,377 before. Putting the `note-hash` stamp back fails `read_mode_draws_only_the_window`. One gap: putting `stamp(&note.body)` back into `read_key` fails no test. That branch runs only when the note pane does not hold the note (a peek). Notes: `Note::hash` caches the hash of a `pub body`. No code changes `body` in place today (one `mem::take` builds a new `Note`), but nothing enforces that. |

### D19-2a: a page down in read mode skips rows that were never shown

With the limit, the rows below the screen and the margin (a quarter screen) are stale or raw: one
row for each source line. A page down moves the cursor by a screen of those rows. The fit then
renders the blocks there and puts the cursor back on its place in the text, and the wrapped rows
of that place lie further down. The view follows the cursor, so the scroll moves by more than a
screen, and the rows in between are never on the screen.

Probe `probe_page_down_shows_every_line`: a note of 300 paragraphs that wrap to two rows, at
120x30, paged down 80 times. It collects the paragraphs that each screen shows. At d9ff0c8a, 36
paragraphs are never shown (104, 114, 123, 124, 133, 134, and so on). The scroll goes 162, 187,
217, 246, 276 on a screen of 23 rows. At d9ff0c8a^ every paragraph shows, and the scroll goes by
23 rows. The differential dump shows the same thing. In the rich note, the page downs move 38,
39, 38, 41 and 37 rows instead of 33. The 327 KB note needs 251 page downs from top to bottom
instead of 297. Up to the first page down that reaches stale rows, the dumps of d9ff0c8a^ and
d9ff0c8a match cell for cell, and so do those of the code file. The page down breaks the reader
keys, which move by screen rows (LAYOUT-3), and DOC-25. DOC-25 asks that the blocks a move
brings near the screen be rendered so the view shows them. The view should not jump over them.

Suggested fix: render the blocks that a jump reaches before the cursor moves, then move in the
rendered rows. For example, before a page down, extend the model to the scroll plus two screens
and the margin. Another way: keep the scroll moving by one screen and place the cursor on the
rows that the render made. Add the probe as a test. Check `ctrl-d`/`ctrl-u`, if read mode has
them, and the wheel. For the cost: let a width change keep the blocks above the screen stale
and walk from the block of the scroll line, or record the 42 ms resize far down in the plan
with the `G` gap walk (D16-8).

Regression checks in read mode at d9ff0c8a, all without a failure:

- A peek (FILES-45, FILES-47), a missing document (FILES-40) and a document that loads (DOC-12):
  the suite passes (1,779 tests). `fit_document` sends the peek text with the limit, and a key
  change still renders from the first changed block. A note that is missing still reaches
  `draw_no_version`.
- The find preview still renders the whole note through `read_lines`, unchanged.
- Table selection near `REACH`: `probe_table_far_down` (a click on row 40 of a 150-row table)
  and `probe_table_top_of_long_table` (row 3 of a 95-row table, whose bottom border is beyond
  the limit) pass. A table is one block, so its rows render whole once any of them is in the
  limit.
- The split hint of the status bar at the top of a 3,900-word note shows (`over_limit` is found
  in the stale tail).
- Gutter, confusing rows and a code file: the probes pass, and the dumps of the code file match.

### Second round: 553802bb

Reviewed: 553802bb, the fix of D19-2a and of the notes of the first round. `fit::reach` renders
the rows that a move reaches before the move. A block is current only at the current width. A
resize keeps each block with its state and wraps again only the rows of a window
(`Kept::extend(src, rows)`). The view caches key on `Document::generation()`. `Note::body` is now
private. The review used a new copy and compared it with d9ff0c8a and with 9e30cd2a, the last
commit that renders the whole note in read mode.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D19-2 (D19-2a) | 553802bb | a critic with a new context that did not write the fix | accepted | `probe_page_down_shows_every_line` passes: all 300 paragraphs show. The 327 KB note takes 298 page downs (297 at 9e30cd2a, 251 at d9ff0c8a), at 1.98 ms on average and 4.24 ms at most for key + draw. A resize to a new width far down takes 2.4 ms (d9ff0c8a: 44.0 ms). At the top it takes 2.6 ms. `Esc` after an edit takes 9.4 ms. After a resize far down, `k`, page up and the wheel go up to the top through rows of the old width. Every paragraph shows, and the top paragraph never moves by more than one per `k` or wheel step. A row of the screen is never wider than the column. A click after `G`, and after a resize far down and 20 page ups, puts the cursor on the clicked paragraph. Mutations: without `reach` in `read.rs`, `page_down_in_read_mode_shows_every_line` fails. Without it in `write.rs`, `page_down_in_write_mode_shows_every_line` and the round-trip test fail. With `extend` wrapping from block 0, `a_resize_wraps_only_the_blocks_of_a_window` fails. The fix also brings a new defect, D19-4. |
| D19-3 (the `read_key` gap) | 553802bb | same | accepted | With `memo::stamp(note.body())` back in `read_key`, `a_peek_with_a_recap_hashes_no_text_on_a_draw` fails. `body` is private behind `body()` and `Note::new`, so the cached hash cannot go stale. |

Notes of the second round:

- The `G` cost is broader than the plan says. The plan records "`G` in read mode after an edit at
  the top (40 ms)". The first `G` after opening a 327 KB note also takes 39.6 ms (43.3 ms at
  d9ff0c8a, 0.04 ms at 9e30cd2a). The gap walk renders every block between the screen and the
  end. The plan should name the first `G` after an open, which 6.3d ("`G` renders the last
  screen") is to fix.
- `d.generation()` in the key of "read-window" is untested. Removing it fails no test (1,791
  passed). A width change rewraps from the spare without a render, so `renders` alone may not
  tell two states apart. A test for this would need a resize to a new width and back.

### D19-4: a page down that renders the window moves the cursor off a fence label

After the render that a page down causes, the fit loop runs `keep_text_place` on the new
geometry. The new geometry has a new key, so the cursor goes back through its text place. On rows
where the map from row to text and back is not the identity, the cursor moves. Probe
`probe_page_cursor_drift` (the rich note of the differential, 100x40, five `j` and then page
downs) shows it:

| Page down | 9e30cd2a (whole render) | 553802bb |
| --------- | ----------------------- | -------- |
| 12 | row 401, char 0, ` rust` (the label of the fence) | row 402, char 12, `  fn main() { println!("15"); }` |
| 13 | row 434, char 0 | row 435, char 0 |
| 15 | row 500, char 0 | row 502, char 12, the code row of the next fence |

From that page on, every page differs from the whole render by one to four rows. The differential
dump shows this from page down 11, and the cursor jumps right by 12 chars into the code. No
row is skipped: the step stays within a screen. The words note, whose rows are all prose, matches
9e30cd2a cell for cell. The map of the code rows is the open point D10-10. Before this fix, it was
used only on a resize or a new text. Now it runs on the page downs that render.

Suggested fix: when a render of the window leaves the rows of the cursor's block and of every
block before it unchanged, keep the row and the column instead of putting them back through the
text. Or put back only when rows above the cursor changed. Add the probe as a test: page downs
through a note with fences, compared with the rows and places of the whole render.

### Third round: 55d668b3

Reviewed: 55d668b3, the fix of D19-4 and of the untested `generation()` key. `Kept::changed()`
records the first row that the last update or window render changed. `Geometry::kept` holds the
key of the rows before that render and that row. When the cursor and the other end of the
selection are above it, `keep_text_place` keeps their row and char and takes the new key. In all
other cases it maps through the text as before. The review used a new copy and compared it with
9e30cd2a, the whole render.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D19-4 | 55d668b3 | a critic with a new context that did not write the fix | accepted | `probe_page_cursor_drift`, the case of the second round, now matches 9e30cd2a over 30 page downs: the same scroll, row, char and row text on every page, including the fence label ` rust` at page 12, which stays at char 0. The full differential dump also matches 9e30cd2a cell for cell on every screen of the rich note and of the words note. The rich note covers the page downs, `G`, page ups, a plain and a table selection past `REACH`, a click, a drag, "say it here" (which opens the chat and narrows the column), and page ups and downs after a resize to 76 columns. After the chat opens, the row numbers of the model differ from the whole render, by 21 rows, because rows of the old width are kept above the screen. The screens are the same. Mutation: without the new `kept` arm in `keep_text_place`, `a_render_below_keeps_the_place_of_the_cursor` fails. `page_downs_through_fences_land_on_the_places_of_the_whole` passes without that arm, so it does not pin the fix. The synthetic test does. A regression test of the page-down sequence above would pin the case that the user sees. |
| `generation()` in the key of "read-window" (note of the second round) | 55d668b3 | same | accepted | Without `d.generation()` in the key, `a_window_rendered_from_the_spare_store_draws_its_new_rows` fails. |

The plan now names the first `G` after an open, as the second round asked. At 55d668b3,
`cargo nextest run` passes (1,786 tests, 3 skipped).

With this round, every finding of part 19 (D19-1, D19-2 with D19-2a, D19-3 and D19-4) has a fix
that a critic accepted.

## Checks run

At 9e30cd2a in a copy: `cargo clippy --all-targets -- -D warnings` (clean), `cargo nextest run`
(1,757 passed, 3 skipped), `cargo test --doc` (passed). Mutations M1, M2, M4, M5 and M7 ran
against the full `cargo nextest run`: all passed. M3 (`say_row` with no head) failed
`say_marks_the_place_until_the_answer_ends`. M10 (`cut` with `line0: 0`) failed
`the_window_of_a_code_file_has_its_rows_and_line_numbers`. The probes of D19-1 ran against M1, M2,
M4 and M7: each fails with its mutation. Timings were taken with `cargo test --release` at
9e30cd2a^ and 9e30cd2a on the same machine.

At d9ff0c8a in a new copy: `cargo nextest run` (1,779 passed, 3 skipped). Mutations M1, M2, M4,
M5 and M7 ran against `tests/read_window_marks.rs`: each fails one test. The `note-hash`
mutation fails `read_mode_draws_only_the_window`, and the `read_key` stamp mutation passes it.
The differential dump and the timings (release) were taken at d9ff0c8a^ and d9ff0c8a.

At 553802bb in a new copy: `cargo nextest run` (1,791 passed, 3 skipped, with the probes of the
review in the copy). Mutations of the second round ran against the full suite: `reach` removed
from read mode and from write mode, `extend` from block 0, the body stamp in `read_key`, and
`generation()` removed from the key. All of them fail a test except the last. The differential
dump was taken at 9e30cd2a and 553802bb, and the timings (release) at 9e30cd2a, d9ff0c8a and
553802bb.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
