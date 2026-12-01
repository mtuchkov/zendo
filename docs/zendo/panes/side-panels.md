---
status: "draft"
revision: "2"
date: "2026-11-30"
parent: "panes.md"
prev: "key-hints.md"
level: "the side panels beside the note, and the width of the screen that decides how many of them show"
note: "From the decisions of the user of 2026-11-30: the theme picker is a side panel; a screen that is not ultrawide shows one side panel on each side; a narrow screen shows one side panel on either side, the one that opened last; an ultrawide screen holds three or more side panels. Revision 2 adds the sides and the narrow screen. The requirement IDs are proposals until the user reviews this document."
---

# Side panels and the width of the screen

Parent: [Panes and layouts](panes.md).

## The note and the side panels

The note is the main panel: it is always on the screen. The file tree, the chat, the delta and the
theme picker are side panels: each one opens beside the note and closes on the request of the user
(User, 2026-11-30). The file tree is on the left side of the note; the chat, the delta and the theme
picker are on the right side, as the panes are today (PANES-7, PANES-9).

The theme picker is a side panel, not an overlay: it takes its place beside the note, and the note
gets the width that is left. An overlay is drawn over the panels and changes no geometry under it
([LAYOUT-6](../internals/layout-and-mouse.md)); a side panel is a panel, and the layout gives it
its own area.

## How many side panels show

The width of the terminal decides how many side panels show (User, 2026-11-30):

- A **narrow** screen shows one side panel, on either side: the one that opened last.
- A screen that is neither narrow nor ultrawide shows one side panel on each side: on each side,
  the one that opened last.
- An **ultrawide** screen holds the note and three or more side panels. There, the open side
  panels show together.

An open side panel that does not show stays open. When the side panel that shows closes, the open
side panel that opened last before it shows again. When the terminal becomes wider, the side
panels that it hid show again (Design).

The class of the screen follows from the width of the terminal in columns, with no setting: a
laptop shows fewer side panels than a large monitor (Design).

## Architecturally significant requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| SIDE-1 | Ubiquitous | The system shall show the note as the main panel, the file tree as a side panel on its left side, and the chat, the delta and the theme picker as side panels on its right side. | User, 2026-11-30; PANES-7; PANES-9 |
| SIDE-2 | State      | While the screen is narrow, the system shall show at most one side panel: of the open side panels, the one that opened last. | User, 2026-11-30 |
| SIDE-3 | State      | While the screen is neither narrow nor ultrawide, the system shall show at most one side panel on each side: on each side, of the open side panels, the one that opened last. | User, 2026-11-30 |
| SIDE-4 | State      | While the screen is ultrawide, the system shall show the open side panels side by side with the note. | User, 2026-11-30 |
| SIDE-5 | Ubiquitous | The system shall call the screen ultrawide when the width of the terminal holds the note and three side panels, and narrow when it does not hold the note and one side panel on each side. | User, 2026-11-30; Design |

### Acceptance tests

**`a_screen_shows_one_side_panel_on_each_side`** (unit test; verifies SIDE-1, SIDE-3)

- Given a terminal that is neither narrow nor ultrawide, the note, and the file tree and the chat
  open.
- When the user opens the delta.
- Then the file tree shows on the left of the note, the delta on the right in the place of the
  chat, and the chat stays open.

**`a_narrow_screen_shows_the_side_panel_that_opened_last`** (unit test; verifies SIDE-2)

- Given a narrow terminal, the note, and the chat open.
- When the user opens the file tree, and then closes it.
- Then the file tree shows in the place of the chat, and then the chat shows again.

**`the_theme_picker_is_a_side_panel`** (unit test; verifies SIDE-1, SIDE-3, LAYOUT-6)

- Given a terminal that is neither narrow nor ultrawide, the note, and the chat open.
- When the user opens the theme picker.
- Then the theme picker shows on the right of the note in the place of the chat, and the layout
  gives it an area of its own.

**`an_ultrawide_screen_shows_the_side_panels_together`** (unit test; verifies SIDE-4, SIDE-5)

- Given the file tree, the chat and the delta open.
- When the terminal is ultrawide, and then neither narrow nor ultrawide.
- Then the three side panels show beside the note, and then the file tree and the one of the chat
  and the delta that opened last.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| SIDE-6 | Event      | When the side panel that shows closes and another side panel of the same place is open, the system shall show the one of them that opened last. | Design |
| SIDE-7 | Event      | When the terminal becomes wider, the system shall show again the open side panels that the new class of the screen holds. | Design |
| SIDE-8 | Ubiquitous | The system shall give the note the width that the side panels on the screen do not use. | PANES-11 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ----------- | ----------- |
| Which widths count when the screen "holds" side panels: the minimum width of each panel, or the width that the user gave it (PANES-12)? And which width of the note? | SIDE-5 | User |
| On an ultrawide screen, in which order do the side panels of one side stand, and is there a limit? | SIDE-4 | User |
| Do the classes of the screen replace the two layout presets, wide screen and standard (PANES-4 to PANES-9), and the hiding of panes from the edges (PANES-1, PANES-2, PANES-21)? | SIDE-1 to SIDE-7, PANES-1 to PANES-9, PANES-21 | User |
| Is a terminal in the chat pane a part of the chat side panel? | SIDE-1 | User |
