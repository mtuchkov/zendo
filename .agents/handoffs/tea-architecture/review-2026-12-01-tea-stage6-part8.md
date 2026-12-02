---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, 6f7fc5b (a broken place of the state with no overflow) and 4b206c4 (plan step 6.1 (d) part d2b: the line of the read cursor in a new text, the decoration before the cursor); the fixes b4d5ba5, 6862777, 3b9013a, 18872fd, ff5d75d, 56ac71d and ed5f425"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 8, the text place in a new text (6f7fc5b, 4b206c4)

The review covers two commits. 6f7fc5b makes `shown_to_source` and `Reader::follow` saturate for a
broken column or scroll of the state (FAIL-1). 4b206c4 closes D6-2 and D6-4 of part 6 (DOC-4): the
text place of the read cursor keeps the text of the lines of the cursor and of the other end
(`lines`), which `find_line` finds again in a new text, and the chars of decoration before the
cursor (`lead`), which `put_back` subtracts again. The overflow fix is correct and its tests catch
the mutations. The d2b part has two medium defects: the lead moves a cursor of a continuation row
onto another word, a regression of 4b206c4 (D8-1), and `find_line` takes a line with the same text
in place of the true line, also far away (D8-2).

## Scope

Reviewed: `git show 6f7fc5b` and `git show 4b206c4` (`src/core/app/cursor_map.rs`,
`src/core/editor/reader.rs`, `src/core/editor/reader_place.rs`, `src/core/app/fit.rs`,
`src/core/app/files.rs`, the tests), the other uses of the reader fields of a broken state, and
the `Place::At` restore.

Not reviewed: the progress notes and the review of part 7 in the handoff folder; the text of the
commit messages beyond the claims checked below.

## Findings

| ID   | Severity | Location                                                   | Finding                                                                                                                                                                                         | Requirement | Outcome |
| ---- | -------- | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- | ------- |
| D8-1 | medium   | `src/core/app/fit.rs:177`, `src/core/app/fit.rs:192`       | The lead is put back whatever the new row has before the char: a cursor on the indent of a continuation row (a wrapped item or quote) goes after a rewrap onto the end of the word before.    | DOC-4       | fixed   |
| D8-2 | medium   | `src/core/editor/reader_place.rs:31`                       | `find_line` matches one line by its text: a copy at the old number wins over the true line, and a deleted line takes a copy anywhere in the document, also hundreds of rows away.             | DOC-4       | fixed   |
| D8-3 | low      | `src/core/app/fit.rs:178`                                  | The other end of a selection has no lead: an other end on a bullet still moves into the text on a new wrap, and the selected text loses the bullet.                                          | DOC-4       | fixed   |
| D8-4 | low      | `src/core/app/files.rs:48`, `src/setup/state.rs:108`       | The `Place::At` restore has no lines and no lead: a cursor left on a bullet comes back on the text, and a file that changed while zendo was closed keeps the line number.                     | DOC-4       | skipped |
| D8-5 | low      | `src/core/editor/reader_place.rs:31`, `tests/document_text.rs:437` | `find_line` has no unit test, and two mutations of d2b that change the behavior pass the whole suite.                                                                                    | DOC-4       | fixed   |
| D8-6 | medium   | `src/text/markdown/blocks.rs:54` (5a6890b), `src/text/markdown/inline.rs:37`, `src/text/markdown/inline.rs:78` | A paragraph of many lines renders in quadratic time: 33 s for 4,000 lines (release). After 3b9013a, plain text is linear, but each mark char still copies the rest of the paragraph. | BUDGET-1    | fixed   |

### D8-1: the lead of a continuation row moves the cursor onto another word

`place_of` measures the lead on the row of the cursor: on the indent of a continuation row of an
item (`  mu nu xi …`) or on the bar of a continuation row of a quote (`│ mu nu …`), the text char
is `m` of `mu` and the lead is 2. After a new wrap, `mu` stands in the middle of a row, and
`put_back` subtracts 2 anyway. Probe (a list item of 24 words, the cursor at (4, 0) on the indent
of its second row, resize 70 → 110 → 90 → 130 → 70 columns): at HEAD the cursor goes to (3, 64),
`a` of `lambda`, and stays on it; at 6f7fc5b (before d2b) it goes to (3, 66) `mu` and back to
(4, 2) `mu`. The same for the quote. At col 1 (lead 1) it goes to the space before `mu`, and then
to `a` of `lambda`. `j` and `k` keep the column, so col 0 of a continuation row is a common place.
The first row of an item, a quote, a task box, a numbered item, a code row and a fence label keep
their place (probed). A table row keeps its border at a resize that does not change the table.

Suggested fix: put the lead back only over chars of decoration of the new row: subtract at most
the number of chars before the new column that have no source char (the align map of the row), so
that a char in the middle of a row gets no lead. Add a test: the cursor on the indent of a
continuation row, a resize, the cursor on the indent or on `mu`.

### D8-2: `find_line` takes a line with the same text, not the line

`find_line` returns the old number when the line there has the old text, and else the nearest line
with that text in the whole document. Probes with `External`:

- `same`, `mid`, `same`, the cursor on the second `same`; four lines added above: the line at the
  old number is the first `same`, so the cursor goes to row 7 (the first `same`), not row 11.
- Four items `- [ ] todo`, the cursor on the third; one line added above: on the first item.
- The cursor on `gamma`, `gamma` deleted, a paragraph `gamma` 200 paragraphs below: the cursor
  goes to row 407. At 6f7fc5b it stays on row 5 (`beta`, the next paragraph).
- A blank line in a fenced code block, lines added above: the cursor goes to the blank row
  between two new paragraphs, out of the code.
- The cursor line edited (`gamma` → `gamma ray`) and lines added above: the old number, `alpha`.

Repeated lines are common in notes: task items, table rows, `---`, code fences, blank code lines.

Suggested fix: map the line through the change of the text, not through one line: keep the old
lines of the document with the place (or their hashes), take the common prefix and suffix of the
old and new lines; a line in the prefix keeps its number, a line in the suffix moves by the
difference of the lengths, and a line in the changed middle is searched only in the new middle,
else it takes the start of the middle. Add tests of a repeated line and of a deleted line.

### D8-3: the other end of a selection on decoration still moves

`put_back` subtracts the lead from the cursor only; the other end gets its text char. Probe: the
selection from the bullet of `- the second item` (row 4, col 0) to `after`, resize 80 → 60: the
other end goes to (4, 2), and the selected text loses `• `. Not a regression; D6-4 for the other
end.

Suggested fix: keep a lead for each end (`lead: (usize, usize)`), with the rule of D8-1.

### D8-4: the restore of a place has no lines and no lead

`place_when_open` remembers `TextPlace::at(path, 0, cursor)`: `lines` is `(None, None)` and
`lead` is 0, and `LastDoc` keeps neither. On the first rows, `find_line` returns the old number and
the lead is 0. A cursor left on a bullet comes back on the first char of the text (D6-4 across a
restart), and lines that came above the cursor while zendo was closed (a pull, another session)
put it on another line (D6-2 across a restart). After the first rows, `place_of` makes a full
place, so a session goes on correctly.

Suggested fix: keep the text of the line and the lead in `LastDoc` (`#[serde(default)]`), or state
in the plan that the restore keeps only the line number and the text char.

### D8-5: test gaps of d2b

Mutations, each with `cargo nextest run` in a copy of HEAD:

- `find_line(src, line, None)` for the cursor: `a_new_text_keeps_the_cursor_on_its_line` fails.
- No lead in `put_back`: `a_cursor_on_a_bullet_keeps_it_after_a_resize` fails.
- Together, the whole suite passes (1637 of 1638; the one failure is
  `this_checkout_is_the_zendo_repo` of the copy): the other end found with no text
  (`back(a, None)`), `find_line` without the check of the line at the old number (an unchanged
  line next to an equal line moves to it at each new key), the lead with no check of the row
  (`if true`), and the moved place with its old line (`cursor: at.cursor`). The last two are close
  to equivalent: the next fit makes the place again from the rows, and a text char on another row
  gives a lead of almost 0.

The first two change behavior: a probe at HEAD shows that the other end moves with its line when
lines come above it (from row 5 to row 9). `find_line` is a public function with edge cases
(repeated lines, a blank line, an empty text, a number past the end) and has no unit test.

Suggested fix: add `src/core/editor/reader_place_tests.rs` with unit tests of `find_line`, and in
`tests/document_text.rs` a test of the other end after a new text with lines above it.

### D8-6: a long paragraph renders in quadratic time

Found in the fix review of b4d5ba5 (see Checks run). `join` called `is_rule` on the joined text
of the paragraph for each new line, and `is_rule` collected that text into a new string. Also
`emphasis` and `link` (`src/text/markdown/inline.rs`) collect the rest of the logical line into a
new `String` at a char that can start a mark, and `link` searches that rest for `](`, also when
there is none. `inline` gets the whole logical line, so a paragraph with a mark on each line
costs the number of marks times the length.

Suggested fix: `is_rule` stops at the first char that is no rule; `emphasis` and `link` take the
rest as a slice of the line (`&s[byte..]`), not as a copy; a search for a closing mark that found
none is not repeated for a later opening mark. Add a test of a long paragraph with marks on each
line.

## Checked, no finding

- 6f7fc5b: `saturating_add` in `shown_to_source` and the clamp of the scroll in `follow` are
  correct; without each, its test overflows (mutations: `+ col` fails
  `a_column_past_the_rows_maps_with_no_overflow`, no clamp fails
  `a_scroll_past_the_rows_follows_with_no_overflow`). The first test checks only that there is no
  overflow; an assertion of the result (the end of the line) would pin more.
- Other overflow paths of a broken state: a row past the rows gives the last group in
  `shown_to_source` (`unwrap_or(0)` for the row), `source_to_shown` clamps the line and the char,
  `Reader::put_back` saturates, `fit` clamps the row and the column. `keep_text_place` runs before
  `fit` and gets a broken cursor from `SetPlace`: it maps with no overflow. A broken `LastDoc.text`
  goes through `find_line` with no text (the last line) and `source_to_shown` (clamped).
  `Reader::wheel` (`scroll + n`, `row + n`) and `move_col` (`col + 1`) overflow only before the first
  fit, and no path sends them before it. `find_line` computes `at + d`, which overflows for `at`
  near `usize::MAX` with a text; the text comes only from `place_of`, with a line of the source, so
  no path reaches it. `checked_add` would make it safe.
- An empty new text: the cursor goes to row 3 col 0 with no panic.
- The anchor after a new text: it moves with its line (row 5 → row 9) and the selected text stays.
- Cost: on a note of 300 KB (10,526 rows), debug, mean of 50, the cursor in the middle: HEAD Tick
  1.54 ms, `j` 0.41 ms; 6f7fc5b (d2b reverted in the copy) Tick 1.57 ms, `j` 0.40 ms. The second
  map of `place_of` and the clone of the line cost nothing measurable. `find_line` scans the whole
  document once for each new text when the line is gone.
- AGENTS.md: the files and functions are inside the limits, clippy is clean, the version goes up in
  each commit, the tests name DOC-4 and FAIL-1.
- A table cell that wraps at a narrow width moves the cursor into the other cell (the cursor on the
  end of `alpha` at 90 → 40 → 90 columns ends on `one`). That is the mapping of `cursor_map` for
  wrapped cells, not of d2b.

## Fix review

Fix commits b4d5ba5, 6862777 (D8-3, D8-5, second round) and 3b9013a, 18872fd, ff5d75d, 56ac71d and ed5f425 (D8-6), each reviewed by a critic with a new context that did not write the fix.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D8-1 | `fit::decorated` (`src/core/app/fit.rs`): the lead goes back only when the new row has only non-alphanumeric chars before the place, at most as many as there are; test `a_cursor_on_the_indent_of_a_wrapped_item_keeps_its_word`. | code critic, new context | accepted | Probe again (24 words, resize 70 → 110 → 90 → 130 → 70): the cursor at (4, 0) on the indent goes to (3, 66) `mu` and back to (4, 2) `mu`; at (4, 1) the same; the quote continuation (`│ mu …`), the task continuation and a nested item continuation (`lambda`, (5, 0) → (4, 61) → (5, 4)) the same. First rows keep their place at every width: the quote bar (3, 0), the task box (3, 0), the text after the task box (3, 2), a nested bullet (4, 0). A numbered item `10.` shows `•` in the rows, so no digit is decoration; col 0, 1 and 2 of its first row keep their place. Back at 70 the cursor is on `mu`, not on the indent: the first fit with the cursor in the middle of a row makes the place again with a lead of 0. That is the behavior of 6f7fc5b, and the cursor keeps its word. `col - lead.min(decoration)` cannot underflow: `decoration <= before.len() <= col`. Mutation `let only = true;`: the new test fails, all else passes. |
| D8-2 | `Reader::text_changed` with `map_line` (`src/core/editor/reader_place.rs`, the Myers diff of `similar`), called by `Writer::hold` for a new text of the same document; the text of the lines left `TextPlace`; unit test `a_line_goes_through_a_change_of_the_text`. | code critic, new context | accepted | The five probes again, with `External`: the second `same` goes to row 11 (the second `same`); the third `- [ ] todo` to row 7 (the third); a deleted `gamma` to row 7, `delta`, the next paragraph (was row 407); the blank code row to row 9, the blank row in the code; `gamma` edited to `gamma ray` with lines above to row 11, `gamma ray`, col 2. `capture_diff_slices` emits `Replace` ops (`Compact` over `Replace` in `similar` 3.2.1), so a changed block keeps the offset. Cost (306 KB note, 14,001 lines, release, one diff): same text 54 µs, one line added 45 µs, every second paragraph changed 1.5 ms, the whole text changed 5.3 ms, the paragraphs reversed 44 ms (debug: 0.7 ms, 0.8 ms, 23 ms, 59 ms, 380 ms). The `External` itself costs 39 to 57 ms in release on that note, so the diff adds little; the same text returns before the diff; with a selection the diff runs twice, once for each end. The view mapped is `self.view`, the view of the note pane, not `view_mut` (the float). Paths: the hold of `fit` and `rebase` (the library, a write of zendo, `external` in read mode) go through `hold`; in write mode `hold` returns. `keep_saved` trims only the end, so the lines before keep their numbers; `StartOn` takes the text that read mode shows; neither needs the map. The end of write mode with `finish_write` places the read cursor on the write cursor (`Place` forgets the place). One end of write mode has no `cursor_to_read`: `alt-/` in write mode, a `?` question, `enter` (`src/core/app/find.rs:197`); there the read cursor keeps its place of before write mode, not mapped through the edits (read from the code, not probed; the same at 6f7fc5b, so not a defect of this fix). Mutations: no offset in a changed block fails the unit test and `a_new_text_keeps_the_cursor_on_its_line`; no mapping at all fails `a_new_text_keeps_the_cursor_on_its_line`; the cursor moved by the difference of the lengths with no diff passes the whole suite, because only the unit test sees a repeated or deleted line (`map_line` is tested; `text_changed` calls it). |
| D8-3 | `lead: (usize, usize)`, the other end through `decorated` with `at.lead.1`. | code critic, new context | rejected | The behavior is right: the selection from the bullet of `- the second item` (4, 0) to `after`, resize 80 → 60: the other end stays at (4, 0). No test covers it: the mutation `back(a, 0)` for the other end passes the whole suite (1639 of 1640, the one failure is `this_checkout_is_the_zendo_repo` of the copy). Change: add the test of D8-5 below; it also covers this end. |
| D8-4 | None; the progress note says that a start knows no old text. | code critic, new context | accepted as skipped | The restore keeps the line number and the text char; the lead and a change while zendo was closed are lost across a restart only. The old text is not in the state, and keeping it there costs a copy of the note in the state for a rare case. See Follow-up. |
| D8-3 | Test `the_other_end_on_a_bullet_goes_with_its_item` (`tests/document_text.rs`, 6862777): a selection from the bullet of `- the second item` to `after`, `External` with four lines above, resize 80 → 60; the other end on the row of `second`, col 0. | code critic, new context | accepted | The test fails for the mutation `back(a, 0)` for the other end in `put_back` (col 2, not 0) and for the mutation `(lead(cursor, text), 0)` in `place_of` (the lead of the other end not measured); it passes on 6862777 and on HEAD (3b9013a). It asserts the row and col 0 and not the selected text with `• `; col 0 on the row of the item is the bullet, so that is enough. |
| D8-5 | `src/core/editor/reader_place_tests.rs` with `a_line_goes_through_a_change_of_the_text`; `a_cursor_on_the_indent_of_a_wrapped_item_keeps_its_word`. | code critic, new context | rejected | The unit test covers `map_line`: repeated lines, a deleted line, an edited line after added lines, an empty text. The four mutations of the review again (on the new code): the other end not mapped (`(line, col)` in `text_changed`) and no lead for the other end both pass the whole suite; no offset in a changed block fails the unit test and `a_new_text_keeps_the_cursor_on_its_line`; the lead with no check of the row fails the new test. The suggested test of the other end after a new text with lines above it is not there. Change: one test in `tests/document_text.rs`: a selection from the bullet of an item to a line below it, `External` with lines added above, then a resize; assert the other end on the bullet of the same item (row and col 0) and the selected text with `• `. It kills both survivors. |
| D8-5 | Second round: the test of D8-3 above (6862777). | code critic, new context | accepted | Both survivors are dead now: the other end not mapped through the diff (`(line, col)` in `text_changed`) fails the new test (the other end on an empty row, row 5 of the old text), and no lead for the other end fails it (col 2). Whole suite on HEAD: 1641 of 1642 pass; the one failure is `this_checkout_is_the_zendo_repo` of the copy. |
| D8-6 | 3b9013a: `join` appends the line in place; `is_rule` stops at the first char that is no rule; `emphasis` and `link` return `None` at once for a char that is not `` ` ``, `*`, `<`, `_` or `[`; test `a_long_paragraph_renders_in_linear_time` (`src/text/markdown/mod_tests.rs`). | code critic, new context | rejected | Correct, and the plain case is fixed: the external change of a one-paragraph note of 4,000 lines (one line added at the top, release) takes 6.4 ms in place of 33 s (1,000 lines 1.7 ms, 2,000 lines 3.4 ms); open 3.2 ms. The behavior is unchanged: `emphasis` matches only at `` ` ``, `*` (`***`, `*x*`, `**`), `<` (`<u>`) and `_`, `link` only at `[`; a differential test against the old functions in the copy (300,000 random strings over `` ` * _ < u > / [ ] ( ) # é \ ``, 500,000 for `is_rule`, 200,000 random line lists for `join` with marks, hard breaks, quotes, fences, front matter) finds no difference. `is_rule` gives the old answers for `---`, `- - -`, `***`, `__`, `-`, `--x`, `-*-`, tabs and the empty string (`n` counts only to the first mismatch, and then the answer is false anyway). The join text is the same: trailing spaces are trimmed before the space, the quote join strips `>` as before. The test fails with the old `is_rule` (9.4 s, debug) and passes with the old `format!` join (95 ms): the copy of the join was not the cost. Still quadratic with marks: `render` of a paragraph with one mark per line, release, 1,000 / 2,000 / 4,000 / 8,000 lines: `` `code` and **bold** `` 46 ms / 186 ms / 718 ms / 2.8 s; `a * b * c` 31 ms / 137 ms / 500 ms / 2.0 s; `snake_case a < b` 57 ms / 245 ms / 925 ms / 3.7 s; `[x] and [y]` 28 ms / 115 ms / 460 ms / 1.9 s. The external change of the note with `` `code` `` and `**bold**` on 4,000 lines takes 752 ms. The cause is `let rest: String = chars[i..].iter().collect()` at each mark char (`inline.rs:37`, `inline.rs:78`). Probe in the copy: with `rest` as a slice `&s[byte..]` (a byte offset kept beside `i` in `inline`), the same differential test passes and the four cases at 8,000 lines take 27 ms, 13 ms, 7 ms and 397 ms; the last stays quadratic because each `[` with no `](` after it searches to the end of the paragraph. Change: take `rest` as a slice, remember a search for `](` (and for the other closers) that found none, and add a test of a long paragraph with marks on each line (`` `code` ``, `**bold**`, `a * b`, `snake_case`, `[x]`). |
| D8-6 | Second round, 18872fd: `inline` builds a `Text` (the line, its chars, the byte of each char, and the closing marks known to be missing from a byte on); `emphasis` and `link` take the rest of the line as a slice and look for a closing mark with `Text::find`, which returns `None` at once for a mark missing from an earlier byte; test `a_long_paragraph_with_marks_renders_in_linear_time` (`src/text/markdown/mod_tests.rs`, four kinds of marks on 4,000 lines, 3 s each). | code critic, new context | rejected | The code is correct. Every offset means the same as before: `find(i, from, mark)` returns the byte in `rest` (`from` plus the offset in `s[byte(i) + from..]`), so the old `1 + end`, `3 + end`, `2 + end`, `2 + end` (the char after the closing `_`) and `close + end` become `end`, `end + 1` and `rest[..end + 1]`; `from` is always on a char boundary (it follows an ASCII mark, or it is the byte of `](`). The early `None` for a char that is no mark start is what the old branches did. The memo is right: a mark missing from byte b is missing from every later byte, the check is `at <= start`, and each call of `inline` (also the recursion on `inner`) makes its own `Text`; for one mark the starts only grow with `i`, so the memo holds at most one entry per mark (the mutation `at >= start` is equivalent for that reason). Differential test against `inline` of 6862777 (before 3b9013a), release: 1,000,000 random strings of up to 40 pieces, half over single chars (`` ` * _ < u > / [ ] ( ) é 日 🎉 a b # \ x `` and space), half over tokens (`***`, `**`, `<u>`, `</u>`, `[[`, `]]`, `](`, `snake_case`, ` _x`, `*a`, non-ASCII); 611,126 of them give a styled span; no difference. The test is sharp: a memo that ignores the mark fails it at once. Time, `render`, release, 4,000 / 8,000 / 16,000 lines: `` `code` and **bold** `` 13 / 22 / 45 ms; `a * b * c` 5 / 10 / 20 ms; `snake_case a < b` 4 / 10 / 23 ms; `[x] and [y]` 4 / 7 / 15 ms; a paragraph of `[` with no `](` 2 / 4 / 8 ms; `***` on each line 3 / 6 / 12 ms; one unclosed `***` at the top 2 / 4 / 9 ms; `<u>` with no `</u>` 5 / 10 / 21 ms; `[x] ( ]` 4 / 8 / 15 ms; `_a_b` 3 / 5 / 9 ms: linear. The test catches the old code: with `inline.rs` of 6862777 it fails (90.6 s for the first case, debug), with `inline.rs` of 3b9013a it fails (8.5 s). At HEAD it takes 0.24 s for all four cases (debug). Gap: the memo has no test. The mutation `let missing = false && …` (the memo off) passes the whole suite (1644 of 1645 with two probes, the one failure is `this_checkout_is_the_zendo_repo` of the copy): the test takes 0.83 s in place of 0.24 s. With the memo off the render is quadratic again: `[x] and [y]` 104 ms / 413 ms / 1.4 s, `[x] ( ]` 45 / 177 / 570 ms (release, 4,000 / 8,000 / 16,000 lines); in debug `[x] and [y]` takes 0.63 s at 4,000 lines and 8.9 s at 16,000 lines, against 44 ms and 183 ms at HEAD. Residual, low: a search that finds `](` is not remembered, so a paragraph with `[` on each line and one `](` at its end with no `)` after it stays quadratic: 26 ms / 104 ms / 353 ms (release, 4,000 / 8,000 / 16,000 lines); the same shape appears while the user types `[text](` at the end of a long paragraph. Change: add a case to the test that fails with the memo off, for example `[x] and [y] {n}` on 16,000 lines with the limit of 3 s (183 ms at HEAD in debug, 8.9 s with the memo off). Optional: remember where `](` was found (a start between the start of that search and the found byte gets the same byte), which makes the trailing `](` linear too. |
| D8-6 | Third round, ff5d75d: `Text::find` keeps the last search of each closing mark, `(mark, from byte, next byte or none)`, and a later search from a byte at or after `from` takes its answer when the next byte is none or not before the new start; the test adds `[x] and [y] {n}` on 16,000 lines and the same on 8,000 lines with `[last](` at the end, 3 s each. | code critic, new context | rejected | The code is correct. The reuse rule holds: the entry says that the first occurrence at or after `from` is `next`, so no occurrence starts in `[from, next)`, and for a start in `[from, next]` the first occurrence at or after it is `next` (`n >= start` includes an occurrence at the start); `None` means none at or after `from`, so none after a later start. `retain` keeps one entry per mark. Each mark is searched with a fixed `from` (`` ` ``, `*`, `_` 1, `***`, `</u>` 3, `**` 2, `]]`, `](` 0), and `)` from the byte of the `](` found from `i`, which does not go back as `i` grows; so for one mark the starts do not go back, a miss starts after the end of the last search, and the searches of one mark scan disjoint ranges: linear over the line. `inline` on `inner` makes its own `Text`. Differential test against `inline` of 6862777, release: 1,000,000 random strings (the alphabets of the second round, plus the tokens `[`, `[x](`, `[x]`, `x)`, `*`, `_`, and one string in ten of up to 200 pieces, so that one entry is used many times); 683,863 give a styled span; no difference. Time, `render`, release, 4,000 / 8,000 / 16,000 lines: `` `code` and **bold** `` 13 / 22 / 50 ms; `a * b * c` 5 / 10 / 24 ms; `snake_case a < b` 4 / 10 / 24 ms; `[x] and [y]` 4 / 7 / 20 ms; `[` with no `](` 2 / 4 / 8 ms; `[x] ( ]` 3 / 8 / 20 ms; `<u>` with no `</u>` 4 / 9 / 25 ms; the residual case, `[` on each line and one `](` at the end with no `)`, 2 / 4 / 10 ms (was 26 / 104 / 353 ms); `[x] and [y]` with `[last](` at the end 4 / 9 / 22 ms; `[a](b` on each line 2 / 5 / 10 ms; `[` with `](x` at the end 2 / 4 / 11 ms; `[[` with `]` at the end 2 / 4 / 11 ms; `] [ (` with `](` at the end 3 / 8 / 18 ms: linear. The memo off (`let known = None`) fails the test: the case of 16,000 lines takes 8.0 s (debug). Gap: the found memo has no test. The mutation `next.is_none()` in place of `next.is_none_or(|n| n >= start)` (only a missing mark remembered, the rule of 18872fd) passes the test: 2.57 s for the whole test in three runs, against 0.47 s at HEAD (debug); the case with `[last](` is quadratic but at 8,000 lines stays under the limit of 3 s, and on a faster machine farther under it. The progress note says 9.6 s with the memo off; that is the whole memo, not the found part. Change: take 16,000 lines for the case with `[last](` (it can replace the case with no end, which it covers: with the whole memo off it is quadratic too); quadratic growth from 2.1 s at 8,000 lines gives about 8 s with the found memo off, against about 0.2 s at HEAD. Not checked: the new number with that change (the disk of the build machine went above 85% during this review, so no further build was made). |
| D8-6 | Fourth round, 56ac71d: the test runs `[x] and [y] {n}` on 16,000 lines with `[last](` at the end, in place of the two cases of ff5d75d (16,000 lines with no end, 8,000 lines with `[last](`). No change of code. | code critic, new context | rejected | The found memo is pinned now: at HEAD the whole test takes 0.45 s (debug, three runs); the whole memo off (`let known = None`) fails it (the case takes 9.2 s), and the found part off (`next.is_none()`) fails it (9.2 s). Gap: the case with no end is gone, and the missing part of the memo has no test now. The mutation `next.is_some_and(\|n\| n >= start)` in place of `next.is_none_or(\|n\| n >= start)` (only a found mark remembered) passes the test (1.09 s): the input has one `](` at the end, which the found memo answers, and only one `)` search, so no miss repeats; the first loop with `[x] and [y]` on 4,000 lines is quadratic but under 3 s. With that mutation the render is quadratic again: `[x] and [y] {n}` on 16,000 lines with no end takes 9.2 s (debug), against 0.19 s at HEAD. The replacement was the suggestion of the previous round, and that suggestion was wrong: the case with `[last](` covers the whole memo, not each part of it. Change: put the case with no end on 16,000 lines back beside the case with `[last](` (a loop over the two ends, as in ff5d75d, both on 16,000 lines); it adds about 0.2 s. Clippy is clean (no one-element loop). |
| D8-6 | Fifth round, ed5f425: the test runs `[x] and [y] {n}` on 16,000 lines twice, in a loop over two ends: no end, and `[last](` (a `](` with no `)`), 3 s each. No change of code. | code critic, new context | accepted | Each part of the memo is pinned now, each by its own case. At HEAD the whole test takes 0.62 to 0.64 s (debug, three runs). The whole memo off (`let known = None`) fails it (9.8 s for the whole test). The found part off (`next.is_none()`) fails the case `[last](` (9.0 s). The missing part off (`next.is_some_and(\|n\| n >= start)`) fails the case with no end (8.9 s). The limit of 3 s is about 5 times the time at HEAD and about a third of the time of each mutation. The loop has two elements, so clippy has no one-element loop; clippy is clean. |

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D8-4 | A start has no old text to map the line through, and the lead across a restart is a rare case; the restore keeps the line number and the text char. | `.agents/handoffs/tea-architecture/progress.md` (the line of review part 8); state it in the plan of step 6.1 (d) before the handoff goes. |

## Checks run

- `cargo clippy --all-targets -- -D warnings` in a copy of HEAD: clean.
- `cargo nextest run` in the copy: 1637 of 1638 pass; `this_checkout_is_the_zendo_repo` fails in a
  copy, as expected.
- Mutations of the copy (above), probes in a scratch test file of the copy, and the probes again
  with the source of d2b reverted (6f7fc5b).

Checks of the fix, in a copy of HEAD (b4d5ba5) at `/data0/tmp/critic-s0-d8`:

- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo nextest run`: 1639 of 1640 pass; `this_checkout_is_the_zendo_repo` fails only because the
  copy is not the repository. `cargo test --doc`: passes.
- `.githooks/commit-msg` on the message of b4d5ba5: passes. The version goes from 0.139.216 to
  0.139.217. `fit.rs` 239 lines, `reader_place.rs` 89, `writer.rs` 251.
- Mutations (unit tests and `tests/document_text.rs`, the survivors again with the whole suite):
  see the Fix review.
- Probes in a scratch test file of the copy: rewraps of items, quotes, task items, numbered and
  nested items; `External` with repeated, deleted, blank and edited lines; the other end on a
  bullet; the time of `External` and of the diff on a note of 306 KB.
- Outside this fix (older than 2026-11-12, `5a6890b`): a change of a file of one long paragraph is
  quadratic. An `External` of a note of N lines with no blank line (one line added at the top)
  takes, in release, 2.0 s for 1,000 lines and 8.3 s for 2,000 lines, also with `text_changed`
  turned off; 33 s for 4,000 lines. The stack is in `Kept::update` → `blocks::join`, which calls
  `is_rule` on the joined text of the paragraph for each new line
  (`src/text/markdown/blocks.rs:54`). Opening the same note takes 2 to 6 ms. Reported to the
  caller as a new point.

Checks of the second round, in a copy of HEAD (3b9013a) at `/data0/tmp/critic-s0-d85`:

- `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run --no-fail-fast`: 1641 of
  1642 pass; `this_checkout_is_the_zendo_repo` fails only because the copy is not the repository.
  `cargo test --doc`: passes.
- `.githooks/commit-msg` on the messages of 6862777 and 3b9013a: passes. The versions go from
  0.139.217 to 0.139.218 and 0.139.219. `blocks.rs` 126 lines, `inline.rs` 122.
- Mutations of D8-3 and D8-5 (above), with `cargo nextest run --test document_text`.
- A differential test of the new `is_rule`, `join` and `inline` against the code of 3b9013a^, and
  timings of `render` and of `External` in release (above).

Checks of the third round, in a copy of HEAD (18872fd) at `/data0/tmp/critic-s0-d86`:

- `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run --no-fail-fast`: 1642 of
  1643 pass; `this_checkout_is_the_zendo_repo` fails only because the copy is not the repository.
  `cargo test --doc`: passes.
- `.githooks/commit-msg` on the message of 18872fd: passes. The version goes from 0.139.219 to
  0.139.220. `inline.rs` 159 lines.
- A differential test of `inline` against the code of 6862777, the timings of `render` in release
  and in debug, and the mutations (the memo off, the memo without the mark, `at >= start`, the
  `inline.rs` of 6862777 and of 3b9013a back): see the Fix review.

Checks of the fourth round, in a copy of HEAD (ff5d75d) at `/data0/tmp/critic-s0-d86b`:

- `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run --no-fail-fast`: 1642 of
  1643 pass; `this_checkout_is_the_zendo_repo` fails only because the copy is not the repository.
  `cargo test --doc`: passes. The test `a_long_paragraph_with_marks_renders_in_linear_time` takes
  0.47 s (debug).
- `.githooks/commit-msg` on the message of ff5d75d: passes. The version goes from 0.139.220 to
  0.139.221. `inline.rs` 161 lines.
- A differential test of `inline` against the code of 6862777, the timings of `render` in release,
  and the mutations (the memo off, the found memo off): see the Fix review.

Checks of the fifth round, in a copy of HEAD (56ac71d) at `/data0/tmp/critic-s0-d86c`:

- `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run --no-fail-fast`: 1642 of
  1643 pass; `this_checkout_is_the_zendo_repo` fails only because the copy is not the repository.
  `cargo test --doc`: passes. The test `a_long_paragraph_with_marks_renders_in_linear_time` takes
  0.45 s (debug).
- `.githooks/commit-msg` on the message of 56ac71d: passes. The version goes from 0.139.221 to
  0.139.222.
- The mutations (the whole memo off, the found part off, the missing part off) and a probe of the
  case with no end on 16,000 lines: see the Fix review.

Checks of the sixth round, in a copy of HEAD (ed5f425) at `/data0/tmp/critic-s0-d86d`:

- `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run --no-fail-fast`: 1642 of
  1643 pass; `this_checkout_is_the_zendo_repo` fails only because the copy is not the repository.
  `cargo test --doc`: passes.
- `.githooks/commit-msg` on the message of ed5f425: passes. The version goes from 0.139.222 to
  0.139.223. `mod_tests.rs` 193 lines.
- The mutations (the whole memo off, the found part off, the missing part off), with the case that
  fails each: see the Fix review.

Status: D8-1, D8-2, D8-3, D8-5 and D8-6 are fixed, D8-4 is skipped.
