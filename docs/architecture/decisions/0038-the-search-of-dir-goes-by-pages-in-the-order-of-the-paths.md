---
status: "approved"
approved: "2026-12-11"
date: "2026-12-11"
note: "Supersedes parts of ADR 0017 for the order dir only; the order rank keeps the mechanism of ADR 0017, with the list of the files that the worker and the UI share and drop when the panel closes. On 2026-12-11 the user approved the revised decision: the model keeps the place of the stop (Boyscout review of PR 171), a mode change stops the running request, the files are shared, a query compiles once per page, and the close drops the search."
sources:
  - "../../zendo/find-pages.md (FIND-62, FIND-65, FIND-66, FIND-67, FIND-74 to FIND-76)"
  - "../../zendo/find-sort.md (FIND-59 to FIND-61, FIND-63, FIND-64)"
  - "../../zendo/find-background.md (FIND-36, FIND-40, FIND-43)"
  - "ADR 0017 (the find search uses the ripgrep crates off the UI thread)"
  - "ADR 0028 (the worker of the find panel as a command and a subscription)"
---

# 0038 The search of dir goes by pages in the order of the paths

## Context

The find panel has two orders ([Find: sort](../../zendo/find-sort.md)). In the order dir the list
has one row for each file, in the order of the paths, and comes in pages of `page` files of the
mode in view ([Find: pages](../../zendo/find-pages.md)). The list shows the matches by path and in
the text only up to the point where the search stopped, so the order has no gaps (FIND-74).

ADR 0017 searches all the files of the walk for each query, in parallel and in no order, and the
UI thread sorts the files into the modes. For dir that gives two problems:

- A search of all files reads the whole repository for one page of rows.
- Only the search knows where a page ends: the page ends at the file that gives the mode in view
  its `page`-th file, and that depends on the matches in the text of the files before it.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| Search all the files as in ADR 0017, and cut the list at a page in the UI | No new worker state. | Reads the whole repository for each query; the UI builds rows for every match. |
| The worker goes through the files in the order of the paths and stops at a full page; the model keeps the place of the stop for the next page | Reads only the files up to the stop: the search stops at the page. | The worker must know the modes of a file. |
| An index of the paths and the text | Fast pages in very large repositories. | Must follow each change of each file (ADR 0017 rejected it). |

## Decision

Accepted by the user on 2026-12-11: the second option.

- The worker of the find panel shall sort the files of the walk in the order of dir at the first
  search of dir after a walk: by the path from the root, component by component, a note of the
  notes repo as `notes/…`, then by the whole path.
- For a query in dir, the UI shall send the query, the mode in view and the size of a page. The
  worker shall take the query of the path and the text test of the modes from the query, as the
  UI does, and go through the sorted files from the start: it reads chunks of 256 files with the
  threads of ADR 0017, then takes their files in order until the mode in view, or All, has `page`
  files. It sends the files whose path matches, the files with matches in the text, and whether it
  reached the end.
- The model of the panel shall keep the place of the stop, and send it with each request for more
  files. When the user opens the row that searches more, or changes to a mode with less than
  `page` files, the UI shall ask for more files of the mode in view from that place, and the
  worker shall go on from it and send back the new place. It shall read again the files after the stop
  for the next page, so no line of a file stays from one page to the next (FIND-38). A request
  for more files has a number: a change of the mode stops the running one, and the model drops a
  page of an old number or an old place.
- The modes of a file, the match of a query in a path, and the modes of a row of dir shall be
  pure functions of `src/docs/find_member.rs`, for the worker and the UI alike. The walk sends the
  notes folders to the worker for them.
- The worker shall test a file found by its path alone for text before it counts it, as the titles
  of the panel do.
- The number of the query and the stop of an old search stay as ADR 0017 and ADR 0028 say: a new
  query starts a new search from the first file, and a page of an older number is dropped.
- The worker and the UI share the list of the files of the walk; the order of dir is a list of
  places in it. A page compiles the query one time and keeps its threads for its chunks. When
  the panel closes, the worker drops the files and the search.
- The order rank keeps one search of all the files, as ADR 0017 says.

This decision supersedes these parts of ADR 0017, for the order dir only:

- "searches the files of the list on the disk": dir searches the files in the order of the paths
  up to a full page, not all the files of the list.
- "The UI thread sorts each file into Notes, Docs or Code by its path": in dir the worker sorts
  them too, with the same functions as the UI thread, to find the end of a page.
- "searches by path in it on each key": in dir the worker matches the paths, in the order of the
  paths, and the UI thread shows the matches of the pages that came.
- "the list of matches by path shows at once": in dir the matches by path show with their page.

## Consequences

- New commands and answers carry the notes folders, the page of dir and the next page; a page
  that the worker cannot serve is the end.
- The UI makes rows and asks for titles only for the files of the pages that came, so each page
  bounds the work of the UI thread too.
- A query that matches few files reads the whole repository, a page at a time.
- The matches by path of dir wait for their page.
- A benchmark on the corpora of ADR 0017 can change the size of a chunk.

## Verification

- `crates/zendo-runtime/src/runtime/docs/find/mod_tests.rs`: `the_worker_searches_dir_by_pages`.
- `crates/zendo-core/src/core/docs/find_tests.rs`: `dir_asks_the_worker_for_pages`.
- `tests/find/find_pages.rs`: `dir_comes_in_pages_in_the_order_of_the_paths`,
  `a_path_after_the_stop_waits_for_its_page`, `a_new_mode_in_dir_fills_its_page`,
  `the_end_removes_the_more_row`, `an_empty_query_ignores_the_order`.
- `tests/find/find_sort.rs`: `a_dir_row_marks_the_path_and_shows_the_text`,
  `dir_keeps_a_note_and_a_file_of_the_same_path`.
