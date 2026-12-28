---
status: "draft"
date: "2026-12-27"
parent: "file-writes.md"
prev: "waiting-backup.md"
level: "the quit that waits for the writes of zendo: the question first, what it waits for, the line of the wait, and the window of the quit for a write that fails or gives no answer"
note: "A draft for issue #73 (2026-12-27). The user decided (relayed) \"zendo should stop accepting user input and wait for background jobs completion\", and accepted the design of the wait (\"Yes for 73\", relayed). Split from File writes, which has no room for it. WRITE-41 to WRITE-43 and the list of the waiting writes wait for the review of the user. User decisions of 2026-12-28 (relayed, \"447 ok\"): any failed write at the quit keeps zendo open; one window for a failed write and for a write with no answer for 10 s, with try again, force close and back; the window looks like the other popups; the question about the running sessions comes before the wait. WRITE-42 and WRITE-43 changed, WRITE-44, WRITE-45 and WRITE-49 are new. WRITE-46 to WRITE-48 are new for the quit in three classes of work: the foreground ends with the input, the background loops get a notice and finish what they hold, then the jobs of the end run; this design waits for the user. WRITE-50 to WRITE-52 split WRITE-47 and WRITE-48 into one behavior each. They wait for the review of the user."
---
# The quit waits

Parent: [File writes](file-writes.md).

When the user quits, zendo first asks about the agent sessions and terminal commands that run
(SESSIONS-6, TERM-18, BG-4); the question can keep zendo open. Then zendo takes no more input,
stays on the screen until its own writes end, and closes by itself (WRITE-7). The screen and the
clock go on; the agents and the terminals run until the notice of WRITE-46.

## What the quit waits for

The waiting writes of WRITE-7 are: a write in the queue; a version that is not saved, also after a
write that failed, which gets one more try; the write of a choice in a conflict; the save of a large
document, with the scan after it and the save of the edits typed during it (DOC-36); a move of a
note; a file operation; a write of the config or the keymap; and a write of a file of zendo in
`.zendo`. The runtime tells whether such a change still runs, and the core decides (CORE-3). The
signals and the log of the agent and the other commands in order are not waited for.

## The notice to the services

Once the steps of the quit decided it and the writes ended, zendo gives every service one notice
(WRITE-46): the watches stop, the programs of the terminals get their hang-up, the language servers
their stop, and the journal of the board takes no new ask; none starts after it. The quit waits
while they finish: a terminal program still running after 2 s is killed (WRITE-47), and an ask of
the board after 2 s is waited for no longer (WRITE-50). The line says how many programs stop (WRITE-48); after
10 s with no answer the window names them (WRITE-51). After the notice the window offers only force
close (WRITE-52). The agent of the chat, the network and the notes sync are not waited for. A lost
terminal and a kill keep the time limit of the end of the exit and the backup of FAIL-7.

## The line of the wait

The bottom row shows one line, for example `saving big50.md… zendo closes when it is done · 7 s`,
or `saving big50.md and 2 more files… zendo closes when they are done · 1 of 3 · 7 s` (WRITE-41).

## The window of the quit

A write that fails, and a write with no answer for 10 s, open one window in the style of the other
popups: a row for each file with its error or its seconds with no answer, a line that a forced close
loses these edits, and three buttons, each with its key and a click (WRITE-42, WRITE-43). A
question on top of it takes the input first (OVERLAY-2):

- `r`, try again: each failed write goes again, and the wait goes on (WRITE-45). A write that the
  core cannot build again, such as of the config or the keymap, stays in the window.
- `f`, force close: zendo ends, and the terminal names each file, its error or its backup
  (WRITE-44).
- `esc`, back: the quit ends, and zendo takes input again, with the text kept (WRITE-49).

`r` and `f` are actions of the keymap (KEYMAP-5).

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-41 | State | While the quit waits for writes, the status bar shall show one line that names the files that it waits for, says that zendo closes when they end, and counts the seconds of the wait and, for more than one file, the files written. | Issue #73 |
| WRITE-42 | Unwanted | If a write that the quit waits for has given no answer for 10 s, then the system shall show the window of the quit, with the file, the seconds with no answer, and the keys to try again, to force the close and to go back. | Issue #73 |
| WRITE-43 | Unwanted | If a write that the quit waits for fails, then the system shall stay open, shall keep the text as not saved, and shall show the window of the quit with each failed file and its error. | Issue #73 |
| WRITE-44 | Event | When the user presses the key to force the close in the window of the quit, the system shall end without the writes of the window and shall name each file, its error or its backup `name~~` after the exit (FAIL-6, FAIL-7). | Issue #73 |
| WRITE-45 | Event | When the user presses the key to try again in the window of the quit, the system shall send each failed write that it can build again and shall go on waiting. | Issue #73 |
| WRITE-49 | Event | When the user presses `esc` in the window of the quit, the system shall close the window, end the quit and take input again. | Issue #73 |
| WRITE-46 | Event | When the steps of the quit decided the quit and no write waits or failed, the system shall stop its watches, give the programs of the terminals their hang-up, stop the language servers and the journal of the board, and wait while they finish what they hold. | Issue #73 |
| WRITE-47 | Unwanted | If a program of a terminal does not end within 2 s of the hang-up of the quit, then the system shall kill it. | Issue #73 |
| WRITE-50 | Unwanted | If an ask of the board still runs 2 s after the notice of the quit, then the system shall wait for it no longer. | Issue #73 |
| WRITE-48 | State | While the quit waits only for programs that stop, the line of WRITE-41 shall say how many programs stop. | Issue #73 |
| WRITE-51 | Unwanted | If the programs that stop have given no answer for 10 s, then the system shall show them in the window of the quit. | Issue #73 |
| WRITE-52 | State | While the services have the notice of the quit, the window of the quit shall offer only the key to force the close. | Issue #73 |

The unit tests name the requirements that they verify. The snapshots
`tests/snapshots/quit-waits.frames` (the line, then the window at 10 s) and
`tests/snapshots/quit-window.frames` (two files) show them.
