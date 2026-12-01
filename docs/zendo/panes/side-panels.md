---
status: "draft"
revision: "1"
date: "2026-11-30"
parent: "panes.md"
prev: "key-hints.md"
level: "the side panels beside the note, and the ultrawide screen that shows more than one of them"
note: "From the decision of the user of 2026-11-30 on the theme picker: it is a side panel, one side panel shows at a time when the screen is not ultrawide, and the ultrawide mode needs a specification of its own. The requirement IDs are proposals until the user reviews this document."
---

# Side panels and the ultrawide screen

Parent: [Panes and layouts](panes.md).

## The note and the side panels

The note is the main panel: it is always on the screen. The file tree, the chat, the delta and the
theme picker are side panels: each one opens beside the note and closes on the request of the
user (User, 2026-11-30).

The theme picker is a side panel, not an overlay: it takes its place beside the note, and the note
gets the width that is left. An overlay is drawn over the panels and changes no geometry under it
([LAYOUT-6](../internals/layout-and-mouse.md)); a side panel is a panel, and the layout gives it
its own area.

## One side panel, or more on an ultrawide screen

On a screen that is not ultrawide, one side panel shows at a time (User, 2026-11-30). When the user
opens a side panel and another one shows, the new one takes its place (Design). The note keeps a
width that is good to read.

An ultrawide screen has room for the note and more than one side panel side by side. There, the
open side panels show together (User, 2026-11-30). When the terminal becomes narrower than an
ultrawide screen, the side panels that do not fit hide, and the one in focus stays (Design).

Whether a screen is ultrawide follows from the width of the terminal in columns, so the same
repository shows one side panel on a laptop and more on a large monitor, with no setting (Design).
The width at which a screen is ultrawide is an open point.

## Architecturally significant requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| SIDE-1 | Ubiquitous | The system shall show the note as the main panel, and the file tree, the chat, the delta and the theme picker as side panels beside it. | User, 2026-11-30 |
| SIDE-2 | State      | While the screen is not ultrawide, the system shall show at most one side panel. | User, 2026-11-30 |
| SIDE-3 | State      | While the screen is ultrawide, the system shall show the open side panels side by side with the note. | User, 2026-11-30 |
| SIDE-4 | Ubiquitous | The system shall decide whether the screen is ultrawide from the width of the terminal in columns, with no setting of the user. | Design |

### Acceptance tests

**`one_side_panel_shows_on_a_screen_that_is_not_ultrawide`** (unit test; verifies SIDE-1, SIDE-2)

- Given a terminal that is not ultrawide, the note, and the file tree open as the side panel.
- When the user opens the chat.
- Then the chat shows beside the note, and the file tree does not show.

**`the_theme_picker_is_a_side_panel`** (unit test; verifies SIDE-1, SIDE-2, LAYOUT-6)

- Given a terminal that is not ultrawide, the note, and the chat open as the side panel.
- When the user opens the theme picker.
- Then the theme picker shows beside the note in the place of the chat, and the layout gives it an
  area of its own.

**`an_ultrawide_screen_shows_the_side_panels_together`** (unit test; verifies SIDE-3, SIDE-4)

- Given the file tree and the chat open.
- When the terminal is ultrawide, and then not ultrawide.
- Then both side panels show beside the note, and then only the one in focus.

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| SIDE-5 | Event   | When the user opens a side panel while another side panel shows and the screen is not ultrawide, the system shall show the new side panel in the place of the other one. | Design |
| SIDE-6 | Event   | When the terminal becomes narrower than an ultrawide screen, the system shall keep the side panel in focus, or else the side panel that opened last, and shall hide the other side panels. | Design |
| SIDE-7 | Event   | When the terminal becomes ultrawide again, the system shall show again the side panels that it hid. | Design |
| SIDE-8 | Ubiquitous | The system shall give the note the width that the side panels on the screen do not use. | PANES-11 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| At which width in columns is a screen ultrawide: a fixed number, or the width of the note column and two side panels? | SIDE-2 to SIDE-4 | User |
| How many side panels show on an ultrawide screen, and in which order: all open ones, as PANES-7 orders the panes today? | SIDE-3 | User |
| Do the side panels replace the two layout presets, wide screen and standard (PANES-4 to PANES-9), and the hiding of panes from the edges (PANES-1, PANES-2, PANES-21)? | SIDE-1 to SIDE-7, PANES-1 to PANES-9, PANES-21 | User |
| When the side panel that took the place of another one closes, does the other one come back? | SIDE-5 | User |
| Is a terminal in the chat pane a part of the chat side panel? | SIDE-1 | User |
