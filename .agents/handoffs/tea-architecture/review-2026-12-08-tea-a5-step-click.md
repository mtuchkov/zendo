---
status: "completed"
date: "2026-12-08"
scope: "commit 026c13e5, plan item A5 (S81-74): of two quick clicks on the files of two steps, the latest click wins"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 026c13e5, the latest click on the file of a step wins

The review checks that `Why::Step` carries a ticket of `App.step_read`, that a new click cancels
the read of the click that it replaces, and that a late answer of a replaced click changes
nothing. The core behavior is correct. The tests do not check which ticket the cancel names, nor
that the runtime can abort the read, and a step click still wins over a later open of another
file.

## Scope

Reviewed: `src/core/app/steps.rs`, `src/core/app/task.rs`, `src/core/app/cmd.rs`,
`src/core/app/step.rs`, `src/core/app/mod.rs`, `src/core/app/new.rs`, `tests/common/mod.rs`,
`tests/core_update.rs`, `tests/interactivity.rs`, and the seven tests that now click through
`open_step` (`tests/document_text.rs`, `tests/float.rs`, `tests/layout.rs`,
`tests/page_moves.rs`). Requirements: TICKET-1, TICKET-6, TICKET-7, TICKET-8, INTER-9.

Not reviewed: the runtime abort table itself (`src/runtime/abort.rs`), which this commit does not
change.

Checked with no finding:

- `the_latest_click_on_the_file_of_a_step_wins` fails when `step_read` has no ticket check (the
  parent behavior): the file of the earlier click opens. It fails when the click sends no cancel.
- A read that fails (`text: None`) shows "… is not a file here" only for the latest click, in
  both orders of the answers. The answer of a replaced click shows no error.
- A second click on the same file cancels the first read, and the file opens with the second
  answer. A click after the answer sends no cancel.
- `a` on a step (`step_to_chat`) reads no file and is not changed. `open_step_file` is the only
  place that makes a `Why::Step`. `Why::Peek` and `Why::DeltaHead` keep their tickets.
- `tests/core_update.rs` finds the ticket of `WasRead(Why::Step)`; only `WasRead(Why::Tab)` is
  left without a ticket, with its reason. A panic of the read gives `WasRead` with the same `Why`
  (`src/runtime/guard.rs:137`), so the ticket comes back.

## Findings

| ID    | Severity | Location                         | Finding                                                                                                      | Requirement      | Outcome |
| ----- | -------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------ | ---------------- | ------- |
| A5R-1 | low      | `tests/interactivity.rs:305`     | The test accepts a cancel of any task and ticket; a cancel of the new click's own read passes all tests.     | TICKET-6         | fixed (e6a813da; fix review accepted) |
| A5R-2 | low      | `src/core/app/task.rs:37`        | No test covers the task of a `Why::Step` read; without it the runtime keeps no abort handle, and all tests pass. | TICKET-8      | fixed (e6a813da; fix review accepted) |
| A5R-3 | low      | `src/core/app/steps.rs:44`       | The answer of a step click opens its file after the user opened another file or switched the session.        | TICKET-1, TICKET-7 | fixed (e6a813da; fix review accepted) |
| A5R-10 | low     | `src/core/app/chat_keys.rs:21`, `src/core/app/read.rs:53` | `esc` closes the chat with no cancel of the step read; the late answer opens the step file. | TICKET-1, TICKET-7 | fixed (31caaade; fix review accepted) |
| A5R-11 | low     | `src/core/app/link_open.rs:47`   | A link ask does not cancel the step read; when the step answer comes first, the step file opens and the link answer is dropped. | TICKET-1 | fixed (31caaade; fix review accepted) |
| A5R-20 | low     | `src/core/app/files.rs:34`       | Write mode starts with no cancel of the step read; the late answer ends write mode and opens the step file. | TICKET-1, DOC-12 | fixed (101198de; fix review accepted) |
| A5R-30 | low     | `src/core/app/float.rs:9`        | A new note in the float does not cancel the step read; the late answer saves the float note and opens the step file behind the float. | TICKET-1, FLOAT-3 | fixed (b75a1132; fix review accepted) |
| A5R-40 | low     | `src/core/app/modes.rs:40`, `src/core/app/find.rs:18` | The theme picker and the find panel do not cancel the step read; the late answer closes the picker, or opens the step file under the find panel. | TICKET-1, DOC-14, FIND-12 | fixed (6699f190; fix review accepted) |
| A5R-50 | low     | `tests/interactivity.rs:438`     | No test pins five fields of the click view: session, shown document, mode, tree view and session view. A mutant that leaves them out of the compare passes all tests; a tree view change then opens the step file. | TICKET-1 | fixed (500c86d7; fix review accepted) |
| A5R-60 | low     | `tests/interactivity.rs:456`, `src/core/app/steps.rs:147` | No test pins the tree flag of `sides` alone: the rows `tree` and `delta` also move the focus. With the side panels left out of `View`, a close of the tree from the chat opens the step file, and only the `picker` row fails. | TICKET-1, INTER-9 | fixed (53759a10; fix review accepted) |
| A5R-61 | low     | `src/core/app/steps.rs:146`, `src/core/app/step.rs:29` | No test pins `View.open`. The overlay stack follows `open_now` at the start of each step, so `overlays` already holds each open flag when the click and the answer record their view. With `open` left out of `View`, all tests pass. | TICKET-1 | fixed (53759a10; fix review accepted) |

### A5R-1: the cancel can name the wrong ticket

The new test checks only `matches!(c, Cmd::Cancel(..))`. Mutant at `src/core/app/steps.rs:37`:
`Cmd::cancel(Task::Step, replaced.map(|_| ticket))`, which cancels the read of the new click in
place of the replaced one. The full suite passes with it (2835 passed). In the program, the
executor would abort the read of the latest click, and the ticket would drop the answer of the
first one: the second click opens nothing.

Suggested fix: assert that the second click gives exactly `[(Task::Step, t1)]`, where `t1` is the
ticket of the first read, as `the_root_gives_each_cancel_with_its_field` in
`src/core/app/task_tests.rs` does for the other tasks.

### A5R-2: the abort of a step read is not tested

Mutant: delete the line `Cmd::Read { why: Why::Step { ticket, .. }, .. } => Some((Task::Step,
*ticket))` in `src/core/app/task.rs:37`. The full suite passes with it (2835 passed). Then
`Aborts::keep` keeps no handle for the read, and `Cmd::Cancel(Task::Step, _)` does nothing: the
cancel of TICKET-6 has no effect, against TICKET-8. The driver of the tests ignores cancels, so
the seven tests that click through `open_step` cannot see it.

Suggested fix: add `Why::Step` to `a_cancel_names_the_field_and_the_ticket`
(`src/core/app/task_tests.rs`), or add an executor test in `src/runtime/executor_tests.rs` in
which a cancel of `(Task::Step, t)` drops the answer of a `Why::Step` read with the ticket `t`.

### A5R-3: a step click wins over a later open

Probe (core level, as the new test): click the step file `docs/a.md`, then
`files::open_file(docs/b.md)`, then the answer of the click comes. `docs/a.md` is shown, not the
file that the user opened last. A second probe: click `docs/a.md`, then `chat::switch_session(1)`
and `chat::toggle_chat`. Neither gives a cancel, and `docs/a.md` opens in session 1. The link of
the transcript handles the same case: `link_found` (`src/core/app/link_open.rs:67`) drops an
answer when the document or the session changed since the ask. The parent had the same behavior;
the read of a local file takes milliseconds, so the window is short.

Suggested fix: keep the session and the document of the click with the ticket, and drop the
answer when either changed, as `link_found` does; or cancel `step_read` (with its
`Cmd::Cancel`) when another file opens or the session changes. If the user prefers the current
behavior, record that `step_read` belongs to the root, which does not close, so TICKET-7 does not
apply.

### A5R-10: `esc` closes the chat and keeps the step read

e6a813da cancels the step read in `chat::toggle_chat` (`c`, `[ chat ]`). Two other paths hide the
chat with `ViewMsg::Hide` and `ViewMsg::Unpin` and do not call `drop_step_read`: `esc` in the chat
with an empty question (`src/core/app/chat_keys.rs:21`) and `esc` in the note pane while the chat
shows (`src/core/app/read.rs:53`). Probe (driver, `tests/` file, removed): open `docs/c.md` and the
chat, click the step file `docs/a.md` with the read waiting, press `esc`. The chat closes, and
then `docs/a.md` opens. Both orders of the focus give the same result. The rule that the fix
states ("the chat closes") holds for one key only.

Suggested fix: call `drop_step_read` at each place that closes the chat, or close the chat in one
function that `toggle_chat` and both `esc` paths call. Add the `esc` paths to
`a_switch_of_the_session_or_a_close_of_the_chat_drops_the_click_on_the_file_of_a_step`.

### A5R-11: a link loses to an earlier step click

`ask_link` (`src/core/app/link_open.rs:47`) does not cancel a waiting step read. Probe (driver,
removed): on `docs/c.md`, click the step file `docs/a.md` with the read waiting, then press
`enter` on the link `docs/b.md`. The step read answers first, `docs/a.md` opens, and
`link_found` drops the link answer because the document changed. The user asked for `docs/b.md`
last and sees `docs/a.md`. When the link answer comes first, `open_file` cancels the step read
and `docs/b.md` shows; so the result depends on the order of the two answers. The window is the
time of a local read.

Suggested fix: call `drop_step_read` in `ask_link` when it asks, as `open_file` does. A link that
finds no target then leaves no step file to open, which matches "the user went elsewhere".

### A5R-20: write mode loses to an earlier step click

`files::start_write` (`src/core/app/files.rs:27`) drops a waiting open of a file (`DropOpen`,
DOC-12) but not a waiting step read. Probe (core level, as the tests of the fix, removed): open
the chat, click the step file `docs/a.md` with the read waiting, start a new note, then the
answer of the click comes. Before the answer: write mode, the new note. After it: read mode and
`docs/a.md`; `open_file` saves the note and ends write mode under the user. The edit of the shown
note (`i`, and a link that finds no target) goes through the same function. The window is the
time of a local read.

Suggested fix: call `steps::drop_step_read` in `start_write` next to `DropOpen`, and add write
mode to the leave cases of
`a_switch_of_the_session_or_a_close_of_the_chat_drops_the_click_on_the_file_of_a_step`. With
that line, the probe passes.

### A5R-30: the float of a new note does not cancel the step read

The keys of a new note (`new_note` in the global keys and in the notes view of the tree) call
`float::open_float`, not `files::start_write`, so the fix of A5R-20 does not cover them. Probe
(core level, removed): open the chat, click the step file `docs/a.md` with the read waiting, open
the float, type `x`, then the answer of the click comes. `open_float` gives no cancel. The answer
runs `open_file`: it writes the float note (`WriteNote`) while the user types, and it opens
`docs/a.md` behind the float. The float stays open in write mode. After `esc`, the screen shows
`docs/a.md`, not the screen from before the float (FLOAT-3). The window is the time of a local read.

Suggested fix: call `steps::drop_step_read` in `open_float`, and add the float to the leave cases
of `a_switch_of_the_session_or_a_close_of_the_chat_drops_the_click_on_the_file_of_a_step`. If an
open behind the float is the intended behavior, then state it in the float specification instead.

### A5R-40: the theme picker and the find panel do not cancel the step read

Two panels that the user opens over the view after a step click keep the read. Probes (core
level, removed): open the chat, click the step file `docs/a.md` with the read waiting, then:

- `t` in the note pane (`picker_msg(Open)`): no cancel. The late answer runs `open_file`, which
  closes the theme picker (DOC-14) under the user and opens `docs/a.md`.
- `alt-/` (`open_find`): no cancel. The late answer opens `docs/a.md` under the find panel. After
  `esc` the screen shows `docs/a.md`, not the screen under the panel when it opened (FIND-12).

Places that open a panel over the view without `drop_step_read`, read and not probed: help
(`input::open_help`), the session view (`cli::open_cli`), the notes view (`modes::open_notes`),
the file prompt, the conflict question, tips, the key float and the music question. A late answer
opens the step file behind each of them; only the picker and find change state that the user
sees. The window is the time of a local read.

Suggested fix: call `steps::drop_step_read` in `open_find` and when the picker opens (`Out::Opened`
in `modes::picker_msg`), and add both to the leave cases of
`a_switch_of_the_session_or_a_close_of_the_chat_drops_the_click_on_the_file_of_a_step`. If an
open under a panel is the intended behavior, then state it in the interactivity specification.

### A5R-50: five fields of the click view have no test

`steps::View` holds the session, the shown document, the mode, the focus, the overlays, the open
flags, the side panels, the tree view and the session view. The table test
`a_change_of_the_view_after_a_click_on_the_file_of_a_step_keeps_the_screen` changes only overlays,
side panels and the focus. Mutant at `src/core/app/steps.rs:141`: `session: 0`, `doc: None`,
`mode: Mode::Read`, `tree: String::new()`, `cli: None`. The tests of `interactivity` and `find`
pass with it (42 passed). The session, the document and the mode have early cancels, so the gap
there is only defense in depth. The tree view and the session view do not.

Probe (driver level, removed): open the tree, focus the chat, click the step file `docs/a.md`
with the read waiting, then `tree::show_tree_view(View::Text)`. The tree view goes from `""` to
`"text"`; the tree stays open and the focus stays on the chat. With the commit the file does not
open. With the mutant `tree: String::new()` alone, `docs/a.md` opens, and the table test still
passes.

Suggested fix: add a tree view change (the tree open before the click) and a session view change
to the table test. Each case shall fail when its field is left out of `View`.

### A5R-60: the tree flag of the side panels has no test alone

The rows `tree` and `delta` of the table test open a side panel and move the focus too (to the
tree, and to the note pane). Probe (driver level, removed): open the tree, focus the chat, click
the step file `docs/a.md` with the read waiting, then `tree::toggle_tree`. Only the tree flag of
`sides` changes; the focus stays on the chat. With the commit the file does not open. With the
mutant `sides: [(Side::Tree, false); 4]`, `docs/a.md` opens, and the table test fails only at
`picker`. The tree view row (A5R-50) has the same setup, so the gap is the flag, not the setup.

Suggested fix: add a row `tree close` to the table test: setup `open_tree_in_chat`, change
`toggle_tree`. It fails with the mutant above.

### A5R-61: `View.open` has no test

`step::step` (`src/core/app/step.rs:29`) makes the overlay stack follow `open_now` before each
message, and again after it. The click and the answer each record `View` in a handler, so
`overlays` already holds each open flag of `open`. Mutant `open: [(Overlay::Float, false); 9]`:
`cargo nextest run --test interactivity --test links --test find --test float` passes (96
passed). The field adds no check that a test of a real step can see.

Suggested fix: remove `open` from `View`, with a comment that the stack follows the open flags;
or add a part to `each_part_of_the_view_of_a_click_counts` that sets an open flag without the
stack (for example the tips), and state why the field stays.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A5R-1 | e6a813da: the test asserts that the second click cancels exactly `(Task::Step, t1)` and that the file of the later read opens | a critic with a new context that did not write the fix | accepted | The mutant `Cmd::cancel(Task::Step, replaced.map(\|_\| ticket))` fails `the_latest_click_on_the_file_of_a_step_wins` (`tests/interactivity.rs:331`). |
| A5R-2 | e6a813da: `a_cancel_names_the_field_and_the_ticket` covers `Why::Step`; the executor test `a_cancelled_read_of_the_file_of_a_step_gives_no_answer` aborts a slow step read | a critic with a new context that did not write the fix | accepted | The mutant without the `Why::Step` line of `src/core/app/task.rs:37` fails both tests (`task_tests.rs:14`, `executor_tests.rs:734`). |
| A5R-3 | e6a813da: `steps::drop_step_read` cancels the step read in `files::open_file`, `chat::switch_session` and `chat::toggle_chat` | a critic with a new context that did not write the fix | accepted | Driver probes with the read waiting: an open from the tree, from find (`enter`), from a tab (`alt-.`) and the session key `F7` each show the file of the user, not the step file; each probe fails when `drop_step_read` does nothing. The two new tests fail with that mutant, and the close case fails without the line in `toggle_chat`. The same file from the tree opens it at the top: the later open wins, which is right. A close and a reopen of the chat cancel the read: the file does not open; the window is the time of a local read, so this is acceptable. `a` on a step and the other readers do not use `step_read`. Gaps: A5R-10, A5R-11. |
| A5R-10 | - | - | - | New in the fix review of e6a813da. |
| A5R-11 | - | - | - | New in the fix review of e6a813da. |
| A5R-10 | 31caaade: `esc` in the chat (`chat_keys.rs:21`) and `esc` in the note pane (`read.rs:54`) call `drop_step_read` before they hide the chat; the test of the close covers both | a critic with a new context that did not write the fix | accepted | Without the line in `chat_keys.rs` the test fails at `esc-chat`; without the line in `read.rs` it fails at `esc-note` (`tests/interactivity.rs:383`, no cancel). Only `toggle_chat` and the two `esc` paths send `ViewMsg::Hide`; no button of the chat panel closes it. A terminal that opens in the chat pane keeps the chat, and the step file that opens behind it does not take the keys. |
| A5R-11 | 31caaade: `ask_link` calls `drop_step_read` when it asks; the test `a_link_after_a_click_on_the_file_of_a_step_wins` | a critic with a new context that did not write the fix | accepted | Without the line in `link_open.rs` the test fails: the step file opens (`tests/links.rs:141`). A link from the note and a link from the transcript both ask through `ask_link`. A ctrl-click on the file of a step in the transcript still opens it at the line of the step (probe, INTER-9). |
| A5R-20 | - | - | - | New in the fix review of 31caaade. |
| A5R-20 | 101198de: `files::start_write` calls `steps::drop_step_read` after `DropOpen`; the leave cases of the close test get `write`, and the test checks that the mode stays | a critic with a new context that did not write the fix | accepted | Without the new line the test fails at `write`: no cancel (`tests/interactivity.rs:384`). Probe: the edit of the shown note (`start_write` with `new` false) cancels the read, and the late answer keeps write mode. `i`, a link with no target and `DeltaAct::Write` all go through `start_write`. zendo has no command line option that starts a new note. The keys of a new note open the float, which `start_write` does not cover: A5R-30. |
| A5R-30 | - | - | - | New in the fix review of 101198de. |
| A5R-30 | b75a1132: `float::open_float` calls `steps::drop_step_read` after the save of write mode; the leave cases of the close test get `float` | a critic with a new context that did not write the fix | accepted | Without the new line the test fails at `float`: no cancel (`tests/interactivity.rs:386`). Probes through the keys, each with `docs/b.md` shown: `alt-n` in the chat and in the note pane, `n` in read mode and `n` in the notes view of the tree all cancel the read. After `x` and the late answer: the float stays, no `WriteNote`, nothing opens behind it, and `esc` shows `docs/b.md` again. Each probe fails with the mutant. The theme picker and the find panel keep the read: A5R-40. |
| A5R-40 | - | - | - | New in the fix review of b75a1132. |
| A5R-40 | 6699f190: the click records its view (`steps::View`); `StepWait` in `steps_model.rs` counts an answer only for the latest ticket and the same view; the early cancels stay; new tests for the picker, find and a table of view changes | a critic with a new context that did not write the fix | accepted | Mutant: the answer counts without the view compare. The picker test, the find test and the table test fail; the table names help, find, picker, notes, tree, delta and focus (float has its early cancel). The table without a change opens the file. Probes with the read waiting, each then answered: a chat scroll message, the wheel at three places of the screen, `up` in the chat, a typed `x`, a draw at 120x30 and a draw at the same size. In each the file opens: the rule does not drop an answer for a change that the user does not see. A click in the note pane moves the focus and drops the answer; the focus is part of the approved view, so this is not a defect. `the_latest_click_on_the_file_of_a_step_wins` passes (TICKET-1). Gap: A5R-50. |
| A5R-50 | - | - | - | New in the fix review of 6699f190. |
| A5R-50 | 500c86d7: the unit test `each_part_of_the_view_of_a_click_counts` (`src/core/app/steps_tests.rs`) changes the session, the document, the mode, the tree view and the session view one at a time; the table test gets the rows `tree view` (tree open, focus in the chat) and `session view` | a critic with a new context that did not write the fix | accepted | Mutants, each alone: `session: 0`, `doc: None`, `mode: Mode::Read`, `tree: String::new()`, `cli: None`. Each fails the unit test, which names its part. `tree` and `cli` also fail the table test at `tree view` and `session view`. Debug probes of `View`: each unit part and each new row changes only its field. The read is in `waiting()` after the click and runs in the step of the change, after it; with the `tree` or `cli` mutant the file opens, so the answer comes after the change. Both tests name INTER-9 and TICKET-1. The unit test uses an app in memory and writes no file; each row has its own folder through `repo`, which removes a folder left by an earlier run. The older fields: `focus` fails the table at `focus`, `overlays` fails at `help` and `find`, `sides` fails only at `picker`. Gaps: A5R-60, A5R-61. |
| A5R-60 | - | - | - | New in the fix review of 500c86d7. |
| A5R-61 | - | - | - | New in the fix review of 500c86d7. |
| A5R-60 | 53759a10: the table test gets the row `tree close` (setup `open_tree_in_chat`, change `toggle_tree`) | a critic with a new context that did not write the fix | accepted | Mutant `sides: [(Side::Tree, false); 4]`: the table fails at `picker` and `tree close`. Mutant that drops only the tree flag of `sides_now`: the table fails only at `tree close`. So the row changes the tree flag alone; the focus and the other fields stay. The comment names INTER-9 and TICKET-1; the row has its own folder `inter-click-view-tree close`. |
| A5R-61 | 53759a10: `open` leaves `View`; a doc comment on `overlays` states that the stack follows the open flags before and after each message | a critic with a new context that did not write the fix | accepted | `open` adds a check only when a flag differs from the stack at `view_of`. At the answer, `step::step` follows the flags just before the `WasRead` handler; only input is held, and `play_held` plays it through `update_into`, which follows too. At the click, `click_step` runs only from `mouse::click` in a `Pointer` message. Only `WorktreeConfirm` and `FilePrompt` let a click through to it, and no code between the follow and `view_of` writes one of the nine flags. Probe: an assert in `view_of` that the stack holds exactly the open flags; `--lib` with `interactivity`, `links`, `find`, `float` and `core_update`: 2065 passed, no assert. `step::run` does not follow, but its callers (exit, terminal start, test driver) do not click a step. No new finding. |

## Checks run

- `cargo nextest run -j 8 --test interactivity --test core_update --test layout --test float
  --test document_text --test page_moves` on 026c13e5: 162 passed.
- Mutant: no ticket check in `step_read`: the new test fails (`tests/interactivity.rs:304`).
- Mutant: no cancel in `open_step_file`: the new test fails (`tests/interactivity.rs:305`).
- Mutant A5R-1 and mutant A5R-2, each alone: `cargo nextest run -j 8 --no-fail-fast` passes
  (2835 passed, 9 skipped).
- Probes for failed reads, the same file twice, a session switch and a later open: written in
  `tests/interactivity.rs`, run, and removed. The worktree is back at a clean 026c13e5.
- Fix review of e6a813da, with the tree of `src/runtime/test_folder.rs` from aad12209 (e6a813da
  does not build alone): `cargo clippy --all-targets -- -D warnings` passes;
  `cargo nextest run -j 8 --no-fail-fast`: 2856 passed, 8 skipped.
- Mutants A5R-1, A5R-2, an empty `drop_step_read`, and no `drop_step_read` in `toggle_chat`: each
  fails a test of the fix. Probes in a separate test file: tree, find, tab and session key pass;
  link and both `esc` paths fail (A5R-10, A5R-11). The probe file and all mutants are removed.
- Fix review of 31caaade: `cargo clippy --all-targets -- -D warnings` passes;
  `cargo nextest run -j 8 --no-fail-fast`: 2878 passed, 8 skipped.
- Mutants, each alone: no `drop_step_read` in `chat_keys.rs`, in `read.rs`, in `link_open.rs`;
  each fails its new test. Probes in a separate test file: write mode after a click fails
  (A5R-20) and passes with `drop_step_read` in `start_write`; a ctrl-click on the file of a step
  passes. The probe file and all mutants are removed.
- Fix review of 101198de: `cargo nextest run -j 8 --test interactivity --test float`: 51 passed.
  Mutant: no `drop_step_read` in `start_write`; the new case fails. Probes for the edit of the
  shown note and for the float, in `tests/interactivity.rs`: the edit passes, the float fails
  (A5R-30). The probe and the mutant are removed.
- Fix review of b75a1132: `cargo nextest run -j 8 --test interactivity --test float` with the
  probes: all pass except the two probes of A5R-40. Mutant: no `drop_step_read` in `open_float`;
  the close test and the four key probes fail. The probe file and the mutant are removed.
- Fix review of 6699f190: `cargo clippy --all-targets -- -D warnings` passes;
  `cargo nextest run -j 8 --test interactivity --test float --test links --test find`: 93
  passed. Mutants, each alone: no view compare in `StepWait::update` (three tests fail); five
  view fields left out (all pass, A5R-50); the tree view field left out (the tree view probe
  fails). Probes for scroll, wheel, cursor, typing and resize pass. The probes and the mutants
  are removed.
- Fix review of 500c86d7: `cargo clippy --all-targets -- -D warnings` passes. Nine mutants of
  `view_of`, one field each, with the unit tests of `steps` and
  `cargo nextest run -j 8 --test interactivity --test links --test find --test float` (96 tests):
  the results are in the fix review row of A5R-50; `open` alone passes all (A5R-61). Probes of
  the rows and of the tree flag (A5R-60) in `tests/interactivity.rs` and `steps_tests.rs`. The
  probes and the mutants are removed; the worktree is back at a clean 500c86d7.
- Fix review of 53759a10: `cargo clippy --all-targets -- -D warnings` passes. Mutants of
  `sides` (all flags; the tree flag alone) against the table test: results in the fix review row
  of A5R-60. Probe of A5R-61: an assert in `view_of` that the overlay stack holds exactly the
  open flags; `cargo nextest run -j 8 --lib --test interactivity --test links --test find
  --test float --test core_update`: 2065 passed. The mutants and the probe are removed; the
  worktree is back at a clean 53759a10.
