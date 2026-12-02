---
status: "draft"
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
| D14-1 | medium   | `src/core/app/files_open.rs:14`, `src/core/app/files_opening.rs:77` | Each resize event while a document loads starts one more full open on a thread of its own. Nothing debounces, coalesces or cancels the earlier opens, so a drag of the terminal edge reads, parses and wraps a large file tens of times at once. | DOC-14, BUDGET-1 | |
| D14-2 | low      | `src/core/app/files_open.rs:27` | `Wrap::Code` compares the raw pane width. On a screen wider than the code column, a resize that does not change the width of the code asks for the open again. | DOC-14 | |
| D14-3 | low      | `src/core/app/files_open.rs:7`, `src/core/app/files.rs:297` | `open_document` takes the wrap in the middle of the step. When the same step changes the layout after the open, the end of the step sends a second full open: for example, `open_file` closes the theme picker after the open. | DOC-9, DOC-14 | |
| D14-4 | low      | `src/core/ui/status.rs:36` | A flash message, which shows for 4 s, or the file prompt hides the name of the file that loads. The name hides the state on the right side, also the ZENDO-2 failure text. No requirement states this order. | DOC-13, ZENDO-2 | |
| D14-5 | low      | `src/core/app/wake.rs:88` | `frame_wait` asks for a frame every 60 ms while nothing moves: during the first 100 ms of an open, and while a flash or the file prompt hides the name. | VIEW-9 | |
| D14-6 | low      | `tests/document_text.rs:727`, `:747`, `:703` | The second half of DOC-14 is not tested at the new width. No test covers the kept `write`, place and `since` of a reopen, or the order of the flash and the name. | DOC-13, DOC-14 | |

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

## Checks run

In a copy at c1585e9e: `cargo clippy --all-targets -- -D warnings` is clean. `cargo nextest run`:
1697 passed, 3 skipped. `cargo nextest run --test document_text`: 31 passed. The probes of D14-1,
D14-2, D14-3 and D14-5 were run in the copy. The copy was deleted after the review. The size
limits hold: `status.rs` 279 lines, `fit.rs` 246, `cmd.rs` 259, `files_opening.rs` 107,
`files_open.rs` 65. `draw_status` is about 45 lines. The new tests name DOC-13 and DOC-14.
