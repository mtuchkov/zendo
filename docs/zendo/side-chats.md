---
status: "implemented"
approved: "2026-12-03"
revision: "1"
date: "2026-12-03"
parent: "zendo.md"
prev: "back-to-the-agent.md"
next: "forks.md"
level: "side chats: a short side conversation on a copy of a thread, without edits; how it opens, what it copies, what it may do, how it closes"
note: "Draft from the requests of the user on 2026-12-03 in chat: a side chat as `/side` of Codex and `/btw` of Claude Code, for both agents; a copy of the thread from its end, a boundary first, no to each permission, the session ends when the side chat closes; the copy stays in the history of the agent. Answers of the user on 2026-12-03: a side chat opens also while the thread runs in its terminal; its questions go into the history of the chat input. Approved by the user on 2026-12-03. ASIDE-24 and ASIDE-25, from the code review of 2026-12-03, are new identifiers that wait for the review of the user."
---

# Side chats

Parent: [zendo](zendo.md). Previous: [Back to the agent](back-to-the-agent.md). Next:
[Forks](forks.md). The decision is
[ADR 0032](../architecture/decisions/0032-side-chats-through-a-fork-of-the-session.md).

A *side chat* is a short conversation beside a thread ([Threads](threads.md)) that does not change
the thread, as `/side` of Codex and `/btw` of Claude Code, for each agent that can copy a session. A side chat only reads; `/fork` makes a
[fork](forks.md), which works in its own worktree.

**Open.** `/side <question>` or `/btw <question>`, commands of zendo (ADR 0027), open a side chat at
once, also while the thread answers, and ask the question there.
The action `chat.side_open` opens an empty side chat. An agent session can have several side chats,
in a second row of tabs ([Side chats and forks: tabs](side-chats-tabs.md)).

**Copy.** The first question makes a copy of the thread as it is then, as a new session of the
agent; the thread keeps working. The copy gets the read-only mode of the agent before the question,
and the question carries a boundary: the history is context only, do not continue the work, do not
change files. zendo answers *no* to each permission request of a side chat, as ASK-7 does.

**Close.** Closing the tab ends the copy; a side chat does not stay after zendo or the agent stops.
The agent keeps the copy in its own history. Nothing of a side chat goes into the thread by itself.

## Architecturally significant requirements

| ID      | Pattern  | Requirement | Source |
| ------- | -------- | ----------- | ------ |
| ASIDE-1 | Event    | When the user sends the first question of a side chat, the system shall start a new session of the agent with a copy of the history of the thread as it is then, and shall not change the thread or its turn. | User, 2026-12-03 |
| ASIDE-2 | State    | While a side chat is open, the system shall answer *no* to each permission request of its agent, also to a request that ASK-1 allows. | User, 2026-12-03 |
| ASIDE-17 | Event   | When the system starts the copy of a side chat, the system shall put it into the read-only mode of the agent before the first question goes out. | Design |
| ASIDE-3 | Event    | When the user sends the first question of a side chat, the system shall send with it a boundary: the history is context only, and the agent shall not continue the work of the thread and shall not change files. | User, 2026-12-03 |
| ASIDE-4 | Event    | When the user closes a side chat, the system shall end its session of the agent and remove its tab. | User, 2026-12-03 |
| ASIDE-6 | Unwanted | If the user opens a side chat and the agent cannot copy a session or has no read-only mode, then the system shall not open the side chat and shall say why in the chat. | Design |

### Acceptance tests

The **mock agent** can copy a session. The tests are in `tests/side_chats.rs`.

**`a_side_chat_copies_the_thread_and_leaves_it`** (mock agent; verifies ASIDE-1, ASIDE-3)

- Given a thread with a session ID and two answered questions.
- When the user sends `/side what does the parser do?`.
- Then the mock agent gets a copy of the session and, in the copy, the question with the boundary;
  the session of the thread gets no prompt, and its chat does not change.

**`a_side_chat_answers_no_to_each_permission`** (mock agent; verifies ASIDE-2, ASIDE-17)

- Given an open side chat.
- When its agent asks for an edit of a file within the limits of the task.
- Then the agent gets *no*, the file does not change, and the copy was in the read-only mode before
  the question.

**`closing_a_side_chat_ends_its_session`** (mock agent; verifies ASIDE-4)

- Given a side chat that answered once.
- When the user closes its tab.
- Then the mock agent ends the copy, the tab is gone, and the chat of the thread shows.

**`an_agent_without_a_copy_gets_no_side_chat`** (mock agent; verifies ASIDE-6)

- Given a mock agent that cannot copy a session.
- When the user sends `/btw why?`.
- Then no side chat opens, and the chat says that this agent has no side chats.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| ASIDE-7  | Event      | When the user sends `/side <text>` or `/btw <text>` in the chat of a thread, the system shall open a side chat of that agent session at once, also while the thread answers, and send `<text>` as its first question. | Design |
| ASIDE-8  | Event      | When the user runs the action `chat.side_open`, the system shall open a new side chat of the active agent session and show its empty chat input. | Design |
| ASIDE-13 | Event      | When zendo quits, the system shall end each side chat without a question, and shall not open it again after a restart. | Design |
| ASIDE-18 | Unwanted   | If the copy of a side chat fails, then the system shall show the error in the side chat and keep its first question in the chat input of the side chat. | Design |
| ASIDE-24 | Event      | When the agent stops, the system shall close each side chat and put what the user wrote in it into the chat input of its thread, in the order in which the user wrote it. | Design |
| ASIDE-25 | Event      | When the user stops the first question of a side chat while its fork is made, the system shall not send the question and shall keep it in the chat input of the side chat. | Design |
| ASIDE-14 | Ubiquitous | The system shall not delete the copy of a side chat that the agent keeps in its own history. | User, 2026-12-03 |
| ASIDE-15 | Unwanted   | If the user runs `chat.handoff` while a side chat shows, then the system shall not hand the side chat over and shall say that a side chat stays in zendo. | Design |
| ASIDE-16 | State      | While the thread runs in Claude Code or Codex in its terminal (SESSIONS-4, CODEXCLI-1), the system shall open a side chat on a copy of the history that the terminal has written. | User, 2026-12-03 |

ASIDE-5, ASIDE-9 to ASIDE-12 and ASIDE-19 to ASIDE-23 are in [Side chats and forks: tabs](side-chats-tabs.md).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Does the copy of a Claude session that answers now hold only the turns that ended, as in Codex? | ASIDE-1 | Test with real Claude |
