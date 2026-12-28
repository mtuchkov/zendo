---
status: "draft"
approved: "2026-12-10"
revision: "3"
date: "2026-12-27"
parent: "zendo.md"
prev: "side-chats.md"
next: "forks-close.md"
level: "forks: a child zendo session with a copy of the agent session of a thread and its shared history, in its own worktree; how it opens and where it may change code"
note: "Draft from the requests of the user on 2026-12-03 in chat: `/fork` is a normal fork, `/side` is read only; each fork works in its own worktree, `.worktrees/0-0`, `0-1`, `0-2`. Answers of the user on 2026-12-03: no fork in a fork; a fork can go on in Claude Code or Codex in a terminal; the changes of the parent that are not committed are none of the business of zendo; closing a fork with changes that are not committed asks first. Approved by the user on 2026-12-03. Revision 2 (decision of the user on 2026-12-10): a new thread of the parent closes its forks and asks first while the worktree of a fork has changes that are not committed (FORK-21, a new identifier); FORK-14 is retired; the close of a fork, FORK-8, FORK-19 and FORK-21, moved to forks-close.md; approved by the user on 2026-12-10. Revision 3, a draft for issue #83 from the decisions of the user on 2026-12-27: a fork opens at once, also while the thread answers, and shares the ended history of its thread instead of a copy (FORK-1, FORK-13, and FORK-24, a new identifier); it waits for the review of the user. Revision 3 also adds FORK-25, a new identifier, for issue #79 from the decision of the user on 2026-12-27 (relayed): 'prove that a fork always continues its own parent', and the check of the parent and the last user message that the adapter of zendo reports (option 2, accepted on 2026-12-27, relayed); it waits for the review of the user."
---

# Forks

Parent: [zendo](zendo.md). Previous: [Side chats](side-chats.md). Next:
[Forks: close](forks-close.md). The decision is
[ADR 0033](../architecture/decisions/0033-forks-as-child-zendo-sessions.md).

A *fork* is a child of a [zendo session](zendo-session.md): its thread goes on as a thread of its
own and changes code. A [side chat](side-chats.md) only reads; a fork works.

**Open.** `/fork <question>` in the chat of a thread, or the action `chat.fork`, makes a fork of
that agent session. The agent copies its session as for a side chat (ASIDE-1). The tab shows the
history of the thread at once, also while the thread answers, and shares the ended items of the
thread instead of a copy of them (FORK-24).

**Id and worktree.** A fork is a zendo session with the id `<parent id>-<n>`: the forks of session 0
are `0-0`, `0-1`, `0-2`. A number is never used twice for a parent. The fork gets an MCP server
`zendo` of its own id, not the one of its thread. Its instructions name its parent and its worktree,
`.worktrees/<id>`, also for a fork of session 0. When the fork first changes code, its agent makes
the worktree from the commit of the checkout of the parent, as sessions 1 to 4 do; zendo makes no
worktree. The first question
carries a boundary: the fork has a new id and a new worktree, and the rules of the thread before
the copy no longer hold.

**Questions.** The limits of the task of a fork (ASK-1) are its worktree. Each other edit is a
question to the user (ASK-2).

**Terminal.** `chat.handoff` in the tab of a fork continues the fork in Claude Code or Codex in a
terminal of its own, with the MCP server `zendo` of the fork ([Sessions](sessions.md)).

**Keep and close.** A fork is a tab in the second row ([Side chats and forks: tabs](side-chats-tabs.md))
and stays after a restart of zendo. How a fork closes is in [Forks: close](forks-close.md).

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FORK-1  | Event      | When the user makes a fork, the system shall start a zendo session with the id `<parent id>-<n>`, the history of the thread as it is at that moment (FORK-24), and an MCP server `zendo` of that id with the rules of the worktree `.worktrees/<id>`. | User, 2026-12-03; User, 2026-12-27 |
| FORK-10 | Ubiquitous | The system shall take the worktree of a fork as the limits of its task (ASK-1), and shall ask the user for each other edit of the fork (ASK-2). | Design |
| FORK-24 | Ubiquitous | The system shall show in a fork the history of its thread up to the fork without a copy: the fork refers to the items of the thread that ended and holds only its own items; of a turn that runs at the fork, it shows the question. | User, 2026-12-27; proposed |
| FORK-5  | Event      | When zendo starts again, the system shall show each fork that was open, and continue its thread on the next question. | Design |

### Acceptance tests

The **mock agent** can copy a session. The tests are in `tests/tree_worktrees/forks.rs`.

**`a_fork_is_a_child_session_in_its_own_worktree`** (mock agent; verifies FORK-1, FORK-7, FORK-11)

- Given session 0 with a session ID and one answered question.
- When the user sends `/fork try the other parser` twice.
- Then the mock agent gets two copies with the MCP servers `zendo` of `0-0` and `0-1`, which name
  the parent `0` and the worktrees `.worktrees/0-0` and `.worktrees/0-1`, and each first question
  carries the boundary.

**`a_fork_asks_for_an_edit_outside_its_worktree`** (mock agent; verifies FORK-10)

- Given fork `0-0`.
- When its agent asks to edit a file in `.worktrees/0-0`, and then a file in the main checkout.
- Then the first edit is allowed at once, and the second shows a question to the user.

**`forks_come_back_after_a_restart`** (mock agent; verifies FORK-5)

- Given session 1 with fork `1-0` that answered once.
- When zendo quits and starts again, and the user asks in the tab of `1-0`.
- Then the tab of `1-0` shows its messages, and the mock agent gets the question in the copy.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FORK-6  | Event      | When the user sends `/fork <text>` in the chat of a thread, or runs the action `chat.fork`, the system shall make a fork of that agent session and send `<text>`, if any, as its first question. | User, 2026-12-03; Design |
| FORK-7  | Ubiquitous | The system shall not give a fork a number that an earlier fork of the same parent had, or whose folder `.worktrees/<id>` exists. | User, 2026-12-03; Design |
| FORK-11 | Event      | When a fork sends its first question, the system shall send with it a boundary: the id and the worktree of the fork, and that the rules of the thread before the copy no longer hold. | Design |
| FORK-12 | Ubiquitous | The instructions of a fork shall tell its agent to make its worktree from the commit of the checkout of its parent before its first change of code. | Design |
| FORK-13 | Event      | When the user makes a fork while the thread answers, the system shall make the fork at once from the history that the agent holds then, and open its tab with the history of the thread, with no wait for the end of the turn. | User, 2026-12-27 |
| FORK-20 | Event      | When the user runs the action `chat.handoff` in the tab of a fork, the system shall continue the thread of the fork in Claude Code or Codex in a terminal of its own, with the MCP server `zendo` of the fork. | User, 2026-12-03 |
| FORK-25 | Unwanted   | If the answer to the last fork that a tab asked for names another session, or the agent reports a parent or a last user message that does not match that ask, then the system shall not open the copy, shall put the question back, and shall say why. | User, 2026-12-27 (relayed) |
| FORK-9  | Unwanted   | If the user makes a fork in a fork, or while the thread runs in Claude Code or Codex in its terminal, or the agent cannot copy a session, then the system shall not make the fork and shall say why. | User, 2026-12-03; Design |

Retired in revision 2: FORK-14 (forks stay after a new thread; User, 2026-12-10).
