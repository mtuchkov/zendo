---
status: completed
date: "2026-12-01"
scope: "commit f0d339c on tea-architecture: plan step 6.1(d) part d2a, the left place of a document as a place in its text; fix commit 9a2606a"
reviewer: "code critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: f0d339c, the left place of a document as a place in its text

The review covers f0d339c: `LastDoc.text` (the place of the read cursor in the text, from
`view().at()`), `Place::At { text }`, and the `Remember` with key 0 in `place_when_open`, against
DOC-4, FILES-50, FILES-54 and FILES-55. No stale text place and no text place of another document
can be saved; the change has one crash on a state value that is not valid, one gap of FILES-54 at
another width, a test gap, and one stale comment.

## Scope

Reviewed: `src/setup/state.rs`, `src/core/app/version.rs` (`track_session_doc`,
`open_session_doc`), `src/core/app/files.rs` (`place_when_open`), `src/core/app/files_state.rs`,
`tests/document_text.rs` (`the_left_place_is_a_place_in_the_text`), and the code that they depend
on: `fit::keep_text_place`, `read::update`, `reader_place.rs`, `cursor_map::source_to_shown`,
`step::step` (the order of `wake::after` and `fit`), `find::track_recent`, `cli::quit_now`,
`chat::switch_session`, `files_state::note` (peek).

Checked and found correct:

- Order in a step: `wake::after` (`settle` → `track_recent`) runs before `fit`. After a key that
  moves the cursor, `read::update` forgets the place in the same update, so `track_session_doc`
  saves the new rows with `text: None`, never with the old text place; the next step saves both
  from the same fit. `key_comes` and `quit_now` call `track_recent` after the fit of the step
  before, so the quit saves a consistent pair. All cursor changes go through `read::update`
  (no other `view_mut()` writes but the clamp of `fit`, which D6-9 covers).
- Another document: `at.doc == p` compares full paths (worktree included) with the path that
  `LastDoc.path` names; `open_file` sends `ToTop`, which forgets the place.
- Before the size is known (FILES-55): `keep_text_place` runs only when `app.sized`; the key-0
  place stays and is saved again unchanged. `no_scroll_is_corrected_before_the_size_is_known`
  passes. A hidden note pane keeps the key-0 place the same way.
- Write mode: `open_session_doc` places only in read mode; `track_session_doc` keeps the read
  values in write mode; `finish_write` places with `Place`, which forgets.
- State format: JSON; `#[serde(default, skip_serializing_if = "Option::is_none")]` reads old
  states as `None` (rows place as before); `LastDoc` has no `deny_unknown_fields`, so an older
  zendo reads a new state.
- Key 0: `memo::stamp` is a 64-bit hash; a real key of 0 has a chance of 2^-64, and then the rows
  place stays. No change needed.
- A shorter text between the runs: `source_to_shown` gives the last row for a line past the end
  (probe: (6, 5) on a file cut to one line puts the cursor on `ab`). A changed text puts the
  cursor on the same line number: D6-2, already tracked for (d2).
- AGENTS.md: version bump, commit message (`.githooks/commit-msg`), test names DOC-4 and
  FILES-54, test folder removed at setup by `repo`, sizes and clippy.

Not reviewed: the peek in a worktree session (`files_state::note` gives the peek note with the
main checkout path, so the text place of the session document is not kept over a peek); it is
older code of part d1, not changed here.

## Findings

| ID   | Severity | Location                            | Finding                                                                                                                                                | Requirement | Outcome |
| ---- | -------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------- | ------- |
| D7-1 | low      | `src/core/app/cursor_map.rs:50`     | A text place of the state with a char past the line overflows `src_starts[line - first] + col`: a debug build panics, a release build wraps.            | FAIL-1      | fixed   |
| D7-2 | low      | `src/core/app/files.rs:44`          | At another width the first row on the screen is the old row number, not the old text, and the cursor goes to the margin of the view.                   | FILES-54    | fixed   |
| D7-3 | low      | `src/core/app/version.rs:120`       | No test covers the filters `!at.in_head.0` and `at.doc == p`: each mutation passes the whole suite; without the head filter a cursor on the title goes into the body. | DOC-4       | fixed   |
| D7-4 | low      | `src/setup/state.rs:106`            | The doc comment of `LastDoc` says that it keeps the place "in rendered rows"; it keeps a text place too.                                                | -           | fixed   |

### D7-1: a text place past the line crashes the start

Evidence: probe in a copy: a note `# A\n\naaa\nbbb\n` (two source lines in one paragraph), the
state edited to `"text": [3, 18446744073709551615]`; the next start panics at
`src/core/app/cursor_map.rs:50:13` (`attempt to add with overflow`). The release profile has no
`overflow-checks`, so it wraps there and puts the cursor on the line before. Before f0d339c no
value of the state reached this code: `set_place` takes any value, and `Reader::fit` clamps it.

Suggested fix: in `source_to_shown`, clamp `col` to the char count of the source line (or use
`saturating_add`), so that any `(line, char)` maps to a row; a unit test in
`cursor_map_tests.rs` with `usize::MAX`.

### D7-2: the scroll is a row of the old width

Evidence: probe: 60 paragraphs of 90 chars, height 20, at 120 columns scroll 57, cursor row 63
on `para 20` (screen row 6). Next start at 34 columns: the cursor is on `para 20` (row 103), but
the scroll is 91 (`follow` from the old scroll 57), so the cursor is on screen row 12, at the
bottom margin, and the first row shows other text. FILES-54 asks for "the first row on the
screen and the cursor where the user left them".

Suggested fix: keep the screen row of the cursor over the put back of a `Place::At` (for example
`SetPlace` sets `keep_y = row - scroll`, which `follow` takes after the `PutBack`), or save the
first row of the view as a text place too.

### D7-3: the filters of `track_session_doc` have no test

Evidence: mutations, each in turn, with `cargo nextest run`: `filter(|at| at.doc == p)` (no head
filter) and `filter(|at| !at.in_head.0)` (no document filter) pass all 1632 tests. Probe of the
first: the cursor on row 1 col 3 of a long title at 100 columns (`in_head` true, text place
(0, 0)); next start at 40 columns: with the filter the cursor stays on head row 1; without it,
it goes to row 6 col 0, the first row of the body (`w0`). The mutations of `Remember` in
`place_when_open` and of `text` in `track_session_doc` fail the new test.

Suggested fix: a test with the cursor on a head row over a restart of another width (the cursor
stays in the head), and one where the place of the view is of another document when the state
is saved (for example while a peek of a worktree session shows).

### D7-4: stale comment

Suggested fix: "where the user left it in read mode: in rendered rows, and as a place in the
text (DOC-4)". The comment at `src/core/app/files.rs:46` ("No rows have a key 0") can say that
the key is a hash, so a key of 0 is a collision that only keeps the rows place.

## Fix review

Fix commit 9a2606a, reviewed by a critic with a new context that did not write the fix.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D7-1 | `source_to_shown` takes `col.min(src[line].chars().count())`; unit test `a_char_past_the_line_gives_its_end` (FAIL-1, DOC-4). | code critic, new context | accepted | Probe again: the state `text` (3, usize::MAX) gives the cursor (3, 6), the last char of `aaa bbb`; (2, usize::MAX) gives (3, 3), the end of `aaa`; (usize::MAX, usize::MAX) gives (3, 0); no panic. Mutation `+ col` without the clamp: the unit test and the probe fail with the overflow, all else passes. Outside this fix and older than f0d339c (753578d and before): a broken rows place of the state still overflows in a debug build, at `src/core/app/cursor_map.rs:36` (`shown_to_source`, a `col` of usize::MAX on the second row of a paragraph, with no `text`) and at `src/core/editor/reader.rs:250` (`follow`, a `scroll` of usize::MAX). A release build wraps there and does not panic. Reported to the caller as a new point; not a defect of this fix. |
| D7-2 | `Reader::put_back` sets `scroll = cursor.row - (row - scroll)` before it moves the cursor; `scroll` is `pub(super)` for it (FILES-54). | code critic, new context | accepted | Restart: the new test checks the word and its screen row from 120 to 34 columns. Resize while reading (not only a restart): 60 paragraphs, height 20, the cursor on `para20` at screen row 8; widths 34, 60, 200, 120 keep it on `para20` at screen row 8. With the two lines removed the row drifts to 12, then 3, the margin. Near the end: the cursor on the last rows, 34 to 200 columns: the scroll is the clamp `total - h` of `follow` (166 of 182 rows), the cursor stays on `para59` and on the screen (row 13 or 14); no underflow. Head: the cursor on row 1 of a long title, widths 40, 200, 100: the head keeps its rows (`in_head.0`), so the scroll stays 0 and the cursor stays on row 1. A broken state with `row < scroll` gives a screen row of 0 (`saturating_sub`). A `keep_y` of a mode change still wins in `follow`, with the same intent. Mutation (no scroll in `put_back`): only `the_left_place_keeps_the_screen_row_the_head_and_its_document` fails. |
| D7-3 | Test `the_left_place_keeps_the_screen_row_the_head_and_its_document` (`tests/document_text.rs`): the screen row and the word across widths, the cursor on the title, a document opened in the step of the quit. | code critic, new context | accepted | Mutation `filter(|at| at.doc == p)` (no head filter): the new test fails, all else passes. Mutation `filter(|at| !at.in_head.0)` (no document filter): the whole suite passes; the third part of the test does not reach the filter, because `open_file` sends `ToTop`, which forgets the place. Probe of the document filter in a real git repository (`two_worktrees`): session 1, `.worktrees/1/a.md` with `w0`..`w59`, the main checkout `a.md` with a long first paragraph; the cursor on `w30`, `u` held, the quit with `Driver::quit`, a start of the same width. With the filter the state has no `text` and the cursor is on `w30`; without it the state has `text` (56, 0), a line of the main checkout, and the cursor is on `w27`. With the quit key in place of `Driver::quit`, the key ends the peek and the step fits before `quit_now`, so the state is right with or without the filter. The filter thus matters only for a quit that comes with no key while a peek shows (`Out::Quit` of the upgrade in `src/core/app/upgrade.rs`), or for a state that is saved during a peek and not saved again. Accepted without a test for that path: the path is narrow and the filter is one condition; the probe above is the test if the author wants one (about 30 lines in `tests/worktree.rs`). Session 0 has no such filter (the peek note has the path of the document), but its round trip is consistent: the peek puts the cursor on the same line number and the state gets that line, so the next start shows `w30`. |
| D7-4 | The doc comment of `LastDoc` names the rows and the place in the text (DOC-4); the comment of the key 0 says that the key is a hash, almost never 0. | code critic, new context | accepted | Both comments match the code: `read_key` gives `memo::stamp((text, path, body, width))`. |

## Checks run

In a copy of HEAD (f0d339c) at `/data0/tmp/critic-s0-d2a`:

- `cargo clippy --all-targets -- -D warnings`: passes.
- `cargo nextest run`: 1631 of 1632 pass; `this_checkout_is_the_zendo_repo` fails only because
  the copy is not the repository.
- `cargo test --doc`: passes.
- `.githooks/commit-msg` on the message of f0d339c: passes.
- Mutations: no `Remember` in `place_when_open` and `text` always `None` in
  `track_session_doc` fail `the_left_place_is_a_place_in_the_text`; no head filter and no
  document filter pass the suite (D7-3).
- Probes in `tests/document_text.rs` of the copy: cursor in the head, a shorter text, the scroll
  at another width, a text place past the line (D7-1, D7-2, D7-3).

Checks of the fix, in a copy of HEAD (9a2606a) at `/data0/tmp/critic-s0-d7`:

- `cargo clippy --all-targets -- -D warnings`: passes.
- `cargo nextest run`: 1633 of 1634 pass; `this_checkout_is_the_zendo_repo` fails only because
  the copy is not the repository.
- `cargo test --doc`: passes.
- `.githooks/commit-msg` on the message of 9a2606a: passes. The version goes from 0.139.213 to
  0.139.214.
- Mutations, each with the whole suite: no clamp in `source_to_shown`, no scroll in `put_back`,
  no head filter, no document filter (D7-1 to D7-3).
- Probes in the copy: state edits of `text` and of the rows place, a resize while reading, the
  scroll near the end, the head, and a peek in a worktree session and in session 0 with a quit.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
