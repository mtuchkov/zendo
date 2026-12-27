---
status: "draft"
approved: "2026-11-17"
revision: "2"
date: "2026-11-17"
parent: "files.md"
prev: "files-view-column.md"
next: "files-code.md"
level: "the actions on a file in the file tree: filter, rename, move, delete, new, add to the chat"
note: "Split from files.md revision 2 (user, 2026-11-14). Revision 2 (approved by the user on 2026-11-17): the filter moves from `/` to `` ` ``, `/` opens the find panel (FIND-22), and the filter gets the regex button (FILES-67). On 2026-11-18 the user made the status bar one line (PANES-49): FILES-16 moved the question into the line of the status bar; this change is not reviewed. On 2026-12-01 the user approved the new text of FILES-12 to 15, 18 and 67: a requirement names the action of the keymap, not its key. Issue #80 adds FILES-126 and FILES-127, the delete of a folder: their text waits for the review of the user; the rest of the document was approved on 2026-11-17 and 2026-12-01."
---

# File tree: actions

Parent: [File tree](files.md).

Keys in the file tree: `enter` opens a file; `a` adds the file to the chat; `/` opens the find panel
([Find: modes](../find-modes.md)).

`` ` `` filters the files by name: the tree becomes a flat list of the files whose path has every typed
word, `enter` opens the selected file, and `esc` shows the tree again with the match selected. The
filter line has the button `[.*]` at its end: a click on it or `alt-r` makes the typed text a
regular expression for the path, as in the find panel ([Find: regex](../find-regex.md)).

`f2` renames the selected file in its folder, `m` moves it to another folder, and `delete` deletes
it after a `y`. `delete` on a folder deletes the folder only while it is empty: a folder that holds
anything, also a file that the view does not show, stays as it is. `f3` makes a new file and `f4` a
new folder; their field starts with the folder of the selection, and `tab` completes a folder name.
The question and its field take the line of the status bar while the question is open (PANES-49).

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| FILES-11 | Event | When the user types after `` ` `` in the file tree, the system shall show only the files whose path has every typed word, without regard to letter case. | User, 2026-11-12; key: User, 2026-11-17 |
| FILES-67 | Event | When the user clicks `[.*]` at the end of the filter line or runs the action `list.regex` in the filter of the file tree, the system shall match the typed text as a regular expression in the path, without regard to letter case, or as words again. | User, 2026-11-17 |
| FILES-12 | Event | When the user runs the action `tree.delete` on a file, the system shall ask, and delete the file only after the action `question.yes`. | User, 2026-11-12 |
| FILES-126 | Event | When the user runs the action `tree.delete` on a folder, the system shall ask, and delete the folder only after the action `question.yes` and only while the folder is empty. | User, issue #80; Design (empty only, open for the user) |
| FILES-127 | Unwanted | If the folder of a delete holds a file or a folder, then the system shall delete nothing in it and shall show that the folder is not empty. | Design; issue #80 |
| FILES-13 | Event | When the user runs the action `tree.rename` on a file and types a name, the system shall rename the file in its folder, keep the extension when the name has none. | User, 2026-11-12 |
| FILES-14 | Event | When the user runs the action `tree.move` on a file and types a folder of the repository, the system shall move the file there, make the folder when it is not there. | User, 2026-11-12 |
| FILES-15 | Event | When the user runs the action `tree.add_to_chat` on a file, the system shall add the file to the chat as an attachment and keep the focus in the tree. | User, 2026-11-12 |
| FILES-16 | Ubiquitous | The system shall ask the questions of a delete, a rename, a move and a new file or folder in the line of the status bar, in place of the key hints. | User, 2026-11-12; User, 2026-11-18 |
| FILES-18 | Event | When the user runs the action `tree.new_file` or `tree.new_folder`, the system shall ask for the path of a new file or folder, start the field with the folder of the selection, and complete a folder name on the action `question.complete`. | User, 2026-11-12 |
| FILES-19 | Event | When the user makes a new markdown file in a folder whose entry names a `template`, the system shall start the file from the template, with the title from the file name. | User, 2026-11-12 |

Tests that verify detailed requirements: `find_filters_files_by_name` (FILES-11), `the_tree_filter_takes_a_regex` (FILES-67),
`a_new_name_stays_in_the_folder_and_keeps_the_extension` (FILES-13),
`a_new_file_starts_from_the_template_of_its_folder` (FILES-19),
`delete_and_yes_delete_an_empty_folder` (FILES-126),
`delete_of_a_folder_that_is_not_empty_deletes_nothing` (FILES-127), and the flows in
`tests/ui_panes/ui_flows.rs` (FILES-11, FILES-14 to FILES-16, FILES-18, FILES-19).
