---
status: "implemented"
approved: "2026-11-29"
revision: "1"
date: "2026-11-21"
parent: "file-writes.md"
prev: "other-writers.md"
next: "waiting-backup.md"
level: "unsaved text and a change of the file from outside: the silent merge, the conflict with its two versions, and the later reconcile"
note: "From the decisions of the user of 2026-11-21 on conflicts, and from the part Other writers of the chapter File writes and external consistency of the zendo book. On 2026-12-07 the user chose the backup name `name~~` in place of `name~`, so that the backups of Emacs and vim do not block a save; the texts of WRITE-19, WRITE-20, WRITE-26, WRITE-27, of the prose and of the acceptance tests changed with it. On 2026-12-08 the user approved WRITE-34, the quit while a text of zendo waits for the choice of a version. On 2026-12-09 the user approved the words the base in place of the base hash in the prose, as in WRITE-10 to WRITE-15."
---

# Write conflicts

Sources: the decisions of the user on 2026-11-21; the part "Other writers" of the chapter
[File writes and external consistency](../../../book/14-file-writes.md) of the zendo book.

Parent: [File writes](file-writes.md). The base and the watch of the folder are in
[Other writers](other-writers.md). The merge with OT and its undo are in
[Undo in documents](../../panes/text-input/undo-documents.md).

## The silent merge

The file of a document changes on the disk while the editor has unsaved text. OT moves the unsaved
text over the change from outside (UNDO-13). Where it can, zendo asks no question.

## A conflict

OT cannot prevent all conflicts. When the unsaved text and the change from outside conflict, zendo
loses neither text:

- the file keeps the version from outside;
- `name~~` gets the text of zendo;
- zendo handles them as two separate versions and suggests that the user choose one;
- zendo shows which changes of `name~~` are lost with the version from outside, and Claude explains
  them.

While a file has a `name~~` that is not reconciled, zendo does not write that file: the backup of
a new write would replace the text in `name~~`. The requests wait in the queue of the path
([WRITE-2](file-writes.md)) until the user decides (User, 2026-11-21).

A conflict that the executor finds before a write ([WRITE-10](other-writers.md)) goes the same way
(Design). So does the backup `name~~` that a stopped write left: it is for the reconcile at the
recovery ([WRITE-23](file-writes.md)).

## The later step

The user planned a reconcile for a later step (User, 2026-11-21): the conflict resolution of git
for a file under git, parked (WRITE-21); for each other file, a split of the operations
of zendo at the modified time (WRITE-22); a three-way merge view, deferred with the case where
Claude is off. Until then, the user chooses one of the two versions.

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-12 | Unwanted | If the file of a document with unsaved changes changes on the disk, and OT can move the unsaved text over the change, then the system shall merge the two and shall ask no question. | User, 2026-11-21; UNDO-13 |
| WRITE-18 | Unwanted | If the unsaved text of a document and a change of its file on the disk conflict, then the system shall lose neither text, and the user shall decide. | User, 2026-11-21 |
| WRITE-26 | State | While a file has a `name~~` that is not reconciled, from a conflict or from a write that did not end, the system shall not write that file. | User, 2026-11-21 |
| WRITE-27 | Unwanted | If a file has a backup `name~~` and neither of the two holds valid content, then the system shall show a failure that names the backup and the step for the user, and shall write and delete neither file. | User, 2026-11-28 |
| WRITE-28 | Event | When the file changes while the failure of WRITE-27 shows, the system shall look at the file and its backup again as at the start. | User, 2026-11-28 |
| WRITE-29 | Unwanted | If the file or its backup does not hold the version that the conflict showed when the user chooses, then the system shall change neither file and shall show the conflict again. | User, 2026-11-28 |

### Acceptance tests

**`a_change_from_outside_merges_with_no_question`** (scenario test, `tests/tree_worktrees/file_watch.rs`; verifies WRITE-12)

- Given a note in write mode with an unsaved word in its last paragraph.
- When the fake disk sends the event that the first paragraph changed.
- Then the editor has both changes, and the screen shows no question.

**`a_conflict_keeps_both_versions`** (scenario test, `tests/editor/write_conflicts.rs`; verifies
WRITE-18)

- Given a note in write mode with an unsaved change of its first line.
- When the fake disk sends the event that the same line changed.
- Then the file has the version from outside, `name~~` has the text of zendo, and the screen asks
  the user to choose a version and shows the changes of `name~~` that can be lost.

**`no_write_while_a_backup_waits`** (scenario test, `tests/editor/write_conflicts.rs`; verifies
WRITE-26)

- Given a note with a conflict: `name~~` holds the text of zendo, and the user did not decide.
- When the user types a word, and the delay of the save goes by.
- Then the disk gets no write of the note, and `name~~` still holds its text; after the user
  chooses a version, the waiting write runs.

**`no_valid_version_shows_a_failure_and_looks_again`** (scenario test, `tests/editor/write_conflicts.rs`; verifies WRITE-27, WRITE-28)

- Given a note and its `name~~`, neither with valid text.
- When zendo starts, and then the note gets valid text.
- Then the failure names `name~~` and the step, no file changes, and then the question shows.

**`a_choice_over_a_changed_file_shows_the_conflict_again`** (scenario test, `tests/editor/write_conflicts.rs`; verifies WRITE-29)

- Given a conflict, and a change of the file after the question.
- When the user chooses a version.
- Then no file changes, and the question shows again.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-19 | Event | When a conflict occurs, the system shall keep the version from outside in the file and the text of zendo in `name~~`, as two separate versions, and shall suggest that the user choose one. | User, 2026-11-21 |
| WRITE-20 | Event | When the system asks the user to choose a version, the system shall show the changes of `name~~` that are lost with the version from outside, and Claude shall explain them. | User, 2026-11-21 |
| WRITE-34 | Unwanted | If the user quits while a text of zendo waits for the choice of a version and `name~~` does not hold that text, then the system shall not quit at the first quit, shall name the file and the question in the status bar, and shall quit at a second quit; the exit shall not wait for a write that waits for a choice. | User, 2026-12-08 |
| WRITE-21 | Optional | Where the file is under git, the system shall give a conflict to the conflict resolution of git. | User, 2026-11-21 |
| WRITE-22 | Optional | Where the file is not under git, the system shall count the change from outside as made at the modified time of the file, shall split its own operations into those before and those after that time, shall apply as many as it can, and shall show the edits that can be lost before it asks the user. | User, 2026-11-21 |
