---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 10 (plan 6.1 e, part e1): d9f0c3c2; fixes 75e6e366, de762227, 9dccf4b9, 672e63db, 43ac1752, 27b67a9f, 703f0a6b, a7ac3013, 27d8efdf, 84ad4e1c, 6b1c25dd"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 10 of the move to The Elm Architecture

The review covers d9f0c3c2. With it, `Kept` renders each block in live mode with no source line
and keeps the start of each row, and `Geometry.starts` carries those starts after the head rows.
The rows do not change. With `raw_line = None`, `starts::add` only reads `r.out`. Its one write
(`r.out.extend(raw_rows(..))`) needs `cursor`, and `cursor` is `raw_line == Some(i)`, which is
false. `table_at` gets the same `None` in both modes. Titles, skipped blanks, tags-only lines,
fences and front matter go through `Renderer::line` as before. A block never splits a fence or the
front matter (`blocks`), and a logical line never crosses a blank line. So the starts of a block
are local, and the offset by `b.src.len()` in `Kept::starts` is right. Mutations that change rows
in live mode, or that break the offset, fail the property tests. But a mutation that shows tags-only
lines as source passes all 1,647 tests, and so does a mutation that drops the head offset in
`Geometry`. For a typical note the cost of live mode is small (+3 to +5 %). For one long quote it
is about 18 times the cost of read mode, because the far search of `align` is quadratic.

## Scope

Reviewed: `git show d9f0c3c2` against its parent. Also read: `starts.rs`, `split.rs`, `mod.rs`,
`blocks.rs::join`, `table.rs::table_at`, `align.rs`, `code.rs::render`, `fit.rs::fit_document`,
`write.rs::write_shown`, and the design of (e) in the plan. Measured: the render of a 300 KB note
and an edit, in debug and release, with live mode on and off.

Not reviewed: the use of the starts in write mode (e2, not written yet).

## Findings

| ID    | Severity | Location                                                     | Finding                                                                                                                                                          | Requirement      | Outcome |
| ----- | -------- | ------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------- |
| D10-1 | medium   | `src/text/markdown/kept.rs:77`, `src/text/align.rs:20`        | Live mode makes the read render of a long quote block about 18 times slower (release: 17 ms to 317 ms for 300 KB; debug: 0.17 s to 14 s), for the open and for each edit of that block. | BUDGET-1, DOC-7  | fixed   |
| D10-2 | low      | `src/text/markdown/kept_tests.rs:59`, `src/text/markdown/split_tests.rs:11` | No generator makes a tags-only line, the one kind of line where live mode can add rows: a mutation that shows tags-only lines as source passes all tests. | DOC-2, NOTE-31   | fixed   |
| D10-3 | low      | `src/core/editor/geometry.rs:46`                              | No test checks `Geometry.starts`: a mutation that drops the `None` of the head rows passes all tests.                                                             | NOTE-31          | fixed   |
| D10-4 | low      | `src/core/ui/read_plan.rs:110`                                | The fallback geometry has an empty `starts`, not one `None` for each row, so `starts.len() == text.len()` holds only for the model's geometry.                     | -                | fixed   |
| D10-5 | low      | `src/text/markdown/starts.rs:33`                              | A word with no space that wraps over many rows makes `row_starts` quadratic: each row walks back to the start of the word (300 KB of base64 in a paragraph: 4.7 ms in read mode, 289 ms with the starts, release). Found in the third fix review. | BUDGET-1         | fixed   |
| D10-6 | medium   | `src/text/align.rs:21`, `src/text/align.rs:73`, `src/text/markdown/starts.rs:32` | In a quote or a list item, a char after more than 12 chars of markup at the end of a source line (a link that closes there) makes the far look jump to a later copy of its four chars: every later row of the logical line gets a wrong start, and `to_source` scans the unmapped rest for each row, O(rows × chars). Found in the fifth fix review; the same at d9f0c3c2. | NOTE-31, NOTE-28, BUDGET-1 | fixed   |
| D10-7 | low      | `src/text/markdown/starts.rs:24`, `src/core/app/cursor_map.rs:34`, `src/core/app/cursor_map.rs:48` | The view joins the rows with their decoration (the bar of a quote, the hang of an item), and since 27b67a9f the source joins its lines without their markup. Where a link closes at a row break, the far look of the char before the break takes a word with the decoration in it, which the source does not have, and the next row gets the start of a later word. An item row that 43ac1752 started right now starts wrong. Found in the seventh fix review (the low residual of the sixth). | NOTE-31, NOTE-28 | fixed   |
| D10-8 | low      | `src/text/align.rs:141`, `src/core/app/cursor_map_tests.rs:91` | No test pins the first row of a quote at its `>`: a skip of the mark on the first line too (R6) makes every first row of a quote start after `> ` and passes all tests. A continuation line ` > x` (a space before the mark, R11) and `>> x` (R12) are not tested either. Found in the seventh fix review. | NOTE-31, NOTE-28 | fixed   |
| D10-9 | low      | `src/text/markdown/starts.rs:33`, `src/text/align.rs:120`     | A code line wraps hard, in a word and with no hang, but `row_starts` joins its rows with a space and walks back to the start of the word: most code rows after the first start before their own char, some one char after it. Found in the ninth fix review; the same at 703f0a6b and d9f0c3c2. | NOTE-31          | fixed   |
| D10-10 | low     | `src/core/app/cursor_map.rs:34`, `src/core/app/cursor_map.rs:56` | The cursor maps align the rows of code as text and do not count on them: the read cursor on the leading spaces of a code row lands one or two chars off, and the write cursor on the leading spaces of an indented code line lands on the panel indent. Only the read → write map of code has a test through the app. Split from D10-9 in its third fix review; the same at 1e903867, before d9f0c3c2. | NOTE-28          | skipped |

### D10-6: a link at the end of a quote line loses the map

Evidence: `joined` joins the source lines of a quote with their `> ` (and of a list item with
their indent), but the shown text joins the rows with one space. With
`> See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).` and
`> The note in write mode is a file. More words here and there to wrap.` and
`> As said (TERM-24). The end.`, the `)` after the URL has no `)` in the 12 chars of the near look;
its word `). T` is not at `)). > The`, and the far look finds it at `(TERM-24). The`. From there
on `j` is past every shown char. At width 30 the rows `). The note…`, `a file. More…`,
`there to wrap…` and `(TERM-24)…` start at `(2, 10)`, `(2, 25)`, `(2, 29)` and `(2, 29)`; the
same with `- ` and an indent of two. The same text as a paragraph maps right (`)). The` has the
word). The cursor map of read mode goes to the same wrong places (NOTE-28). With a long quote it is
also slow: each row after the jump has no mapped char, and `to_source` scans to the end of the map
for each row. The same lines with 4,000 quote lines between them: read 6.5 ms, live 128 ms (1,000
lines: 1.5 ms and 9.9 ms); a quote of 3,755 lines of `docs/` 10.3 ms and 178 ms (release), 156 ms
and 5.2 s (debug). `align` gives the same map as at d9f0c3c2, so this is not caused by the fixes;
d9f0c3c2 brings it into read mode through `Kept`, and e2 will read the wrong starts.

Suggested fix: join the source lines of a logical line without their continuation markup (the
`> ` of a quote line, the indent of a list item), with the offset of each line kept for `split`,
so that the joined source reads as the shown text across a line join. Make `to_source` in
`row_starts` linear as well, for example with the next mapped place of each shown char computed
once from the end of the map. Add a test that in the quote and the list item above each row
starts on the line of its first word, and a test that the long quote with such a link renders its
starts near the read time.

### D10-7: the decoration of a row in the far look

Evidence: with `- See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).`, `  x`
and `  *it* see spec there file and more words here to wrap.` at width 31, the view joins
`… redo).` and `  x it see …` to `).   x it`, with the hang, and the source has `)). x *it*`. The
`)` has no `)` in the near look, and its far word `).  ` is not in the source. The row
`x it see spec there file and` starts at `see` (2, 7), not at `x` (1, 2), and the read cursor puts
`x`, `i` and `t` on the `s` of `see`. At 43ac1752 the item was right, because the indent of the
source was the hang. The same quote is wrong at both, and the same paragraph is right at both. In
the 500 random notes of the differential, 7 rows that 43ac1752 started right now start wrong, and
61 rows that it started wrong now start right. 43ac1752 got the 7 rows right only by luck: an
indent that was the hang, or the `> ` of the next line, which matched the `>` of a shown `=>` at
the end of a line.

Suggested fix: join the shown rows after the first without their decoration (the leading `│` and
spaces), with the count left out of each row, as `joined_source` does for the source. Use it in
`row_starts` and in both cursor maps. A prototype in `row_starts` alone starts the row of the item
and of the quote at `x` (1, 2). Against 703f0a6b, it fixes 44 rows of the notes and breaks 5, and
the times stay the same. Add a test that in the item and in the quote above the row `x it see …`
starts at `x`, and that the read cursor maps each of its letters to the same letter.

### D10-8: no test pins the start of the first row of a quote

Evidence: the mutations of 703f0a6b in the table of the fix review. With R6, the probe quotes start
their first row at (0, 2), after `> `. In write mode that row shows its source from `See`, with no
mark. `a_quote_continuation_maps_past_its_mark` checks the first line only through `(0, 2)`, which
R6 maps the same way. R11 leaves the `>` on a continuation line ` > x`, and R12 leaves one `>` on
`>> x`. Both are lines that `blocks::join` takes as quote lines, and no test has one.

Suggested fix: assert that the first row of the quote of `a_link_at_the_end_of_a_quote_line_keeps_the_starts`
starts at (0, 0), and add to `a_quote_continuation_maps_past_its_mark` the lines ` > five` and
`>> six`, with their words mapped both ways.

### D10-9: a code row starts before its own char

Evidence: `code_line` cuts `"  " + raw` at the width (`hard_wrap_styled`), in a word and with no
hang, so each row after the first starts at the char after the row before. `row_starts` takes the
rows as prose: it joins them with a space and walks back to the start of the word. In
`docs/book/12-tickets-and-cancellations.md` at width 60 the code row `its for` starts at (33, 56),
at `waits`, two chars before its own. The line of 18 `x` and `   │ y` at width 20: the row `   │ y`
starts at (1, 19), not (1, 18), because the join space takes the first space; the read cursor on
that space gives (1, 19) too. Of the code rows after the first row of their line, at widths 30, 60
and 100, 83 of 106 in `docs/` and 1,392 of 1,821 in 500 random notes do not start at their own
char (1,215 before it, 260 after it). The starts are the same at 703f0a6b, and the walk back is the
one of d9f0c3c2 (D10-5). In write mode, e2 would show such a row with the end of the row before,
or without its first char.

Suggested fix: when `prose` is false, start each row after the first at the chars of the rows
before, less the indent of 2 of the first row, with no align and no walk back; in the cursor maps,
join code rows with no space. Test the starts and both cursor maps of a code line that wraps in a
word, and of the line above, whose second row starts at (1, 18).

### D10-10: the cursor maps align the rows of code

Evidence: the fix reviews of D10-9 (84ad4e1c, 6b1c25dd). In the line of 18 `x` and `   │ y` in a
fence at width 20, the read cursor on the three spaces of the second row gives (1, 19), (1, 20) and
(1, 21), not (1, 18), (1, 19) and (1, 20). In `    let x = 1;` of an `rs` fence, the read cursor
on the four spaces gives (1, 2), (1, 3), (1, 4) and (1, 4), and the write cursor on them lands on
the panel indent, (1, 0) to (1, 3). Over the differential of 84ad4e1c, in fences 37,686 of 820,834
read places and 44,201 of 820,576 write places land on another char, all spaces and tabs. A probe at
1e903867, before d9f0c3c2, gives the same places, so the defect is older than this part. Of the
marks of code on their way through the app, `the_cursor_on_a_bar_of_code_keeps_it_in_write_mode`
catches C7 and C8. C6 (`Geometry.code` without the `false` of the head rows), C9 (`cursor_to_read`),
C10 and C11 (`fit::place_of`, `fit::put_back`), C12 (`say_in_read`), C13 (`ReadRows.code`) and C14
(the say arrow) survive the whole suite.

Suggested fix: in (e2), map a place on a code row by the start that the render gives the row, with
no alignment (see the new suggested fix of D10-9). Add tests that each char of the two lines above
maps to itself both ways, in a fence and in a code file. Through the app, test the write → read map
on the `│` of the wrapped code row (kills C9), the read cursor on that `│` after a resize (C10, C11),
and in `the_geometry_has_the_start_of_each_row` the marks of the head and of the body (C6). C12 to
C14 change only the column of a say mark, or its row at a row break; a test for them is not needed.

### D10-1: a long quote costs 18 times more

Evidence: a note of 300 KB made of one quote, with `> ` on each of 3,755 lines. `join` makes it
one logical line, and its 3,755 rows each start with `│ `. In `row_starts` → `align`, the `│`
matches no char near it. So the `far` closure scans `source[j..].windows(4)` to the end of the
logical line, once for each row: O(rows × chars). Measured with `Kept::update` at width 80:

| Note (300 KB)                 | Build   | Read mode (before) | Live mode (d9f0c3c2) | Whole `render_live` |
| ----------------------------- | ------- | ------------------ | -------------------- | ------------------- |
| Mixed (14,239 rows), open     | debug   | 2.26 s             | 2.37 s               | 1.03 s              |
| Mixed, edit of one paragraph  | debug   | 5.3 ms             | 5.3 ms               | -                   |
| Mixed, open                   | release | 284 ms             | 292 ms               | 131 ms              |
| Mixed, edit of one paragraph  | release | 0.77 ms            | 0.79 ms              | -                   |
| One quote, open               | release | 17 ms              | 317 ms               | 314 ms              |
| One quote, edit               | release | 17 ms              | 315 ms               | -                   |
| One quote, open or edit       | debug   | 0.17 s             | 14 s                 | 13.9 s              |

Write mode already pays this cost today, in the whole `render_live`. e1 adds it to read mode.
Once e2 splices the block of the cursor line, each move to a line of such a block will pay it too.

Suggested fix: limit the far search in `align` to a window, for example a few times the row width
past `j`, or take the known decoration (`│ `, the bullet, the hang) off the front of each shown row
before the alignment. Either one makes `row_starts` linear. Add a test that the starts of a long
quote take linear time, for example that doubling the quote at most about doubles the time.

### D10-2: no tags-only line in the generators

Evidence: this mutation of `starts.rs:8` passes all 1,647 tests:
`if r.out.len() == from && (cursor || (!src[first].0.trim().is_empty() && only_tags(src[first].0.trim())))`.
The mutation shows each tags-only line as source in live mode. The generators of
`live_rows_without_a_source_line_are_the_read_rows` and `the_kept_blocks_follow_each_edit` have no
such line. The first test catches the wider mutation that shows every empty-rendering line as
source, but only through the skipped title and the skipped blanks. Also, the generator of
`kept_tests.rs` has no `|---|` row, so it never makes a table. The starts of a table inside a block
are never compared with the starts of the whole document.

Suggested fix: add `"#tag #other"` to both generators, and `"|---|"` (with `"| a |"`) to the
generator of `kept_tests.rs`.

### D10-3: `Geometry.starts` has no test

Evidence: the mutation `let starts = kept.starts().into_iter().collect();` (no head `None`s) passes
all tests. The starts are not used yet, so nothing sees the rows shift by the height of the head.

Suggested fix: in `geometry_tests.rs`, check that `starts.len() == text.len()`, that the head rows
have `None`, and that `starts[head..]` is the `render_live(.., None).starts` of the body. Do this
in e1, before e2 starts to read the field.

### D10-4: the fallback has no entry for each row

Evidence: `read_geometry` builds `Geometry { .., starts: Vec::new() }`. The doc comment says those
rows "have none", but every other field of `Geometry` has one entry for each row, or for each source
line. If e2 indexes `starts[row]`, it panics on the fallback. If it uses `get`, it gets `None`, as
the comment says.

Suggested fix: `starts: vec![None; shown.text.len()]`, so that the length holds for every
geometry. Otherwise, say in the doc comment that the vector can be empty, and use `get` in e2.

### D10-5: a long word walks back once for each row

Evidence: in `row_starts`, each row after the first walks back from its char to the space before
it (`while j > prev && !source[j - 1].is_whitespace()`). A word with no space, such as pasted
base64 or a minified line, wraps over many rows, and each of them walks back to the start of the
word: O(rows × chars). With the align of 9dccf4b9 and of d9f0c3c2 alike, `Kept::update` at width
80 of one paragraph that is one word: 30 KB 0.47 ms with no starts, 3.4 ms with them (debug 7.2 ms
and 48 ms); 300 KB 4.7 ms and 289 ms. All the rows of the word get the same start, `(line, 0)`.

Suggested fix: walk back at most the width of a row. A word that starts more than a row before
is broken by the wrap, and the row starts at its own char: O(rows × width), linear in the source.
Add a test that a paragraph of one word of 100 KB renders its starts in linear time.

## Fix review

The fixes are 75e6e366 and, for D10-1, de762227 (second round), 9dccf4b9 (third round) and 672e63db
(fourth round, also D10-5) and 43ac1752 (fifth round, also D10-5); for D10-6, 27b67a9f and
703f0a6b (second round); for D10-7 and D10-8, a7ac3013 and 27d8efdf (second round); for D10-7 and D10-9, 84ad4e1c
(third round of D10-7); for D10-9, 6b1c25dd (second round). The critic reviewed each in a copy of HEAD (`git archive`), with probes and mutations in that copy only.

| ID    | Fix                                                                                   | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                            | Verdict  |
| ----- | ------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- |
| D10-1 | `align` looks no further than `FAR` = 1,000 chars; test `a_long_quote_renders_its_starts_in_linear_time` | The cost is fixed: a quote of 254 KB (3,755 lines) renders live in 0.29 s in debug, 10.3 s with no window; a quote of tables 0.12 s (1.9 s). The test takes 0.6 s and fails at 8.8 s with no window (mutation caught). Ordinary text keeps its maps: over the 179 documents of `docs/`, the starts at widths 30, 60 and 100 (130,956 rows) and the cursor maps at width 60 (187,688 places) are the same as with no window. But a link whose markup is longer than about 980 chars now loses the way, and it did not before: with `See [the spec](https://example.com/<url>) for more words here.`, a URL of 950 chars maps right; a URL of 980 chars or more maps the read cursor on `words` into the URL (`om/pa`), and `source_to_shown` gives char 32 in place of 22 (NOTE-28). In the starts at width 30, with a URL of 1,100 chars or more, each row after the link starts at `spec](ht`: several rows get the same start, which e2 will read. A signed URL or a data URI of that length is not rare in notes. | rejected |
| D10-2 | `#tag #other` in both generators, `\|---\|` in the generator of `kept_tests.rs`     | M5 (non-blank tags-only lines shown as source in live mode) now fails `live_rows_without_a_source_line_are_the_read_rows` and `the_kept_blocks_follow_each_edit`.                                                                                                                                                                                                                                                                  | accepted |
| D10-3 | Test `the_geometry_has_the_start_of_each_row`                                         | M6 (`Geometry` drops the head `None`s) fails it; it checks the length, the `None`s of the head, and the starts of the body against `render_live(.., None)`.                                                                                                                                                                                                                                                                         | accepted |
| D10-4 | `starts: vec![None; shown.text.len()]` in `read_geometry`                              | The fallback has one entry for each row; the doc comment of `Geometry.starts` says so.                                                                                                                                                                                                                                                                                                                                              | accepted |
| D10-1 | de762227: at its first far look, `align` makes a `HashMap<&[char], Vec<usize>>` of the places of each 4 chars of the source, and takes the first place at or after `j` with `partition_point`; test `a_char_past_a_long_url_maps_to_its_place` (URL of 3,000 chars) | The answer is right. Against the unlimited scan of d9f0c3c2: 400,000 random pairs of shown text and source (70,461 with a far jump) give the same map; over 588 texts (the 179 documents of `docs/`, 400 random notes with quotes, lists, tables, tags and links with URLs up to 3,000 chars, and the link probe with URLs of 900 to 5,000 chars) the starts of `render_live` and `Kept` at widths 30, 60 and 100 (205,218 rows) and both cursor maps at widths 40 and 80 (12.3 million places) are byte-identical; and with `align` asserting equality with the old scan, the whole suite passes. The long URL maps right in both the cursor map and the row starts. The quote is linear: 187 ms to 24 ms in release, 8.5 s to 0.30 s in debug. But the index costs more than the scans it replaces on ordinary text, because it is built for each logical line with any far look: every list item (the bullet), every quote row (the bar), every paragraph with a link of more than 12 chars of markup. Over `docs/`, 20 % of the logical lines (38 % of the chars) build an index. `Kept::update` of a 300 KB note at width 80, release (debug), read mode at 1e903867 / live at d9f0c3c2 / live at de762227: mixed `docs/` text 31 / 35 / 48 ms (213 / 253 / 367 ms); paragraphs with a link and list items 20 / 24 / 58 ms (169 / 231 / 546 ms); 100 links with URLs of 3,000 chars 1.0 / 1.6 / 12.6 ms; one paragraph with a link 5.4 / 6.9 / 19.3 µs; one list item 4.0 / 5.0 / 10.5 µs. Live mode now costs 50 % to 200 % more than read mode on typical text, not 10 % to 25 %. A paragraph with a pasted image as a data URI of 300 KB of base64: 0.7 / 1.1 / 75 ms (12 / 24 / 423 ms), on the open and on each edit of that paragraph, past the 8 ms of BUDGET-1 where the code before met it. Memory: the index of a line of 300,000 chars with distinct 4-grams (base64-like) is about 40 MB and 250,000 allocations, for 93 ms; prose of 228,000 chars about 2.5 MB. Mutations of the new code: `found.first()` (M2) and `found.last()` (M3) in place of the first place at or after `j` survive the whole suite (the differential catches both at once); the index of 3-char windows, a window of 1,000 chars, and the old scan are caught. | rejected |
| D10-1 | 9dccf4b9: `Far` scans as before and counts the chars that the scans of one call read (`read`); once `read > 2 * source.len()`, it builds the index of de762227 and answers from it; `first_at_or_after` with the unit test `the_index_gives_the_first_place_at_or_after` | The answer is right. Against the unlimited scan of d9f0c3c2: 400,000 random pairs (331,847 of them build the index) give the same map; over 623 texts (the 179 documents of `docs/`, 400 random notes with quotes, lists, tables, tags and links with URLs up to 3,000 chars, the link probe with URLs of 900 to 5,000 chars, a quote of 3,000 lines, 2,000 list items with links), with `align` asserting equality with the old scan, the starts of `render_live` and `Kept` at widths 30, 60 and 100 (192,803 rows) and both cursor maps at widths 40 and 80 (3.7 million places; 1.1 million of the 3.9 million calls build the index) are the same. The count of `read` is right as a count of the chars read: a scan that finds the word at `k` reads the windows `0..=k`, so `k + 4` chars; one that does not reads the rest. With it, the scans of a call read at most about three times the source. `Kept::update` of 300 KB at width 80, release (debug), read mode / d9f0c3c2 / de762227 / 9dccf4b9: mixed `docs/` text 28.9 / 32.9 / 44.4 / 32.9 ms (207 / 247 / 354 / 246 ms); paragraphs with a link and list items 14.3 / 19.1 / 51.2 / 19.2 ms (150 / 213 / 533 / 212 ms); 100 links with random URLs of 3,000 chars 1.13 / 1.42 / 1.42 / 1.43 ms; one paragraph with a link 3.1 / 3.9 / 13.1 / 4.0 µs (34 / 46 / 139 / 46 µs); one list item 2.3 / 2.8 / 5.2 / 2.9 µs (23 / 32 / 59 / 32 µs); the data URI of 300 KB in a paragraph 0.81 / 1.15 / 69 / 1.16 ms (13.7 / 24.5 / 442 / 24.4 ms); the long quote 12.0 / 312 / 32.9 / 33.5 ms (133 / 14,000 / 420 / 434 ms). The regression of de762227 is gone for all of these. But the same data URI in a quote line (`> A pasted image ![shot](data:image/png;base64,<300 KB>) and` 40 words) costs 0.75 / 1.2 / 77 / 69 ms (12 / 32 / 425 / 441 ms): the index is built again, past the 8 ms of BUDGET-1 where d9f0c3c2 met it. The bar of the first row misses and reads the source (n); the far look past the URL finds its word at the end of the URL and reads n too; the bar of the next row builds the index. The same comes with the URL on the middle line of a quote of three lines (1.8 ms to 66 ms), and only a count of misses does not help there: each bar before the URL misses across it. The cause is the threshold: the index of 300 KB with distinct 4-grams costs about 220 ns for each char, a scan about 0.6 ns, so twice the source in scans buys far less than the index costs. Mutations: `first_at_or_after` returning the first or the last place is caught (the unit test); but the same two at the call (`index.get(word).and_then(\|p\| p.first().copied())`, and `last`) survive the whole suite, and the differential catches both (60,000 of 100,000 pairs differ); the threshold `0 *` (the index at the second far look, the cost of de762227) survives; never building the index is caught (the quote test). The blank line where `FAR` was is gone, and the comment of the quote test names no window. | rejected |
| D10-1 | 672e63db: the index only once the scans of a call have read `16 * source.len()`; tests `a_quote_with_a_long_url_renders_its_starts_near_the_read_time` (live below 5 × read + 50 ms) and the property test `the_far_look_answers_as_a_scan` (against a scan written in the test) | The answer is right. With `align` comparing itself to the scan of d9f0c3c2 on every call: 400,000 random pairs (decorations that miss, repeated 4-grams; 132,025 build the index) give the same map; the starts of `render_live` and `Kept` over 879 texts (the 179 documents of `docs/`, 400 random notes with quotes, lists, tables, tags, links with URLs up to 3,000 chars, 300 random notes with long words and data URIs) at widths 30, 60 and 100 (103,404 calls, 520 build the index), and both cursor maps at widths 40 and 80 (9.3 million places, 308,808 calls build the index), are the same. `Kept::update` of 300 KB at width 80, release (debug), read / d9f0c3c2 / 672e63db: mixed `docs/` text 28.0 / 34.5 / 35.3 ms (live 264 / 267 ms); paragraphs and list items 14.8 / 21.5 / 22.3 ms (146 / 231 / 231 ms); 100 links of 3,000 chars 1.16 / 1.73 / 1.78 ms; one paragraph with a link 4.3 / 6.0 / 6.2 µs; one list item 3.7 / 5.3 / 5.5 µs; data URI in a paragraph 0.84 / 1.24 / 1.25 ms (14.7 / 25.6 / 27.4 ms); the data URI in a quote line 0.95 / 1.42 / 1.44 ms (13.8 / 33.1 / 33.1 ms); the URL in the middle of a quote 0.86 / 1.70 / 1.70 ms (12.7 / 48.2 / 47.7 ms); the long quote 12.6 / 320 / 36.7 ms (143 / - / 544 ms). The case of the third round is fixed. But a word of 300 KB of base64 in a quote line (`> <base64>`) costs 5.4 / 612 / 90 ms (67 / - / 705 ms): 17 times read mode, past the 8 ms of BUDGET-1 where read mode meets it, on the open and on each edit of that block. Each of its 3,750 rows starts with the bar, the bar misses and reads the whole source, and after 16 bars the index of 300 KB of distinct 4-grams is built (about 70 ms). It is the case of D10-1, a long quote block, with a long word in place of many lines. Mutations, each against the whole suite: `places.first()` and `places.last()` at the call are caught (`the_far_look_answers_as_a_scan`); the threshold `0 *` and `2 *` (the cost of the third round) are caught (`a_quote_with_a_long_url_renders_its_starts_near_the_read_time`). | rejected |
| D10-1 | 43ac1752: `Far` keeps `absent`, a char and the place from which the source does not have it, recorded after a scan that misses when the rest of the source from `j` has no first char of the word; a later far look for a word with that first char at or after the place answers `None` with no scan; the quote test has a second case (`> ` and a word of 300 KB of base64) and the limit 4 × read + 20 ms | The answer is right. The rule holds: the rest of the source from a later place is a part of the rest from `j`, so a char that the one does not have, the other does not have, and no word starts with it there; the index gives the same `None`. `j` only grows in one call of `align`, so the place check always holds (Q3 and Q5 survive as equivalent mutations; a `Vec<char>` would do), and a char is recorded at most once: with an assertion of no repeated char in `absent`, all the probes pass, and the largest `absent` has 85 chars (a long `docs/` text; 16 in the random pairs). Each lookup scans `absent`, at most the number of distinct shown chars. Differential with `align` comparing itself to the scan of d9f0c3c2 on every call (whole suite: only the two timing tests fail, from the cost of the scan): 400,000 random pairs (shown chars that the source has only in its first half, decorations, inserted runs, sources up to 4,000 chars; 381,167 with a char that the source does not have) give the same map; over 886 texts (the 179 documents of `docs/`, 400 random notes with quotes, lists, tables, tags, code spans, links with URLs up to 3,000 chars, 300 random notes with long words, data URIs and bold base64, the link probes with URLs of 900 to 5,000 chars) the starts of `render_live` and `Kept` at widths 30, 60 and 100 (6.5 million rows) differ from d9f0c3c2 only in rows where d9f0c3c2 gave the start of the row before (2,082 of 261,912 in `docs/`), and both cursor maps at widths 40 and 80 (6.2 million places, the 317 texts of at most 30 KB) are the same. Release, `render_text` with no cache, read / d9f0c3c2 / 43ac1752 (`Kept::update`): the base64 word in a quote 6.0 / 764 / 7.9 ms; the data URI in a quote line 0.87 / 1.27 / 1.38 ms; the URL in the middle of a quote 0.90 / 2.12 / 1.70 ms; the data URI in a paragraph 0.85 / 1.11 / 1.24 ms; 100 links of 3,000 chars 2.1 / 2.8 / 2.9 ms; mixed `docs/` text 27.5 / 33.9 / 34.5 ms; one paragraph with a link 11.4 / 15.1 / 15.0 µs; one list item 11.4 / 15.2 / 15.2 µs. Debug, read / 43ac1752: 91 / 204 ms, 22 / 73 ms, 24 / 100 ms, 24 / 48 ms, 48 / 83 ms, 364 / 431 ms, 136 / 188 µs, 133 / 196 µs. No index is built for any of these. Mutations: no lookup (Q1) and no record (Q2) are caught by the quote test, a record of each miss (Q4) by `the_far_look_answers_as_a_scan`. A quote of 3,755 lines of `docs/` still costs 178 ms against 10.3 ms, but from another cause, the same at d9f0c3c2 (D10-6). | accepted |
| D10-5 | 43ac1752: the walk back goes to the row before, as at d9f0c3c2, and is kept only when it ends at a word start after the row before; test `a_row_after_a_link_starts_at_its_markup` | Linear: each row walks back at most to the start of the row before, and a walk that is not kept leaves the row at its own char, so a char is read by at most about two walks. The base64 word of 300 KB in a paragraph: read 5.1 ms, d9f0c3c2 448 ms, 43ac1752 7.0 ms (debug: 129 ms and 191 ms). The starts are those of d9f0c3c2 in every row but the rows where d9f0c3c2 gave the start of the row before (see the D10-1 row above): no row goes into a hidden URL, and the row `.` after `[zendo](../../zendo/zendo.md)` starts at `[`. Mutations: the floor of 672e63db (Q6) is caught by `a_row_after_a_link_starts_at_its_markup`; no acceptance check (Q7) and the acceptance of a walk that ends at the row before (Q8) by `a_long_word_renders_its_starts_in_linear_time`. | accepted |
| D10-5 | 672e63db: in `row_starts`, a row walks back at most its own length (`floor = prev.max(j - shown[k].chars().count())`), and keeps the walk only when it ends at a word start after the row before, else the row starts at its own char; test `a_long_word_renders_its_starts_in_linear_time` | The time is fixed: one word of 300 KB of base64 in a paragraph, release (debug), read / d9f0c3c2 / 672e63db: 5.2 / 303 / 7.5 ms (75 / - / 110 ms); between two words 4.7 / 301 / 7.0 ms; in a list item 5.3 / 313 / 8.3 ms; in bold 5.8 / 302 / 8.1 ms; 300 KB of base64 in lines of 76 chars 4.3 / 9.7 / 10.3 ms. Each row of a long word now starts at its own char (`intro AAAA...` at width 20: 6, 26, 46, 66 in place of 6, 6, 6, 6), also for a word that starts right at the start of the row before (`AAAA...`: 0, 20, 40, 60), and for a wrapped code span (`the_openai_api_names_a_codex` / `_session`). Markup before a word at a row start still starts the row at the markup (`**bold**`, `[link](...)`, `` `code` ``, `[[wiki]]`, `***x***`, `~~x~~`). The cursor of write mode lands on its char in a line of 1,500 chars of base64 in a paragraph, a quote and a bold list item, on the row and four rows down; it did with d9f0c3c2 too, as the cursor line wraps its own source. But the floor changes the starts of ordinary text. A row shorter than the markup before it no longer walks back to the word: with `aaaa bbbb cccc dddd eeee ffff, see [zendo](../../zendo/zendo.md).` at width 40, the row `.` started at `[zendo](` (35) and now starts in the URL, at `../../zendo` (43), because `align` maps the `.` to the first `.` of the URL. Over `docs/` (114,468 rows at widths 30, 60 and 100), 2,082 rows change where d9f0c3c2 gave the start of the row before (the long words), and 47 other rows: 39 better (a wrapped code span, or punctuation after a code span or a link, now starts at its own char), 8 into a hidden link URL (`docs/architecture/decisions/0003-state-in-the-repository.md` at width 60 is one). In 400 random notes with no long word, 76 rows change, 68 of them into a hidden URL. In write mode, such a row and the row before show a link cut in its URL. Mutations against the whole suite: no acceptance check, the old walk, and the acceptance of a walk that ends at `prev` are caught (`a_long_word_renders_its_starts_in_linear_time`); half the floor survives; no floor (`let floor = prev;`) survives, and is no slower (see the new suggested fix of D10-5). | rejected |
| D10-6 | 27b67a9f: `joined_source` joins the lines of a logical line without the leading whitespace and `>` chars of each line after the first and returns the count left out; `row_starts` and both cursor maps add it back; `row_starts` takes `to_source_each`; tests `a_link_at_the_end_of_a_quote_line_keeps_the_starts`, the probe ×1,000 in `a_long_quote_with_links_renders_its_starts_near_the_read_time`, `to_source_each_is_to_source` | The probes are fixed: at width 30 the rows `). The note…`, `a file.…`, `there to wrap…`, `(TERM-24)…` of the quote and of the item start at (0, 26), (1, 28), (1, 56), (2, 10), and the read cursor puts no letter on another char (65 at 43ac1752, for each). Release, read / live at 43ac1752 / live at 27b67a9f: a quote of 3,755 lines of `docs/` (262 KB) 14 / 225 / 29 ms; the probe ×1,000 6.3 / 30 / 10.9 ms; mixed `docs/` 31 / 36 / 37 ms; 3,000 items with links 14 / 20.7 / 21.3 ms; one paragraph or item 5 to 7 µs, unchanged. Differential against 43ac1752 over the 179 documents of `docs/` and 500 random notes (quotes, nested quotes, `>` with no space, indented continuation lines of quotes, items and paragraphs, words `>=` and `>x`, code spans at a line start, links with long URLs): starts at widths 30, 60, 100 (174,412 rows), both cursor maps at widths 40 and 80 (7.3 million places). In `docs/` 579 rows change: 10 rows in a wrapped code span of an item now start at their own char (right; they had the start of the word); 569 rows that start at the first word of a continuation line now start after its indent (`  network is…` at (36, 2), not (36, 0)), while the first row of a logical line keeps column 0; at 43ac1752 both forms occur, so e2 must choose one. The cursor maps of `docs/` change only as the commit says: 377 shown chars of a hang map to the first char after the indent, 278 source chars of an indent to the first shown char after it. But the skip leaves out more than `blocks::join` does. `join` takes `t.trim_start_matches('>').trim()` (leading `>`s, then spaces); `joined_source` takes every whitespace char and `>` from the start. In a nested quote (`> > x`) the view keeps `> x` and the source has `x`; on a continuation line that starts with a `>` word, the view keeps `>= 5 MB` and the source has `= 5 MB`. The shown `>` then matches a later `>` (`->`, `=>`, `>x`), and the far look jumps. `> Did we agree on it?` / `> > Yes -> we ship it on Friday, and the rest of the words wrap on here.` / `> > More words.` at width 30: the row `we ship it on Friday, and` starts at `ship` (1, 14), not at `we` (1, 11), and the read cursor on `Yes`, `we` lands on `e` and `h`; both right at 43ac1752. In a random note, the row `code > (spec). bold > file` starts at the `file` of the next line (2, 4), not at `` `code` `` (1, 20), and 21 letters of the read cursor land on other chars. `> >= 5 MB is…` starts its row at `= 5`, in the word. Over the 500 notes, 390 row starts change only from this (with the skip of `join` they are those of 43ac1752), and the read cursor puts 6,680 letters on another char (3,253 at 43ac1752, 613 with the skip of `join`). 2,000 such nested lines cost 8 / 12.4 / 26.9 ms. Also, `to_source_each` makes two vectors of the length of the view (24 bytes for each shown char) for each logical line, also when the first char of each row has its source char: the base64 word of 300 KB in a quote takes 4.8 / 7.4 / 13.5 ms, past the 8 ms of BUDGET-1 that 43ac1752 met. And the new cursor maps have no test (R3, R4, R6 below). A residual, low: in an item, `[Undo and redo](…)).` at the end of a line, then the lines `x` and `*it* see spec…`, the row `x it see spec there file` starts at `see` (2, 8); right at 43ac1752, wrong in a quote before and now, right in a paragraph. See the new suggested fix of D10-6. | rejected |
| D10-6 | 703f0a6b: `joined_source` leaves out `l.trim_start().trim_start_matches('>').trim_start()` of each line after the first, as `blocks::join` does; `ToSource` maps the growing places of `row_starts` with two pointers that only move forward, in place of `to_source_each`; tests `a_quote_continuation_maps_past_its_mark`, `a_nested_quote_maps_its_words`, the property test `to_source_forward_is_to_source` | The fix is right. The skip is the skip of `join`: a line that is not a quote line never joins a line that starts with `>` (`starts_block`), and a quote line takes `trim_start_matches('>').trim()` after `trim_start`. `ToSource::at` gives `to_source` for growing places: `before` holds the last mapped char below `i`, and `next` the first mapped char at or after `i`. Both only move forward, so a call of `row_starts` reads the map once. Probes at width 30: the rows of the quote and of the item of D10-6 start at (0, 26), (1, 28), (1, 56), (2, 10), and the read cursor puts no letter on another char (63 for each at 43ac1752). In the nested quote, the rows start at `we` (1, 11), `the` (1, 37) and `on` (1, 64), as at 43ac1752. At width 26 the row `> More words.` starts at its kept `>` (2, 2). The read cursor puts no letter on another char. `> >= 5 MB is…` at widths 19 to 21 starts its row at `>=` (1, 2). Differential against 43ac1752 over the 179 documents of `docs/`, 500 random notes (quotes, nested quotes, `>` with no space, `>>`, ` > `, indented continuation lines of quotes, items and paragraphs, tabs, words `>=`, `>x`, `->` and `=>`, code spans at a line start, links with URLs up to 3,000 chars) and the probes. Starts of `render_live` at widths 30, 60 and 100: 158,859 rows, and `Kept` gives the same starts in every row. Both cursor maps at widths 40 and 80: 12 million places. In `docs/` the same 579 rows change as at 27b67a9f (569 rows after the indent of a continuation line, 10 in a wrapped code span), and the cursor maps change only in the 377 read and 279 write entries of the hang and the indent. In the notes, 549 rows change: 458 after the indent or the mark of a continuation line, 61 wrong at 43ac1752 and right now, 17 right at both, 6 wrong at both, and 7 right at 43ac1752 and wrong now (D10-7). The read cursor puts 2,785 letters of the notes on another char (3,199 at 43ac1752), the same count in `docs/`, and none in the probes (264 at 43ac1752). The over-skip of 27b67a9f is gone. Release, median, read / live at 43ac1752 / live at 703f0a6b: the base64 word of 300 KB in a quote 5.7 / 8.2 / 8.2 ms (13.5 ms at 27b67a9f); 2,000 lines of nested quotes (74 KB) 3.1 / 4.3 / 4.3 ms; a quote of `docs/` (262 KB) 11.5 / 209 / 18.3 ms; the probe ×1,000 5.5 / 29 / 8.1 ms; mixed `docs/` (300 KB) 26.2 / 31.0 / 31.3 ms; one item 7.1 / 10.1 / 9.3 µs. Mutations: R3, R4, R10 and the five on `ToSource` that change its answer are caught; T2 survives and is equivalent. R9 survives with the same starts, and makes the quote of `docs/` slower (27 ms against 18.3 ms). R6, R11 and R12 survive (D10-8). The low residual of the sixth round is still there and is not tracked by any finding: D10-7. | accepted |
| D10-7 | a7ac3013: `joined_view` joins the rows after the first without their leading spaces and `│`, with the count left out of each row; `row_starts` and both cursor maps use it; `shown_to_source` maps a char of the decoration as the first char after it, `source_to_shown` adds the count back; test `a_row_after_a_link_in_an_item_starts_at_its_word` | Right for prose. Probes at width 31: the row `x it see spec there file and` of the item and of the quote of D10-7 starts at `x` (1, 2), not at `see` (2, 7), and the read cursor puts no letter on another char (3 at 703f0a6b: `x`, `i`, `t`); the paragraph keeps its starts. Each char of the hang or the bar maps to the first char after it, (1, 2) and (2, 31), and each char of the `> ` or the indent of a source line maps to the first shown char after it. Differential against 703f0a6b with a new probe: the 179 documents of `docs/`, 500 random notes (quotes, nested quotes, ` > `, `>>`, `>` with no space, items with indented continuation lines, a line `x` after a link that closes a line, links with URLs up to 900 chars, tables, code blocks with indents, runs of spaces, box drawing and lines longer than a row, tags-only lines) and the probes. Starts of `render_live` at widths 30, 60 and 100: 116,115 rows, and `Kept` gives the same starts in every row. Both cursor maps at widths 40 and 80: 2.4 million places. In prose, 75 rows of the notes change, all in items and quotes after a link that closes a line: each now starts at the first word of its row, where 703f0a6b started it in the URL or at a later word, and none is worse. The read cursor puts 78 fewer letters of the notes on another char (13,334 against 13,412); in `docs/` 1 fewer and 3 more, all in wrapped table rows, whose map is wrong at both. But the skip also takes chars that are text: the leading spaces and `│` of a row of a wrapped code line. Each line of a fence is a logical line, so code goes through `row_starts` and both cursor maps; tables do not go through `row_starts` (`table_at` gives `(line, 0)`). In the notes, 476 code rows that started at their own first char (the hard wrap) now start after their spaces (`  let │ x…` at (7, 58), now (7, 60)), so the write mode of e2 would show them without their spaces; in `docs/` 6 code rows change, wrong at both. A code line of 18 `x` and `   │ y` at width 20: the second row starts at `y` (1, 23), and the read cursor on its `│` lands on `y` (on the `│`, (1, 21), at 703f0a6b), the write cursor on the `│` too. Over the notes the read cursor lands on another char for 250 such `│` and 2,704 more spaces, the write cursor for 253 `│` and 1,793 more spaces; in `docs/` 29 spaces. Two prose rows of `docs/guides/templates/code-review.md` (a line with runs of spaces) also start after their spaces. Release, median of `render_text`, read / live at 703f0a6b / live at a7ac3013: the base64 word of 300 KB in a quote 6.6 / 7.0 / 6.7 ms; 2,000 lines of nested quotes 4.2 / 5.7 / 5.4 ms; a quote of `docs/` (219 KB) 9.8 / 15.3 / 15.3 ms; the probe ×1,000 5.7 / 8.4 / 8.2 ms; 1,000 items of D10-7 6.6 / 8.7 / 8.8 ms; mixed `docs/` (300 KB) 26.2 / 31.0 / 31.3 ms; 4,000 indented code lines (412 KB) 5.1 / 11.3 / 11.4 ms; one item 6.0 / 7.8 / 7.6 µs: the same. Mutations: V1, V3, V5 and V7 are caught; V2 (spaces only, not `│`) survives and starts the quote row at `see` again, so the quote of D10-7 has no test; V6 and V8 survive, so the cursor maps of a row after the first have no test (with V6 the write → read cursor on `x` lands on the hang, two chars left). `joined` has no caller now. | rejected |
| D10-8 | a7ac3013: test `the_first_row_of_a_quote_starts_at_its_mark`; in `a_quote_continuation_maps_past_its_mark`, the lines ` > five six` and `>> six seven`, with the read → write map of their first word | R6 is caught by `the_first_row_of_a_quote_starts_at_its_mark`. R11 and R12 survive the whole suite again: with either, the two new lines map `five` and `six` to their own chars, because the near look of `align` steps over the `> ` that the mutation keeps; the write → read map of these words gives the same place too, so a check both ways would not catch them. They are not equivalent: over the 500 random notes R11 changes 16 row starts and puts 218 more letters on another char, R12 7 rows and 8 letters. In one note R11 starts the row `x see link note line the` of a line ` > x see [link](…)` in the URL of the line before (26, 77), not at `x` (27, 3). A kept `>` after the marks shows them at once: in ` > >= 5 MB` and `>> >= 5 MB` after `> aaaa bbbb`, the read cursor on the shown `>=` gives (1, 3) at a7ac3013 and (1, 1), the mark, with R11 or R12; the row `x cccc` of `> aaaa bbbb` / `>>x cccc` at width 12 starts at (1, 2), with R12 at the mark (1, 1). | rejected |
| D10-7 | 27d8efdf: `joined_view(rows, prose)` leaves the decoration out only when `prose`; `row_starts` gets `!r.fence`, both cursor maps `!in_code(src, first)`, which counts the lines before `first` that start with ```` ``` ````; tests `a_row_after_a_link_maps_its_first_word`, `a_wrapped_code_row_keeps_its_spaces`, the quote case of `a_row_after_a_link_in_an_item_starts_at_its_word`; `align::joined` is removed | Right for notes. At `starts::add`, `r.fence` is the state after the line: true for each code line; the line that opens or closes a fence has one row, which skips nothing. `in_code` decides as the renderer: `join` never joins a ```` ``` ```` line to the line before, and the renderer counts a line whose `trim_start` starts with ```` ``` ````, so an indented fence counts in both, and `> ```` ``` ````, `- ```` ``` ```` and `~~~` in neither; over 679 texts (the 179 documents of `docs/` and 500 random notes with fences indented 0 to 4 spaces, fences in quotes and items, `~~~`, front matter, tables, ` > ` and `>>`, items and quotes after a link that closes a line, code lines with runs of spaces and `│`), `in_code` agrees with the renderer on every line. Differential with a switch that forces `prose` (false gives 703f0a6b, true a7ac3013): starts of `render_live` at widths 30, 60 and 100: the 7,111 code rows are those of 703f0a6b, the 95,665 prose rows those of a7ac3013; 118 prose rows change against 703f0a6b: 87 now start at the first word of their row, 1 is worse (a `~~~` paragraph with a run of spaces and a `│` that is text at the break), 30 neither. Cursor maps at widths 40 and 80 (texts up to 30 KB; 1.7 million read and 1.9 million write places): code maps as at 703f0a6b (6,231 read and 2,357 write misses; 6,516 and 4,128 at a7ac3013); on letters of prose outside link URLs, the read cursor lands right on 29 more and wrong on 14 more (11 a `│` that is text in a quote, 3 in table rows wrong at both), the write cursor right on 34 more and wrong on 2 more. The probes: in the fence, the read cursor on the `│` of `   │ y` gives (1, 21) and back (2, 3), as at 703f0a6b; the row `x it see the end` of the D10-7 item and quote starts at `x` (1, 2) and maps `x` both ways. V2, V6 and V8 are caught now. But a file that is not markdown shows as code through `text::code::render`, with no fence, and the cursor maps take its rows as prose. The same line in a code file at width 20 (rows `xxxxxxxxxxxxxxxxxx  ` and ` │ y`): the read cursor on the ` `, `│` and ` ` of the second row lands on `y` (0, 23), at 703f0a6b on (0, 19), (0, 21) and (0, 22); the write cursor on the `│` (0, 21) lands on `y` (1, 3), not (1, 1). Over the `.rs` files of `src/` as code files at widths 40 and 80 (5.9 million places), 48 more spaces and bars land on another char than at 703f0a6b, both ways: the defect that rejected a7ac3013, in code files. And a front matter with one ```` ``` ```` line (a YAML block scalar) turns `in_code` over for the rest of the note: the renderer does not count the front matter; then the read cursor on `x` of the D10-7 item lands on `see` again, both ways, while its starts are right. Mutations: I2 (`row_starts` always prose) and I3 (no `trim_start` in `in_code`) survive the whole suite: no test checks the start of a code row, or an indented fence. Cost: `in_code` reads every line before `first`, in each call of a map; `j` near the end of a 300 KB note (5,109 lines) takes 1.34 ms against 0.41 ms with no scan in debug (76 µs against 23 µs in release), and 0.29 ms either way at its start. Within BUDGET-1, but three times the move. | rejected |
| D10-8 | 27d8efdf: test `a_mark_that_is_text_maps_to_itself`: after `> one`, the read cursor on the `>=` of ` > >= 5 MB` and of `>> >= 5 MB` gives (1, 3); the row `x cccc` of `> aaaa bbbb` / `>>x cccc` at width 12 starts at (1, 2) | R11 and R12 are caught by it, against the whole suite. R6 stays caught. | accepted |
| D10-7 | 84ad4e1c: `Rendered.code` marks each row of code (`code_line` through `Renderer.code_rows`, every row of `text::code::render`); `Kept::code_rows`, `Geometry.code`, `ReadRows.code` and the frame cache carry the marks; `shown_to_source_in` and `source_to_shown_in` take `prose` from the mark of the first row of the line, in place of `in_code`; test `code_rows_are_code_wherever_they_are` | The defects of the second round are gone. In a code file at width 20 (rows `xxxxxxxxxxxxxxxxxx  ` and ` │ y`), the read cursor on the `│` gives (0, 21) and the write cursor on (0, 21) gives (1, 1); the spaces map as at 703f0a6b. The renderer sets the marks: a verbatim line (the front matter) returns before the check of a fence, so no line of the front matter is code or turns the fence over; with a front matter before the D10-7 item at width 31, the row `x it see …` starts at (5, 2), and the read cursor on `x` gives (5, 2) and back. All callers pass the marks: `cursor_to_editor`, `cursor_to_read`, `fit::put_back`, `fit::place_of` (both maps), `say_in_read`, and `say_row_read` (the say arrow of `ui/read.rs`, from `Frame.read_code`, which `draw_read` sets with `read_text`). The old names have callers only in `cursor_map_tests.rs`, where every row is prose. `Kept::code_rows` gives the marks of `render_live`, and the same starts, for the 179 documents of `docs/` at widths 30, 60 and 100 (538 code rows); `Geometry.code` and `ReadRows.code` put `false` on the head rows, as `with_head` puts the head before the body. Differential against 27d8efdf and 703f0a6b over 837 texts: the 179 documents of `docs/`; 500 random notes (fences indented 0 to 4 spaces, fences with no close, front matter, items and quotes after a link that closes a line, ` > >=`, `~~~`, tables, code lines with runs of spaces, tabs, `│`, CJK, emoji and combining marks); 97 `.rs` files of `src/` and 60 random code texts as code files. Starts at widths 30, 40, 60, 80 and 100, both cursor maps at widths 40 and 80 (texts up to 30 KB): every prose row starts and maps as at 27d8efdf; the rows of fences map as at 27d8efdf and 703f0a6b, both ways; the rows of code files map as at 703f0a6b (11,537 read misses of 1,106,860 places and 8,025 write misses of 1,102,408; 11,833 and 8,224 at 27d8efdf). Mutations: I2x, C3, C4 and C5 are caught; the marks on the way through the app (C6 to C14) are not tested (see D10-9). Minor: the front matter of the test has the line `key:` and three backticks, which no count of fences takes as a fence (it does not start with them), so the test does not pin the case of the second round; a line of two spaces and three backticks (in a YAML block scalar) would. | accepted |
| D10-9 | 6b1c25dd: `starts::add` takes the code rows of the line from the end of `Renderer.code_rows` with `partition_point`; tests `the_rows_of_a_code_line_start_at_their_chars`, `a_long_code_block_renders_its_starts_near_the_read_time` (live below 4 × read + 20 ms), `the_cursor_on_a_bar_of_code_keeps_it_in_write_mode` | The starts are right and linear. `code_rows` grows in the order of `out`, and the rows of the line are the ones at or after `from`, so the slice is the filter of 84ad4e1c. Release, median of fresh renders at width 80, read `render` / `render_live` / `Kept::update`, 6b1c25dd (84ad4e1c): an `rs` fence of 4,000 lines of 105 chars 20.1 / 19.7 / 16.3 ms (20.3 / 26.1 / 21.8 ms); 16,000 such lines 87.2 / 86.7 / 73.5 ms (88.4 / 180.0 / 162.4 ms); 16,000 short lines 11.7 / 11.9 / 12.6 ms (11.6 / 54.7 / 54.8 ms). The timing test fails with the filter of 84ad4e1c. Mutations against the whole suite: C1 and C2 are caught (`the_rows_of_a_code_line_start_at_their_chars`); C7 and C8 are caught (`the_cursor_on_a_bar_of_code_keeps_it_in_write_mode`); C6 and C9 to C14 survive. The cursor maps of code are not part of this fix: they align code rows as at 1e903867, before d9f0c3c2, and with the surviving marks they are D10-10, tracked for (e2). | accepted |
| D10-9 | 84ad4e1c: `code_line` records for each row the char of the line where it starts (the chars of the rows before, less the 2 chars of the panel indent on the first row); `starts::add` takes them for a code line in place of `row_starts`; `row_starts` loses `prose` | The starts are right. At widths 30, 60 and 100 each of the 37,253 code rows of fences in the differential starts at its own char (the row is its line from the start, up to the pad); at 27d8efdf and 703f0a6b, 11,523 did not (8,664 before, 2,859 after), in `docs/` 83 of 538. The row `its for` of `docs/book/12-tickets-and-cancellations.md` at width 60 starts at (33, 58), the row `   │ y` of the line of 18 `x` at width 20 at (1, 18). Tabs (`a\tb ` ten times at width 20: (1, 24)), CJK (`漢字x` eight times: (1, 10) and (1, 22); the pad of a wide char that does not fit is not counted), combining marks ((1, 36)), highlighted pieces (an indented `rs` line) and a line with `Mark::Added` (no pieces, `"  " + raw`: (1, 18)) all start at their own char: `hard_wrap_styled` keeps every char of the pieces, the pieces of `highlight` are the chars of the line less the `\n`, and the first row always holds the 2 chars of the indent (the width is at least 10). But the fix has a cost: `starts::add` filters all of `Renderer.code_rows` for each logical line, so the work grows with the square of the code rows of a block (of the whole document in `render_live`). Release, median, `Kept::update` at width 80, 27d8efdf / 84ad4e1c (read render): a fence of 4,000 lines 16.7 / 16.2 ms (14.0 ms); a fence of 16,000 lines 72.5 / 177.6 ms (60.4 ms); 16,000 short lines in a fence 17.9 / 73.5 ms (10.8 ms); mixed `docs/` (300 KB) 33.6 / 33.1 ms; on the open and on each edit of such a block (BUDGET-1). And the cursor maps still align the rows of code, so the evidence of D10-9 for the cursor stays. In the fence, the read cursor on the three spaces of `   │ y` gives (1, 19), (1, 20) and (1, 21), not (1, 18), (1, 19) and (1, 20); the write cursor on (1, 18), (1, 19) and (1, 20) gives (1, 20), (2, 0) and (2, 1). The panel indent of the first row shifts the spaces of an indented line: in `    let x …` of an `rs` fence, the read cursor on the four spaces gives (1, 2), (1, 3), (1, 4) and (1, 4), and the write cursor on them lands on the panel indent, (1, 0) to (1, 3). Over the differential, in fences 37,686 of 820,834 read places and 44,201 of 820,576 write places land on another char, all spaces and tabs: 28,982 of the 30,362 leading spaces of a first row, 3,860 of the 4,655 leading spaces of a later row, 4,844 inside a row; the same at 27d8efdf and 703f0a6b. Code files: the same as at 703f0a6b. Mutations: C1 (every row adds all its chars, so every later row starts 2 chars late) and C2 (every row less 2) survive the whole suite: the row of the test starts in a run of spaces, where a start 2 chars off has the same char. See the new suggested fix of D10-9. | rejected |

Checks at 6b1c25dd: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,668
of 1,669 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.240 to 0.139.241. `starts.rs` has 56 lines.

| Mutation of 6b1c25dd                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| the filter of 84ad4e1c in place of `partition_point`                     | caught (`a_long_code_block_renders_its_starts_near_the_read_time`) |
| C1 `at += chars` on every row, the first too                             | caught (`the_rows_of_a_code_line_start_at_their_chars`)          |
| C2 `at += chars - 2` on every row                                        | caught (`the_rows_of_a_code_line_start_at_their_chars`)          |
| C6 `Geometry.code` without the `false` of the head rows                  | survives the whole suite (D10-10)                                |
| C7 `Kept::code_rows` gives `false` for each row                          | caught (`the_cursor_on_a_bar_of_code_keeps_it_in_write_mode`)    |
| C8 `cursor_to_editor` passes no marks                                    | caught (`the_cursor_on_a_bar_of_code_keeps_it_in_write_mode`)    |
| C9 to C12 `cursor_to_read`, `fit::place_of`, `fit::put_back`, `say_in_read` pass no marks | each survives the whole suite (D10-10)          |
| C13 `ReadRows.code` all `false`                                          | survives the whole suite (D10-10)                                |
| C14 the say arrow (`say_row_read`) passes no marks                       | survives the whole suite (D10-10)                                |

Checks at 84ad4e1c: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,665
of 1,666 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.239 to 0.139.240. `starts.rs` has 55 lines,
`cursor_map.rs` 94, `split.rs` 130, `mod.rs` 260.

| Mutation of 84ad4e1c                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| I2x `starts::add` without the branch of code (code rows through `row_starts`) | caught (`code_rows_are_code_wherever_they_are`)             |
| C1 `at += chars` on every row, the first too                             | survives the whole suite; every later row starts 2 chars late (D10-9) |
| C2 `at += chars - 2` on every row                                        | survives the whole suite (D10-9)                                 |
| C3 `starts::add` takes the rows after `from` only                        | caught (`code_rows_are_code_wherever_they_are`)                  |
| C4 `render_from` marks no row                                            | caught (`a_wrapped_code_row_keeps_its_spaces` and the new test)  |
| C5 the rows of a code file are not code                                  | caught (`code_rows_are_code_wherever_they_are`)                  |
| C6 `Geometry.code` without the `false` of the head rows                  | survives the whole suite                                         |
| C7 `Kept::code_rows` gives `false` for each row                          | survives the whole suite                                         |
| C8 to C12 `cursor_to_editor`, `cursor_to_read`, `fit::place_of`, `fit::put_back`, `say_in_read` pass no marks | each survives the whole suite |
| C13 `ReadRows.code` all `false`                                          | survives the whole suite                                         |
| C14 the say arrow (`say_row_read`) passes no marks                       | survives the whole suite                                         |

Checks at 27d8efdf: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,664
of 1,665 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.238 to 0.139.239. `align.rs` has 161 lines,
`cursor_map.rs` 88. Minor: `a_wrapped_code_row_keeps_its_spaces` checks the `│` only; the spaces
before it map one char off, the same at 703f0a6b (D10-9).

| Mutation of 27d8efdf                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| V2 `joined_view` leaves out spaces only, not `│`                         | caught (`a_row_after_a_link_in_an_item_starts_at_its_word`, `a_row_after_a_link_maps_its_first_word`) |
| V4 `joined_view` leaves out the decoration of the first row too          | survives; the same starts and the same maps of every letter over the differential: it moves only the read cursor on the decoration of a first row |
| V6 `source_to_shown` without `+ view_skips[k]`                           | caught (`a_row_after_a_link_maps_its_first_word`)                |
| V8 the cursor maps with `prose` false, `row_starts` with `!r.fence`      | caught (`a_row_after_a_link_maps_its_first_word`)                |
| R11 no `trim_start` before the `>` marks                                 | caught (`a_mark_that_is_text_maps_to_itself`)                    |
| R12 one `>` mark only                                                    | caught (`a_mark_that_is_text_maps_to_itself`)                    |
| I1 `in_code` always false (the maps of a7ac3013)                         | caught (`a_wrapped_code_row_keeps_its_spaces`)                   |
| I2 `row_starts` always with `prose` true (the starts of a7ac3013)        | survives the whole suite; 108 code rows change (D10-7)           |
| I3 `in_code` without `trim_start`: an indented fence does not count      | survives the whole suite (D10-7)                                 |

Checks at a7ac3013: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,661
of 1,662 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.237 to 0.139.238. `align.rs` has 175 lines.

| Mutation of a7ac3013                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| R6 the skip of `joined_source` also on the first line                    | caught (`the_first_row_of_a_quote_starts_at_its_mark`)           |
| R11 no `trim_start` before the `>` marks                                 | survives the whole suite (D10-8)                                 |
| R12 one `>` mark only                                                    | survives the whole suite (D10-8)                                 |
| V1 `joined_view` leaves out nothing (the join of 703f0a6b)               | caught (`a_row_after_a_link_in_an_item_starts_at_its_word`)      |
| V2 `joined_view` leaves out spaces only, not `│`                         | survives; the quote row of D10-7 starts at `see` again           |
| V3 `joined_view` leaves out `│` only                                     | caught (`a_row_after_a_link_in_an_item_starts_at_its_word`)      |
| V4 `joined_view` leaves out the decoration of the first row too          | survives; no change in the probes                                |
| V5 `shown_to_source` without `- view_skips[k]`                           | caught (`a_nested_quote_maps_its_words`)                         |
| V6 `source_to_shown` without `+ view_skips[k]`                           | survives; the write → read cursor on `x` lands on the hang       |
| V7 `row_starts` with the old join, the cursor maps with `joined_view`    | caught (`a_row_after_a_link_in_an_item_starts_at_its_word`)      |
| V8 the cursor maps with the old join, `row_starts` with `joined_view`    | survives; the read cursor puts `x`, `i`, `t` on `see` again       |

Checks at 703f0a6b: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,659
of 1,660 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.236 to 0.139.237. `align.rs` has 157 lines.

| Mutation of 703f0a6b                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| R3 `shown_to_source` without `+ skips[k]`                                | caught (`a_quote_continuation_maps_past_its_mark`, `a_nested_quote_maps_its_words`) |
| R4 `source_to_shown` without `- skips[line - first]`                     | caught (`a_quote_continuation_maps_past_its_mark`)               |
| R6 the skip also on the first line                                       | survives the whole suite; the first row of each quote starts after `> ` (D10-8) |
| R10 no `trim_start` after the `>` marks                                  | caught (`a_link_at_the_end_of_a_quote_line_keeps_the_starts`)    |
| R11 no `trim_start` before the `>` marks                                 | survives; no test has ` > x` (D10-8)                             |
| R12 one `>` mark only                                                    | survives; no test has `>> x` (D10-8)                             |
| T1 `ToSource` never sets `before`                                        | caught (`to_source_forward_is_to_source`)                        |
| T2 `next = i` in place of `next.max(i)`                                  | survives; equivalent: `next` is at or after the place before it, and it only reads again a run of chars with no source char |
| T3 `before` without the char just before `i`                             | caught (`to_source_forward_is_to_source`)                        |
| T4 no `min(source_len)`                                                  | caught (`to_source_forward_is_to_source`)                        |
| T5 the length of the source in place of `before`                         | caught (`to_source_forward_is_to_source`)                        |
| T6 `next` does not move past chars with no source char                   | caught (`to_source_forward_is_to_source`)                        |
| T7 `row_starts` takes the map of `i`, or the end of the source           | caught (`a_link_at_the_end_of_a_quote_line_keeps_the_starts`)    |
| R9 `to_source` for each row on the same map                              | survives; the same starts, the quote of `docs/` 27 ms against 18.3 ms |

Checks at 27b67a9f: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,657
of 1,658 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.235 to 0.139.236.

| Mutation of 27b67a9f                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| R1 `joined_source` skips nothing (the join of 43ac1752)                  | caught (`a_link_at_the_end_of_a_quote_line_keeps_the_starts`)    |
| R2 `row_starts` without `+ skips[l]`                                     | caught (the same test)                                           |
| R3 `shown_to_source` without `+ skips[k]`                                | survives the whole suite                                         |
| R4 `source_to_shown` without `- skips[line - first]`                     | survives the whole suite                                         |
| R5 the skip of whitespace only                                           | caught (both new tests of `mod_tests.rs`)                        |
| R6 the skip also on the first line                                       | survives the whole suite                                         |
| R7 in `to_source_each`, `before[i]` after the update of `last`           | survives; equivalent: `last` changes only at a char with a source char, whose `before` is not read |
| R8 the skip of `>` and the space only (no tab)                           | survives; no test has a tab                                      |
| R9 `to_source` for each row on the same map (43ac1752)                   | survives; the same starts, and faster (see the new suggested fix of D10-6) |

Checks at 43ac1752: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,654
of 1,655 pass (the same one failure); `cargo test --doc` passes. The version goes from 0.139.234
to 0.139.235.

| Mutation of 43ac1752                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| Q1 no lookup in `absent`                                                 | caught (`a_quote_with_a_long_url_renders_its_starts_near_the_read_time`) |
| Q2 no record in `absent`                                                 | caught (the same test)                                           |
| Q3 the place of a record not compared with `j`                           | survives; equivalent: `j` only grows in one call                 |
| Q4 a record after each miss, with no check of the first char             | caught (`the_far_look_answers_as_a_scan`)                        |
| Q5 each record at place 0                                                | survives; equivalent, as Q3                                      |
| Q6 the floor of 672e63db back in `row_starts`                            | caught (`a_row_after_a_link_starts_at_its_markup`)               |
| Q7 no acceptance check (the walk of d9f0c3c2)                            | caught (`a_long_word_renders_its_starts_in_linear_time`, the quote test) |
| Q8 a walk that ends at the row before is accepted                        | caught (the same two tests)                                      |
| Q9 the threshold `2 * source.len()`                                      | caught (the quote test)                                          |
| Q10 the threshold `0 * source.len()`                                     | caught (the quote test)                                          |

Checks at 672e63db: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,653
of 1,654 pass (the same one failure); `cargo test --doc` passes.

| Mutation of 672e63db                                                     | Result                                                           |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| P1 the call takes `places.first()`                                       | caught (`the_far_look_answers_as_a_scan`)                        |
| P2 the call takes `places.last()`                                        | caught (`the_far_look_answers_as_a_scan`)                        |
| P3 the threshold `0 * source.len()`                                      | caught (`a_quote_with_a_long_url_renders_its_starts_near_the_read_time`) |
| P4 the threshold `2 * source.len()` (9dccf4b9)                           | caught (the same test)                                           |
| P5 no acceptance check (the walk is kept where it ends)                  | caught (`a_long_word_renders_its_starts_in_linear_time`)         |
| P6 the walk of d9f0c3c2 (no floor, no acceptance check)                  | caught (the same test)                                           |
| P7 a walk that ends at `prev` is accepted                                | caught (the same test)                                           |
| P8 the floor at half the length of the row                               | survives the whole suite                                         |
| P9 no floor (`let floor = prev;`)                                        | survives; the same time, and the starts of d9f0c3c2 for ordinary text |

Checks at 75e6e366: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,648 of
1,649 pass (the one failure is `this_checkout_is_the_zendo_repo`, which fails in any copy);
`cargo test --doc` passes.

Checks at de762227: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,649
of 1,650 pass (the same one failure); `cargo test --doc` passes. `.githooks/commit-msg` accepts
the message; the version goes from 0.139.231 to 0.139.232.

| Mutation of de762227                                              | Result                                                    |
| ----------------------------------------------------------------- | --------------------------------------------------------- |
| M1 `*k <= j` in the `partition_point`                             | survives; equivalent: a far look comes only when the near look found no `c` at `j..j + 12` |
| M2 `found.first()`: the first place, also before `j`              | survives the whole suite                                  |
| M3 `found.last()`: the last place                                  | survives the whole suite                                  |
| M4 the index of 3-char windows                                     | caught (`a_char_past_a_long_url_maps_to_its_place`, `a_link_url_does_not_lose_the_way`) |
| M5 no place 1,000 chars or more past `j` (the window of 75e6e366)  | caught (`a_char_past_a_long_url_maps_to_its_place`)       |
| M6 the unlimited scan of d9f0c3c2                                  | caught (`a_long_quote_renders_its_starts_in_linear_time`) |
| M7 the index without the last window                               | survives the suite; the differential catches it           |
| M8 a far look also for a space                                     | caught (2 tests)                                          |
| M9 the first place after `j`, not at it                            | survives; equivalent, as M1                               |

Checks at 9dccf4b9: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,650
of 1,651 pass (the same one failure); `cargo test --doc` passes.

| Mutation of 9dccf4b9                                                   | Result                                                        |
| ---------------------------------------------------------------------- | ------------------------------------------------------------- |
| N1 `first_at_or_after` gives `places.first()`                           | caught (`the_index_gives_the_first_place_at_or_after`)        |
| N2 `first_at_or_after` gives `places.last()`                            | caught (`the_index_gives_the_first_place_at_or_after`)        |
| N3 the call takes `places.first()` in place of `first_at_or_after`      | survives the whole suite; the differential catches it         |
| N4 the call takes `places.last()`                                       | survives the whole suite; the differential catches it         |
| N5 the threshold `read > 0 * source.len()` (the index at once)          | survives the whole suite (the cost of de762227 comes back)    |
| N6 no index (`read > usize::MAX / 2`), or no count of `read`            | caught (`a_long_quote_renders_its_starts_in_linear_time`)     |
| N7 `read` counts only the scans that find nothing                       | survives; the same answer, and faster for the quote with a URL |

Minor: the comment of `a_long_quote_renders_its_starts_in_linear_time` still says that the look
"goes no further than a window", and `align.rs` keeps two blank lines where `FAR` was.

### D10-9: a new suggested fix

Take the code rows of the line from the end of `Renderer.code_rows` (they are in order), for
example with `partition_point(|(row, _)| *row < from)`, and test that a fence of 16,000 lines
renders its starts near the read time. Let the cursor maps count on a row of code, with no
alignment: carry with the mark the char where the row starts (for example `code:
Vec<Option<usize>>`, also in `ReadRows` and the fallback geometry), map a shown place to
`start + col - indent` of its line (the indent is 2 on the first row of a fenced line; in a code
file a tab takes 4 columns; a place on the indent or the pad is the nearest char of the line), and
a source char to the last code row of its line that starts at or before it. Add tests: each char
of the line of 18 `x` and `   │ y` and of a fenced line with an indent of 4 maps to itself, both
ways, in a fence and in a code file (kills C1 and C2); one test through the app (`Document::update`
or `cursor_to_editor`) with a code file and with a fence under the head rows (kills C6 to C14); and
in `code_rows_are_code_wherever_they_are`, a front matter line of two spaces and three backticks
in place of the line `key:` and three backticks.

### D10-7: a third suggested fix

Let the cursor maps take from the render, not from a count of fences, whether a row is code: for
example, `Geometry` and `ReadRows` keep for each row whether it is code (the renderer knows it:
`r.fence` in a note, every row in `text::code::render`), and the maps pass `prose` from the row `v`.
That also takes the front matter right and removes the scan. A smaller fix: the callers pass that a
code file has no prose rows, and `in_code` leaves out the front matter as `split::blocks` does.
Add tests: the line of 18 `x` and `   │ y` in a code file (`text::code::render`) at width 20, whose
read cursor on the `│` maps to (0, 21) and back; a note whose front matter has one ```` ``` ```` line
keeps the map of the D10-7 item; the start of the second row of that line in a fence, which kills
I2 (with D10-9, at (1, 18)); and an indented fence, which kills I3.

### D10-7: a new suggested fix

Leave out the decoration only in the rows of prose. The rows of a code line are a hard wrap of its
text: their leading spaces and `│` are text. `starts::add` knows a code line (`r.fence` when
`code_line` renders it) and can tell `row_starts` to join with no skip; the cursor maps can tell a
code line from `src`, by the fence lines before it. The front matter keeps the skip: its rows after
the first start with a hang. Add tests: the quote of D10-7 in
`a_row_after_a_link_in_an_item_starts_at_its_word` (kills V2); in the item and the quote at width
31, the read cursor on each letter of `x it` maps to the same letter, and back (kills V6 and V8);
and a code line of 18 `x` and `   │ y` at width 20, whose second row starts at its own first char
and maps each of its chars to the same char, both ways. Remove `joined`, or keep it as the join of
code rows.

### D10-8: a new suggested fix

Test a `>` that the join keeps after the marks, where R11 and R12 show: after `> aaaa bbbb`, the
read cursor on the shown `>=` of ` > >= 5 MB` and of `>> >= 5 MB` maps to (1, 3) (R11 and R12 give
(1, 1)); and the row `x cccc` of `> aaaa bbbb` / `>>x cccc` at width 12 starts at (1, 2) (R12 gives
(1, 1)). The words of ` > five six` and `>> six seven` map right with or without the skip.

### D10-6: a new suggested fix

Leave out what `blocks::join` leaves out, no more: on each line after the first, the leading
whitespace, then the leading `>` chars, then whitespace again:
`l.chars().count() - l.trim_start().trim_start_matches('>').trim_start().chars().count()`. A line
that is not a quote line never joins with a line that starts with `>` (`starts_block`), so this is
the skip of `join` for every logical line; one helper for both would keep them from drifting. In
`row_starts`, take the source of a row start with a pointer that only moves forward over the map
(`p = p.max(i)`, then on to the next char with a source char; with none left, the last source char
of the map + 1), in place of `to_source_each`: no vector, and linear, as the row starts only grow.
A prototype of both in the copy gives the starts of 27b67a9f in `docs/` and the starts of 43ac1752
in the 390 rows of the notes above, puts 613 letters of the read cursor on another char over the
notes, and passes the tests of `text` and `cursor_map`. Release, read / live: the base64 quote 4.4
/ 7.8 ms, the nested quotes 8.1 / 12.3 ms, the quote of `docs/` 12.7 / 23.4 ms, the probe ×1,000
6.3 / 10.1 ms, mixed `docs/` 31 / 36 ms. Add tests: the nested quote with `->` above (each row
starts at its word, and the read cursor maps each letter to itself), a continuation line `> >= 5`
whose row starts at `>=`, and the cursor maps of the D10-6 quote and item both ways on the first
line and on a continuation line (they kill R3, R4 and R6).

### D10-5: a new suggested fix

Drop the floor: `let floor = prev;` (P9). The walk then stops at the start of the row before, and
with the acceptance check that start is never more than one row back, so the walks of a long word
read each char about twice: linear without the floor. A prototype gives the same times as
672e63db (the base64 paragraph 7.4 ms in release), and over `docs/` and the 700 random notes the
starts are the starts of d9f0c3c2 in every row but the rows where d9f0c3c2 gave the start of the
row before (2,082, 62,940 and 178,654 rows): no row goes into a URL. It loses the 39 better starts
after a code span; they can come later with an `align` that does not match markup. Add a test that
kills P9 and the floor: the row `.` of `aaaa bbbb cccc dddd eeee ffff, see [zendo](../../zendo/zendo.md).`
at width 40 starts at the `[` of the link.

### D10-1: a fifth suggested fix

A decoration that is not in the rest of the source can never be found there: once a scan misses
and its first char is not in the rest of the source (one more scan, only on a miss), keep
`(char, j)`, and answer `None` with no scan for a later word with that first char at or after
`j`. The bar and the bullet then read the source once for each call, not once for each row. A
prototype (with no floor in `row_starts`) gives the same maps on the 400,000 random pairs and the
same starts, and, release: the base64 quote 8.5 ms (read 5.2 ms), the long quote 20.6 ms, the
data URI in a quote 1.3 ms, the mixed text 35.5 ms, the 100 long links 1.6 ms, one paragraph
6.2 µs: the times of d9f0c3c2 or better everywhere. A set of the chars of the source, made at the
first far look, also helps the quote (12.7 ms) but costs the data URI in a paragraph 1.2 to 5.5 ms
and the 100 long links 1.7 to 6.0 ms. Add a test as the quote test, with a word of about 100 KB of
base64 on one quote line: it fails at 672e63db (release 90 ms against 5.4 ms; debug 705 ms against
67 ms).

### D10-1: a fourth suggested fix

The scans of one call must read about as much as the index costs before the index is built, not
twice the source. A prototype with `read > 16 * source.len()` gives the same maps and, release
(debug): the quote with the data URI 1.4 ms (32 ms), the URL in the middle of a quote 2.0 ms, the
long quote 35 ms, and the times of d9f0c3c2 for all the texts above. 64 times the source gives the
quote 43 ms. Also possible, alone or with it: no far look for a word whose first char is not in the
source at all (a set of the chars of the source, made at the first far look). A bar and a bullet
are not in the source, so they never scan; the quote then takes 20 ms and the quote with the URL
1.6 ms, but the data URI in a paragraph goes from 1.15 ms to 1.5 ms for the set.

Add two tests: that the live render of a quote with a data URI of some 100 KB takes at most a few
times the read render of it, in the same test (this kills N5); and a property test that `align`
gives the map of a plain scan for a source with repeated 4-grams and a shown text with decorations
that miss, so that the index answers (this kills N3 and N4).

### D10-1: a third suggested fix

The second suggested fix, the index at the first far look, was too eager: most far looks find their
word a few chars on, and one scan of a short line costs less than the index of it. Keep the scan,
and build the index only when the scans of one call have read more than about twice the source:

```rust
if places.get().is_none() && scanned.get() < 2 * source.len() {
    let from = j.min(source.len());
    let hit = source[from..].windows(4).position(|w| w == word);
    scanned.set(scanned.get() + hit.map_or(source.len() - from, |k| k + 4));
    return hit.map(|k| from + k);
}
```

The first match of a scan is the first place at or after `j`, so the answer stays that of the
unlimited scan, and the scans of a call read at most about twice the source before the index takes
over. A prototype of this in the copy gives the same maps on the 400,000 random pairs, and, release:
quote 26 ms, mixed 36 ms, paragraphs 24 ms, the 100 long URLs 1.5 ms, the data URI 1.1 ms, one
paragraph 6.9 µs, one list item 5.0 µs: the times of d9f0c3c2 for ordinary text, and of de762227
for the quote. Add a test that pins the first place at or after `j` (it kills M2 and M3): a shown
word that is in the source before the match so far and twice after it, separated by more than
12 chars of markup, maps to the first place after. The index of a long line with distinct 4-grams
stays at about 40 MB for 300,000 chars; a sorted `Vec` of the places (one allocation, 8 bytes for
each char) would cut that, if a test of memory asks for it.

### D10-1: a new suggested fix

A window trades the exact map for the time. The far look can keep both: index the 4-grams of
the source once for each call of `align` (for example a `HashMap<[char; 4], Vec<usize>>` with the
positions in ascending order, built at the first far look), and take the first position at or
after `j` with `partition_point`. That gives the same result as the look with no window, in
O(log n) for each look and O(n) to build. Add a test that a link with a URL of a few thousand chars
keeps the cursor map (`a_link_url_does_not_lose_the_way` with a long URL) and gives each row after
the link its own start.

## Checks run

- In a copy of HEAD (`git archive`): `cargo clippy --all-targets -- -D warnings` clean.
  `cargo nextest run`: 1,646 of 1,647 pass. The one failure is
  `this_checkout_is_the_zendo_repo`, which fails in any copy.
- `.githooks/commit-msg` accepts the message. The version goes from 0.139.229 to 0.139.230. The
  files stay within the limits (`kept.rs` has 123 lines). The new tests name DOC-2 and NOTE-31,
  and both IDs are in a requirement table.
- Mutations against the tests of `markdown::split`, `markdown::kept` and `editor::geometry`:

  | Mutation                                                   | Result                                 |
  | ---------------------------------------------------------- | -------------------------------------- |
  | M1 live mode shows each empty-rendering line as source     | caught (4 tests)                       |
  | M2 as M1, but only lines where `only_tags` holds (blanks too) | caught (4 tests)                    |
  | M3 `Kept::starts` offsets by the rows, not the source lines | caught (2 property tests)             |
  | M4 `Kept::starts` offsets by one line less for each block  | caught (2 property tests)              |
  | M5 live mode shows non-blank tags-only lines as source     | survives the whole suite (D10-2)       |
  | M6 `Geometry` drops the head `None`s                       | survives (D10-3)                       |

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D10-10  | Older than this part (the same at 1e903867); (e2) replaces the alignment of code rows in the cursor maps with the starts of the render, and the tests of the marks through the app belong with that change. | `.agents/handoffs/tea-architecture-plan.md`, step (e2), "Open for (e2), from review part 10" |

Beyond the findings, nothing else needs to come with e1. One pre-existing observation: on the mixed
note, the render block by block (`Kept`, 284 ms in release) takes twice as long as the whole render
(131 ms). The gap is the same with live mode off, so d9f0c3c2 did not cause it. It may be the
syntax highlighter setup for each block. It is worth a look under BUDGET-1 when (g) styles the
view block by block.
