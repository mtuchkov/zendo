---
status: "implemented"
approved: "2026-12-03"
revision: "1"
date: "2026-12-03"
parent: "zendo.md"
prev: "forks-close.md"
next: "side-chats-tabs.md"
level: "how a parent zendo session knows its forks, and how a session, its parent and its forks talk"
note: "Draft from the requests of the user on 2026-12-03 in chat: the parent session knows its forks through a tool of the MCP server `zendo` and through a user message when a fork starts, which goes with the next question of the user (answer of the user, 2026-12-03); the instructions of each session say that the user may have child chats and that the sessions should talk freely through zendo messages or the board. Split by topic from forks.md. Approved by the user on 2026-12-03."
---

# Forks: parent and talk

Parent: [zendo](zendo.md). Previous: [Forks: close](forks-close.md). Next:
[Side chats and forks: tabs](side-chats-tabs.md).

**Notices.** When a fork starts, zendo keeps a notice for the thread of the parent, with the label
`from zendo · fork <id>`: the id of the fork, its worktree, and its first question if it has one.
The notice starts no turn: it goes with the next question of the user in the parent, in its context,
and the chat of the parent shows it there. When a fork closes, the parent gets a notice of the same
kind.

**Discovery.** The tool `children` of the MCP server `zendo` lists the open forks of the session,
each with its id, its worktree, its state (*works*, *waits* or *idle*) and its name. The tool
`session` of a fork returns its id and the id of its parent.

**Talk.** The instructions of the MCP server of each session 0 to 4 say that the user may open forks
of it. The instructions of a fork name its parent. Both say that a session, its parent and its forks
should talk freely through the messages of the board (`ask`, `assign`, `answer`, `status`) as the
work needs. Between a parent and its forks, the board is not only for emergencies, an exception to
BOARD-12; the inbox of a fork is `session:<id>`. BOARD-37 still holds deliveries after too many
turns in a row without a question of the user.

## Architecturally significant requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| FORK-2 | Event      | When a fork starts, the system shall add a notice with the id of the fork, its worktree, and its first question if it has one, to the context of the next question of the user in the thread of its parent, and shall start no turn for it. | User, 2026-12-03; Design |
| FORK-3 | Ubiquitous | The tool `children` of the MCP server `zendo` shall return the open forks of the session that calls it, each with its id, its worktree, its state and its name. | User, 2026-12-03; Design |
| FORK-4 | Ubiquitous | The instructions of the MCP server `zendo` shall say to each session 0 to 4 that the user may open forks of it, name to each fork its parent, and say to both that a session, its parent and its forks should send each other messages of the board as the work needs, an exception to BOARD-12. | User, 2026-12-03 |

### Acceptance tests

The tests are in `tests/tree_worktrees/forks.rs`.

**`the_parent_hears_of_its_fork`** (mock agent; verifies FORK-2, FORK-3)

- Given session 0 with one fork `0-0`.
- When the user makes a second fork with a question, then asks in session 0, and the agent of
  session 0 calls `children`.
- Then session 0 gets no prompt before the question of the user; that question carries the notice
  `from zendo · fork 0-1` with `.worktrees/0-1` and the question of the fork; `children` returns
  `0-0` and `0-1`.

**`the_instructions_tell_of_forks_and_free_talk`** (unit test; verifies FORK-4)

- Given the instructions of the MCP server `zendo` for session 2 and for fork `2-0`.
- Then those of session 2 say that the user may open forks of it, those of `2-0` name its parent
  `2`, and both say that the sessions should talk freely through the board.

**`a_fork_and_its_parent_talk_on_the_board`** (mock agent; verifies FORK-4)

- Given session 0 with fork `0-0`.
- When `0-0` asks `session:0` a question, and session 0 answers.
- Then the question shows in the chat of session 0 with the label `from 0-0`, and the answer in the
  tab of `0-0`.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FORK-16 | Event      | When a fork closes, the system shall add a notice with the id of the fork and its worktree to the context of the next question of the user in the thread of its parent. | Design |
| FORK-17 | Ubiquitous | The tool `session` of a fork shall return its id and the id of its parent. | Design |
| FORK-18 | Ubiquitous | The system shall deliver a message of the board to a fork at `session:<id>`, as to any zendo session. | Design |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
