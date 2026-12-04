---
status: "completed"
date: "2026-12-03"
scope: "the merge commit 5223610b of the branch tea-architecture: the port of the tabs, the links and the jumps of main (dbf4d821, PR #65 and #66) into the core and the runtime"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the merge of the tabs, the links and the jumps (5223610b)

The review covers the merge commit `5223610b` (parents `43d74d9f`, the branch, and `dbf4d821`,
`main` 0.140.6): the port of the tabs of the note pane, the links and the jumps from the methods of
`App` into a core that decides and a runtime that does (ADR 0028). It was done because the port
changed 29 conflicts by hand and no one ran the real TUI (M4). Result: the port keeps each
requirement in the step-by-step world of the test driver, and all 2,059 tests pass, but it has
three defects that only the new architecture can have (MRG-1 to MRG-3), each with a failing
probe; MRG-1 breaks TABS-3 on the real key of an agent session.

## Scope

Reviewed: each file that `main` changed between the merge base `c3caf61c` and `dbf4d821` (45
files), against the place where the port put it: `src/core/app/note_tabs.rs`, `jumps.rs`,
`link_open.rs`, `writes.rs`, `held.rs`, `step.rs`, `cmd.rs`, `msg.rs`, `pointer.rs`, `version.rs`,
`chat.rs`; `src/core/ui/tab_row.rs`, `back_button.rs`, `screen.rs`, `hits.rs`;
`src/docs/link_find.rs`; `src/runtime/perform.rs`, `perform_files.rs`; `src/setup/doc_tabs.rs`;
the tests `tests/doc_tabs.rs`, `tests/jumps.rs`, `tests/links.rs`, `tests/transcript_selection.rs`
and the unit tests, each compared with its version on `main` (`git show dbf4d821:<path>`).

Not reviewed: the real TUI in a terminal (no run; the probes use the test `Driver`); the code of
`main` was read, not built or run (one debug target, disk limit); the text of the three
specifications and of ADR 0031 beyond the `prev`/`next` chain of M5, which is one chain
(`key-hints` → `side-panels` → `tabs` → `links` → `jumps`).

The probes are in the worktree `.worktrees/critic-s0-merge`, file `tests/probe_merge_tabs.rs` (not
committed): six tests that fail, one for each of MRG-1, MRG-2, MRG-4, MRG-5 and two for MRG-3, and
one check that passes (the keys that come before `LinkFound` play after it, in their order).

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| MRG-1  | high     | `src/core/app/chat.rs:35`, `src/core/app/note_tabs.rs:21` | After the key of an agent session, the document of the session that the user left is written into the active tab of the new session before the screen follows: the new session loses that tab and does not come back to its active tab. | TABS-3, TABS-4 | fixed (8594af29) |
| MRG-2  | medium   | `src/core/app/note_tabs.rs:134` | In write mode a tab change waits for `NoteWritten` with no hold of the input: a key that comes before the answer is typed into the document that the user left, and is saved there. The wait has no limit. | TABS-11 | fixed (8594af29, ec9a3b6d) |
| MRG-3  | medium   | `src/core/app/link_open.rs:56`, `src/core/app/held.rs:67` | `LinkFound` has no ticket: an answer that comes after the wait of 2 s ended opens its target, or starts write mode, over the document that the user shows by then; it also counts as the answer of another ask that waits. | LINK-8 | fixed (8594af29, ec9a3b6d) |
| MRG-4  | low      | `src/core/app/note_tabs.rs:192`, `:64` | "is not here" and the sync of the active tab use the facts of the last look: a tab whose file came back a moment ago says "is not here" while the file opens, and its tab is not synced until the next look. | TABS-4 (M3) | fixed (8594af29, 3c648bd8) |
| MRG-5  | low      | `src/core/app/jumps.rs:23`, `:38` | The way back of a jump keeps rows of the screen (`scroll`, `row`, `col`) and no place in the text (`text: None`): after a change of the width, the back button leads to another line. `main` has the same defect; the branch has the rule and the field for it. | JUMP-2, DOC-4 | fixed (8594af29) |
| MRG-6  | medium   | `tests/links.rs`, `tests/doc_tabs.rs` | No test names `FindLink`, `LinkFound`, `OpenOutside`, `AfterWrite::Tab` or the hold of the input: the order of `FindLink` after `WriteNote` (`cmd.rs:252`), the hold until the answer and its limit can be removed and each test still passes, since the driver does each command at once. | LINK-8, JUMP-3, TABS-11 | fixed (8594af29) |
| MRG-7  | medium   | `src/setup/doc_tabs.rs:36`, `src/core/app/note_tabs.rs:14` | `Tabs` and `Jump` are a model with nine `pub fn (&mut self)` and two `pub` fields, changed from three root files through `tabs_mut`; they live in `src/setup`, where the counters `model_changers` and `parent_doors` do not look, so the counters stay equal (M1). | MODEL-3, COMP-1 | fixed (8594af29) |
| MRG-8  | low      | `tests/doc_tabs.rs:78`, `:357` | The tests of TABS-3 change the session with `Driver::switch_session`, a direct step whose look is done at once: they pass with MRG-1. On `main` the same call was the whole path of the key. | TABS-3 | fixed (8594af29) |
| MRG-9  | low      | `tests/transcript_selection.rs:103` | `a_drag_up_from_the_top_row_scrolls_and_a_press_does_not` proves that the edge timer is there, not that the scroll goes up (`edge_drag` is in a private module). `a_drag_at_the_edge_scrolls_at_its_wakes` proves the direction up; no test proves the direction down, as on `main`. | PANES-52 (M2) | fixed (8594af29) |
| MRG-10 | low      | `tests/doc_tabs.rs` (dropped), `src/setup/doc_tabs_tests.rs:189` | `the_cross_of_a_copy_closes_the_copy` is a unit test of `Tabs::close_at` now. The click path is covered by `a_click_on_the_cross_closes_the_tab`; `Tabs::sync` removes a copy at the first step, so no click reaches a copy. | TABS-20 (M2) | no change needed (a unit test of the same name covers it) |
| MRG-11 | low      | `src/core/app/files.rs:40` | A link to a line past the end says "the file has no line 99 anymore: ¯\\_(ツ)_/¯", the text of INTER-15 for a file that changed; a link names a line that the file never had. The test asserts only "no line 99". | LINK-10 (M3) | fixed (8594af29) |
| MRG-12 | low      | `src/core/app/version.rs:104` | The rename of the tabs has only the unit test of `Tabs::rename`: no test renames a file in zendo and looks at the tabs. Same on `main`. | TABS-14 | fixed (8594af29) |
| MRG-13 | medium   | `src/core/app/note_tabs.rs:217`, `:236`, `src/core/app/files_open.rs:79` | After the fix of MRG-4 (`8594af29`) no tab says "is not here": for a file deleted a moment ago the pane shows the text that the library kept, and for a file that a look found missing the pane is empty, both with an empty flash line. `not_here` runs in neither case, and no test fails when it is removed. `5223610b` and `main` said it for the second case. | TABS-4 | fixed (3c648bd8) |
| MRG-14 | low      | `src/core/app/held.rs:131`, `src/core/app/note_tabs.rs:174` | The fixes add behavior that no requirement states: the tab change that is dropped at 2 s with "the document is not saved yet: the tab stays", the input that waits for the open of the target document, and the reload of the documents for a tab whose file a look found missing. The plan has them as M7; the specifications do not. | AGENTS.md, failure requirements | no change needed (the user removed two of the behaviors in ec9a3b6d and retired TABS-15; the reload stays) |
| MRG-15 | low      | `src/core/app/version.rs:80` | No test fails when `track_session_doc` loses its `follows()` guard: the active tab hides the last document of the session. | FILES-50 | fixed (3c648bd8) |
| MRG-16 | low      | `src/core/app/note_tabs.rs:196`, `:211`, `src/docs/disk.rs:118` | The question "is the file of the tab there" is a read of the whole file as UTF-8 text (`Cmd::Read`, `read_to_string`): a file that is there and is no UTF-8 text, or that the user cannot read, says "is not here". Each show of a tab reads its file a second time, beside the open. `main` asked whether the file exists. | TABS-4 | fixed (6e411d4e) |

### MRG-1: the key of a session writes the old document into the tabs of the new session

`switch_session` sets `state.session` and asks for a look; the screen follows the session at the
answer of the look (`disk_seen` → `follow_session`). On `main` `follow_session` ran inside
`switch_session`. In the same step of the key, `wake::after` → `files::settle` → `track_recent` →
`sync_active_tab` runs with the new session and the document of the old one (when the last settle
is 250 ms old, the usual case for a key after a pause), and each tick before the answer does the
same. `Tabs::sync` replaces the document of the active tab. Probe
`probe_a_session_key_keeps_the_tabs_of_the_session`: session 0 has `a.md`, `b.md` (active);
session 2 shows `c.md`; `F6` gives session 0 the tabs `a.md`, `c.md` and shows `c.md`. The same
gap writes `session_docs` in `track_session_doc` (by reading; not probed apart from the tabs).

Suggested fix: do not sync the tab or the last document while the screen has not followed the
session: `sync_active_tab` and `track_session_doc` return while the library waits for the look of
the follow (a fact that `Files` gives, such as `follows()`), or keep with the open document the
session that it belongs to and sync only when it is `state.session`. Make MRG-8 with it.

### MRG-2: a key after the tab key edits the document that the user left

`when_saved` asks for the write and parks `AfterWrite::Tab(change)`; write mode stays on until
`NoteWritten`. On `main` the save and the change were one call. Probe
`probe_a_key_after_the_tab_key_does_not_edit_the_document_left`: `alt-,` in write mode, then `q`
before the answer: `b.md` holds `q` (`after_write` saves the new text on purpose, line 148). The
second save is not waited for: when it fails, the editor is in read mode on another document. A
write that never answers leaves the change parked with no limit and no message.

Suggested fix: hold the input from `when_saved` until the parked step runs or is dropped, with
`held::Ask::Hold` and `Answered`, as `ask_link` does: the keys play after the change, on the new
tab. Then `after_write` needs no second save. Add the limit of `held` to the flash line ("the
document is not saved yet") when it ends the wait.

### MRG-3: a late answer of a link acts on a later state

`ask_link` holds the input, at most 2 s (`held::LIMIT`); `link_found` takes each `LinkFound` as
the answer of now. Probes `probe_a_late_answer_of_a_link_opens_nothing` (the answer opens
`src/a.rs` over `c.md`, which the user opened after the limit) and
`probe_a_late_answer_of_no_link_starts_no_write_mode` (`NoLink::Write` starts write mode on
`c.md`). A late answer also runs `Ask::Answered`, which ends the wait of a later ask (a second
link, a paste) before its own answer: its held keys play too early. The window needs a search that
takes over 2 s: `FindLink` is in order behind each write, and reads the notes folder and a file.

Suggested fix: give `FindLink` and `LinkFound` a `Ticket` (`shared::Latest`), kept in the model
with the ask; `Ask::Late` and each new ask make it old; `link_found` drops an answer whose ticket
is not the latest and does not send `Answered` for it.

### MRG-4: the facts of the last look

`show_active_tab` and `shown_tab` ask `files.is_there`, which is the answer of the last look, up
to 1 s old. Probe `probe_a_file_made_a_moment_ago_is_here`: a file that a look found missing and
that came back says "docs/b.md is not here" and opens. A file that no look knows counts as there,
so a new file is not affected; TABS-19 gets fresh facts, since the session follows at a look.

Suggested fix: say "is not here" from the answer of the open (`DocumentOpened` with no text),
not before the open; let `shown_tab` take the document that the model holds as open (it has a
body), not the fact of the look.

### MRG-5: the way back of a jump in rows

Probe `probe_the_way_back_survives_a_new_width`: a jump at 120 columns, back at 70: the cursor is
on a paragraph, not on the link.

Suggested fix: keep `text` in `Jump.back` as `sync_active_tab` does (`view.at()`), and go back
with `Place::At { .., text }`, which puts the cursor on its place in the text.

### MRG-6: the new messages and commands have no test of their own

Suggested fix: tests with `Driver::commands_of` and `Driver::alone`, as the probes do: `ctrl-enter`
gives `WriteNote` before `FindLink`, and `Cmd::in_order` is true for it; a key before `LinkFound`
waits and plays after it (the check `check_the_keys_before_the_answer_play_after_it` can move as
it is); `enter` where no text can be a link asks for nothing; the limit of 2 s; MRG-1 to MRG-3.

### MRG-7: `Tabs` as a component (M1)

The rules of the core are met in the letter: `cargo test --test core_source --test core_update`
passes with equal baselines; the IO and clock checks scan `src/core` and see the three new files,
which have none (the search is in `src/docs/link_find.rs`, called by `perform_files::find_link`);
no key literal; the view writes only its cache; `Rows.tabs` is in the layout. The counter of
MODEL-3 does not see `Tabs`: by its own rule it would add about 12 (nine functions, two fields,
`tabs_mut`). The same holds for the other fields of `State` (`session`, `session_docs`,
`recent`), which the branch has had since before the merge.

Suggested fix: make it a component now; it is small. `src/core/tabs.rs` with `Tabs` (private
fields, serde kept for `State`), `Msg` (`Sync`, `Open`, `Show`, `Step`, `Close`, `CloseAt`, `Jump`,
`Back`, `Rename`; `TabChange` is most of it already) and `update(&mut self, Msg) -> Out`. Callers:
15 lines of `note_tabs.rs`, 3 of `jumps.rs`, 2 of `version.rs`, reads in `branch.rs` and
`tab_row.rs`; 25 unit tests of 195 lines change from calls to messages; one test writes `active`
in a state file (through serde, not the field). About 400 lines touched, no behavior change. MRG-1
and MRG-5 change the same functions: do them first, or in the same part.

### MRG-13: "is not here" is never said

Probes `a_tab_of_a_deleted_file_says_it_is_not_here` and
`a_tab_of_a_file_that_a_look_found_gone_says_it_is_not_here` in `tests/probe_merge_fix.rs` of the
worktree: both fail at `8594af29` with an empty flash line. `show_active_tab` says nothing now,
and `document_opened` calls `not_here` only for an answer with no blocks whose path became the
current document, which a missing file does not give.

Suggested fix: let the answer of the open tell that the file could not be read (`read` is none and
the library has no text of it, or has a text and the file is gone), and say "is not here" there
for the document of the active tab; in the second case drop the kept text or mark it. Keep the
two probes as tests.

### MRG-14, MRG-15

Suggested fix: MRG-14: ask the user for the three behaviors, then add them to `tabs.md` and
`links.md` as detailed requirements (the identifiers come with the review of the user). MRG-15: a
test of a session with no tab whose last document stays through the key of another session, or
remove `session_docs` as a second source when the tabs always hold it.

### MRG-16: "is not here" for a file that is there

Probe `p3_a_tab_of_a_file_that_is_not_utf8` in `tests/probe_merge_last.rs` of the worktree:
`docs/l.txt` holds the bytes `caf\xe9`; a `ctrl`-click on its link opens the tab `l.txt` with an
empty pane and the flash line "docs/l.txt is not here", and each tab key that shows it says so
again. `tab_read` takes `text.is_some()` of `Msg::WasRead` as "the file is there", and
`disk::read` gives no text for each failure of `read_to_string`.

Suggested fix: let the runtime answer the question that the core asks: a source or a command
that tells whether the path is a file (`Path::is_file`, no read of its text), and say "is not
here" only for that answer. Add the probe as a test.

### MRG-8 to MRG-12

Suggested fix: MRG-8: the tests of TABS-3 press the key of the session (`F6` to `F10`) at a time
250 ms after the last step, then give the look. MRG-9: assert the direction through the screen
(the first row after a wake is earlier), and add the direction down. MRG-10: no change. MRG-11:
give `Place::Line` of a link its own text ("the file has no line 99: it opens at its last line",
as `main`), and assert it. MRG-12: a test that renames a file with a tab in zendo.

## Requirements and their tests

"Strong": a test on the branch fails without the behavior, and is equal to the test of `main`
(the changes are the names of the new API). "Weaker": see the note.

| Requirement | Test on the branch | Grade |
| ----------- | ------------------ | ----- |
| TABS-1, TABS-2 | `a_link_opens_a_tab_and_a_second_open_shows_it`, `a_ctrl_click_opens_the_file_at_its_line`; unit tests of `Tabs` | strong |
| TABS-3 | `each_session_has_its_own_tabs`, `a_session_comes_back_to_its_active_tab` | weaker: not the key (MRG-8); fails in real use (MRG-1) |
| TABS-4 | `the_keys_and_a_click_change_the_tabs`, `the_active_tab_holds_what_the_note_pane_shows`, the tests of the tree, find and `]` | strong in the driver; "at once" while a document opens has no test |
| TABS-5, TABS-12 | `tab_row_tests`, `an_inactive_tab_has_the_color_of_an_inactive_session_button`, `a_wide_tab_leaves_room_for_the_marks` | strong |
| TABS-6, TABS-7 | `a_tab_outside_the_repository_has_the_danger_color`, `theme_tests` | strong |
| TABS-8, TABS-9, TABS-10 | `the_keys_and_a_click_change_the_tabs`, `a_click_on_the_help_changes_no_tab` | strong |
| TABS-11 | `a_change_of_the_tab_saves_the_document`, `a_tab_key_with_one_tab_keeps_write_mode`, `an_empty_new_note_does_not_hold_the_tab` | weaker: nothing between the key and the answer (MRG-2) |
| TABS-13 | `the_tabs_stay_after_a_restart`, `an_active_index_past_the_end_lets_the_cursor_move` (now through the state file: stronger) | strong |
| TABS-14 | `a_rename_changes_each_tab_of_the_file` (unit) | weaker, as on `main` (MRG-12) |
| TABS-15 | `a_failed_save_keeps_the_tab` | strong |
| TABS-16 | `each_tab_keeps_its_place` | strong |
| TABS-17 | `at_most_twelve_tabs_open`; three unit tests | strong |
| TABS-18 | `a_click_on_a_mark_shows_the_hidden_tab` | strong |
| TABS-19 | `a_tab_of_a_document_missing_in_the_session_stays`, `the_tab_of_a_deleted_document_takes_the_next_one` | strong, with a look before |
| TABS-20 | `a_click_on_the_cross_closes_the_tab`, `a_click_on_the_float_closes_no_tab`; unit `the_cross_of_a_copy_closes_the_copy` | strong; one test dropped to a unit test (MRG-10) |
| LINK-1, LINK-2 | `a_ctrl_click_opens_the_file_at_its_line`, `a_plain_click_places_the_cursor`, the six tests of the click, `a_link_to_the_open_document_*` | strong |
| LINK-3, LINK-7 | `link_find_tests` (moved from `link_open_tests`, equal), `link_ref_tests` | strong |
| LINK-4, LINK-12 | `a_web_address_goes_to_the_program_of_the_system`, `a_failed_program_is_said` | strong |
| LINK-5, LINK-6 | `link_ref_tests`, `a_note_link_counts_only_in_markdown` | strong |
| LINK-8 | `enter_opens_the_link_under_the_cursor`, `enter_in_the_transcript_opens_the_link` | weaker: no test of the wait (MRG-3, MRG-6) |
| LINK-9 | `a_plain_click_places_the_cursor`, `a_ctrl_drag_selects_and_opens_nothing` | strong |
| LINK-10 | `a_line_past_the_end_opens_at_the_last_line` | strong; other wording (MRG-11) |
| LINK-11 | `a_note_link_opens_its_note_or_says_it_is_not_found`, `a_missing_target_of_an_explicit_link_is_said` | strong |
| LINK-13 | `the_float_has_no_jumps` | strong |
| JUMP-1 | `a_link_inside_the_document_jumps_and_the_button_leads_back`, `a_jump_from_write_mode_finds_the_heading_of_the_new_text`, `a_jump_past_the_end_has_its_button_at_the_last_line` | strong |
| JUMP-2 | the same, `the_button_works_beside_the_tree_and_the_chat` | strong at one width (MRG-5) |
| JUMP-3 | `a_heading_of_another_document_opens_at_the_heading`; unit tests | strong; the order after the write has no test (MRG-6) |
| JUMP-4, JUMP-5, JUMP-6 | `jumps_go_back_one_at_a_time`; `jumps_go_back_one_at_a_time_and_do_not_stay`, `a_rename_keeps_the_jumps` | strong |
| JUMP-7 | `the_button_stays_in_the_note_pane`, `the_button_works_beside_the_tree_and_the_chat` | strong |

Each acceptance test that the three specifications name is a test function on the branch.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| MRG-1 | `8594af29` | a critic with a new context that did not write the fix | accepted | `sync_active_tab` and `track_session_doc` return while `Files::follows()`. The probe passes as `a_session_key_keeps_the_tabs_of_the_session`; without the guard of the tab it fails. Two session keys before the first look, with ticks between, keep the tabs of each session (probe `two_session_keys_before_the_look`). `follows()` clears at the answer of the look that was asked for; a look that never answers leaves the tabs unsynced with no message, as the session itself stays unfollowed. |
| MRG-2 | `8594af29` | a critic with a new context that did not write the fix | accepted | `when_saved` holds the input until `NoteWritten`; a failed write and the limit of 2 s drop the change and play the keys into the text. Without the hold three tests of `tests/tab_waits.rs` fail; without `write_is_late`, `a_late_write_keeps_the_tab` fails. The second save of `after_write` is gone. |
| MRG-3 | `8594af29` | a critic with a new context that did not write the fix | accepted | The ticket is a `Latest` in `Held`, one for the app, never reset: an answer after the limit, or of a search that a newer one replaced, tells `Stale` and sends no `Answered`. With a stale answer taken as fresh, or with the limit that does not make the search old, the two tests of the late answer fail. |
| MRG-4 | `8594af29` | a critic with a new context that did not write the fix | rejected | The file that came back opens with no "is not here" (`a_file_made_a_moment_ago_is_here` passes; it fails without the reload). But the message is lost for a file that is missing: MRG-13. The reload is a command (`LoadNotes` with a ticket, on the ordered lane), asked only for a tab whose file the last look found missing, not on the loop. |
| MRG-5 | `8594af29` | a critic with a new context that did not write the fix | accepted | `Jump.back` has the place in the text, and the way back uses `Place::At`. `the_way_back_survives_a_new_width` fails with `text: None`. |
| MRG-6 | `8594af29` | a critic with a new context that did not write the fix | accepted | `tests/tab_waits.rs`, 14 tests. Mutations caught: `FindLink` not in order, no hold of the tab change, a stale answer taken, no limit drop, no wait for the open. |
| MRG-7 | `8594af29` | a critic with a new context that did not write the fix | accepted | `src/core/tabs.rs`: private fields, `Msg`, `Out`, `update` as the only `&mut self` with `pub`; `Docs` owns one `Tabs` for each session; `core_source` and `core_update` pass with baselines not changed, and the component is in `src/core`, where they look. The mirror `state.session_tabs` is written after each message of the tabs and after a rename, and read once, at `StateLoaded`: no other code writes it; a probe compares both after session keys and after a restart. A failed write of the state file leaves the model right, and the next save writes all tabs. |
| MRG-8 | `8594af29` | a critic with a new context that did not write the fix | accepted | The tests of TABS-3 in `tests/doc_tabs.rs` press the key after 300 ms. They still pass without the guard, since both sessions show the same document; `a_session_key_keeps_the_tabs_of_the_session` is the test that fails. |
| MRG-9 | `8594af29` | a critic with a new context that did not write the fix | accepted | `a_drag_past_an_edge_scrolls_to_its_side_and_a_press_does_not` proves both directions on the screen. |
| MRG-10 | `8594af29` | a critic with a new context that did not write the fix | accepted | No change, as suggested. |
| MRG-11 | `8594af29` | a critic with a new context that did not write the fix | accepted | `Place::LinkLine` says "the file has no line 99: it opens at its last line"; the test asserts the whole text and fails with the other wording. |
| MRG-12 | `8594af29` | a critic with a new context that did not write the fix | accepted | `a_rename_in_zendo_changes_the_path_of_its_tab` fails without `TabsRenamed`, and checks the state file after a restart. |
| (addition) | `8594af29` | a critic with a new context that did not write the fix | accepted, with MRG-14 | The input also waits for the open of the target document (`Held::ForOpen`, `Opened`), within the same 2 s. Probes: the keys play on the document of the link when it shows; at the limit no key is lost: they play on the document that still shows, in view of the user, and `i` there drops the open, as before the fix. A slow open of a large file holds the keys for at most 2 s, and only after a link or a tab change in write mode; the screen still draws. |
| MRG-2 | `ec9a3b6d` | a critic with a new context that did not write the fix | accepted | By the decision of the user no input waits. `leave_and_change` calls `finish_write` and changes the tab in the step of the tab key: the `WriteNote` of that step has the text of the tab key, and the editor is in read mode on the way to the new tab, so a later key cannot reach the write. Without `finish_write`, `each_tab_keeps_its_place` fails (the save itself stays, in `open_file`). A failed write says "not saved: …" and the new tab stays; the text of the document left is not kept (TABS-15 is retired). Probe: `i` and `q` between the tab key and the answer of the open drop the open (DOC-12): the tab goes back to the document on the screen, which takes the keys in view of the user; the same holds in read mode, as before the fix. No key goes into a document that does not show. |
| MRG-3 | `ec9a3b6d` | a critic with a new context that did not write the fix | accepted | `LinkWait` keeps the ticket of the latest search and where it was asked (agent session, document on the screen). Mutations caught: no ticket check (`the_answer_of_an_older_search_opens_nothing`), no place check (`an_answer_in_another_session_opens_nothing` and the two tests of the late answer), `FindLink` not in order (`ctrl_enter_writes_the_document_before_the_search`). Probes: a second answer of the same ticket opens nothing; the user leaves the document and comes back before the answer: the answer counts, on the document where it was asked; a jump inside the document does not change the place, the answer counts; the answer "no link" after the user started write mode keeps the typed text; the answer "a file" in write mode saves the text and opens the file. A tab holds a document once, so no second tab has the same place. |
| MRG-4 | `3c648bd8` | a critic with a new context that did not write the fix | accepted | A shown tab asks the runtime about its file with one `Cmd::Read` (`Why::Tab`), not in order, so no write holds it. A file that came back is read again and shows with no message; without the reload `a_file_made_a_moment_ago_is_here` fails. The answer counts only while its tab is the active one: an answer for a tab that the user left says nothing (probe). The read as an existence check is MRG-16. |
| MRG-13 | `3c648bd8` | a critic with a new context that did not write the fix | accepted | Both probes are tests of `tests/tab_waits.rs` and fail without the flash. The dead `not_here` is gone. For a missing file the tab stays active, the flash line says "<path> is not here", and the pane shows the text that the library kept until the next look, then nothing. In a session with a worktree a tab key on a tab whose file is missing only there says the same and keeps the tab (TABS-19; probe). |
| MRG-14 | - | - | - | Answered by the user: the drop of the tab change at 2 s and the wait of the input for the open are removed in `ec9a3b6d`; the reload of the documents stays (`tab_read`). |
| MRG-15 | `3c648bd8` | a critic with a new context that did not write the fix | accepted | `the_last_document_waits_for_the_screen_to_follow_the_session` fails without the `follows()` guard of `track_session_doc`. |
| MRG-16 | `6e411d4e` | a critic with a new context that did not write the fix | accepted | `show_active_tab` asks with `Source::IsFile`, which is `Path::is_file` and reads no content; the open is the only read. `a_tab_of_a_file_that_is_not_utf8_is_here` asserts one `IsFile` question for a tab key and no flash; `tab_waits` 16 passed. Probes: a file that is no UTF-8 text and a file with no read permission say nothing; a folder and a broken symlink at the path say "is not here", which is true. For the two files that cannot be read as text the open shows an empty pane with no message, as each open of such a file does: it is not part of this finding. |

## Checks run

At `94b1f925` (the newest commit), without a probe file: clippy with no warning; `cargo nextest
run --no-fail-fast`: 2,075 passed, 6 skipped; `cargo test --doc` ok; `core_source` 14,
`core_update` 2, `traceability` 5 and `doc_limits` 4 passed. TABS-15 is named only in the
`Retired` line of `tabs.md`: no test and no code names it. Mutations against `tab_waits`,
`doc_tabs`, `links`, `jumps`, each caught: no "is not here" flash, no reload, no `follows()`
guard in `track_session_doc`, no place check, no ticket check, `FindLink` not in order, no
`finish_write`. With the probe file `tests/probe_merge_last.rs` (not committed; it replaces
`probe_merge_fix.rs`, which named the removed holds): 8 probes that print what they find, among
them MRG-16.

At `8594af29` (the fixes), without the probe file `tests/probe_merge_fix.rs`: clippy with no
warning; `cargo nextest run`: 2,074 passed, 6 skipped; `cargo test --doc` ok; `core_source` 14 and
`core_update` 2 passed. With the probe file: 4 pass, 2 fail (MRG-13). Mutations in three batches
against `tab_waits`, `doc_tabs`, `jumps`, `links`: each caught, but the removal of `not_here`
(MRG-13) and of the guard of `track_session_doc` (MRG-15).

At `5223610b` (the merge):

In `.worktrees/critic-s0-merge` at `5223610b`, without the probe file:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,059 passed, 6 skipped.
- `cargo test --doc`: 0 tests, ok.
- `cargo test --test core_source --test core_update -- --nocapture`: 14 and 2 passed, baselines
  not changed by the merge (see MRG-7 for what they do not see).

With the probe file: `cargo nextest run --test probe_merge_tabs`: 6 failed (the findings), 1
passed (the check of the order of the held keys).

Checked with no finding: `enter` on a plain word asks for nothing and starts write mode in the
same step; a write that fails drops the parked tab change and says "not saved" (TABS-15); 12 tabs
(TABS-17); the saved state is written once for each tab change, not for each key; the questions of
the music and of an outside change take the press before the back button; a help or a float over
the tab row covers its targets.
