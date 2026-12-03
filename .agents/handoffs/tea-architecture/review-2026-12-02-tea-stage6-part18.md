---
status: "draft"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 18 (plan 6.3e2): 309f897e"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 18 of the move to The Elm Architecture

The review covers 309f897e (plan 6.3e, part e2). Write mode of the note pane now draws a window
from the blocks of the model: a screen above the scroll to a screen below the screen. Current
blocks are styled through `BlockStore` from their `at`. The block of the cursor renders live, and
the rows after it move by its gain. Stale blocks show their model rows as plain text, and raw
blocks show one row for each source line. The words come from sums kept for each block.
`BlockStore` keeps the blocks of earlier renders up to 16,384 rows. The window is correct for
current blocks. Over 117 frames of moves and page keys, the selection, and undo and redo far from
the screen, the screens (text, styles and cursor) are the same as those of the whole render at the
parent commit. A fence opened near the bottom of the screen styles the screen and the margin
correctly. The cost claim holds: a typed key with fit and draw on 326 KB takes 2.6 ms, against
19 ms before. But e2 draws the blocks that the model has not rendered, and those blocks now
appear after common actions that the progress note does not name. A paste longer than the
margin, or any change of the column width, shows unwrapped, unstyled source rows on the screen
(D18-1). The word count and the red area of the word limit come from the source words of raw
blocks and from the old words of stale blocks (D18-2). The recap stamp that the plan assigns to e2
is still there (D18-3). Some new tests do not check the change (D18-4), and the new property test
fails on correct code with another seed (D18-5).

## Scope

Reviewed: the diff of 309f897e (`write_window.rs`, `write_shown.rs`, `write.rs`, `fit.rs`,
`write_rows.rs`, `review.rs`, `read.rs`, `kept.rs`, `kept_view.rs`, `store.rs`, and the tests in
`write_window_tests.rs`, `kept_tests.rs`, `split_tests.rs`, `write_rows_tests.rs`,
`tests/document_text.rs`). Also reviewed, where the window depends on them: `Kept::update`,
`walk` and `keep_tail` (`kept_walk.rs`), `Document::update`, `render_from` and
`render_live_blocks`, the readers of `WritePlan` (`write_vertical`, `click_task_in_write`,
`fit::words`, `fit_editor`), the wheel and the clicks of write mode (`mouse.rs`), and
`note_head` and `recap_lines`. These were checked against DOC-7, DOC-10, DOC-17, DOC-25, DOC-26,
NOTE-31, VIEW-6 and BUDGET-1.

Not reviewed: e3 to e5 and 6.3d. A jump of the screen into a stale tail after an open fence, which
the progress note names as a gap until 6.3d, is not counted as a finding. The read view still
renders the whole note (D16-2).

Each finding was reproduced with a probe in a copy of the repository. For the screens, the same
probes ran at 309f897e and at its parent b807acc5, and the dumps (text, colors and modifiers of
each cell, the cursor position, the editor place and the scroll) were compared. The probes are
not in the repository.

Probes that found no defect:

- A mixed note (front matter, title, headings, wrapped paragraphs with markup, nested lists,
  tasks, quotes, tables, `rust` fences, numbered lists) at 80x40: 60 `Down`, 12 `PageDown`, 30
  `Right` with `Down`, and 14 `PageUp` give 117 frames. All are the same as at the parent,
  including the cursor row and column at block edges and on wrapped rows.
- Shift-`Down` 90 times over many blocks: the selection rows, including rows beyond the first
  window, are the same at each sampled frame. `esc` and `i` give the same screen.
- A fence typed on the 30th row of a 40-row screen, then one `PageDown`: the same screens. The
  rows of the screen and the margin are code. The second `PageDown` reaches the stale tail (the
  named gap).
- Undo twice after a paste and a typed key far from the screen: the same screens.
- An empty note, a title only, front matter only, a short note, and a note that ends in an open
  fence, at 80x20 with moves and typing: all 40 frames are the same.
- The wheel in write mode moves the cursor (`Editor::Vertical`), and a click in write mode only
  toggles a task. So the screen is always in the window after `fit_editor`, and the far-cursor
  window is used only before `follow`.
- `PageDown` and `PageUp` find enough spans in the window for a page in the mixed note. No
  `G` or select-all exists in write mode.
- `BlockStore`: `used` counts each block once for each render. `trim` keeps the blocks of the
  current render and drops the oldest down to half of the limit. A width or a theme is a new key,
  so the old entries age out. The `Parse` in each entry shares its fence through an `Arc`.
- Release timings, a typed key with fit and draw (and `Down` with draw), 120x50, median of 20:

  | Note | b807acc5 | 309f897e |
  | ---- | -------- | -------- |
  | 326 KB, the cursor near the top | 19.1 ms (`Down` 16.9 ms) | 2.6 ms (`Down` 0.8 ms) |
  | 326 KB, the cursor deep | 19.6 ms (17.9 ms) | 2.8 ms (1.0 ms) |
  | 326 KB, a fence opened at the top of the window (the key that opens it) | 66.9 ms | 5.9 ms |
  | 326 KB, typing below that open fence | 22.3 ms (19.5 ms) | 2.7 ms (0.9 ms) |
  | One paragraph of 300 KB, the cursor in it | 36.0 ms (1.0 ms) | 30.0 ms (1.0 ms) |

  The paragraph of 300 KB is one block, and both the model and the store render it on each key.
  The plan records this for 6.3d.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| D18-1  | high     | `src/core/ui/write_window.rs:114`, `src/text/markdown/kept_walk.rs:72` | After a paste longer than the margin, or after any change of the column width, the screen shows source lines that are not rendered: one row for each line, no wrap, no style, cut at the column. | DOC-10, DOC-17, NOTE-31 | |
| D18-2  | high     | `src/core/ui/write_window.rs:142`, `src/text/markdown/kept.rs:61` | The word count and the row of the word limit count the source words of raw blocks (also code) and the old words of stale blocks. A false red area covers the screen. | DOC-17 | |
| D18-3  | medium   | `src/core/ui/read.rs:80` | Each `write_plan` call on a note with a recap still stamps the whole saved text, although the plan assigns that work to e2. | BUDGET-1 | |
| D18-4  | low      | `tests/document_text.rs:1058`, `tests/document_text.rs:1071`, `src/core/ui/write_window_tests.rs:105` | Two new tests do not check the window, and the property test skips the words and the cursor whenever the model has a block that is not current. | DOC-10, DOC-7 | |
| D18-5  | low      | `src/core/ui/write_window_tests.rs:94` | The oracle of `the_window_is_write_mode_of_the_whole` compares stale rows above the cursor block, so the test fails on correct code with `PROPTEST_SEED=5`. | - | |

### D18-1: rows that are not rendered show on the screen after a paste or a resize

`Kept::update` renders up to `limit_of` (the scroll before `follow` plus two screens). The new
lines after that point become raw blocks (`keep_tail`, `Block::raw`). A width change moves every
block to the spare first, so all lines after the limit become one raw block. Before e2 the view
rendered the whole text and did not show this. Now `parts` draws a raw block as `Part::Plain`, one
row for each source line: no wrap, no style, and the markup visible. That stays until an edit near
those rows walks from the stale start. Nothing in e2 renders them on a scroll (DOC-25, 6.3d). The
progress note names only "a jump into a stale tail". These triggers are common, and the first one
hits the screen that the user is looking at:

- `probe_a_long_paste_shows_styled_rows`: 200 short paragraphs, the cursor on the 7th line, and a
  paste of 200 pairs `## Pasted k` and a long line with `**bold**`. The first frame after the
  paste shows 8 rows of `## Pasted k`, and each long line is one row cut at 80 columns. At b807acc5
  the same probe passes. The rows are styled headings and wrapped paragraphs.
- `probe_a_resize_keeps_the_words_and_the_style`: 400 heading-and-paragraph pairs in write mode
  at 80 columns, a resize to 70, then six `PageDown`. The screen shows 18 rows with `## Head` or
  `**bold**`, one row for each line. At b807acc5 the screen is styled. A toggle of the tree or of
  the chat that narrows the column below its width is the same width change.

The cursor in such a block is also styled from the old state. In the differential probe the
cursor line after `PageDown` into a stale tail drew a table, while the text there is in an open
fence. A raw block's line `k` is rendered from the `at` of the block's first line
(`Live::of`).

Suggested fix: do not land the window without a synchronous render of the window's raw and stale
blocks. For example, in `fit_written` (or in a new `fit` step after `fit_editor`), when
`blocks_in` of the new window meets a block that is not current, call `update` with a limit at the
bottom of the window, so that the walk resumes from the stale start (the DOC-25 render of 6.3d,
pulled into e2). On a width change, keep the blocks of the old width after the limit as stale
blocks, with their rows, rather than one raw block. Add both probes as tests.

### D18-2: the words come from blocks that are not rendered

`window` sums `words` from the offsets of the model. A raw block counts `count_words` of each
source line (`Block::raw`, new in this commit). That counts code in a fence, which the whole
render counts as 0. A stale block keeps the words of its old state. `over_limit_row` takes the
row of the word after the limit from the same sums. That row is a model row, so with a raw tail it
is one row for each line.

- `probe_pasted_code_counts_no_words`: `# A`, a fence with `start`, and a paste of 400 code lines
  after `start` inside the fence. Words 1,825, over-limit row 266, and the red area covers the
  screen. At b807acc5: 1 word, no red area.
- `probe_a_fence_at_the_top_makes_the_words_code`: 2,000 paragraphs of 5 words, then a fence typed
  on the 3rd line. Words 9,825 and an over-limit row of 473. At b807acc5: 5 words, no over-limit
  row. The `S` (split) hint and the red area follow these numbers.
- In the resize probe of D18-1 the over-limit row moves from 253 to 217, while at b807acc5 it
  stays at 253.

Before e2 the words were exact in every state, and the plan names the word count without the wrap
only for 6.3d.

Suggested fix: this is solved by the same synchronous render as D18-1, while the screen and the
margin are concerned. For the tail, count no words for raw lines inside a fence: carry the fence
state through `keep_tail`, or count raw blocks as unknown and keep the last exact count until the
render. Add the two probes as tests that compare with a model fit with no limit.

### D18-3: the recap still stamps the whole saved text on each call

`recap_lines` keys `note-hash` by `memo::stamp(&note.body)`, and `write_plan` runs at least three
times for each key and once for each draw. The plan for e2 says: "the recap of the head stamps
the whole saved text on each `write_plan` … the model keeps that stamp or the 'changed since'
flag". The commit and the progress note do not mention it. Probe
`probe_a_key_with_a_recap_hashes_the_note`: the note of
`write_mode_renders_and_reads_only_the_window` (79 KB) with a recap shown. One `Down` with its draw
hashes 480,281 bytes, about six times the note. The test of the window checks `bytes_hashed`
only on a note with no recap.

Suggested fix: keep the hash of the saved text in the model where the body is set (or the
"changed since" flag with the recap). Key the head by it, and add a recap to the note of
`write_mode_renders_and_reads_only_the_window`, so that the test fails with the stamp.

### D18-4: tests that do not check the change

- `a_move_in_the_window_renders_at_most_two_blocks` passes at b807acc5: the whole render through
  the store also renders at most two blocks on a move. It does not check the window.
- `write_mode_renders_and_reads_only_the_window` checks the typed char with
  `screen.contains("paragraph 1x") || screen.contains("x")`, which any `x` on the screen
  satisfies. Its other checks do fail at b807acc5 (5,001 blocks made at the start of write mode).
- `the_window_is_write_mode_of_the_whole` returns before it compares the spans, the cursor, the
  words and the over-limit row whenever `kept.stale()` is set. Its rows are compared only above the
  first block that is not current. So D18-2 and the raw rows of D18-1 pass it.

Suggested fix: replace the move test with one that fails on the whole render, for example a move
in a note of 10,000 lines that checks `write_lines_read` or the styled blocks of the window. Make
the typed-char check name the row of the cursor. In the property test, compare the words and the
over-limit row with a model fit with no limit when the screen holds no stale row, and check the
cursor in every case.

### D18-5: the property test fails with another seed

With `PROPTEST_SEED=5`, `the_window_is_write_mode_of_the_whole` fails: `the row 9 of the window`
is `fn main() {}` while the whole has an empty row. The minimal case has a model limit of 0, so
every block is raw or stale (`stale` at row 0), and the cursor is in the stale block at row 10.
The oracle sets `current` to the row of the cursor block when that block is not current. It
ignores a stale start above it, and so it compares the stale row 9. The window is right to show
the stale row there. Seeds 1 to 4 and 6 to 8 pass. The fixed seed hides the gap, and a change of
the strategy can start to fail with no change of the code.

Suggested fix: set `current` to the smaller of the stale start (shifted by the gain only below
the cursor block) and the row of the cursor block. Run the test with a few seeds once.

## Fix review

No fix is reviewed yet.

## Checks run

- `cargo clippy --all-targets -- -D warnings` at 309f897e: no warning.
- `cargo nextest run` at 309f897e: 1,743 tests passed, 3 skipped.
- The new tests at b807acc5: `write_mode_renders_and_reads_only_the_window` and
  `a_fence_opened_and_closed_again_finds_its_styled_blocks` fail (5,001 and 4,999 blocks made), and
  `a_move_in_the_window_renders_at_most_two_blocks` passes (D18-4).
- `the_window_is_write_mode_of_the_whole` in release with `PROPTEST_SEED` 1 to 8: seed 5 fails
  (D18-5).
- The probes above, at 309f897e and at b807acc5, in a copy of the repository.
