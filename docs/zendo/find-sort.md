---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "zendo.md"
prev: "find-code.md"
next: "find-pages.md"
level: "the two orders of the list of the find panel, the button that changes them, and the limits of rank"
note: "Design that the user decided on 2026-12-10 and approved on 2026-12-11. The pages of dir are in find-pages.md. Revision 2 (2026-12-11, approved by the user on 2026-12-11; the code implements it since 2026-12-11): the settings come from the layers of repo-config.md; the key of list.sort is alt-s (the user, 2026-12-11). On 2026-12-11 the user approved the EARS form of FIND-71 (no change of meaning). On 2026-12-11 the user approved the Event form of FIND-70 (no change of meaning)."
---

# Find: sort

The panel is in [Find](find.md), its modes in [Find: modes](find-modes.md), the files of each mode
in [Find: code and the rules of the modes](find-code.md), the pages of dir in
[Find: pages](find-pages.md).

## Two orders

The list of the panel has two orders. A button after `[.*]` shows the order and changes it:

```
 tab  Notes  Docs  Code  All
 > config                                   [.*] [rank]
```

- **rank**: the matches by path first, the recent files first, then by path; then the matches in
  the text, the whole ID first, the most hits first, then by path. A row found by path shows no
  lines of the text. A file in two modes has one row in All: the first of its rows in this order.
- **dir**: one row for each file, in the order of the paths ([Find: pages](find-pages.md)).

A click on the button or the action `list.sort` changes the order, runs the search again and selects
the first row. The key of `list.sort` is `alt-s` (User, 2026-12-11): while the find panel has the focus, `alt-s`
changes the order, and elsewhere it keeps its other actions. Each open of the panel
takes the order from `sort` in `[find]` of the settings ([Settings of a repository](repo-config.md)),
`rank` without it. The order
stays until the panel closes, also when the query or the mode changes. Design: the filter of the
file tree has no order button, and `list.sort` does nothing there.

## The limits of rank

Each mode of rank shows at most `rank_by_path` matches by path and `rank_by_text` matches in the
text, both settings of `[find]`. A limit cuts after the sort, so a recent file is never cut before a
file that comes after it. Design: All has no limit of its own; it is the merge of the cut lists of
Notes, Docs and Code (FIND-42).

When a limit leaves out matches of a mode, the count of that mode in the mode row shows `+`, and
All too. While such a mode or All is in view, the last row of the list says
`<key> to search more in directory order`, with the key of the action `list.open`. Opening that row
switches to dir; it opens no file and has no preview.

A value of `sort`, `rank_by_path` or `rank_by_text` that is not valid, a limit below 1 too, costs
only its own setting (CMD-17, FIND-73).

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-59 | Event      | When the user clicks the order button after `[.*]` or runs the action `list.sort` in the find panel, the system shall switch the order between rank and dir, run the search again, and select the first row. | User, 2026-12-10 |
| FIND-60 | Event      | When the find panel opens, the system shall take the order from `sort` in `[find]` of the settings (REPO-1), rank without it, and keep the order of the button until the panel closes, also when the query or the mode changes. | User, 2026-12-10 |
| FIND-61 | State      | While the order is rank, the system shall sort each mode with the matches by path first, the recent files first, then by path; then the matches in the text of the other files, the whole ID first (FIND-32), the most hits first, then by path; then show at most `rank_by_path` matches by path and `rank_by_text` matches in the text, and count the rows that it shows. | User, 2026-12-10 |
| FIND-63 | State      | While a limit of rank leaves out matches of a mode, the system shall show `+` after the count of that mode and of All, and, while that mode or All is in view, the last row `<key> to search more in directory order`. | User, 2026-12-10 |
| FIND-64 | Event      | When the user opens the row `<key> to search more in directory order`, the system shall switch to dir, run the search again, and select the first row. | User, 2026-12-10 |

### Acceptance tests

**`the_order_button_switches_and_selects_the_first_row`** (unit test; verifies FIND-59, FIND-60)

- Given `sort = "dir"`, and `b.md` and `a/c.md` with `zebra` in the text.
- When the user opens the panel, types `zebra`, presses `down`, clicks the order button, types ` `,
  presses `tab`, runs `list.sort`, closes the panel and opens it again.
- Then the button shows `[dir]`; after the click it shows `[rank]`, the search ran again and the
  first row is selected; the space and `tab` keep `[rank]`; `list.sort` shows `[dir]`; the new open
  shows `[dir]`.

**`rank_cuts_after_the_sort`** (unit test; verifies FIND-61, FIND-63, FIND-64)

- Given `rank_by_path = 2` and `rank_by_text = 1`, the files `zebra-a.md`, `zebra-b.md` and
  `zebra-z.md`, `zebra-z.md` in the recent files, and `x.md` (3 times `zebra`) and `y.md` (once).
- When the user types `zebra`, and opens the last row.
- Then Docs shows `zebra-z.md`, `zebra-a.md`, `x.md`, the counts `Docs 3+` and `All 3+`, the last row
  `enter to search more in directory order`; after the open, `[dir]`, and the first row selected.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-70 | Event      | When the user opens a row that searches more, the system shall open no file and show no preview for that row. | Design |
| FIND-71 | Ubiquitous | The system shall show the order button in the find panel only, and do nothing for `list.sort` in the filter of the file tree. | Design |
| FIND-72 | Ubiquitous | The system shall show a file of two modes in All as its first row in the order of rank. | Design |
| FIND-73 | Unwanted   | If `sort`, `rank_by_path`, `rank_by_text` or `page` is not valid, or a number is below 1, then the system shall use the default of that setting (CMD-17). | Design |

Tests that verify detailed requirements: `a_more_row_opens_no_file` (FIND-70),
`the_tree_filter_has_no_order_button` (FIND-71), `all_shows_the_first_row_of_a_file` (FIND-72),
`a_bad_order_setting_falls_back` (FIND-73).
