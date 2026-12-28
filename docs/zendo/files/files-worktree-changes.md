---
status: "implemented"
approved: "2026-12-01"
revision: "1"
date: "2026-12-01"
parent: "files.md"
prev: "files-worktree.md"
next: "files-worktree-base.md"
level: "the kinds of change in the worktree changed view, and the way from the old place of a moved file to the new one and back"
note: "From the request of the user on 2026-12-01 (moves in the worktree delta, new and changed files told apart). The user approved the requirements and the letters of git on 2026-12-01, and added the way back. Implemented in zendo 0.139.162."
---

# File tree: kinds of change in the worktree changed view

Parent: [File tree](files.md). Sibling: [Worktree views](files-worktree.md).

The worktree changed view (`worktree Δ`) lists the files of a worktree that differ from the merge
base of its branch and `main`, or `origin/main` without a local `main` (FILES-27), or another base that the user chose (FILES-100). Today a new file and a changed file look the same, and a
moved file shows as two rows that do not know each other: its old place, struck, and its new place.

**The kinds of change.** A column left of each file name tells the kind of its change, with the
letters of `git status`: `A` a new file, also one that git does not track yet; `M` a changed file;
`D` a deleted file, struck as before (FILES-35); `R` a moved or renamed file. The open file keeps
its dot `•` after the letter (the user, 2026-12-01).

**A moved file.** A move shows on two rows. The row of the old place is struck, as a deleted file,
and names the new place after an arrow, with a button `[→]`; a long place gives way from its left,
so that the button stays on the row. The row of the new place has a button
`[←]` that leads back to the old place. A click on `[→]`, or `enter` on the row of the old place,
selects the new place and opens the file; a click on `[←]` selects the row of the old place.

**Where the pairs come from.** git pairs a deleted and a new file of its index or of a commit
when their contents are similar enough (rename detection); a file that a move also rewrote shows
as a deleted and a new file. zendo pairs the moves that it made itself in that worktree: a rename or
a move of the tree (Actions); the state keeps them, so they pair after a restart too (the user,
2026-12-01). A move in the file system that neither git nor zendo saw, such as `mv` in a terminal
before `git add`, stays a deleted row and a new row. zendo reads the pairs of git itself from the
output of the git that it runs already (no new program).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| FILES-86 | Event | When the user clicks `[→]`, or presses `enter` on the row of the old place of a moved file, the system shall select the row of the new place and open its file; when the user clicks `[←]`, the system shall select the row of the old place. | User, 2026-12-01 |

### Acceptance tests

**`a_move_leads_to_its_new_place_and_back`** (unit test with a git repository; verifies FILES-83 to
FILES-87)

- Given a worktree with a file that `git mv` moved, a new file and a changed file.
- When the worktree changed view shows, the user clicks `[→]` on the old place, then `[←]`.
- Then the rows show `R`, `A` and `M`, the old place names the new one, the first click opens the
  file at its new place, and the second selects the old place.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| FILES-83 | Ubiquitous | The system shall show, left of each file of the worktree changed view, the kind of its change: `A` for a new file, `M` for a changed file, `D` for a deleted file and `R` for a moved or renamed file; the open file shall have its dot after the letter. | User, 2026-12-01 |
| FILES-84 | Ubiquitous | The system shall show the old place of a moved or renamed file as a struck row that names the new place, with a button `[→]`. | User, 2026-12-01 |
| FILES-85 | Ubiquitous | The system shall show the new place of a moved or renamed file with a button `[←]` that leads to its old place. | User, 2026-12-01 |
| FILES-87 | Ubiquitous | The system shall pair the old and the new place of a file from the moves that git detects between the merge base and the worktree, and from the moves that zendo made in that worktree, also in an earlier run; a move that neither git nor zendo saw shall show as a deleted and a new file. | User, 2026-12-01 |

The failure default applies ([Failures](../failures.md)): when git fails, the view shows its error
as it does today, and no pair shows.
