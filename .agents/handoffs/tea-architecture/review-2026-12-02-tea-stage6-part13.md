---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 13 (plan 6.2a): 91d75606"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 13 of the move to The Elm Architecture

The review covers 91d75606. With it, each open of another document is one command
`Cmd::OpenDocument` with a ticket. The runtime reads the file, or takes the text of the library,
and builds the `Kept` blocks at the read width. The current document stays until
`Msg::DocumentOpened` comes. The answer makes the file current (`Files::opened`), gives the
blocks to the model (`editor::Msg::Blocks`) and applies `after_open`. The ticket logic of
`Files::open` and `Files::opened` is right for the cases that it covers: two quick opens, the
open of the current document while another one opens, a missing file, a file outside the
repository, and a markdown file outside the library with front matter. The open itself is
asynchronous now, but the rest of the model still acts as if it were synchronous. Callers that act
on the new file right after `open_file`, and every path that changes the current document without
`Files::open`, now race with the answer. One of these races is deterministic: a new file of the tree
opens write mode on the previous document (D13-1). The others are below.

## Scope

Reviewed: the diff of 91d75606 (`files_open.rs`, `files_state.rs`, `files.rs`, `files_apply.rs`,
`files_msg.rs`, `perform.rs`, `editor.rs`, `geometry.rs`, `writer.rs`, `kept.rs`,
`driver_steps.rs`, the tests in `document_text.rs` and `files_state_tests.rs`). Also reviewed: the
14 callers of `open_file` (`files_apply.rs`, `find.rs`, `version.rs`, `spec.rs`, `steps.rs`,
`tree.rs`), `fit_document`, `read_area`, `read_geometry`, `code_column`, `Files::loaded`,
`has_text` and `notes::load`, checked against DOC-9, DOC-12, TICKET-1 and the requirements of the
callers.

Not reviewed, because the plan does them later: the readers of `info::note` that still use the
current document while a file loads (the DOC-12 split of the shown and the chosen document), the
shimmer (DOC-13), and a new width while a document loads (DOC-14). The findings below are not
part of that scope. Each one shows a wrong result after the answer, or a race that the split does
not remove.

Each finding was reproduced with a probe test in a copy of the repository (`probe_*` in
`files_state_tests.rs`, `tests/probe_open.rs`, `tests/worktree.rs` and `tests/templates.rs` of the
copy). Each probe fails on 91d75606, except where the finding says otherwise. The probes are not in
the repository.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| D13-1  | high     | `src/core/app/files_apply.rs:102` | A new file of the tree opens write mode on the previous document, because `start_write` comes right after `open_file`, while the open waits. | FILES-19, DOC-12 | fixed |
| D13-2  | medium   | `src/core/app/files_state.rs:231`, `src/core/app/files_text.rs:25` | A waiting open is not dropped when the current document changes another way (`show_note`, `saved`), so its late answer replaces the choice of the user, also under write mode. | TICKET-1, DOC-12 | fixed |
| D13-3  | medium   | `src/core/app/version.rs:86` | A change of the agent session while a file opens follows the current document, not the chosen file: the chosen file is lost, or it gets the place of the session document. | FILES-39, FILES-42, FILES-50 | fixed |
| D13-4  | medium   | `src/core/app/files_msg.rs:126` | `Files.place` is not tied to an open: the line of a step or a find for B applies to C when an open of C replaces the open of B. | INTER-9 | fixed |
| D13-5  | medium   | `src/core/app/files_state.rs:261` | A notes load that was asked before the answer drops the opened file from the library, and the note pane shows no document until the next load. | TICKET-1, DOC-12 | fixed |
| D13-6  | medium   | `src/core/app/files_state.rs:266` | A file in the notes folder that the load does not read (a subfolder, a file that is not `.md`) does not join `extra`, so the next load drops it and the current document jumps to the newest note. | FILES-58, DOC-12 | fixed |
| D13-7  | medium   | `src/core/app/files_open.rs:11` | For a code file that the library does not have, the command takes the gutter of one line, so in a pane narrower than the code width the model wraps every line again. | DOC-9 | fixed |
| D13-8  | medium   | `src/core/app/files_open.rs:44`, `src/core/editor/geometry.rs:55` | `place_when_open` with `Place::Line` reads `fit::shown` before the fit, and the empty geometry of `Document::of` makes the cache render the whole document on the loop of the UI. | DOC-9, BUDGET-1 | fixed |
| D13-9  | low      | `src/core/app/files_state.rs:267` | The note of a file that opens gets the time of the answer, not the time of the file: the date in the head and the order of the notes are wrong until a load. | - | fixed |
| D13-10 | low      | `src/core/app/files_state.rs:256`, `:266` | For a library document, the step copies the whole text up to three times on the loop of the UI, and a second open of the file that opens sends a second command. | DOC-9, BUDGET-1 | fixed |
| D13-11 | low      | `tests/document_text.rs:568`, `:597` | The tests do not run the runtime part of the open, the read path, or the ticket cases. The spec still says that the acceptance test is not written. | DOC-9, DOC-12 | fixed |

### D13-1: a new file of the tree opens write mode on the previous document

Evidence: `file_made` calls `open_file(path)` and then `start_write(app, cmds, false)`. The open
now only asks for the file, so `start_write` reads `info::note`, which is the previous document. Probe
`probe_new_file_writes_the_new_file` (after `a_new_file_starts_from_the_template_of_its_folder`,
with `docs/specs/old.md` open): after `F3`, `audit-log`, `enter` and a tick, the mode is `Write`,
`writer.path()` is `docs/specs/old.md`, and `files.current()` is `docs/specs/audit-log.md`. What the
user types next goes into `old.md`. No test of the suite caught it: all 1678 tests pass.

Other callers that act on the new file right after `open_file`:

- `spec.rs:114` `float_to_spec`: the float save does not set `current`, so the open waits.
  `send_to_spec` then sees `current != path` and calls `open_file` a second time (a second
  command). It also reads `info::scope` (the open document) for the task. These two points were
  read in the code only, not reproduced.
- `find_enter` and `step_read` set their place through `when_open`, which waits (see D13-4).

Suggested fix: keep the intent of the caller with the open, as `Files.place` does for the place,
for example an `after` field of the open (`Write`, `Place`, `Focus`) that `document_opened`
applies. Another way: `file_made` and `float_to_spec`, whose library has the text already, make the
file current at once and send only the wrap. Add the probe as a test.

Fix review (fe80199b): accepted. `file_made` sends `WriteWhenOpen` while the open waits.
`document_opened` reads the flag before `Opened` and starts write mode after `after_open`. The flag
belongs to the `Opening`, so it goes away with a replaced or dropped open. `made` no longer goes
through `saved`, so it does not change `current`. `a_new_file_of_the_tree_opens_to_write_itself`
fails when the `WriteWhenOpen` branch is removed. The second open in `float_to_spec` is gone,
because `open` now returns `None` for the file that is opening. `send_to_spec` takes the scope of
the note while it opens; that matches the old order (the open unpinned before `info::scope`). No
test covers it: the mutant that restores `info::scope(app)` passes `note_to_spec` and the spec unit
tests. Part B can add that test; it does not block the fix.

Fix review (e520528e), the scope of `send_to_spec`: accepted. The scope change is reverted, and
the reason given holds. `send_to_spec` passes `path` as `doc` to `ask_about`. `ask_question` uses
`scope` only in `prompt_text`, and `prompt_text` takes the `doc` branch first (`file_lines` of the
note) and does not read `scope` then. So the old scope of the document before the open goes
nowhere, and no change or test is needed.

### D13-2: a late answer replaces a later choice of the current document

Evidence: only `Files::open` clears `opening`. `show_note` (the keys of the next and the previous
note, `read.rs:34`), `saved`, `made` and the first `loaded` set `current` and leave the open
waiting. Probe `probe_step_while_opening_is_overridden`: `open(code.rs)`, then `show_note(1)`, then
the answer of the open: `opened` returns true and the current document is `code.rs`, not the
note that the user stepped to. Probe `probe_write_mode_while_opening`: `alone(open_file(B))`, then
`i`, then the answer: write mode edits A while `files.current()` is B, so the tree, `active_doc`,
`scope` and the chat follow B. After `esc`, `saved` sets `current` back to A, and the open of B is
lost with no message.

Suggested fix: change `current` in one place that also clears `opening` (a private
`set_current`). In `document_opened`, drop the answer, or keep it until read mode, while write mode
or the float holds the editor.

Fix review (fe80199b): accepted, with notes. `drop_open` is called by `show_note`, `saved`,
`start_write` (`FilesMsg::DropOpen`), and by `deleted` and `moved` for the path that opens. The
first `loaded` does not choose the newest note while an open waits. This is a set of call sites,
not the single setter that was suggested, but every writer of `current` in `Files` is covered.
Write mode cannot start with a waiting open any more, because `start_write` drops it and
`open_file` leaves write mode before it opens. Tests:
`a_step_to_a_note_drops_the_open_that_waits` and
`write_mode_while_a_file_opens_keeps_the_shown_document` each fail when their `drop_open` is
removed. No test covers three changes: the first-load change, and the drops in `deleted` and
`moved`. The mutants that remove them pass the whole library and `files_*`. Two notes, neither
blocking. (1) `moved` drops the open and does not follow the new name, so renaming the file that
opens (tree preview, then `r`) shows the previous document and not the renamed file. Before
91d75606 the renamed file showed. (2) If the open that waits at the first load is dropped later,
`current` stays `None`, because `first` is used up. No path to this was found.

Fix review (e520528e), the gaps in the tests: accepted. `a_delete_or_a_move_of_the_file_that_opens_drops_the_open`
fails when the drop in `deleted`, the drop in `moved`, or the first-load condition is removed (three
mutants, each killed). Note (1), the rename: no change needed. A rename of the file that opens must
come before the answer. That takes a prompt and typing, and the answer of a normal file comes in
milliseconds, so it needs a very large or slow file. Then the previous document stays on the screen
and the user can open the renamed file. Nothing is lost or written wrong. Following the new name
would need the answer of the old path to count for the new one, which is more logic than the case
is worth.

### D13-3: a change of the session while a file opens

Evidence: `follow_session` and `open_session_doc` read `files.current()`. Probe
`probe_session_switch_while_opening` (`tests/worktree.rs`): session 1 shows
`.worktrees/1/a.md`, then `alone(open_file(b.md))`, then session 2 and `follow_session` in the same
wait. The result is `.worktrees/2/a.md`; the expected result is `.worktrees/2/b.md`. B's open is
replaced, and its answer is dropped as stale. Two more cases were read in the code. When the session
document equals the current one, `open_session_doc` opens nothing, sets `Place::At` through
`when_open`, and the waiting open of B gets that place. When `session_path(A) == A`, nothing
changes, and B opens in the version of the old session (FILES-42).

Suggested fix: in `follow_session` and `open_session_doc`, take the chosen file
(`opening().or(current())`) and open its version in the new session. Drop the waiting open when the
session opens its own last document.

Fix review (fe80199b): accepted. `follow_session` takes `opening().or(current())`. When the chosen
path in the new session is the path that opens already, `open_file` asks nothing, because `open`
returns `None`. `open_session_doc` calls `open_file` also when its document is current and an open
waits. The current-document branch of `open` drops the waiting open, and `when_open` then sets the
session place on the right document. `a_switch_while_a_file_opens_follows_the_chosen_file` fails
when `chosen` is `current()` only. The `open_session_doc` branch has no test.

Fix review (e520528e), the test of `open_session_doc`: accepted.
`a_switch_to_the_document_of_the_session_drops_the_open` fails when the `|| opening().is_some()`
condition of `open_session_doc` is removed.

### D13-4: a place of one open applies to another

Evidence: `WhenOpen` stores one `Place` in `Files.place`, and only `TakePlace` clears it. Probe
`probe_stale_place`: a step answer for B at line 80 (`Msg::WasRead { why: Why::Step .. }` inside
`alone`), then `alone(open_file(C))`, then ticks. C opens with the cursor on row 80, not at its
top. Before this commit the place of a note in the library was used at once.

Suggested fix: clear `place` in `Files::open` when it starts a new ticket. The callers call
`when_open` after `open_file`, so their own place stays. Another way: keep the place with the
ticket.

Fix review (fe80199b): rejected in part. `open` clears `place` when it starts a new ticket. The
first probe passes again (`probe_stale_place_other`: C opens at row 0), and
`the_place_of_an_open_does_not_go_to_the_next_open` fails without the clear. Two ways that end a
waiting open still leave its place, and both were reproduced in a copy of fe80199b:

- `probe_stale_place_current`: A (61 paragraphs) is open. A step answer for B at line 80 waits.
  Then `open_file(A)`. The current-document branch of `open` drops the open but keeps `place`, and
  `after_open` calls `place_when_open`, so A goes to row 80 instead of row 0.
- `probe_stale_place_after_drop`: the same step for B, then `[` (`show_note`, which drops the
  open). The note stays at row 0, but the next notes load (`notes_came` calls `place_when_open`)
  moves it to row 80. The same holds after `start_write`, `deleted` and `moved`, because
  `drop_open` does not clear `place`.

Change: clear `place` in `drop_open` and in the current-document branch of `open`. The callers
(`find_enter`, `step_read`, `open_session_doc`) call `when_open` after `open_file`, so their own
place stays. Add the two probes as tests.

Fix review (e520528e): accepted. `drop_open` clears `place`, and the current-document branch of
`open` goes through `drop_open`. Both probes of the first fix review now pass in a copy of
e520528e: `probe_stale_place_current` (A stays at row 0) and `probe_stale_place_after_drop` (row 0
after the `[` and the load). `the_place_of_a_dropped_open_goes_nowhere` covers both ways. It fails
when `drop_open` keeps the place, and it fails when the current-document branch only sets
`opening = None`. No legitimate place is lost:

- `find_enter`, `step_read` and `open_session_doc` call `when_open` after `open_file`.
- `start_write` after `file_made` runs after `after_open`, which has used the place already.
- A save in the float does not reach `Files::saved`, so a place that waits for the float stays.

### D13-5: an older notes load drops the opened file

Evidence: before this commit, `Files::open` started a new load (`reload`) for a file outside the
library, so any load in flight became stale (TICKET-1). Now `opened` adds the note with `has_text`
and starts no load. A load that was asked earlier, with an `extra` list without the file,
still resolves and replaces the notes. `loaded` keeps `current`, because the file is in `extra`,
but `note()` is `None`. Probe `probe_reload_in_flight_drops_the_opened_file`: `reload()`, then
`open(code.rs)` and its answer, then the answer of the first load: `f.note()` is `None`. Loads
come often while an agent writes notes (`changed.notes`).

Suggested fix: in `opened`, when the library had no text, make the loads in flight stale (start a
new ticket of `notes`, or return the `reload` effect as before). Another way: let `loaded` keep the
notes of `extra` paths that the answer lacks, as it does for a waiting write.

Fix review (fe80199b): accepted. `opened` returns `reload()` when the library did not know the
file. The new ticket makes a load asked before stale (TICKET-1), and `docs.rs` turns the effect
into `Cmd::LoadNotes`. `a_load_of_before_the_open_keeps_the_opened_file` fails when `opened`
returns `None`. The cost is one notes load for each open of a file the library does not know.
Before 91d75606 `open` asked for the same load, so this is no regression. The load also replaces
the time of the answer with the time of the file, a little after the open (see D13-9, part B).

### D13-6: a file in the notes folder that the load does not read is lost

Evidence: `has_text` adds a path to `extra` only when it is outside `store.dir`. The check in
`opened` comes after `has_text`, which has put the note in the library, so the path never joins
`extra`. `load_all` reads only the `.md` files at the top of the notes folder. Probe
`probe_file_in_notes_subfolder_is_lost_at_reload`: open `docs/sub/c.md` (the notes folder is
`docs`), then a load: the current document becomes the newest note. Before this commit, `open`
put such a file in `extra`.

Suggested fix: compute "the library does not know the file" before `has_text`, as `open` did,
and push the path to `extra` on that value.

Fix review (fe80199b): accepted. `opened` computes `unknown` with `body_of` before `has_text` and
pushes the path to `extra`. `a_file_in_a_folder_of_the_notes_stays_after_a_load` fails without the
push. A top-level note that the library did not have yet now joins `extra` too. That is harmless:
`load_notes` skips an `extra` path that the folder load has.

### D13-7: the width of a code file that the library does not have

Evidence: `open_document` passes `lines = 1` to `code_column` when the command carries no text.
`read_area` passes `n.body.lines().count()`. `code_column` takes `gutter(n)` from the column, so the
text widths differ whenever `area.width - 4 < code_width + gutter(n)`. With a code width of 120,
that is the common case beside the tree or the chat. `Kept::update` then sees a new width, drops
every block and renders them again. Probe `probe_code_width`: a 30-line `src/x.rs`, a terminal 200
wide, gives 30 renders; one 70 wide gives 60 renders.

Suggested fix: compute the gutter where the text is known: send the area and the code width in
the command, and let the runtime take `code_column` with the line count of the text it read. Add
the probe as a test.

Fix review (74923b94): accepted. `Cmd::OpenDocument` carries `Wrap::Code { area, width }`, and
`Wrap::width(text)` calls `code_column(area, width, text.lines().count())`. The runtime runs it on
the text that it wraps, which is the same body that `read_area` counts. `open` now sends the
untrimmed `body_of`, so the counts are equal for a library document too.
`an_open_wraps_each_block_once` (30 code lines and a markdown file, at widths 70 and 200, with the
driver running the real command) fails with the gutter of one line put back. It also fails when the
runtime always builds `Kept::new(true)`.

### D13-8: a place of lines renders the whole document before the fit

Evidence: `document_opened` gives `Document::of`, with `Geometry::default()` (key 0), and then
`after_open` calls `place_when_open`. For `Place::Line` (a step of the transcript, a find with a
snippet), `place_when_open` calls `fit::shown`, which goes to `read_geometry`. The key of the model
is 0, so the cache makes `read-geometry` and `read-rows` and renders the whole document in the step.
This is the work that DOC-9 moves off the loop. Probe `probe_place_line_renders_the_document`:
`made("read-rows")` and `made("read-geometry")` each grow by 1. The old path did the same, but the
new path keeps the blocks to avoid it.

Suggested fix: apply the place after the model has the geometry: run `fit_document` (or build
the geometry from the `Kept`, with the head and the key) in `document_opened` before `after_open`.

Fix review (74923b94): accepted. `document_opened` calls `fit::fit` after `Blocks` and before
`after_open`. `fit_document` then makes the geometry from the blocks with no render, and `shown`
finds the key of the model. `an_open_at_a_line_renders_no_rows_on_the_loop` fails when the call is
removed: `read-rows` and `read-geometry` are each made once. The fit runs twice in that step (here
and at the end). The second fit finds the same key and does no wrap, and `fit` is already called
inside an update elsewhere (`peek_key_fit`).

### D13-9: the time of a file that opens

Evidence: `opened` calls `has_text(path, &text, app.now.local)`, and `Note::of` takes that time
as `modified`. `notes::load` took the time of the file. `date_label` (the head of the read view)
and the order of `notes()` (the next and the previous note) use `modified`. Probe
`probe_modified_is_the_time_of_the_answer`: a file 30 days old opens with the time of now. It stays
so until a notes load, which comes only after a change of the notes.

Suggested fix: the runtime reads the time of the file with the text, and `DocumentOpened` carries
it to `opened`.

Fix review (74923b94): accepted. The runtime reads the file with `notes::load` (body and file
time), and `opened` keeps that note with `keep_note`. `an_opened_file_keeps_the_time_of_its_file`
covers `Files`. The runtime half has no test: a mutant that builds the note with the time of now in
`perform_files::open_document` passes the whole suite. This is low risk. The load that `opened`
asks for an unknown file (D13-5) brings the time of the file anyway, a moment later. No change is
needed.

### D13-10: copies of the text on the loop of the UI

Evidence: for a document of the library, `open` calls `text_of`, which trims and copies the whole
body into the command. The answer carries it back. `opened` calls `self.text_of(&path).is_none()`,
a second full copy, only to test that the library has the text, and then drops the text of the
answer. For a file read from disk, `has_text(&text)` copies the owned text a third time
(`body.to_string()`). For a code file, `open_document` counts the lines of the text. For 20 MB that
is two or three copies of 20 MB in the steps of the open. Also, a second open of the file that is
opening (`open(B)` twice) sends a second command, which reads, parses and wraps the file again.

Suggested fix: use `body_of(&path).is_none()` in `opened`, move the `String` into the note, and
do not return the text that came from the library (or share it as `Arc<str>`). In `open`, return
`None` when `opening` is the same path.

Fix review (fe80199b), the second open only: accepted. `open` returns `None` when the file is
opening already, and `open_file` then does not run `after_open`, because the open still waits.
`a_second_open_of_the_file_that_opens_asks_nothing` fails without the check. The copies are for
part B and were not reviewed.

Fix review (74923b94), the copies: accepted. `open` sends `body_of(..).to_string()`. That is one
copy, needed to send the text to the runtime, and it is no longer trimmed. The answer no longer
returns the text of the library. `opened` decides with `body_of(..).is_none()`, with no copy, and
moves the note of the runtime into the library (`keep_note`). `has_text` is not used on this path.
The lines of a code file are counted in the runtime (`Wrap::width`). One full copy is left on the
loop, for a document of the library.

### D13-11: the tests miss the runtime path and the ticket cases

Evidence: `the_model_takes_the_blocks_of_the_open` sends its own `Kept`, so it does not test what
`perform` builds: the kind (`Kept::code` or `Kept::new(true)`), the text, the width of the
command against `read_area`. D13-7 passes the whole suite. In
`a_document_of_each_size_opens_through_one_command`, `B` is a note in the library, so the 20 MB
text comes from the library (copied in the step), and the read of the command (`text: None`) is never
run. The test also never applies the answer. No test covers a stale ticket, the open of the
current document while another one opens, or the answer for a missing file. Also,
`docs/zendo/internals/document/document-edits.md:66` still says "unit test, not written yet" for
the acceptance test.

Suggested fix: add a test that lets the driver run the command for a markdown file and a code file
outside the library, in a narrow and in a wide pane, and checks `writer.renders()` against one
render of each block. Add `Files` tests for the stale ticket, the current document while another
one opens, and the missing file. Use a file outside the notes folder for the 20 MB run. Update
the line in the spec. That spec edit changes a reference only.

Seen in the fix review of part A, for part B: `a_document_of_each_size_opens_through_one_command`
can hang. In one full `cargo nextest run` on a copy of fe80199b, it ran for more than 9 minutes.
The stack showed `Driver::send` (the `Resize`) in `fit_document`, wrapping the 20 MB note into the
model. The test writes A, then the 20 MB B, into the notes folder. At the start, the newest note
becomes current. Usually both files have the same time, and A comes first, so the test takes 2 s
alone (three runs). Under load, B's write can end on a later time step, and then B is current
before the test opens A. The cause is in the test from 91d75606, not in part A. Change: make B older
than A (`File::set_modified`), or open A before the `Resize`.

Fix review (74923b94): accepted. Changes in the tests:

- The acceptance test opens `big/b.md`, outside the notes folder, so the start does not load it,
  and the hang above cannot happen. The command must have `text: None` (the command reads the
  file). The 1 KB run applies the answer and checks that B is current.
- `an_open_wraps_each_block_once` and `an_open_at_a_line_renders_no_rows_on_the_loop` run the real
  runtime path.
- The `Files` tests cover a stale ticket (also for the same file again), the open of the shown
  document, a missing file, and the time of the file.
- `document-edits.md:66` names the integration test.

The answer of the 20 MB run is not applied, on purpose: a debug build wraps 20 MB too slowly for
a test. That run therefore checks only "one command" (DOC-9), which is what the requirement asks.

## Fix review

| Finding | Fix      | Critic                                                 | Verdict          | Note |
| ------- | -------- | ------------------------------------------------------ | ---------------- | ---- |
| D13-1   | fe80199b | a critic with a new context that did not write the fix | accepted         | Write mode starts on the new file when its open answers; the scope change of `send_to_spec` has no test. |
| D13-2   | fe80199b | a critic with a new context that did not write the fix | accepted         | `drop_open` at each other writer of `current`. The first-load, `deleted` and `moved` changes have no test. `moved` drops the open and does not follow the new name. |
| D13-3   | fe80199b | a critic with a new context that did not write the fix | accepted         | `follow_session` follows the file that opens; the `open_session_doc` branch has no test. |
| D13-4   | fe80199b | a critic with a new context that did not write the fix | rejected in part | The place stays when the open is dropped or when the current document opens again (two probes: row 80). Clear `place` in `drop_open` and in the current-document branch of `open`. |
| D13-5   | fe80199b | a critic with a new context that did not write the fix | accepted         | A new load ticket for an unknown file. |
| D13-6   | fe80199b | a critic with a new context that did not write the fix | accepted         | `unknown` comes before `has_text`. |
| D13-10  | fe80199b | a critic with a new context that did not write the fix | accepted (second open only) | The copies come in part B. |
| D13-7   | 74923b94 | a critic with a new context that did not write the fix | accepted         | `Wrap::Code`; the runtime takes the gutter from the lines of the text. The test fails with the gutter of one line. |
| D13-8   | 74923b94 | a critic with a new context that did not write the fix | accepted         | `fit::fit` before `after_open`. The test fails without it: one `read-rows` and one `read-geometry` made. |
| D13-9   | 74923b94 | a critic with a new context that did not write the fix | accepted         | `notes::load` in the runtime and `keep_note`. The runtime half has no test; the next load brings the time anyway. |
| D13-10  | 74923b94 | a critic with a new context that did not write the fix | accepted (copies) | One copy is left, needed to send the library text. |
| D13-11  | 74923b94 | a critic with a new context that did not write the fix | accepted         | Runtime-path tests, ticket tests, the acceptance test reads a file outside the notes (the hang is gone), the spec reference is updated. |
| D13-4   | e520528e | a critic with a new context that did not write the fix | accepted         | `drop_open` clears `place`; both probes pass; the test fails for each mutant. |
| D13-1   | e520528e | a critic with a new context that did not write the fix | accepted         | The scope revert is right: with `doc` set, `prompt_text` does not read `scope`. |
| D13-2   | e520528e | a critic with a new context that did not write the fix | accepted         | The first-load, `deleted` and `moved` drops now have a test. The rename drop needs no change. |
| D13-3   | e520528e | a critic with a new context that did not write the fix | accepted         | The `open_session_doc` branch now has a test. |

## Checks run

- `cargo clippy --all-targets -- -D warnings` on a copy of 91d75606: no warning.
- `cargo nextest run --no-fail-fast` on a copy of 91d75606: 1678 passed, 3 skipped.
- `src/core/app/files_state.rs` has 299 lines, `files.rs` 296, `perform.rs` 298: within the limit.
  No new function is longer than 70 lines. The new tests name DOC-9 and DOC-12.
- Probes in the copy, each failing on 91d75606: `probe_reload_in_flight_drops_the_opened_file`
  (D13-5), `probe_file_in_notes_subfolder_is_lost_at_reload` (D13-6),
  `probe_step_while_opening_is_overridden` (D13-2), `probe_modified_is_the_time_of_the_answer`
  (D13-9), `probe_code_width` (D13-7, fails at width 70, passes at 200), `probe_stale_place`
  (D13-4), `probe_write_mode_while_opening` (D13-2), `probe_session_switch_while_opening` (D13-3;
  `follow_session` made `pub` in the copy for the probe), `probe_new_file_writes_the_new_file`
  (D13-1), `probe_place_line_renders_the_document` (D13-8).
- Probes that pass, so no finding: `probe_trailing_lines` (a library note with blank lines at its
  end: no block wrapped again), `probe_outside_markdown` (a markdown file outside the library, with
  front matter, at width 70: no block wrapped again).
- Fix review of part A, in a copy of fe80199b: `cargo clippy --all-targets -- -D warnings`: no
  warning. `cargo nextest run` without `a_document_of_each_size_opens_through_one_command`: 1685
  passed, 4 skipped. That test alone: passes in 2 s, three runs. In one full run it hung (see
  D13-11). `files_opening.rs` has 79 lines, and the changed files stay under 300.
- Mutants of the fix, each against its test: the drop in `show_note`, the `reload` of `opened`,
  the `extra` push, the clear of `place`, the second-open check, the `DropOpen` of `start_write`,
  the `WriteWhenOpen` of `file_made`, and `chosen` in `follow_session`. Each was killed by its new
  test. These mutants survived: the first-load condition, the drops in `deleted` and `moved`, and
  the scope of `send_to_spec`.
- Probes of the fix: `probe_stale_place_other` passes; `probe_stale_place_current` and
  `probe_stale_place_after_drop` fail (D13-4).
- Fix review of part B and the second fix of D13-4, in a copy of e520528e: `cargo clippy
  --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`: 1695 passed, 3
  skipped, and the acceptance test did not hang. `cmd.rs` has 259 lines, `perform.rs` 289,
  `perform_files.rs` 77, `files_opening.rs` 82.
- Mutants of e520528e against the new tests, each killed:
  - the gutter of one line in `Wrap::width`;
  - no `fit::fit` in `document_opened`;
  - `Kept::new(true)` for code;
  - `drop_open` keeps `place`;
  - the current-document branch of `open` without `drop_open`;
  - the first-load condition, and the drops in `deleted` and in `moved`;
  - the `opening` condition of `open_session_doc`.

  One mutant survived: the time of now for the note in `perform_files::open_document` (D13-9, low).
- `probe_stale_place_current` and `probe_stale_place_after_drop` pass on e520528e.
