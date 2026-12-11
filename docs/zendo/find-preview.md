---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "zendo.md"
prev: "find.md"
next: "find-selection.md"
level: "the preview and the keys of the find panel"
note: "Split from find.md revision 6 on 2026-12-11 by the decision of the user, with FIND-3 and FIND-10 to FIND-13 unchanged."
---

# Find: preview and keys

The find panel is in [Find](find.md).

## The preview

When the selection moves in the list, the preview shows the selected file as read mode shows it,
from the top. For a match in the text, the preview shows the line of the match near the top, with
the match marked. The preview is read only; the focus stays in the query field.

Design: where the panel is narrower than 100 chars, the preview stands under the list.

## Keys

`up` and `down`, `ctrl-j` and `ctrl-k` move the selection; `tab` and `shift-tab` change the mode ([Find: modes](find-modes.md)); letters type into
the query. `enter` opens the selected file in the note pane in read mode, at the line of the match, or
searches more on a row that searches more ([Find: sort](find-sort.md)).
`esc` closes the panel and changes nothing. These keys are fixed, as in the search box today. The
mouse and `PageUp` and `PageDown` are in [Find: mouse and pages](find-list.md).

## Architecturally significant requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| FIND-3 | Event      | When the selection moves in the list, the system shall show the selected file in the preview of the panel, as read mode shows it.                | User, 2026-11-13 |

### Acceptance tests

**`moving_in_the_list_shows_the_preview`** (integration test on a test terminal of 140×40; verifies FIND-3)

- Given the recent files `b.md` and `a.md`.
- When the user opens the panel and presses `down`.
- Then the preview shows the title and the first lines of `a.md`, formatted as in read mode.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-10 | Event      | When the selected item is a match in the text, the system shall show the line of the match near the top of the preview, with the match marked.        | Design           |
| FIND-11 | Event      | When the user runs the action `list.open`, the system shall open the selected file in the note pane in read mode, at the line of the match, or search more on a row that searches more (FIND-64, FIND-66). | Design; User, 2026-12-10 |
| FIND-12 | Event      | When the user presses `esc`, the system shall close the panel and keep the file, the pane, the mode and the cursor as they were.                      | Design           |
| FIND-13 | State      | While the panel is narrower than 100 chars, the system shall show the preview under the list.                                                         | Design           |

Tests that verify detailed requirements: `the_preview_shows_the_match_and_enter_opens_at_it` (FIND-10,
FIND-11), `esc_changes_nothing` (FIND-12), `a_narrow_panel_shows_the_preview_under_the_list` (FIND-13).
