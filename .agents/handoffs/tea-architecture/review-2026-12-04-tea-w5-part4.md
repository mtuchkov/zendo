---
status: "completed"
date: "2026-12-04"
scope: "branch tea-architecture, plan item W5, step W5.4: 081c0c67 (parent 61ec5730)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W5.4, the core lays the rows after the items of a thread

The review covers 081c0c67. The core now lays the rows after the items of a chat thread with no
theme: the status line, the queue, the agent line, the text of an empty thread, "agent down" and
"starting" (`src/core/transcript/lay_after.rs`, `src/core/app/after.rs`). `ChatView` holds these
rows (`live.after`, `tail`), and the draw fills the places `Spin`, `Secs`, `Quiet` and `Key` from
the time of the frame and the keymap. The screens match the parent cell by cell, with styles, in
50,456 screens (14 states, 53 widths from 40 to 200, two themes and keymaps, 17 draws over times
from 0 s to 3 days). A draw changes nothing in the model, and the frame wait is unchanged. The
review found no defect in the code. It found four gaps in the tests, where a mutation passes the
whole suite, one duplicated rule, and the cause of the slow test, which this commit did not make
slower.

## Scope

Reviewed: the diff of 081c0c67 in `src/core/transcript/lay_after.rs`, `lay.rs`,
`src/core/app/after.rs`, `chat_view.rs`, `chat_view_msg.rs`, `fit_chat.rs`, `frozen.rs`,
`shown.rs`, `src/text/ink.rs`, `src/core/terms_io/terminals.rs`, `src/core/ui/chat.rs`,
`chat_plan.rs`, `cli.rs`, `thread.rs`, `thread_chips.rs`, the removed `steps.rs`, the changed tests
and `tests/ink_source.rs`. The review checked them against MODEL-7, VIEW-1, VIEW-8, VIEW-9,
VIEW-10, MSG-8, KEYMAP-11, ACT-1, ACT-2, SESSIONS-20, HANDOFF-1 and `AGENTS.md`.

Not reviewed: the real loop in a terminal. Its frame was reproduced in the tests as
`src/tui/frame.rs` makes it (`Msg::Frame`, then the draw). The review did not check more than one
agent session in the chat; the row of the session reads only the session of the chat, and its code
is the same for each index.

## What was checked and held

- Screens (item 1). A probe module that is not committed (`/tmp/s0c3/critic_dump.rs`) builds the
  model at a fixed start time, so the spinner of the session turns from that time. It writes each
  cell with its symbol, foreground, background and modifiers. The states are: an empty thread; an
  empty thread with a session that works; idle; working; a turn with two running tools and a path
  wider than the pane; asking, with the session waiting; a queue with a chip and a long question;
  agent down with a long reason; starting; the session view that waits, with items and a queue and
  with no item; the session works; the session waits; and frozen rows (the transcript has the
  keys). The probe draws each state at terminal widths 40 to 80 in steps of 1 and 90 to 200 in
  steps of 10. It draws once with the default chat pane (about 40 columns) and once with a chat
  pane 4 columns narrower than the screen. It uses theme 0 with the default keys and theme 1 with
  `handoff = ctrl-alt-shift-pagedown`. The times are 0, 0.3, 0.6, 0.9, 1, 59.999, 60, 61,
  3,599.999, 3,600, 3,601 s and 3 days. Each time is drawn as an animation frame (no message), and
  every third time also after `Msg::Frame`; at the end comes a `Tick` 3 days later. Both runs at
  the parent and at the commit are byte-equal: 2 × 25,228 screens. A spinner or a key name at the
  last column is clipped at the edge of the pane, as before. No row with a place wraps, before or
  now: the status row, the session row and "starting" were single lines at the parent too, so a
  row wider than the pane is clipped at both commits in the same cells.
- VIEW-8, VIEW-9, VIEW-10 (item 2). `wake::frame_wait` and `next_wake` did not change, and they
  read the state of the model, not the rows: a frame every 250 ms while a turn, a session that
  works or "starting" moves, and none when nothing moves. The model keeps `Place::Spin(start)` and
  `Secs`/`Quiet` starts. The two spinners with no start show a fixed phase: the session spinner
  with no `born` (SPIN[0]) and "starting" with no edit (the phase of `Duration::MAX`). At the
  parent they were fixed too: `Terminals::since` gave `Duration::ZERO` with no `born`, and
  `Pass::idle` gave `Duration::MAX` with no edit. So no animation was lost. In a real run `born` is
  always set (`Terminals::of_run`).
- VIEW-1, KEYMAP-11 (item 3). The draw takes `&App`. `Shown::keyed` and `after_row` read
  `app.keys` and fill a copy of the row. `ChatView` gets rows and names only through
  `ViewMsg::After` and `ViewMsg::Tail` in the fit. No new code names a key: the places name the
  action `handoff`, and `key_literals` of `tests/core_source.rs` passes.
- When the rows are laid (item 4). They are laid in each full fit (`fit_view` for the pane and
  `fit_chat` for the session view that waits), and in `fit_shown` on `Msg::Frame` after events
  that skipped the fit. The loop sends `Frame` before each draw that follows messages
  (`src/tui/frame.rs:52`), and so does the test driver (`driver.rs:154`). So an end of a turn or a
  change of the session state shows at the next frame, as the parent showed it. A change of the
  keymap comes with a message, and the fit after it lays the rows and the copied names again. The
  draw reads the keymap itself in every case. The fit and the draw both use `Pass::Screen`.
- Frozen rows. `Kept::of` copies `Live` with its rows, names and time, so a freeze shows the
  places at the time of the freeze, as the frozen lines did.

## Findings

| ID      | Severity | Location                                      | Finding                                                                                                                     | Requirement           | Outcome |
| ------- | -------- | --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | --------------------- | ------- |
| W54X-1  | low      | `src/core/app/fit_chat.rs:132`                | No test fails when `Frame` does not lay the rows after the items of the session view that waits.                            | HANDOFF-1, MSG-8      | fixed (765cde15) |
| W54X-2  | low      | `src/core/app/after.rs:48`                    | No test covers a keymap with no key for `handoff`: a row that always has the key place passes the suite.                    | KEYMAP-11, SESSIONS-20 | fixed (765cde15) |
| W54X-3  | low      | `src/core/app/after.rs:49`, `after.rs:29`     | No test fails when the session spinner or the "starting" spinner stops turning.                                             | VIEW-8                | fixed (765cde15) |
| W54X-4  | low      | `src/core/transcript/lay_after.rs:56`         | The limits of ACT-2 are not pinned: `>` for `>=` at 60 s passes the suite, and a rounding of the minutes passes the unit tests. | ACT-2                 | fixed (765cde15) |
| W54X-5  | low      | `src/core/transcript/lay_after.rs:66`         | `status` writes again the rule of `Thread::asking` (`src/core/app/questions.rs:9`).                                         | -                     | fixed (765cde15) |
| W54X-6  | low      | `src/core/ui/thread_model_tests.rs:120`       | The slow test spends 95% of its time in its oracle, a full render of 2,400 items. The cost was there at the parent.         | -                     | fixed (765cde15) |

Mutations (item 5). Each one was run against `cargo nextest run --lib`. Those that passed were
also run against the integration tests.

| Mutation                                                        | Tests that fail                                                                                   |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| spinner period 300 → 250 ms; two phases swapped                 | `a_place_shows_its_phase_at_the_time_of_the_draw`, the golden `the_look_of_the_rows_after_the_items_is_written_out`, `a_draw_changes_nothing_with_a_running_turn` |
| seconds + 1                                                     | `a_place_shows_its_phase…`, `a_draw_changes_nothing…`                                             |
| "no news" at `> 60 s` instead of `>= 60 s`                      | none (W54X-4)                                                                                     |
| minutes rounded (`(s + 30) / 60`)                               | only the integration test `activity::a_quiet_turn_shows_the_time_since_the_last_update` (W54X-4)   |
| key place always empty                                          | `a_place_of_a_key_shows…`, `a_copy_of_the_agent_line_has_the_name_of_its_key`, `a_draw_changes_nothing…` |
| each place one column to the left                               | 5 tests, the golden test among them                                                               |
| `ViewMsg::Tail` ignored                                         | `the_tail_is_the_end_of_the_rows`                                                                 |
| the names of the keys not kept for the copy                     | `a_copy_of_the_agent_line_has_the_name_of_its_key`                                                |
| "starting" with no edit at phase 0                              | the golden test                                                                                   |
| a place in the ink of the next piece (`rposition`)              | two tests of `text::ink`                                                                          |
| `Frame` does not lay the rows after the items of the pane       | `the_screens_of_replayed_questions_with_context_are_the_whole_render`                             |
| "waits for your answer" inverted                                | the golden test                                                                                   |
| places filled in forward order                                  | `the_rows_of_a_turn_keep_their_count_at_each_time`, `a_draw_changes_nothing…`                     |
| the key place set with no key in the keymap                     | none (W54X-2)                                                                                     |
| "starting" spinner not from the last edit                       | none (W54X-3)                                                                                     |
| session spinner not from `born`                                 | none (W54X-3)                                                                                     |
| `Frame` does not lay the rows after the items of the session view that waits | none (W54X-1)                                                                        |

### W54X-1: the rows after the items of the session view that waits at `Frame`

Suppose an event of the agent changes no layout while the session view that waits shows, for
example a question that joins the queue or a change of the session state. The step then skips the
fit, and only `fit_shown` (`fit_chat.rs:132`) lays `ChatView::tail` again. If that call is removed,
the whole suite still passes. `the_session_view_that_waits_shows_the_rows_of_its_items` checks only
the items, and `the_tail_is_the_end_of_the_rows` sends `ViewMsg::Tail` by hand.

Suggested fix: in the test of the session view that waits, add a question to the queue (or change
the session state) with an event, send `Frame`, draw, and assert that the row shows.

### W54X-2: a keymap with no key for `handoff`

`session_row` sets the key place only when the keymap has a key for `handoff`. With the place set
anyway, the row reads "… is idle ·  shows it", and no test fails.

Suggested fix: add a case to `a_copy_of_the_agent_line_has_the_name_of_its_key`, or a new test,
with `[chat] handoff = []`. Assert that the screen and the copy show "the command line is idle"
with no " · … shows it".

### W54X-3: the spinners that do not start with the turn

The test of the draw at four times checks only "the command line works " and the key. The golden
test lays the rows with a start but never fills them. So a session spinner that stays at its
first phase passes, and so does a "starting" spinner.

Suggested fix: in `a_draw_changes_nothing_with_a_running_turn`, build the model at a known start
(as `new::init` with its `at`) and assert the phase of the session spinner at two times 300 ms
apart. Add a check that "starting" fills `Place::Spin(last_edit)`, or one screen of it at two
times.

### W54X-4: the limits of "no news"

`fill` is tested at 59,999 ms and 125,000 ms only. The change of `>=` to `>` at exactly 60 s
passes the whole suite. A rounding of the minutes is caught only by an integration test.

Suggested fix: add 60,000 ms (" · no news for 1 min") and 119,999 ms ("1 min") to
`a_place_shows_its_phase_at_the_time_of_the_draw`.

### W54X-5: the rule "the agent asks" in two places

The parent called `th.asking()`. `status` now writes `last_question` and `!a.done` again. If the
two copies drift, the status line and the question of the agent can disagree.

Suggested fix: call `th.asking().is_some()`. If the module order forbids that, move `asking` next
to `Thread` in `src/core/transcript`.

### W54X-6: the time of `update_lays_the_window_of_the_chat_in_the_model`

Run alone in the dev profile, the test takes 27.0 to 27.5 s at the parent and 27.9 to 28.4 s at
the commit. In the suite it takes 44 to 57 s, because it shares the CPU with the other tests. A
timer in the test shows where the time goes. The call to `reference` takes 4.8 s for 400 items and
20.8 s for 2,000 items: it renders every item, with the syntax colors of 500 code fences, in a
build with no optimization. `long_app` and the steps take 1.2 s together. This commit changed only
the helper that counts the rows after the items, which costs nothing.

Suggested fix: compare the window with a render of only the items that the window shows. Each
item renders alone, so the end of the full render is the render of the last items. Or measure the
work at 400 and 2,000 items and compare the screen only at 400.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W54X-1 | 765cde15: `the_session_view_that_waits_shows_the_status_of_the_turn` | a critic with a new context that did not write the fix | accepted | With `lay_after` removed from the `Tail` arm of `fit_shown`, the test fails at "the step runs". It asserts that the session view waits (`Base::Hold`) and that the screen shows "running make" after `Frame`. That the tool event skipped the fit is not asserted, but the mutation shows it: a full fit would lay the row without `fit_shown`. |
| W54X-2 | 765cde15: `src/core/app/after_tests.rs::the_row_of_the_session_names_no_key_that_the_keymap_lacks` | a critic with a new context that did not write the fix | accepted | With the key place set for any keymap, the test fails. It checks the row that the draw and the copy read ("the command line is idle", no place), not a screen; the default keymap has the place. |
| W54X-3 | 765cde15: `the_spinner_of_the_session_turns_since_zendo_started`, `the_spinner_of_the_start_of_the_agent_turns_since_the_last_edit` | a critic with a new context that did not write the fix | accepted | The session spinner with no `born` and "starting" with no last edit each fail their test. The tests pin the place (`Place::Spin(born)`, `Place::Spin(edit)`); that a place turns is pinned by `a_place_shows_its_phase_at_the_time_of_the_draw`. |
| W54X-4 | 765cde15: `a_place_shows_its_phase_at_the_time_of_the_draw` checks 60,000 and 119,999 ms | a critic with a new context that did not write the fix | accepted | `>` for `>=` at 60 s and the minutes rounded (`(s + 30) / 60`) each fail the unit test. |
| W54X-5 | 765cde15: `Thread::asking` in `src/core/transcript/thread.rs`; `lay_after::status` calls it | a critic with a new context that did not write the fix | accepted | `status`, `board.rs` and the tests use the one rule. `asking` with no `!a.done` fails `the_question_of_the_agent_takes_the_choices_of_the_user`; the status inverted fails 6 tests. `transcript_ask::choose` keeps its own mutable form of the rule (`waits`), as at the parent; it changes the item, so it cannot take `asking`. |
| W54X-6 | 765cde15: as W53X-8 of `2026-12-04-tea-w5-part3` | a critic with a new context that did not write the fix | accepted | 27 s → 1.2 s alone; the test compares the same screen as before (see W53X-8 there): 19 short agent messages, which hold no block, step or chip. |

## Checks run

- At 081c0c67: `cargo clippy --all-targets -- -D warnings` passed.
  `cargo nextest run --no-fail-fast` ran 2,123 tests: 2,123 passed and 6 were skipped.
  `cargo test --doc` passed.
- The screen dump at 61ec5730 and at 081c0c67, in two runs (default chat pane, and a wide chat
  pane): byte-equal (153 MB per run).
- 18 mutations against `cargo nextest run --lib`. The 6 that passed were also run against
  `cargo nextest run -E "not kind(lib)"`: 5 still passed, and the rounding of the minutes failed
  one test.
- `update_lays_the_window_of_the_chat_in_the_model` was run alone twice at each commit, and once
  with a timer in the test (not committed).
- Fix review of 765cde15, in `.worktrees/critic-s0-w54` with a target folder of its own:
  `cargo clippy --all-targets -- -D warnings`: no warning; `cargo nextest run`: 2,128 passed, 6
  skipped, 37.7 s; `cargo test --doc`: 0 tests, ok. Nine mutations of the findings, each against
  the tests that the fix names (`/tmp/s0-critic3/mutate.py`, log `mutations.log`): all fail.
  `update_lays_the_window_of_the_chat_in_the_model` with `reference_from` and with `reference`,
  under three mutations of the model (`/tmp/s0-critic3/slow_test.py`, log `slow_test.log`).

## Measurements of W5.5

Release builds of 151d60aa (before W5.2; it holds W5.1, the renderers that give inks) and of
765cde15 (after W5), in turn, in the same worktree. Each commit ran its own
`thread_probe_of_a_long_transcript` twice, and twice a probe that is not committed
(`/tmp/s0-critic3/w55_probe_tests.rs`, the same at both commits; at 151d60aa with no `Frame`,
which did not exist): 1,000 chunks into one message that grows to 96 KB with a frame and a draw
each 100 chunks, and a fold of the run of tools at item 1 of 50,000 items with a tick and a draw,
10 times; each case twice per run. Load average 12 to 14 on 64 cores (`/tmp/s0-critic3/w55.log`).
A value is the range of the runs.

| Step (5,000 items, 160 × 48)                          | 151d60aa         | 765cde15          | Change            |
| ----------------------------------------------------- | ---------------- | ----------------- | ----------------- |
| first draw (after W5: first cycle + draw)             | 5.86 to 5.95 ms  | 5.02 to 5.19 ms   | faster            |
| new width + fit + draw                                | 3.57 to 3.89 ms  | 2.84 to 3.00 ms   | faster            |
| width back + fit + draw                               | 1.43 to 1.55 ms  | 2.12 to 2.30 ms   | +0.7 ms (+50%)    |
| key after the width back                              | 1.44 to 1.52 ms  | 1.61 to 1.70 ms   | +0.2 ms           |
| streamed chunk + draw                                 | 1.77 to 1.87 ms  | 0.58 to 0.62 ms   | faster            |
| key + fit + draw                                      | 2.61 to 2.74 ms  | 2.84 to 2.87 ms   | +0.2 ms (+7%)     |
| page up + draw                                        | 1.51 to 1.52 ms  | 1.48 to 1.54 ms   | equal             |
| agent event + draw (tool call, result, end of a turn) | 1.34 to 1.46 ms  | 0.32 to 0.38 ms   | faster            |
| replay of 5,000 in chunks of 256                      | 98.7 to 101.1 ms | 101.4 to 102.1 ms | equal             |
| the longest batch of the replay with its draw         | 5.15 to 5.26 ms  | 6.16 to 6.19 ms   | +1.0 ms (+18%)    |
| keys while counting: the longest cycle                | 2.11 to 2.21 ms (344 cycles) | 2.69 to 3.55 ms (353 cycles) | +0.6 to 1.3 ms |
| rows held by the drawn thread                         | 316 (410 by all; 607 after the width back) | 173 | fewer |
| 1,000 chunks to 96 KB, a draw each 100: total         | 65.0 to 69.9 ms  | 49.3 to 50.4 ms   | faster            |
| the same: the longest step (the frame and draw)       | 9.36 to 11.39 ms | 7.76 to 7.95 ms   | faster            |
| 10 chunks into 110 KB, a draw each (thread_probe)     | 145.3 to 157.5 ms | 106.2 to 107.5 ms | faster; 10.7 ms a cycle |
| fold at item 1 of 50,000, 10 times: total             | 109.5 to 132.6 ms | 14.4 to 15.3 ms  | 8 times faster    |
| the same: the longest cycle                           | 11.67 to 20.37 ms | 1.48 to 1.65 ms  | faster            |

Slower after W5: the width back (+0.7 ms: the model lays the window again, where the old cache
kept the rows of both widths), the longest batch of a replay (+1.0 ms), the longest key while the
counts arrive (+0.6 to 1.3 ms), and a key with fit and draw (+0.2 ms). Each is under BUDGET-1
(8 ms a cycle); the largest, a replay batch, is at 6.2 ms. Two cases were over BUDGET-1 before W5
and are under it now: the fold at item 1 of 50,000 (up to 20.4 ms, now 1.7 ms) and the frame of a
stream into a message of 96 KB (up to 11.4 ms, now 7.95 ms). A stream is still over BUDGET-1 when
the message is longer: a chunk and a draw into a message of 110 KB take 10.7 ms a cycle (14.5 to
15.7 ms before W5). The cost grows with the message that streams, before W5 and after it.
