---
status: "draft"
date: "2026-12-27"
parent: "file-writes.md"
prev: "waiting-backup.md"
level: "the quit that waits for the writes of zendo: what it waits for, the line of the wait, the offer to give a write up, and a write that fails"
note: "A draft for issue #73 (2026-12-27). The user decided (relayed) \"zendo should stop accepting user input and wait for background jobs completion\", and accepted the design of the wait (\"Yes for 73\", relayed). Split from File writes, which has no room for it. WRITE-41 to WRITE-43 and the list of the waiting writes wait for the review of the user."
---

# The quit waits

Parent: [File writes](file-writes.md).

When the user quits, zendo takes no more input and stays on the screen until its own writes end;
then it closes by itself (WRITE-7). The editor stays drawn, and the agents, the terminals and the
clock keep moving. A resize draws the screen again.

## What the quit waits for

The waiting writes of WRITE-7 are: a write in the queue; a version that is not saved, also after a
write that failed, which gets one more try; the write of a choice in a conflict; the save of a large
document, with the scan after it and the save of the edits typed during it (DOC-36); a move of a
note; a file operation; a write of the config or the keymap; and a write of a file of zendo in
`.zendo`. The runtime tells the core whether such a change in order still waits or runs; the core
decides whether the quit waits. The signals and the log of the agent and the other commands in
order are not waited for.

The quit does not wait for the agent sessions, the terminals, the language servers, the network,
the notes sync or the board. They keep the time limit of the end of the exit, as does a write that
waits for the choice of a version (WRITE-34). A lost terminal and a kill keep that time limit and
the backup of FAIL-7, because no screen can show an offer.

## The line of the wait

The bottom row shows one line, for example `saving big50.md… zendo closes when it is done · 7 s`,
or `saving big50.md and 2 more files… zendo closes when they are done · 1 of 3 · 7 s` (WRITE-41).
When a write gives no answer for 10 s, the line offers the quit key first, so that a narrow
screen keeps it: `^q: quit now, the edits of big50.md are lost · saving big50.md… no answer for
12 s` (WRITE-42).
Only from then does the quit key end zendo; the terminal after the exit names the file and its
backup `name~~`. The key gives up the files of the offer and the changes in order, which can wait
behind them. What the user gave up stays given up, also when the question about the running agent
sessions keeps zendo open: the quit again does not wait for it. A file stays given up while its
write waits, and the changes in order until the runtime tells that none waits; the core asks for
that fact also with no quit asked while it keeps a give up.

## A write that fails

A failed write of a document or a note, also the save of a large document, keeps zendo open with
the text (WRITE-43). A failed write of the config or the keymap, a failed file operation and a failed
write of a file of zendo do not: the status bar shows the failure (FAIL-1), zendo closes when the
other writes end, and the terminal after the exit names the file and the error, as the screen is
gone then.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-41 | State | While the quit waits for writes, the status bar shall show one line that names the files that it waits for, says that zendo closes when they end, and counts the seconds of the wait and, for more than one file, the files written. | Issue #73 |
| WRITE-42 | Unwanted | If a write that the quit waits for has given no answer for 10 s, then the system shall name in the line of WRITE-41 the quit key and the files whose edits a quit now loses, and at that key shall end without those writes and name the files and their backups `name~~` after the exit (FAIL-6, FAIL-7). | Issue #73 |
| WRITE-43 | Unwanted | If a write that the quit waits for fails, then the system shall show the failure in the status bar, and shall stay open with the text marked as not saved for a document or a note (WRITE-3), or name the file and the error after the exit for any other write (FAIL-6). | Issue #73 |

Tests that verify detailed requirements: `the_wait_line_names_the_file_and_counts` (WRITE-41);
`the_quit_key_does_nothing_before_the_offer`, `the_quit_key_after_the_offer_leaves_and_names_the_file`
(WRITE-42); `a_failed_save_while_waiting_keeps_zendo_open_with_the_edit`,
`a_failed_write_in_order_at_the_quit_is_named_after_the_exit` (WRITE-43). The snapshot
`tests/snapshots/quit-waits.frames` shows the line at 0 s, 1 s and 2 s and the offer at 10 s.
