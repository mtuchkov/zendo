---
status: "draft"
revision: "3"
date: "2026-11-30"
parent: "panes.md"
prev: "key-hints.md"
level: "the side panels beside the note, and the width of the terminal window that decides how many of them show"
note: "From the decisions of the user of 2026-11-30. Revision 3: the width of the terminal window decides the class, the file tree and the chat stand next to the note, the classes replace the layout presets, and the chat and a terminal share one side panel. The requirement IDs are proposals until the user reviews this document."
---

# Side panels and the width of the screen

Parent: [Panes and layouts](panes.md).

## The note and the side panels

The note is the main panel: it is always on the screen. The file tree, the chat, the delta and the
theme picker are side panels: each one opens beside the note and closes on the request of the user
(User, 2026-11-30). The file tree is on the left side of the note; the chat, the delta and the theme
picker are on the right side.

The theme picker is a side panel, not an overlay: it takes its place beside the note, and the note
gets the width that is left. An overlay is drawn over the panels and changes no geometry under it
([LAYOUT-6](../internals/layout-and-mouse.md)).

The chat and a terminal share one side panel, and only one of them shows at a time
([Terminal view](../terminal/terminal-view.md)). The choice between them is a choice of the layout
of that panel; it does not change how many side panels show (User, 2026-11-30).

## How many side panels show

The width of the terminal window in columns decides the class of the screen, with no setting; the
size of the monitor does not count (User, 2026-11-30):

- A **narrow** screen shows one side panel, on either side: the one that opened last.
- A **standard** screen shows one side panel on each side: on each side, the one that opened last.
- An **ultrawide** screen holds the note and three or more side panels. There, the open side panels
  show together. The file tree and the chat stand next to the note; the delta and the theme picker
  stand beyond the chat in no set order (User, 2026-11-30).

An open side panel that does not show stays open. When the side panel that shows closes, the open
side panel that opened last before it shows again. When the window becomes wider, the side panels
that it hid show again (Design).

The limits of the classes come from the minimum widths of the panels: the note 50 columns, the file
tree 28, the chat 40, the delta 56. The note, the file tree and the chat need 118 columns; the note
and the three widest side panels need 174 (Design).

The classes replace the two layout presets, wide screen and standard (PANES-4 to PANES-9), and the
hiding of panes from the edges (PANES-1, PANES-2, PANES-21). Those requirements retire when the
user approves this document (User, 2026-11-30).

## Architecturally significant requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| SIDE-1 | Ubiquitous | The system shall show the note as the main panel, the file tree as a side panel on its left side, and the chat, the delta and the theme picker as side panels on its right side. | User, 2026-11-30 |
| SIDE-2 | State      | While the screen is narrow, the system shall show at most one side panel: of the open side panels, the one that opened last. | User, 2026-11-30 |
| SIDE-3 | State      | While the screen is standard, the system shall show at most one side panel on each side: on each side, of the open side panels, the one that opened last. | User, 2026-11-30 |
| SIDE-4 | State      | While the screen is ultrawide, the system shall show the open side panels side by side with the note, the file tree and the chat next to the note. | User, 2026-11-30 |
| SIDE-5 | Ubiquitous | The system shall call the screen narrow when the terminal window is less than 120 columns wide, ultrawide when it is at least 180 columns wide, and standard in between. | User, 2026-11-30; Design |

### Acceptance tests

**`a_standard_screen_shows_one_side_panel_on_each_side`** (unit test; verifies SIDE-1, SIDE-3)

- Given a terminal window 150 columns wide, the note, and the file tree and the chat open.
- When the user opens the delta.
- Then the file tree shows on the left of the note, the delta on the right in the place of the
  chat, and the chat stays open.

**`a_narrow_screen_shows_the_side_panel_that_opened_last`** (unit test; verifies SIDE-2, SIDE-5)

- Given a terminal window 100 columns wide, the note, and the chat open.
- When the user opens the file tree, and then closes it.
- Then the file tree shows in the place of the chat, and then the chat shows again.

**`the_theme_picker_is_a_side_panel`** (unit test; verifies SIDE-1, SIDE-3, LAYOUT-6)

- Given a terminal window 150 columns wide, the note, and the chat open.
- When the user opens the theme picker.
- Then the theme picker shows on the right of the note in the place of the chat, and the layout
  gives it an area of its own.

**`an_ultrawide_screen_shows_the_side_panels_together`** (unit test; verifies SIDE-4, SIDE-5)

- Given the file tree, the chat and the delta open.
- When the terminal window is 200 columns wide, and then 150.
- Then the file tree, the note, the chat and the delta show in this order, and then the file tree,
  the note, and the one of the chat and the delta that opened last.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| SIDE-6 | Event      | When the side panel that shows closes and another side panel of the same place is open, the system shall show the one of them that opened last. | Design |
| SIDE-7 | Event      | When the terminal window becomes wider, the system shall show again the open side panels that the new class of the screen holds. | Design |
| SIDE-8 | Ubiquitous | The system shall give the note the width that the side panels on the screen do not use. | PANES-11 |
| SIDE-9 | Ubiquitous | The system shall show in the chat side panel either the chat or a terminal, not both. | User, 2026-11-30 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ----------- | ----------- |
| The width that the user gave a side panel (PANES-12) can be larger than its minimum. When the panels of the class do not then leave the note its minimum width, does the system narrow the side panels to their minimum widths, or show fewer side panels? | SIDE-5, SIDE-8 | User |
