---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "files.md"
prev: "files-actions.md"
next: "files-code.md"
level: "the undo of the file actions of the file tree, and the trash that keeps a deleted file for it"
note: "New for issue #80 (2026-12-27): ctrl-z in the file tree undoes the newest delete, rename, move or new file or folder after a question; the trash `<project>/.zendo/trash` keeps up to 1 GB, the oldest goes first, no item goes for its age; a delete is a rename into it, zendo copies nothing; an item that cannot be kept is named before the answer; the undo list is per workspace (F5 to F10), does not depend on the view, and is a part of the persisted undo history (UNDO-4); a rename, move or new item counts by its identity only, a delete also by size and time (waits for the user); at most 100 tree actions per workspace (waits for the user); git does not see the trash, by a `.gitignore` in the trash itself. On 2026-12-27 the user accepted (relayed: \"80 ok\") FILES-136 and FILES-138, but for its compare by identity only, which waits for the user, the trash in the project, 1 GB with the oldest first and no time limit, 256 MB for one item, and the three warnings of a delete that cannot be undone; the other texts wait for the review of the user word for word."
---

# File tree: undo

Parent: [File tree](files.md). Before: [Actions](files-actions.md).

`ctrl-z` in the file tree takes back the newest file action of the active workspace (F5 to F10)
after a question in the status bar (FILES-16). A delete moves the item into the trash of zendo,
`<project>/.zendo/trash`, by a rename; the trash holds at most 1 GB, the oldest go first.

## Architecturally significant requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| FILES-135 | Event      | When the user runs the action `tree.undo` in the file tree, the system shall ask `restore <name>? y / n` for a delete, `rename <new> back to <old>? y / n` for a rename, `move <name> back to <folder>/? y / n` for a move, or `remove the new <name>? y / n` for a new file or folder, and shall undo the action only after the action `question.yes`. | User, 2026-12-27; texts: Design |
| FILES-136 | Ubiquitous | The system shall keep for each workspace one undo list of the deletes, renames, moves and new files and folders of the file tree, in `.zendo/db.log.json` beside the loglets of the documents of that workspace (UNDO-4) and apart from them. The list shall not depend on what the tree shows or on the open document. The system shall keep the list and its order over a restart. When the user runs `tree.undo`, the system shall take back the newest action of the list of the active workspace, also when the tree does not show its item. When the list is empty, the system shall say that there is nothing to undo. | User, 2026-12-27 |
| FILES-137 | Event      | When the user answers a delete of an item that the trash can keep, the system shall move the item with all that it holds into the trash `<project>/.zendo/trash` by a rename, and shall copy no file. | User, 2026-12-27 |
| FILES-138 | Unwanted | If the place of an undo is taken, its item has text that is not saved, its item is not there, the trash dropped it for size, the trash does not hold it, the identity of its item differs from the entry, or for a delete the size or the time of change of the item in the trash differ from the entry, then the system shall change no file and shall say the cause. For each cause but a taken place and unsaved text, the system shall also take the action out of the list. | User, 2026-12-27 |
| FILES-139 | Unwanted   | If the trash cannot keep the item of a delete, then the system shall say it and why in the question of the delete before the user answers, and shall delete the item for good after the action `question.yes`. | User, 2026-12-27 |

### Acceptance tests

**`a_deleted_file_comes_back`** (unit test with the runtime; verifies FILES-135 to FILES-137)

- Given `docs/zendo/notes.md`. When the user deletes it with `y`, then undoes with `y`.
- Then the trash holds it after the delete, and after the undo it has its text again.

**`an_undo_into_a_taken_place_changes_nothing`** (unit test with the runtime; verifies FILES-138)

- Given a deleted file, and a new file at its place. When the user undoes the delete.
- Then both files keep their text, and the status bar says that the place is taken.

**`an_item_outside_the_trust_is_named_before_the_answer`** (unit test with the runtime; verifies
FILES-139)

- Given a link in the repository to a folder outside the trusted folder.
- When the user deletes a file in it. Then the question says that the delete cannot be undone.

Other tests that verify FILES-136: `a_delete_comes_back_after_a_restart`,
`the_undo_does_not_depend_on_the_view`, `each_workspace_undoes_its_own_edits`, and those of
`library/undo_tests.rs` and `storage/logs_tests.rs`.

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| FILES-140 | Unwanted   | If the item of a delete is outside the folder that the user trusted (TRUST-3), then the system shall ask `delete <name>? it is outside the folder you trusted: this delete cannot be undone. y / n`. | User, 2026-12-27 |
| FILES-141 | Unwanted   | If the item of a delete is on another file system than the trash, then the system shall ask `delete <name>? it cannot be kept for undo on this disk: this delete cannot be undone. y / n`. | User, 2026-12-27 |
| FILES-142 | Unwanted   | If the item of a delete holds more than 256 MB, then the system shall ask `delete <name>? it is too large to keep (over 256 MB): this delete cannot be undone. y / n`, and shall stop to count the size of a folder at 256 MB. | User, 2026-12-27; 256 MB: Design |
| FILES-143 | Ubiquitous | The file tree, the find panel and the watch of the disk shall not show the trash. | User, 2026-12-27 |
| FILES-144 | Event      | When zendo starts, and after each delete into the trash, the system shall remove the oldest items of the trash until it holds at most 1 GB. | User, 2026-12-27 |
| FILES-145 | Unwanted   | If the item of an answered delete cannot go into the trash although its question said that the trash keeps it, then the system shall delete nothing and shall say why. | Design |
| FILES-146 | Unwanted   | If another run of zendo changed `.zendo/db.log.json` after this run last read or wrote it, then the system shall not write the file and shall say that another zendo keeps the undo history of the project. | Design |
| FILES-149 | Ubiquitous | The trash shall hold a `.gitignore` with `*`, so that git does not see the trash, and the system shall change neither the `.gitignore` of the repository nor `.git/info/exclude` for it. | User, 2026-12-27 |
| FILES-150 | Ubiquitous | The system shall keep at most 100 actions in the undo list of the file tree of each workspace, and drop the oldest first. | Design, 2026-12-27; waits for the user |
| FILES-151 | Event | When zendo starts, the system shall move each folder `.<name>.zendo-delete-<pid>-<n>` of an unfinished delete whose process `<pid>` does not run back to `<name>` when `<name>` is free, and say so, else name its whole path, and shall delete none. | Design (waits for the user) |

The thread, the session and the edit history of a deleted file do not come back with it.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Does the text undo of a deleted file come back with a restore? Today it goes at the delete. | FILES-135 | User |
