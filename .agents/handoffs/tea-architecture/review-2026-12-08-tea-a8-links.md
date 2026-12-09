---
status: "completed"
date: "2026-12-08"
scope: "plan item A8, links in the chat transcript: commits 7b6acf6b and 63ab7935 on tea-architecture"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: A8, links in the chat transcript

The review covers plan item A8: the user reported that a ctrl-click on a link in the chat
transcript opened nothing, and later that a plain click and a ctrl click both start a mouse
selection in the terminal of the user. The link code is correct in every case that the review
tried. The findings are a plain press that still shows `MOUSE SELECTION`, a wheel behavior with no
requirement, a wheel during a drag, and weak negative checks in the test in a pseudo terminal.

## Scope

Reviewed: 7b6acf6b (markdown links and wrapped addresses open through `Shown::source_at`) and
63ab7935 (`ViewMsg::Wheel`, `link_open::link_click`, the status bar label, `tests/links_terminal.rs`).
Read against `docs/zendo/panes/links.md` (LINK-1 to LINK-13), PANES-14, PANES-45, PANES-46,
PANES-50 to PANES-52.

Not reviewed: the behavior in the terminal of the user (cosmic-term). The review has no access to
it; see A8R-5.

## Findings

| ID    | Severity | Location                          | Finding | Requirement | Outcome |
| ----- | -------- | --------------------------------- | ------- | ----------- | ------- |
| A8R-1 | medium   | `src/core/ui/status.rs:117`       | A plain press that does not move still shows `MOUSE SELECTION`, and the new test pins it; the user reported this for the plain click too. | PANES-45, LINK-9 | fixed (79e4eba7; fix review accepted) |
| A8R-2 | low      | `src/core/app/chat_view_msg.rs:110` | The wheel now moves the cursor of the transcript and grows a keyboard selection; no requirement states this. | PANES-14 | fixed (dc3c99f2; fix review accepted) |
| A8R-3 | low      | `src/core/app/mouse.rs:269`       | A wheel during a drag in the transcript ends the mouse selection, but the transcript selection now grows with the wheel, and the release copies nothing. | PANES-50, PANES-52 | fixed (79e4eba7; fix review accepted) |
| A8R-4 | low      | `tests/links_terminal.rs:132`     | The negative checks wait a fixed 500 ms, and the last check uses `contains`: a late open from the plain click passes. | LINK-9 | fixed (98ea3b52; fix review accepted) |
| A8R-5 | low      | `tests/links_terminal.rs:99`      | The fix is shown only with the xterm SGR bytes (ctrl bit `16`); no check shows the bytes that the terminal of the user sends. | LINK-1 | skipped (the user tests the whole branch by hand before the merge, 2026-12-09) |
| A8R-10 | medium  | `src/core/ui/status.rs:118`, `src/core/app/pointer.rs` (`release`) | A selection of the transcript is empty in the cells of the screen when the pointer comes back to the cell of the press after the view scrolled: the label goes away, and the release copies nothing, while rows stay selected. | PANES-45, PANES-50 | fixed (79e4eba7; fix review accepted) |
| A8R-11 | low     | `src/core/app/transcript_mouse.rs:35` | A wheel turn after a drag of one char ends the mouse selection: the selection of the transcript grows with the cursor, and the release copies nothing. | PANES-50, PANES-52 | fixed (7b5f58c2; fix review accepted) |
| A8R-12 | low     | `src/core/app/selection.rs:60` (`end_selection`) | A drag that comes back to the char of the press leaves a selection of one char in the transcript after the release. | PANES-50 | fixed (79e4eba7; fix review accepted) |
| A8R-13 | low     | `tests/links_terminal.rs:131-147` | The LINK-9 check after the ctrl-click does not see an open from the plain click; only the last check does. The `no_selection` checks after the `TRANSCRIPT` wait cannot fail. | LINK-9 | fixed (79e4eba7; fix review accepted) |
| A8R-20 | low     | `src/core/app/link_open.rs` (`link_click`) | After the wheel scrolled the transcript during a drag of one char, a drag or a release with ctrl counts as a click by the cells: the label goes away, the link that scrolled under the cell of the press opens, and the selection that shows is dropped. | LINK-1, LINK-9, PANES-43, PANES-50 | fixed (7b5f58c2; fix review accepted) |
| A8R-21 | low     | `src/core/app/transcript_mouse.rs:29` (`wheel_drag`) | No test covers the `click` branch of `wheel_drag`: without it no test fails, and a plain press, a ctrl drag of one char, a wheel turn and the release open a link that the press was not on. | LINK-9, PANES-50 | fixed (7b5f58c2; fix review accepted) |
| A8R-30 | low     | `src/core/app/transcript_mouse.rs:35` (`wheel_drag`) | A wheel turn during a drag of one char that scrolls nothing (the transcript fits the view, or is at its top) still counts the press as moved: a release with ctrl copies the char and does not open the link under the press. | LINK-1, LINK-9 | fixed (63916da4; fix review accepted) |
| A8R-50 | low     | `src/core/app/chat_view_msg.rs:39` (`Wheel`), `src/core/app/transcript_mouse.rs:14` (`wheel_rows`) | The code that implements PANES-59 names only PANES-14 in its comments; the tests name PANES-59. | PANES-59 | fixed (eae170a4; fix review accepted) |
| A8R-51 | low     | `docs/zendo/panes/transcript-selection.md:3-4` | The front matter keeps `revision: "1"` and `date: "2026-11-19"` after the new requirement of 2026-12-09. | PANES-59 | fixed (eae170a4; fix review accepted) |

### A8R-1: a plain press shows a mouse selection

PANES-45 shows `MOUSE SELECTION` "while the user drags the mouse to select". 63ab7935 hides the
label only for a ctrl press that did not move (`link_click` in the condition of `status_keys`). A
plain press that did not move is no drag either, but the label shows from the press to the
release. A probe confirmed it: with the button down and no drag, the status bar shows
`MOUSE SELECTION ... release copy ... any key cancel` for a plain press, and the keys of the
transcript for a ctrl press. `tests/links_terminal.rs:129` asserts that a plain press shows the
label, so the test pins the behavior that the user reported ("both plain and ctrl click start a
mouse selection").

Suggested fix: show the label only after the pointer moved (`app.pointer.moved()`), for every
press, and change the check at `tests/links_terminal.rs:129` to expect no label for a click. If
the label on a plain press is wanted, ask the user, since the report names the plain click.

### A8R-2: the wheel moves the cursor with no requirement

`ViewMsg::Wheel` moves the cursor of the transcript by the rows of the wheel, and a keyboard
selection (`v`) grows with it. A probe showed the selection go from `((158, 2), (158, 2))` to
`((153, 0), (158, 2))` after three turns. Read mode does the same (`Reader::wheel`), so the
behavior is consistent. But PANES-14 only says that the wheel scrolls the pane; no requirement of
read mode or of the transcript says that the cursor or a selection moves with the wheel. AGENTS.md
asks for a requirement when a fix corrects behavior that no requirement covers.

Suggested fix: add a draft requirement for the review of the user to
`docs/zendo/panes/transcript-selection.md`, for example: "While the transcript has the keys, when
the user turns the mouse wheel over it, the system shall move the view and the cursor by the same
rows, and a selection shall grow with the cursor." Name it in the two new wheel tests.

### A8R-3: the wheel during a drag

`wheel` clears the pointer selection first (`PointerMsg::Clear`). Before 63ab7935 the transcript
kept its selection on a wheel during a drag. Now the wheel moves the cursor, so the highlighted
selection grows by the rows of the wheel, to rows that the pointer never reached. A probe: a drag
from row 158 to row 154, then one turn up: the selection is `((151, 0), (158, 2))`; the release
copies nothing (`clip None`), and the selection stays on the screen. The lost copy is older than
this change; the grown selection is new.

Suggested fix: while a drag in the transcript is under way, let the wheel scroll the view and keep
the pointer selection, and let the next drag event or the release set the end; or keep
`ViewMsg::Scroll` while `app.pointer.dragging()`. Add a test: a drag, a wheel, a release copies the
text under the pointer.

### A8R-4: negative checks after a fixed wait

`tests/links_terminal.rs:132-133` sleeps 500 ms and then asserts that `opened` is empty; line
135-136 sleeps 500 ms and asserts that no label shows after the ctrl press. Under load the
program can handle the event later, and both checks then pass with no proof. The final check at
line 138 uses `contains`, so a plain click that opens the address late is not seen. The ten runs
of the stress run passed (63 s), and hand mutants show that the checks fail on an idle machine.

Suggested fix: at the end, assert that `opened` holds the address exactly once (one line). Before
the negative check of the ctrl press, wait for a sign that the press arrived, for example the
cursor of the transcript on the link row, or move the label check after a positive wait.

### A8R-5: the terminal of the user is not checked

The progress notes say that the branch build did not reproduce the report, and that the user ran
the installed build of `main`, which lacks 7b6acf6b. The pseudo terminal test writes the ideal
xterm report with the ctrl bit. Whether the terminal of the user sends the ctrl bit in its mouse
reports, or keeps a ctrl click for itself, is not known.

Suggested fix: ask the user to try a ctrl click on a link in the transcript with the build of this
branch. If it still fails, log the raw mouse events of one click in a debug mode, so the bytes of
that terminal can go into a test.

### A8R-10: a scrolled drag back to the cell of the press

`Selection::is_empty` compares the anchor and the head in the cells of the region. A selection of
the transcript is of its rows (PANES-50): when the view scrolled during the drag, the cell of the
press shows another row. The label of 98ea3b52 and `Pointer::release` both use the test of the
cells. Probes, 50 rows, 140 by 30:

- A press on `row 48`, a drag to `row 46`, one wheel turn up, a drag back to the cell of the
  press: no `MOUSE SELECTION`, the transcript selection is `((93, 0), (96, 5))` (`"row 47\n\nrow
  48"`), the release copies nothing (`clip None`), and the selection stays after the release.
- The same with the edge scroll (PANES-52) in place of the wheel: a press on `row 45`, a drag to
  the top row, four ticks, a drag back to the cell of the press: no label, `"3\n\nrow 44\n\nrow 45"`
  is selected, the release copies nothing. Before 98ea3b52 the label showed in this case; the lost
  copy is older.

Suggested fix: for a selection of rows, take emptiness from the transcript (its anchor equals its
cursor), in the label and in the release: `Pointer::release` keeps a selection of rows, and
`end_selection` copies the text of the transcript when it has a selection. Add a test: a drag, a
wheel turn, a move back to the cell of the press; the label shows and the release copies the
selection that shows.

### A8R-11: a wheel turn after a drag of one char

`rows_drag` needs `app.pointer.moved()`: more than one char, or another row. The label of
98ea3b52 shows for a drag of one char. A probe: a press on `row 48`, a drag of one char (label on,
selection `((96, 1), (96, 2))`), one wheel turn up: the wheel clears the mouse selection and sends
`ViewMsg::Wheel`, the selection of the transcript grows with the cursor to `((93, 0), (96, 1))`,
the label goes away, the next drag changes nothing, the release copies nothing, and the selection
stays. This is the fault of A8R-3 for a short drag.

Suggested fix: in `wheel_drag`, count a drag in the transcript as `rows() && dragging()` with a
selection that is not empty (as the label does), and keep `moved()` for the edge scroll and the
link click only. Or, where the wheel ends a mouse selection in the transcript, also send
`ViewMsg::Unselect`. Add a test of the one-char drag and a wheel turn.

### A8R-12: a selection of one char after a drag back

A probe: a press on `row 48`, a drag to `row 46`, a drag back to the char of the press, the
release. The label goes away and nothing is copied, as A8R-1 asks. But the transcript keeps the
anchor: its selection is `((96, 5), (96, 5))` after the release; a plain click leaves none. One
char is marked, `y` copies that char in place of the message under the cursor, and `a` on a step
does not send the step (`steps::step_to_chat` checks `selecting()`). The fault is older than
98ea3b52.

Suggested fix: when the release drops an empty mouse selection of rows, send `ViewMsg::Unselect`
to the transcript. Add a check to `a_plain_drag_of_one_char_shows_the_mouse_selection` or a new
test: after a drag back and the release, the transcript has no selection.

### A8R-13: checks of the terminal test that cannot fail

With the hand mutant "every click is a ctrl click", the plain click opens the address first, so
the wait at line 142 passes at once and the check at line 143 sees one line; the test fails only at
line 147, after the file opens, where the message speaks of the file. The `no_selection` checks at
lines 133 and 139 come after a wait for `TRANSCRIPT`; `status_keys` shows either that badge or
`MOUSE SELECTION`, so a label fails the test by the timeout of the wait, not by the check.

Suggested fix: drop the check at line 143, or keep it and name LINK-9 in the message of the check at
line 147 ("the plain click and the file open nothing in the program of the system"). Say in a
comment that the `TRANSCRIPT` wait is the check of PANES-45, or drop `no_selection`.

### A8R-20: a ctrl release after the wheel opens a link that scrolled in

`link_click` counts a press as a click while `app.pointer.moved()` is false, and `moved` is in
the cells of the screen. 79e4eba7 lets the wheel keep a drag of one char (A8R-11), so rows can be
selected while `moved` is still false. A probe, 60 rows `go [link NN](https://example.com/NN)
now` with a blank row after each, 160 by 40:

- a plain press on `link 55`, a drag of one char, two wheel turns up: the label shows and
  `"k 53 now\n\ngo link 54 now\n\ngo lin"` is selected; the cell of the press now shows `go link 53
  now`;
- a drag in the same cell with ctrl: the label goes away;
- the release with ctrl: `https://example.com/53` goes to the program of the system, nothing is
  copied, and no selection stays.

The user pressed on `link 55`, not on `link 53`, and with ctrl during a drag expects whole lines
(PANES-43). Before 79e4eba7 the wheel ended such a drag, so the release opened nothing.

Suggested fix: count the scroll of a drag as a move: `wheel_drag` (and the edge scroll) sets
`moved` when it scrolls the view, or `link_click` for the transcript also needs `!selects(app)`.
Add a test: a press on one link, a drag of one char, a wheel turn, a release with ctrl; nothing
opens, and the release copies the selection that shows.

### A8R-21: the click branch of `wheel_drag` has no test

`wheel_drag` ends a press that `link_click` counts as a click (`click ||`). The hand mutant
without `click ||` passes all tests of `tests/links.rs` and `tests/transcript_selection.rs`. A
probe shows the case that the branch guards: a plain press on `link 55`, a drag of one char with
ctrl (`((110, 5), (110, 6))` selected, no label), two wheel turns up, the release with ctrl. With
the branch, nothing opens and nothing stays selected; without it, the wheel grows the selection to
`((106, 6), (110, 5))` and the release opens `https://example.com/53`. A ctrl press itself makes a
selection of whole lines whose ends are equal on one row, so `selects` alone ends that case.

Suggested fix: add the probe above as a test that names LINK-9 and PANES-50.

### A8R-30: a wheel turn that scrolls nothing ends a click

`wheel_drag` sends `PointerMsg::Shifted` before `ViewMsg::Scroll`, also when the view cannot
scroll: the text under the pointer does not move, but `moved` is set. A probe, one message `go
[link A](https://example.com/probe-short) now`, 160 by 40: a plain press on `link A`, a drag of
one char, one wheel turn up (the screen does not change), a release with ctrl. The release copies
`"nk"` ("copied 2 characters") and opens nothing. The same steps without the wheel open the
address, and so did 79e4eba7 with the wheel (hand mutant without `Shifted`). LINK-9 counts a move
of one char as a click; a wheel turn that moves nothing does not make it a drag.

Suggested fix: send `Shifted` only when the scroll moved the view: compare the top row of the
view before and after `ViewMsg::Scroll`. Add a test: a transcript that fits the view, a plain
press on a link, a drag of one char, a wheel turn, a release with ctrl; the link opens and nothing
is copied.

### A8R-50: the code of the wheel does not name PANES-59

The doc comments of `ViewMsg::Wheel` and of `transcript_mouse::wheel_rows` state the behavior of
PANES-59 (the view and the cursor move together, as in read mode) but name only PANES-14.
AGENTS.md asks code to reuse the identifier of its requirement. `wheel_rows` also chooses
`ViewMsg::Scroll` when the transcript does not have the keys, which stays under PANES-14.

Suggested fix: name PANES-59 in both comments, next to PANES-14.

### A8R-51: the front matter of the specification is not revised

dc3c99f2 adds PANES-59 and records its approval of 2026-12-09 in `note`, but `revision` stays
`"1"` and `date` stays `"2026-11-19"`, as they stayed after the change of PANES-54 on 2026-12-01.
The specification template has `revision` and `date` for each revision; a reader of the front
matter cannot see that the document changed.

Suggested fix: set `revision: "2"` (or `"3"`, to count the change of 2026-12-01) and
`date: "2026-12-09"`.

## Checks that found no problem

Probes in a scratch test (removed after the review), each a ctrl-click at the screen cell of the
link text in the transcript, all passed: a link after `**bold**` and `*it*`; in a list item, a
numbered item, a heading, a block quote and a table cell; a bare address, `<address>`, and an
address in a code span; the second of two markdown links on one source line that wraps; a message
that still streams; a click after a resize from 160 to 110 columns; `[here](src/a.rs:40)`; a click
after new output came below frozen rows. A ctrl-click on a plain word before or after a markdown
link on the same line opens nothing. A relative path resolves against the checkout of the session
that the transcript shows (`session_root` and `info::key` use the same session, LINK-7). A ctrl
press off any link shows no label, and a ctrl drag selects (tested in `tests/links.rs`). A path in
a code span or a code block opens, as in the note; the spec does not exclude code.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A8R-1 | 98ea3b52 | critic with a new context | rejected | A plain press that does not move shows no label, and a drag of one char shows it. Hand mutants: without `!s.is_empty()`, `a_ctrl_press_on_a_link_of_the_transcript_starts_no_selection` fails at `tests/links.rs:391` and the terminal test by the timeout of its `TRANSCRIPT` wait; with `app.pointer.moved()` in its place, `a_plain_drag_of_one_char_shows_the_mouse_selection` fails at line 421. But the test of emptiness is in the cells of the screen: after the view of the transcript scrolled in a drag, the label goes away while rows are selected (A8R-10). |
| A8R-3 | 98ea3b52 | critic with a new context | rejected | The test of the fix passes, and fails under two hand mutants: `wheel_drag` not called (`tests/transcript_selection.rs:212`), and `wheel_drag` without `drag_rows` (line 210). At the top and at the bottom of the transcript the release copies the selection that shows. But a drag of one char and then a wheel turn show the old fault: the selection grows with the cursor and the release copies nothing (A8R-11); and a wheel turn and a move back to the cell of the press drop the copy (A8R-10). |
| A8R-4 | 98ea3b52 | critic with a new context | accepted | Each negative check now comes after a positive wait, and the log of the opener is checked exactly. `--stress-count 10`: 10 of 10 passed, 5.2 to 5.4 s each; no process stayed. Hand mutant "every click is a ctrl click": the test fails, but only at the last check (`tests/links_terminal.rs:147`), not at its LINK-9 check (line 143); see A8R-13. |
| A8R-1 | 79e4eba7 | critic with a new context | accepted | The label now needs `selection::selects`: a plain press and a ctrl press that do not move show no label, a drag of one char shows it, and a drag back to the char of the press hides it, also after a scroll (A8R-10). Hand mutant "the label without `selects`": `a_ctrl_press_on_a_link_of_the_transcript_starts_no_selection` fails (`tests/links.rs:391`), `a_drag_back_to_the_char_of_the_press_leaves_no_selection` fails (`tests/transcript_selection.rs:299`), and the terminal test fails at the check of `taken` (`tests/links_terminal.rs:132`) in 4.8 s, not by a timeout. |
| A8R-3 | 79e4eba7 | critic with a new context | accepted | The wheel during a drag in the transcript keeps the selection after a drag of one char too, and a drag that holds no text ends at the wheel with no anchor left. Probes: the selection, the label and the copy agree after a wheel turn and a move back; read mode has no scroll during a drag (the wheel ends the selection, the edge scroll does not move the note: scroll 3 before and after four ticks). The wheel and a ctrl release after a drag of one char open a link: see A8R-11 and A8R-20. |
| A8R-10 | 79e4eba7 | critic with a new context | accepted | Hand mutants: `selects` with the test of the cells for rows: both drag-back tests fail at the label check (`tests/transcript_selection.rs:242`, `:264`); the release with the test of the cells: both fail at the copy check (`:244`, `:266`). Probes: output that streams during a drag lands below the frozen rows (PANES-51); the selection keeps its places, the label shows, a move back to the char of the press selects nothing, and a release after the growth copies the selection that shows. The chat input makes no mouse selection at a press, so the rule of the cells there is not reached. In read mode the fault cannot happen: no scroll moves the note during a drag. |
| A8R-11 | 79e4eba7 | critic with a new context | rejected | The test of the fix passes, and fails with `moved()` back in `wheel_drag` (`:282`); without the `Unselect` of `wheel_drag`, `the_wheel_after_a_drag_back_to_the_char_of_the_press_selects_nothing` fails (`:319`). But the wheel now keeps a drag that `link_click` still counts as a click, by the cells: ctrl at the end of the drag opens the link that scrolled under the cell of the press and drops the rows that show (A8R-20). Before 79e4eba7 the wheel ended such a drag. Without `click ||` in `wheel_drag` no test fails (A8R-21). |
| A8R-12 | 79e4eba7 | critic with a new context | accepted | Without the `Unselect` of `end_selection`: `a_drag_back_to_the_char_of_the_press_leaves_no_selection` fails at "nothing stays selected" (`:302`). A drag back to the char of the press in a message that streams also leaves no selection after the release (probe). |
| A8R-13 | 79e4eba7 | critic with a new context | accepted | Hand mutant "every click is a ctrl click": the test fails at its LINK-9 check (`tests/links_terminal.rs:145`), not at the last check. The label shown for a plain press: the test fails at the check of `taken` (line 132). `--stress-count 10`: 10 of 10 passed, 5.4 to 6.1 s each. |
| A8R-11 | 7b5f58c2 | critic with a new context | accepted | The wheel keeps a drag of one char that selects, and `link_click` no longer counts it as a click: `wheel_drag` sends `PointerMsg::Shifted` before it scrolls, so `moved` is set. A ctrl release then copies the rows that show and opens no link (A8R-20). Hand mutants: without the `Shifted` of `wheel_drag`, or with `Shifted` that changes nothing, `a_ctrl_release_after_the_wheel_in_a_drag_copies_and_opens_nothing` fails at "no link opens" (`tests/links.rs:495`). The 34 other tests of `tests/links.rs` and `tests/transcript_selection.rs` pass. A wheel that scrolls nothing also sets `moved`: see A8R-30. |
| A8R-20 | 7b5f58c2 | critic with a new context | accepted | The probe of the finding is now a test (`tests/links.rs:487`). It passes, and fails at line 495 under both hand mutants of A8R-11. Hand mutant "`Shifted` sets `moved` also with no press": `a_scroll_under_a_drag_is_a_move` fails (`pointer_tests.rs:80`); with `Shifted` that changes nothing it fails at line 85. The edge scroll needs no `Shifted`: `edge_drag` runs only when `moved` is already true. A wheel with no button held ends in `wheel_drag` before `Shifted` (`dragging()` is false). In read mode `wheel_drag` returns false and the wheel clears the pointer, so a release opens nothing. A key during a drag clears the pointer (`input.rs:171`). |
| A8R-21 | 7b5f58c2 | critic with a new context | accepted | Hand mutant without `click ||` in `wheel_drag`: `the_wheel_ends_a_ctrl_click_and_the_release_opens_nothing` fails at "nothing is copied or stays selected" (`tests/links.rs:516`). With `Shifted` in place, the mutant opens no link but copies the whole lines; the check of the copy catches it. |
| A8R-30 | 63916da4: `wheel_drag` sends `PointerMsg::Shifted` only when the cursor of the transcript changed across the scroll and the drag update; test `a_wheel_turn_that_scrolls_nothing_keeps_the_click` | critic with a new context | accepted | Hand mutants, each restored from a copy: `Shifted` always: the new test fails at "the link opens" (`tests/links.rs:534`); `Shifted` never: `a_ctrl_release_after_the_wheel_in_a_drag_copies_and_opens_nothing` fails (`:495`). The 36 tests of `tests/links.rs` and `tests/transcript_selection.rs` pass. The cursor is the char under the pointer (`under`, with the start of the view clamped to the top and the bottom), so it changes exactly when the view moves. Probes with 60 links and a plain press, a drag of one char, a wheel turn and a ctrl release: at the top, a wheel up opens `wheel-2` and copies nothing; at the bottom, a wheel down opens `wheel-55` and copies nothing; one row under the top, a wheel up of one row (less than a tick could scroll) copies the selection and opens nothing; one row over the bottom, a wheel down does the same. |
| A8R-2 | dc3c99f2: PANES-59 in `docs/zendo/panes/transcript-selection.md`, named in the two wheel tests; test `a_selection_made_with_the_keys_grows_with_the_wheel` | critic with a new context | accepted | PANES-59 has a new ID, the pattern State with its word "While", and the source "User, 2026-12-09; PANES-14"; the `note` records the approval of 2026-12-09 and names no author. The text matches the code: `wheel_rows` sends `ViewMsg::Wheel` only while the transcript holds the keys and the pointer is over the chat pane (`Region::Panel`, no terminal shown), and `Wheel` moves the cursor by `move_rows` and the view by the same `n`, so the anchor of a selection stays and its other end follows the cursor. The document has 999 words after the front matter (limit 1,000). Hand mutant "`Wheel` drops the selection" (`unselect()` after `move_rows`): the new test fails at "the selection grows with the cursor" (`src/core/app/chat_view_tests.rs:84`); the other chat view tests pass. The code comments do not name PANES-59 (A8R-50); the front matter is not revised (A8R-51). |
| A8R-50 | eae170a4: the doc comments of `ViewMsg::Wheel` (`src/core/app/chat_view_msg.rs:39`) and `wheel_rows` (`src/core/app/transcript_mouse.rs:14`) name PANES-14 and PANES-59 | critic with a new context | accepted | Both comments now name PANES-59 next to PANES-14; `wheel_rows` also chooses `Scroll`, which stays under PANES-14. PANES-59 is in the requirement table of `docs/zendo/panes/transcript-selection.md`, and `tests/traceability.rs` passes. |
| A8R-51 | eae170a4: the front matter of `docs/zendo/panes/transcript-selection.md` has `revision: "2"` and `date: "2026-12-09"` | critic with a new context | accepted | The values are the ones that the finding suggests; `status`, `approved` and `note` are unchanged, and `note` records the approval of PANES-59 on 2026-12-09. `tests/doc_limits.rs` passes. |

## Checks run

- `cargo nextest run` of `tests/links.rs`, `tests/links_terminal.rs`, `tests/transcript_selection.rs`
  and the unit tests of `chat_view`, `shown` and `pointer`: 74 passed.
- `cargo nextest run --test links_terminal --stress-count 10`: 10 of 10 passed, 6.2 to 6.8 s each.
  No process of zendo or of the mock agent stayed after the runs.
- Hand mutants, each restored after its run:
  - the status bar shows the label for a ctrl press: `a_ctrl_press_on_a_link_of_the_transcript_starts_no_selection` and the pseudo terminal test fail;
  - `ViewMsg::Wheel` does not move the cursor: the unit test and `the_wheel_reaches_the_top_of_a_long_message_while_the_transcript_has_the_keys` fail;
  - `wheel_rows` always sends `Scroll`: the long message test fails;
  - `ViewMsg::Wheel` does not change the scroll: only the unit test fails;
  - `source_at` gives none: the markdown link, the ctrl press, the three-row address and the pseudo terminal tests fail;
  - `link_click` ignores a move: `a_ctrl_drag_selects_and_opens_nothing` and the ctrl press test fail;
  - every click counts as a ctrl click: four tests fail, the pseudo terminal test by the timeout of its label check, not by its LINK-9 check.
- `cargo nextest run --test code_size --test traceability --test core_source`: 24 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- Fix review of 98ea3b52, in a separate worktree at 98ea3b52:
  - `cargo nextest run --test links --test transcript_selection --test code_size --test traceability`: 34 passed;
  - `cargo nextest run --test links_terminal --stress-count 10`: 10 of 10 passed;
  - hand mutants, each restored after its run: see the rows of A8R-1, A8R-3 and A8R-4;
  - probes in a scratch test, removed after the review: the note in read mode shows no label for
    a press, shows it for a drag of one char, and a wheel turn during a drag there ends the
    selection and the release copies nothing, as before 98ea3b52 (no requirement covers it); a
    press in the chat input makes no mouse selection; a ctrl-press on a link and a wheel turn show
    the keys of the transcript, and the release opens nothing; a wheel turn during a drag at the
    top and at the bottom of the transcript keeps the selection, and the release copies it.
- Fix review of 79e4eba7, in a separate worktree at 79e4eba7:
  - `cargo nextest run --test links --test transcript_selection --test links_terminal`: 34 passed;
    `--test code_size --test traceability`: 6 passed; `cargo clippy --all-targets -- -D
    warnings`: no warning;
  - `cargo nextest run --test links_terminal --stress-count 10`: 10 of 10 passed, 5.4 to 6.1 s;
  - hand mutants, each restored from the commit after its run: see the rows of A8R-1 and A8R-10 to
    A8R-13;
  - probes in a scratch test, removed after the review: read mode (a drag back, a wheel turn, the
    edge), a ctrl press with and without a drag of one char and a wheel turn on a link (nothing
    opens, nothing is copied or selected), output that streams during a drag, a press in the chat
    input (no mouse selection), and the cases of A8R-20 and A8R-21.
- Fix review of 7b5f58c2, in a separate worktree at 7b5f58c2:
  - `cargo nextest run` of `tests/links.rs`, `tests/transcript_selection.rs`, `tests/code_size.rs`
    and the unit tests of `pointer` and `chat_view`: 72 passed; `cargo clippy --all-targets -- -D
    warnings`: no warning;
  - `cargo nextest run --test links_terminal --stress-count 10`: 10 of 10 passed, 5.5 s each;
  - hand mutants, each restored from the commit after its run: see the rows of A8R-11, A8R-20 and
    A8R-21;
  - probes in a scratch test, removed after the review: a wheel turn that scrolls nothing (A8R-30);
    a drag of one char on the top row of the view and a wheel turn: the edge scroll now starts,
    the selection grows by a row each tick, and the release copies the selection that shows; a
    drag of more than one char there does the same, so PANES-52 holds.
- Fix review of 63916da4, in a separate worktree at 63916da4:
  - `cargo nextest run --test links --test transcript_selection`: 36 passed; `--lib --test
    code_size --test traceability`: 2,053 passed; `cargo clippy --all-targets -- -D warnings`: no
    warning;
  - `cargo nextest run --test links_terminal --stress-count 10`: 10 of 10 passed, 5.4 to 5.5 s each;
  - hand mutants, each restored from a copy: see the row of A8R-30;
  - probes in a scratch test, removed after the review: a wheel turn during a drag of one char at
    the top, at the bottom, one row under the top and one row over the bottom (A8R-30).
- Fix review of dc3c99f2, in a separate worktree at dc3c99f2:
  - `cargo nextest run --test traceability --test doc_limits --test transcript_selection` and the
    unit tests of `chat_view`: 47 passed;
  - words of `docs/zendo/panes/transcript-selection.md` after the front matter, by the rule of
    `tests/doc_limits.rs`: 945 before, 999 after;
  - hand mutant, restored from the commit after its run: see the row of A8R-2.
- Fix review of eae170a4, at d133f223 (which contains it), in a separate worktree:
  - `cargo clippy --all-targets -- -D warnings`: no warning;
  - `cargo nextest run`, all tests: the traceability, doc limit and code size tests pass; the one
    failure of a run is outside eae170a4 (TIS-20 of the review of the test isolation).
