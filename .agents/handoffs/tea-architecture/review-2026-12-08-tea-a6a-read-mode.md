---
status: "completed"
date: "2026-12-08"
scope: "commit 67e9a22e: each key of read mode works in the size of the screen (plan item A6a)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 67e9a22e, the keys of read mode in the size of the screen

The review covers commit 67e9a22e. It checks the claimed times of the keys of read mode in long
notes, and it checks that the rows on the screen are the rows of a whole render. End, PgDn, PgUp,
Up and Home now take less than 1 ms in release up to 50 MB. A change of the head of the note
(the recap), a resize, or Esc from write mode while the view is at the end walks the whole note,
and is slower than before the commit: 0.36 s at 10 MB (0.05 s before) and 52 s at 50 MB. The new selection code of the reader breaks the selection of a table when the
cursor is more than 100 rows above the start of the selection.

## Scope

Reviewed: the diff of 67e9a22e in `src/text/markdown/kept*`, `src/core/editor/{geometry*,read,reader*}`,
`src/core/app/{cursor_map,fit_place}.rs`, `src/core/ui/read.rs` and `src/text/boxtable.rs`.

Not reviewed: the annotations path (`geometry_notes`), the code files path (`Kept::code`) beyond
the existing tests, and the draw of the gutter.

## Findings

| ID    | Severity | Location                                   | Finding                                                                                                                     | Requirement        | Outcome |
| ----- | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------- | ------------------ | ------- |
| A6R-1 | high     | `src/core/editor/geometry.rs:90`           | A new key at the end of a long note (the recap shown or hidden, a resize) walks the whole note: 0.36 s at 10 MB (parent 0.05 s), 52 s at 50 MB. | BUDGET-1           | fixed (936545b9; fix review accepted) |
| A6R-2 | medium   | `src/core/editor/reader_select.rs:29`      | `Reader::table` subtracts `lo` from a cursor row above `lo`: a panic in a debug build, a wrong selection in release.          | PANES-34, PANES-35 | fixed (936545b9; fix review accepted) |
| A6R-3 | medium   | `src/core/editor/reader_select.rs:40`      | `soft_stop` clamps a cursor that is more than 100 rows above the anchor to the row `anchor - 100`: the cursor jumps down.      | PANES-42           | fixed (936545b9; fix review accepted) |
| A6R-4 | low      | `src/text/markdown/kept_walk.rs:108`       | The splice that keeps the old blocks after the row limit has no test that fails without it.                                 | BUDGET-1           | fixed (936545b9; fix review accepted) |
| A6R-5 | low      | `src/text/markdown/kept_window.rs:35`      | After End, a last block of no rows that is not current never renders: the screen lacks its rows. The defect is older than this commit. | DOC-25             | fixed (936545b9; fix review accepted) |
| A6R-6 | medium   | `src/core/editor/geometry.rs:90`           | Esc from write mode at the end of a 10 MB note takes 561 ms (parent 190 ms); at 50 MB `i` takes 10 s and Esc 44 s.           | BUDGET-1           | fixed (936545b9; fix review accepted) |
| A6R-10 | low     | `tests/page_moves.rs:560`                  | The new comment of `g_after_a_step_far_down…` says that `g` makes no geometry when the first screen is still current. After a resize the first screen is not current, and `g` still makes none. | DOC-4, DOC-25      | fixed (918f58a3; fix review accepted) |
| A6R-11 | medium  | `src/core/editor/writer.rs:201`, `src/core/editor/writer.rs:130` | At the end of a 50 MB note, `i` compares all 3,149,409 lines (478 to 842 ms) and Esc hashes all of them (1.1 to 1.3 s). The cost is older than 67e9a22e. | BUDGET-1           | fixed (918f58a3; fix review accepted) |
| A6R-12 | low     | `src/text/markdown/kept_sums.rs:75`, `src/core/app/cursor_map.rs:115` | Two parts of the fix of A6R-6 have no test that fails without them: the clause `count != self.pass.count` of `remade_now`, and the read of the lines of the editor in place in `cursor_to_editor`. | BUDGET-1, DOC-7    | fixed (918f58a3; fix review accepted) |
| A6R-13 | low     | `src/text/editor/fence.rs:78`              | `wrap_code` panics with an overflow on a selection of two fence lines at the top of the text: `r2 - 2` with `r1 = 0`, `r2 = 1`. Found during the fix of A6R-11. | TEXT-6             | fixed (9af2106e; fix review accepted) |
| A6R-20 | low     | `src/core/editor/writer.rs:103`            | No test pins the claim of A6R-11 that a hold of the same text hashes nothing: with the hash of before restored in `hold`, every test passes. | BUDGET-1           | fixed (9ed51b36; fix review accepted) |
| A6R-21 | medium  | `src/core/app/undo.rs:90`, `src/text/editor/history.rs:118` | `i` after a save in zendo still copies the note: 212 to 413 ms at 47.7 MB (3,148,001 lines). `resume_log` clones the head of the stored loglet, `resume` joins and compares the text, and `flush` clears `logged_at`, so `as_own_document` copies the text. | BUDGET-1           | fixed (9ed51b36; fix review accepted) |
| A6R-22 | medium  | `src/core/ui/write.rs:51`                  | Each draw of write mode clones the open note with its whole text (`.cloned()` before `draw_spec_button`): 31 to 36 ms in each frame at 47.7 MB. The cost is older than 918f58a3; the commit makes it the steady state. | BUDGET-1           | fixed (9ed51b36; fix review accepted) |
| A6R-23 | medium  | `src/core/app/files.rs:64`                 | Esc at 47.7 MB still takes 1.0 to 2.0 s. Each save (Esc, autosave) spends 0.78 to 0.80 s of it in the core, not in the write of the file. The cost is older than 918f58a3. | BUDGET-1           | fixed (9ed51b36; fix review accepted) |
| A6R-30 | low     | `src/text/editor/fence_tests.rs:67`        | The test of A6R-13 does not pin the cursor at the start of the text: each of its cases at the top has an empty line after the fences. A mutant that puts the cursor at the end of the first line after the fences passes. The property test does not reach the case: the old `r2 - 2` passes 20,000 cases. | TEXT-6             | fixed (f2f06aab; fix review accepted) |
| A6R-40 | low     | `src/core/app/files_apply.rs:21`, `tests/write_mode_copies.rs:168` | No test pins that the core makes no hash of the base of a write. With `BaseHash::of` in place of `BaseHash::shared`, all tests pass, and a save at 49.7 MB takes 25 to 30 ms more on the loop. | BUDGET-1           | fixed (f67ae327; fix review accepted) |
| A6R-41 | low     | `src/core/app/writes_base.rs:10`, `docs/zendo/internals/file-writes/other-writers.md:51` | The base of a write of a document is now the text of the file, and the executor compares bytes. WRITE-10 and WRITE-13 still say that the model keeps the hash and that the executor checks the hash. | WRITE-10, WRITE-13 | fixed (f67ae327; fix review accepted) |
| A6R-42 | medium  | `src/docs/notes.rs:29`, `src/text/editor/history.rs:138`, `src/text/editor/history.rs:117` | A save still works in the size of the note on the loop: at 49.7 MB an autosave takes 109 to 116 ms and Esc 85 to 87 ms in the core. `Note::new` of the library takes 68 ms (an FNV hash and a count of the new lines), the join of `saved_text` 11 to 38 ms, and the diff of `flush` 6 to 11 ms. | BUDGET-1           | fixed (f67ae327; fix review accepted) |
| A6R-50 | low | `src/core/app/files.rs` `write_note` | When the save of an empty new note returns early, its `known` stays; a later flush of a text at the same address and length could use the wrong start and end. New in the review of f67ae327. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6R-51 | low | `text_stamp` | `text_stamp` changes when `NoteHashed` arrives, so the tags memo and the read memo of a note that is not held scan it a second time on the loop. | BUDGET-1 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6R-52 | low | `src/text/editor/save.rs` `spare` | The spare keeps one extra buffer the size of the note for the life of the editor. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |

### A6R-1: a new key at the end of a long note walks the whole note

When the key of the rows changes and the text stays, `Document::changed` calls
`kept.skim_above(start)` and `kept.update(src, width, Some(end))`. After End the first block that
is not current is near the top (the tail rows count as current by their stored state), so
`first_block` starts the walk there and skims every block up to the end. The commit names this
case ("a new key with a new head walks from the top again"), but a head change is common: the
recap that arrives "while idle", the recap toggle `R`, the "writing a new one…" line, and a resize
of the column.

Evidence (release, 160×48, a note of short paragraphs, a saved recap; the time of the key, then of
the draw):

| Note                   | `R` at the end | `R` again | Resize to 70 columns at the end |
| ---------------------- | -------------- | --------- | ------------------------------- |
| 10 MB, parent 6699f190 | 51 ms          | 49 ms     | 17 ms + 21 ms draw              |
| 10 MB, 67e9a22e        | 359 ms         | 481 ms    | 203 ms + 18 ms draw             |
| 50 MB, 67e9a22e        | 52,369 ms      | 34,074 ms | 1,109 ms + 150 ms draw          |

The same sequence of keys ran on both commits. The commit makes this case 7 to 12 times slower
at 10 MB, and the growth from 10 to 50 MB is more than linear. A likely cause: before the commit,
End rendered every block up to the end, so the first block that is not current was at the end;
now it stays near the top, and each later walk starts there.

Suggested fix: a key change whose text and width stay (a head change) shall keep the blocks and
re-key the geometry with no walk: the head is not part of `Kept`. A resize at the end shall wrap
only the window again from the stored states, as `render_lit` does for End. Add a counter test
for both at two lengths.

### A6R-2: the table of a selection with the cursor far above the anchor

`near(text, a, b)` takes `lo = a - REACH` from the anchor row only. `table_near` then computes
`cursor.0 - lo`. When the cursor is more than 100 rows above the anchor, this underflows. A debug
build panics ("attempt to subtract with overflow"). A release build wraps to a huge row, so
`within` treats the cursor as below the table. The draw (`src/core/ui/read.rs:153`) uses
`anchor.0.min(cursor.0)` and is right, so the copied text and the drawn selection differ.

Probe: anchor at (203, 2) in a table after 200 rows of text, cursor at (10, 3).
`r.table(&t)` gives `start (203, 2), end (205, 6)`; the whole rows give
`start (201, 1), end (203, 2)`. The probe passes on the parent commit.

Suggested fix: take `lo` from `a.min(b)` in `near`, as `table_of` does.

### A6R-3: the soft stop moves a far cursor down

`soft_stop` calls `near(text, anchor.0, …)` and maps rows with `saturating_sub(lo)`. A cursor
above `lo` maps to row 0; `step` returns the target unchanged, and `row + lo` puts the cursor at
`anchor - 100`. With the anchor in a table and the cursor 153 rows above it, `select_up` moves the
cursor from row 50 to row 103 in place of row 49. The probe passes on the parent commit.

Suggested fix: take `lo` from the lowest of the anchor, `before` and the cursor, or return the
target with no change when the cursor is out of the rows of `near`.

### A6R-4: the splice of the walk has no failing test

With the condition at `kept_walk.rs:108` set to `false`, all counter tests pass
(`a_window_walks_only_its_own_blocks`, `a_page_down_looks_only_at_its_window`,
`the_end_of_a_long_note_looks_only_at_its_window`). A `panic!` in the branch shows that it runs
1,341 times in the tests of `text::markdown`, so it is live code that no test pins.

Suggested fix: add a counter (blocks moved or written by the walk) that grows with the length of
the note without the splice, and a test at two lengths.

### A6R-5: a last block of no rows after End

A note whose last line is `#tag #other` inside a fence that an edit opened above: after the edit
and End, the last block (one line) has 0 rows and the state `Stale`; a whole render gives it 2
rows. `extend(t - h..t)` asks for the rows up to the stale total, so `blocks_in` never meets the
block, and `window` wraps only blocks of no rows before the rows. The screen at the end misses
`#tag #other`. The same probe fails on the parent commit 6699f190.

Suggested fix: in `window`, also take the blocks of no rows just after the rows when the rows end
at the total.

### A6R-6: the way back from write mode at the end of a long note

Release, 160×48, plain paragraphs, the same keys on both commits, at the end of a 10 MB note:
`i` 74 ms (parent 56 ms), a typed key 0.4 ms (parent 2.5 ms), Esc back to read mode 561 ms
(parent 190 ms). On 67e9a22e at 50 MB: `i` 10,007 ms, Esc 44,358 ms, a typed key 13.3 ms; in a
10 MB note of fences: `i` 1,696 ms, Esc 7,458 ms. Esc is a new key of read mode with a new text,
so it takes the walk of A6R-1 from the first block that is not current near the top. Part of the
cost (the walk of a changed text) is older than this commit.

Suggested fix: the fix of A6R-1 (start the walk at the window when the blocks above it keep their
states), and a counter test for Esc after End at two lengths.

### A6R-10: the comment of the relaxed `g` test names a cause that the test does not check

The fix changed `assert_eq!(made, 1)` to `assert!(made <= 1)`, with the reason "none when the
blocks of the first screen are still current". On 936545b9 `made` is 0. A variant of `top` with a
resize to 100 columns after the step has a first screen that is not current before `g`
(`current_in(0..30)` is false), and `g` still makes 0 geometries; the screen and the cursor after
the draw are the ones of `g` after page ups. The bound keeps the budget, and the landing check
stays. The exact count was not a requirement: with `reach` off for `g`, the test passes on
67e9a22e too.

Suggested fix: state in the comment what the test checks (at most one geometry; the landing of
the step equals the landing after page ups), or check the cause: assert that the first screen is
current before `g` when `made` is 0. A case with a resize after the step would cover the stale
first screen.

### A6R-11: `i` and Esc at the end of a long note still work in the size of the note

Release, 160×48, 50 MB of short paragraphs (3,149,409 lines), at the end, the counters of the
model around each key:

| Key | Time           | Lines compared or copied | Lines hashed |
| --- | -------------- | ------------------------ | ------------ |
| `i` | 478 to 829 ms  | 3,149,409                | 0            |
| Esc | 1,105 to 1,251 ms | 0                     | 3,149,409    |

`Writer::start_on` gives the editor a new history (`document(text).after(before)`), so
`touched_since` knows no change since the version of the blocks, and `Kept::update_lines`
compares every line. Esc calls `keep_saved`, which joins the text and hashes every line for the
key of read mode. The rest of the time of Esc was not attributed. The parent 6699f190 takes the
same or more (`i` 615 to 791 ms, Esc 1.9 to 2.2 s), so the cost is older than both commits. The
counter test of A6R-6 counts the lines compared on Esc, not the lines hashed, and no test counts
the work of `i`.

Suggested fix: when write mode starts on the text that the editor holds, keep the editor or let
its new version name no changed line, so that `i` compares no line; on Esc, stamp the text by the
version of the editor (as `read_body` does) and hash it only when the save trims it. Add a
counter test of `i` and of Esc at two lengths, with `lines_hashed` too.

### A6R-12: two parts of the fix of A6R-6 have no failing test

- `remade_now` takes a change in when it touched no block but the count of blocks changed. A
  mutant without `count != self.pass.count` passes every test of `geometry_make`, also with a
  variant of the property test whose write steps delete two lines, split a line, and keep the
  width of read mode (4 seeds). The probe of the app passes too.
- `cursor_to_editor` reads the lines of the editor in place. With the copy of before restored,
  `document_text` and `page_moves` pass.

Suggested fix: a test that reaches a change with no block between its ends and a new count of
blocks (for example, the delete of one whole block in write mode at the width of read mode, then
Esc), or remove the clause if no change reaches it; a counter of the lines that the cursor map
copies at `i`, at two lengths.

### A6R-20: no test pins that a hold of the same text hashes nothing

918f58a3 removes the hash of the lines from the branch of `Writer::hold` for the same text. With
the old code restored there (`if self.held_hash().is_none() { self.draft.hash = Some(…) }`), the
tests of the lib, `document_text`, `page_moves` and `write_mode_copies` pass (2,158 tests). A
`panic!` in that branch, when the text has no hash, fails only
`runtime::exit::tests::a_write_that_failed_in_read_mode_is_written_again_at_the_quit`. The test
`write_mode_and_back_at_the_end_read_and_hash_only_the_changed_lines` does not reach the branch:
the save of its Esc does not come back as a load during the test, so its second `i` does not come
"after a save", as its comment says.

Suggested fix: in the app test, take the messages of the runtime after Esc until the load of the
save came back, and count the lines hashed there; or add an editor test: a hold of the text after
an edit hashes no line and keeps the version.

### A6R-21: `i` after a save copies the note

Release, 160×48, short paragraphs, at the end of a note of 47.7 MB and 3,148,001 lines (the line
count of the note of A6R-11). The first `i` after the open takes 0.1 to 0.2 ms. Each later `i`,
after an Esc with a save, takes 212 to 413 ms (parent e7201282: 545 to 720 ms). With
`resume_log` off, it takes 44 to 47 ms.

- `resume_log` (`undo.rs:90`) clones the stored loglet and its head, the whole text of the last
  save.
- `Editor::resume` (`history.rs:198`) joins the text of the editor, compares it with the head, and
  copies the head.
- `Editor::flush` (`history.rs:118`) clears `logged_at`, also when the saved text is the text of
  the editor. At the next `i`, `as_own_document` copies the text.

`write_mode_starts_with_no_copy_of_the_note` measures only the first `i` of a note with no stored
loglet. The second round of `write_mode_and_back_at_the_end…` counts the lines compared and
hashed, not the copies. So the claims "nothing is joined, split, cloned or compared" and "the
loglet resets with no copy" hold only for a note that zendo did not save before.

Suggested fix: `Msg::Flush` carries the version of the text that it saves, and `flush` keeps
`logged_at` when the save trims nothing. `resume_log` gives the stored loglet with no copy of its
head (a shared string, or a check by version that the head is the logged text), so that `resume`
needs no join and no compare. Add a case to the allocator test: `i`, a typed key, Esc with the
save on disk, then `i` again, at two lengths.

### A6R-22: each draw of write mode clones the note

`draw_write` (`write.rs:51`) takes `info::note(app)…cloned()` to call `draw_spec_button`. A `Note`
holds the whole text (`body: String`). At 47.7 MB this block takes 30.7 to 36.5 ms in each draw of
write mode on 918f58a3. On the parent it takes 31 to 32 ms in the first write mode after the open,
and 2.4 to 2.7 ms later: the old `i` frees a buffer of the size of the note, and the clone reuses
it. This explains the spread of the draw of write mode at 50 MB in the review of 936545b9 (37 to
40 ms in one run, 3.6 to 4.5 ms in the next). The cost is older than 918f58a3; since `i` now frees
no such buffer, each draw takes 31 to 36 ms.

Suggested fix: give `draw_spec_button` a `&Note`, with no clone. Add a test with the counting
allocator: a draw of write mode allocates bytes that do not grow with the note, at two lengths.

### A6R-23: a save works in the size of the note in the core

Release, 47.7 MB, Esc after one typed char: 1.0 to 2.0 s on 918f58a3 and 1.1 to 1.7 s on the
parent, with the load of the machine. Timers in `write_note` (`files.rs:64`) give 784 to 797 ms
for each save. From the start of the save, the flush of the loglet ends at 140 ms (a diff of the
logged text and the saved text, and a copy), `keep_log` at 280 ms, `docs::Msg::Write` at 680 to
690 ms, and `FilesMsg::Saved` at 784 to 797 ms. The rest of Esc (270 to 570 ms) was not
attributed. The write of the file runs in the runtime and is not in these numbers.
`settle_times` (`wake.rs:132`) calls the same save for each autosave in write mode, so a pause in
the typing of a long note stops the UI for about 0.8 s. The commit message says that most of Esc
is "the copy and the write of the save"; the time is the work of the core on the save.

Suggested fix: a plan item for the save of a long note: the core gives the text to the runtime,
and the hashes, the diff of the loglet and the new `Note` are made outside the UI loop or keyed by
the version of the editor. Add a counter test of the bytes that a save hashes and copies in the
core, at two lengths.

### A6R-30: the test of A6R-13 does not pin the cursor at the start of the text

The fix puts the cursor at `(0, 0)` when the two fences are at the top. In
`code_on_two_fences_with_nothing_between_takes_them_away` the two cases at the top leave an empty
first line, so the start of the text and the end of the first line are the same place. A mutant
with `let row = r2.saturating_sub(2); (row, self.len(row))` passes all editor tests; on
`"```\n```\nafter"` it puts the cursor at `(0, 5)` in place of `(0, 0)`.

The commit says that the property test runs the code key again. It does, but it does not reach
two fences at the top with a selection across them: with the old `r2 - 2`, the property test
passes with 500 cases and with 20,000 cases.

Suggested fix: add the case `("```\n```\nafter", (1, 3), "after", (0, 0))` to the test. Optionally,
let `line()` of the property test give more fence lines, or add an action that selects from row 0
to row 1, so that the property test reaches the case.

### A6R-40: no test pins that the core makes no hash of the base

9ed51b36 gives the command of a write the shared text of the base (`BaseHash::shared`), and the
runtime checks the file against it. The counting allocator does not see a hash: a hash allocates
nothing. With `base.map(|b| BaseHash::of(&b))` in `files_apply.rs:21`, the four tests of
`write_mode_copies` and the writes tests pass. In release at 49.7 MB this mutant makes the step
of the library write 25 to 30 ms longer in each save (autosave 138 to 145 ms, Esc 112 to 114 ms).
`moves.rs:234` makes the same base for a held write; it was not mutated.

Suggested fix: a counter of the bytes that the core hashes for the base (as `lines_hashed`), and
a test that a save hashes none of them; or a test that the base of each `Cmd::WriteNote` of a
save is `BaseHash::Text`.

### A6R-41: WRITE-10 and WRITE-13 name a hash where the code keeps the text

WRITE-13 says: "the model shall keep the hash of the file on the disk as the base, and each write
command of that file shall hold the base". WRITE-10 says: "If the hash of the file on the disk is
not the base of a write, then the executor shall not write". After 9ed51b36 the base of a write
of a document is `BaseHash::Text`, and `BaseHash::is_of` compares the bytes of the file with the
text. The check is as strict as the hash or stricter, so the behavior is right
(`a_save_over_a_change_that_meets_keeps_both` and
`a_change_from_outside_after_a_failed_write_merges_at_the_quit` fail when `is_of` of a text
always says yes). Only the words differ from the code.

Suggested fix: ask the user to change the text of WRITE-10 and WRITE-13 to "the hash of the
file, or its text", or to accept the code as an implementation of the hash; until then, a
comment at `BaseHash::Text` that names the gap.

### A6R-42: a save still works in the size of the note on the loop

Release, 160×48, a note of 49.7 MB and 2,480,001 lines, at the end, three rounds. Timers in
`write_note` and `loads::save` (removed after):

| Step of a save in the core       | ms at 49.7 MB |
| -------------------------------- | ------------- |
| `saved_text` (the join)          | 10.5 to 38    |
| `Flush` (`Op::diff` of the text) | 6 to 11       |
| `FilesMsg::HasText` (`Note::of`) | 68 to 70      |
| the rest                         | under 0.1     |

`Note::new` (`notes.rs:29`) counts the new lines and makes `setup::state::hash`, an FNV hash of
one byte in each step, of the whole text. The join is slower in an autosave (34 to 38 ms) than at
Esc (10.5 to 12 ms). An autosave in write mode (`settle_times`) stops the UI for 109 to 116 ms
at 49.7 MB and 146 to 154 ms at 63.4 MB. BUDGET-1 gives 8 ms. The commit cut the save from about
0.8 s to about 0.1 s; this is what is left.

Suggested fix: the note of the library takes its hash and its line count from the runtime (the
answer of the write), or makes them only when a reader asks; the diff of the loglet uses the
lines that the editor changed since the last save (the version and the touched lines). Add a
counter test of the bytes that a save hashes in the core, at two lengths.

## Measurements

Release, 160×48, the key then the draw, worst of 3 presses, a loaded machine (load about 40 of 64
cores). End is the first press after the open at the top.

| Note        | End       | PgDn      | PgUp      | Up        | Home      | Draw | End: tail = whole render |
| ----------- | --------- | --------- | --------- | --------- | --------- | ---- | ------------------------ |
| plain 10 MB, parent 6699f190 | 157.1 + 3.5 | 7.6 + 1.9 | 5.0 + 3.8 | 1.0 + 3.9 | 1.2 + 1.9 | 1.9 | yes |
| plain 10 MB | 0.3 + 1.1 | 0.2 + 1.1 | 2.6 + 1.2 | 0.1 + 1.1 | 0.0 + 1.1 | 1.1  | yes                      |
| plain 50 MB | 0.4 + 1.1 | 0.2 + 1.3 | 0.2 + 1.2 | 0.1 + 1.1 | 0.0 + 1.1 | 1.2  | -                        |
| long 10 MB  | 5.8 + 1.4 | 0.4 + 1.4 | 0.2 + 1.4 | 0.1 + 1.5 | 0.1 + 1.3 | 1.4  | -                        |
| fences 10 MB| 0.2 + 4.3 | 0.1 + 2.0 | 6.5 + 2.3 | 0.0 + 1.2 | 0.0 + 1.1 | 1.1  | -                        |
| front 10 MB | 2.8 + 3.6 | 0.1 + 19.3| 0.3 + 3.6 | 0.1 + 3.6 | 0.1 + 18.8| 15.7 | -                        |

The front matter note (5 MB of front matter) opens in 17 s and draws its top in 16 to 19 ms;
this was not compared with the parent commit.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A6R-1 | 936545b9 | critic with a new context | accepted | `R` at the end: 0.4 to 0.5 ms at 10 MB, 1.8 to 2.5 ms at 50 MB (was 52 s); a resize 0.0 to 0.3 ms; no line read. Mutants: `rekeyed` off fails `a_new_head_at_the_end_looks_only_at_its_window` and `a_resize_at_the_end_looks_only_at_its_window`; the base dropped on a new head fails `a_new_head_moves_no_row_of_the_text`; the old split of a chunk fails `a_long_column_moves_each_row_once`. In the app the held text carries the fix: the stamp check of `send_read` off passes `a_new_head_or_width_at_the_end_reads_no_line`, and `a_new_key_of_the_same_text_reads_no_line` pins `Text::Same`. `reheaded` still moves the row of each source line: 2 ms at 50 MB, within BUDGET-1. |
| A6R-2 | 936545b9 | critic with a new context | accepted | The old `near` fails `a_far_cursor_selects_the_table_as_the_whole_rows_do`; `Range::shifted` with no shift of `rules` fails it too. |
| A6R-3 | 936545b9 | critic with a new context | accepted | The guard `(row, col) != target` off fails `a_far_cursor_moves_by_one_row_out_of_the_table`. |
| A6R-4 | 936545b9 | critic with a new context | accepted | The splice off fails `the_walk_keeps_the_blocks_after_the_limit_with_one_splice`. |
| A6R-5 | 936545b9 | critic with a new context | accepted | The clause for rows up to the end off fails `the_end_renders_a_last_block_of_no_rows`. |
| A6R-6 | 936545b9 | critic with a new context | accepted | Esc at the end: 140 to 162 ms at 10 MB (parent 215 to 251 ms), 1.1 to 1.3 s at 50 MB (was 44 s, parent 1.9 to 2.2 s); `i` equal to the parent. Mutants: no rows kept through write mode, `remade_since` of one step only, and `lit_before` off fail `the_way_back_from_write_mode_at_the_end_works_in_its_window`; the held read off fails `the_way_back_from_write_mode_at_the_end_reads_its_lines_only`. The work of `i` and Esc in the size of the note is left: A6R-11. Two parts have no test: A6R-12. |
| `tests/page_moves.rs` relaxed to "at most 1" | 936545b9 | critic with a new context | accepted, with A6R-10 | The bound keeps the budget, and the check of the landing stays. The exact count was not a requirement: with `reach` off for `g`, the test passes on 67e9a22e too. The new comment names a cause that the test does not check: A6R-10. |
| A6R-10 | 918f58a3 | critic with a new context | accepted | The comment names only what the test checks: at most one geometry, and the landing of `g` after page ups to the top. |
| A6R-11 | 918f58a3 | critic with a new context | accepted, with A6R-20, A6R-21, A6R-22, A6R-23 | At 47.7 MB (3,148,001 lines) the first `i` takes 0.1 to 0.2 ms (parent 426 to 440 ms), and Esc hashes no line. Mutants: `StartOn` in place of `StartHeld` fails `write_mode_goes_on_from_the_held_version`, `write_mode_and_back_at_the_end_read_and_hash_only_the_changed_lines` and `write_mode_starts_with_no_copy_of_the_note`; the hash of the lines back in `keep_saved` fails `the_end_of_write_mode_holds_the_saved_text` and the app test; `as_own_document` that always copies, and `after` with no `renumber`, fail the allocator test; `flush` that keeps `logged_at` fails `a_document_of_the_own_text_logs_that_text`; `trim_text_end` that names all lines fails `the_end_of_the_text_is_trimmed_in_place`; the hash back in `hold` of the same text fails no test (A6R-20). Correctness: `held_hash` and the version only key the rows of read mode, the tags of the head (`read_plan.rs:69`, `read.rs:33`) and the diff of the delta pane (`delta_ask.rs:16`). The save, the base of a write (WRITE-13), the conflict checks and the autosave use the text and the hash of the file, not this key. Each change of the lines of the note editor makes a new version (only the chat input writes `lines` from outside, in another editor), so an edit, an undo back to the same text, a change on disk in write mode (`external`), a failed save, or a reload gives a new version or a new hash: a changed text cannot keep the key of before. The three changed tests are not weaker: the version test pins the same version, the new contract; the test of the end of write mode also counts the lines hashed now; the third test only makes the held text with `Hold`. Left open: `i` after a save copies the note (A6R-21); the draw of write mode clones the note (A6R-22); Esc is not faster than the parent (A6R-23). |
| A6R-12 | 918f58a3 | critic with a new context | accepted | The clause `count != self.pass.count` off fails `a_block_taken_away_stays_in_the_change_since_the_anchor`; the clone of the lines in `cursor_to_editor` fails `write_mode_starts_with_no_copy_of_the_note`. The count of the allocator is a cell of the thread, so tests on other threads do not change it: 3 stress runs under nextest and one run under `cargo test` pass. A copy that `i` makes on another thread does not count. |
| A6R-13 | 9af2106e | critic with a new context | accepted, with A6R-30 | The old `r2 - 2` panics in `code_on_two_fences_with_nothing_between_takes_them_away`; the empty line of a text of only two fences off fails its count of lines; the touched range without `.max(r1 + emptied)` fails its DOC-7 check. A probe of 18 cases (fences at the top and the bottom, a selection in both directions and to column 0 of the next line, CRLF lines, mixed `~~~` and ```` ``` ````, an empty text, one fence, three fences) gives a valid cursor, at least one line, and true DOC-7 ranges. The property test passes 20,000 cases for 2 seeds. The only other row arithmetic of `fence.rs`, `r2 - 1` when `c2 == 0`, cannot underflow: a selection of two rows has `r2 >= 1`. A cursor at the end of the first line after the fences passes the test: A6R-30. |
| A6R-30 | f2f06aab | critic with a new context | accepted | The new case "```\n```\nafter" with the other end of the selection at (1, 3) passes on f2f06aab; the mutant `map_or((0, self.len(0)), ...)` in `fence.rs` fails it with the cursor at (0, 5) for (0, 0). |
| A6R-20 | 9ed51b36 | critic with a new context | accepted | `a_hold_of_the_same_text_hashes_nothing` fails with the hash of before restored in `Writer::hold` for the same text (`held_hash` is then `Some`, at `editor_tests.rs:184`). |
| A6R-21 | 9ed51b36 | critic with a new context | accepted | `i` after a save: 0.1 to 0.2 ms at 49.7 MB and at 63.4 MB (was 212 to 413 ms at 47.7 MB). Mutants that fail `write_mode_after_a_save_starts_with_no_copy_of_the_note`: `flush` that clears `logged_at` (4.2 MB for a note of 1.3 MB); `resume` with no `own` shortcut (the join, 2.8 MB); `keep_saved` with no `logged_again` (the case with Enter, 2.8 MB). `saved_text` with `whole` always true fails three tests of `version_tests`. Correctness: `whole` is true only when `trim_end` took nothing, so the saved text is the text of the editor; `logged_again` takes the text only after a compare of the lines; `own` in `resume` needs the same `Arc` and the version of the editor, so the head is the text that this editor flushed. |
| A6R-22 | 9ed51b36 | critic with a new context | accepted | A draw of write mode: 0.9 to 1.1 ms at 49.7 MB (was 31 to 38 ms). The `.cloned()` put back passes the test: a `Note` now shares its text, so its clone copies no byte. A copy of the body in the draw (`n.body().to_string()`) fails `a_draw_of_write_mode_copies_no_note` (2.4 MB for a note of 1.3 MB). |
| A6R-23 | 9ed51b36 | critic with a new context | accepted, with A6R-40, A6R-41, A6R-42 | In the core at 49.7 MB: an autosave 109 to 116 ms, Esc 85 to 87 ms (was 784 to 797 ms for the save). The JSON of `db.log.json` in the core (`logs().text()` in `files_apply.rs:18`) fails `a_save_sends_no_copy_of_the_note`. Correctness: `Shared` is an `Arc<String>` and a length, with private fields and no `get_mut`, `make_mut` or cell: a text that a command holds cannot change. The body of a save is a new string made from the lines of the editor at the save, so a later edit does not reach the write. The base is still the text of the library (the file as the model knows it); `is_of` of a text that always says yes fails `a_save_over_a_change_that_meets_keeps_both`, `a_change_from_outside_after_a_failed_write_merges_at_the_quit` and the unit test. `over` in `perform_files.rs` keeps the lock, the wait for a backup (WRITE-26) and `locked.write` of `zendo::atomic`; only the base check changed. `own_text.rs` does no IO: the runtime makes the JSON (`perform.rs:58`). `core_source`, `core_update`, `user_data_writes` pass. The save still takes 11 to 15 times BUDGET-1 (A6R-42); the hash of the base has no test (A6R-40); WRITE-10 and WRITE-13 name a hash (A6R-41). |

Measurements of the fix review: release, 160×48, short paragraphs with a saved recap, at the
end of the note, the key then the draw in ms, the range of 2 or 3 presses, load 15 to 25 of 64
cores. The parent is 6699f190; the claim is the one of the commit message.

| Note, commit           | End         | `R`             | Resize        | `i`             | Typed key       | Esc                 |
| ---------------------- | ----------- | --------------- | ------------- | --------------- | --------------- | ------------------- |
| 10 MB, 936545b9        | 0.3 + 1.0   | 0.4–0.5 + 1.0   | 0.0–0.3 + 1.0 | 90–111 + 2.0    | 0.3 + 2.0       | 140–162 + 1.0       |
| 10 MB, parent          | 215 + 3.9   | 64–79 + 4.2     | 1.2–1.4 + 4.1 | 91–99 + 4.0     | 0.2 + 4.0       | 215–251 + 4.0       |
| 10 MB, claim           | -           | 0.7             | 0.5           | 68              | -               | 159                 |
| 50 MB, 936545b9        | 0.3 + 1.1   | 1.8–2.5 + 1.1   | 0.0–0.2 + 1.0 | 477–842 + 4–38  | 0.8–0.9 + 4–40  | 1,105–1,276 + 1.0   |
| 50 MB, parent          | 1,190 + 14  | 464–473 + 14    | 5.8–17 + 14   | 615–791 + 13–45 | 0.2 + 13–48     | 1,897–2,172 + 12–46 |
| 50 MB, claim           | -           | 1.7             | 0.4           | 388             | -               | 1,248               |

The claims hold within the load of the machine. `R` grows with the note (0.45 ms per 10 MB): the
shift of the row of each source line in `reheaded`. The draw in write mode at 50 MB took 37 to
40 ms in one run and 3.6 to 4.5 ms in the next; the parent shows the same spread.

Measurements of the fix review of 918f58a3: release, 160×48, 47.7 MB of short paragraphs
(3,148,001 lines), at the end of the note, the key then the draw in ms. Each run has three rounds
of `i`, End, a typed char (not in the second round) and Esc, then 60 ticks for the save; the
ranges cover 4 to 6 runs, with a varying load. The parent is e7201282.

| Commit     | First `i`       | Later `i`         | Typed key        | Esc                 | Draw in write mode |
| ---------- | --------------- | ----------------- | ---------------- | ------------------- | ------------------ |
| 918f58a3   | 0.1–0.2 + 31–38 | 212–413 + 32–53   | 0.8–1.3 + 32–35  | 1,044–2,032 + 1.1   | 31–38              |
| e7201282   | 426–440 + 33    | 545–720 + 3.5–4.0 | 0.8–0.9 + 3.8–34 | 1,114–1,740 + 1.1   | 3.5–34             |
| claim      | 0.1             | -                 | -                | about 1,100         | -                  |

Measurements of the fix review of 9ed51b36: release, 160×48, short paragraphs, at the end of
the note, three rounds of `i`, End, a typed char, an autosave (the step of the core alone), a
typed char and Esc (the step of the core alone, then the write of the runtime in the test
thread), then 20 ticks. The key then the draw in ms; load 14 to 22 of 64 cores.

| Note                          | `i` after a save | Draw in write mode | Typed key | Autosave in the core | Esc in the core | Write of the runtime |
| ----------------------------- | ---------------- | ------------------ | --------- | -------------------- | --------------- | -------------------- |
| 49.7 MB, 2,480,001 lines      | 0.1–0.2 + 0.9–1.0 | 0.9–1.1           | 0.6 + 0.9 | 109–116              | 85–87           | 217–271              |
| 63.4 MB, 3,148,001 lines      | 0.1–0.2 + 1.0–1.1 | 1.0–1.1           | 0.8 + 0.9–1.0 | 146–154          | 112–113         | 271–615              |
| claim, 50 MB                  | 0.2              | 1.1                | -         | 157                  | 172             | -                    |

The claims hold. The claim for Esc includes more than the step of the core. The first `i` of
each round after the first is an `i` after a save.

## Checks run

- A property probe (20,000 cases for each of 2 seeds) of random notes (fences, front matter,
  lists, tables, tags), with edits, End, PgDn, PgUp, jumps, resizes and opens: each block that
  `view` calls current has the rows of a whole render, the offsets are the sums of the blocks,
  and the words are the words of a whole render. It passes on 67e9a22e and on its parent. No
  block that "counts as current" by its stored state showed stale rows.
- Hand mutants of the counter tests: `render_lit` off fails
  `the_end_of_a_long_note_looks_only_at_its_window`; a count of the tail with no skip fails the
  PgDn and End tests; an eager `shift_from` fails
  `a_shift_near_the_last_one_writes_only_the_entries_between`; a scan of the lines in `code_runs`
  fails `the_fences_of_a_window_need_no_look_at_the_lines_above_it`; the splice off fails none
  (A6R-4).
- The reader probes of A6R-2 and A6R-3 fail on 67e9a22e and pass on its parent.
- Fix review of 936545b9: an app probe (240 random cases of 30 or 40 steps and 20 more, notes of
  150 to 400 blocks of paragraphs, fences, lists, headings, tables and tags, at 5 sizes): End,
  PgUp, PgDn, Up, `g`, `R`, a theme change, `i`, typed text with fences and Enter, Backspace,
  undo, redo, a resize in both modes, Esc. After each step in read mode: the head rows are the
  head of now, the rows of the screen are the rows of a whole render from the row of the first
  line of the screen, and the words are the ones of the whole. At the end, after End, the cells
  of the note pane (symbol, color of the text, modifiers) equal the cells of a new app on the same
  text, theme and saved recap. Also 11 fixed cases at 3 widths: edits above, inside and below
  the window, undo and redo, a resize in write mode, a theme change, `R` at the end, a delete of
  lines, each then Esc. All pass. The color of the background is not compared: End keeps the
  column of the cursor, so the cursor rows differ. A mutant of `remade_now` (`from` one block
  late) fails the probe and the fixed cases at once.
- Hand mutants of the fix: see the Fix review rows. The property test of `geometry_make` with
  write steps that delete and split lines passes on 936545b9 (4 seeds).
- `cargo nextest run` of the lib and of `document_text`, `page_moves`, `annotations`,
  `read_window_marks`, `table_selection`, `selection_keys`, `jumps`, `float`, `undo`,
  `responsiveness`: 2,216 tests pass. `session::tests::a_nohup_child_of_the_program_survives_the_end`
  failed once under load and passed again; it does not touch this change.
- Fix review of 918f58a3: the hand mutants of the Fix review rows. `cargo nextest run` of the lib,
  `document_text`, `page_moves` and `write_mode_copies`: 2,158 tests pass; `traceability`,
  `code_size`, `user_data_writes` and `external_programs` pass; the two counter tests pass 3
  stress runs. A probe with two fences at the top panics at `fence.rs:78:37` on 918f58a3 (A6R-13).
  Timers in `driver.rs`, `ui/mod.rs`, `write.rs` and `files.rs` found the costs of A6R-22 and
  A6R-23; the timers and the measure test were removed.
- Fix review of 9ed51b36: the hand mutants of the Fix review rows and of A6R-40. `cargo nextest
  run` (3,113 tests), `cargo clippy --all-targets -- -D warnings` and `cargo test --doc` pass on
  9ed51b36. A temporary ignored release test gave the times; timers in `write_note` and
  `loads::save` gave the parts of A6R-42. The test and the timers were removed.
