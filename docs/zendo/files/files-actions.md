---
status: "draft"
approved: "2026-11-17"
revision: "2"
date: "2026-11-17"
parent: "files.md"
prev: "files-view-column.md"
next: "files-undo.md"
level: "the actions on a file in the file tree: filter, rename, move, delete, new, add to the chat"
note: "Split from files.md revision 2 (user, 2026-11-14). Revision 2 (approved by the user on 2026-11-17): the filter moves from `/` to `` ` ``, `/` opens the find panel (FIND-22), and the filter gets the regex button (FILES-67). On 2026-11-18 the user made the status bar one line (PANES-49): FILES-16 moved the question into the line of the status bar; this change is not reviewed. On 2026-12-01 the user approved the new text of FILES-12 to 15, 18 and 67: a requirement names the action of the keymap, not its key. Issue #80 adds FILES-126, FILES-127 and FILES-129 to FILES-134, the delete of a folder. On 2026-12-27 the user accepted FILES-133 (the wait of 2 s) and FILES-134, in the words \"80 im ok with new reqs\", relayed; the text of FILES-126, FILES-127 and FILES-129 to FILES-132 waits for the review of the user; the rest of the document was approved on 2026-11-17 and 2026-12-01."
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
it after a `y`. `f3` makes a new file and `f4` a new folder; their field starts with the folder of
the selection, and `tab` completes a folder name. The question and its field take the line of the
status bar while the question is open (PANES-49).

`delete` on a folder asks; after `y` an empty folder goes, and a folder with files asks again with
its count. No unsaved text is lost: such a folder stays. Git cannot bring back a file that it does
not track; the question counts apart the files that the tree does not show: ignored, hidden, or
not text.

`ctrl-z` takes a delete, a rename, a move or a new file or folder back, and a delete keeps the
item in the trash of zendo for it ([Undo](files-undo.md)).

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| FILES-11 | Event | When the user types after `` ` `` in the file tree, the system shall show only the files whose path has every typed word, without regard to letter case. | User, 2026-11-12; key: User, 2026-11-17 |
| FILES-67 | Event | When the user clicks `[.*]` at the end of the filter line or runs the action `list.regex` in the filter of the file tree, the system shall match the typed text as a regular expression in the path, without regard to letter case, or as words again. | User, 2026-11-17 |
| FILES-12 | Event | When the user runs the action `tree.delete` on a file, the system shall ask, and delete the file only after the action `question.yes`. | User, 2026-11-12 |
| FILES-126 | Event | When the user runs the action `tree.delete` on a folder, the system shall ask, and after the action `question.yes` delete the folder when it is empty. | User, issue #80 |
| FILES-127 | Event | When the folder of an answered delete holds files or folders, the system shall ask again with the number of its files, of its folders and of its files that the tree does not show, and shall delete the folder with all that it holds only after the action `question.yes`. | User, issue #80 |
| FILES-133 | Unwanted | If a key of the action `question.yes` goes down before the second question of the delete of a folder shows, less than 2 s after it shows or after the last press or repeat of that key, or as a repeat that the terminal reports, then the system shall not take it as the answer. | User, issue #80; 2 s: accepted with this text, 2026-12-27 ("80 im ok with new reqs", relayed) |
| FILES-129 | Unwanted | If a file in the folder of a delete has text that is not saved or a backup that waits for the choice of the user, then the system shall delete nothing and shall name the file. | Design; issue #80 |
| FILES-130 | Unwanted | If the files or the folders in the folder of a delete changed after the system counted them for the question, then the system shall delete nothing and shall count them again for the question. | Design; issue #80 |
| FILES-131 | Unwanted | If the delete of a folder stops on a failure, then the system shall keep each file that it did not delete yet, and shall show the failure with the number of files deleted and left. | Design; issue #80 |
| FILES-132 | Ubiquitous | The delete of a folder shall change no file outside the folder, and shall remove a link in the folder as a link. | Design; issue #80 |
| FILES-134 | Unwanted | If the folder of a delete, or a folder in it, is the mount point of another file system, then the system shall delete nothing, shall not count what that file system holds, and shall name that folder as another disk mounted in the folder. | User, issue #80, 2026-12-27 |
| FILES-13 | Event | When the user runs the action `tree.rename` on a file and types a name, the system shall rename the file in its folder, keep the extension when the name has none. | User, 2026-11-12 |
| FILES-14 | Event | When the user runs the action `tree.move` on a file and types a folder of the repository, the system shall move the file there, make the folder when it is not there. | User, 2026-11-12 |
| FILES-15 | Event | When the user runs the action `tree.add_to_chat` on a file, the system shall add the file to the chat as an attachment and keep the focus in the tree. | User, 2026-11-12 |
| FILES-16 | Ubiquitous | The system shall ask the questions of a delete, a rename, a move and a new file or folder in the line of the status bar, in place of the key hints. | User, 2026-11-12; User, 2026-11-18 |
| FILES-18 | Event | When the user runs the action `tree.new_file` or `tree.new_folder`, the system shall ask for the path of a new file or folder, start the field with the folder of the selection, and complete a folder name on the action `question.complete`. | User, 2026-11-12 |
| FILES-19 | Event | When the user makes a new markdown file in a folder whose entry names a `template`, the system shall start the file from the template, with the title from the file name. | User, 2026-11-12 |

Tests that verify detailed requirements: `find_filters_files_by_name` (FILES-11), `the_tree_filter_takes_a_regex` (FILES-67),
`a_new_name_stays_in_the_folder_and_keeps_the_extension` (FILES-13),
`a_new_file_starts_from_the_template_of_its_folder` (FILES-19),
the tests of the delete of a folder in `library/folder_tests.rs` and `perform_folder_tests.rs`
(FILES-126 to FILES-134), and the flows in
`tests/ui_panes/ui_flows.rs` (FILES-11, FILES-14 to FILES-16, FILES-18, FILES-19).
