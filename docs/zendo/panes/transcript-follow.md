---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "panes.md"
prev: "transcript-selection.md"
next: "keymap.md"
level: "how the view of the chat transcript follows new output: the scroll to the end, its speed, and what stops it"
note: "From issue #153 and the decision of the user on 2026-12-10: the view at the end does not jump past rows that the user has not read; it drives to the end like a car. The values come from the timing skill .skills/ui-timing. On 2026-12-11 the user chose that one new row comes in at the next timer message, so that the screen does not depend on the times of the fits. The user approved PANES-60 to PANES-68 on 2026-12-11. Implemented in zendo 0.152.4."
---

# The transcript follows new output

Parent: [Panes](panes.md). Previous: [Selection in the transcript](transcript-selection.md).
Next: [Keys, hints and help](keymap.md).

## The scroll to the end

A view at the end does not jump to new output: a jump takes away rows that the user has not read
(issue #153). One new row comes in at the next frame, as
a stream shows it. For more rows, the view keeps its rows, then drives to the end like a car (User,
2026-12-10):

- It starts at one row each 200 ms, the slow end of one cycle of perception, so the eye sees the
  first step move (Card, Moran and Newell 1983).
- Its speed grows toward the speed that closes the gap in about 1 s (Card, Robertson and Mackinlay
  1991; Nielsen 1993). An impedance keeps the speed from more than doubling in each 200 ms. It has
  no top speed, so it catches up with a long text.
- When one screen is left, it brakes like a car that stops: a constant deceleration stops it on
  the last row, never slower than one row each 200 ms.
- New rows lengthen the gap; the speed and the brake follow it.

**When the view jumps.** A question, a pane that shows the transcript again and a replay show the
end at once (PANES-66); another thread or width, or a pane of no rows, end the scroll (PANES-67).

The frames of the scroll, and a view at the end, do not depend on when the rows of the thread are
counted (PANES-65, PANES-68, LAYOUT-3), and a click reaches the row that shows.

**What stops it.** A scroll of the transcript, a click or a drag in it, its keys, and a chat pane
that closes stop the scroll; the view keeps its rows (PANES-61, PANES-58). Frozen rows do not scroll
(PANES-51).

## Architecturally significant requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| PANES-60 | Event   | When rows come below a view at the end of the thread whose rows are not frozen, the system shall keep the rows of the view in that frame; then it shall move the view by one row at the next frame for one row, and scroll the view to the end over more than one frame for more rows. | User, 2026-12-10, 2026-12-11 |
| PANES-61 | Event   | When the user scrolls the transcript, clicks or drags in it, or gives it the keys, or the chat pane closes, during the scroll of PANES-60, the system shall stop that scroll and keep the rows of the view. | User, 2026-12-10 |
| PANES-66 | Event   | When the user sends a question, the chat pane shows the transcript again, or a replay of the history of the thread comes, while the view is at the end or in the scroll of PANES-60, the system shall show the end of the thread at once, with no scroll. | Design |

### Acceptance tests

**`one_new_row_comes_in_at_the_next_timer`** (unit test; verifies PANES-60)

- Given a view at the end of a thread.
- When one row comes, and then two rows.
- Then the first frame keeps the rows, the one row shows at the next timer message, and the two rows
  wait for the scroll.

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
| PANES-62 | Ubiquitous | The system shall start the scroll of PANES-60 at one row each 200 ms, and shall at most double its speed in each 200 ms. | User, 2026-12-10; Card, Moran and Newell 1983 |
| PANES-63 | State      | While the scroll of PANES-60 is more than one screen from the end, the system shall move the view toward the speed that closes the gap in 1 s, with no top speed. | User, 2026-12-10; Card, Robertson and Mackinlay 1991; Nielsen 1993 |
| PANES-64 | State      | While the scroll of PANES-60 is one screen or less from the end, the system shall slow the view with a constant deceleration that stops it on the last row, and never slower than one row each 200 ms. | User, 2026-12-10 |
| PANES-65 | Ubiquitous | The system shall draw the same rows in each frame of the scroll of PANES-60, whatever the times at which the rows of the thread are counted, and shall draw each step of the scroll when its row is due, with no other event. | VIEW-9, VIEW-11, LAYOUT-3 |
| PANES-67 | Event      | When the chat pane shows another thread or width, or has no rows, during the scroll of PANES-60, the system shall end that scroll and show the end of the thread. | Design |
| PANES-68 | State      | While the view is at the end of the thread and not in the scroll of PANES-60, the system shall show the last rows of the thread, whatever the times at which the rows of the thread are counted. | Design; LAYOUT-3 |
