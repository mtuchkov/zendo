---
status: "draft"
date: "2026-12-27"
parent: "file-writes.md"
prev: "waiting-backup.md"
level: "the quit that waits for the writes of zendo: the question first, what it waits for, the line of the wait, and the window of the quit for a write that fails or gives no answer"
note: "A draft for issue #73 (2026-12-27). The user decided (relayed) \"zendo should stop accepting user input and wait for background jobs completion\", and accepted the design of the wait (\"Yes for 73\", relayed). Split from File writes, which has no room for it. WRITE-41 to WRITE-43 and the list of the waiting writes wait for the review of the user. User decisions of 2026-12-28 (relayed, \"447 ok\"): any failed write at the quit keeps zendo open; one window for a failed write and for a write with no answer for 10 s, with try again, force close and back; the window looks like the other popups; the question about the running sessions comes before the wait. WRITE-42 and WRITE-43 changed, WRITE-44 and WRITE-45 are new; they wait for the review of the user."
---
# The quit waits

Parent: [File writes](file-writes.md).

When the user quits, zendo first asks about the agent sessions and terminal commands that run, as
before (SESSIONS-6, TERM-18, BG-4); the question can keep zendo open. Then zendo takes no more
input and stays on the screen until its own writes end, and closes by itself (WRITE-7). The editor
stays drawn, and the agents, the terminals and the clock keep moving. A resize draws the screen
again.

## What the quit waits for

The waiting writes of WRITE-7 are: a write in the queue; a version that is not saved, also after a
write that failed, which gets one more try; the write of a choice in a conflict; the save of a large
document, with the scan after it and the save of the edits typed during it (DOC-36); a move of a
note; a file operation; a write of the config or the keymap; and a write of a file of zendo in
`.zendo`. The runtime tells the core whether such a change in order still waits or runs; the core
decides whether the quit waits. The signals and the log of the agent and the other commands in
order are not waited for.

The quit does not wait for the agent sessions, the terminals, the language servers, the network,
the notes sync or the board, which keep the time limit of the end of the exit. A lost terminal and
a kill keep that time limit and the backup of FAIL-7, because no screen can show the window.

## The line of the wait

The bottom row shows one line, for example `saving big50.md… zendo closes when it is done · 7 s`,
or `saving big50.md and 2 more files… zendo closes when they are done · 1 of 3 · 7 s` (WRITE-41).

## The window of the quit

A write that fails, and a write with no answer for 10 s, open one window, in the style of the other
popups of zendo: the title says how many files cannot be saved, each file has a row with its error
or its seconds with no answer, a line says that a forced close loses these edits, and three buttons
answer it, each with its key and a click (WRITE-42, WRITE-43). While it shows, only its answers
take input:

- `r`, try again: each failed write goes again, and the wait goes on; a write with no answer keeps
  waiting (WRITE-45). A write that the core cannot build again, such as a write of the config or
  the keymap, stays in the window until the user forces the close or goes back.
- `f`, force close: zendo ends without the writes of the window; the terminal after the exit names
  each file, its error, and the backup `name~~` of a write that stopped (WRITE-44).
- `esc`, back: the window and the quit end, and zendo takes input again, with the text kept
  (WRITE-45).

`r` and `f` are actions of the keymap (KEYMAP-5).

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-41 | State | While the quit waits for writes, the status bar shall show one line that names the files that it waits for, says that zendo closes when they end, and counts the seconds of the wait and, for more than one file, the files written. | Issue #73 |
| WRITE-42 | Unwanted | If a write that the quit waits for has given no answer for 10 s, then the system shall show the window of the quit, with the file, the seconds with no answer, and the keys to try again, to force the close and to go back. | Issue #73 |
| WRITE-43 | Unwanted | If a write that the quit waits for fails, then the system shall stay open, shall keep the text as not saved, and shall show the window of the quit with each failed file and its error. | Issue #73 |
| WRITE-44 | Event | When the user presses the key to force the close in the window of the quit, the system shall end without the writes of the window and shall name each file, its error or its backup `name~~` after the exit (FAIL-6, FAIL-7). | Issue #73 |
| WRITE-45 | Event | When the user presses the key to try again in the window of the quit, the system shall send each failed write that it can build again and shall go on waiting; when the user presses `esc`, the system shall close the window, end the quit and take input again. | Issue #73 |

Tests that verify detailed requirements: `the_wait_line_names_the_file_and_counts` (WRITE-41);
`no_window_before_10_s_with_no_answer`, `the_window_after_10_s_names_the_file_and_force_closes`,
`the_window_opens_after_10_s_with_no_answer` (WRITE-42); `a_failed_save_while_waiting_opens_the_window`,
`a_failed_write_shows_in_the_window_and_holds_the_quit`,
`a_failed_write_in_order_at_the_quit_opens_the_window` (WRITE-43); `a_forced_close_ends_the_wait`
(WRITE-44); `try_again_sends_what_can_go_again_and_back_ends_the_quit`,
`try_again_writes_a_failed_note_again` (WRITE-45). The snapshots `tests/snapshots/quit-waits.frames`
(the line at 0 s, 1 s and 2 s, the window at 10 s) and `tests/snapshots/quit-window.frames` (two
files) show them.
