---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, plan step 6.1 (d) part d1: 753578d (the read cursor as a place in the text), and its fixes 79f6c1c, 64f9411, 99b9348 and 71f4548"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 6, the read cursor as a place in the text (753578d)

The review covers plan step 6.1 (d) part d1 (DOC-4): the reader keeps a `TextPlace` (document,
key of the rows, cursor and anchor as source line and char), and `fit::keep_text_place` puts the
cursor and the anchor back with `PutBack` when the key of the rows changes for the same document,
else remembers the place of the cursor. A resize now keeps the cursor on its word, and the cost per
message stays small. But `PutBack` also overrides a cursor that the same update placed: after `i`,
an edit and `esc`, the read cursor goes back to where it was before write mode.

The fix review of 79f6c1c accepts the fixes of D6-1, D6-3 and D6-5, and the skip of D6-2 and
D6-4 to part (d2) of the plan. It finds two new low defects of the fix: a placement on the
remembered rows position counts as no move (D6-6), and an anchor on a head row still goes to the
body (D6-7). The fix review of 64f9411 accepts the fixes of D6-6 and D6-7. It finds two new low
defects: a message that does not move the cursor also forgets its place, so the chat that `+` or
`a` opens moves the cursor to another word (D6-8, a regression of 64f9411), and a cursor that `fit`
clamps looks moved, so the next new rows keep its row number (D6-9, since 79f6c1c). The fix review
of 99b9348 accepts the fixes of D6-8 and D6-9. It finds one new low gap: no test of the suite
covers the change of the other end in the place (`Reader::anchor_changed`), so a mutation that
brings the selection back after `+` passes (D6-10). The fix review of 71f4548 accepts the test of
D6-10, so each finding has an outcome.

## Scope

Reviewed: `src/core/app/fit.rs` (`keep_text_place`), `src/core/editor/reader.rs` (`TextPlace`,
`remember`, `put_back`), `src/core/editor/read.rs`, `src/core/app/cursor_map.rs` (the maps that
the commit uses), the callers that place the read cursor (`files.rs`: `place_when_open`,
`finish_write`, `open_file`; `read.rs`; `mouse.rs`; `version.rs`: the peek), the acceptance test
`the_cursor_stays_on_its_symbol_after_a_resize`, the docs change and the version bump.

Not reviewed: the float (the screen behind it runs the same `fit_screen`; no probe), and a recap or
review that shows or hides (no probe; the rows of the source lines include the head rows
(`with_head`), so the body maps right by reading; the head rows are D6-3).

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| D6-1 | high     | `src/core/app/fit.rs:159` | `PutBack` overrides a read cursor that the same update placed in the new rows: `esc` after an edit (or after a resize in write mode), `open_file` of the open document from write mode with an edit (`ToTop`), and `j` that ends a peek. | DOC-4 | fixed |
| D6-2 | medium   | `src/core/app/fit.rs:162` | A new text of the same document (a change from outside, a peek with `m`/`u`) puts the cursor on the same line number, not on the same symbol. | DOC-4 | skipped |
| D6-3 | low      | `src/core/app/cursor_map.rs:31` | A cursor on a head row (title, date and tags, the blank under them, a recap or review) goes to the first row of the body at each change of the key. | DOC-4 | fixed |
| D6-4 | low      | `src/core/app/cursor_map.rs:28` | A cursor on a char of decoration moves on the first resize: a bullet, a quote bar, the indent of code, a table border, a blank row before a table; one case moves it to another row. | DOC-4 | skipped |
| D6-5 | low      | `tests/document_text.rs:213` | No test covers the anchor of `PutBack`: `anchor: None` in its place passes the whole suite. | DOC-4 | fixed |
| D6-6 | low      | `src/core/app/fit.rs:160` | (Found in the fix review of 79f6c1c.) A cursor that the update placed on the same rows position as the remembered one counts as not moved: `esc` with the write cursor on that position, after an edit that shifts the lines above by another count than the rows, puts the read cursor back by line number on another line. | DOC-4 | fixed |
| D6-7 | low      | `src/core/app/fit.rs:166` | (Found in the fix review of 79f6c1c.) An anchor on a head row goes to the first row of the body at a change of the key: only the cursor keeps its head row. | DOC-4 | fixed |
| D6-8 | low      | `src/core/editor/read.rs:57` | (Found in the fix review of 64f9411.) `Select`, `Unselect` and `ToggleSelect` do not move the cursor, but forget its place. `+` or `a` with no selection sends `Unselect` and opens the chat in one update: the note gets narrower, and the cursor keeps its rows position, on another word. 79f6c1c kept the word. | DOC-4 | fixed |
| D6-9 | low      | `src/core/app/fit.rs:160` | (Found in the fix review of 64f9411; the code is from 79f6c1c.) `keep_text_place` remembers the place before `view_mut().fit` clamps the cursor, so a clamped cursor no longer equals `at.shown`: the next new rows keep its rows position, not its symbol. | DOC-4 | fixed |
| D6-10 | low     | `tests/document_text.rs:316` | (Found in the fix review of 99b9348.) No test of the suite covers `Reader::anchor_changed`: with its body taken out, or with its `None` arm as `{}`, the whole suite passes. Then `+` or `a` with a selection removes the anchor, but the place keeps the old other end, and `PutBack` in the same update (the chat narrows the note) puts the selection back. | DOC-4 | fixed |

### D6-1: `PutBack` overrides a cursor placed in the same update

`keep_text_place` takes the `Some` branch whenever `at.key != shown.key`, whatever the update did to
the cursor. Each path below sets the cursor in the new rows, and `PutBack` then moves it back to
the place that the reader remembered before:

- `finish_write` calls `cursor_to_read`, which places the read cursor from `fit::shown` (the new
  rows). `at` is the place from before write mode (`keep_text_place` does not run in write mode).
  An edit changes the held text, so the key changes. Probe: cursor on `first`, `i`, the editor
  cursor to `third` (line 6), type `X`, `esc`: the read cursor is on row 3 `first paragraph`, col 2
  (its place before `i`), not on `thiXrd`. Without an edit the cursor goes to the right place,
  because the key stays the same. A resize in write mode has the same effect, also without an edit.
- `open_file` of the open document from write mode with an edit: `ToTop` puts the cursor on row 0,
  and `PutBack` puts it back on row 5 `Zbeta`.
- `j` that ends a peek (`m` held, then `j`; real git repository): `peek_end`, then `j` moves the
  cursor from row 9 to row 10 of the held rows, then the key (of the peek) differs and `PutBack`
  puts it back on row 9. The `j` is lost; only the second `j` moves.

The same holds for `place_when_open` (`Jump`, `SetPlace`), a click, or `ToStart` in an update that
also changes the key of the same document.

Suggested fix: keep in `TextPlace` the position in the rows that `Remember` and `PutBack` gave the
cursor and the anchor. In `keep_text_place`, put back only when the reader's cursor and anchor
still are at that position. Otherwise the update placed them in the current rows: remember their
place from those rows. Add a test of `i`, an edit, `esc` (the cursor on the char of the write
cursor) and of a `j` that ends a peek.

### D6-2: a new text keeps the line number, not the symbol

`PutBack` maps the old source line and char into the new text as they are. When lines come or go
above the cursor, the line number names another paragraph. Probe: the cursor on `gamma`, then
`External` inserts `new one`, a blank, `new two`, and a blank above `alpha`: the cursor is on
`alpha`. Peek probe: the cursor on `gamma` of the disk text (one paragraph more than `main`), `m`:
the cursor is on `delta` of `main`. This is not a regression: the row was kept before this commit,
and these probes give the same symbol either way. But the commit message and the comment of
`keep_text_place` claim the place in the text also for "another text". In a worktree session the
peek note has another path (`cfg.root` joined with the relative path), so there the `None` branch
keeps the row: the two sessions behave differently.

Suggested fix: map the place through the change of the text: align the old and the new lines (as
`crate::text::align` does for one group) or take the position transform of the external operation
of the loglet. Else state in DOC-4's spec or the plan that d1 covers a new wrap only (width and
head), and keep the row for a new text.

### D6-3: a cursor in the head goes to the body

`shown_to_source` returns `(0, 0)` for a row above the first source line, and `source_to_shown`
maps line 0 (the title, which read mode shows in the head) to `rows[0]`, the first row of the body.
Probes: the cursor on row 0 `A` (the title), resize: row 3 `w0 w1 …`. The same for the date and
tags row and the blank under the head, in markdown and in a code file (`a.rs`, row 0 `a.rs` → row 3
`fn main() {`). A recap or a review that shows or hides changes the key, so a cursor on a recap row
also jumps to the body.

Suggested fix: when the cursor row is above the first body row, keep a head place (the head row and
the char), and put it back on the same head row while it exists; else on the first body row.

### D6-4: a cursor on decoration moves on the first resize

The round trip `source_to_shown(shown_to_source(p))` is not the identity on chars that the source
does not have. Probe at widths 120 → 70 → 120, three cycles, three columns of each row: 33 of 38
rows moved at least once. Except the head rows (D6-3): a bullet `•` col 0 → col 2; a quote bar
col 0 → col 2; the code fence label ` rust` col 0 → col 1, code col 0 → col 2; each table border
row, any col → col 37 (the end of the border); a cell row col 19 (`│`) → col 37; a cell row col 37
→ row 18 col 37 (the bottom border, another row); the blank row before the table → row 14 col 37.
After the first cycle each position is stable, so the cursor does not walk on its own over several
updates. A resize that changes nothing in the source still moves the cursor.

Suggested fix: when the cursor is on a char that has no source char (a decoration), keep its offset
from the nearest source char in the row and add it back, clamped to the row; or keep the row and
the column for a key change that keeps the text and the width of that block. At least add a test
of a table row.

### D6-5: the anchor of `PutBack` has no test

The acceptance test checks only the cursor. A probe shows that the anchor works: a selection from
`w1` to `w41` keeps the same text after a resize. But the mutation `anchor: None` in `PutBack`
(`fit.rs:163`) passes `cargo nextest run` (1624 of 1625 pass, the one failure is
`this_checkout_is_the_zendo_repo` of the copy). The commit message claims the selection.

Suggested fix: add to `tests/document_text.rs` a test that selects across a wrapped paragraph,
resizes, and checks that the selected text is the same.

### D6-6: a placement on the remembered rows position counts as no move

`keep_text_place` (79f6c1c) tells a cursor that the update placed from one that it did not by the
rows position: `at.shown == (cursor, anchor)`. A placement that lands on that position by chance
is put back. Probe: `# A`, `aaa`, `bbb`, blank, `short`, blank, `target line`; the read cursor on
row 7 col 2 (`target line`, source line 7); `i`; the editor cursor to line 2, `Enter` after `aaa`
(read mode now shows `aaa` and `bbb` as two paragraphs: the lines below shift by 1 and the rows
by 2, so `short` moves from row 5 to row 7); the editor cursor to `short` col 2 (line 6); `esc`.
`cursor_to_read` places the read cursor on row 7 col 2 (`short`), the remembered position, so
`PutBack` maps the old source line 7 into the new text: row 8, the blank row under `short`. With
the fix of D6-2 it would go to `target line`, still not to the write cursor.

Suggested fix: let the reader say that the cursor moved, not its position: each placement message
of the reader (`Place`, `Jump`, `SetPlace`, `ToStart`, the moves, `Select`, `Unselect`) clears the
place (`at = None`) or counts a move that `TextPlace` keeps; `PutBack` keeps it. At least
`finish_write` drops the place of before write mode. Add a test of the probe above: after `esc`
the read cursor is on `short`.

### D6-7: an anchor on a head row goes to the body

79f6c1c keeps a cursor on a head row on its row (`in_head`), but the anchor goes through
`shown_to_source` and `source_to_shown` as before. Probe: the cursor on row 0 (the title),
`Select`, the cursor to row 4 col 3; resize from 100 to 60 columns: the anchor is on row 3 col 0,
the first row of the body; the title, the date and the blank row are no longer selected.

Suggested fix: keep the anchor on its head row the same way as the cursor (a flag for the anchor
too, or a head place as a row and a char), and add the check to
`the_selection_and_the_head_keep_their_places_after_a_resize`.

### D6-8: a message that does not move the cursor forgets its place

64f9411 forgets the place on each message of the reader but `Remember`, `PutBack` and
`KeepScreenRow`. `Select`, `Unselect` and `ToggleSelect` change only the anchor, and `Wheel`,
`MoveRows` or `MoveCol` at an end of the rows change nothing. When such a message comes in the same
update as new rows, the `None` branch takes the cursor's rows position in the new rows. Real
paths: `add_to_chat` (`+`) and `ask_about_selection` (`a`) send `Unselect`, then `open_panel`
opens the chat and the note gets narrower; `start_say` (`ctrl-shift-s`) does the same (by reading,
no probe). Probe: screen 90 columns, a paragraph of 80 words, the cursor on `w42` (row 5 col 8),
no selection, `+`: the cursor is on (5, 8), now `w27`. The same for `a`. With the `forget_place`
call taken out (as 79f6c1c), both stay on `w42`. With a selection, 79f6c1c also lost the word (the
anchor changes, so `at.shown` differs), and 64f9411 too. The relative moves that do not move do not
come with new rows in one update; no path found.

Suggested fix: forget the place only where the cursor gets a new place: the placements (`Place`,
`Jump`, `SetPlace`, `ToTop`, `ToStart`) always, the relative moves when the cursor changed. For
`Select`, `Unselect` and `ToggleSelect`, change only the anchor of the place: `None`, or the place
of the cursor (`anchor = Some(cursor)`, `shown.1`, `in_head.1 = in_head.0`). Add a test: `+` with
no selection and with a selection, at a width where the chat makes the note narrower; the cursor is
on the same word.

### D6-9: a cursor that `fit` clamps looks moved

`fit_screen` calls `keep_text_place` before `view_mut().fit`, which clamps the row and the col to
the rows. A cursor placed past the end of a row (`Jump` and `ToTop` keep the col; `Wheel` past the
last row) is remembered unclamped, then clamped with no message. At the next new rows
`at.shown != (cursor, anchor)`, so the place is made again from the rows position. Probe: a
paragraph of 80 words, `short`, `end`; the cursor on the paragraph col 40, `Jump` to `short`: the
cursor is on (9, 4) after the fit; resize 100 → 60: (9, 0), a blank row, not `short`. The same at
79f6c1c (the compare comes from there).

Suggested fix: since 64f9411 every message forgets the place, so the compare `at.shown == (cursor,
anchor)` guards only the clamp of `fit`. Drop it (probe: with it dropped, the probe passes and all
tests of `tests/document_text.rs` pass, including `esc_after_an_edit_keeps_the_place_of_write_mode`;
the whole suite not run), or remember the place after the fit. Add the probe as a test.

### D6-10: the change of the other end in the place has no test

99b9348 makes `Select`, `Unselect` and `ToggleSelect` change only the other end of the place
(`Reader::anchor_changed`). The new test `the_cursor_keeps_its_word_when_the_chat_opens` presses
`+` with no selection: `Unselect` then finds no anchor in the place, so `anchor_changed` changes
nothing. Mutations: `anchor_changed` that returns at once, or its arm `None => {}`: `cargo nextest
run` passes (all but `this_checkout_is_the_zendo_repo` of the copy). With the second, a probe of
`+` with a selection from `w10` to `w42` at 90 columns ends with the anchor on (3, 30): the chat
narrows the note in the same update, `PutBack` maps the old other end, and the selection that `+`
removed shows again.

Suggested fix: add to the test (or a new one) `+` with a selection: after `+` there is no
selection and the cursor is on its word; and a `ToggleSelect` (or `Select` from no selection) in
the same update as a new width (`Driver::step`): the other end is on the word of the cursor.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D6-1 | 79f6c1c | a critic with a new context that did not write the fix | accepted | `TextPlace.shown` keeps the rows position of the place, and `keep_text_place` puts back only when the cursor and the anchor are still there. Each probe of the finding now keeps the move of the update: `esc` after an edit (the cursor on `Xthird`, the new test); a resize in write mode with no edit, then `esc`: row 7 `third paragraph`; `open_file` of the open document from write mode with an edit: row 0 (`ToTop`); `m`, then `j` (real git repository): row 5 to row 6, the `j` is kept. `Jump`, `SetPlace`, `Place` and `ToStart` in one update with a new text of the same document (`Driver::step`): the cursor is where they put it. A new document: `at.doc` differs, so the place is remembered from the rows. Mutation: without `&& at.shown == (cursor, anchor)`, `esc_after_an_edit_keeps_the_place_of_write_mode` fails. A placement on the remembered position by chance is still put back: D6-6. |
| D6-3 | 79f6c1c | a critic with a new context that did not write the fix | accepted | `Geometry.head` comes from the head rows in `Document::update` and in the fallback `read_geometry` (`head.len()` of `read_key`, the same `note_head` as `read_rows`); only `keep_text_place` reads it, with the geometry of the model. Probe: a code file (`src/a.rs`), the cursor on rows 0, 1 and 2 (name, date, blank), resize 100 → 70 → 100: each stays on its row and col. Mutations: `back(at.cursor)` for a head cursor, or `head: 0` in `Document::update`, fail `the_selection_and_the_head_keep_their_places_after_a_resize` ("the cursor on the title stays on it"). The anchor on a head row still goes to the body: D6-7. |
| D6-5 | 79f6c1c | a critic with a new context that did not write the fix | accepted | `the_selection_and_the_head_keep_their_places_after_a_resize` selects across a wrapped paragraph and resizes. Mutation: `PutBack { cursor, anchor: None }` fails it ("the same text is selected"). |
| D6-2 | none | a critic with a new context that did not write the fix | skip accepted | Not a regression of 753578d (the row was kept before, and the probes give the same symbol either way). 79f6c1c corrects the comment of `keep_text_place` ("A new text keeps the line numbers of the places") and tracks the fix in the plan for (d2). |
| D6-4 | none | a critic with a new context that did not write the fix | skip accepted | Low: the cursor moves once, on the first new wrap, and is stable after. Tracked in the plan for (d2). |
| D6-6 | 64f9411 | a critic with a new context that did not write the fix | accepted | `read::update` forgets the place on each message but `Remember`, `PutBack` and `KeepScreenRow`; the `None` branch of `keep_text_place` makes it again from the rows. The probe of the finding (`target line`, `i`, `Enter` after `aaa`, the write cursor on `short`, `esc`) now ends on row 7 `short`. Mutation: without the call of `forget_place`, `a_placement_on_the_old_position_is_a_move` and the probe fail (the cursor on row 8, the blank row). Each move of the reader goes through `read::update`; only `fit_screen` moves it without a message (D6-9). The forget on messages that do not move the cursor is D6-8. |
| D6-7 | 64f9411 | a critic with a new context that did not write the fix | accepted | `in_head.1` keeps the anchor on its head row. Mutation: `let anchor = at.anchor.map(back)` fails `the_selection_and_the_head_keep_their_places_after_a_resize` ("the other end on the title stays on it"). Probe: the anchor on the date row (row 1 col 1) and the cursor in the body, resize 100 → 60 → 120: the anchor stays on (1, 1) and the cursor on its word; the reverse (the cursor on the title, the anchor in the body): the cursor stays on (0, 0) and the anchor on its word. |
| D6-8 | 99b9348 | a critic with a new context that did not write the fix | accepted | `read::update` forgets the place for a placement always, for another message but `Remember`, `PutBack` and `KeepScreenRow` only when the cursor moved, and a selection message calls `anchor_changed`. Probes at 90 columns, the cursor on `w42`, no selection: `+`, `a` and `ctrl-shift-s` each narrow the note (76 → 46 columns) and the cursor goes from (5, 8) to (6, 24), still `w42`; with a selection from `w10`: `+` and `a` keep `w42`, no anchor, and a later resize brings none back. Anchor cases, each in one update with a new width (`Driver::step`): `Select` with an anchor set keeps the selected text (`get_or_insert`, the arm `Some(_)`); `ToggleSelect` off: no anchor, the cursor on its word, and a later resize brings none back; `ToggleSelect` on, `Select` and `Unselect`: the other end on the word of the cursor, or none. Mutations: placements without `places` → `a_placement_on_the_old_position_is_a_move` fails; a forget on each message but the three → `the_cursor_keeps_its_word_when_the_chat_opens` fails; the selection messages as forgets → the same test fails. The mutations of `anchor_changed` pass the suite: D6-10. A move with an anchor (`MoveRows`) forgets the place of the other end too: in one update with a new width the other end goes from `w30` to `w25`. No path found: a move comes from one key action, which changes no width; the `j` that ends a peek has a new text (D6-2). Not a finding. |
| D6-9 | 99b9348 | a critic with a new context that did not write the fix | accepted | `TextPlace.shown` and its compare are gone: a place stays until a message moves the cursor, so the clamp of `fit` no longer looks like a move. The probe of the finding (the cursor at col 40, `Jump` to `short`, (9, 4) after the fit, resize 100 → 60 → 100): the cursor stays on `short`. `Wheel` 500 rows down (clamped to the last row `end`), resize: on `end`. D6-1 and D6-6 stay fixed: `esc_after_an_edit_keeps_the_place_of_write_mode` and `a_placement_on_the_old_position_is_a_move` pass; probes: a resize in write mode, then `esc`: on `third paragraph`; `open_file` from write mode with an edit: row 0. Only `fit` and `follow` change the reader without a message (by reading); `follow` changes only the scroll. The `j` that ends a peek moves the cursor, so it forgets (by reading; no probe in this round). |
| D6-10 | 71f4548 | a critic with a new context that did not write the fix | accepted | `an_ended_selection_stays_ended_when_the_chat_opens` selects from `w30` to `w42` at 90 columns and presses `+`: no anchor, and the cursor on `w42`. Mutations, each in turn: `anchor_changed` that returns at once, and its arm `None => {}`: the new test fails ("the selection ended"), the other tests of `tests/document_text.rs` pass. The arm for a new other end (`Some(a) if a == cursor`) as `{}` passes the whole suite. It matters only when a selection starts in an update that also brings new rows: in an update with the same key, the `None` branch of `keep_text_place` makes the place again from the rows, with the anchor. Probes: `ToggleSelect`, then a resize to 60 columns in a later update: the other end stays on `w42`, with and without the mutation; `ToggleSelect` and the new width in one `Driver::step`: the other end on `w42`, and with the mutation no anchor. No real path found: `Select` comes from a `select_*` key and `ToggleSelect` from `v`, one key per update, and the key, its move and `work::interact` change no width, head or text. The arm is a guard; no test needed now. A unit test of `Reader` (a remembered place, `ToggleSelect`, the other end of the place at the cursor) would pin it at little cost. |

## Checks run

In a copy of `HEAD` (753578d), `/data0/tmp/critic-s0-d1`, debug build:

- `cargo clippy --all-targets -- -D warnings`: no warnings. `cargo nextest run`: 1624 of 1625 pass;
  `this_checkout_is_the_zendo_repo` fails only in the copy. `cargo test --doc`: ok.
- Commit message: `.githooks/commit-msg` passes. Version 0.139.206 → 0.139.207. `fit.rs` has 217
  lines and `reader.rs` 285; `keep_text_place` has 26 lines.
- Mutations: without the call of `keep_text_place`, the acceptance test fails ("the cursor is on
  the same word"). Without the `Remember` after `PutBack` (the cursor would be put back on each
  update), `the_view_does_not_change_the_model` fails. With `anchor: None`, the suite passes (D6-5).
- Probes (a test file of the copy, not committed): D6-1 (`esc` after an edit, `open_file` from
  write mode, `j` that ends a peek with `m` in a real git repository), D6-2 (`External` with lines
  above, a peek), D6-3 and D6-4 (all rows of a note with title, tags, a list, a table, a code fence
  and a quote; a code file), the selection over a resize.
- Cost, a note of 313 KB, debug, mean of 50, after 5 warm-up Ticks:

| Code | Tick | `j` |
| ---- | ---- | --- |
| 753578d without the call of `keep_text_place` | 1.39 ms | 0.21 ms |
| 753578d (three runs) | 1.41 to 1.42 ms | 0.29 to 0.30 ms |

  `j` costs about 0.08 ms more: a `Remember` and one `shown_to_source` per move. Tick is the same
  (no message when the place is the same). Not a finding.

In a copy of `HEAD` (79f6c1c), `/data0/tmp/critic-s0-d6`, debug build:

- `cargo clippy --all-targets -- -D warnings`: no warnings. `cargo nextest run`: 1626 of 1627
  pass; `this_checkout_is_the_zendo_repo` fails only in the copy (the first run stopped at a crash
  of `rust-lld` while linking the test `mcp`; the second run built and ran all). `cargo test
  --doc`: ok.
- Commit message: `.githooks/commit-msg` passes. Version 0.139.207 → 0.139.208. `fit.rs` has 219
  lines, `reader.rs` 289; `keep_text_place` has 29 lines.
- Mutations (`cargo nextest run --test document_text`), each in turn, the file put back after:
  no `at.shown` compare → `esc_after_an_edit_keeps_the_place_of_write_mode` fails; a head cursor
  mapped by `back` → `the_selection_and_the_head_keep_their_places_after_a_resize` fails at the
  title; `anchor: None` → the same test fails at the selection; `head: 0` in `Document::update`
  → the same test fails at the title.
- Probes (a test file of the copy, not committed): the D6-1 paths above, a placement with a new
  text in one update, the head of a code file, an anchor on the head (D6-7), and the write cursor
  on the remembered rows position (D6-6).

In a copy of `HEAD` (64f9411), `/data0/tmp/critic-s0-d67`, debug build:

- `cargo clippy --all-targets -- -D warnings`: no warnings. `cargo nextest run`: 1627 of 1628
  pass; `this_checkout_is_the_zendo_repo` fails only in the copy. `cargo test --doc`: ok.
- Commit message: `.githooks/commit-msg` passes. Version 0.139.208 → 0.139.209. `fit.rs` has 219
  lines, `read.rs` 83, `reader.rs` 295.
- Mutations (`--test document_text` and the probes), each in turn, the file put back after: no
  `forget_place` call → `a_placement_on_the_old_position_is_a_move` fails; the anchor mapped by
  `back` on the head → `the_selection_and_the_head_keep_their_places_after_a_resize` fails at
  "the other end on the title stays on it"; no `at.shown` compare → only the D6-8 probes fail.
- Probes (a test file of the copy, not committed): the D6-6 probe of the finding, the anchor on
  the date row and the reverse (D6-7), `+` and `a` with and without a selection at 90 columns
  (D6-8), `Jump` with a col past the row, then a resize (D6-9).

In a copy of `HEAD` (99b9348), `/data0/tmp/critic-s0-d68`, debug build:

- `cargo clippy --all-targets -- -D warnings`: no warnings. `cargo nextest run`: 1628 of 1629
  pass; `this_checkout_is_the_zendo_repo` fails only in the copy. `cargo test --doc`: ok.
- Commit message: `.githooks/commit-msg` passes. Version 0.139.209 → 0.139.210. `read.rs` has 95
  lines, `reader.rs` 262, `reader_place.rs` 51, `fit.rs` 218.
- Mutations (`--test document_text` and the probes; `anchor_changed` arm `None => {}` also the
  whole suite), each in turn, the file put back after: no `places` → `a_placement_on_the_old_position_is_a_move`
  fails; a forget on each message but the three → `the_cursor_keeps_its_word_when_the_chat_opens`
  fails; the selection messages as forgets → the same test fails; `anchor_changed` that returns at
  once, its arm `None => {}`, its arm for a new other end as `{}` → only the probes fail (D6-10).
- Probes (a test file of the copy, not committed): `+`, `a` and `ctrl-shift-s` with no selection,
  `+` and `a` with a selection, then a resize (D6-8); `Jump` with a col past the row and `Wheel`
  past the end, then resizes (D6-9); a resize in write mode then `esc`, `open_file` from write
  mode with an edit (D6-1); `Select` with an anchor set, `ToggleSelect` off and on, `Select` and
  `Unselect`, and `MoveRows` with an anchor, each in one update with a new width.

In a copy of `HEAD` (71f4548), `/data0/tmp/critic-s0-d610`, debug build:

- `cargo clippy --all-targets -- -D warnings`: no warnings. `cargo nextest run`: 1629 of 1630
  pass; `this_checkout_is_the_zendo_repo` fails only in the copy. `cargo test --doc`: ok.
- Commit message: `.githooks/commit-msg` passes. Version 0.139.210 → 0.139.211. Only
  `tests/document_text.rs` changes (26 lines).
- Mutations of `anchor_changed`, each in turn, the file put back after: the body taken out and
  the arm `None => {}` → `an_ended_selection_stays_ended_when_the_chat_opens` fails (`--test
  document_text`); the arm for a new other end as `{}` → the whole suite passes (but the copy's
  `this_checkout_is_the_zendo_repo`), only the one-step probe fails.
- Probes (a test file of the copy, not committed): `ToggleSelect`, then a resize in a later
  update; `ToggleSelect` and a new width in one `Driver::step`.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D6-2 | Not a regression; the fix maps a place through a change of the text (an alignment of the old and the new lines), a part of its own. | `.agents/handoffs/tea-architecture-plan.md`, step 6.1 (d), "Done (d1)": open for (d2). |
| D6-4 | Low: one move on the first new wrap; the fix changes the round trip of `cursor_map`. | `.agents/handoffs/tea-architecture-plan.md`, step 6.1 (d), "Done (d1)": open for (d2). |
