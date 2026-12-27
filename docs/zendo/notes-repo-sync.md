---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "notes-repo.md"
next: "length.md"
level: "the sync of the notes repo by several zendo processes: the lock of the sync, the lock of the index of git, offline and the failures"
note: "Split from notes-repo.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Not reviewed by the user, except NOTESREP-20 and NOTESREP-21, which the user approved on 2026-12-09."
---

# Sync of the notes repo

The notes repo, its folders and its commits at an interval are in [Notes repo](notes-repo.md). This
document states how several zendo processes share the sync, and what the sync does when git
fails.

Several zendo processes of one user share one notes repo, so only one of them runs git in it at a
time: each sync holds a lock on `~/.zendo/notes-sync.lock`, and the file names the pid and the
folder of the holder.

## Detailed requirements

| ID          | Pattern    | Requirement                                                                                                                         | Source           |
| ----------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| NOTESREP-15 | State      | While another zendo process of the user syncs the notes repo, the system shall skip the sync of this interval and shall not show an error. | User, 2026-11-18 |
| NOTESREP-16 | Unwanted   | If a commit fails because `.git/index.lock` exists, then the system shall try again at the next interval and show the problem only after three failures in a row. | User, 2026-11-18 |
| NOTESREP-17 | Event      | When a commit of the notes works after a failure, the system shall remove the failure from the status. | User, 2026-11-18 |
| NOTESREP-18 | Ubiquitous | `zendo doctor` shall show the pid and the folder of the zendo that syncs the notes repo now, and report a `.git/index.lock` older than one minute while no zendo syncs. | User, 2026-11-18 |
| NOTESREP-19 | State      | While the status shows that the notes are offline, the system shall try the remote at each interval, also with nothing to push, and remove "offline" from the status when the remote answers. | User, 2026-11-18 |
| NOTESREP-20 | Unwanted   | If the system ends its own git of the notes sync at the time limit, and the lock file of the index that this git left is unchanged at the next interval, then the system shall delete that lock file and sync. | User, 2026-12-09 |
| NOTESREP-21 | Ubiquitous | The system shall not delete a lock file of the index that any other process left, nor one that it cannot show to be its own (no `/proc`: the lock stays and is shown). | User, 2026-12-09 |

Tests that verify detailed requirements: `a_busy_lock_skips_the_interval_without_an_error`,
`a_second_taker_waits_until_the_first_lets_go`, `take_within_waits_a_bounded_time`,
`a_lock_file_that_cannot_open_does_not_stop_the_sync`, `exit_with_a_busy_lock_says_who_syncs`
(NOTESREP-15), `index_lock_shows_after_three_failures_and_then_clears` (NOTESREP-16, NOTESREP-17),
`a_failure_clears_without_a_new_note` (NOTESREP-17), `an_old_index_lock_without_a_sync_is_stale`
(NOTESREP-18), `offline_clears_when_the_network_comes_back` (NOTESREP-19); the tests of the lock of
the index in `crates/zendo-runtime/src/setup/sync/git_tests.rs` (NOTESREP-20, NOTESREP-21).
