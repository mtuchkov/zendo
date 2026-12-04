---
status: "implemented"
approved: "2026-12-03"
revision: "1"
date: "2026-12-03"
parent: "zendo.md"
prev: "forks-talk.md"
next: "zendo-session.md"
level: "the second row of tabs under the session buttons, for side chats and forks: which tabs it shows, how they look, how the user chooses and closes one"
note: "Draft from the request of the user on 2026-12-03 in chat: the side chats and the forks are a second row of tabs under the session buttons. Split by topic from side-chats.md. Answers of the user on 2026-12-03: the keys `alt-j`, `alt-k`, `alt-l`, `alt-h`; at most 5 side chats and 5 forks for each agent session; the questions of a side chat go into the history of the chat input; the second row stays above the header in a narrow chat. Approved by the user on 2026-12-03. ASIDE-26, from the code review of 2026-12-03, is a new identifier that waits for the review of the user."
---

# Side chats and forks: tabs

Parent: [zendo](zendo.md). Previous: [Forks: parent and talk](forks-talk.md). Next:
[zendo session](zendo-session.md).

**Second row.** While the active agent session has a side chat or a [fork](forks.md), a second row of tabs stands under
the row of the session buttons ([Threads](threads.md), CLAUDE-32), above the header of the chat.
The first tab is the thread, by the name of the session ([Session names](session-names/session-names.md));
then each side chat, by `side` and its number, and each fork, by its id; after the first question,
also by its first words. The forks come back after a restart (FORK-5); the side chats do not.
Another agent session shows its own side chats, or no second row. When the session buttons move to
the right edge of a narrow chat (NAMES-8), the second row stays above the header. These tabs are in the chat pane;
the tabs of documents are in the note pane.

**Look.** The active tab has the accent color and the others the second accent, as the session
buttons. Each tab of a side chat or a fork has a close button `×`, and a spinner while its agent works. A tab whose
agent asks the user a question (ASK-2) shows `!`, and so does the session button of its parent.

**Keys.** By default `alt-j` opens a side chat (`chat.side_open`), `alt-k` closes the tab that shows
(`chat.side_close`), and `alt-l` and `alt-h` go to the next and the previous tab (`chat.side_next`,
`chat.side_prev`).

**Choose and close.** A click, `chat.side_next` and `chat.side_prev` choose a tab; the chat pane
shows the chat of that tab. `×` and `chat.side_close` close a side chat (ASIDE-4) or a fork (FORK-8); then the thread
tab is the active one. Each side chat and each fork has its own chat input; the questions of a side
chat go into the history of the chat input of its session. An agent session has at most 5 side chats
and 5 forks.

## Architecturally significant requirements

| ID      | Pattern | Requirement | Source |
| ------- | ------- | ----------- | ------ |
| ASIDE-5 | State   | While the active agent session has a side chat or a fork, the system shall show its side chats and forks as a second row of tabs under the row of the session buttons. | User, 2026-12-03 |

### Acceptance tests

**`side_chats_stand_in_a_second_row`** (terminal check, 120 × 40, `zendo --mock`; verifies ASIDE-5)

- Given an agent session with two side chats and fork `0-0`.
- When the user chooses that session, and then another session without side chats or forks.
- Then the second row shows the thread tab, two side tabs and the tab `0-0`, and then no second row.

**`the_second_row_chooses_and_closes`** (mock agent, in `tests/side_chats.rs`; verifies ASIDE-5,
ASIDE-10, ASIDE-11, ASIDE-19)

- Given an agent session with one side chat.
- When the user clicks the side tab, then the thread tab, then the `×` of the side tab.
- Then the chat pane shows the side chat, then the thread, and then the second row is gone.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| ASIDE-9  | Ubiquitous | The system shall show the thread as the first tab of the second row, by the name of the session, each side chat by `side` and its number, and each fork by its id, after the first question also by its first words, shortened when the row does not fit. | Design |
| ASIDE-10 | Ubiquitous | The system shall show the active tab of the second row in the accent color and the others in the second accent, a close button `×` on each tab but the first, and a spinner on a tab while its agent works. | Design |
| ASIDE-11 | Event      | When the user clicks a tab of the second row, or runs `chat.side_next` or `chat.side_prev`, the system shall show the chat of that tab. | Design |
| ASIDE-12 | Ubiquitous | The system shall keep a chat input of its own for each side chat and each fork, and shall not keep the input of a side chat after it closes. | Design |
| ASIDE-21 | Event      | When the user sends a question in a side chat, the system shall add it to the history of the zendo session of the side chat (HISTORY-1). | User, 2026-12-03 |
| ASIDE-22 | Unwanted   | If the agent session has 5 side chats or 5 forks when the user opens one more of that kind, then the system shall not open it and shall say why. | User, 2026-12-03 |
| ASIDE-23 | State      | While the session buttons stand on the right edge of the chat (NAMES-8), the system shall show the second row above the header of the chat. | User, 2026-12-03 |
| ASIDE-19 | Event      | When the user closes the side chat or the fork that shows, the system shall show the chat of the thread. | Design |
| ASIDE-26 | Event      | When a task of zendo that writes files starts while a side chat shows, the system shall show the thread and send the task there. | Design |
| ASIDE-20 | State      | While a question of the agent of a tab of the second row waits (ASK-2), the system shall show `!` on that tab and on the session button of its parent. | Design |
