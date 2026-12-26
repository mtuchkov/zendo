---
status: "implemented"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "terminal.md"
prev: "terminal-view.md"
next: "terminal-buttons.md"
level: "which keys of a terminal go to the shell and which ones zendo keeps, and how the user leaves a terminal"
note: "Split from terminal-view.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; terminal-view.md is implemented, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Keys of a terminal

The view of a terminal, its full screen and the keys that go through the sessions and the
terminals are in [Terminal view](terminal-view.md). This document states which keys go to the
shell.

`alt-q` leaves the terminal from both modes, and the command continues. `alt-n` is free for the new
note in a [float](../float.md). All other keys and paste go to the shell, except the keys that
choose a session. In the chat pane `ctrl-o` makes the terminal full screen; on the full screen it
goes to the shell.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-13 | State      | While a terminal has the keys, the system shall send all keys and paste to the shell, except the keys of the actions `session.leave`, `global.next_session`, `global.prev_session`, `global.new_note`, `global.find` and `global.session_0` to `global.session_4`, and of `chat.handoff` in the chat pane. | User, 2026-11-12; SESSIONS-9 |
| TERM-22 | Event      | When the user runs the action `session.leave` in a terminal, in the chat pane or on the full screen, the system shall show the screen from where the user opened the terminal, as SESSIONS-10 does for a Claude Code session. | User, 2026-11-12 |
| TERM-39 | State      | While a terminal is on the full screen, the system shall send the keys of the action `chat.handoff` to the shell. | User, 2026-11-12 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| `F5` to `F10` choose a session, so programs such as `htop` and `mc` do not get them. Is that acceptable? | TERM-13 | User |
| In the chat pane, `ctrl-o` does not go to the shell, so `nano` (write the file) and bash (`operate-and-get-next`) get it only on the full screen. Is that acceptable? | TERM-13, TERM-39 | User |
