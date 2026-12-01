---
status: "completed"
date: "2026-11-30"
scope: "branch tea-architecture, stage 5 part 1 (S1 to S7e): the code commits of 0b56fd4..870be41, and aa04d1e (the fix of R-13 of the stage 2 review)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 1 of the move to The Elm Architecture

The review covers the overlay stack, the layers of the layout, the backdrop of the mouse, the
float as a second editor of the writer, the mode in the editor, the focus behind the float, the
key routing to the active panel, and the fix that says "Reading the notes…" before the documents
come. The key routing of 870be41 keeps the routing of 645f250 except for the changes that the
journal admits, and the layers give the areas that the draws used before. The review found five
defects: two regressions of the stage around the float, one older loss of data that the stage
makes easy to fix, one place that waits too long, and a gap in the fix of R-13.

## Scope

Reviewed: `src/core/app/{overlays,input,writer,float,fit,step,mouse,files,files_text,info,say,chat,field_keys,selection,attention,wake,version,spec,terminal,rekey}.rs`,
`src/core/ui/{layers,screen,overlays,hits,frame,float,write,mod,chip_view,tips,rekey}.rs`,
`src/core/work/{mod,review,title}.rs`, the tests of the stage, and for `aa04d1e`
`src/core/ui/{read,tree}.rs`, `src/core/app/new.rs`, `tests/core_messages.rs`. Comparison runs at
`0b56fd4` (a worktree of the copy). The experiments are in
`/data0/tmp/critic-s5p1/tests/critic_s5p1.rs`, outside the repository.

Not reviewed: the draw of the find panel and of the chip window in detail, a float over a session
on the full screen, the offline mode, the agent events of the board, the text of the specs.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| S5-1 | medium | `src/core/app/field_keys.rs:88` | A paste in a float that stands over the find panel goes into the find query, not into the float; over a question of a file action it goes into the field of the question (that part before the stage too). | OVERLAY-2, OVERLAY-5, FLOAT-10 | fixed |
| S5-2 | medium | `src/core/app/say.rs:115`, `src/core/app/selection.rs:135` | Since S7c, `say` (and an alt-drag) in the float moves the focus of the screen behind to the chat, and it stays there after `esc`. | FLOAT-3, FLOAT-10 | fixed |
| S5-3 | high | `src/core/app/files.rs:13`, `:119`, `:127`, `:148` | While a float is open, an outside change of the document of the note pane in write mode does not reach its draft, and the next save of the note pane writes the old text over the change (before the stage too). | UNDO-6, UNDO-13, WRITE-12, WRITE-3 | fixed |
| S5-4 | low | `src/core/app/files.rs:33`, `src/core/app/float.rs:44` | A place to open that comes while a float is open waits, and `close_float` does not apply it: the file shows at the old scroll, and a later load of the documents makes the view jump. | DOC-9, INTER-9 | fixed |
| S5-5 | low | `src/core/ui/tree.rs:76`, `tests/core_messages.rs:184` | The fix of R-13 adds a text that no requirement states, and no test covers the text of the tree. | - | fixed |

### S5-1: a paste in a float goes to the field under it

`paste_into_field` asks `field_now`, which gives the file prompt first and then the find query
when `overlays.has(Find)`: a fixed order, not the top of the stack. Before 8028377 the find panel
was a mode that the float swapped out, so the paste went into the float. The keys go to the float;
only the bracketed paste of the terminal goes under it. `sync_visit` (`src/core/work/mod.rs:55`)
also asks `has(Find)` and counts no visit of the note of a float over the find panel (not proven).

Proof: `r1_a_paste_in_a_float_over_find_goes_into_the_float` fails at 870be41 (the query is
`PASTED`, the float `# \n\n`) and passes at 0b56fd4; `r1b_…_over_a_file_prompt…` fails at 870be41.

Suggested fix: let `field_now` give a field only when its overlay is the top of the stack
(`overlays.top()` is `FilePrompt` or `Find`), so that a paste goes to the active panel.

Note (re-check of c7dd347): the paste into a float over the find panel or over a file prompt is
fixed (`r1`, `r1b` pass), and `sync_visit` counts the float over the find panel. Still wrong: with
the help over the find panel and the note pane in write mode, `field_now` gives no field, and the
paste goes into the note under the find panel and the help (`"PASTED# Idea…"`). At 870be41 it went
into the find query. Proof: `g1_a_paste_under_the_help_over_find_does_not_reach_the_note` fails at
c7dd347 and passes at 870be41. A paste must go to the active panel or nowhere: while an overlay
without a field is on top (the help, the tips, the key float, a question, the chip window),
`paste_in` shall drop it or give it to that overlay, not to the panes under the stack. Also
`paste_into_field` still checks `files.prompt().is_some()` before the find panel, so a paste into
the find panel over a file prompt does not run the search (not proven).

Note (re-check of 0e939f5): `g1`, `r1`, `r1b` pass; the search runs only when the find panel is the
active panel, and the paste key (`clipboard` with `PasteInto`) waits with the keys, so its panel
does not change. Still wrong: `paste_in` dropped the filter `writer.float().is_none()` of the
terminals, so a paste in a float over a session or a terminal on the full screen (FLOAT-14) goes to
the terminal, and the float gets nothing. Proof: `critic_g2_a_paste_in_the_float_over_a_full_screen_terminal`
(added to `tests/terminal.rs` in the copy) fails at 0e939f5 and passes at c7dd347. Suggested fix:
let the arm of `Overlay::Float` type the paste into the editor and return, before the terminals.

Note (re-check of b3ae348): fixed. `g1`, `r1`, `r1b`, `g3` (a paste into the find panel over a file
question goes into the query, and the search runs) and
`a_paste_in_the_float_over_a_full_screen_terminal_goes_into_the_float` pass. Against 870be41 the
paste changed only where an overlay without a field is on top (the help, the tips, the key float,
a question, the chip window, the popup of a worktree): it is dropped now, where it went to the
chat, a terminal or the editor under the overlay; OVERLAY-2 and CLAUDE-50 ask for that. With no
overlay, the tree filter, a terminal of the chat pane, a session on the full screen and the chat
take it as before; the hold view drops it as before.

### S5-2: `say` in the float changes the pane of the screen behind

`start_say` and `mouse_to_chat` (the alt-drag) set `focus = Claude`. Before S7c the float swapped the focus
back at its close; now the focus stays on the chat. FLOAT-3 says that `esc` shows the screen as
it was (the same pane), and FLOAT-10 that a key in the float does not move the focus. The journal
admits the change, but no requirement allows it.

Proof: `r3_say_in_the_float_leaves_the_focus_behind`: a note in read mode, `alt-n`, text, save,
`ctrl-shift-s`, `esc`: the focus is `Claude` at 870be41 and `Note` at 0b56fd4.

Suggested fix: do not move the focus while a float is open (`open_panel` and the two sites keep
`focus` when `writer.float()` is some), or change FLOAT-3 and FLOAT-10 with the user first.

Note (re-check of c7dd347): `r3` passes. No other key of the float moves the focus: `add_to_chat`
and `add_line_to_chat` give it back, the keys of a pane are filtered by `key_float`, and a click in
the float has no pane under it. `open_panel` still shows the chat pane behind the float, as before
the stage.

### S5-3: an outside change behind the float is lost

`notes_loaded`, `change_doc` and `note_outside` merge a change only into the active editor
(`writer.path()` and `writer.mode()` of the float), and `note_written` marks only the active
draft as not saved. The draft of the note pane keeps the old text, not dirty; its next save sends
the old text with the new text of the disk as its base, so the runtime writes it over the change.
The same path drops the failure of the save that FLOAT-4 does before the float opens (not proven).
Before the stage the draft waited in `Behind` with the same result; since S6a the writer has both
drafts, so the fix is local.

Proof: `r2_an_outside_change_behind_the_float_is_not_lost` fails at 870be41 and at 0b56fd4 (the
file has the old text after the save); `r2b_control_no_float…` passes without the float.

Suggested fix: give `Writer` a lookup of the draft by path (the float and the note pane), and let
the four sites merge into or mark the draft that holds `path`, in whatever mode the note pane is.

Note (re-check of c7dd347): `r2` passes. `notes_loaded`, `change_doc`, `note_outside` and
`note_written` now address each draft that writes `path` (`Writer::holding`), the note pane only
in write mode; read in the diff, not run separately for `note_written`.

### S5-4: the place of a file that opened behind the float

`place_when_open` returns while a float is open and keeps `files.place`; only `notes_loaded` and
`when_open` call it. A step of the transcript or `open_session_doc` (a look at the disk) that
comes while a float is open opens the file behind it, and after `esc` the note pane shows it at
the scroll of the file before. The next load of the documents, for any cause, jumps the view.

Proof: `r6_a_step_that_opens_behind_the_float_opens_at_its_line`: after `esc` the view is at
(scroll 67, row 99); after `reload` and `settle` it is at (0, 0). Without the float it opens at
(0, 0) (`r6b`). At 0b56fd4 the file did not open at all.

Suggested fix: call `place_when_open` when the float closes (in `close_float`, after
`take_float`), and let `open_file` address the view of the note pane, not the active one.

Note (re-check of c7dd347): `r6` passes. `close_float` is the only path that ends a float (`esc`,
a click off it, `quit`, `[ → spec ]`); `open_file` still calls `view_mut().to_top()` on the float,
which `fit` corrects.

### S5-5: the fix of R-13 has no requirement and an untested branch

"Reading the notes…" in the read pane and in the Notes view of the tree is a new behavior that no
requirement states (CORE-7 says only that the first frame does not wait); AGENTS.md asks for a
requirement when a fix corrects behavior that none covers. The test asserts only the read pane.

Proof: deleting the line of `src/core/ui/tree.rs:76` leaves `cargo nextest run` green (1383
passed).

Suggested fix: add a requirement for the text while the first documents have not come (to the
spec of the start or of the read pane, with the user), and a test that opens the Notes view of
the tree before `NotesLoaded`.

Note (re-check of 6e2a081): fixed. NOTE-36 in `docs/zendo/notes.md` states the text, with the words
of the user; `the_first_frame_does_not_wait` names NOTE-36 and checks the notes view of the tree.
Deleting the line of `src/core/ui/tree.rs:77` now fails that test.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S5-1 | c7dd347 | a critic with a new context that did not write the fix | rejected | A paste under the help over the find panel now goes into the note in write mode (`g1`). |
| S5-1 | 0e939f5 | a critic with a new context that did not write the fix | rejected | A paste in a float over a full-screen terminal goes to the terminal (`critic_g2`). |
| S5-1 | b3ae348 | a critic with a new context that did not write the fix | accepted | `g1`, `g2`, `g3`, `r1`, `r1b` pass; no other paste path changed in a way that no requirement allows. |
| S5-5 | 6e2a081 | a critic with a new context that did not write the fix | accepted | NOTE-36 states the text; the test of the first frame fails without the line of the tree. |
| S5-2 | c7dd347 | a critic with a new context that did not write the fix | accepted | `r3` passes; no other key of the float moves the focus. |
| S5-3 | c7dd347 | a critic with a new context that did not write the fix | accepted | `r2` passes; the four sites address each draft that writes the path. |
| S5-4 | c7dd347 | a critic with a new context that did not write the fix | accepted | `r6` passes; `close_float` is the only end of a float. |

## Checks run

- `cargo nextest run` at 870be41: 1383 passed, 3 skipped.
- `cargo clippy --all-targets -- -D warnings` at 870be41: no warning.
- `tests/critic_s5p1.rs` in the copy at 870be41 and at 0b56fd4, as above. Two experiments are
  not findings: `r4` (the status bar under the help in the theme picker shows THEME; the journal
  admits that the status bar shows the mode of the pane) and `r5` (its assertion was wrong:
  opening another file leaves write mode also without a float).
- Mutation of `src/core/ui/tree.rs:76`: the suite stays green.
- Re-check at c7dd347: `cargo nextest run` 1387 passed, 3 skipped; `cargo clippy --all-targets --
  -D warnings` no warning; `r1`, `r1b`, `r2`, `r3`, `r6` pass; `g1` fails (S5-1).
- Re-check at 0e939f5: `cargo nextest run` 1388 passed, 3 skipped; clippy no warning; `g1`, `r1`,
  `r1b` pass; `critic_g2` fails (S5-1).
- Re-check at b3ae348: `cargo nextest run` 1389 passed, 3 skipped; clippy no warning; `g1`, `g2`,
  `g3`, `r1`, `r1b` pass.
- Re-check at 6e2a081: `cargo nextest run --test core_messages --test traceability --test
  doc_limits` 24 passed; with the line of `src/core/ui/tree.rs:77` deleted, `the_first_frame_does_not_wait` fails.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
