---
status: "implemented"
approved: "2026-12-11"
revision: "7"
date: "2026-12-11"
parent: "zendo.md"
prev: "float-title.md"
next: "find-preview.md"
level: "the find panel: recent files, and search by path and by text"
note: "Revision 2 was approved by the user on 2026-11-13 and implemented. Revision 3 adds FIND-18 (the notes of the notes repo), approved by the user on 2026-11-13. Revision 4 adds FIND-19 and FIND-20 (find the selection), approved by the user on 2026-11-18 and implemented. Revision 5 (approved by the user on 2026-11-17) moves the modes, `tab` and the global `/` to find-modes.md, changes FIND-1, FIND-14 and FIND-18, and retires FIND-17. On 2026-12-01 the text of FIND-1, 11, 15 and 19 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 6 (2026-12-10, approved by the user on 2026-12-11; the code implements it since 2026-12-11): FIND-9 and FIND-20 search the files whose text the mode searches, in the order of the order button; FIND-16 covers every file and `.ignore`; FIND-2 leaves out `[find] exclude`; FIND-11 opens a row that searches more; FIND-18 yields to the rules of `[find]` (find-code.md, find-sort.md, find-pages.md). Revision 7 (2026-12-11): the preview and the keys move to find-preview.md with FIND-3 and FIND-10 to FIND-13, and the selection to find-selection.md with FIND-19 and FIND-20, unchanged (the user, 2026-12-11)."
---

# Find: recent files and search

The find panel opens a file of the repository. `alt-/` opens it in every pane and every mode, also
in write mode, where `/` types, and over the full screen of a Claude Code session or a terminal. `/` opens the same panel where the focus does not take text ([Find: modes](find-modes.md)). The panel stands over the
screen. It has the query field at the top, the list on the left, and the preview of the selected
item on the right.

The preview and the keys of the panel are in [Find: preview and keys](find-preview.md).

## Recent files

With an empty query, the list shows the recent files: the files that the user opened in the note
pane in this repository, the most recent first. The open file is not in the list, so the first row
is the file before it, and `alt-/` `enter` goes back to that file. Each row shows the title of the
file (the file name when it has no `# ` title), its path in dim colors, and when the user opened it:
the time today, the day this week, the date before.

A file counts as opened when it shows in the note pane: from the file tree, the notes list, the find
panel, a `[[link]]`, `]` and `[`, and a new note from the [float](float.md). The preview of the file
tree (`l`) and the preview of the find panel do not count. zendo keeps the recent files for the
repository in its state, so they are there after a restart. A file that is gone does not show; a
rename in zendo keeps the file in its place in the list.

## Search

When the user types, the list shows the files whose path has every typed word and the files whose
text the mode searches and has the query ([Find: code and the rules of the modes](find-code.md)),
with up to two lines of the text. In rank the matches by path come first ([Find: sort](find-sort.md)).
A selection goes into the query, also across lines ([Find: the selection](find-selection.md)).

A query that starts with `#` finds a tag or a requirement ID in every mode of the panel ([Find: tags and requirement IDs](find-ids.md)); one that
starts with `?` asks the agent about all notes in Notes mode ([Find: modes](find-modes.md),
[Notes list and search](notes-list.md)).

## Architecturally significant requirements

| ID     | Pattern    | Requirement                                                                                                                                      | Source           |
| ------ | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------- |
| FIND-1 | Event      | When the user runs the action `global.find` in any pane or mode, the system shall open the find panel; a key of the action that types a character opens it only as FIND-22 and FIND-23 say. | User, 2026-11-13; User, 2026-11-17 |
| FIND-2 | State      | While the query is empty, the system shall list the files that the user opened in the note pane in this repository, the most recent first, without the open file and the files that `[find] exclude` names (FIND-52). | User, 2026-11-13; User, 2026-12-10 |
| FIND-4 | Ubiquitous | The system shall keep the recent files for the repository in its state, so that a restart keeps them.                                           | Design           |

### Acceptance tests

**`alt_slash_opens_find_from_every_pane`** (unit test; verifies FIND-1)

- Given a repository with notes, a note open in write mode.
- When the user presses `alt-/` in write mode, in the chat, in the file tree, and `/` in read mode.
- Then each time the find panel opens with an empty query, and in write mode no `/` is typed.

**`an_empty_query_lists_the_recent_files`** (unit test; verifies FIND-2)

- Given the user opened `a.md`, then `b.md`, then `c.md`.
- When the user presses `alt-/`.
- Then the list shows `b.md` and `a.md`, in this order, and `b.md` is selected.

**`the_recent_files_stay_after_a_restart`** (unit test; verifies FIND-4)

- Given the user opened `a.md`, then `b.md`, and quit.
- When the user starts zendo again, opens `c.md` and presses `alt-/`.
- Then the list shows `b.md`, then `a.md`.

## Detailed requirements

| ID      | Pattern    | Requirement                                                                                                                                           | Source           |
| ------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| FIND-5  | Ubiquitous | The system shall show in each row of the recent files the title or the file name, the path, and when the user opened the file.                        | Design           |
| FIND-6  | Event      | When a file shows in the note pane, other than in the preview of the file tree or of the find panel, the system shall make it the most recent file.   | Design           |
| FIND-7  | Unwanted   | If a recent file is not on disk, then the system shall not show it.                                                                                   | Design           |
| FIND-8  | Event      | When the user renames or moves a file in zendo, the system shall keep it in its place in the recent files with the new path.                          | Design           |
| FIND-9  | Event      | When the user types a query, the system shall list the files of the mode whose path has every typed word or whose text the mode searches (FIND-53) and has the query, without regard to letter case, in the order of the order button (FIND-61, FIND-62). | User, 2026-11-13; User, 2026-12-10 |
| FIND-14 | Ubiquitous | The system shall keep NOTE-13 and NOTE-14 in the find panel: `#` finds a tag or a requirement ID in every mode (FIND-32, FIND-33), and `?` asks the agent about all notes in Notes mode (FIND-30). | NOTE-13, NOTE-14 |
| FIND-15 | State      | While a Claude Code session or a terminal is on the full screen, the system shall open the find panel over it when the user runs the action `global.find` with a key that types no character, and not send the key to the program. | User, 2026-11-13 |
| FIND-17 | —          | Retired in revision 5: `/` in the notes list opens the find panel (FIND-22). | User, 2026-11-17 |
| FIND-16 | Unwanted   | If a file is hidden or in a hidden folder, or git or an `.ignore` file of the repository ignores it, then the system shall not search its path and its text (FILES-1). | FILES-1; Design |
| FIND-18 | State      | While the notes repo is on and the panel is in Notes mode, the system shall, by default (FIND-55), search the notes of the repository in the notes repo by path and by text (FIND-30, FILES-25). | User, 2026-11-13; User, 2026-12-10 |

Tests that verify detailed requirements: `the_row_shows_title_path_and_time` (FIND-5),
`a_tree_preview_is_not_recent` and `a_note_from_the_float_is_recent` (FIND-6), `a_deleted_file_is_not_recent` (FIND-7),
`a_rename_keeps_the_recent_place` (FIND-8), `a_query_finds_paths_then_text` (FIND-9),
`hash_finds_a_tag_in_docs` and `notes_mode_keeps_questions` (FIND-14),
`alt_slash_opens_find_over_a_full_screen_session` in `tests/sessions_term/terminal.rs` (FIND-15), `ignored_files_are_not_searched`
(FIND-16), and `a_query_finds_the_notes_of_the_notes_repo` (FIND-18).
