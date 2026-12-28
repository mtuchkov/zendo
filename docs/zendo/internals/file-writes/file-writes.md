---
status: "draft"
approved: "2026-11-29"
revision: "2"
date: "2026-11-21"
parent: "../internals.md"
prev: "../frame-and-budget-measurements.md"
next: "../document/document.md"
children:
  - "other-writers.md"
  - "write-conflicts.md"
  - "waiting-backup.md"
  - "quit-waits.md"
  - "quit-services.md"
level: "the write of user data by the runtime: the queue of a path, the write itself, a failure, the saved state, the exit"
note: "From the chapter File writes and external consistency of the zendo book, the target architecture (User, 2026-11-20). The write in place is the decision of the user of 2026-11-21 (the book takes priority, ADR 0029); failures.md follows it in its revision 2. On 2026-12-07 the user chose the backup name `name~~` in place of `name~`, so that the backups of Emacs and vim do not block a save; the texts of WRITE-8, WRITE-23, WRITE-24 and of the section How a file is written changed with it. On 2026-12-08 the user approved the new text of WRITE-4: the 300 ms and the quit that waits for writes. Revision 1 was approved by the user on 2026-11-29 and implemented. Revision 2, a draft for issue #73 (2026-12-27): the user decided (relayed) \"zendo should stop accepting user input and wait for background jobs completion\", and accepted the design of the wait (\"Yes for 73\", relayed); WRITE-7 changed: once the steps of the quit decided it, the quit waits with no time limit and for more kinds of writes, and ends when they and the stop of the services end; WRITE-41 to WRITE-55 and the list of the waiting writes are new, in the children The quit waits and The stop of the services, with the draft decision record ADR 0056; the sentences wait for the review of the user."
---

# File writes

Sources: the chapter [File writes and external consistency](../../../book/14-file-writes.md) of the
zendo book.

Parent: [Internals of the TUI](../internals.md). Children: [Other writers](other-writers.md),
[Write conflicts](write-conflicts.md), [A backup that waits](waiting-backup.md),
[The quit waits](quit-waits.md) and [The stop of the services](quit-services.md). The [failure default](../../failures.md) holds for each
write (FAIL-1 to FAIL-3, FAIL-7). The decision for the write in place is in
[ADR 0029](../../../architecture/decisions/0029-user-data-written-in-place-with-a-backup.md).

The write of notes and of the config is the most dangerous IO: an error can lose data of the user.
It has rules on top of the usual [commands](../commands.md).

## One queue for one path

The user edits a note fast, and the core asks to write it three times: A, B, C. Three writes in
parallel can finish in any order, and the disk can have B. So each path has its own queue: one
write runs, and of the waiting requests only the last one stays. A was written, B and C waited:
the runtime writes C and skips B.

## How a file is written

1. The executor copies the file to a backup, `name~~`.
2. It truncates the file and writes the new content in place. The write is synchronous: when it
   ends, the data is on the disk.
3. After a success, the executor deletes the backup. After a failure, it restores the file from
   the backup.

A write changes only the content of the one file that its command names (FAIL-3). The file keeps
its identity: its links, its owner and its permissions stay, and a watcher of the file sees the
change. The cost: a reader can see a partial file during the write, and the backup
stays if zendo stops during the write. The recovery uses that backup
(User, 2026-11-21).

## A failure, the saved state, the exit

A write that fails loses no text (WRITE-3). Ten changes in sequence give one write (WRITE-9). The
quit waits for the writes (WRITE-7).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-1 | Ubiquitous | The runtime shall run at most one write for one path at one time. | User, 2026-11-20 |
| WRITE-2 | State | While a write of a path runs, the runtime shall keep only the last new request for that path, and shall write it when the running write ends. | User, 2026-11-20 |
| WRITE-3 | Unwanted | If a write fails, then the runtime shall send the message of the failure, the model shall keep the data marked as not saved, and the status bar shall show the failure. | User, 2026-11-20; FAIL-1 |
| WRITE-4 | State | While a write runs or waits for longer than 300 ms, or while the quit waits for writes, the status bar shall show it. | User, 2026-11-20; User, 2026-12-08 |
| WRITE-5 | Ubiquitous | A write shall keep the identity of the file: its links, its owner and its permissions; its backup shall have the permissions of the file. | User, 2026-11-20; User, 2026-11-28 |
| WRITE-6 | Unwanted | If the write of the new content fails, then the executor shall restore the file from its backup. | User, 2026-11-20; FAIL-2 |
| WRITE-7 | Event | When the steps of the quit decided the quit, the system shall complete the waiting writes of [The quit waits](quit-waits.md) with no time limit, and shall end when they and the stop of WRITE-46 end. | User, 2026-11-20; User, 2026-11-28; Issue #73 |

### Acceptance tests

**`writes_to_one_path_run_one_at_a_time`** (unit test of the writer with a fake disk; verifies WRITE-1, WRITE-2)

- Given a fake disk that holds the write A of a note.
- When the core asks for the writes B and C of the same note, and the test lets the disk go.
- Then the disk got A and then C, never B, and never two writes of the note at one time.

**`a_failed_write_keeps_the_text_as_not_saved`** (scenario test with fake services; verifies WRITE-3, WRITE-4)

- Given a note in write mode, and a fake disk that holds the write and then fails.
- When the user types a word.
- Then the status bar shows the write while it runs and the failure after it, and the editor has
  the word, marked as not saved.

**`a_write_keeps_the_identity_of_the_file`** (unit test; verifies WRITE-5)

- Given a file with a second hard link and the permissions `0600`.
- When zendo writes new content to the file.
- Then the second link shows the new content, the permissions are `0600`, and no backup stays.

**`a_failed_write_restores_the_file`** (unit test; verifies WRITE-6)

- Given a file, and a write that stops after half of the new content with an error.
- When zendo writes the file.
- Then the file has the content that it had before, and no backup stays.

**`the_exit_waits_for_the_writes`** (scenario test with fake services, `crates/zendo-runtime/src/runtime/exit_tests.rs`; verifies WRITE-7)

- Given a fake disk that holds a write, and a second run whose disk never answers.
- When the user quits.
- Then the screen names the file; the first run ends after the write; the second waits past 3 s,
  opens the window at 10 s with no answer and ends at its force close, naming the file and backup.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-8 | Event | When the executor writes a file, it shall copy the file to the backup `name~~`, write the new content in place and to the disk, and then delete the backup. | User, 2026-11-20 |
| WRITE-30 | Ubiquitous | A write shall remove only the backup that it made. | User, 2026-11-28 |
| WRITE-9 | Ubiquitous | The saved part of the model shall have a version; when the version changes, the runtime shall write the file after a debounce, and no component shall start the save. | User, 2026-11-20 |
| WRITE-32 | Ubiquitous | A change that only fits loaded data to the screen shall not count as a change of the saved part of the model. | User, 2026-11-28 |
| WRITE-23 | Event | When zendo finds the backup `name~~` of a write that did not end, the system shall reconcile the file and the backup as the two versions of a conflict (WRITE-18 to WRITE-20). | User, 2026-11-21 |
| WRITE-24 | Ubiquitous | The file tree, find, the git status and the watch of the folder shall not show a backup `name~~`, and shall not take it as a change from outside. | User, 2026-11-21 |
