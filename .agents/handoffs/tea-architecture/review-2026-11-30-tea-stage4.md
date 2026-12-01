---
status: "completed"
date: "2026-11-30"
scope: "branch tea-architecture, stage 4 (layout, pure view, hit map): 07bdf0f..4c23e17 without c091335 and 0fb9684, at head 29b1601; and cc38b27 (R-15, R-16 of the stage 2 review)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 4 of the move to the core and the runtime

The review covers the layout, the plans that `update` and the view share, the cache of the view
and the hit map of the mouse, and the fix of R-15 and R-16 of the stage 2 review. The critic
rejected the stage: the cache of the view held a full render for each move of the cursor and for
each chunk of a streamed answer, and a click on a modal layer reached the elements under it. The
critic accepted the fixes of R-15 and R-16, and found a race that R-16 left (B-1). Three re-checks
found five more defects near the fixes (F-1 to F-5); each finding is fixed and accepted, and the
time and the float swap of the draw wait for stage 5.

## Scope

Reviewed: `src/app/{fit,step,target,mouse,selection,pointer}.rs`, `src/runtime/pointer.rs`,
`src/ui/{screen,hits,frame,memo,read_plan,write,delta_pane,chat_plan,float,mod,thread}.rs`, the help
part of `src/ui/overlays.rs`, the tests of the stage, and for `cc38b27` `files_apply.rs`,
`writer.rs`, `work.rs`, `tests/rename.rs`, `perform_files.rs`, the order of the executor.
Comparison runs at `07bdf0f^`.

Not reviewed: `tree_plan` in detail, the draw of the chat, `terminal_mouse.rs`, the mouse paths
of the key float and the tips, `Cmd::ReadScreen` with tables, a rename in a git worktree, a
rename while a float is open, clippy and the full suite.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| S4-1 | high | `src/ui/memo.rs:12` | The cache of the view had a limit of entries and none of their size: memory grew by a full render of the document for each move of the cursor in write mode, and of the message for each streamed chunk. | VIEW-6 | fixed |
| S4-2 | medium | `src/app/mouse.rs:34`, `src/ui/float.rs:16`, `src/ui/mod.rs:131` | A click on the help or on the float reached the session buttons, the tree rows and the panes under it (before the stage too). | MOUSE-1, MOUSE-4, MOUSE-5 | fixed |
| S4-3 | medium | `src/ui/find.rs:32` | With the find panel open, a terminal of 9 rows or less stopped zendo with a panic (before the stage too). | LAYOUT-1 | fixed |
| S4-4 | low | `src/app/fit.rs:12` | `App::draw` writes the time into the model and swaps the state of the float during the draw. | VIEW-1 | skipped |
| B-1  | low | `src/app/files_ops.rs:104`, `src/app/files_apply.rs:66` | A save between the move of a rename and its answer wrote to the old name, and a second file came. | FILES-13 | fixed |
| F-1  | medium | `src/app/files_apply.rs:14` (at f878d41) | The first fix of B-1 moved the editor before the answer: a save before the refusal of a rename onto a name that a file has went to that file, was refused, and the text was lost. | FILES-13, WRITE-3 | fixed |
| F-2  | low | `src/app/fit.rs:66`, `src/ui/frame.rs:100` (at f878d41) | With the help over the float, a click on a key of the help made no button: the fit of the screen behind dropped it, and `cover` dropped the float element. | REKEY-1, MOUSE-1 | fixed |
| F-3  | low | `src/ui/memo.rs:30` (at f878d41) | An input of more than half the weight of a generation turned both generations over in each frame: the messages of the transcript were rendered again each time. | VIEW-6 | fixed |
| F-4  | medium | `src/ui/mod.rs:141` (at 3367f21) | The key float that a key of the help in the float opens was drawn behind the float: the user did not see it, and it took the next key; the tip menu had the same place. | REKEY-1, MOUSE-1, VIEW-12 | fixed |
| F-5  | medium | `src/app/mouse.rs` (at 5945c13) | A question over the float is in the middle of the screen; an answer outside the float rectangle closed the float and was not taken (the music question since 5945c13, the external question before). | MOUSE-1, LOFI-12, UNDO-12 | fixed |

### S4-1: the cache of the view has no size limit

Suggested fix: limit the cache by size, or keep only the last result for each kind and width.

### S4-2: a click on a modal layer reaches the elements under it

Suggested fix: give the core only the elements of the top modal layer, or let the layer clear
the elements of the frame that it covers; the MOUSE-1 test asserts that the covered element does
not act.

### S4-3: the find panel on a low terminal

Suggested fix: compute the height of the list in an order that cannot give a minimum above the
maximum.

### S4-4: the draw of the runtime writes into the model

Suggested fix: give the view the time as a parameter, and draw the screen behind the float from
a borrowed view of its state.

### B-1: a save between the move of a rename and its answer

Suggested fix: move the editor and its writes when the move is asked for, and undo that on a
refusal.

### F-1: a refused rename loses the text of the editor

Suggested fix: do not move the editor before the answer, or keep a save that waits behind the
move and do it on the old name after a refusal.

### F-2: a key of the help in the float takes no click

Suggested fix: follow the key button with the focus and the mode of the float, and keep the
float element after `cover`.

### F-3: a large input turns the generations of the cache over

Suggested fix: keep heavy results apart from the generations.

### F-4: the key float is behind the float

Suggested fix: draw the dialogs of the whole screen after the float, with their buttons.

### F-5: an answer outside the float closes the float

Suggested fix: give a click on an answer to its question before the click off the float.

## Fixes

- S4-1: each result of the cache has the weight of its input; a generation ends at 256 KB of
  input or 2,048 results. Test: `ui::memo::tests::the_cache_holds_a_bounded_weight`. The
  experiments of the critic: write mode 236 MB at 800 moves (1,000 MB before the fix), 2,000
  short chunks 128 MB (356 MB), 3,000 long chunks 1,136 MB (5,183 MB; before the stage 565 MB at
  1,500).
- S4-2: `Frame::cover` forgets each element that the frame drew before a modal layer; the float
  and the help call it before they draw. Tests: `tests/pane_click.rs::a_click_in_the_float_does_not_reach_the_screen_behind`,
  `a_click_in_the_help_does_not_reach_the_screen_behind`, `ui::frame::tests::a_modal_layer_covers_the_elements_under_it`.
- S4-3: the list of the find panel takes `min(body / 2).max(1)` rows. Test:
  `tests/find.rs::the_find_panel_draws_on_a_low_terminal`.
- B-1 (first fix, f878d41): a move from the file tree moved the document, the editor and its
  writes when it was asked for. The critic rejected it (F-1).
- B-1 and F-1 (second fix): the editor follows the file at the answer of the move again. The
  runtime does the commands in order: after a move it gives the commands that still name the old
  file to the moved file (`Context::placed`), until the model says that it follows the new name
  (`Cmd::NoteFollowed`, for each kind of move). A refused move maps nothing, so a save goes to the
  old file. Tests: `tests/rename.rs::an_autosave_between_the_move_and_its_answer_goes_to_the_new_name`,
  `an_autosave_before_a_refused_rename_keeps_the_text`, `a_refused_rename_leaves_the_editor_on_the_old_name`,
  `app::files_apply::tests::the_runtime_forgets_a_move_when_the_model_follows_it`.
- F-2: `rekey.follow` runs in `App::fit` after the float swap, with the state in front; the help in
  the float keeps `fr.float` after `cover`. Test: `tests/float.rs::a_click_on_a_key_of_the_help_in_the_float_makes_a_button`.
- F-5: an open question takes the mouse before the click off the float, as the tips and the key
  float do: only its answers count. Test: `tests/float.rs::a_question_over_the_float_takes_an_answer_outside_it`.
- F-4: `ui::draw_over` draws the music question, the tips and the key float after the float.
  Test: `tests/float.rs::the_key_float_shows_over_the_float`.
- F-3: a result of an input of more than 64 KB is kept apart from the generations, the last four
  of them. Test: `ui::memo::tests::a_large_document_does_not_push_the_messages_out`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| R-15 (stage 2) | cc38b27 | the critic of the review | accepted | the test fails without the fix; the visit follows a move to another folder |
| R-16 (stage 2) | cc38b27 | the critic of the review | accepted | the reported case is closed; B-1 is the race that is left |
| S4-1 | f878d41 | the critic of the review | accepted | write mode stays at 236 MB; the long stream equals the state before the stage at each count (1,136 and 1,138 MB at 3,000) |
| S4-2 | f878d41 | the critic of the review | accepted | its click scans pass; nothing near it broke; found F-2 |
| S4-3 | f878d41 | the critic of the review | accepted | no panic at any small size, with the find panel too |
| B-1 | f878d41 | the critic of the review | rejected | the race is closed, and a refused rename loses the text (F-1) |
| S4-4 skip | - | the critic of the review | accepted | `update` sets the time again first; stage 5 has the plan |
| R-13 (stage 2) | aa04d1e | the critic of the review | accepted | no start leaves "Reading the notes…" on the screen |
| B-1 | 3367f21 | the critic of the review | accepted | one file under the new name; two renames before the first answer leave only the last name |
| F-1 | 3367f21 | the critic of the review | accepted | the text is saved in the old file after the refusal, and the other file keeps its text |
| F-2 | 3367f21 | the critic of the review | accepted | the first click makes a button, the second opens the key float; found F-4 |
| F-3 | 3367f21 | the critic of the review | accepted | its two tests pass; five heavy results in each frame still all miss, with no cost seen in the program (not proven) |
| F-4 | 5945c13 | the critic of the review | accepted | the key float, the tips and the music question show over the float and take their clicks and keys as without it; found F-5 |
| F-5 | df36743 | the critic of the review | accepted | an answer outside the float is taken and the float stays; without a float the question takes the mouse as it takes the keys |

## Checks run

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,369 tests passed after the fix of F-5; `cargo test --doc` passed.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S4-4 | The float swap goes with the editor component, and the time becomes a parameter of the view of each component. | Handoff, section 7.3, stage 5 |
