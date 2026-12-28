---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "files.md"
prev: "files-worktree-main.md"
next: "files-worktree-recap.md"
level: "the files of a submodule in the worktree changed view, in the delta of a file and in the worktree recap, and the commit of the submodule that they count from"
note: "From the request of the user on 2026-12-11 (issue #169). The user approved FILES-111 to FILES-116 on 2026-12-11, and that the recap sends no text of the files that git does not track in a submodule. On 2026-12-11 the user approved the new text of FILES-115 (any failure of git in a submodule) and FILES-116 (no text of a file that git does not track), from the boyscout review, and that FILES-115 states that no failure shows. Implemented in zendo 0.154.0."
---

# File tree: submodules in the worktree changed view

Parent: [File tree](files.md). Previous: [The base `main` of a worktree](files-worktree-main.md). Next:
[Worktree recap](files-worktree-recap.md).

The worktree changed view (`worktree Δ`) lists the files that differ from the merge base of `HEAD`
and the base of the checkout (FILES-27, FILES-81, FILES-100). A submodule is a repository in a
folder of the checkout; the commit of the checkout records one commit of the submodule (its
gitlink). Before this change, a changed submodule showed as one row `M <folder>`, and the delta of a
file in it read no base, so that the file looked new.

**The base of a submodule.** The base of the files of a submodule is the commit of the submodule
that the merge base of the checkout records, not a branch of the submodule (User, 2026-12-11). The
user chooses one base for the checkout (FILES-93), and the submodules follow it. A submodule inside
a submodule counts from the commit that the commit of the outer submodule records.

**The view.** In place of the row of a changed submodule, the view lists the files of the submodule
that differ from its base: new (also not tracked), changed, deleted and moved, with the letters of
FILES-83, under the folder of the submodule. A submodule that the merge base does not have is new:
each of its files is new. A submodule whose files do not differ, but whose recorded commit changed,
shows no row.

**The delta of a file.** The delta of a file of a submodule (WORK-14) reads the file at the commit
of the submodule that the commit of its base records. The same holds for the other bases of the
delta (WORK-6): `main` and git HEAD read the file at the commit of the submodule that they record.

**The recap.** The diff that the worktree recap sends (FILES-28, FILES-100) holds the changes of the
files of each submodule against its base, in place of the line of the changed commit. A file
that git does not track in a submodule shows in the view, but its text does not go into the recap
(User, 2026-12-11).

**When a submodule cannot be read.** A submodule that is not checked out, a submodule that the
checkout deleted, and a submodule whose changes git cannot list, as when its repository does not
have the recorded commit, stay one row of the submodule, as before. The row shows that the
submodule changed; no error shows (User, 2026-12-11).

## Architecturally significant requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| FILES-111 | Ubiquitous | The system shall list in the worktree changed view, in place of a changed submodule, the files of the submodule that differ from the commit of the submodule that the merge base of FILES-93 records, under the folder of the submodule, with the kinds of FILES-83. | User, 2026-12-11 |
| FILES-112 | Ubiquitous | The system shall open the delta of a file of a submodule with the text of the file at the commit of the submodule that the commit of the base of the delta records. | User, 2026-12-11 |

### Acceptance tests

The tests are in `tests/tree_worktrees/worktree_submodules.rs`.

**`a_submodule_lists_its_files_against_the_commit_of_the_base`** (unit test with a git repository;
verifies FILES-111, FILES-113, FILES-114)

- Given a checkout on a branch from `main`, with a submodule whose recorded commit and files
  changed after `main`: a committed change, a change that is not committed, a move, a new file that
  git does not track, and a submodule in the submodule with a changed file.
- When the worktree changed view lists the changes.
- Then it lists each changed file under the folder of the submodule with its kind, the file of the
  inner submodule too, and no row of the submodule itself.

**`the_delta_of_a_file_of_a_submodule_reads_the_recorded_commit`** (unit test with a git
repository; verifies FILES-112)

- Given the checkout of the test above.
- When the delta reads the base of the changed file of the submodule.
- Then the text is that of the commit of the submodule that `main` records, not that of the last
  commit of the submodule.

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| FILES-113 | Ubiquitous | The system shall count the files of a submodule inside a submodule from the commit that the commit of the outer submodule at its base records. | User, 2026-12-11 |
| FILES-114 | State      | While the merge base has no commit of a submodule, the system shall list each file of the submodule as a new file. | Design |
| FILES-115 | Unwanted   | If a submodule is not checked out, the checkout deleted it, or git cannot list its changes, as when its repository does not have the recorded commit, then the system shall list the submodule as one row, as for a file, and shall show no failure. | User, 2026-12-11 |
| FILES-116 | Ubiquitous | The system shall send in the diff of the worktree recap the changes of the files that git tracks in each submodule against its recorded commit, and shall not send the text of a file that git does not track in a submodule. | User, 2026-12-11 |

Tests that verify detailed requirements, in `crates/zendo-runtime/src/runtime/docs/tree_git_submodule_tests.rs`:
`a_submodule_that_is_not_there_stays_one_row` (FILES-115),
`the_recap_diff_shows_the_files_of_a_submodule` (FILES-116), and
`a_submodule_with_no_changed_file_shows_no_row` (FILES-111).
