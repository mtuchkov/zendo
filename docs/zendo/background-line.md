---
status: "approved"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "background.md"
next: "background-tree.md"
level: "what the background line, the list of the processes, the session buttons and the chat show of the background processes, and their end"
note: "Split from background.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; background.md is approved, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Background line

Which processes count, how the user stops one, and the quit are in
[Background processes](background.md), with BG-1 for the background line. This document states
what the user sees of the background processes.

**The background line.** While at least one background process of the agent session runs, the chat
pane shows one line above the chat input, also between turns:
`⏵ 2 running · npm run dev 12 min · cargo watch -x test 3 min`. Each process has its command, cut to
the width, and the time since its start. When the agent named the command in a step, the line
shows the same text as the step. When a process has no room in the line, the line ends with
`+1`, so that the number and the names agree. A click on `⏵` opens the list of all background
processes above the input, one row for each, with its whole command, its time and `×`; a click on
`⏷` closes it. A click on a name opens its step in the transcript
([Interactivity of the chat](interactivity.md)); for a process without a step, the click shows its
whole command and its folder.

**Other sessions.** The button of an agent session with background processes shows their number,
such as `F7 ⏵2`, so that the user sees them from each session.

**The end.** When a background process ends, the line drops it, and the chat shows one line with
its command, its exit code when zendo knows it, and how long it ran: `npm run dev ended · exit 1 ·
14 min`.

## Detailed requirements

| ID   | Pattern    | Requirement | Source |
| ---- | ---------- | ----------- | ------ |
| BG-6 | State      | While an agent session that the user does not see has background processes, the system shall show their number on its button. | User, 2026-11-18 |
| BG-7 | Event      | When a background process ends, the system shall remove it from the background line and show one line in the chat with its command, its exit code when known, and the time that it ran. | Design |
| BG-8 | Event      | When the user clicks a name in the background line, the system shall open its step in the transcript, or show its whole command and its folder when it has no step. | Design |
| BG-11 | Event     | When the user clicks the mark `⏵` of the background line, the system shall show above the line the list of all background processes of the session, one row for each with its whole command, its time and `×`; when the user clicks `⏷`, the system shall close the list. | User, 2026-11-18 |
| BG-12 | Unwanted  | If the background line has no room for a process, then the system shall end the line with the number of the processes that it does not show, such as `+1`. | User, 2026-11-18 |

Tests: `the_mark_opens_the_list_of_all_processes` (BG-11) and
`a_process_without_room_shows_as_more` (BG-12) in `tests/sessions_term/background.rs`.
