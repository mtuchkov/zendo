---
status: "approved"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "zendo.md"
prev: "find-sort.md"
next: "notes-repo.md"
level: "the order dir of the find panel: the order of the paths, its pages, and the walk with no limit"
note: "Design that the user decided on 2026-12-10 and approved on 2026-12-11. Revision 2 (2026-12-11, approved by the user on 2026-12-11; the code does not implement it yet): the settings come from the layers of repo-config.md."
---

# Find: pages

The orders of the find panel are in [Find: sort](find-sort.md). This document is the order dir.

## The order of the paths

In dir the list has one row for each file, in the order of the paths, folder by folder: `a/b.rs`
comes before `a-c.rs`. Design: the names compare by their bytes, so letter case counts, and a note
of the notes repo sorts as `notes/…` (FIND-18). A row marks a match in the path and shows up to two
lines of the matches in the text.

## Pages

Design: the search goes through the files in the order of the paths and stops when the list of the
mode in view, All too, has `page` more files. The list shows the matches by path and in the text
of the files up to that point, and nothing after it, so the order has no gaps. When the user
changes the mode and the new list has less than a page, the search goes on until it has a page or
reaches the end.

While the search has not reached the end of the files, the counts of the modes show `+`: the next
page can be empty. The last row says `<key> to search more`, with the key of the action `list.open`.
Opening it goes on with the search, adds the next page below the list and selects its first row.
When the search reaches the end, `+` and the last row go. If the end comes with no new file, the
selection stays on the last file.

`page` is a setting of `[find]` ([Settings of a repository](repo-config.md)). A value below 1 costs only its own
setting (FIND-73).

## No limit on the files

The walk of the repository has no limit on the number of files, in both orders: no file is left out
of the search without a sign.

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-62 | State      | While the order is dir, the system shall show one row for each file in the order of the paths component by component, and search the text in that order until the list of the mode in view has `page` more files. | User, 2026-12-10; Design |
| FIND-65 | State      | While the search of dir has not reached the end of the files, the system shall show `+` after the counts of the modes and the last row `<key> to search more`. | User, 2026-12-10; Design |
| FIND-66 | Event      | When the user opens the row `<key> to search more`, the system shall go on with the search of the text for the next page, add the page below the list, and select its first row. | User, 2026-12-10 |
| FIND-67 | Ubiquitous | The system shall walk every file of the repository that FIND-16 does not leave out for the find panel, with no limit on the number of files. | User, 2026-12-10 |

### Acceptance tests

**`dir_comes_in_pages_in_the_order_of_the_paths`** (unit test; verifies FIND-62, FIND-65, FIND-66)

- Given `page = 2` and the order dir, and `a/b.md`, `a-c.md` and `d.md` with `zebra` in the text.
- When the user types `zebra`, and opens the last row.
- Then the list shows `a/b.md`, `a-c.md`, `enter to search more`, and `Docs 2+`; after the open it
  shows `d.md` below them, selected, `Docs 3`, and no last row.

**`the_walk_lists_every_file`** (unit test; verifies FIND-67)

- Given a test walk that lists files of a large tree through the walk of the find panel.
- When the walk ends.
- Then it has every file of the tree, and the code of the walk has no limit on the number.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-68 | State      | While the order is dir, the system shall mark in each row a match in the path and show up to two lines of the matches in the text. | Design |
| FIND-69 | State      | While the query is empty, the system shall list as FIND-2, FIND-30, FIND-31 and FIND-49 say, and the recent docs in Docs mode, whatever the order. | Design |
| FIND-74 | State      | While the order is dir, the system shall show the matches by path and in the text of the files up to the point where the search stopped, and none after it. | Design |
| FIND-75 | Event      | When the user changes the mode in dir and the list of the new mode has less than `page` files before the end, the system shall go on with the search until it has `page` files or reaches the end. | Design |
| FIND-76 | Event      | When the search of dir reaches the end, the system shall remove `+` and the last row, and keep the selection on the last file if the end brings no file. | Design |

Tests that verify detailed requirements: `a_dir_row_marks_the_path_and_shows_the_text` (FIND-68),
`an_empty_query_ignores_the_order` (FIND-69), `a_path_after_the_stop_waits_for_its_page` (FIND-74),
`a_new_mode_in_dir_fills_its_page` (FIND-75), `the_end_removes_the_more_row` (FIND-76).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| The decision record of the search in the order of the paths, by pages, which supersedes parts of ADR 0017. | FIND-62, FIND-66, FIND-67 | Implementation |
