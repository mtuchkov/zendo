---
status: "draft"
revision: "1"
date: "2026-12-28"
parent: "file-writes.md"
prev: "waiting-backup.md"
next: "quit-services.md"
level: "the quit that waits for the writes of zendo: the question first, what it waits for, the line of the wait, and the window of the quit for a write that fails or gives no answer"
note: "A draft for issue #73. The user decided (relayed) \"zendo should stop accepting user input and wait for background jobs completion\", and accepted the design of the wait (\"Yes for 73\", relayed). User decisions of 2026-12-28 (relayed, \"447 ok\"): any failed write at the quit keeps zendo open; one window for a failed write and for a write with no answer for 10 s, with try again, force close and back; the window looks like the other popups; the question about the running sessions comes before the wait. The quit in three classes of work is the draft decision record ADR 0056; the stop of the services is in The stop of the services. All rows wait for the review of the user."
---
# The quit waits

Parent: [File writes](file-writes.md). Next: [The stop of the services](quit-services.md).
Decision: [ADR 0056](../../../architecture/decisions/0056-the-quit-in-three-classes-of-work.md).

When the user quits, zendo first asks about the agent sessions and terminal commands that run
(SESSIONS-6, TERM-18, BG-4); the question can keep zendo open. Then zendo takes no more input but
for the window of the quit or a question on top, stays on the screen until its own writes end, and
closes by itself (WRITE-7, WRITE-55). The screen and the clock go on; the agents and the terminals
run until the notice of [The stop of the services](quit-services.md).

## What the quit waits for

The waiting writes of WRITE-7 are: a write in the queue; a version that is not saved, also after a
write that failed, which gets one more try; the write of a choice in a conflict; the save of a large
document, with the scan after it and the save of the edits typed during it (DOC-36); a move of a
note; a file operation; a write of the config or the keymap; and a write of a file of zendo in
`.zendo`. The runtime tells whether such a change still runs, and the core decides (CORE-3). The
signals and the log of the agent and the other commands in order are not waited for.

## The line of the wait

The bottom row shows one line, for example `saving big50.md… zendo closes when it is done · 7 s`,
or `saving big50.md and 2 more files… zendo closes when they are done · 1 of 3 · 7 s` (WRITE-41).

## The window of the quit

A write that fails, and a write with no answer for 10 s, open one window in the style of the other
popups: a row for each file with its error or its seconds with no answer, a line that a forced close
loses these edits, and three buttons, each with its key and a click (WRITE-42, WRITE-43). A question
on top of it takes the input first (OVERLAY-2):

- `r`, try again: each failed write goes again, and the wait goes on (WRITE-45). A write that the
  core cannot build again, such as of the config or the keymap, stays in the window.
- `f`, force close: zendo ends (WRITE-44), and the terminal names each file, its error or its
  backup (WRITE-54).
- `esc`, back: the quit ends, and zendo takes input again, with the text kept (WRITE-49).

`r` and `f` are actions of the keymap (KEYMAP-5). After the notice to the services the window
offers only force close (WRITE-52).

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-41 | State | While the quit waits for writes and its window does not show, the status bar shall show one line that names the files that it waits for, says that zendo closes when they end, and counts the seconds of the wait and, for more than one file, the files written. | Issue #73 |
| WRITE-55 | State | While the quit waits, the system shall drop each paste, and each key and click unless the window of the quit or a question is the top overlay. | Issue #73 |
| WRITE-42 | Unwanted | If a write that the quit waits for has given no answer for 10 s, then the system shall show the window of the quit with the file and its seconds with no answer. | Issue #73 |
| WRITE-43 | Unwanted | If a write that the quit waits for fails, then the system shall show the window of the quit with each failed file and its error. | Issue #73 |
| WRITE-44 | Event | When the user presses the key to force the close in the window of the quit, the system shall end without the writes of the window. | Issue #73 |
| WRITE-54 | Event | When zendo ends after the forced close, the system shall name each file of the window with its error or its backup `name~~` after the exit (FAIL-6, FAIL-7). | Issue #73 |
| WRITE-45 | Event | When the user presses the key to try again in the window of the quit before the notice of WRITE-46, the system shall send each failed write that it can build again. | Issue #73 |
| WRITE-49 | Event | When the user presses `esc` in the window of the quit before the notice of WRITE-46, the system shall close the window, end the quit and take input again. | Issue #73 |

The unit tests name the requirements that they verify. The snapshots
`tests/snapshots/quit-waits.frames` (the line, then the window at 10 s) and
`tests/snapshots/quit-window.frames` (two files) show them.
