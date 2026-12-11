---
status: "draft"
revision: "1"
date: "2026-12-11"
parent: "panes.md"
prev: "transcript-selection.md"
next: "keymap.md"
level: "how the view of the chat transcript follows new output: the scroll to the end, its speed, and what stops it"
note: "From issue #153 and the decision of the user on 2026-12-10: the view at the end does not jump past rows that the user has not read; it drives to the end like a car. The values come from the timing skill .skills/ui-timing. Waits for the review of the user."
---

# The transcript follows new output

Parent: [Panes](panes.md). Previous: [Selection in the transcript](transcript-selection.md).
Next: [Keys, hints and help](keymap.md).

## The scroll to the end

A view at the end of the thread does not jump to new output: a jump takes away rows before the user
reads them, and the user loses their place (issue #153). The view keeps its rows, then drives to
the end like a car (User, 2026-12-10):

- It starts at one row each 200 ms, so that the first step is a move that the eye sees, not a
  jump: 200 ms is the slow end of one cycle of perception (Card, Moran and Newell 1983).
- Its speed grows toward the speed that closes the gap in about 1 s (Card, Robertson and Mackinlay
  1991; Nielsen 1993). An impedance keeps the speed from more than doubling in each 200 ms. It has
  no top speed: one frame moves as many rows as the speed gives, also through a long text.
- When one screen is left, it brakes like a car that stops: a constant deceleration stops it on
  the last row, never slower than one row each 200 ms.
- New rows during the scroll lengthen the gap; the speed and the brake follow it.

**When the view jumps.** A view at the end or in the scroll shows the end at once after a question
of the user, when the pane shows the transcript again, and during a replay of its history; another
thread or width, and a pane of no rows, end the scroll (PANES-66, PANES-67).

Only a timer message moves the scroll, over counted rows; its speed comes from counted rows and
from guesses by the texts alone (PANES-65). So the screen does not depend on when the fits run
(LAYOUT-3), a click reaches the row that shows, and a step lays a few screens at most (BUDGET-1).

**What stops it.** A scroll of the transcript, a click or a drag in it, its keys, and a chat pane
that closes stop the scroll; the view keeps its rows (PANES-58). Frozen rows do not scroll
(PANES-51).

## Architecturally significant requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| PANES-60 | Event   | When rows come below a view at the end of the thread whose rows are not frozen, the system shall keep the rows of the view, and shall then scroll the view to the end over more than one frame. | User, 2026-12-10 |
| PANES-61 | Event   | When the user scrolls the transcript, clicks or drags in it, or gives it the keys, or the chat pane closes, during the scroll of PANES-60, the system shall stop that scroll, and the view shall keep its rows. | User, 2026-12-10 |

### Acceptance tests

**`a_long_output_scrolls_to_the_end_over_time`** (unit test; verifies PANES-60)

- Given a view of 20 rows at the end of a thread of 100 rows.
- When 60 rows come at once, and the time goes on.
- Then the first frame shows the same rows, no row moves in the first 150 ms, and the view then
  reaches the end in steps.

**`single_rows_between_fits_keep_the_view`** (unit test; verifies PANES-60)

- Given a view at the end of a thread.
- When ten rows come one by one, with no fit between them, and then a fit.
- Then each draw and the fit show the same rows, and the timers then scroll the view to the end,
  never back.

**`a_replay_or_the_end_action_shows_the_end_at_once`** (unit test; verifies PANES-66)

- Given a view at the end of a thread of 100 rows.
- When the user sends a question, a replay of the history comes, or the pane showed no
  transcript, and then 180 rows come, with and without fits between them.
- Then each draw and each fit show the end, and no scroll starts.

**`a_scroll_of_the_user_stops_the_scroll_to_the_end`** and
**`a_click_or_a_closed_pane_stops_the_scroll_to_the_end`** (unit tests; verify PANES-61)

- Given a view that scrolls to the end after 60 new rows.
- When the user turns the wheel up by 3 rows, clicks, drags, or closes the chat pane.
- Then the scroll stops, and the view keeps its rows while the time goes on.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| PANES-62 | Ubiquitous | The scroll of PANES-60 shall start at one row each 200 ms and shall at most double its speed in each 200 ms. | User, 2026-12-10; Card, Moran and Newell 1983 |
| PANES-63 | State      | While the scroll of PANES-60 is more than one screen from the end, the system shall move the view toward the speed that closes the gap in 1 s, with no top speed. | User, 2026-12-10; Card, Robertson and Mackinlay 1991; Nielsen 1993 |
| PANES-64 | State      | While the scroll of PANES-60 is one screen or less from the end, the system shall slow the view with a constant deceleration that stops it on the last row, and never slower than one row each 200 ms. | User, 2026-12-10 |
| PANES-65 | Ubiquitous | The model shall hold the scroll of PANES-60, shall move it only at a timer message and only over counted rows, shall take its speed from counted rows and from guesses by the texts alone, and shall ask for a timer message at the time of its next row. | VIEW-9, VIEW-11, LAYOUT-3 |
| PANES-66 | Event      | When the user sends a question, the chat pane shows the transcript again, or a replay of the history of the thread comes, while the view is at the end or in the scroll of PANES-60, the system shall show the end of the thread at once, with no scroll. | Design |
| PANES-67 | Event      | When the chat pane shows another thread or width during the scroll of PANES-60, the system shall end that scroll and show the end of the thread. | Design |

Tests that verify detailed requirements: `the_scroll_to_the_end_starts_slow_and_speeds_up`
(PANES-62, PANES-63), `the_scroll_to_the_end_brakes_on_the_last_screen` (PANES-64),
`one_new_row_comes_in_by_the_scroll`, `the_scroll_to_the_end_asks_for_a_timer`,
`a_long_answer_scrolls_to_the_end_at_its_wakes`, `single_rows_and_bursts_under_a_stream` and
`a_burst_of_items_under_a_stream`, `the_scroll_does_not_depend_on_the_counts_of_the_fits` and
`a_pane_of_no_rows_ends_the_scroll` (PANES-65), `a_replay_of_another_thread_leaves_the_scroll`,
`a_pane_away_during_the_scroll_shows_the_end_after` and
`a_pane_that_shows_the_transcript_again_shows_the_end` (PANES-66), `another_thread_ends_the_scroll_to_the_end` and
`another_thread_ends_the_scroll_to_the_end_of_the_old` (PANES-67).
