---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 14 (plan 6.2b, 6.2c): 068153f0, c1585e9e"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 14 of the move to The Elm Architecture

The review covers 068153f0 (DOC-13) and c1585e9e (DOC-14). After 068153f0, an open keeps the time
that it started (`Files::open(path, at)`). After 100 ms, the status bar shows the name of the file
that loads, with a light that runs over it, where no flash message shows. `frame_wait` asks for a
frame every 60 ms while an open waits. After c1585e9e, the open keeps the wrap that its command
asked for (`Opening.wrap`). `files_open::rewrap` runs at the end of `fit::fit`, and
`Files::wrap_open` sends the open again with a new ticket when the wrap of the read view differs.
The logic is right for the cases that the tests cover. A rewrap cannot loop: `wrap_of` is a pure
function of the model, and the nested `open_document` gets the same wrap and asks for nothing. A
reopen keeps `write`, `since` and the place, because `wrap_open` changes the `Opening` in place.
The main problem is the cost of a resize: each width change starts a new full read, parse and wrap
of the file on a new thread. Nothing debounces, coalesces or cancels these reads (D14-1). The other
findings are low.

## Scope

Reviewed: the diffs of 068153f0 and c1585e9e (`files_opening.rs`, `files_open.rs`, `files_msg.rs`,
`files.rs`, `fit.rs`, `cmd.rs`, `wake.rs`, `status.rs`, the tests in `document_text.rs` and
`files_state_tests.rs`). Also reviewed: the run loop in `src/tui/mod.rs` (`frame_wait`, `on_inputs`),
`Executor::run`, `perform_files::open_document`, `step::step`, `screen::layout`, `pane_rects`,
`shown_sides`, `layout::column`, `code_column`, and `status_right`. These were checked against
DOC-12 to DOC-14, VIEW-9, BUDGET-1 and ZENDO-2.

Not reviewed: the open as one command (6.2a). Review part 13 covers it, and this review looks at it
only where 6.2b and 6.2c change it.

The findings D14-1 to D14-3 and D14-5 were reproduced with probe tests in a copy of the repository
at c1585e9e (`tests/probe_62bc.rs` of the copy, not in the repository). D14-4 and D14-6 were read
in the code. In the copy, `cargo clippy --all-targets -- -D warnings` is clean and
`cargo nextest run` passes (1697 tests, 3 skipped).

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| D14-1 | medium   | `src/core/app/files_open.rs:14`, `src/core/app/files_opening.rs:77` | Each resize event while a document loads starts one more full open on a thread of its own. Nothing debounces, coalesces or cancels the earlier opens, so a drag of the terminal edge reads, parses and wraps a large file tens of times at once. | DOC-14, BUDGET-1 | fixed |
| D14-2 | low      | `src/core/app/files_open.rs:27` | `Wrap::Code` compares the raw pane width. On a screen wider than the code column, a resize that does not change the width of the code asks for the open again. | DOC-14 | fixed |
| D14-3 | low      | `src/core/app/files_open.rs:7`, `src/core/app/files.rs:297` | `open_document` takes the wrap in the middle of the step. When the same step changes the layout after the open, the end of the step sends a second full open: for example, `open_file` closes the theme picker after the open. | DOC-9, DOC-14 | fixed |
| D14-4 | low      | `src/core/ui/status.rs:36` | A flash message, which shows for 4 s, or the file prompt hides the name of the file that loads. The name hides the state on the right side, also the ZENDO-2 failure text. No requirement states this order. | DOC-13, ZENDO-2 | fixed |
| D14-5 | low      | `src/core/app/wake.rs:88` | `frame_wait` asks for a frame every 60 ms while nothing moves: during the first 100 ms of an open, and while a flash or the file prompt hides the name. | VIEW-9 | fixed |
| D14-6 | low      | `tests/document_text.rs:727`, `:747`, `:703` | The second half of DOC-14 is not tested at the new width. No test covers the kept `write`, place and `since` of a reopen, or the order of the flash and the name. | DOC-13, DOC-14 | fixed |

### D14-1: each resize while a document loads starts a new full open

Evidence: `step::step` calls `fit` at the end of each message, and `fit` calls `rewrap`. `on_inputs`
in `src/tui/mod.rs` runs each input event of a burst as a step of its own and does not coalesce
`Resize`. `Cmd::OpenDocument` is not `in_order`, so `Executor::run` starts each command on a new
thread. A superseded command still runs to its end, and its answer is dropped by the ticket. Probe
`probe_burst`: an open of a markdown file at width 120, then five resizes to 70, 69, 68, 67 and 66
give five `OpenDocument` commands, with tickets 2 to 6 and widths 66 to 62. Probe `probe_cost`
(release build): one open of a 2.8 MB markdown file outside the library takes about 200 ms. That
is the read, the parse and the wrap, through the driver. By linear extrapolation, a 20 MB file takes about 1.5 s; this was not measured. A
one-second drag gives 20 to 30 resize events, so about 30 such opens run at the same time. Each
one holds its own copy of the text and of the blocks. The open that counts competes with all of
them for the CPU, so the new document shows later than with no rewrap. For a library note,
`wrap_open` also copies the whole body on the UI loop for each event
(`self.body_of(&path).map(str::to_string)`). A burst of events in one cycle of the loop multiplies
that copy (BUDGET-1). A width that goes A, then B, then A again drops the answer of the first
ticket, although its wrap is the current one.

Suggested fix: send the new open only when the width has stopped changing. For example, `rewrap`
records the new wrap with the time, and a timed wake about 150 ms later (`next_wake`) sends the
open if the wrap is still the same. Also accept an answer whose wrap equals the current wrap. For
this, the answer carries its wrap, and `opened` compares the wrap, not only the ticket. Optionally,
the runtime can skip the parse and the wrap of a command whose ticket is no longer the latest, as
DOC-18 plans for the parse of a tail. Add a test: a burst of resizes while a document loads asks
for at most one new open.

### D14-2: a code file asks again when its column does not change

Evidence: `wrap_of` gives `Wrap::Code { columns: area.width, width }`. `code_column` caps the column
at `width + gutter(n)`, so on a wide pane the width of the wrap does not depend on `columns`. Probe
`probe_code_capped`: a `.rs` file opens at 220 columns, with a code width of 120. A resize to 200
gives a new `OpenDocument` with ticket 2, and `Wrap::width` is 120 for both commands. Prose does
not have this problem, because `Wrap::Prose` keeps the width of the column after the cap.

Suggested fix: cap `columns` in `wrap_of` at the most that the code column can use, for example
`width` + the gutter of the largest line count + the margin of `column`. Then two wraps are equal
when the code column is equal.

### D14-3: a step that changes the layout after the open sends two opens

Evidence: `open_document` computes the wrap from `layout(app)` at the time of the call, in the
middle of the step. `open_file` closes the theme picker after the open (`files.rs:297`). The end of
the step then runs `fit`, and `rewrap` sees the wider note pane. Probe `probe_picker`: at 100
columns with the theme picker open, `open_file` gives `OpenDocument` ticket 1 at width 56. The next
`fit` gives ticket 2 at width 76. So two full reads happen for one open, and the first one has a
width that never shows.

Suggested fix: close the picker before the open in `open_file`. More generally, let the end of
the step send the command: `open` records the open, and `rewrap` at the end of `fit` sends the
first `OpenDocument` too, with the settled layout.

### D14-4: the order of the name, the messages and the state

Evidence: `let loading = loading(app, fr.now()).filter(|_| message.is_none())`. A flash shows for
`FLASH` (4 s), so an open that starts during a flash, or a flash during an open, shows no name for
up to 4 s. Most loads end before the flash does, so the user sees no name at all. DOC-13 says that
the name shall shimmer while the document loads for more than 100 ms. `draw_bottom` draws the file
prompt in place of the status bar, so the name does not show there either. The other way, the name
takes the place of `status_right`. That hides "… does not answer · zendo doctor" (ZENDO-2), the sync
label, the agent label in the chat pane, and the count of the find panel, for the time of the load.

Suggested fix: decide the order and state it as a detailed requirement under DOC-13, for user
review. For example: a red message or the ZENDO-2 failure first, then the name, then a normal flash,
then the state. Or show the name next to the message. Add a test for the chosen order.

### D14-5: frames while nothing moves

Evidence: `frame_wait` returns 60 ms whenever `opening()` is some. Nothing moves on the screen
during the first 100 ms of an open, or while a flash or the file prompt hides the name (D14-4).
Probe `probe_flash`: with a flash and an open that waits, `frame_wait` is `Some(60ms)`. For a load
of 100 ms or less, which is most opens, every frame is wasted. VIEW-9 says that the view shall ask
for no frame while nothing moves.

Suggested fix: ask for a frame only when the name shows. Before 100 ms, wait until `since + 100 ms`.
While a flash or the prompt hides the name, ask for nothing: the end of the flash comes as a timed
wake, and the draw after it asks again.

### D14-6: weak tests

Evidence:

- `a_new_width_while_a_document_loads_asks_for_a_new_wrap` checks the cursor with
  `row() == row + 1` on lines of the form `line {i}`. Those lines wrap the same way at 120 and at 70
  columns, so the check holds at any width, and it holds without c1585e9e. It does not check the
  second half of DOC-14: the cursor moves on the rows that the user sees at the new width.
- No test checks that a reopen keeps `write`, the place of the open, and `since`. A mutant of
  `wrap_open` that builds a new `Opening` passes the suite.
- `the_name_of_a_document_that_loads_shimmers` has no flash. The mutant that removes
  `.filter(|_| message.is_none())` passes.

Suggested fix: give document A a line that wraps into two rows at 70 columns and into one row at
120, and check that `Down` moves to its second row after the resize. Add a unit test of
`wrap_open` with `WriteWhenOpen`, `WhenOpen(Place::Line(..))` and the start time. After D14-4 is
decided, add a test of the order of the flash and the name.

## Fix review

The fixes are in 2c4db623, on top of c1585e9e. The commits in between (29b76910, adcc8a2b,
1d1d8d54) do not touch these findings. They were reviewed in a new copy at 2c4db623. Probes and
mutants were run in that copy only.

| Finding | Fix      | Critic                                                  | Verdict  | Note |
| ------- | -------- | ------------------------------------------------------- | -------- | ---- |
| D14-1   | 2c4db623 | a critic with a new context that did not write the fix | rejected | The debounce works, but a return to an asked width whose answer was dropped leaves the open waiting forever. |
| D14-2   | 2c4db623 | a critic with a new context that did not write the fix | accepted | The cap never changes a wrap. Some needless asks remain. |
| D14-3   | 2c4db623 | a critic with a new context that did not write the fix | accepted | No test covers it. |
| D14-4   | 2c4db623 | a critic with a new context that did not write the fix | accepted | The order is a decision in the code. No requirement states it yet. |
| D14-5   | 2c4db623 | a critic with a new context that did not write the fix | accepted | After the first frame, frames come every 100 ms, not every 60 ms. No test covers it. |
| D14-6   | 2c4db623 | a critic with a new context that did not write the fix | accepted | The tests of D14-1, D14-2 and the flash each fail without their fix. The tests of D14-3, D14-5 and the agent-late part of D14-4 are missing. |
| D14-1   | a05fed37 | a critic with a new context that did not write the fix | accepted | The ask of a dropped answer is removed. Both probes now end the open. |
| D14-3   | a05fed37 | a critic with a new context that did not write the fix | accepted | The fix stands, but `an_open_with_the_theme_picker_asks_for_one_wrap` passes without it. |
| D14-5   | a05fed37 | a critic with a new context that did not write the fix | rejected | After any message that comes 100 ms or more into a load, `frame_wait` returns 1 ms: the screen draws about every millisecond until the answer. |
| D14-3   | cb592e48 | a critic with a new context that did not write the fix | accepted | The test now fails when the close of the picker is moved back after the open. |
| D14-5   | cb592e48 | a critic with a new context that did not write the fix | rejected | A message at 100 ms or later now gives 60 ms. A message just before the 100 ms mark still gives a wait of that remainder for each frame, down to microseconds, until the next message. |
| D14-5   | daa0c6e7 | a critic with a new context that did not write the fix | accepted | The wait is 60 ms whenever an open waits, at any time of a message. The test fails with the code of cb592e48. |

### D14-1: rejected

What works: `wrap_open` asks again only after a wrap that no ask has stays for 150 ms
(`REWRAP_AFTER`). `rewrap_at` is a wake in `next_wake`, and the `Tick` step runs `fit`, so the
debounce fires. `Opening::takes` accepts an answer whose ask has the wrap of now. This also covers
the way back from A to B to A. The `changed.is_none()` part of `takes` is redundant: while
`changed` is set, no ask has the wrap of now. A mutant that removes it passes, and it is an
equivalent mutant, not a gap. Mutant `REWRAP_AFTER = 0`: `a_run_of_widths_while_a_document_loads_asks_once`
and `a_new_width_while_a_document_loads_asks_for_a_new_wrap` fail.

Why rejected: `opened` drops an answer that it does not take, but its ask stays in `asks`. When the
width then goes back to the wrap of that ask, `wrap_open` sees an asked wrap and sets `changed` to
`None`. No ask is sent again, and no answer comes. The open waits forever: the previous document
stays, the name shimmers, and frames run until the user opens another file. An open of the same
file does nothing, because `Files::open` returns `None` for the file that is opening. Two unit
probes in `files_state_tests.rs` of the copy show it. In both, `opening()` is still set and
`rewrap_at()` is `None` 5 s later:

- `probe_back_to_an_asked_width_after_its_answer_was_dropped`: ask at `Prose(80)`; width 60 at
  10 ms; the answer of the 80 ask comes during the debounce and is dropped; width 80 again at 50 ms.
- `probe_back_after_a_reask`: ask at 80; width 60; a new ask at 60 after 200 ms; the answer of the
  80 ask is dropped; width 80 again; the answer of the 60 ask is dropped.

In real use: a panel opens and closes again, or a drag of the edge comes back to its start, while a
large file loads.

Suggested fix: when `opened` drops an answer, remove its ask from `asks`, so that a later return to
that wrap counts as a wrap that no ask has and asks again after `REWRAP_AFTER`. Another way: keep
the dropped answer with its wrap, and take it when the wrap comes back. Add both probes as tests.

### D14-2: accepted, with a note

`gutter(n)` is the number of digits of `n` plus 1, so the widest gutter is 21 for `usize::MAX`.
`code_column` uses `width + gutter(n)` and needs `area.width - 4` for it. So the cap
`width + 4 + 21` is never below the width at which the column stops growing, and it never changes
a wrap. `a_wide_code_pane_asks_for_no_new_wrap` fails when the cap is removed. Note: the cap is
above the width at which the column stops growing for a real file (`width + gutter(n) + 4`,
usually `width + 7` to `width + 10`). A resize between that width and `width + 25` still asks once
after the debounce. With D14-1 this is at most one needless read for each resize gesture, so no
change is needed.

### D14-3: accepted, with a note

`open_file` closes the theme picker before `FilesMsg::Open`, so `open_document` takes the wrap of
the screen without the picker. Other mid-step layout changes now cost one debounced ask, not an
immediate second read. Note: no test covers the change. The mutant that moves the close back after
the open passes the whole suite (1706 tests). A test like the probe of the first review (theme
picker open at 100 columns, one open, then a `Tick` after 200 ms asks nothing) would cover it.

### D14-4: accepted, with notes

While a file loads for 100 ms or more, the right side shows `name · message`, or
`name · <agent-late text>`. The name shimmers and the rest keeps its style, red included.
`right.width()` matches the widths of the spans, so the hints still give way correctly. Notes:

- The order is decided in the code only. The suggested detailed requirement under DOC-13 still
  waits for the user.
- The file prompt still replaces the whole bar, so the name does not show while the prompt is open.
- A long name and a long message together can be wider than the bar. The end of the message is then
  cut, where before only the message showed.
- The agent-late part is not tested. The mutant `after = message.clone()` passes the suite.

### D14-5: accepted, with a note

`frame_wait` waits until `since + 100 ms`, and then at least 60 ms. While a flash shows, the name
now shows too (D14-4), so the frames are needed. Note: `frame_wait` measures from `app.now`, the
time of the last `update`. The frames of an animation call no `update` (VIEW-10), so `app.now`
stays at the time of the open. Then `since + 100 ms - app.now` stays at 100 ms after the first
frame. Probe `probe_frame_period`: `frame_wait` is `Some(100ms)` for each frame while no message
comes. The light then moves about 1.7 characters for each frame, not 1. This is cosmetic. A fix:
give `frame_wait` the time of the frame, or return 60 ms once `since + 100 ms` has passed by the
time of the frame. No test covers the wait: the mutant that returns a constant 60 ms passes the
suite. The file prompt still gets frames while it hides the name.

### D14-6: accepted, with a note

Each new test or new assertion fails without its fix:

- `a_run_of_widths_while_a_document_loads_asks_once` fails with `REWRAP_AFTER = 0`. It also checks
  that a reopen keeps write mode, the place and the start time.
- `a_new_width_while_a_document_loads_asks_for_a_new_wrap` fails with `REWRAP_AFTER = 0`. Its
  lines of 20 words wrap differently at 120 and at 70 columns, and it checks that the rows that
  show fit the new width.
- `a_wide_code_pane_asks_for_no_new_wrap` fails without the cap.
- The flash case of `the_name_of_a_document_that_loads_shimmers` fails with the old filter.

The missing tests are listed under D14-3, D14-4 and D14-5. The D14-1 probes should become tests
with its new fix.

### Second round: a05fed37

The re-fix of D14-1 and the follow-ups of D14-3 and D14-5 were reviewed in a new copy at a05fed37.
In that copy, `cargo clippy --all-targets -- -D warnings` is clean and `cargo nextest run` passes
(1708 tests, 3 skipped). The copy was deleted after the review.

D14-1, accepted. `opened` now removes the ask of an answer that it drops. Both probes of the first
round now end the open:

- In `probe_back_to_an_asked_width_after_its_answer_was_dropped`, the width that comes back sets
  `rewrap_at`. The ask after 150 ms is taken, and the file becomes current.
- In `probe_back_after_a_reask`, `rewrap_at` is 450 ms. The new ask at the width of 80 is taken,
  and the file becomes current.

Two rules about the open hold. At every time, `changed` is set (a wake waits), or an ask that is
still open has the wrap of now. An ask whose answer `takes` refuses never has the wrap of now: if
it had, `changed` would be `None`, and `takes` would accept it. So the removal cannot remove the
one ask that counts.

An answer that comes before its `Asked` record is not lost. In the real flow this cannot happen:
`open_document` records the ask before it pushes the command, in the same step. Where a component
test calls `opened` with no ask recorded, the answer of the latest ticket is taken.
`probe_answer_before_asked` checks this. `a_width_that_comes_back_after_a_dropped_answer_asks_again`
fails when the `retain` is removed.

D14-3, accepted, with a weak test. The fix itself stands. But
`an_open_with_the_theme_picker_asks_for_one_wrap` passes when the close of the picker is moved back
after the open, for two reasons:

- At 120 columns, the picker leaves room for the whole prose column, so the first wrap is
  `Prose(76)` with the picker or without it.
- The single `Tick` at 400 ms is the first fit after the open. It only starts the 150 ms wait, and
  the second ask would come in a later step.

The test does fail without the fix with two changes: a width of 100 columns, and a step at the time
of the open (`commands_of(Msg::Tick, a.now)`) before the `Tick` at 400 ms. The mutant then gives
`OpenDocument { ticket: 2, wrap: Prose(76) }`. Suggested fix: change the test that way.

D14-5, rejected. `frame_wait` returns `(since + 100 ms - app.now).clamp(1 ms, 60 ms)`. Once
`app.now` is past `since + 100 ms`, the difference is zero, and the wait is 1 ms. Any message that
comes 100 ms or more into a load moves `app.now` there: a key, a timer, a result of the runtime, or
the wake of D14-1 itself. Probe `probe_frame_after_a_message` (`tests/` of the copy): `frame_wait`
is `Some(60ms)` at the open and `Some(1ms)` after a `Tick` at 150 ms, while the open still waits.
The run loop then draws about every millisecond until the answer comes. The frames of an animation
call no `update`, so `app.now` does not move again. That is a busy loop on the UI thread for the
rest of the load, and it competes with the thread of the open (VIEW-9, BUDGET-1). A message at
90 ms gives frames every 10 ms in the same way.

Suggested fix: compute the wait from the time of the frame, not from `app.now`. For example, the
runtime passes the time of the draw to `frame_wait`: the wait is `since + 100 ms - frame time`
while that is positive, and 60 ms after it. If the signature stays, at least return 60 ms when the
difference is zero. That still gives short frames after a message just before 100 ms. Add a test:
after a message at 150 ms into a load, `frame_wait` is 60 ms.

D14-4 and the agent-late text: not held against D14-4. The fix shows the text, and the suite stays
green. The missing test only means that a later change could drop the text unnoticed. A test
should still come with the next change of the status bar.

### Third round: cb592e48

The follow-ups of D14-3 and D14-5 were reviewed in a new copy at cb592e48. In that copy,
`cargo clippy --all-targets -- -D warnings` is clean and `cargo nextest run` passes (1715 tests,
3 skipped). The copy was deleted after the review.

D14-3, accepted. `an_open_with_the_theme_picker_asks_for_one_wrap` runs at 100 columns and steps at
the time of the open before the `Tick` at 400 ms. With the close of the picker moved back after the
open, the test fails.

D14-5, rejected. The new wait is 60 ms when the time to the 100 ms mark is zero. Otherwise it is
that time, capped at 60 ms. The new assertion of `the_name_of_a_document_that_loads_shimmers` fails
with the code of a05fed37, and the 1 ms loop after a message at 100 ms or later is gone. But the
wait is still measured from `app.now`, and `app.now` does not move while frames come with no
message (VIEW-10). So a message shortly before the mark sets the wait of every later frame to the
same small remainder. Probe `probe_frame_waits` (`tests/` of the copy) sends one `Tick` at a given
time into a load, while the open still waits, and reads `frame_wait`:

| Time of the message | `frame_wait` |
| ------------------- | ------------ |
| 0 ms                | 60 ms        |
| 50 ms               | 50 ms        |
| 90 ms               | 10 ms        |
| 99.5 ms             | 500 µs       |
| 99.99 ms            | 10 µs        |
| 100 ms, 150 ms      | 60 ms        |

So a message at 90 ms gives frames every 10 ms. A message at 99.99 ms gives a draw loop at the
speed of the draw. Both last until the next message or the answer. The chance is small for one
message, but any key, timer or result can hit the window, and the cost is the same busy loop as in
the second round (VIEW-9, BUDGET-1).

Suggested fix: give the wait a floor that does not depend on `app.now`. The simplest way is to
always return 60 ms while a document loads: the first frame with the name then comes between 100
and 120 ms, which DOC-13 allows, and at most one frame before it has nothing new. Another way is
`left.clamp(16 ms, 60 ms)` when `left` is not zero. A full fix gives `frame_wait` the time of the
frame. Add a case for a message at 99 ms to the test.

Status of part 14 after this round: D14-1, D14-2, D14-3, D14-4 and D14-6 have accepted fixes.
D14-5 does not yet. It needs one more change of `frame_wait`.

### Fourth round: daa0c6e7

D14-5 was reviewed in a new copy at daa0c6e7. In that copy, `cargo clippy --all-targets -- -D warnings`
is clean and `cargo nextest run` passes (1715 tests, 3 skipped). The copy was deleted after the
review.

D14-5, accepted. `frame_wait` returns 60 ms whenever an open waits, and it no longer reads
`app.now`. Probe `probe_frame_waits` was run again, with a message at 0, 50, 90, 99.5, 99.99, 100
and 150 ms into a load. `frame_wait` is 60 ms in each case. The name first shows in a frame between
100 and 160 ms, which DOC-13 allows. At most one frame before it shows nothing new, a cost that
VIEW-9 can accept. `the_name_of_a_document_that_loads_shimmers` checks 60 ms after a message at
99 ms and at 150 ms. It fails with the `frame_wait` of cb592e48 ("a frame each 60 ms after a
message at 99 ms, not a loop").

Status of part 14: each finding, D14-1 to D14-6, now has an accepted fix.

Checks of the fix review, in a copy at 2c4db623: `cargo clippy --all-targets -- -D warnings` is
clean. `cargo nextest run`: 1706 passed, 3 skipped. `files_opening.rs` has 141 lines, `status.rs`
285, `wake.rs` 106 and `files_open.rs` 67. The copy was deleted after the review.

## Checks run

In a copy at c1585e9e: `cargo clippy --all-targets -- -D warnings` is clean. `cargo nextest run`:
1697 passed, 3 skipped. `cargo nextest run --test document_text`: 31 passed. The probes of D14-1,
D14-2, D14-3 and D14-5 were run in the copy. The copy was deleted after the review. The size
limits hold: `status.rs` 279 lines, `fit.rs` 246, `cmd.rs` 259, `files_opening.rs` 107,
`files_open.rs` 65. `draw_status` is about 45 lines. The new tests name DOC-13 and DOC-14.
