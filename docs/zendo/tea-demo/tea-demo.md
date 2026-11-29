---
status: "draft"
revision: "1"
date: "2026-11-21"
parent: "../zendo.md"
children:
  - "tea-demo-rules.md"
level: "what the user sees and does in `zendo tea-demo`, and how the demo keeps the rules of the internals"
note: "Draft from the decisions of the user of 2026-11-21. Not reviewed by the user. The IDs TEA-1 to TEA-16 are proposals until the review."
---

# The tea demo

Parent: [zendo](../zendo.md). The rules that the demo keeps are in [Internals](../internals/internals.md)
and in the [zendo book](../../book/zendo-book.md). The milestone
[the tea demo as a clean example](../../milestones/tea-demo.md) lists what the demo does not have yet. Child: [rules and tests](tea-demo-rules.md).

`zendo tea-demo` opens a small app in the terminal: the permanent example of the architecture of
the book (User, 2026-11-21).

## What the user sees

The screen has a field and a status row. The field holds four rectangles, which can overlap, and
a button `[ new seed ]`. A click on a rectangle moves it away from the point, changes its color and
puts it under the other rectangles. A click on the button gives four new rectangles. The demo
saves the screen in its state file (`state.toml` in `~/.local/share/zendo/tea-demo`, or under
`$XDG_DATA_HOME`) and shows it at the next start. `q` or `ctrl-c` quit.

## Architecturally significant requirements

| ID    | Pattern    | Requirement | Source |
| ----- | ---------- | ----------- | ------ |
| TEA-1 | Ubiquitous | The demo shall use no module of zendo, and no module of zendo shall use the demo, with the single exception of the command `zendo tea-demo` that starts it. | User, 2026-11-21 |
| TEA-2 | Ubiquitous | The demo shall keep the rules of [Internals](../internals/internals.md) for each part that it has: the core, the runtime, the components, the overlays, the keymap, the subscriptions, the tickets, the frame writer, the budget and the file writes. | User, 2026-11-21 |
| TEA-3 | Event | When the user clicks a rectangle, the top rectangle at that point shall move along one axis by the smallest shift that leaves at least 5 free cells between the point and the rectangle and keeps the rectangle in the field; on a tie, the order shall be up, right, down, left. | User, 2026-11-21 |
| TEA-4 | Event | When the user clicks a rectangle, the rectangle shall take a different color and become the lowest rectangle. | User, 2026-11-21 |
| TEA-5 | Ubiquitous | The field shall hold four rectangles, and each side of each rectangle shall be at least 10 columns and at most 1/8 of the smaller side of the field, where a row counts as two columns. | User, 2026-11-21 |
| TEA-6 | State | While 1/8 of the smaller side of the field is less than 10 columns, where a row counts as two columns, the screen shall show only one layer with the text "screen is too small". | User, 2026-11-21 |
| TEA-7 | Ubiquitous | The demo shall save the rectangles, their order, their colors and the seed in its state file, by the rules of [File writes](../internals/file-writes/file-writes.md), and shall show the saved screen at the next start. | User, 2026-11-21 |
| TEA-8 | Event | When the user clicks `[ new seed ]`, the demo shall get a new seed and generate the four rectangles from it. | User, 2026-11-21 |

### Acceptance tests

**`the_demo_uses_no_zendo_code`** (unit test; verifies TEA-1)

- Given the source code of zendo.
- When the test reads each file of `src`.
- Then no file of the demo names a module of zendo, and only the command names the demo.

**`the_demo_core_does_no_io`** (unit test; verifies TEA-2)

- Given the source code of the core of the demo.
- When the test reads it.
- Then it names no file system, network, process, thread, clock, random source or asynchronous
  runtime.

**`a_click_moves_the_tile_away`** (unit test; verifies TEA-3)

- Given a rectangle in a large field.
- When the user clicks a cell of it.
- Then it moves by the smallest shift, 5 free cells from the point, and a tie goes up.

**`a_click_recolors_and_sinks_the_tile`** (unit test; verifies TEA-4)

- Given four rectangles.
- When the user clicks the top one.
- Then it has a different color and is the lowest one.

**`sides_follow_the_smallest_side`** (unit test; verifies TEA-5)

- Given fields of 211 × 51, 80 × 40 and 79 × 200 cells.
- When the demo calculates the sides.
- Then the widths are 10 to 12 and 10 columns, the heights 5 to 6 and 5 rows, and the last
  field has none.

**`a_small_screen_shows_only_the_notice`** (unit test; verifies TEA-6)

- Given a terminal of 100 × 40 cells.
- When the demo draws the screen.
- Then the screen shows "screen is too small" and no rectangle.

**`the_state_survives_a_restart`** (unit test; verifies TEA-7)

- Given an empty state folder.
- When the user clicks a rectangle, quits, and starts the demo again.
- Then the screen is the same as before the quit.

**`a_new_seed_draws_new_rectangles`** (unit test; verifies TEA-8)

- Given four rectangles of a seed.
- When the new seed comes.
- Then the four rectangles are those of the new seed.

## Detailed requirements

| ID     | Pattern  | Requirement | Source |
| ------ | -------- | ----------- | ------ |
| TEA-9  | Unwanted | If no direction keeps the rectangle in the field, then the rectangle shall stay at its place, and TEA-4 shall still apply. | Design |
| TEA-10 | Event | When a change of the terminal size puts a rectangle out of the field or out of the limits of TEA-5, the demo shall generate the four rectangles again from the current seed. | Design |
| TEA-11 | Event | When the user clicks the field outside the rectangles and the button, nothing shall change. | Design |
| TEA-12 | Unwanted | If the state file is not valid and it has no backup, then the demo shall show the failure, shall draw rectangles from a new seed, and shall not write the file until the user clicks `[ new seed ]`. | FAIL-1, FAIL-5 |
| TEA-13 | Event | When the demo finds the backup of its state file at the start, and the state file or the backup is valid, the demo shall show the conflict with the backup as its own version and the state file as the version from outside; with no valid version, WRITE-27 shall apply. | WRITE-23, WRITE-27 |
| TEA-14 | Event | When a conflict shows, `k` shall keep the version of the demo and `t` shall take the version from outside, and the demo shall then delete the backup. | WRITE-19 |
| TEA-15 | Event | When the user quits while a conflict shows, the demo shall quit and keep the backup for the next start. | WRITE-26 |
| TEA-16 | Ubiquitous | The keys shall be: `ctrl-c` quit everywhere; `q` quit and `n` new seed on the field; `k` keep mine and `t` take disk in the conflict. | Design |

## Open points

None. A row counts as two columns, so the smallest terminal is 80 × 41 (User, 2026-11-21).
