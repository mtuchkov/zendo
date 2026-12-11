---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "zendo.md"
prev: "find-selection.md"
next: "find-modes.md"
level: "the list of the find panel with the mouse and by pages, in each mode and in the Symbols tab"
note: "On 2026-12-11 the user decided in chat: in every mode of the find panel, not only in the Symbols tab, a click on a row opens it, the mouse wheel moves the selection, and `PageUp` and `PageDown` page the list by the rows that the screen shows, so that a page step never skips a row that was visible. Approved by the user on 2026-12-11 in chat. Implemented in zendo 0.163.0."
---

# Find: mouse and pages

Parent: [zendo](zendo.md). Before: [Find: selection](find-selection.md). [Find](find.md) has the
list, and [Find: preview](find-preview.md) the preview and the keys of the panel. Next: [Find: modes](find-modes.md). The Symbols tab is in
[Searches of code](panes/code-search.md).

The list of the find panel works in the same way in each mode, Notes, Docs, Code and All, and in
the Symbols tab that code opens.

**Mouse.** A click on a row opens its item, as the action `list.open` does (FIND-11, FIND-78). The
mouse wheel over the list moves the selection, and the preview follows it (FIND-3, FIND-79).

**Pages.** `PageUp` and `PageDown` move the selection by a page: the rows that the list shows on
the screen (FIND-80). A result with lines of its snippet, as a match in the text, counts by the
rows that it takes on the screen, not as one row, so a page step never skips a row that was
visible (FIND-81).

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-78 | Event      | When the user clicks a row of the list of the find panel, in any mode or in the Symbols tab, the system shall open the item of the row, as the action `list.open` does. | User, 2026-12-11; FIND-11 |
| FIND-79 | Event      | When the user turns the mouse wheel over the list of the find panel, in any mode or in the Symbols tab, the system shall move the selection. | User, 2026-12-11 |
| FIND-80 | Event      | When the user presses `PageUp` or `PageDown` in the find panel, in any mode or in the Symbols tab, the system shall move the selection by the rows that the list shows on the screen. | User, 2026-12-11 |
| FIND-81 | Ubiquitous | The system shall count each result of the list by the rows that it takes on the screen, with the lines of its snippet, so that a page step skips no row that was visible before the step. | User, 2026-12-11 |

Tests that verify detailed requirements: `the_mouse_works_in_every_mode` (FIND-78, FIND-79),
`a_page_step_skips_no_visible_row` (FIND-80, FIND-81), `a_page_of_one_row_results_is_the_rows_of_the_list`
(FIND-80), `a_page_counts_the_rows_of_each_result` (FIND-80, FIND-81), and in the Symbols tab
`a_click_on_a_row_opens_its_place_and_a_click_off_the_panel_closes_it` (FIND-78) and
`the_symbols_tab_moves_by_pages_and_the_wheel` (FIND-79, FIND-80).
