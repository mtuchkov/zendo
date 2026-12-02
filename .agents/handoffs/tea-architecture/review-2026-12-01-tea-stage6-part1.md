---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 6.1 (a) and (b): bff7313 (the version of the text of an editor) and 660e21f (one text of the open document in both modes)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 1 of the move to The Elm Architecture

The review covers the first two steps of stage 6.1 (DOC-1): `Editor::version`, which each change
of the text makes greater, and the read mode that renders the text of the editor of the note pane
instead of `Note.body`. The editor now holds the open document in read mode (`Docs::sync_document`),
takes changes of the library as a merge, and write mode starts on it without a new editor. Probe
tests (not committed) ran the real app through `Driver` at 660e21f and at bff7313, and four
mutations ran against the full test suite. The result: the version is bumped by every writer of
the editor of a document, but 6.1b has a crash on a common key sequence, keeps stale write-mode
state and read-mode history into write mode, and restarts the version with each new editor; three
of its four claims have no test.

## Scope

Reviewed: the diffs of bff7313 and 660e21f; every writer of `Editor.lines` (`src/text/editor/*`,
`src/core/editor.rs`, `src/core/chat_input/*`); `src/core/docs.rs`,
`src/core/editor/writer.rs`, `src/core/editor/writer_active.rs`, `src/core/app/files.rs`,
`src/core/app/undo.rs` (`resume_log`), `src/core/app/cursor_map.rs`, `src/core/app/tasks.rs`,
`src/core/app/version.rs` (the peek), `src/core/app/float.rs`, `src/core/ui/read_plan.rs`,
`src/core/ui/read.rs`; DOC-1 to DOC-8 and the UNDO and WRITE requirements that the change touches.

Not reviewed: steps 6.1 (c) to (g), which are not written yet; the book.

Checked and found correct: the edits of `src/text/editor` (`insert`, `split_line`, `backspace`,
`delete`, `delete_word_back`, `enter`, `wrap_code`, `delete_selection`, `wrap_marks`,
`quote_lines`, `date_key`) call `touch`; undo, redo, `external`, `set_text` and `clear_text` go
through `set_lines`; `hard_wrap` and `Msg::Line` call `changed`; `flush`, `resume` and `Cursor`
change no text; the no-op paths of `backspace` and `delete` return before `touch`. The float keeps
the pane out of `sync_document` and out of the `held` read view, and `close_float` sends
`FilesMsg::TakePlace`, so the pane catches up when the float closes. A peek keeps both apart too.
`Outside`, `change_doc` and a read-mode task click reach the read-mode editor through `holding` or
through the next `sync_document`, and the result is the library text.

Observation without a finding: `peek_end` and `peek_tick` change the peek without a docs message,
so a change of the library during a peek reaches the editor only with the next non-editor docs
message; a probe could not show a stale frame, because another docs message came first.

## Findings

| ID    | Severity | Location                                   | Finding | Requirement | Outcome |
| ----- | -------- | ------------------------------------------ | ------- | ----------- | ------- |
| D1-1  | high     | `src/core/app/cursor_map.rs:66`            | `esc` after an empty last line in write mode panics: the read rows come from the editor text, the source lines from `Note.body`, and the save trims the end. | DOC-1, FAIL-1 | skipped |
| D1-2  | medium   | `src/core/app/files.rs:50`                 | Write mode on the kept editor brings back the selection and the date selector of the last write session; a typed char replaces that selection. | - | skipped |
| D1-3  | medium   | `src/core/docs.rs:198`                     | Read-mode merges are recorded as external operations of the in-memory loglet, also zendo's own writes; write mode keeps them only when no loglet is stored, so `ctrl-z` asks to undo a change made while reading. | UNDO-6, UNDO-16 | skipped |
| D1-4  | medium   | `src/core/editor/writer.rs:89`             | The version restarts at 0 with each new editor (each open in read mode, `StartNew`), so the same document gets a version number again with another text. | DOC-1 | fixed |
| D1-5  | low      | `src/core/editor/writer_active.rs:67`      | A failed write reported in read mode now marks the read-mode editor not saved, and write mode starts dirty and autosaves without an edit; no requirement or test states it. | WRITE-3 | skipped |
| D1-6  | low      | `src/core/docs.rs:189`                     | Each non-editor docs message (each read-mode cursor key, each key of the find field) joins and copies the whole text two times to compare it; `read_rows` clones the whole note on each call; after D1-1's trimmed save the two texts never become equal. | - | skipped |
| D1-7  | low      | `src/core/ui/read_plan.rs:22`              | Three claims of 660e21f have no test: mutations that render `Note.body` again, that start write mode with a new editor, and that drop the bump of `Msg::Line` all pass the suite. | DOC-1 | skipped |
| D1-8  | low      | `src/core/chat_input/chips.rs:243`         | bff7313 bumps the version of the chat input in `rename_chip` only; `take_slash`, the chip delete, `take_at` and `next_pick` change `input.lines` without it. | - | fixed |

### D1-1: a panic when write mode ends below the text

Steps (probe, real app): open a note, `i`, the cursor to the end, `Enter`, `esc`. Result at
660e21f: `index out of bounds: the len is 3 but the index is 3` in `cursor_map::unseen`, from
`source_to_shown` in `cursor_to_read` in `finish_write`. At bff7313 the same steps pass.
`write_note` saves `text.trim_end()`, so `Note.body` has fewer lines than the editor; `read_rows`
(`held`) renders the editor text with its empty last lines, and `cursor_to_read` maps the editor
cursor with `note.body.lines()` as the source. `say_row_read` (`src/core/ui/read.rs:246`) has the
same mismatch while a mark of "say it here" is on such a line; `click_task` mixes `note_text`
(library) with the rows of the editor text.

Suggested fix: give every mapping between read rows and source lines the text that `read_rows`
renders (the editor lines while `held`): `cursor_to_read`, `say_row_read`, `click_task`. Make
`seen`/`group` safe for a source shorter than the rows. Add a test with the steps above.

### D1-2: stale write-mode state in the kept editor

Probe: `i`, a selection (`Anchor((2, 0))`, cursor `(2, 5)`), `esc`, `i`: the anchor is
`Some((2, 0))` at 660e21f and `None` at bff7313. `start_write` keeps the editor when its path is
the open document, and `Msg::Cursor` moves only the cursor; `anchor`, `date` and `want_x` stay.
`type_over` replaces a selection with the typed char, so the first key of the new write session
deletes text that was selected in the last one.

Suggested fix: when write mode starts on the kept editor, reset its session state (anchor, date
selector, `want_x`, `dirty`) and keep only the text and its version, for example in a
`Writer::resume_on` that `start_write` calls instead of `StartOn`.

### D1-3: the read-mode history reaches write mode

Probe: a note with no stored loglet, a change on disk while read mode shows it, `reload`, `i`,
`ctrl-z`: `asks_external()` is true at 660e21f and false at bff7313. `sync_document` merges each
library change with `Msg::External`, and `Editor::external` records it with `record_external`.
That covers zendo's own writes too (a task click in read mode, `title_into_file`), which UNDO-6
does not call external. When a loglet is stored, `resume` replaces the history, so the same
reading gives one operation (UNDO-15) or many, by whether the document was saved before. While
the note stays open, the in-memory loglet grows with every outside change.

Suggested fix: in read mode take the library text as the new base of the history, with a new
version and no loglet operation (a `Msg` that sets the text and `History::of(text)` as a
document); or rebase the history to the document text in `start_write` before `resume_log`.

### D1-4: the version restarts with each new editor

Probe: open A (version 0), `i`, type `x`, `esc` (version 1), open B, open A again: version 0,
with the text `x# Undo…` where version 0 was `# Undo…` before. `start_on`, `start_new` and
`Editor::take` build a new `Editor` whose `version` is 0. DOC-1 gives the version to the text of a
document; 6.1 (c) is to key the geometry of the document by it, and a reused number lets a stale
geometry pass as current.

Suggested fix: carry the counter over when the editor is replaced (`new.version = old.version + 1`
in `start_on` and `start_new`), or take versions from one counter of the writer, so a version is
never used twice in a run.

### D1-5: a failed write marks the read-mode editor

`holding` now includes the note pane in read mode, so `Msg::NotWritten` after `finish_write`
sets `dirty` on the read-mode editor. With the editor kept, write mode starts dirty; `wake`
autosaves at once (no `last_edit`, idle is `Duration::MAX`). At bff7313 write mode started with a
new, clean editor. The retry can be right under WRITE-3, but no requirement or test says so, and
`written_docs` still says that only write mode writes the pane.

Suggested fix: decide the behavior. Either keep `not_written` on `written_docs` (write mode and
the float), or keep the new behavior, say it in the docs of `holding` and `written_docs`, and add
a test for the retry.

### D1-6: the cost of the comparison after each docs message

`sync_document` runs after every message except `Msg::Editor`: `Reader` (each `j`, `k`, page,
word move), `Field`, `Find`, `Tree`, `Work`. Each run builds `editor().text()` (a join) and
`body.trim_end_matches('\n').to_string()`, and clones the path. `read_rows` clones the whole
`Note` and formats the editor text on each call from `update` and from the view, before the memo.
While the editor text differs from the library only by the trailing whitespace that the save
trims, each run also sends an `External` that changes nothing.

Suggested fix: compare without allocation
(`editor.lines.iter().map(String::as_str).eq(body.trim_end_matches('\n').split('\n'))`), or run
the comparison only when the library text or the editor path changed. Pass the text to
`read_rows` as a borrowed `&str` instead of a cloned `Note`.

### D1-7: missing tests for 6.1b

Mutations, each with `cargo nextest run`: `held = false` in `read_rows` (render `Note.body`):
all 1587 tests pass. `if true` in `start_write` (a new editor each time): all pass. `e.dirty =
true` instead of `e.changed()` for `Msg::Line`: all pass. Only the mutation of `holding` back to
write mode fails tests (three). D1-1 shows what the missing test of the read view lets through.

Suggested fix: add tests that the read view renders the editor text (with an edit that is not in
`Note.body`), that write mode keeps the version of the read-mode editor, and that a task click in
write mode makes the version greater; name DOC-1.

### D1-8: the chat input bumps the version in one place only

bff7313 adds `self.input.changed()` to `rename_chip`, but `take_slash` (`slash.rs:91`), the chip
delete (`chips.rs:243`), `take_at` (`at.rs:148`) and `next_pick` (`composer.rs:164`) write
`input.lines` without it. The chat input is no document, so DOC-1 does not ask for it, but the
code now says both.

Suggested fix: call `changed()` in each writer of `input.lines`, or drop the one call and state
that the version belongs to the editors of documents.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D1-1 | 38c4eba (revert of 660e21f) | a critic with a new context that did not write the fix | accepted | `git diff 660e21f^ 38c4eba -- src` shows only the commits between (9433e99, e096c74), not one line of 660e21f. Probe P1 (open, `i`, to the end, `Enter`, `esc`, draw) panics at 660e21f (`cursor_map.rs:18`) and passes at 38c4eba and 4f63a7a. The plan (Stage 6, 6.1 notes) states the condition for the next try. |
| D1-2 | 38c4eba | a critic with a new context that did not write the fix | accepted | Probe P2 (`i`, `shift-right` x3, `esc`, `i`): the anchor is `Some((0, 0))` at 660e21f and `None` at 38c4eba and 4f63a7a. The plan states the condition. |
| D1-3 | 38c4eba | a critic with a new context that did not write the fix | accepted | `Docs::sync_document` is gone and `holding` is back to write mode and the float, the source of bff7313, so read mode makes no external operation. The plan states the condition. |
| D1-4 | 4f63a7a | a critic with a new context that did not write the fix | accepted | `start_on` and `start_new` give the new editor `before + 1` with `Editor::after`. Four mutations each fail `a_new_text_goes_on_from_the_version_before`: no `after` in `start_on`; no `after` in `start_new`; `after` sets `before`; `after` keeps 0. Probe P4 (`i`, `x`, `esc`, open B, `i`, `esc`, open A, `i`): the version of the pane only grows at 4f63a7a; at 38c4eba it falls from 1 to 0. Observation: each new float starts its own editor at 0 (`Float::new`); a cache keyed by the version in 6.1 (c) must also key by the editor (pane or float). |
| D1-5 | 38c4eba | a critic with a new context that did not write the fix | accepted | `holding` takes the pane only in write mode again, so `NotWritten` in read mode marks no editor. The plan states the decision to take. |
| D1-6 | 38c4eba | a critic with a new context that did not write the fix | accepted | The comparison of `sync_document` and the clone of `read_rows` are gone with the revert. The plan states the condition. |
| D1-7 | 38c4eba | a critic with a new context that did not write the fix | accepted | The three claims without a test are undone. The plan names the three tests that the next try needs. |
| D1-8 | 4f63a7a | a critic with a new context that did not write the fix | accepted | `rename_chip` no longer calls `changed`; no other writer of the chat input calls it (`grep changed()` in `src/core/chat_input`: none). Nothing to mutate: the change removes a call, and the suite passes. Note: the statement that the version belongs to the editors of documents is only in the commit message; the doc comments of `version` and `changed` cite DOC-1 and say no more. |

## Checks run

- `cargo clippy --all-targets -- -D warnings` at 660e21f: no warnings.
- `cargo nextest run` at 660e21f: 1587 passed, 3 skipped.
- Probe tests (not committed), through `Driver`, at 660e21f and at bff7313: P1 read-mode external
  then `ctrl-z` (D1-3), P2 selection across modes (D1-2), P3 `NotWritten` in read mode (D1-5), P4
  version after reopen (D1-4), P5 and P5b an empty last line then `esc` (D1-1), P6 a library
  change during a peek (no finding).
- Mutations: four, listed in D1-7.
- Fix review at 4f63a7a, in a separate clone: `cargo clippy --all-targets -- -D warnings`: no
  warnings; `cargo nextest run`: 1589 passed, 3 skipped; `cargo test --doc`: ok. Probes P1, P2 and
  P4 (not committed) at 660e21f, 38c4eba and 4f63a7a; four mutations of the D1-4 fix.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D1-1 | The change was undone; the next try of step 6.1 (b) carries these as conditions. | `.agents/handoffs/tea-architecture-plan.md`, Stage 6, 6.1 notes |
| D1-2 | The change was undone; the next try of step 6.1 (b) carries these as conditions. | `.agents/handoffs/tea-architecture-plan.md`, Stage 6, 6.1 notes |
| D1-3 | The change was undone; the next try of step 6.1 (b) carries these as conditions. | `.agents/handoffs/tea-architecture-plan.md`, Stage 6, 6.1 notes |
| D1-5 | The change was undone; the next try of step 6.1 (b) carries these as conditions. | `.agents/handoffs/tea-architecture-plan.md`, Stage 6, 6.1 notes |
| D1-6 | The change was undone; the next try of step 6.1 (b) carries these as conditions. | `.agents/handoffs/tea-architecture-plan.md`, Stage 6, 6.1 notes |
| D1-7 | The change was undone; the next try of step 6.1 (b) carries these as conditions. | `.agents/handoffs/tea-architecture-plan.md`, Stage 6, 6.1 notes |
