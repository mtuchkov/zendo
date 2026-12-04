---
status: "completed"
date: "2026-12-04"
scope: "branch tea-architecture, plan item 6.4, step 6.4.2: 3808d6ef (parent d215e3c0)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 6.4.2, the model renders the live block of write mode

The review covers 3808d6ef. The model now renders the block of the cursor line, with that line as
source (`Kept::live`, `Document.live`, `editor::Msg::Live`). The float has its own document and
goes through the same fit. The view lost `BlockStore`, `BLOCKS`, `themed::cached` and the memo kinds
of its windows. The screens are equal to the parent in 859 screens, with the place of the terminal
cursor, and the full suite passes. The review found one regression of time: the recap in the head
of a note now renders its markdown on each call. It also found a fallback in the view that renders
a whole note, and live paths that only the fit order covers.

## Scope

Reviewed: the diff of 3808d6ef in `src/core/app/fit*.rs`, `src/core/editor/*`,
`src/core/ui/write*.rs`, `read_plan.rs`, `find.rs`, `src/text/markdown/kept_live.rs`, `themed.rs`,
the removed `store.rs` and the changed tests. The review also read `tests/core_update.rs`, for how
`model_changers` counts.

Not reviewed: the real terminal loop. The frames were drawn with `Driver::draw_at` on a
`TestBackend`. The review timed the release build in tests, not in a terminal.

## What was checked and held

- Screens. The probe of review part 23 (`/tmp/s0c4/critic_dump.rs`) now also writes the place of
  the terminal cursor for each screen. It has a new case for write mode in a 3-copy note at
  widths 80 and 53:
  - fast moves of the cursor line, many keys before one draw: 15 down, 7 up, 40 down, 3 up, a
    page, 25 down and 60 up;
  - a selection of ten rows across blocks and across the live block;
  - typing of a paragraph, a list item and a table row;
  - four undos and three redos;
  - the float, with a heading, a nested list, a fence, a quote and a table typed in it, 12 moves
    up, a selection of four rows, an undo and a resize.

  With the cases of part 23 (every block kind, themes, a fence typed open and closed, the 1.2 MB
  note and the 300 KB rust file, stale and raw rows, the find preview), 859 screens at the parent
  and at the commit are byte-equal, cursor included, with the minute of the clock masked. The
  fallback `write-whole` was not taken in any of the 859 draws.
- `Document::with_live(self)`. Its one caller is `Writer::live_document`
  (`src/core/editor/writer_active.rs:66`). That function is reached only through
  `editor::Msg::Live` in `life`, which is the `update` of the editor. `with_live` takes the
  document by value, as `Document::update(before, change)` did before. A function that takes a
  model by value cannot change a model in place: the caller must first take it out through a
  `&mut`, and `model_changers` counts that door. Here the door is `written_mut`, which is private,
  inside the editor component. So it is not a dodge of the counter. `with_live` is `pub(crate)`,
  wider than it needs to be: `pub(in crate::core::editor)` would say who may call it.
- VIEW-1. `write_shown` reads the model and builds a new `WriteRows`, with no memo. Of
  `WriteRows`, only its own `cursor: Cell` changes on a read, as at the parent. `WriteRows::row`
  colors a row with no state. The `write-whole` memo is a cache of the view (VIEW-4, VIEW-6) and
  holds a local `Kept`. `Kept::live` takes `&mut self` but changes nothing, and the view calls it
  only on that local `Kept`. The `Msg::Screen` route takes the float aside (`on_screen`), so a fit
  of the screen behind the float writes the document of the note pane, not the float's.
- The four removed tests of `split_tests.rs`. What they proved has moved:
  - Block-by-block write mode equal to the whole: `write_mode_by_blocks_is_write_mode_of_the_whole`
    (`split_tests.rs:52`), and `the_window_is_write_mode_of_the_whole` with an earlier text, a
    limit and the live block.
  - The colors in each theme: `the_windows_color_the_rows_of_the_model`.
  - The blocks of earlier texts within a limit: `kept_tests.rs:176`, `kept_tests.rs:557` and the
    fence test of `document_text`.
  - Keying by state: `kept_tests.rs:53`, DOC-16. The theme is no longer a key: `Kept` takes none.
  - Only the changed blocks render on a move: `a_line_move_in_write_mode_renders_two_blocks` and
    `a_draw_in_write_mode_renders_nothing`, with `live_renders`.
- `cargo clippy --all-targets -- -D warnings`, `cargo nextest run` (2,128 tests) and
  `cargo test --doc` pass.

## Findings

| ID    | Severity | Location                              | Finding                                                                                                                   | Requirement       | Outcome |
| ----- | -------- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| D24-1 | medium   | `src/core/ui/read.rs:92`, `src/text/markdown/themed.rs:19` | With `themed::cached` gone, `note_head` renders the markdown of the recap on each call: in `read_key` from `update` and in each draw. A key with its draw takes up to 1.8 times as long. | VIEW-4, BUDGET-1  | fixed (b3fef1cc) |
| D24-2 | low      | `src/core/ui/write_shown.rs:92`       | The fallback `whole` renders the whole text in the view with no limit, and weighs it in the memo at the bytes of the source. | DOC-10, VIEW-4    | fixed (b3fef1cc) |
| D24-3 | low      | `src/text/markdown/kept_live.rs:40`, `src/core/ui/write_shown.rs:56` | Two live paths are pinned only by the fit order. A wrong number of rows for the live line of a raw block passes, and so does a view that takes a live block of another cursor line. | DOC-7, DOC-17     | fixed (b3fef1cc) |
| D24-4 | medium   | `src/text/decor.rs:76`, `:151-156`, `src/text/decor_paint.rs:29` (b3fef1cc) | The last kinds of a place are keyed by language, `every`, first line and chunk, with no document. Another code file at the same place shows the kinds of the file before it until its own kinds come. | DOC-6, VIEW-7     | fixed (ffe520fb) |
| D24-5 | low      | `src/core/ui/write_shown.rs:101` (b3fef1cc) | No test pins the bound of the `write-whole` fallback: `kept.update(&src, w, None)` in place of `kept.open(..)` passes the full suite. | DOC-10, BUDGET-1  | fixed (ffe520fb) |
| D24-6 | low      | `src/text/decor_paint.rs:29`, `:42-46` (b3fef1cc) | After a key that inserts or deletes a line in code, every line below it in the window shows the kinds of the line before it until the answer comes, a frame of colors one line off. | VIEW-7            | fixed (ffe520fb) |

### D24-1: the recap renders on each call

`themed::render` lost its thread-local cache. Its callers outside tests are `read_rows_of`, which
has its own memo, and `note_head` (`read.rs:92`), which renders the recap of the note.
`note_head` runs in:
- `read_key`, which the fit of read mode calls in `update` (`fit_model.rs:18`, `:48`) and the
  view calls for each read geometry and window;
- `read_shown`, whose `read-window` memo is gone, so on each draw;
- `write_head`, on each draw of write mode;
- the find preview.

I timed it with an uncommitted test (`/tmp/s0c4/critic_time.rs`). It uses a note of about 18,000 lines (400 copies of the note of every block kind) at a
120 × 50 screen, a recap of 40 list lines, and 300 rounds of each step, in release. The values are
the mean of two runs:

| Step                         | Parent, no recap | Commit, no recap | Parent, recap | Commit, recap |
| ---------------------------- | ---------------- | ---------------- | ------------- | ------------- |
| read: down + draw            | 0.99 ms          | 0.86 ms          | 1.36 ms       | 2.39 ms       |
| read: a frame alone          | 0.68 ms          | 0.77 ms          | 0.73 ms       | 1.36 ms       |
| write: down + draw           | 1.17 ms          | 1.01 ms          | 1.44 ms       | 2.49 ms       |
| write: a typed key + draw    | 1.17 ms          | 1.08 ms          | 1.36 ms       | 1.62 ms       |
| write: a frame alone         | 0.70 ms          | 0.81 ms          | 0.75 ms       | 1.06 ms       |

The claim "a key with its draw unchanged" holds only for a note with no recap. With a recap, the
markdown of the recap renders in `update` and in the view several times for each key. A frame
alone, the frame of an animation, is also 13-16% slower with no recap: the memos of the windows
are gone, so each frame copies and colors three screens of rows again.

Suggested fix: keep the rows of the head, with the recap, as theme-free rows that the model or a
memo of the view holds, keyed by the recap text and the width. Color them in the draw. Let
`read_key` hash the recap text, not its render. A test can count the renders of the head for a
key, as `blocks_made` counts the blocks.

### D24-2: the fallback renders the whole text

`whole` builds `Kept::update_lines(&editor.lines, None, w, None)`, with no limit, in the draw, and
keeps it in the `write-whole` memo. The memo's weight is the bytes of the source. For the 1.2 MB
note, one draw that takes this path renders about 32,000 blocks. Review part 23 measured that
such a model holds about 38 MB, against the 1.2 MB that the memo counts. The path is meant only
for a draw before the first fit. No draw of the dump took it, and
`a_draw_in_write_mode_renders_nothing` asserts that keys do not take it. But no test or bound stops
a future path from reaching it, and if one does, it costs a frame of seconds.

Suggested fix: give the fallback the limit of the window (`Some(0..3 × height)`), as the model's
first fit does (DOC-10). Or show the source lines as plain rows until the fit. Weigh the memo
entry by its rows.

### D24-3: live paths that only the fit order pins

Two mutants survive the full suite:
- N5: the live part of a raw block takes `v.rows - k` rows instead of 1.
- N9: `write_shown` takes `d.live()` with no check that it is the live block of the cursor line
  now.

Both are hidden because the fit always makes the block of the cursor current, and the live block
right, before a draw. Since 6.4.2, the order "`Msg::Live`/`Written`, then the draw" carries the
correctness of the live rows (DOC-7), and no test of the window checks it on its own. A change of
the fit, such as 6.4.5, which moves the geometry into `update`, would not be caught.

Suggested fix: add a unit test of `Kept::live` on a raw block with several lines (one row, and the
words of that line). Add a test that `write_shown` with a document whose live block is of another
line does not show that block: it takes the fallback, or shows plain rows.

### D24-4: another document shows the last kinds of a place (found in the fix review)

b3fef1cc keeps the last chunk of each place, `(lang, every, first, c)`, and paints it on a line
whose chunk is not in the cache. The place names no document. An uncommitted probe
(`/tmp/s0c4/critic_decor.rs`, `another_file_at_the_same_place`) opens `src/a.rs`, a rust file with
a comment on every other line, and lets its kinds come: 870 italic cells. It then opens `src/b.rs`,
a rust file with no comment, and draws with the cache before b's answer: 870 italic cells, the
comments of a.rs painted on b's lines. Drawn with no cache, b has 0 italic cells, and 0 after its
answer.

The same happens on a tab switch between code files, between two notes with a fence of the same
language at the same line, and in a fence after an edit that makes another fence take its place.
A mutant that drops `first` from the place also passes the full suite. The wrong colors last until
the answer comes: one chunk takes about 6 ms, and a jump into a long file parses from its nearest
checkpoint. They stay for good while an ask cannot finish: the chunks after a failed parse are
never put (D25-5).

VIEW-7 lets the view show "the old result" of the current input, not the result of another
document. DOC-6 wants plain text then.

Suggested fix: put the document in the place (its path, or the key of the document of the
model), so that only an edit of the same text takes the last kinds. Add a test that opens a
second code file and finds no kind of the first one before its answer.

### D24-5: the bound of the fallback has no test (found in the fix review)

`around` (b3fef1cc) opens only the rows around the cursor line. The mutant that brings back the
whole render (`kept.update(&src, w, None)`) passes all 2,139 tests.
`the_view_takes_no_live_block_of_another_cursor_line` checks the rows and that the fallback was
taken, not how much it rendered.

Suggested fix: in that test, count the renders of the fallback (a counter, or the weight of the
`write-whole` entry) on a long note, and assert a bound of a few screens.

### D24-6: colors one line off for a frame (found in the fix review)

A key that inserts or deletes a line changes the hash of every chunk from the edited one to the
end of the window. Each such line takes the last kinds of its place in the run: those are the
kinds of the line that was there before. Every line below the edit in the window shows the colors
of its neighbor, for example a comment's italic on a line of code, until the answer comes. A frame
is about 10 ms; a typed `/*` that changes the state of the chunks below takes longer. Before
b3fef1cc the same frame showed those lines plain (D25-3). Off-by-one colors on many lines are no
less visible than plain ones.

Suggested fix: as D25-3 proposed, take the last kinds of a line by the hash of the line, not by
its place. A line that did not change keeps its own kinds; only the edited line takes the kinds of
its place, or shows plain.

## Mutations

Each mutant ran the full suite (`cargo nextest run`, 2,128 tests).

| Mutant                                                               | Failing tests |
| -------------------------------------------------------------------- | ------------- |
| N1 `live_document` never moves the live block                        | 4             |
| N2 the fit sends no `Live` when only the cursor moved                | 4             |
| N3 `Written` drops the live block                                    | 9             |
| N4 `live_at` shows the title line as source                          | 1 (`write_mode_renders_and_reads_only_the_window`) |
| N5 the live part of a raw block has `v.rows - k` rows                | 0 (D24-3)     |
| N6 an empty path is a code file again (the fixed bug)                | 1 (`float::the_rows_of_the_float_have_its_ink`) |
| N7 the float writes the document of the note pane                    | 2             |
| N8 `WriteRows::row` colors in theme 0                                | 1 (`float::the_rows_of_the_float_have_its_ink`) |
| N9 the view takes a live block of another cursor line                | 0 (D24-3)     |
| N10 `live_renders` not counted                                       | 2             |

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D24-1 | b3fef1cc: memo `recap` in `src/core/ui/read.rs`; test `the_recap_is_laid_once_for_its_text_and_width` | a critic with a new context that did not write the fix | accepted | The memo keys the rows by the hash of their input, the recap text and the width (VIEW-6). The rows have no theme, so a theme change colors them again with no new layout. The draw only fills an entry of the cache of the view, which is outside the model (VIEW-1, as every `memo`). `update` fills it too, through `read_key`, as `read_key` did before. My timing test (release, 40-line recap, mean of two runs): read key + draw 2.39 → 1.37 ms, frame alone 1.36 → 0.94 ms, write key + draw 2.49 → 1.61 ms. A key with no width in the memo key fails the new test. The frame with no recap stays about 15% slower than before 6.4.2, as the fix says; that is not fixed. |
| D24-2 | b3fef1cc: `around` opens a screen above the cursor line and two below; the memo is weighed by source and rows | a critic with a new context that did not write the fix | accepted | `Kept::open` is the open of DOC-9: blocks outside the bound are raw, and the state at the start of each block comes from the skim. With the cursor near the end, `row_of_line` clamps it to the last line. A block that starts above the bound and holds the cursor line renders whole, or shows the line alone when it is raw (`Kept::live`). The rows above the bound are raw, one row per line. Until the fit, the screen at the model's scroll can show other lines than the model would. This is the open look of DOC-17, and the fit replaces it in the same step. The bound has no test: see D24-5. |
| D24-3 | b3fef1cc: `the_live_part_of_a_raw_block_is_its_line_alone`, `the_view_takes_no_live_block_of_another_cursor_line` | a critic with a new context that did not write the fix | accepted | N5 now fails 2 tests and N9 fails 1. |
| D24-4 | - | - | - | New in the fix review of b3fef1cc. |
| D24-5 | - | - | - | New in the fix review of b3fef1cc. |
| D24-6 | - | - | - | New in the fix review of b3fef1cc. |
| D24-4 | ffe520fb: the last kinds of a line under language, `every`, document (`Kept::named`, the hash of the path) and the text of the line; test `another_file_shows_no_kinds_of_the_file_before` | a critic with a new context that did not write the fix | accepted | Another file can now show only the old kinds of a line with the same text, and only in a document with the same path hash. The callers of `named` pass the path of the open, find preview and write fallback. A worktree session and the main checkout open different absolute paths, so their documents have different ids. Even with one id, only identical lines share kinds, and only until the answer. A document with no path has id 0, shared by such documents, with the same limit. The test does not depend on the document: mutant F6 (no document in the key) passes the full suite, because the two files share no line. See D25-9 of part 25. |
| D24-5 | ffe520fb: `the_blocks_around_the_cursor_line_render_only_near_it` | a critic with a new context that did not write the fix | accepted | The mutant that brings back `kept.update(&src, w, None)` in `around` now fails this test. |
| D24-6 | ffe520fb: the last kinds keyed by the text of the line, not by its place; test `an_inserted_line_keeps_the_colors_of_each_line_below` | a critic with a new context that did not write the fix | accepted | Mutant F5 (no last kinds) fails this test and one more. A moved line keeps its own kinds until the answer. |

## Checks run

- At 3808d6ef: `cargo clippy --all-targets -- -D warnings` passed with no warning.
  `cargo nextest run` passed: 2,128 tests, 6 skipped, 40 s. `cargo test --doc` passed.
- The screen dump (`tests/critic_dump.rs`, not committed) ran in release at d215e3c0 and at
  3808d6ef: 859 screens with the cursor place, byte-equal with the minute masked. The
  `write-whole` fallback was taken 0 times.
- The timing test (`tests/critic_time.rs`, not committed) ran twice at each commit; the table is
  in D24-1.
- 10 mutants with the full suite; the table is above. The worktree was restored after each one.
- Fix review at b3fef1cc:
  - `cargo clippy --all-targets -- -D warnings` passed with no warning.
  - `cargo nextest run` passed: 2,139 tests, 6 skipped. `cargo test --doc` passed.
  - The timing test ran three times; the numbers are in the row of D24-1.
  - Two decoration probes (`tests/critic_decor.rs`, not committed): D24-4, and a line typed
    above a fence. The fence keeps its colors: its chunk keys hold no line number.
  - Five mutants with the full suite:
    - N5 again: fails 2 tests;
    - N9 again: fails 1 test;
    - the recap memo key with no width: fails 1 test;
    - the unbounded fallback: fails 0 tests (D24-5);
    - the place of the last kinds with no first line: fails 0 tests (D24-4).
