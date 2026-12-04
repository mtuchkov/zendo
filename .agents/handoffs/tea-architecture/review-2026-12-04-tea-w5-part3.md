---
status: "completed"
date: "2026-12-04"
scope: "branch tea-architecture, plan item W5, step W5.3: af215caa (parent a538d776)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W5.3, the chat draws the transcript from the rows of the model

The review covers af215caa: the view of the chat draws the window of the thread from the laid rows
of its model (`Shown<'a>` over `Laid`), the old path of the view is gone, a freeze is a
`transcript::Frozen`, and the runtime sends `Msg::Frame` before a draw that follows messages, so
that the thread that shows lays its window (the fix of W52X-9). The screens are the screens of
the parent: in 12 more scripts (6 scripts, each drawn as the loop draws and as the test driver
draws), each frame is equal cell by cell, with styles, cursor and hit map, to the parent, but for
a correction in the driver's draw of the session view that waits. Each
measured step is as fast or faster than the parent. The review found one defect of memory
(W53X-1: a freeze holds the rows of each page that the cursor passed, with no limit) and gaps of
specification and tests around the new message and the read that lays an item.

## Scope

Reviewed: the diff of af215caa in `src/core/app/shown.rs`, `chat_view.rs`, `chat_view_msg.rs`,
`frozen.rs`, `fit.rs`, `fit_chat.rs`, `step.rs`, `msg.rs`, `transcript.rs`,
`transcript_places.rs`, `src/core/transcript/frozen.rs`, `laid.rs`, `threads.rs`,
`src/core/ui/chat.rs`, `chat_plan.rs`, `thread.rs`, `cli.rs`, `src/tui/frame.rs`, the changed
tests, `tests/core-baseline.toml`, against MODEL-7, VIEW-1, VIEW-4, VIEW-7, VIEW-10, MSG-1 to
MSG-5, LAYOUT-3, BUDGET-1, ADR 0028 and `AGENTS.md`.

Not reviewed: two chat panes at once (the program shows one chat pane; a thread switch was tested
with a pinned thread); the real loop of `src/tui` in a terminal (its frame was reproduced in tests
as `src/tui/frame.rs` does it: `Msg::Frame`, then the draw).

## What was checked and held

- Screens (item 1). The probe `tests/critic_w53_dump.rs` (copy in `/tmp/critic-w53/`) plays six
  scripts and writes each frame: each cell with its symbol, foreground, background and modifiers,
  the position of the cursor, the hit map, the cursor and selection of the transcript, and the
  clipboard. Each script runs twice: drawn as the loop draws (`Msg::Frame`, then the draw with no
  fit; at the parent the draw alone) and as `Driver::draw_at` draws. The scripts: a thread of 3,000
  items scrolled with the wheel to the middle and the top, a stream while scrolled, widths 160,
  120 and 200 while scrolled, a resumed session (an item in front) while scrolled, a fold at item
  1,501 and at item 1, a burst of 300 chunks with one frame; a thread of 2,000 items with the keys
  in the transcript, 25 page ups through guessed items with a stream, a selection across items
  while chunks come, `copy`, `add_to_chat`, `top`, a new width, a resumed session, `open_step`,
  `bottom`; the freeze with a tool that runs, 50 chunks and the count of new rows; the float over
  the chat with a resize, a pinned other thread and back, the session view that waits; a narrow
  pane of 45 and 60 columns in a second theme; mouse clicks on chips, steps and play buttons and
  drags across items. Result: all 2 x 6 dumps of af215caa are equal to the parent, frame by frame
  (the only differences are the agent's own timing line in one status bar). In the session view
  that waits, `Driver::draw_at` drew an empty tail at the parent and draws the rows now, as the
  loop does; that is a correction. The loop frames and the driver frames are equal in every
  script at both commits. The mouse script reached a chip, a step and a drag once; the later
  clicks found no target on the screen, so the mouse coverage is thinner than the rest.
- VIEW-1 (item 2). The draw takes `&App`; `Shown` holds only shared borrows; no `Cell`,
  `RefCell` or thread-local is left in `src/core/transcript*`, `src/core/app/shown.rs`,
  `chat_view*.rs`, `frozen.rs`, `fit*.rs` or `src/core/ui/thread*.rs`, `chat*.rs`. A counter of the
  reads that lay an item (`READ_LAYS`, a probe in `shown.rs`) counted 0 such reads in all draws of
  the six scripts, and 2 in the steps of `update`. So a draw lays nothing after the frame message
  and keeps nothing; see W53X-2 for the path that would lay. The ratchets name what is left:
  changers `Threads::entry`, a public field of `BoardLink`, a public field of `TabRun`; cells
  `Document.geometry`, `Document.base`, `Document.made`, the static `WALKED`, the type `Wanted`.
- `Msg::Frame` (item 3). The loop sends it only for `Redraw::Messages`; an animation frame sends
  nothing (VIEW-10 holds). The frames give no command (0 in every probe). MSG-4: with the frame
  message after each of 256 events, after each 64, or after the last only, at the end of the
  thread, scrolled, with the keys in the transcript and with page ups in it, each common screen
  and each screen after six more keys is the same (probe `probe_frame_moments`). The hidden state
  is not the same: while the transcript has the keys, each frame runs a cycle of counts, so the
  row numbers of the cursor differ (26,167 / 23,162 / 22,742) with the same screen. MSG-4 holds
  because a frame is a message; a log that replays a session must hold the frames.
- Cost (item 4), release build, same machine, parent a538d776 against af215caa (probe
  `src/core/ui/thread_cost_probe_tests.rs`, the same file at both commits):

  | Case | Parent | af215caa |
  | ---- | ------ | -------- |
  | 1,000 chunks to 100 KB, a draw each 10 | 506 ms | 398 ms |
  | 1,000 chunks to 100 KB, a draw each 100 | 64 ms | 46 ms |
  | longest step of these streams | 9.9 ms | 7.1 ms |
  | replay of 5,000, a draw each 256 | 94 ms, longest batch 5.4 ms | 90 ms, longest batch 4.8 ms |
  | 300 chunks into a background thread of 2,000, a draw each | 114 ms | 94 ms |
  | fold at item 1 with a tick and a draw, 10 times, 5,000 / 50,000 items | 29 / 115 ms | 14 / 14 ms |
  | first key, 300 / 5,000 / 50,000 items | 51 / 3.2 / 19.8 ms | 1.7 / 2.0 / 10.8 ms |
  | 20 keys while counts are left (each length) | 51 to 53 ms | 28 ms |
  | 1,500 page ups with the keys in the transcript, 5,000 items | 4,420 ms | 2,851 ms |

  The probe of the commit (`thread_probe`) gives the numbers of the commit message: a key with fit
  and draw 5.39 → 2.72 ms, a streamed chunk 1.85 → 0.56 ms, an agent event 1.45 → 0.34 ms; the
  longest replay batch 5.33 → 6.07 ms in that probe (5.4 → 4.8 ms in the probe above; noise of
  one batch). The background thread holds 0 rows. The case of 1,000 chunks with a draw after each
  chunk printed no line at either commit (a fault of the probe's output filter); not measured.
- `a_draw_leaves_the_model_of_the_chat_as_it_was` (item 2): 78 to 80 s in the suite; see W53X-3.

## Findings

| ID     | Severity | Location                                    | Finding | Requirement | Outcome |
| ------ | -------- | ------------------------------------------- | ------- | ----------- | ------- |
| W53X-1 | medium   | `src/core/transcript/frozen.rs:40`          | The frozen copy of a thread has no limit of memory: its cycle number never rises, so `trim` keeps every row that the copy laid; 1,500 page ups with the keys in the transcript of 5,000 items hold 60,922 rows in the copy (and 16,082 in the thread), growing by about 20,000 rows each 500 pages, where the parent held 13,170 in its store. | MODEL-7 | fixed (61ec5730) |
| W53X-2 | low      | `src/core/app/shown.rs:109`                 | A read of an item that the model does not hold lays the item in the view, once for each row that it reads, with no bound; VIEW-4 and VIEW-7 ask that the view calls no renderer and shows the old result or a placeholder. No draw after a frame message took this path in the probes. | VIEW-4, VIEW-7 | fixed (61ec5730) |
| W53X-3 | low      | `src/core/ui/thread_model_tests.rs:185`     | `a_draw_leaves_the_model_of_the_chat_as_it_was` takes 78 to 80 s: `chat_state` reads `texts()` of all 7,158 rows, and each row of an item that the model does not hold lays that item again (6,924 layouts for one call, 1.06 s in release); what it proves follows already from `draw(&App)` and the check of cells. | - | fixed (61ec5730) |
| W53X-4 | low      | `src/runtime/driver.rs:146`                 | The test driver draws after a full fit and never sends `Msg::Frame`, so the about 2,000 tests that draw with `Driver::draw` do not run the step of the loop before its draw; only five tests send the frame message. | LAYOUT-3 | fixed (61ec5730) |
| W53X-5 | low      | `src/core/app/msg.rs:37`                    | No requirement names the frame message: MSG-1 lists terminal input, command results, subscription events and timers, VIEW-10 covers only the frame of an animation, and LAYOUT-3 corrects the model in the call of the message that moves it. | MSG-1 | no change needed (answered by the user with MSG-8) |
| W53X-6 | low      | `src/core/ui/thread_tests.rs` (parent: `:160`) | The test `the_cache_keeps_other_threads_within_a_limit` went with the old path and has no successor: the limit of the model is per thread, and a thread that the chat showed keeps up to 16,384 rows after the chat shows another one. | MODEL-7 | fixed (61ec5730) |
| W53X-7 | low      | `src/core/ui/chat.rs:49`                    | Six mutations of the new code pass every test: the frame message of the runtime, the time of the clocks in the draw, the rows of the chip hits in the transcript, `block_at` one row past a block, `settle_tail` that lays nothing, and `start_rows` without the rows that came above. | - | fixed (61ec5730) |
| W53X-8 | low      | `src/core/ui/thread_model_tests.rs:120`     | `update_lays_the_window_of_the_chat_in_the_model` takes 28 s alone and 41 s in the suite, and so sets the time of the whole suite: 26.7 s of it is `reference`, the full render of all 400 and all 2,000 items in the unoptimized profile, to compare one screen (1.2 s the first tick, the rest under 0.1 s). The test did not change in 61ec5730; it was hidden behind the 80 s of W53X-3. | - | fixed (765cde15) |
| W53X-9 | low      | `src/runtime/driver.rs:142`                 | The correction of `Driver::draw_at` after a step alone (`touched`, the fix of W53X-4) is in no test: with `settle_at` removed from that path (mutation N7) all 2,117 tests pass. | LAYOUT-3 | fixed (765cde15) |

### W53X-1: the frozen copy holds every page

`Frozen::update` calls `Laid::settle`, which lays and touches the items at the cycle number of the
copy (`memory.tick`), and `trim` (`src/core/transcript/laid_memory.rs:108`) keeps each row with
`used + LAST_CYCLES >= tick`. Only `Laid::fit` raises the cycle number, and a copy never gets a
fit, so no row of the copy is ever old enough to go. The copy also shares the rows that the thread
held at the freeze, which the thread can drop meanwhile. Probe `probe_frozen_memory` and
`frozen_pages` (5,000 items of about 1 KB, 160 x 48):

| Pages up | Copy (rows) | Thread (rows) |
| -------- | ----------- | ------------- |
| 500 | 20,362 | 16,082 |
| 1,000 | 40,642 | 16,082 |
| 1,500 | 60,922 | 16,082 |

At the parent, the same 1,500 pages held 13,170 rows in the store of the view and 15,704 in the
model. A user who reads a long transcript upward with the keys holds every page that they read,
until the freeze ends.

Suggested fix: let each settle of the copy (or each fit of the view while frozen) be a cycle of
the copy: raise its cycle number before it lays, so that `trim` drops the rows that no recent
cycle used; or count the rows of the copy in the limit of the thread. Add a test that pages up
1,500 times with the keys in the transcript and asserts that the copy holds at most
`SPARE_ROWS` plus the rows of the window.

### W53X-2: the read that lays an item

`Shown::rows_of` returns `Cow::Owned(item_inked(..))` for an item without rows, and `text`,
`window`, `around`, `block_at`, `step_at`, `last_text` and `marked` (through `text`) call it per
row. The design note of W5.3 states it ("laid for that read only"). In the probes, after a frame
message the window of each draw was laid, so the draws laid 0 items; but a draw before the frame
message (the driver's `draw_alone`, `tests/transcript_frames.rs`), a row read outside the laid
window, or an item that the limit dropped takes the path, and its cost is the size of the item
times the rows read. VIEW-4 and its acceptance test `the_view_calls_no_renderer` ask the
opposite.

Suggested fix: in the view, give an item without rows its guessed count of empty rows (VIEW-7, a
placeholder), and keep the layout for one read only in the steps of `update` that read rows
outside the window (the copy of a selection settles first already); count such reads in `Work`
and assert 0 for the draws of the model tests.

### W53X-3: the slow test

`chat_state` formats `rows.texts()` of the whole thread of 200 items (7,158 rows), four times.
Each call lays the items that the model does not hold once per row (W53X-2): 6,924 layouts, 1.06
s in release, about 20 s in the unoptimized test profile. The type of the draw (`&App`) and
`the_models_of_the_core_hold_no_cell` already make a change by the draw impossible.

Suggested fix: compare the texts of the rows of the window and a screen around it, the `Debug`
of `Laid` (cheap) and the cursor, the selection and the frozen rows; or read each row through one
layout per item. The test then takes about one second.

### W53X-4: the driver and the loop

`Driver::draw_at` runs `fit::fit` before the draw (`src/runtime/driver.rs:146`); the loop sends
`Msg::Frame`, which runs `fit_shown` only while `app.unfit`. The screens agree in all scripts of
this review, but a defect of `fit_shown` (for example the mutations M9 and M11 below) is invisible
to the tests that draw with the driver. `tests/driver_draw.rs` sends the frame message also for its
`Do::Frame` steps, where the loop draws an animation frame with no message (VIEW-10).

The mutation M18, which removes the frame message from the loop of the program, passes all
tests.

Suggested fix: let `Driver::draw_at` send `Msg::Frame` as the loop does before it runs the
corrections of a test, let `loop_draw` of `tests/driver_draw.rs` skip the frame message for
`Do::Frame`, and test that `src/tui/frame.rs` sends the frame message before a draw after messages
and none before the frame of an animation.

### W53X-5: no requirement for the frame message

Missing text, for the user to decide: an event requirement in `messages.md` or `view.md`, for
example "When the runtime draws after messages, it shall first send the frame message, and
`update` shall lay the window of the thread that the chat shows in it; the frame of an animation
shall send none (VIEW-10)", with an acceptance test (the existing
`the_frame_after_an_event_lays_the_window_of_the_thread` fits it). MSG-1 then also needs the kind
"the runtime draws" in its list, and a note that a replayed log holds the frame messages (the
counts of a frozen transcript depend on their number; the screens do not).

### W53X-6: the limit across threads

The old store had one limit for all threads (`the_cache_keeps_other_threads_within_a_limit`). The
model keeps a limit per thread, and only the cycles of a thread (`Laid::fit`, `Laid::settle`)
trim it, so each thread that the chat showed keeps up to `SPARE_ROWS` rows while another one
shows. This is from the code; the probe `probe_two_threads` did not reach a second shown thread
(a pin through the view message alone did not show it), so no number is measured.

Suggested fix: on a fit of another thread, trim the threads that do not show to the rows of their
last window (or to none), and port the test with two threads.

### W53X-7: mutations that no test sees

The mutations M15, M18, M19, M20, M23 and M24 of the table above pass all 2,109 tests. M19
makes a run that runs show `0 s` on the screen, and M20 puts the hit of a chip of a message on the
row above or below the chip; no test looks at the drawn clock of a running step, at the hits of
the chips of a message against their drawn row, or at the loop of `src/tui` (M18 removes the fix
of W52X-9 from the program, and only the tests that send the frame message themselves keep it).
M23 is hidden by the read that lays (W53X-2).

Suggested fix: add tests that draw through the driver (with W53X-4) and assert the time of a
running step on the screen at two times, the cell under each hit of a message chip, the command
of `block_at` on the row after a block, the rows of the session view that waits with the read
that lays turned off or counted, and a frame of `src/tui/frame.rs` that sends `Msg::Frame` (a
unit test of `draw` with a test backend).

### W53X-8: the slow test of the window

`cost` builds the reference with `reference(&app, ..)`, a render of every item of the thread, for
400 and for 2,000 items, and compares only the last screen with it. Timed inside the test: 5.0 s
and 21.7 s for the two references, 1.2 s for the first tick, under 0.1 s for the rest.

Suggested fix: compare the screen with the render of the items of the window only (each item
renders alone at a width, as `the_rows_of_the_model_are_a_render_of_each_item` checks), or build
the reference only for the thread of 400 items and keep the thread of 2,000 for the counts of the
work.

### W53X-9: the correction after a step alone

`Driver::alone` sets `touched`, and the next `draw_at` runs `settle_at` (a full fit and the
waiting commands) before the draw. No test fails without it (mutation N7): the 15 calls of
`alone` and `arrange` in the tests either send a message before the draw, which does the commands
and the fit, or draw nothing that the fit changes.

Suggested fix: a driver test that opens a file with `alone` and then draws, and asserts the screen
of the opened file (LAYOUT-3); or, if no test can need it, let `draw_at` leave a step alone as it
is and say so in its comment.

## Tests of the port (item 5)

The commit drops 31 test names and adds 17 (some names were in two files at the parent). Most dropped names test the old path (the store, the
quiet draw, `Part`), and their behavior has a successor in `laid_tests.rs`, `laid_event_tests.rs`,
`shown_tests.rs`, `frozen_tests.rs` or `thread_model_tests.rs`. Without a successor:
`the_cache_keeps_other_threads_within_a_limit` (W53X-6), `an_event_of_the_agent_copies_no_list_of_items`
(no copy of the list of items after an event; `Frozen::of` copies the entries of `Laid` at each
freeze, which is not tested for its cost), `a_running_step_keeps_its_time_after_a_resumed_session`
(the clock after an item in front; see the mutations).

Mutations (`/tmp/critic-w53/mutate.py`, each against the whole `cargo nextest run`): 24, of
which 17 fail a test and 7 pass all tests.

| Mutation | Result |
| -------- | ------ |
| M1, M2 `window` keeps the shell blocks, or the chips, of rows outside the window | caught (`the_rows_of_the_model_are_a_render_of_each_item`) |
| M3 `window` gives a step the item before it | caught (5 tests) |
| M4 `window` drops the empty row after an item | caught (many) |
| M5 the clock is not filled into its row; M6 the clock of a run that ended runs on | caught (`the_clock_of_a_run_shows_at_the_read`, `a_running_step_shows_the_time_of_now`) |
| M7 `Frozen::update` tells no move; M8 it lays nothing | caught |
| M9 `fit_shown` settles no window; M10 no cycle while frozen; M11 the frame message does nothing | caught (`the_frame_after_an_event_lays_the_window_of_the_thread`, `a_stream_shows_while_the_transcript_has_the_keys`, `driver_draw`) |
| M12 `ViewMsg::Keep` keeps nothing | caught (`the_cursor_keeps_its_text_through_events_that_move_its_rows`) |
| M14 `new_below` is 0 | caught |
| M16 `step_at` finds the step one row lower | caught |
| M17 a read lays at another width | caught |
| M21 a freeze copies no rows | caught (two tests hang) |
| M22 the cursor reads the live rows while frozen | caught |
| M13 `settle_window` leaves out the rows after the items | passes: equivalent, the window of `around` has a screen of margin |
| M15 `block_at` finds a shell block one row below its end | passes (W53X-7) |
| M18 the runtime sends no frame message (`src/tui/frame.rs`) | passes (W53X-4, W53X-7) |
| M19 the draw gives the clocks no time (`chat_view.rs`, `drawn`) | passes (W53X-7) |
| M20 the hit map puts the chips of the transcript one row off (`ui/chat.rs`) | passes (W53X-7) |
| M23 `settle_tail` lays nothing (the session view that waits) | passes: the read lays the rows (W53X-2) |
| M24 the draw leaves out the rows that came above (`start_rows`) | passes (W53X-7) |

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W53X-1 | 61ec5730: each fit of the view is a cycle of the frozen copy (`FrozenMsg::Cycle`, `Laid::next_cycle`); test `the_frozen_rows_keep_the_limit_of_memory` | a critic with a new context that did not write the fix | accepted | Release probe, 5,000 items, 1,500 pages up with the keys in the transcript: the copy holds 12,065 / 15,535 / 10,556 rows at pages 500 / 1,000 / 1,500 (was 20,362 / 40,642 / 60,922; limit 16,384), 2,852 ms, longest page 4.9 ms (af215caa: 2,851 ms). Mutations N1 (no cycle) and N5 (`next_cycle` does nothing) fail the test. |
| W53X-2 | 61ec5730: `Shown` reads of the view (`drawn`) lay nothing and give an item with no rows the empty rows of its count; the reads of the steps of `update` (`laying`) lay for the read | a critic with a new context that did not write the fix | accepted | Empty rows are the placeholder of VIEW-7. A counter of the reads of the view that found no rows counted 0 in every draw of the 6 scripts of the review, drawn as the loop and as the driver (2 x 6 dumps equal frame by frame to af215caa, with styles, cursor and hits), and 0 in 200 switches between two threads. In the loop each draw after messages follows `Frame`, and the window and a screen around it are laid; a frame of an animation follows no change of the items. So a user sees no empty row in these paths. Mutation N3 (the view lays) fails three tests. |
| W53X-3 | 61ec5730: `chat_state` reads the rows of the window and a screen around it | a critic with a new context that did not write the fix | accepted | 1.4 s alone (was 78 to 80 s); the suite takes 41 s, set by W53X-8. |
| W53X-4 | 61ec5730: `Driver::draw_at` sends `Frame` after messages and runs no full fit; a step alone (`touched`) gets the corrections; `tests/driver_draw.rs` compares with a reference of a full fit | a critic with a new context that did not write the fix | accepted | Mutation N4 (no `Frame` in the driver) fails 7 tests; M9 and M11 (`fit_shown` settles nothing, the frame does nothing) now fail 13 and 18 tests. The `touched` path hides no defect of the loop: it follows only `alone` and `arrange` (15 calls in tests), whose changes the loop makes inside an input message, which runs the full fit; but no test needs it (W53X-9). `Driver::step` (`agent_msg`, `transcript`) still runs the full fit at once, as before. N9 (a `Frame` before each draw of the driver, also for an animation) passes all tests; it changes no screen, since a frame with no change lays nothing. |
| W53X-5 | - | - | - | Answered by the user with MSG-8 in `docs/zendo/internals/messages.md`. |
| W53X-6 | 61ec5730: on a fit of the thread that the chat shows, every other thread drops its rows and keeps their counts (`Laid::hide`); test `the_threads_shown_in_turn_keep_one_limit_of_memory` | a critic with a new context that did not write the fix | accepted | Release probe, two threads of 2,000 items, 100 switches with a tick, the frame and a draw: 162 ms, longest 2.3 ms, most rows held 130 (scrolled to the top: 215 ms, longest 10.0 ms, 376 rows); without `hide`: 148 ms / 158 ms, 4,814 / 5,724 rows. A switch back costs about 0.1 to 0.6 ms more: the window is laid again. Mutations N2 and N8 fail the test. |
| W53X-7 | 61ec5730: tests of the clock at the draw, the chip hits, `block_at`, the session view that waits, `start_rows`, and the frame of `src/tui/frame.rs` (generic `frame`) | a critic with a new context that did not write the fix | accepted | All 24 mutations of the review rerun at 61ec5730 against the whole suite: 23 fail a test (M15, M18, M19, M20, M23, M24 each one new test), M13 passes (equivalent). Of 9 new mutations of the fix, 7 fail a test; N7 (W53X-9) and N9 (equivalent) pass. Log: `/tmp/critic-w53/mutations2.log`. |
| W53X-8 | 765cde15: the slow test compares the screen with `reference_from(.., window.start)`, a render of the items of the window only (`src/core/ui/thread_tests.rs`) | a critic with a new context that did not write the fix | accepted | Alone in the dev profile: 1.2 s (with `reference`, the same tree: 27.0 to 28.5 s); the suite 37.7 s. The rows of `reference_from` are the end of `reference` by construction: each item renders alone, the items before `from` move only the base row, and `part` and `from_row` compare both windows from their first row, so the test compares the same rows, blocks, steps and chips as before. That screen (printed) is items 381..400 and 1,981..2,000, 19 short messages of the agent, with no block, step or chip, before the fix and now. A defect in an item before the window passed the old variant too: a model that adds a row to each user message, or drops the steps of a run of tools (both only before the window), passes both variants and fails 12 and 7 other tests (`the_rows_of_the_model_are_a_render_of_each_item` among them); a model that drops the last row of each agent message fails both variants. |
| W53X-9 | 765cde15: `tests/driver_draw.rs::a_step_alone_gets_the_full_fit_before_the_draw` | a critic with a new context that did not write the fix | accepted | With `settle_at` removed from the `touched` path of `Driver::draw_at` (N7), the test fails at "the frame after a step alone"; it also asserts that the frame of the full fit shows the opened file. Its folders are removed at the setup (`common::repo`) and have names of their own. |

## Checks run

In the worktree `.worktrees/critic-s0-w52`, with a target folder of its own.

- At af215caa, clean: `cargo clippy --all-targets -- -D warnings`: no warning;
  `cargo nextest run`: 2,109 passed, 6 skipped (`a_draw_leaves_the_model_of_the_chat_as_it_was`
  80 s); `cargo test --doc`: 0 tests, ok.
- `cargo test --test core_update --test core_source --test ink_source`: 28 passed; the lists of the
  ratchets printed with a baseline set too high.
- `DUMP_OUT=<dir> cargo test --test critic_w53_dump` at a538d776 and af215caa (script
  `/tmp/critic-w53/run_both.sh`, compare `/tmp/critic-w53/steps.py`); twice at af215caa: equal
  but for addresses of functions in the labels.
- `cargo test --release --lib cost_probe -- --ignored --nocapture --test-threads 1` and
  `cargo test --release --lib thread_probe -- --ignored --nocapture` at both commits
  (`/tmp/critic-w53/run_cost.sh`, output `/tmp/critic-w53/cost1.log`).
- `cargo test --release --lib critic_probe -- --ignored --nocapture` at af215caa (frozen memory,
  the slow test, the moments of the frame, a background thread).
- 24 mutations with `/tmp/critic-w53/mutate.py`, each against the whole `cargo nextest run`
  (`/tmp/critic-w53/mutations.log`); tests that hung under a mutation (M21, M22) were stopped
  after 4 minutes and count as caught.
- Fix review of 61ec5730, in the same worktree with a clean target folder:
  `cargo clippy --all-targets -- -D warnings`: no warning; `cargo nextest run`: 2,117 passed, 6
  skipped, 41 s; `cargo test --doc`: 0 tests, ok. The dump probe (`critic_w53_count.rs` with a
  counter of the empty reads of the view, copy `/tmp/critic-w53/c2_critic_w53_count.rs`, dumps
  `/tmp/critic-w53/c2-new`) against the dumps of af215caa (`r7-new`); the release cost probe with a
  probe of 100 switches between two threads (`/tmp/critic-w53/c2_cost_probe_tests.rs`); 33
  mutations with `/tmp/critic-w53/mutate2.py` (`mutations2.log`; under M21 the suite ran 850 s and 41
  tests failed); `thread_probe` in release: a key with fit and draw 2.80 ms, a streamed
  chunk 0.57 ms, an agent event 0.34 ms, the longest replay batch 6.30 ms (af215caa: 2.72, 0.56,
  0.34, 6.07 ms).

The probes of the review: `tests/critic_w53_dump.rs`, `tests/critic_w53_count.rs`,
`src/core/ui/thread_critic_probe_tests.rs`, `src/core/ui/thread_cost_probe_tests.rs`, and the
counters `READ_LAYS` (`shown.rs`) and `frozen_held` (`chat_view.rs`, `frozen.rs`). The worktree
was cleaned for the fix review; copies are in `/tmp/critic-w53/` (the probe edits of the fix
review: `c2-probe-state.patch`).

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
