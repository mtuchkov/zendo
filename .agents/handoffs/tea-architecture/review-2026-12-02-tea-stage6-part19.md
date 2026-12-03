---
status: "draft"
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
| D19-1  | medium   | `src/core/ui/read.rs:120`, `:131`, `:149`, `:240`, `:247` | The offsets of the window that `draw_read` hands to the confusing rows, the gutter and the table selection have no test that fails when they are wrong. | WORK-13, FILES-22, PANES-34, PANES-35 | |
| D19-2  | low      | `src/core/app/fit.rs:105` | The comment of `fit_document` says that the model renders with no limit until the view draws from the model, which it now does; `update` still renders every block and builds the whole geometry, 33 to 52 ms per resize or return from write mode. | DOC-10, BUDGET-1 | |
| D19-3  | low      | `src/core/ui/read.rs:80`, `src/core/ui/read_plan.rs:142` | With a recap, each cycle of read mode still hashes the whole note four times through `read_key`, so a draw stays O(n). | BUDGET-1 | |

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

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |

## Checks run

At 9e30cd2a in a copy: `cargo clippy --all-targets -- -D warnings` (clean), `cargo nextest run`
(1,757 passed, 3 skipped), `cargo test --doc` (passed). Mutations M1, M2, M4, M5 and M7 ran
against the full `cargo nextest run`: all passed. M3 (`say_row` with no head) failed
`say_marks_the_place_until_the_answer_ends`. M10 (`cut` with `line0: 0`) failed
`the_window_of_a_code_file_has_its_rows_and_line_numbers`. The probes of D19-1 ran against M1, M2,
M4 and M7: each fails with its mutation. Timings were taken with `cargo test --release` at
9e30cd2a^ and 9e30cd2a on the same machine.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
