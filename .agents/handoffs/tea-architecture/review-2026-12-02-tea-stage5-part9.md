---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 9 (slice S11, the docs group): e03f29d, 612308e, d76e11c, 672c8d3, 81c20a4, 6552b0b, 82be2da"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 9 of the move to The Elm Architecture

The review covers the docs group (`src/core/docs.rs`) and its children: the library messages and
`files_said` (612308e), the editor of write mode (d76e11c), the read view (672c8d3), the find panel
(81c20a4, 6552b0b) and the file tree (82be2da). Each commit was compared line by line with its
parent. The review found no change of behaviour. e03f29d is mechanical: when `.docs.` is taken out,
the diff only moves the five fields and their doc comments, and changes one test comment (ACT-5 to
ACT-4). The orders that the review checked stay the same: opening find opens the overlay before
the list is made, and the commands go out in the same order (Walk, Search). Closing find gives
focus, view and overlay close, then Stop, then the preview. The tree view is saved before the
scan. The follow of the open document and the reveal after an open keep their order. `found`
still takes the files of the walk only while the panel is open, and takes the matches of the
current `seq` either way. The preview ticket, the `wanted` and `asked` titles, `touch` only on an
edit, the `Unused` path, the copy to the clipboard, `want_x` in `Place`, the anchor of select-up
and select-down, and the `Steps` of move-word are as before. The time of a key in find with 2,000
files is the same at a1722b3 and at 82be2da (median 2.4 ms). The findings are about the
acceptance test of COMP-3, links and direct changes that still go through the root, and component
tests that do not check the decisions that moved: 11 of 17 mutations pass all 1,452 tests.

## Scope

Reviewed: `git show <commit>` of the seven commits against their parents, the S11 entries of
`.agents/handoffs/tea-architecture/progress.md`, COMP-1 to COMP-11 in
`docs/zendo/internals/components.md`, the requirement IDs that the new tests name, the commit
messages (checked with `.githooks/commit-msg`), and the versions (0.139.26 to 0.139.35, each commit
bumps it).

Not reviewed: a1722b3, f4335a0 and 1c89e6a (other slices, except as parents); a run of the TUI in a
real terminal.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| S11-1 | medium | `src/core/app/files_apply_tests.rs:72`; `src/core/app/files_apply.rs:63-82`; `src/core/app/effect.rs:10-15` | The acceptance test `the_parent_routes_an_out_message` does not check an out-message. It calls `file_done`, and `file_done` changes the library directly (`docs.files.deleted`) and calls `file_deleted`. No `Files::update` runs and no `Effect` comes back. The same test passes at e03f29d, before the routing existed. The file is not in the tree, as the test spec asks. No code makes `Effect::Deleted`, `Moved` or `MadeFile`. | COMP-3, COMP-6, COMP-11 | fixed |
| S11-2 | low | `src/core/app/files_apply.rs:114-127`, `:131-147`; `src/core/app/find.rs:170`; `src/core/app/tree.rs:135` | The links between the children of the docs group are still in the root. `file_moved` and `keys_moved` change the writer, the writes, the work (`visit_moved`) and the tree (`close_filter`, `Reveal`). `file_made` reveals in the tree and opens in the writer. `find_said(List)` makes the list from the documents in the root. `docs.rs` says that the group exists for COMP-8. | COMP-7, COMP-8 | fixed |
| S11-3 | low | `src/core/app/mouse.rs:277`; `src/core/app/files_apply.rs:125`; `src/core/app/find_list.rs:191`; `src/core/app/new.rs:116`; `src/core/app/tasks.rs:45`; `src/core/work/title.rs:97` | Some direct changes of the children remain, and no commit or handoff entry names them as exceptions. The wheel in write mode calls `editor_mut().vertical`, although `editor::Msg::Vertical` exists. `file_moved` closes the tree filter directly, but 82be2da says that the tree changes by its messages. `find_item` writes `find.wanted` through the `RefCell`. `start_step` sets `find.seen`. The task box toggle and `title_into_float` edit the editor. | COMP-11 | fixed |
| S11-4 | low | `src/core/app/find_msg.rs:6`, `:15`, `:50` | The find component names `Focus`, a type of the root, in `Msg::Open` and `Out::Back`. It also keeps the full-screen terminal of the agent group (`Option<usize>`) in its model, only to give it back. What stood under the panel is knowledge of the root. | COMP-2 | fixed |
| S11-5 | low | `src/core/editor.rs:49`; `src/core/reader.rs:50` | The editor and the read view are two components over one model, `Writer`, and each one picks the active part itself (`editor_mut()`, `view_mut()`). The rest of `Writer` (mode, say, float, `touch`) is still changed by the root directly. | COMP-1 | no change needed |
| S11-6 | low | `src/core/app/tree.rs:130`; `src/core/app/read.rs:46`; `src/core/app/write.rs:99-106`; `src/core/app/files_apply.rs:13-15`; `src/core/app/tree_msg.rs:150` | Four callers call `docs.update` and drop the outs of the other children without a word. `tree` drops non-tree outs, `move_word` drops everything except `Steps`, `edit` drops `Files`, `Reader`, `Find` and `Tree`, and `docs_msg` drops `Reader` and `Editor(Edited/Unused)`. Today nothing is lost. A new out is lost silently, as in S10-32. `tree_keys` ends with `_ => None`, so a tree message that no arm handles compiles and does nothing. | COMP-3 | fixed |
| S11-7 | medium | `src/core/editor_tests.rs`; `src/core/reader_tests.rs`; `src/core/app/find_msg_tests.rs`; `src/core/app/tree_msg_tests.rs` | The component tests do not check most decisions that moved. 11 of 17 mutations pass all 1,452 tests: Backspace without `Edited` (no `touch`), select-up without `Anchor`, `want_x` not kept, the files of the walk taken while closed, the list made when titles come while closed, Close keeping the titles, the tree view not saved, `Scanned` never `Changed`, `Steps(1)` for every move-word, Close not giving back the focus, Left keeping the selection. | COMP-4 | fixed |
| S11-8 | low | `src/core/reader_tests.rs:8`; `src/core/editor_tests.rs:10`, `:28`; `src/core/app/find_msg_tests.rs:25`, `:36`; `src/core/app/tree_msg_tests.rs:4` | Some tests name requirements that they do not check, and miss the ones that they do check. NOTE-16 is the blinking cursor (the test checks moves and selection: NOTE-17). TEXT-1 is one-line fields, and TEXT-4 is `chat.cut` in the chat input (the test checks copy and cut in the note: NOTE-19). FIND-11 is enter at the line of the match (the test checks that the preview follows the row: FIND-3). FIND-4 is the state across a restart. FILES-74 is the hint for 2.5 s. TEXT-15 is named, but the wrap (NOTE-29) is not checked: the width 80 is never passed. | - | fixed |
| S11-9 | low | commit 6552b0b | The commit message has only a header. The change is multi-file and changes the architecture (9 files, +98/-49, new messages and outs). | git-commit skill (AGENTS.md "Commits") | skipped |
| S11-10 | low | `src/core/app/files_apply.rs:153-160`; `src/core/docs.rs` (`Msg::Moved`) | No test covers the move back after the runtime refuses a move (`undo_move`). With the `docs::Msg::Moved` of `undo_move` removed, or with `editors: false`, all 1,467 tests pass. b6e6642 also changes this path: it now renames the waiting writes of `target` back to `old`, which the parent did not do. | COMP-4, FAIL-1 | fixed |

### S11-1: the acceptance test of COMP-3 checks no out-message

Experiment: the body of `the_parent_routes_an_out_message`, added to `files_apply_tests.rs` at
e03f29d (before `Files::update`, `docs_msg` and `files_said`), passes.

Suggested fix: give the runtime result of a file operation to the library as a message (for
example `FilesMsg::Done { op, result }`). `Files::update` changes its model and returns
`Effect::Deleted(key)`, `Moved` or `MadeFile`; the root (or the group) routes them. Write the test
as its spec says: the file is in the tree, the result goes to `docs.update`, the test checks the
`Out::Files(Effect::Deleted("notes/a.md"))`, and then the root gives it to the agent group and the
thread is gone. This also closes the COMP-6 gap of `file_done`.

### S11-2: the links of the group are in the root

Suggested fix: let `Docs::update` handle the out-messages that only reach its own children. For a
move, that is the writer, the writes, the work, and the tree reveal and filter close. Give the root
only what crosses groups: the chat threads, the titles, the state, the flash, the commands. If this
is the next S11 step, write it in the handoff as open, so that `docs.rs` does not claim COMP-8 for
it yet.

### S11-3: direct changes remain

Suggested fix: send `Editor(Vertical { .. })` from the write-mode wheel, `TreeMsg::CloseFilter`
from `file_moved`, and `FindMsg::Seen` (or a start message) from `start_step`. Let `find_item`
collect the missing titles in a local set that goes into `Listed { counts, items, wanted }`, so the
`RefCell` goes. Or name the task box, the title and paste as exceptions in the handoff, as was done
for paste, undo and `fit`.

### S11-4: find names a type of the root

Suggested fix: keep `back` in the root: it saves the focus and the terminal view in `open_find`
and gives them back after `FindMsg::Close`. `Find` then has no `Focus` and no `Out::Back`.

### S11-5: two components share the writer

Suggested fix: in `Docs::update`, give `editor::update` the `&mut Editor` of
`self.writer.editor_mut()` and `reader::update` the `&mut` read view of `self.writer.view_mut()`.
Then each component has its own model and names no `Writer`. Or decide "no change needed" with a
reason, as for S10-30.

### S11-6: outs dropped by direct callers

Suggested fix: send every docs message through one function that does the outs of the root and
returns the outs that the caller asked for, as `agent_said` does after S10-32. Replace the `_ =>
None` of `tree_keys` with the list of variants.

### S11-7: the moved decisions have no test

Mutations at 82be2da, each run with `cargo nextest run --no-fail-fast` (1,452 tests):

| # | Mutation | Result |
| - | -------- | ------ |
| M1 | `editor::update` `Backspace` gives no `Edited` | survives |
| M2 | select-up/down does not send `Anchor` (`write.rs:75`) | survives |
| M3 | `write_vertical` ignores the kept `want_x` | survives |
| M4 | `Found(Files)` taken while the panel is closed | survives |
| M5 | `preview_next` asks again for the same row | killed (`the_find_panel_takes_the_answers_and_the_list`) |
| M6 | `listed` asks for titles that were asked | killed (same test) |
| M7 | `Titles` makes the list while closed | survives |
| M8 | `Close` keeps the titles (`forget_meta` gone) | survives |
| M9 | `Seen` without its guard | killed (`the_find_panel_steps_and_tracks_the_recent_file` and 2 others) |
| M10 | `tree_said(View)` does not save the state | survives |
| M11 | `Scanned` never gives `Changed` | survives |
| M12 | move-word gives `Steps(1)` | survives |
| M13 | `find_said(Back)` does not set the focus | survives |
| M14 | `Type` does not wrap | killed (`ui_flows::typing_past_the_column_breaks_the_line`) |
| M15 | `SoftStop` does nothing | killed (`table_selection`) |
| M16 | `Left` keeps the selection | survives |
| M17 | tree `Key` never `Unused` | killed (20 tests; 2 `branch` tests hang) |

Suggested fix: in the component tests, check `Out::Edited` for each edit message, an `Anchor`
after select-up from no selection, `Place` with a kept `want_x`, `Found(Files)` and `Titles` with
`open: false`, the meta after `Close`, `Out::Changed` from `Scanned`, and the number in `Steps` (two
words give a larger count than one). Add a root test that the tree view goes into the state after
`v`, and one that `esc` gives back a focus that changed while find was open.

### S11-8: the requirement names of the tests

Suggested fix: name NOTE-17 in `reader_tests`. Name NOTE-19 (and NOTE-29 with a width that the
text passes) in `editor_tests`. Name FIND-3 in place of FIND-11, and FIND-6 alone in place of
FIND-4. Drop FILES-74 from `tree_msg_tests`, or check the hint time.

### S11-9: no body in 6552b0b

Suggested fix: reword the commit with a `Motivation:`, `Modifications:`, `Result:` body before the
branch merges, or accept the header and note why.

### S11-10: the move back after a refused move has no test

Found in the second re-check (b6e6642). Mutations M22 (no `docs::Msg::Moved` in `undo_move`) and
M24 (`editors: false` in `undo_move`) pass all 1,467 tests. So nothing checks that the library, the
visit, the editors and the writes go back to `old` when the runtime refuses a move that the model
made at once (`move_file`).

Suggested fix: add a test of a refused move. `move_file` to a new name, then
`file_done(Move { done: None }, Err(Refusal::Failed(..)))`. Check that the library, the editor that
holds the document and the visit have `old` again, and that the flash says why (FAIL-1). Decide
whether the waiting writes of `target` should go back to `old`, as they do now, and check it.

## Fix review

The fixes were checked in a new clone at b58fc31 (with 41212b0 to 175309b before it), with its
own target folder. The 17 mutations of S11-7 were run again (M17, the tree key that is never
`Unused`, was left out: it was killed and its code did not change, and it hangs two tests), and
three more for the fixes: M18 (`Done(Delete)` gives no `Effect::Deleted`), M19 (`Docs::update`
does not call `Docs::moved`), and M20 (`TreeMsg::CloseFilter` does nothing).

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S11-1 | 41212b0, b8cb34e | a critic with a new context | accepted | `file_done` only sends `FilesMsg::Done`; the library makes `Effect::Deleted`, `Moved`, `MadeFile`. M18 fails `the_parent_routes_an_out_message` and `a_new_note_after_a_delete_takes_the_name_that_is_free`. `a_component_runs_alone` runs the library alone. The test still puts no file in the tree and does not check the out itself, but it now goes through `Files::update`. |
| S11-2 | b58fc31 | a critic with a new context | rejected | `Docs::moved` follows an `Effect::Moved` in the editor, the writes and the visit (M19 fails two `rename` tests). But three other paths still make the same links in the root: `note_placed` (`files_apply.rs:45-50`: `Writes(Renamed)`, `Files(Moved)`, `Work(VisitMoved)`, `Editor(Moved)`), `move_file` (`:59-61`: `Files(Moved)`, `Work(VisitMoved)`) and `undo_move` (`:160-163`). Suggested change: one docs message, for example `docs::Msg::Moved { old, new }`, that does the moves of the library, the writes, the visit and the editor in `Docs::update`; all four paths send it, and the root keeps the keys, the session, the threads, the titles and the scan. Also, `Docs::moved` drops the outs of `editor::update`, `writes.update` and `work.update` without a word. They give none for these messages today. |
| S11-3 | 0e8d0e6, 8931bfb, 175309b, b58fc31 | a critic with a new context | accepted | No `editor_mut()` and no `view_mut()` is left outside the components, except the two `fit` calls (a named exception). No direct write into `docs.files.find` is left. `wanted` is a local set while the list is made, and it comes with `Listed`. The seen file at the start is `FindMsg::Started`. `close_filter` is `TreeMsg::CloseFilter`, but no test catches M20 (see S11-7). |
| S11-4 | b58fc31 | a critic with a new context | accepted | `Find` names no `Focus`; the root keeps `find_back`, and `FindOut::Back` has no data. The closing order (focus, view, overlay, Stop, preview) is the same. |
| S11-5 | - | a critic with a new context | accepted | `no change needed`: one model with two concerns, as for S10-30. |
| S11-6 | b58fc31 | a critic with a new context | accepted | `tree_keys` names every variant. Each `docs::Msg` variant gives only the `Out` of its own child, except `Files`, which gives `Out::Files`. So the direct callers drop nothing today. |
| S11-7 | b58fc31 | a critic with a new context | rejected | The new tests kill M1, M2, M4, M7, M12 and M16. Four mutations still pass all 1,463 tests. M3: `write_vertical` ignores the kept `want_x`, and no test moves up or down through a shorter row. M10: `tree_said(View)` without `save_state`; `a_picked_view_is_kept_in_the_state` checks `state.tree_view`, but not that the state is written. M13: `find_said(Back)` does not set the focus; in `esc_gives_the_focus_back` the focus stays `Tree` while find is open, so the test passes without the restore. M20: `CloseFilter` does nothing. M8 (Close keeps the titles) is equivalent, because `Open` forgets them as well. M11 is the documented gap. Suggested change: a write-mode test that goes down through a short line and back to a long one, keeping the column (NOTE-32). A check that the view gives `Cmd::Write` of the state. A focus that changes while find is open (or a unit test of `find_said` with a `find_back` that differs from the focus). A rename with an open name filter that checks the filter closes. |
| S11-8 | b58fc31 | a critic with a new context | accepted | NOTE-17, NOTE-19, NOTE-29, FIND-3 and FILES-73 are named, and FIND-4 and FILES-74 are gone. Note: the new test `a_picked_view_is_kept_in_the_state` names FILES-66 (the start shows the structure view), which it does not check. |
| S11-9 | - | a critic with a new context | accepted | `skipped`: the branch is squashed into one commit at the end, with a full body. |
| S11-2 | b6e6642 | a critic with a new context | accepted | Second check, in a new clone at b6e6642. `docs::Msg::Moved { old, new, editors }` moves the library and the visit in `Docs::update`, and with `editors` also the editors and the writes (`Docs::follow`). `note_placed`, `move_file` and `undo_move` send it, and the root no longer makes these links. `Docs::follow` collects the outs of the children and `debug_assert`s that there are none. Mutations: M19 (no `Docs::moved`) fails 2 tests; M21 (no `Moved` in `note_placed`), M23 (`editors: false` there) and M25 (`Moved` skips the library) fail tests. M22 and M24 on `undo_move` survive (S11-10). |
| S11-7 | b6e6642 | a critic with a new context | accepted | Second check. M3 fails `the_cursor_keeps_its_column_through_a_short_row`, M10 fails `a_picked_view_is_kept_in_the_state` (it now reads `.zendo/db.json`), M13 fails `esc_gives_the_focus_back`, and M20 fails `the_name_filter_closes_by_its_message`. M8 is equivalent and M11 is the documented gap. Note: `the_cursor_keeps_its_column_through_a_short_row` names TEXT-1 (one-line fields). NOTE-32 (up and down go by the rows on the screen) fits it. |
| S11-10 | ff3efd2 | a critic with a new context | accepted | Third check, in a new clone at ff3efd2. `a_refused_move_goes_back` makes the move with `move_file`, then the refusal (`Refusal::Failed("disk full")`). It checks that the library and the visit take the old name again, that the waiting write keeps the old name, and that the flash says why. `undo_move` now sends `Moved { editors: false }`, the exact inverse of `move_file`, which moves neither the editors nor the writes. Mutations: M22 (no `Moved` in `undo_move`) fails the new test; M26 (`Docs::follow` skips the visit) fails `the_visit_of_a_renamed_document_goes_with_it`. M24 (`editors: true` in `undo_move`) passes, but it changes nothing in this flow: no editor and no write holds `target` after `move_file`. The column test names NOTE-32 now. |

## Checks run

- `cargo clippy --all-targets -- -D warnings` at 82be2da: no warning.
- `cargo nextest run` at 82be2da: 1,187 passed, 1 failed, then stopped:
  `find_search::typing_does_not_wait_for_the_search` (a key took more than 50 ms under the load of
  the full run). Alone it passes 4 of 4 times. An experiment test with the same 2,000 files gave a
  median of 2.4 ms per key at a1722b3 (before find moved) and at 82be2da, so the failure is the
  load, not these commits. All 1,452 tests pass in each mutation run except where killed.
- `cargo test --doc`: passes.
- `.githooks/commit-msg` on the seven messages: all pass.
- Experiment: `the_parent_routes_an_out_message` at e03f29d passes (S11-1).
- 17 mutations (S11-7).
- Re-check at b58fc31 (new clone, own target folder): clippy with `-D warnings` gives no warning;
  `cargo nextest run`: 1,463 passed, 3 skipped; `cargo test --doc` passes.
- 19 mutations at b58fc31: M3, M8 (equivalent), M10, M11 (documented gap), M13 and M20 survive.
  All the others fail at least one test (see "Fix review").

- Second re-check at b6e6642 (new clone, own target folder): clippy with `-D warnings` gives no
  warning; `cargo nextest run`: 1,467 passed, 3 skipped; `cargo test --doc` passes. 10 mutations:
  M3, M10, M13, M19, M20, M21, M23 and M25 fail at least one test; M22 and M24 (`undo_move`)
  survive (S11-10).
- Third re-check at ff3efd2 (new clone, own target folder): clippy with `-D warnings` gives no
  warning; `cargo nextest run`: 1,472 passed, 3 skipped; `cargo test --doc` passes. M22 and M26 fail
  at least one test; M24 is equivalent in this flow.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S11-9 | The branch is squashed into one commit at the end; that message has a full body. | The merge of `tea-architecture` |
