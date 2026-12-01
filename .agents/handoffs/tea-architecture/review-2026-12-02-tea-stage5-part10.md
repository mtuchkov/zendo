---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 10 (slice S11, the docs group): 41212b0, b96f0c3, 0e8d0e6, a57f89d, 7d3b856, ec89350, 8931bfb, 4a409d7, 5d777b4, 8dfb08a, b8cb34e, 83d24f8 (82be2da..83d24f8)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 10 of the move to The Elm Architecture

The review covers the rest of S11: the library answers of file operations (`FilesMsg::Done`), the
loads linked to the writes, the messages of the editor, the delta and the visit (`WorkMsg`), the
writes and the undo history (`WritesMsg`, `LogsMsg`), the chat inputs (`ComposerMsg`), the cursor,
the history and the selection of the editor, the looks at the disk, and `a_component_runs_alone`.
Each commit was compared with its parent. No change of behaviour was found. These orders stay as
they were: `visit_ended` runs inside `EndVisit`, before `StartVisit`. The external change of each
editor that writes a document comes before `place_when_open` and `start_has_notes`. The place is
taken only when a note is open and no float is open. The history file is written once for each
change: `Put` gives no `Out::Logs`, and `keep_log` writes the file. `Cmd::ListFiles` goes once for
each `UpdateAt`. Each `unwrap_or_default` and `else { return }` stands on an out that the message
always gives today, and each helper that drops outs gets only the outs of its own child today.
ec89350 was read line by line: no code is lost or changed outside the composer calls. The
findings are about the structure. The docs group intercepts a library message and calls the
library itself. Most links between the children of the group are still in the root. Some direct
mutations remain. Five mutations of the moved links pass all tests, here and at the parent. Some
test comments name requirement IDs that the tests do not check.

## Scope

Reviewed: `git show` of each commit against its parent; `src/core/docs.rs`,
`src/core/app/{files_msg,files_apply,files,docs_calls,work_msg,writes_msg,composer_msg,chat,undo,
date_keys,selection}.rs`, `src/core/editor.rs`, `src/core/work/mod.rs` at 83d24f8; the new tests;
COMP-1 to COMP-11; the commit messages (`.githooks/commit-msg`: all pass) and the versions
(0.139.36 to 0.139.47, one step each); the S11 lines of the plan and the handoff.

Not reviewed: the commits up to 82be2da (part 9); `fit.rs` (the draw exception of LAYOUT-3); a
run of the TUI in a real terminal.

## Findings

| ID | Severity | Location | Finding | Requirement | Outcome |
| -- | -------- | -------- | ------- | ----------- | ------- |
| S11-20 | medium | `src/core/docs.rs:57`; `src/core/app/files_msg.rs:113` | `Docs::update` takes `FilesMsg::Loaded` out of the wrapper, calls `self.files.loaded(..)` itself, and makes the out `Effect::Loaded` for the library. `Files::update` drops its own `Loaded`: it falls into `change`, `_ => {}`. The library cannot take a load alone. | COMP-4, COMP-5, COMP-11 | fixed |
| S11-21 | medium | `src/core/app/files_apply.rs:76`, `:109`, `:128`, `:161`; `src/core/app/files.rs:105`, `:145`; `src/core/app/undo.rs:92` | Most links between the children of the docs group are in the root. The links are: load → external change of each editor (`notes_came`); writes → editor → library (`note_outside`); library → writes → library (`write_doc`); editor history → logs (`keep_log`); a move → library, writes, editor, work, logs (`file_moved`, `note_placed`, `keys_moved`, `undo_move`). b96f0c3 says that it links the loads to the writes, but the link of the load to the editors goes through the root. | COMP-7, COMP-8 | fixed |
| S11-22 | low | `src/core/app/files.rs:58`; `src/core/app/files_apply.rs:120`; `src/core/app/step.rs:12`; `src/core/app/chat_keys.rs:88` | Direct mutations remain: `docs.writer.not_saved()` (0e8d0e6 says that the writer changes by messages), `docs.files.close_filter()` (41212b0), `docs.files.today = ..`, and `composer_mut().edit(msg)`. The last one gives the chat input its edits past `agent::Msg::Input` (ec89350 says "only by messages"). | COMP-5, COMP-11 | fixed |
| S11-23 | low | `src/core/app/docs_calls.rs:12`; `src/core/app/files.rs:198`; `src/core/app/at_keys.rs:32`; `src/core/app/terminal.rs:50`; `src/core/app/chat.rs:289` | When an out that a caller needs is missing, the caller takes a default and does not fail: look number 0 (`look_number`), an empty `Changed` (`disk_seen`), `AtKey::Unused`, pick 0, an empty label. Today each message always gives its out. After a wrong route, as in S11-20, look number 0 is below every real look, so the answer of that look is dropped without a word. | TICKET-4, COMP-3 | fixed |
| S11-24 | low | `src/core/app/docs_calls.rs:5`, `:16`; `src/core/app/chat.rs:279`; `src/core/app/undo.rs:94`, `:114`; `src/core/app/files_apply.rs:13`, `:21`; `src/core/app/files_msg.rs:113`; `src/core/app/composer_msg.rs:128`; `src/core/editor.rs:211`; `src/core/app/write.rs:105` | Outs can be lost without an error. `files()`, `writes()` and `input_of` keep only the outs of their own child. `keep_log`, `undone`, `date_keys` and `selection` call `docs.update` and keep one out. `docs_msg` drops `Out::Writes` and each `Out::Editor` but `Copy`. Four `_ => {}` take away the exhaustive match of `Files::change`, `Composer::change`, `editor::life` and `write::edit`. No out is lost today. | COMP-3 | no change needed |
| S11-25 | low | `src/core/app/writes_msg.rs:74`; `src/core/app/undo.rs:98` | Two paths write the history file. `Remove` and `Rename` give `Out::Logs`, and the root writes the file. `Put` gives `false`, so `keep_log` pushes the write itself. The out says "the undo history changed", which also holds for `Put`. | UNDO-4 | fixed |
| S11-26 | low | `src/core/app/files.rs:98`, `:109`, `:150`, `:87` | Each save now copies the whole document more times than before. `FilesMsg::Saved { body: body.clone() }` copies `body` at its last use. `HasText { body: body.clone() }` and `External { text: merged.clone() }` copy where the parent passed a reference. `Flush(text.trim_end().to_string())` copies once more. This is one copy or more per save, not per key. | - | fixed |
| S11-27 | medium | `src/core/work/mod.rs:142`; `src/core/editor.rs:210`; `src/core/app/files_apply.rs:19`; `src/core/work/mod.rs:141`; `src/core/app/work_msg_tests.rs`; `src/core/app/writes_msg_tests.rs` | No test checks the root ends of the links that these commits moved. Each of these mutations passes all 1459 tests: no `Cmd::Read` for `WorkOut::Head`; `NotWritten` does nothing; `Out::Logs` writes nothing (the history file is not written after a rename or a delete); `WorkOut::Open` does not move the focus. The same four mutations pass all 1452 tests at 82be2da, so the gaps are older. The new component tests check the outs, not what the root does with them. | COMP-4, TICKET-4, WRITE-3, UNDO-4 | fixed |
| S11-28 | low | `src/core/app/composer_msg_tests.rs:4`; `src/core/editor_tests.rs:55`; `src/core/app/writes_msg_tests.rs:4`; `src/core/docs_tests.rs:18` | Five test comments name a requirement that the test does not check. The chat input test names CLAUDE-42 (a long paste as a chip; the test pastes nothing) and CLAUDE-55 (the `[x]` of the open document; not related). The editor test names FLOAT-20 (the rename by the title; nothing is renamed). The writes test names UNDO-12 (the question before an undo; no question). The docs test names WRITE-13 (the base of a write command; the test checks that the text of the model stays). | AGENTS.md "Tests shall name the requirements that they verify" | fixed |
| S11-29 | low | `src/core/app/files_state_tests.rs:370`; `docs/zendo/internals/components.md:63` | `a_component_runs_alone` does not check what its acceptance text says. The text says: "its model shows that the delete runs". The test checks that the question is gone and that the file is still in the list. The model has no state that shows a running delete. The test gives the messages to the library, not to "the file tree". The repository of the test has three files, not two. b8cb34e marked the test as written in the approved specification. | COMP-1, COMP-4 | skipped |

### S11-20: the parent does the work of the library

Experiment (`critic_the_library_alone_takes_a_load` in `src/core/docs_tests.rs`): a `Docs::default()`
asks for a load (`FilesMsg::Reload`), and the test gives
`d.files.update(FilesMsg::Loaded { ticket, notes: [a.md], gone: [] })`. The update returns
nothing, and `d.files.notes()` is empty: the test fails at 83d24f8. Through `Docs::update` the same
load takes the note.

Suggested fix: let the parent put the data of its other child into the message, and pass the
message on. For example, `FilesMsg::Loaded { ticket, notes, gone, waiting: BTreeSet<PathBuf> }`,
where `Docs::update` fills `waiting` from `self.writes`. `Files::update` then calls `loaded` and
returns `Effect::Loaded`. Remove the `_ => {}` of `Files::change`, so that the compiler names a
message that the library does not take. Keep the experiment as a test of COMP-4.

### S11-21: the links of the docs group are in the root

Suggested fix: as the plan says for S11 ("`Effect` and `apply` become `Out` and links"), move the
links between `files`, `writer`, `writes`, `logs` and `work` into `Docs::update`. On
`Effect::Loaded`, the group gives each editor that writes a document its `External`. A
`docs::Msg::Moved { old, new }` gives each child its move message. The writes give the library
`HasText`. The editor history goes to `logs`. The root gets only what other groups need: the
thread, the state, the tree reveal, the flash and the commands. If this waits for S12, write it in
the plan and the handoff. Then COMP-8 has a recorded exception, and the S11 box is not checked
without one.

### S11-22: direct mutations remain

Suggested fix: `editor::Msg::NotSaved`, `FilesMsg::CloseFilter`, `FilesMsg::Today(date)`, and
`ComposerMsg::Edit(chat_input::Msg)` with `ComposerOut::Edit(chat_input::Out)`, or name each one
as an exception for S12 in the handoff.

### S11-23: missing outs turn into defaults

Suggested fix: use `.expect("NextLook gives Look")` (and the same for `Seen`, `KeyAt`, `NextPick`,
`AddChip`), so that a wrong route fails in the tests. Or, for a value that only reads or counts,
use a function of the child that returns the value.

### S11-24: outs that a helper drops

Suggested fix: let `files()`, `writes()` and `input_of` give the outs of the other children to
`docs_msg` or `agent_said`. Let `keep_log`, `undone`, `date_keys` and `selection` use one helper
that does the same. Replace the four `_ => {}` with the names of the variants.

### S11-25: two paths write the history file

Suggested fix: `LogsMsg::Put` returns `true`, and `keep_log` drops its own `Cmd::Write`. Then
`Out::Logs` is the one rule for the write of the history file.

### S11-26: copies of the document per save

Suggested fix: move `body` into `FilesMsg::Saved` (its last use). Build `Cmd::WriteNote` first and
take `body` from it, or let the library keep the body and return it in an out. Or record this as
`no change needed`: it costs one copy or more per save, and saves wait for a pause.

### S11-27: the moved links have no test

Suggested fix: add root-level tests that name the requirements:

- after `toggle_delta` with an open document, `take_out` has `Cmd::Read { why: DeltaHead(..) }`,
  and the focus is `Focus::Delta` (TICKET-4);
- `file_written(path, Err(..))` leaves the editor `dirty` (WRITE-3);
- a rename and a delete of a document with a history give `Cmd::Write { file: Own::Logs, .. }`
  (UNDO-4).

### S11-28: test comments name requirements that the tests do not check

Suggested fix: drop CLAUDE-42, CLAUDE-55, FLOAT-20, UNDO-12 and WRITE-13 from these comments, or
add the checks: `PasteChip` of a long text gives a chip (CLAUDE-42); `Msg::Ask` keeps the base
(WRITE-13).

### S11-29: the acceptance test and its text differ

Suggested fix: have the user approve a change of the acceptance text that matches the model, for
example "Then the update returns the delete command, the question closes, and the file stays until
the answer of the runtime". The alternative is a state of the library that shows a delete which
runs. Give the test two files, or write "the files" in the text.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S11-20 | 98e2840 | a critic with a new context | accepted | `Files::update` takes `FilesMsg::Loaded { waiting }` with `loaded` and gives `Effect::Loaded`. `Docs::update` only fills `waiting` from `Writes::waiting_paths` and forwards the message. The experiment, rewritten for `waiting`, now passes: the library alone takes a load, and keeps the text of the model for a path in `waiting`. Mutations caught: the library ignores `waiting`; the parent fills no `waiting` (both by `a_load_keeps_the_text_that_waits_for_its_write`). Nit: the doc comment of `Writes::waits` moved onto `waiting_paths` (`src/core/app/writes.rs:90`), so `waits` has none now. |
| S11-21 | 98e2840 (with `Docs::moved` of b58fc31) | a critic with a new context | rejected | The load, the write, the change outside, the history and the answer of a move are now linked in `Docs`. The mutations of `Docs::loaded`, `Docs::moved` (editor, visit) and `KeepLog` are caught. Two gaps remain. (a) `note_placed`, `move_file` and `undo_move` (`src/core/app/files_apply.rs:47-51`, `:60-62`, `:158-161`) still send `FilesMsg::Moved`, `WritesMsg::Renamed`, `WorkMsg::VisitMoved` and `editor::Msg::Moved` from the root, one by one. This is the move fan-out of the finding: a `docs::Msg::Moved { old, new }` handled by `Docs::moved` would close it. (b) The new links in the parent change children past their `update`: `Docs::write` calls `self.writes.ask` and `self.files.has_text`; `Docs::outside` calls `self.writes.outside` and `self.files.has_text`; `KeepLog` calls `self.writer.editor_mut().history()` (`src/core/docs.rs`). This breaks COMP-11, which S11-20 fixed for `loaded`. The messages already exist: `WritesMsg::Ask`, `WritesMsg::Outside`, `FilesMsg::HasText`, `editor::Msg::History`. Two of the new links have no test: with `WritesMsg::Renamed` removed from `Docs::moved`, or the `External` removed from `Docs::outside`, all 1465 tests pass. The same two mutations pass all 1459 tests at 83d24f8, so the gaps are older. Nit: the doc comment of `Docs::moved` is merged into the comment of `Docs::loaded`. |
| S11-22 | 98e2840 | a critic with a new context | accepted | `FilesMsg::Today`, `editor::Msg::NotSaved`, `TreeMsg::CloseFilter`, `agent::Msg::Edit` and `agent::Msg::Window` replace the four direct calls. No direct mutation of a docs child is left in `src/core/app` outside `fit.rs`. Two of the new messages have no test: with `Today` or `NotSaved` doing nothing, all 1465 tests pass. |
| S11-23 | 98e2840 | a critic with a new context | accepted | `look_number` and `disk_seen` now `expect` with a message. These are the two cases with a ticket risk. The other defaults (`AtKey::Unused`, pick 0, the label) only change what the screen shows. |
| S11-24 | none (no change needed) | a critic with a new context | accepted | Checked at 98e2840: each helper sends a message of one child, and `Docs::update` gives only that child's outs. `Docs::moved` and `Docs::loaded` drop the outs of their editor, writes and work calls, and those calls give none. The four `_ => {}` stay; a new variant that is not handled will not show at compile time. |
| S11-25 | 98e2840 | a critic with a new context | accepted | `docs::Msg::KeepLog` keeps the history and gives `Out::Logs`, and the root writes the file in one place. With `Out::Logs` writing nothing, 3 tests fail, among them `the_root_does_what_the_docs_group_tells`. |
| S11-26 | 98e2840 | a critic with a new context | accepted | `write_doc` passes the body by value, and `Docs::write` gives `has_text` a reference. The two copies of the write path are gone. One needless copy is left: `FilesMsg::Saved { body: body.clone() }` at `src/core/app/files.rs:98`, the last use of `body`. |
| S11-27 | 98e2840 | a critic with a new context | accepted | `the_root_does_what_the_docs_group_tells` fails for each of the four mutations of the finding: no focus on `WorkOut::Open`, no `Cmd::Read` for `WorkOut::Head`, `Out::Logs` writes nothing (also 2 more tests), `NotWritten` does nothing. |
| S11-28 | 98e2840 (with b58fc31) | a critic with a new context | rejected | CLAUDE-42, CLAUDE-55, FLOAT-20 and UNDO-12 are gone. One of the five is left: `src/core/docs_tests.rs:18` still names WRITE-13, the base of a write command, which the test does not check. Drop it, or check the base of `Out::Write`. |
| S11-21 | b6e6642, 9f5c84d | a critic with a new context | rejected | (a) and (b) are done: each move path sends `docs::Msg::Moved`, and `Docs::write`, `Docs::outside` and `Docs::keep_log` use the messages of the writes, the library and the editor. The four mutations of round 2 are now caught, by `a_moved_file_takes_its_waiting_writes`, `a_change_outside_reaches_the_editor`, `the_date_of_today_reaches_the_library` and `write_mode_starts_with_no_save`. One change of behaviour came with b6e6642. `undo_move` now sends `Moved { editors: true }`, and before it did not rename the writes. When the runtime refuses a move because a file is at the target (`Refusal::Exists`), a write of zendo that waits for that target file goes to the old name. Then the answer of the write finds nothing under the target, and a load keeps the text of the model for the old name. The experiment `critic_a_refused_move_leaves_the_writes_of_the_target` (`src/core/app/files_apply_tests.rs`) writes the target, moves the old file onto it, and refuses with `Exists`. It passes at 98e2840 and fails at 9f5c84d. Suggested fix: send `editors: false` from `undo_move` plus `editor::Msg::Moved`, or add a flag for the writes, and keep the experiment as a test of FILES-13. Two smaller points. `Msg::Moved` calls `self.files.moved(&old, &new)` directly, though `FilesMsg::Moved` exists (COMP-11). With `editors` forced to `true` in `Docs::follow`, so that `move_file` would rename the writes and the editors before the answer of the runtime, all 1471 tests pass. |
| S11-28 | 9f5c84d | a critic with a new context | accepted | `docs_tests.rs:18` names COMP-7 and TICKET-1 only. None of the five IDs is left. |
| S11-21 | ff3efd2, dc581bd | a critic with a new context | accepted | `undo_move` sends `Moved { editors: false }`, the exact inverse of `move_file`, which moves neither the editors nor the writes. A refused move now leaves each write under its own file. The old code moved an editor back from the target, but no editor of the moved file holds the target after `move_file`. `docs::Msg::Moved` moves the library by `FilesMsg::Moved` through `self.files.update`. `docs.rs` has no direct mutator of a child left. `a_refused_move_leaves_the_writes_of_the_target` fails when `editors` is forced to `true` in `Docs::follow`, and when `undo_move` sends `editors: true`. |
| S11-29 | 98e2840 | a critic with a new context | accepted | `skipped`: components.md says "not written yet" again, and the handoff journal asks the user to choose: a state of the running file operations, or a new acceptance text. The test keeps the name of the acceptance test. Its comment says that it is an approximation; the traceability check accepts this while the specification says "not written yet". |

## Checks run

Round 4, at dc581bd (S11-21 only), in a new clone with its own target folder:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1473 tests passed, 3 skipped; the doc tests pass.
- Mutations, a full `cargo nextest run --no-fail-fast` for each. All are caught:
  - `editors` always true (`a_refused_move_leaves_the_writes_of_the_target`);
  - `undo_move` sends `editors: true` (the same test);
  - `undo_move` sends no `Moved` (`a_refused_move_goes_back`);
  - `Msg::Moved` does not move the library (3 tests);
  - `editors` never true (3 tests).

Round 3, at 9f5c84d (S11-21 and S11-28 only), in a new clone with its own target folder:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1471 tests passed, 3 skipped; the doc tests pass.
- Experiment `critic_a_refused_move_leaves_the_writes_of_the_target`: passes at 98e2840, fails at
  9f5c84d. The write of the target goes to the old name.
- Mutations, a full `cargo nextest run --no-fail-fast` for each. These are caught:
  - `Docs::follow` without `WritesMsg::Renamed` (`a_moved_file_takes_its_waiting_writes`);
  - `Docs::outside` without `External` (`a_change_outside_reaches_the_editor`);
  - `FilesMsg::Today` does nothing (`the_date_of_today_reaches_the_library`);
  - `NotSaved` does nothing (`write_mode_starts_with_no_save`);
  - `Msg::Moved` does not move the library (2 tests);
  - `editors` never true (3 tests).
- This one passes all tests: `editors` always true.

Round 2, at 98e2840 (after b58fc31, 175309b and 5267b64), in a new clone with its own target folder:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1465 tests passed, 3 skipped; the doc tests pass.
- Experiment S11-20, rewritten for `waiting`: passes.
- Mutations, a full `cargo nextest run --no-fail-fast` for each. These are caught:
  - no focus on `WorkOut::Open`; no `Cmd::Read` for `WorkOut::Head`; `NotWritten` does nothing
    (`the_root_does_what_the_docs_group_tells`);
  - `Out::Logs` writes nothing (3 tests);
  - `Docs::loaded` gives no `External` (5);
  - `Docs::moved`: the editor does not follow (1), the visit does not follow (1);
  - the library ignores `waiting`; the parent fills no `waiting` (1 each);
  - `KeepLog` keeps nothing (3);
  - `Docs::write` drops the base (11).
- These pass all tests:
  - `Docs::moved` without `WritesMsg::Renamed`;
  - `Docs::outside` without the `External` of the editors;
  - `FilesMsg::Today` does nothing;
  - `editor::Msg::NotSaved` does nothing.
- The first two of these, in their old form at 83d24f8 (`file_moved` without `Renamed`,
  `note_outside` without `External`): both pass all 1459 tests there too.

Round 1, at 83d24f8, in a new clone (`CARGO_PROFILE_*_DEBUG=0`: `/data0` was full, and the first
build failed in the linker with a bus error):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1459 tests passed, 3 skipped; the doc tests pass.
- Experiment S11-20 (`critic_the_library_alone_takes_a_load`): fails at 83d24f8.
- Mutations at 83d24f8, a full `cargo nextest run --no-fail-fast` for each. These are caught:
  - the load ignores the writes that wait (`a_load_keeps_the_text_that_waits_for_its_write`);
  - `notes_came` gives no `External` (5 tests);
  - `visit_ended` keeps nothing (2);
  - `input_of` sends no `ListFiles` (2);
  - `Followed` gives no `NoteFollowed` (1);
  - `TakePlace` gives nothing (7);
  - `Outside` merges nothing (1);
  - `Line` does not mark the text as changed (1);
  - `Seen` gives nothing (12);
  - the composer `Selected` copies nothing (1);
  - the editor `Date` gives `Unused` (1).
- These pass all tests:
  - no `Cmd::Read` for `WorkOut::Head`;
  - `NotWritten` does nothing;
  - `Out::Logs` writes nothing;
  - `WorkOut::Open` does not move the focus;
  - `notes_came` without the filter of the writes that wait. This one is likely equivalent: the
    library keeps the text of the model for a document that waits.
- The four surviving mutations, at 82be2da in their old form: all pass all 1452 tests there too.
- `.githooks/commit-msg` on the twelve messages: pass. Each commit raises the version by one step.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S11-29 | The acceptance text of `a_component_runs_alone` needs a decision of the user: a state of the running file operations in the library, or a new text. | `.agents/handoffs/tea-architecture/progress.md`, the entry of 2026-12-02 for the review of part 10 |
