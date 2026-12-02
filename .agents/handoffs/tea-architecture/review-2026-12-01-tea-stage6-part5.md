---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 6.1 (b), second try: a72078a (one text of the open document for read and write mode)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 5, one text of the open document (a72078a)

The review covers the second try of plan step 6.1 (b) (DOC-1, DOC-2): the note-pane draft holds
the open document in read mode (`Writer::hold`, `rebase`, `held`), `fit::hold_document` sends
`Hold`, `Docs::write` sends `Rebase`, and `ui::doc_lines` gives one text to the read rows, the key
of the rows and the maps of rows to lines. It checks the conditions D1-1 to D1-7 of the review of
the first try. Result: the design holds for the common paths (open, switch, load, outside change,
move, float, write mode keys), and D1-2, D1-3 (for read mode), D1-5 and most of D1-6 hold; but the
held text now hides the peek at `main` in the main checkout, a write session that ends with
trailing whitespace makes the next write session record an external operation, and the D1-1
guard for a shorter source is not done. No build ran: `/data0` was 90 to 91 % full. The fix review of
81810fb (built and run) accepts the fixes of D5-1 and D5-3 to D5-7, rejects the one of D5-2 (the
open of the same document from write mode keeps the untrimmed text), and adds D5-8 (the cost of
the new key). The fix review of db98100 rejects both again: the `?` question of the finder ends
write mode without the saved text (D5-2), and the hash of the held text is lost after each write
session on the document (D5-8). The fix review of 13812ac accepts both: the writer keeps the saved
text and its hash whenever write mode of the note pane ends.

## Scope

Reviewed: the diff of a72078a; `src/core/editor/writer.rs`, `writer_active.rs`, `editor.rs`
(`update`, `life`); `src/core/docs.rs`; `src/core/app/files.rs` (`start_write`, `write_note`,
`finish_write`, `open_file`), `fit.rs`, `cursor_map.rs`, `tasks.rs`, `say.rs`, `selection.rs`,
`undo.rs` (`resume_log`), `version.rs` (`peek_at`, `peeked`), `files_state.rs` (`note`),
`files_text.rs`, `files_msg.rs`, `field_keys.rs` (`clipboard`); `src/core/ui/read_plan.rs`,
`read.rs` (`note_head`, `say_row_read`), `memo.rs`; `src/text/editor/mod.rs`, `history.rs`
(`resume`); `tests/document_text.rs`; the peek tests in `tests/worktree.rs` and `tests/branch.rs`;
the review of the first try and the design of the second try in the plan.

Not reviewed: steps 6.1 (c) to (g); the book. Not run: the build, the suite, the probes, the
mutations and the measurements, because `/data0` was above the 85 % limit for builds (90 % at the
start, 91 % at the end). Every finding below comes from reading the code; each one names the probe
that shows it.

Checked and found correct:

- Load (`Docs::loaded`): `written_docs` names the pane in read mode, a path whose write waits is
  skipped, and `external` gives the read-mode pane the library text through `rebase` with no
  operation of the history (D1-3 for read mode, UNDO-6). `holding` is still write mode and the
  float, so `NotWritten` in read mode marks no editor (D1-5) and read mode records no external
  operation.
- Outside while a write waits (`Docs::outside`): the merged text reaches the held draft.
- A write of zendo in read mode (task click, `title_into_file`, `change_doc`): `Rebase` gives the
  held draft the written text; in write mode `hold` returns, so autosave and `finish_write` keep the
  editor and its history (UNDO-4, UNDO-16, `keep_log` runs before `Mode(Read)`).
- Move (`Docs::follow` with `editors`): `Writer::moved` renames the held path; without `editors`
  the next fit holds the new path with a new version. Delete: no note, no hold; a file that comes
  back reaches the held draft through the next load.
- Float: `fit` takes the float out before `fit_screen`, so the pane behind holds its open document;
  `held` names only the pane, so the versions of the float (which start at 0) never key the read
  rows.
- Switching documents, a new note, worktree and session switches: the path differs, so the pane
  holds the new document with `after(before)`; the version of the pane only grows (D1-4).
- Write mode: `start_write` sends `StartOn`, a new editor with no selection, date selector or wanted
  column (D1-2); `resume_log` and `NotSaved` run as before; `fit_screen` does not hold in write
  mode, and the read rows are not computed in write mode (`draw_left`), so a key in write mode does
  no new work.
- Key: one version of the pane names one text in one `Writer`; the key adds the path, the head
  text and the width; `("held", version)` and the hash of the body do not share a domain.
- D1-1: every map of rows to lines (`cursor_to_read`, `say_row_read`, `say_in_read`,
  `read_context`, `click_task`) takes `doc_lines` and `fit::shown` at the same moment, and both
  follow the same key, so they agree; `cursor_to_editor` in `start_write` runs after `StartOn`,
  when the new editor is the held text.
- AGENTS.md: the changed files are below 300 lines (`files.rs` 290), the new functions below 70;
  the tests are in `tests/`, name DOC-1, DOC-2, UNDO-6 and FAIL-1, use a folder of their own and
  remove what an earlier run left (`common::repo`).

## Findings

| ID   | Severity | Location                        | Finding | Requirement | Outcome |
| ---- | -------- | ------------------------------- | ------- | ----------- | ------- |
| D5-1 | high     | `src/core/app/fit.rs:150`, `src/core/ui/read_plan.rs:69` | While a peek is on, `info::note` is the peeked note; in the main checkout its path is the held path, so `m` shows the text of the open document, not the one of `main`; in a worktree the peeked text gets held under the path of the main checkout. | FILES-45, FILES-47 | fixed |
| D5-2 | medium   | `src/core/app/files.rs:54`      | After write mode ends with whitespace at the end of the text, the held text keeps it while the save and the loglet trim it; the next `i` starts on the held text, and `resume` records the difference as an external operation. | UNDO-6, UNDO-12 | fixed |
| D5-3 | low      | `src/core/app/cursor_map.rs:8`  | The D1-1 condition "safe for a shorter source" is not done: `group`, `seen`, `unseen` and `source_to_shown` still index `src` without a bound. | FAIL-1 | fixed |
| D5-4 | low      | `src/core/ui/read_plan.rs:86`   | The version of one `Writer` keys a cache of the thread: two apps in one thread (a test that starts the app again on the same repo) give the same key to two texts. | DOC-1 | fixed |
| D5-5 | low      | `src/core/app/field_keys.rs:73` | A paste whose clipboard answer comes after `esc` edits the held draft in read mode: read mode shows a text that is not in the file, and the next write session records it as an external operation. | DOC-1 | fixed |
| D5-6 | low      | `src/core/ui/read.rs:242`, `src/core/editor/writer.rs:91` | Copies of the whole text that remain: `say_row_read` clones every line on each draw while a mark of "say it here" is in the note; `hold` joins and compares the text before it checks the mode; the tags of the head still hash the library body on each `read_key`. | - | fixed |
| D5-7 | low      | `tests/document_text.rs`        | Claims without a test (D1-7): that write mode starts on the held text, and that `say_row_read`, `say_in_read`, `read_context` and `click_task` take it; no test of the peek with a held document. | DOC-1 | fixed |
| D5-8 | low      | `src/core/ui/read_plan.rs:95`, `src/core/ui/read.rs:26` | Since 81810fb each `read_key` hashes the whole held text twice (the key of the text and the key of the tags), and a message calls `read_key` several times: on a note of 300 KB, `j` and a draw take 2.0 ms in release and 35 ms in debug, against 0.9 ms and 5.4 ms with keys of O(1). | BUDGET-1 | fixed |

### D5-1: the held text hides the peek

`Files::note` returns `peek.note` while a peek is on (`files_state.rs:179`), and `version::peeked`
gives it the path `cfg.root.join(doc)`.

- Main checkout (no worktree session): the open path is `root/doc`, the same as the peeked note.
  `hold_document` returns (same path), and `held_editor` matches the peeked note, so `read_rows`
  renders the held text, the text of the session. Holding `m` shows the working text with the head
  of `main`. At 1d409c5 `read_rows` rendered `note.body`, the text of `main`.
- Worktree session: the paths differ, so `hold_document` sends `Hold` with the peeked text under
  `root/doc`. With `m` held, `u` changes the peek without `peek_end` (`peek_key`: `u` is a peek key);
  the answer of `u` has the same path as the held one, so `u` shows the text of `main` under the
  head of `disk`. A load in between can also replace the held peek text with the library text of
  `root/doc`. Each peek also makes a new version and a new render.

The tests do not see it: `holding_m_and_u_shows_main_and_the_disk_until_the_key_goes_up` peeks
from worktree 1 and lets `m` go up before `u`; `holding_m_and_u_names_their_branch` checks only the
top line.

Probe (not run): `repo` with `a.md` committed on `main` as "body main" and changed on disk to
"body on disk", no session switch, `open_file(root/a.md)`, `key('m')`, then the screen contains
"body main". A second probe: `two_worktrees`, session 1, `m` down, answer, `u` down with `m` still
held, answer: the screen contains "body on disk".

Suggested fix: hold only the open document of the library, not the note on the screen: in
`hold_document` take `files.current()` and its library note (not `info::note`), and in
`held_editor` return none while `files.peek.on` is set, so a peek renders the peeked body. Add the
two probes as tests that name FILES-45 and FILES-47.

### D5-2: trailing whitespace becomes an external operation

`write_note` saves `text.trim_end()` and flushes the loglet with that text; in write mode `Rebase`
does nothing, so after `finish_write` the held draft keeps the text of the editor, with its
trailing spaces or a last line of only spaces. `start_write` joins the held lines and trims only
`'\n'`, so `StartOn` gets `"abc "` while the stored loglet has `"abc"`; `Editor::resume`
(`history.rs:165`) records `Op::diff(head, now)` with `record_external`. The next `ctrl-z` opens
the question about a change from outside (UNDO-12) for whitespace that zendo itself trimmed. At
1d409c5 `start_write` took `note.body`, the saved text, and recorded nothing. The window lasts until
a load replaces the held text; in the tests and after a look that does not reload, it does not
close. The new test `esc_after_an_empty_last_line_draws` covers only `'\n'`, which `start_write`
trims.

Probe (not run): open a note, `i`, type `x` and a space at the end, `esc`, `i`, then
`asks_external()` after `ctrl-z` (or the loglet has an external operation).

Suggested fix: give the held draft the saved text when write mode ends: in `finish_write` after
`cursor_to_read` (and in `open_file` after the save) send `Rebase` with the saved body, or make
`hold` take a text that differs only in its trailing whitespace without a new version; or start
write mode on `text.trim_end()` as `write_note` saves it. Add the probe as a test.

### D5-3: the maps are not safe for a shorter source

The design (b3) and D1-1 ask that `seen` and `group` be safe for a source shorter than the rows.
`unseen` reads `src[k]`, and `shown_to_source` and `source_to_shown` slice `src[first..=last]`
with `last` from `rows`. Today every caller passes lines and rows of the same key (see Checked), so
no panic is known; a later caller that pairs the rows of one text with the lines of another panics
again, as 660e21f did.

Suggested fix: clamp `last` to `src.len() - 1` in `group` and return the last row (or `(0, 0)`)
when `src` is empty or shorter than `line`; add a unit test in `cursor_map_tests.rs` with a source
shorter than the rows.

### D5-4: the version keys a cache of the thread

`memo` is thread-local, and the key of the read rows and the read geometry is the head text, the
path, the width and `("held", version)`. The version belongs to one `Writer` and starts at 0 in each
new `App`. Two apps in one thread on the same repo (tests that start the app again, which `cargo
test` runs in one thread each) hold the same document at version 1 with two texts, the same head
(same title and date) and the same width: the second app gets the rows of the first. Production has
one `App`, so no user sees it; a test can pass or fail for the wrong reason. The first review noted
the same for the float (D1-4, fix review).

Suggested fix: add an identity of the writer to the key, for example a number from a process-wide
counter that `Writer::default` takes, or start the versions of each writer from a process-wide
counter.

### D5-5: a late edit reaches the held draft in read mode

`clipboard` (`field_keys.rs:73`) sends `TypeStr` and `Touch` for `PasteInto::Editor` with no check
of the mode; the paste key asks the runtime for the clipboard (`write.rs:64`), and `esc` can come
before the answer. The pane draft is now the held document, so read mode shows the pasted text,
which is in no file and no save, and `start_write` carries it into write mode, where `resume`
records it as an external operation. At 1d409c5 the edit went to a hidden editor that `start_write`
replaced.

Suggested fix: drop an editor paste whose answer comes while the editor is not in write mode (check
`mode()` in `clipboard`), or let `editor::update` refuse text edits to the pane in read mode.

### D5-6: copies of the whole text that remain

Per message in read mode (Tick, `j`), the commit removes the hash of the body from `read_key` and
`read_rows`, and `doc_lines` clones only on a miss of the cache, at `esc`, at `i`, at a task click
and for the context of a selection or a question. What remains:

- `say_row_read` (`read.rs:242`) runs on each draw and clones every line while a mark of "say it
  here" is in the note (during an answer).
- `hold` (`writer.rs:91`) computes `editor.text()` and compares it before it checks the mode, so
  each write of zendo in write mode (autosave, `finish_write`) and each load in write mode joins
  the whole text for nothing; `Docs::write` copies the body once more for `Rebase`.
- `note_head` hashes `note.body` for the tags (`read.rs:26`) on each `read_key`, so the key is not
  O(1) and the tags come from the library text, not the held text.

Suggested fix: let `doc_lines` lend the lines (`Vec<&str>` or a closure over `&[String]`), check the
mode before the comparison in `hold`, and key the tags by the key of the text (the version when
held).

### D5-7: claims without a test

The four new tests cover the read view of a held text, the version at `i`, a load in read mode and
the D1-1 probe. By reading, these mutations would pass all four: `start_write` takes `n.body` again
(the version and the selection do not depend on the text); `say_row_read`, `say_in_read`,
`read_context` or `click_task` take `note.body` again; `hold_document` holds `info::note` during a
peek (D5-1). The `Rebase` of `Docs::write` is likely covered by
`tests/text_input.rs` (TEXT-14: no `☐` after the click), if no load comes between. Not run.

Suggested fix: add a test where the held text differs from `Note.body` and `i` starts on it; a test
of a task click and of `say_in_read` on a held text that differs from the library; the probes of
D5-1 and D5-2.

### D5-8: the fix of D5-4 hashes the whole text on each message

81810fb keys the held text by `memo::stamp(&editor.lines)` (D5-4) and the tags by the same hash
(D5-6), so each `read_key` hashes the held text twice, line by line, and a recap adds a third hash
of `note.body`. `fit_document`, `read_geometry` and `read_rows` each call `read_key`, so one
message hashes the text several times, also when nothing changed. Measured on a note of 306 KB
(6,000 paragraphs), the mean of 50 calls each:

| Build   | Code                                    | Tick     | `j`      | draw    | `j` and draw |
| ------- | --------------------------------------- | -------- | -------- | ------- | ------------ |
| debug   | 1d409c5                                 | 2.2 ms   | 2.0 ms   | 7.5 ms  | 9.4 ms       |
| debug   | 81810fb                                 | 5.6 ms   | 13.0 ms  | 22.0 ms | 35.1 ms      |
| debug   | 81810fb, text key = version             | 3.5 ms   | 6.8 ms   | 13.8 ms | 20.9 ms      |
| debug   | 81810fb, text and tags key = version    | 1.4 ms   | 0.24 ms  | 5.1 ms  | 5.4 ms       |
| release | 81810fb                                 | 0.23 ms  | 0.49 ms  | 1.5 ms  | 2.0 ms       |
| release | 81810fb, text and tags key = version    | 0.07 ms  | 0.01 ms  | 0.9 ms  | 0.9 ms       |

The release build stays inside the 8 ms of BUDGET-1 at 300 KB, and the cost grows with the size
of the note (about 4 ms more per message at 1 MB, by scale). Not a blocker for this part.

Suggested fix: compute the hash of the held text once, where the text changes: `Writer::hold` and
`rebase` already take the whole text, so they can keep its stamp in the draft (data, not a handle,
so MODEL-2 holds) and `read_key`, the tags and the recap take that stamp. Write mode does not
compute the read rows, so its keys need no stamp.

## Fix review

The fixes are in 81810fb. The critic built a copy of 81810fb (`git archive`), ran the suite, and
for each fix ran a mutation that undoes it, with the whole suite; probes that are not committed
checked the side effects.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D5-1 | 81810fb: `held_editor` returns none while a peek is on; `hold_document` holds `files.current()` with its library text | agent with a new context | accepted | Drop the peek check: `holding_m_in_the_main_checkout_shows_main` (tests/branch.rs) fails. Probe (worktree session 1, `m` held, then `u` with `m` still held, then both up): "body main" with `main · a.md`, then "body on disk" with `disk · a.md`, also after a Tick, then "body one"; the held path stays `.worktrees/1/a.md`. With `hold_document` on `info::note` again only that held path changes (the root path with the peek text); the screens stay right, because the peek check hides the held text, so no committed test pins this half and no user effect was found. Optional: add the probe as a test of FILES-47. |
| D5-2 | 81810fb: `finish_write` sends `Rebase` with the library text after `cursor_to_read` | agent with a new context | rejected | Drop the `Rebase`: `a_trimmed_save_is_no_change_of_another_writer` fails. Side effect checked: lines `"   "`, `"  "`, `""`, `""`, `"  "` after the text, cursor on the last: after `esc` the held text is the three saved lines, the read cursor is on row 3 ("text"), `k`/`j` move inside the rows, `i` starts at line 2 with no external operation. Not fixed: `open_file` in write mode (tree click, `enter` in the finder, `version.rs`, `spec.rs`, `steps.rs`) saves and goes to read mode without the `Rebase`; when it opens the same document, `hold_document` sees the same path and keeps the untrimmed text. Probe: `i`, `x` and a space at the end of a line, `open_file` of the same file, `i`: the held text is `"textx "` and `external_next()` is true (fails at 81810fb). Fix: the same `Rebase` after the save in `open_file`, or one function that ends write mode for both, and the probe as a test. |
| D5-3 | 81810fb: `rows` cut to the length of `src`; `v` bounded by `shown`; `row.saturating_sub(v)`; `align::split` bounded | agent with a new context | accepted | Drop the cut of `rows`, the bound of `v` (both maps), all three bounds, or the bound in `split`: each makes `a_shorter_source_or_shown_text_gives_a_place` fail (a panic). The test checks only that no panic comes; probed values: a source of two lines gives lines 0 and 1, an empty source gives `(0, 0)`. `source_to_shown` with rows past the shown text returns that row (`(5, 0)` for three shown rows); `Reader::Place` takes it, and no caller passes such rows today. |
| D5-4 | 81810fb: the key of the held text is `memo::stamp(&editor.lines)` | agent with a new context | accepted | Key by `("held", version)` again: `a_second_start_shows_its_own_text` fails. MODEL-2 holds (`the_model_holds_no_handle` passes). The cost of the hash is D5-8. |
| D5-5 | 81810fb: `clipboard` drops an editor paste while the pane is not in write mode and no float is open | agent with a new context | accepted | Drop the guard: `a_late_paste_changes_no_text_of_read_mode` fails. A paste into a float still goes to the float. |
| D5-6 | 81810fb: `doc_lines` lends a `Cow`; `hold` returns in write mode before it compares, and compares line by line with no join; the tags come from the held lines | agent with a new context | accepted | `say_row_read` now builds only a `Vec<&str>`, no copy of the lines. Left and accepted: the copy of the body for `Rebase` in `Docs::write` (one per write of zendo, not per message) and the recap hash of `note.body` (as at 1d409c5, only while a recap shows). The hashes that the fix adds per message are D5-8. |
| D5-2 | db98100: `hold_saved` (the `Rebase` with the library text) at both ends of write mode, `finish_write` and `open_file`; test `an_open_in_write_mode_holds_the_saved_text` | agent with a new context | rejected | Drop `hold_saved` in `open_file`: the new test fails (whole suite, only that test). Not fixed: `find_enter` (`src/core/app/find.rs:197`), the `?` question in Notes mode, sends `Mode(Read)` without `hold_saved`; the finder opens in write mode (`open_find` saves and keeps write mode). Probe with keys only: `i`, `x` and a space at the end of a line, `alt-/`, `?what`, `shift-tab`, `enter`, then `i`: the held text is `"textx "`, the file `"textx\n"`, and `external_next()` is true. With `hold_saved` after that `Mode(Read)` the probe passes. The other `Mode(Read)` sends: `chat.rs:17` and `terminal.rs:28` run only outside write mode, `find.rs:207` follows `open_file`. Fix: one function that ends write mode (save, `Mode(Read)`, `hold_saved`) for `finish_write`, `open_file` and `find_enter`, and the probe as a test; `files.rs` has 300 lines, so the function may need another file. Minor, not a blocker: `hold_saved` takes `writer.path()`, the path of the float when one is open; `open_file` with a float over write mode ends the write mode of the pane and rebases the float path, so the pane keeps the untrimmed text. No key reaches it (the finder does not open in a float), only a direct `open_file`. |
| D5-8 | db98100: `hold` keeps `(version, hash of the lines)` in the draft; `held_hash()` gives it while the version matches; `read_key` and the tags take it | agent with a new context | rejected | No stale hash: each change of `lines` bumps the version (`touch`, `changed`, `set_lines`, `after`), `external` in write mode goes through `set_lines`, and an assert in `held_hash` that the hash equals `stamp(lines)` holds in the whole suite. MODEL-2 holds (data only; `the_model_holds_no_handle` passes). Not fixed: `hold` makes the hash only when the text is new; when the saved text equals the lines (the common `esc`, or `i` and `esc`), `hold_saved` returns early, the version of write mode no longer matches, and `read_key` hashes the whole text again on each call until another document opens. Measured on a note of 333 KB, mean of 50: debug, fresh open: Tick 1.60 ms, `j` 0.29 ms; after `i`, a char, `esc`: Tick 6.21 ms, `j` 14.20 ms. Release: 0.08 and 0.03 ms, then 0.24 and 0.50 ms: the numbers of 81810fb. Fix tried in the copy: in the same-text return of `hold`, set the hash for the current version when `held_hash()` is none: after `esc` Tick 1.59 ms and `j` 0.30 ms in debug, and the suite passes with the assert. Add a test that `held_hash()` is some after `i`, an edit and `esc`. |
| D5-2 | 13812ac: `set_mode` calls `Writer::keep_saved` when the note pane leaves write mode, whatever sends `Mode(Read)` (`finish_write`, `open_file`, `find_enter`): the text becomes `text.trim_end()` with the cursor clamped into it; `hold_saved` goes; unit test `the_end_of_write_mode_holds_the_saved_text` | agent with a new context | accepted | Drop the call in `set_mode`, whole suite: `the_end_of_write_mode_holds_the_saved_text`, `an_open_in_write_mode_holds_the_saved_text` and `a_trimmed_save_is_no_change_of_another_writer` fail. Probe of the finder (`i`, `x ` at the end of a line, `alt-/`, `?what`, `shift-tab`, `enter`, `i`): read mode, held `"# A\n\ntextx"`, file `"# A\n\ntextx\n"`, `external_next()` false (failed at db98100). Same trim as a save: `write_note` saves `format!("{}\n", text.trim_end())` and flushes `text.trim_end()`, and `Files::text_of` drops only the `'\n'` of that body, so the held text equals `text_of` of the saved file. A new note with only whitespace ends as `"#"`, which `write_note` does not save (no path, `trim() == "#"`); an empty document ends as `""` with the cursor at 0, 0, no panic. `keep_saved` works on the draft of the pane, not on `active()`: with a float over write mode, the float closes with `esc` and the pane keeps `"textx "` in write mode; the next `esc` trims it. Read cursor: lines `"   "`, `"  "`, `""`, `""`, `"  "` after `text`, cursor on the last: after `esc` the held text is three lines and the read cursor is on the row of `text` (`cursor_to_read` maps the clamped cursor); `"texty   "` with the cursor at its end gives read column 4, the last char. The `?` path still runs no `cursor_to_read` (as before this part; not a finding). |
| D5-8 | 13812ac: `keep_saved` makes the hash for the version that read mode starts with; `hold` refreshes an old hash when the text is the same | agent with a new context | accepted | Drop the hash in `keep_saved`: `the_end_of_write_mode_holds_the_saved_text` fails. Measured on a note of 300 KB, debug, mean of 50: fresh open Tick 1.39 ms, `j` 0.21 ms; after `i`, a char, `esc` Tick 1.37 ms, `j` 0.22 ms; after `i`, `esc` Tick 1.38 ms, `j` 0.22 ms; `held_hash()` is some each time (db98100: 6.21 and 14.20 ms after the edit). Not covered, not a blocker: dropping the refresh in `hold` fails no test, and `keep_saved` already gives the hash after each end of write mode, so that branch is a second guard without a test. |
| D5-7 | 81810fb: `write_mode_starts_on_the_held_text`, `the_task_click_takes_the_held_text`, the D5-1 and D5-2 tests | agent with a new context | accepted | `start_write` on `n.body`: `write_mode_starts_on_the_held_text` fails. `click_task` on the library lines: `the_task_click_takes_the_held_text` fails. `say_in_read` and `read_context` on the library lines: no test fails. Not a blocker: both only read, the held text differs from the library only while a write waits or a load is due, and they call the same `doc_lines` as the tested `click_task`; a test of `say_in_read` on a held text would still close the gap. |

## Observations without a finding

- A CRLF file keeps `'\r'` at the end of each held line (`Editor::new` splits at `'\n'`), where
  `plain` and `lines()` dropped it before. ratatui drops control chars on the screen, and the task
  click now keeps the line ends of the file; only the width of a wrapped line can be one more.
- The name `written_docs` no longer fits: it names the documents that the editors hold.

## Checks run

Review of the findings (a72078a), from reading only:

- `df -h /data0`: 90 % at the start, 91 % at the end, above the 85 % limit: no build, no
  `cargo clippy`, no `cargo nextest run`, no probe, no mutation, no measurement.

Fix review (81810fb), in a copy of the commit (`git archive`), `/data0` at 50 to 54 %:

- `cargo nextest run`: 1,622 tests, 1,621 passed, 1 failed: `this_checkout_is_the_zendo_repo`,
  which needs a git checkout and fails in every copy.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- Mutations, each with the whole suite: the fourteen behind Fix review (D5-1: three, D5-2: one,
  D5-3: four, D5-4: one, D5-5: one, D5-7: four); each fix that is accepted
  makes at least one committed test fail when it is undone, except the `hold_document` half of
  D5-1 and the `say_in_read` and `read_context` claims of D5-7.
- Probes (not committed): the peek with `m` and `u` held in a worktree (passes), `esc` after lines
  of only spaces (passes), `open_file` of the same document in write mode (fails: D5-2), the values
  of the bounded maps, and the measurement of D5-8 in debug and release at 1d409c5 and 81810fb.

Fix review (db98100), in a copy of the commit (`git archive`), `/data0` at 52 to 54 %:

- `cargo nextest run`: 1,623 tests, 1,622 passed, 1 failed: `this_checkout_is_the_zendo_repo`.
- `cargo clippy --all-targets -- -D warnings`: no warning. `files.rs` has 300 lines, the limit.
- Mutation: `hold_saved` out of `open_file`, whole suite: only
  `an_open_in_write_mode_holds_the_saved_text` fails.
- Assert in `held_hash` that a hash that it gives equals `stamp(lines)`, whole suite: no failure,
  also with the tried fix of D5-8.
- Probes (not committed): the `?` question of the finder from write mode (fails: D5-2; passes with
  `hold_saved`), `open_file` with a float over write mode, the finder in a float (does not open),
  `held_hash()` after open, `j`, `i`, `esc`, an open from write mode (none only after `esc`), and
  Tick and `j` on 333 KB in debug and release, at db98100 and with the tried fix.

Fix review (13812ac), in a copy of the commit (`git archive`), `/data0` at 54 %:

- `cargo nextest run`: 1,624 tests, 1,623 passed, 1 failed: `this_checkout_is_the_zendo_repo`.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- Mutations, each with the whole suite: the call of `keep_saved` out of `set_mode` (three tests
  fail), the hash out of `keep_saved` (one test fails), the hash refresh out of `hold` (no test
  fails).
- Probes (not committed): the `?` question of the finder from write mode (passes), the read cursor
  after trimmed blank lines and trailing spaces, a float over write mode, a new note and an empty
  document at the end of write mode (unit level), and Tick and `j` on 300 KB in debug before and
  after `i`, a char, `esc`.
- Nit, not a finding: the doc comment of `set_mode` (`writer_active.rs:26`) keeps the old first
  line "The note pane goes into `mode`." above the new one.
