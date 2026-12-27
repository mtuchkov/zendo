---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "sessions.md"
next: "session-names/session-names.md"
level: "the session view of a Claude Code session: how the user opens it, what input goes to Claude Code, and how the user leaves it"
note: "Split from sessions.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Not reviewed by the user."
---

# Session view

The Claude Code sessions, their states and the quit are in [Sessions](sessions.md). This document
states the view of one Claude Code session.

**Open and leave.** `ctrl-o` in the chat opens the Claude Code session of the active agent session,
and starts it first if necessary. While the chat answers, `ctrl-o` waits for the end of the turn
([Hand-off during a turn](handoff.md)). The session view takes the whole screen, with a bottom line
of zendo. All input goes to Claude Code, except `alt-q` (back to zendo), `F5` to `F10`, `alt-]` and
`alt-[` (`alt-}` on macOS), `alt-n` ([float](float.md)) and `alt-/` ([find](find.md)). When Claude
Code exits, zendo goes back.

## Detailed requirements

| ID          | Pattern    | Requirement                                                                                                                                         | Source           |
| ----------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| SESSIONS-7  | Event      | When the user runs the action `chat.handoff`, the system shall show the Claude Code session of the active agent session, and start it first if it does not run. | CLAUDE-10 |
| SESSIONS-8  | Event      | When the user opens a Claude Code session again, the system shall show the screen of Claude Code as it is now.                                     | User, 2026-11-12 |
| SESSIONS-9  | State      | While the session view is open, the system shall send all keys and paste to Claude Code, except the leave key, the keys of the agent sessions, and the keys of the float and of find.  | Design; FLOAT-14, FIND-15 |
| SESSIONS-10 | Event      | When the user runs the action `session.leave` in the session view, the system shall show the screen from where the user opened the session.                         | User, 2026-11-12 |
| SESSIONS-11 | Event      | When the user presses the key of an agent session in the session view, the system shall show its Claude Code session if it runs, else the chat on that agent session. | Design |
| SESSIONS-12 | Event      | When Claude Code exits while its session view is open, the system shall show the screen from where the user opened the session.                    | Design           |
| SESSIONS-16 | Event      | When the terminal changes size, the system shall give the new size to each Claude Code session.                                                    | Design           |

## Open points

| Open question                                                                                                                                         | Affects                 | Answered by |
| ----------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------- | ----------- |
| The session view takes the whole screen. Should it take the place of the chat pane beside the note instead?                                           | SESSIONS-9, PANES-7     | User        |
