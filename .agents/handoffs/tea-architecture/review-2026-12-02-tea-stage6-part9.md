---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, 6290eb0 and the fixes of db5965be and e039a22f (plan step 6.1 (d) part d3: the messages of the reader carry no rows; `read::update` takes the rows of the document in the model)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 9, the read cursor in the rows of the model (6290eb0)

The review covers 6290eb0. `MoveRows`, `MoveCol`, `MoveWord` and `SoftStop` carry no rows, and
`read::update` takes the rows of `writer.document()`, which `fit::fit_document` makes at the end of
each update (DOC-2). Before, the root sent `fit::shown(app)`, the rows for the screen as it is at
the move. The commit removed a guard that made the model rows before each move. Its argument was
that the model is fresh at the start of each update. That argument fails on one path: a key that
ends the peek of `m` or `u` changes the shown document before the move in the same update. The move
then goes through the rows of the peeked version, not through the rows of the version that the
screen shows after the update (D9-1). With no open document, the reader moves in the rows of the
last document (D9-2). Two module comments still describe the old flow (D9-3).

## Scope

Reviewed: `git show 6290eb0` (`src/core/app/read.rs`, `src/core/editor/read.rs`,
`src/core/editor/read_tests.rs`). Each path to the four messages was checked: `key_read`, which
is the only sender, through `input::key_in` and `key_comes`. The review also checked
`step::step`, with the fit before a key after `unfit` and the fit at the end, `held::play_held`,
which runs each held key as a full step, and the `fit` and `read_geometry` of the model and of
the view cache. These paths were checked too: peek `m`/`u`, `step_note`, the mouse wheel (`Wheel`
carries no rows), the task click and the other users of `fit::shown` (not changed), the float
(`key_pane` is `Write`), write mode, Hold and the full terminal (no note pane, but the keys go to
`key_hold`, `key_cli` or `key_pane_terminal`), the first fit, and a code file.

Not reviewed: the progress note in the handoff folder beyond its claim about the guard.

Paths without a finding: every update other than a Key, a Paste or a Pointer fits at its end, and a
Key, a Paste or a Pointer after an Agent message with `unfit` fits first, so the model is fresh at
the start of a key. `SoftStop` acts only for the move actions (`Dir::of`), and those change neither
the text nor the layout before it. Before the first `Resize` (`app.sized` false), the model has no
rows, so a move does nothing. In the parent, a move used the rows of the default 80x24 screen.
Both the TUI (`src/tui/mod.rs:80`) and `Driver::draw_at` send `Resize` before the input, so the
program never reaches this state.

## Findings

| ID   | Severity | Location                                                       | Finding                                                                                                                                                                                                                | Requirement | Outcome |
| ---- | -------- | -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- | ------- |
| D9-1 | medium   | `src/core/app/input.rs:163`, `src/core/editor/read.rs:56`      | A move key that ends the peek of `m` or `u` moves through the rows of the peeked version, which are still in the model, but the screen shows the version of the session after the update. Down at the end of a short main version does nothing. | DOC-2       | fixed   |
| D9-2 | low      | `src/core/app/fit.rs:100`, `src/core/editor/read.rs:56`        | With no open document, `fit_document` keeps the model document of the last one, and the read keys move the cursor through those rows that are not on the screen. The parent used no rows and kept the cursor at (0, 0). | DOC-2       | fixed   |
| D9-3 | low      | `src/core/editor/read.rs:3`, `src/core/editor/read_tests.rs:13`, `src/core/editor/reader.rs:2` | The comments still say that the parent gives the rows of the view as the draw has them, and that the cursor moves in the rows of the view or of the last frame. The rows now come from the model of the document.   | -           | fixed   |
| D9-4 | low      | `src/core/app/fit.rs:100`                                      | The fix of D9-2 drops the document while a peek waits for its version, because `info::note` is `None` then. In the main checkout the peeked version has the same path, so it renders all its blocks again instead of only the changed ones. | DOC-7       | fixed   |

### D9-1: a move that ends a peek uses the rows of the peeked version

`key_comes` calls `version::peek_key`, and any key other than `m` or `u` ends the peek
(`peek_end`) before `key_read` runs. Then `info::note` is the version of the session again, but
`writer.document()` still has the rows of the peeked version from the fit at the end of the last
update. `MoveRows`, `MoveCol` and `SoftStop` clamp against those rows. At the end of the update,
`fit_document` makes the rows of the session version, and `keep_text_place` takes the moved
cursor, whose place the move forgot, at its row and column in the new rows.

Evidence: a probe in a copy (`tests/probe_d3.rs`, deleted after the review). Main has
`# a\n\nshort\n`, and worktree 1 has 40 paragraphs. The cursor is at (10, 0) and the screen is
120x30. `m` puts the cursor at (3, 0) in the main rows, and Down comes with `m` still held:

| Commit           | Cursor after Down | Cursor after the next draw |
| ---------------- | ----------------- | -------------------------- |
| 6290eb0^         | (4, 0)            | (4, 0)                     |
| 6290eb0          | (3, 0)            | (3, 0)                     |

The key is lost: the user sees the session version, and Down does not move the cursor. A move by a
column clamps against the length of a row of the other version in the same way.

Suggested fix: when `key_comes` ends a peek, fit the model before the key acts. The fix keeps
`let peeking = app.docs.files.peek.on.is_some();` from before `peek_key` and calls
`fit::fit(app, cmds)` when `peeking && app.docs.files.peek.on.is_none()`. A narrower option is a
`fit` function that makes only the document of the note pane. In the probe, this change gives
(4, 0) again. Add a test that names DOC-2 and FILES-45: hold `m` on a short main version, press
`j`, and expect the cursor on the next row of the session version. The progress note should also
drop its claim that no path needs the guard.

### D9-2: with no open document, the reader moves in the rows of the last one

`fit_document` returns early when `info::note` is `None` and leaves `writer.document()` as it was.
`read::update` does not check that the document of the model is the one on the screen. Probe: open
a document with 40 paragraphs, then switch to a session where the screen says "No notes yet". Then
15 × Down moves the cursor to (15, 0) in 6290eb0 and keeps it at (0, 0) in 6290eb0^. No probe
showed the wrong cursor on the screen: the next open puts the cursor at its place. The state is
not in the rows that the screen shows, so a later path that keeps the cursor would show it.

Suggested fix: when no note shows, either drop the document of the model in `fit_document` with a
message to the editor, or give `read::update` no rows when the path of the document is not the
path of the note on the screen.

### D9-3: comments of the old flow

`src/core/editor/read.rs:3` says "The parent gives the rows of the view as the draw has them". The
test comment at `src/core/editor/read_tests.rs:13` says "in the rows of the view". The module
comment of `src/core/editor/reader.rs:2` says "the rendered rows of the last frame". The rows now
come from the model of the document (DOC-2).

Suggested fix: say that `update` takes the rows of the document in the model (DOC-2), in the
module comment, in the test comment, and in the reader comment.

### D9-4: a peek renders its whole version again

This finding comes from the critic review of the fix of D9-2 (db5965be). `Files::note` returns
the version of the peek while `m` or `u` is held, and that version is `None` until the read of the
runtime answers it. The fit at the end of the `m` update then sends `editor::Msg::NoDocument`, and
the writer drops its document. `Document::update` keeps the blocks of the document before only
when the path is the same. In the main checkout the peeked version of `main` has the path of the
open document. Before the fix, the peeked version reused every block that did not change. Now it
renders every block again. In a worktree the paths differ, so the fix changes nothing there.

Evidence: a probe in a copy of db5965be (`probe_d9_peek_renders` in `tests/branch.rs`, with an
`eprintln` of the blocks that each `Document::update` renders, deleted after the review). The file
in the main checkout has 40 paragraphs and one more paragraph than `main`. The blocks rendered
when the peeked version comes:

| Code                                                                 | Blocks rendered |
| -------------------------------------------------------------------- | --------------- |
| db5965be                                                             | 41              |
| db5965be without the `NoDocument` send (the parent)                  | 0               |
| db5965be with the guard `&& app.docs.files.peek().on.is_none()`      | 0               |

No read key moves in the rows while a peek is on: each key other than `m` or `u` ends the peek
first, and `peek_key_fit` makes the rows of the session version (D9-1). So the read keys never use
the rows that the guard keeps.

Suggested fix: send `NoDocument` only while no peek is on:
`if app.docs.writer.document().is_some() && app.docs.files.peek().on.is_none()`. In the copy, with
this guard, the 11 tests of `tests/branch.rs` pass, among them the tests of D9-1 and D9-2. Add a
test that names DOC-7 and FILES-45: hold `m` in the main checkout on a version of `main` with the
same blocks, and expect no block to render again. `Document::renders` counts them; the test can
live beside `fit.rs` because `Writer::document` is `pub(crate)`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D9-1 | db5965be: `version::peek_key_fit` remembers whether a peek was on, runs `peek_key`, and calls `fit::fit` when the key ended the peek; `key_comes` calls it. Test `a_move_key_that_ends_a_peek_moves_in_the_session_text` (`tests/branch.rs`, FILES-45, DOC-2). | a critic with a new context that did not write the fix | accepted | Mutation: without the `fit::fit` call the new test fails with `left: 3, right: 4`, which is the row of the probe of the review; no other test fails. The extra `fit` is the function that ends each update, and `step` already runs it twice after an `unfit` Agent message. Between the end of the last update and this key, only the peek changed, so the overlays, the side panels, the focus, the float and the key buttons follow what they already have. The terminal resizes and `drop_old_review` send the same messages that each fit sends. `keep_text_place` takes the cursor from the peeked rows to the session rows before the move. No other path changes the shown document in an update before a move: `peek_tick` runs on a Tick, each held key is a full step, and a session switch or a file open is its own key. |
| D9-2 | db5965be: `fit_document` sends `editor::Msg::NoDocument` when no note shows and the model has a document; `Writer::drop_document` drops it. Test `no_rows_while_the_document_has_no_version` (`tests/branch.rs`, DOC-2, FILES-48). | a critic with a new context that did not write the fix | accepted, with D9-4 | Mutation: without the send, the new test fails with `left: 15, right: 0`; no other test fails. Probe: an `eprintln` in `drop_document` shows one drop in each test that needs one. Each drop had a document, and the 15 Down keys of the new test cause no drop, so `NoDocument` is not sent in each update. The hidden-pane case holds: `fit_document` runs only when the note pane has an area, so a hidden pane keeps its document and takes no read keys. The DOC-2 acceptance test `layout::update_moves_the_cursor_by_screen_rows` passes. The drop while a peek waits for its version breaks DOC-7 in the main checkout: see D9-4. |
| D9-3 | db5965be: the comments of `src/core/editor/read.rs`, `src/core/editor/read_tests.rs` and `src/core/editor/reader.rs` name the rows of the document in the model (DOC-2). | a critic with a new context that did not write the fix | accepted | A search for "as the draw has them", "rows of the view", "last frame" and "rendered rows" in `src/core/editor` and `src/core/app` finds no other comment of the reader. The comments of the float, the mouse and the transcript mean their own frame and are correct. `reader.rs:8` ("a position in the rendered rows") is correct for the rows of the model. A comment change has no mutation. |
| D9-4 | e039a22f: `fit_document` sends `NoDocument` only when `files.peek().on` is `None`; `Writer::renders` gives the blocks that the document of the model rendered. Test `a_peek_at_the_same_text_renders_no_block_again` (`tests/branch.rs`, DOC-7, FILES-45). | a critic with a new context that did not write the fix | accepted | Mutation: without the guard the new test fails with `left: 0, right: 41`; no other test of `tests/branch.rs` fails. Probe (`probe_d94_peek_renders`, deleted): `a.md` in the main checkout has 10 paragraphs and one more than `main`, and `m` shows the version of `main`: the blocks rendered when it comes are 0 with the guard and 11 without it. The test sends `m` with `Driver::commands_of`, so the version does not come; it checks that the model keeps its blocks while the peek waits, which is the cause, and the probe checks the effect. D9-2 holds: `no_rows_while_the_document_has_no_version` passes, because no peek is on there. A peek that never gets its version (`m` on a file that `main` does not have, probe `probe_d94_peek_error`, deleted) keeps the rows of the session version while the screen shows no text; the file changed on disk during the peek, and Down ended the peek and moved in the rows of the new text: row 3, the same as the control without the peek. Only the read keys move in the rows, and each one ends the peek and refits first (D9-1); `Wheel` uses no rows; a Tick that ends the peek fits at its end. `Writer::renders` is a read-only counter like `ui::memo::asked` and `Document::renders`, which are public for the same kind of test: acceptable. |

## Checks run

Fix review of e039a22f:

- In a copy of e039a22f: `cargo clippy --all-targets -- -D warnings` passes. `cargo nextest run
  --no-fail-fast` ran 1646 tests: 1645 passed, and 1 failed,
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which is expected in a copy. `cargo test
  --doc` passes.
- The mutation and the probes are described in the fix review of D9-4, each with a run of
  `tests/branch.rs` in the copy.
- AGENTS.md: the version goes up (0.139.227). `.githooks/commit-msg` accepts the message. The
  commit has no AI attribution. `fit.rs` has 245 lines and `writer.rs` 261.

Fix review of db5965be:

- In a copy of db5965be: `cargo clippy --all-targets -- -D warnings` passes. `cargo nextest run
  --no-fail-fast` ran 1645 tests: 1644 passed, and 1 failed,
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which is expected in a copy.
- The mutations, the probes and the trial of the D9-4 guard are described above, each with a run
  of the tests in the copy.
- AGENTS.md: the version goes up (0.139.226). `.githooks/commit-msg` accepts the message. The
  commit has no AI attribution. `fit.rs` has 244 lines, `version.rs` 227, `editor.rs` 260 and
  `writer.rs` 255. The progress note corrects its claim about the guard.

Review of 6290eb0:

- In a copy of 6290eb0: `cargo clippy --all-targets -- -D warnings` passes. `cargo nextest run
  --no-fail-fast` ran 1643 tests: 1642 passed, and 1 failed,
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which needs a git checkout and is
  expected to fail in a copy. `cargo test --doc` passes.
- Mutations of `read::update`, each one an empty row slice for one message, and the full suite:
  - `SoftStop` fails `table_selection::the_keys_stop_at_the_edge_of_a_cell_and_two_quick_presses_go_on`.
  - `MoveCol` fails `read::tests::the_read_view_moves_by_its_messages` and the table test.
  - `MoveWord` fails `read::tests::the_read_view_moves_by_its_messages` and
    `ui_flows::alt_shift_selects_words_in_read_mode_and_the_chat`.
  - `MoveRows` fails 7 tests, among them `layout::update_moves_the_cursor_by_screen_rows` (DOC-2).
  - Each mutation is caught.
- The DOC-2 acceptance test `update_moves_the_cursor_by_screen_rows` still tests what its comment
  says. It sees no difference from the parent, because the model was fresh in both. The unit test
  now puts a document into the model. The test text gained an empty line, so the render keeps two
  paragraphs, and the expected values are unchanged.
- Probes of D9-1 and D9-2 in copies of 6290eb0 and 6290eb0^, as described above. Peek then Right
  gave (3, 1) in both commits. A missing document of a session that comes back gave (0, 0) in
  both commits. With the suggested fix of D9-1 applied in the copy, the peek probe gives (4, 0).
- AGENTS.md: the version goes up (0.139.225), the commit message has a valid header and a
  Motivation, Modifications and Result body, the files stay under the size limits, and the commit
  has no AI attribution.
