---
status: "completed"
date: "2026-12-04"
scope: "branch tea-architecture, plan item 6.4, step 6.4.1: d215e3c0 (parent 765cde15)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 6.4.1, the blocks of a document keep their inked rows

The review covers d215e3c0. `Block.text` of `Kept` now holds theme-free `Row`s with their inks and
code kinds. The read window colors the rows of current blocks with `core::ui::ink::lines` and takes
no `BlockStore`. The write window colors the model rows for `Part::Styled`. The live block and the
whole-text fallback still use `BlockStore`. The screens are equal to the parent in all 769 screens of
an independent dump, and the full suite passes. The review found no defect on the screen. It found
a conflict with the approved text of DOC-3, tests that no longer test what they claim, stale and raw
rows whose colors no test pins, and a memory cost for rows that are not rendered.

## Scope

Reviewed: the diff of d215e3c0 in `src/text/markdown/kept*.rs`, `src/core/ui/read_window.rs`,
`read_plan.rs`, `write_window.rs`, `find.rs`, the two new test files and the two changed tests. The
review also read the paths that the diff relies on: `split::render_from`, `themed::render_block`,
`BlockStore::block`, `Kept::view`, `Spare`, and the memo keys of `read_shown` and `write_shown`.

Not reviewed: the real terminal loop. The dump drew frames with `Driver::draw_at` on a
`TestBackend`. The time of the clock was masked: the preview and the float show the minute of the
file.

## What was checked and held

- Screens (item 1). An uncommitted probe (`tests/critic_dump.rs`, a copy at
  `/tmp/s0c4/critic_dump.rs`) wrote each cell with its symbol, fg, bg and modifiers. It ran once at
  the parent and once at the commit. 769 screens are byte-equal, with the minute of the clock
  masked. The cases:
  - A note with front matter and every kind of block: headings, inline styles, links, tags,
    three-level lists, tasks, numbered lists, nested quotes with lists, a table with wrapped
    cells, CJK, emoji and a ZWJ family, fences in rust, python and with no language, indented
    code and rules. Widths 47, 60, 80, 100 and 141, in themes 0 to 3.
  - Read mode: six page-downs, four theme changes, a resize to a narrower and taller pane, and
    page-downs after it.
  - Write mode: 70 moves of the cursor line over the edges of every block, a selection of five
    rows, a theme change, a fence opened at a blank line and closed by enter, typing in the
    fence, and a resize and a resize back.
  - A 1.2 MB note and a 300 KB rust file at widths 52 to 107. Each was shown at the top, after
    four page-downs, at the end (`G`) and back at the top (raw rows past the limit), in another
    theme, and in write mode. A fence was opened at the top, and 12 page-downs followed it.
    After `esc`, 12 page-downs went through the stale blocks, then a resize and six page-downs.
  - The float, with each line of the note typed in it and eight moves up. Find previews of two
    matches in a 3-copy note, four moves in the list, and a theme change under the preview.

  A theme change re-renders nothing in the model, since `Kept` takes no theme. The read memo
  stamps `t`, so the window is colored again with the right colors (the screens are equal).
- Equivalence by construction: a current block's rows come from
  `render_from(part, width, at, None, true)`. That is the call of `render_block` that
  `BlockStore::block` made before, and the same `ink::lines` colors it. A block is `Current` only
  when it is not raw, is before `stale`, and has the width of `Kept`. The read model is used only
  when its key (with the width) matches, and the write model likewise. So the dropped fallback
  `lines.len() == v.rows` cannot be needed. `skim_part` changes `at` only on raw blocks, and these
  show plainly.
- The fence test (item 2). `a_fence_opened_and_closed_again_finds_its_styled_blocks` now counts
  the model's renders and the view's renders, and the bound ≤3 stays. A model that renders the
  screen again after the close now fails, but did not before. No defect that failed before passes
  now: the view no longer renders a current block, so the view part of the old count cannot grow.
- Rules (item 4). The draw changes nothing: `read_window::window` takes `&ReadOf` and `&Theme`,
  and the read path no longer touches the `BLOCKS` thread-local. No thread-local was added.
  `tests/ink_source.rs` covers `src/text/markdown/kept*.rs` (in `LAYOUT_DIRS`) and passes, so the
  model's layout names no theme. `tests/core-baseline.toml` is unchanged and `core_source` passes.
- Memory bound (item 3). The spare store of `Kept` trims to `max(2 × rows, 1024)` rows, and
  `BlockStore` to `SPARE_ROWS`. Both are still in rows, so the growth is in proportion and has no
  unbounded case. The view holds colored rows only for the window (memo `read-window`,
  `write-rows`) and for the live blocks (`BLOCKS[0]`). No current block is held both as a `Row`
  in the model and as a `Line` in a view store outside the window. See D23-5 for raw rows.

## Findings

| ID    | Severity | Location                                   | Finding                                                                                                                       | Requirement       | Outcome |
| ----- | -------- | ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| D23-1 | medium   | `src/text/markdown/kept.rs:45`, `kept.rs:62` | The model now keeps the colors of inline styles and the highlight kinds of code, which DOC-3 puts in the cache of the view. No milestone note or decision record says so. | DOC-3, DOC-6, VIEW-4 | skipped (an open question of the user: MODEL-7 for documents and the text of DOC-3; plan 6.4) |
| D23-2 | low      | `src/text/markdown/kept_render_tests.rs:86`, `src/core/ui/window_ink_tests.rs:90`, `kept.rs:62` | The tests and comments name MODEL-7 for the blocks of a document. MODEL-7 states the rows of the items of a thread.              | MODEL-7           | skipped (an open question of the user: MODEL-7 for documents and the text of DOC-3; plan 6.4) |
| D23-3 | medium   | `tests/document_text.rs:1188`, `src/core/ui/read_window_tests.rs:147` | The read-mode work bounds are vacuous now. `write_blocks_made` cannot count read mode, and the renamed test bounds no coloring work. A view that colors every row of the note passes. | DOC-10, BUDGET-1  | fixed (001e3ba6) |
| D23-4 | low      | `src/core/ui/window_ink_tests.rs:55`, `read_window_tests.rs:79` | No test pins the plain look of stale blocks: stale blocks colored with their old inks pass the suite in read and in write mode. | DOC-17            | fixed (001e3ba6) |
| D23-5 | low      | `src/text/markdown/kept.rs:93`             | A raw block keeps each source line as a full `Row` (128 bytes), and `Kept.src` holds the same text again. With nothing rendered, the 1.2 MB note grows by 4.6 MB. | DOC-26            | fixed (001e3ba6) |

### D23-1: the model holds decoration

`document.md:33` defines the decoration as "the highlight of code, the colors of inline styles,
the theme". DOC-3 puts the decoration in the cache of the view and says it comes asynchronously.
DOC-6 says the view shows plain text until the cache has it. After this commit, `Block.text`
holds `Row.inks` (bold, italic, link colors as hue slots) and `Row.kinds` (syntect kinds) in the
model. The comment at `kept.rs:45` still says "the geometry, with no style of the theme
(DOC-3)". The design note of plan 6.4 calls this the default decision and moves the kinds out in
6.4.3. But AGENTS.md wants temporary behavior in a milestone document, and a decision in a decision
record. Neither exists, so DOC-3 is broken with no record.

Suggested fix: record the interim state, with the step that ends it, in the milestone document.
Ask the user to decide whether the inks of inline styles belong to the geometry. If they do,
change the definition in `document.md` and DOC-3 through a reviewed edit, and keep only the code
kinds as decoration. Fix the comment at `kept.rs:45`.

### D23-2: MODEL-7 named for documents

MODEL-7 (`model.md:88`) says that the model of a thread holds the wrapped rows of each item. The
new tests and comments cite it for the blocks of a document: `kept_render_tests.rs` (the file
comment and both tests), `window_ink_tests.rs`, the `Block.text` comment, and `read_window.rs:5`.
The traceability check accepts the ID because it exists. But no document requirement states what
these tests verify, so the coverage of MODEL-7 is overstated.

Suggested fix: name the document requirements that hold, DOC-2 and DOC-5 (with DOC-3 after
D23-1). If the user wants a document form of MODEL-7, add a new ID in a reviewed specification.

### D23-3: the read-mode work bounds

`read_mode_draws_only_the_window` (`tests/document_text.rs:1188-1222`) asserts `opened <= 80`,
"a move of the cursor styles no block" and `came <= 26` with
`zendo::core::ui::write_blocks_made()`. Read mode no longer uses `BLOCKS`, so these values are 0
whatever the code does. The renamed `the_read_window_colors_only_the_rows_of_the_window` asserts
the size of the output and that the model renders nothing. It does not assert how many rows the
view colors. Before, `store.made() <= 32` and `<= 11` failed a view that styled blocks outside
the window. Now `read_window::window` could color all 10,000 rows (`ink::lines` over each block of
the note) and then cut the window, and it would pass. That is a frame cost of the size of the note
(BUDGET-1). The same holds in write mode for `Part::Styled`: the `write_blocks_made` bounds at
`document_text.rs:1147-1180` and `1226-1242` count only the live block now.

Suggested fix: count the rows that `ink::lines` colors (a counter of the view, as `made` is), and
assert in both tests that the count is at most three screens. Replace the `write_blocks_made`
asserts of read mode with that counter.

### D23-4: stale blocks colored as current pass

Mutants M2 and M4 (below) color a stale block with its old inks in read mode and in write mode,
and all 2,131 tests pass. M3 gives raw rows `ink::lines`, which makes them empty lines because
raw rows have no pieces. Only one unrelated test fails on it
(`worktree_moves::the_old_place_of_a_move_is_struck`). `the_read_window_is_read_mode_of_the_whole`
compares colors only for rows above `stale`. `the_windows_color_the_rows_of_the_model` uses no
limit and no earlier text, so its windows have no stale or raw block.

Suggested fix: in `window_ink_tests.rs`, update `Kept` from an earlier text and with a limit, as
`read_window_tests::check` does. Then assert that stale and raw rows have the plain style
(`fg` of the theme, one span with the row text) in read mode and in write mode.

### D23-5: raw rows cost a full `Row`

`Block::raw` builds `Row { text, ..Row::default() }` for each source line. That is 128 bytes of
struct against the 24 of a `String`, and the text is a copy of the line that `Kept.src` already
holds (D21-2 keeps the lines once for rendered blocks). I measured with a counting allocator
(`/tmp/s0c4/critic_mem.rs`) on a 1.2 MB note of the kinds above, at width 80:

| Case                              | Parent  | Commit  |
| --------------------------------- | ------- | ------- |
| limit 150, after the open         | 23.7 MB | 28.3 MB |
| limit 150, a fence opened, closed | 26.3 MB | 31.0 MB |
| all rendered, after the open      | 25.3 MB | 37.9 MB |
| all rendered, fence opened        | 54.6 MB | 76.9 MB |
| all rendered, fence closed        | 53.0 MB | 75.3 MB |

The values include the source lines of the test. With the limit, only 95 blocks are rendered: the
+4.6 MB is the struct cost of about 44,000 raw rows, with no ink in them. This is about twice the
2 MB that the plan claims. With the spare store full (2 × rows), the model reaches 77 MB for a
1.2 MB note. The bound is still in rows, as DOC-26 counts, so this is a cost, not a broken bound.

Suggested fix: let a raw block keep no rows and read its lines from `src` (a raw row is its source
line). Or keep a light row with no vectors until a render. Record the bytes per row next to the
DOC-26 limit, so that 6.4.2 and 6.4.3 can check the bound in bytes.

## Mutations (item 5)

Each mutant ran the full suite (`cargo nextest run`, 2,131 tests).

| Mutant                                                                    | Failing tests |
| ------------------------------------------------------------------------- | ------------- |
| M1 read window colors `v.text[..part.len()]` (wrong slice)                | 3, among them `the_windows_color_the_rows_of_the_model` |
| M2 read window colors stale blocks                                        | 0 (D23-4)     |
| M3 read window colors raw rows (they become empty)                        | 1, unrelated  |
| M4 write window colors stale blocks                                       | 0 (D23-4)     |
| M5 `Part::Styled` with source line `v.line + 1` (starts off by one)       | 7             |
| M6 `Part::Styled` drops the last row                                      | 23            |
| M7 `Kept::render` drops all inks                                          | 105           |
| M8 `Kept::render` drops the code kinds                                    | 9, with both golden tests |
| M9 `Kept::render` drops the fill                                          | 4, with the golden note test |
| M10 `Kept::render` with `live = false`                                    | 17            |
| M11 `push_rendered` start row + 1                                         | 6             |
| M12 `push_rendered` indent as in code for a note                          | 1 (`the_window_is_write_mode_of_the_whole`) |

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D23-1 | - (an open question of the user, plan 6.4) | a critic with a new context that did not write the fix | - | No code change; the default of the plan holds until the user answers. |
| D23-2 | - (an open question of the user, plan 6.4) | a critic with a new context that did not write the fix | - | No code change; the tests still name MODEL-7 for documents, with the note in the plan. |
| D23-3 | 001e3ba6: `core::ui::rows_colored()`; bounds in `the_read_window_colors_only_the_rows_of_the_window` (≤60 per window and per scroll), `read_mode_draws_only_the_window` (≤150) and `a_draw_in_write_mode_renders_nothing` (≤50) | a critic with a new context that did not write the fix | accepted | A mutant that colors every current block of the note before it cuts the window fails the read unit test. It passes `read_mode_draws_only_the_window`, as the fix says: with the row limit, almost every block there is raw. `rows_colored` is a thread-local `Cell` in `src/core/ui/ink.rs`. `model_cells` leaves out the view (`VIEW` in `tests/core_update/cells.rs`), so `tests/core-baseline.toml` is rightly unchanged. It is a test counter of the view, as the counters of `memo` are; it counts every `Row::line`, the chat's rows too. |
| D23-4 | 001e3ba6: property test `the_rows_that_are_not_current_are_plain` | a critic with a new context that did not write the fix | accepted | Each of these mutants fails it: stale rows colored with their old inks in read mode (M2 again) and in write mode (M4 again), raw rows in another color, and raw rows read at a wrong slice of the source. It covers stale and raw rows in every theme, after an earlier text at another width, with a limit. |
| D23-5 | 001e3ba6: a raw block keeps no rows; `Block::height`, `BlockView::row_texts`, `Kept::text_rows` read raw lines from `Kept.src` | a critic with a new context that did not write the fix | accepted | My allocator probe on the 1.2 MB note at width 80, limit 150: 28.3 → 21.5 MB after the open, 31.8 → 25.0 MB with a fence opened, 31.0 → 24.2 MB after it closed; all rendered 37.9 MB, unchanged. That is below the parent of 6.4.1 (23.7 MB). 915 screens are byte-equal to 3808d6ef, with the place of the cursor and the minute masked. 56 of them are a new case of 3,000 raw lines with tabs, CJK and emoji at widths 70 and 41: the end, pages up, a selection in read mode and in write mode, the cursor line on raw lines, a typed key, and a fence opened at the top with a jump to the end. The texts of `y` and `ctrl-c` over those rows are equal too. A mutant that drops the raw lines from `text_rows` fails 19 or more tests. |

## Checks run

- At d215e3c0: `cargo clippy --all-targets -- -D warnings` passed with no warning.
  `cargo nextest run` passed: 2,131 tests, 6 skipped, 38 s. `cargo test --doc` passed.
- The screen dump (`tests/critic_dump.rs`, not committed) ran in release at 765cde15 and at
  d215e3c0. The 769 screens are byte-equal with the minute masked.
- The memory probe (`tests/critic_mem.rs`, not committed) ran in release at both commits; the
  table is in D23-5.
- 12 mutants with the full suite; the table is above. The worktree was restored after each one.
- Fix review at 001e3ba6:
  - `cargo clippy --all-targets -- -D warnings` passed with no warning.
  - `cargo nextest run` passed: 2,129 tests, 6 skipped. `cargo test --doc` passed.
  - The screen dump ran at 3808d6ef and at 001e3ba6: 915 screens and 4 copied texts are equal.
  - The memory probe ran at both commits.
  - Six mutants ran with the full suite:
    - stale rows colored with their old inks, in read mode and in write mode: each fails 1 test;
    - every current block colored, then the window cut: fails 1 test;
    - raw rows read at a wrong slice of the source: fails 2 tests;
    - raw rows dropped from `text_rows`: fails 19 or more tests;
    - raw rows in another color: fails 1 test.
