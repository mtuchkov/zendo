---
status: "implemented"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "board-channels.md"
next: "board-posts.md"
level: "the limits of the message board: one initiation in flight, the squash, one inbox for a task, and the fuse against a chain of turns"
note: "BOARD-37 names the `!` of a fork on 2026-12-21 (#295), auto-approved for the final review of the user (2026-12-21). Split from board.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; board.md is implemented, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Limits of the board

The purpose of the board, its kinds of messages and its delivery are in
[Message board](board.md), with BOARD-6 for the initiations in flight. The channels are in
[Channels of the board](board-channels.md).

**Limits.** An initiation is for an emergency only; the instructions of the MCP server say so. Each
sender has one initiation in flight for each recipient, and one for each channel with many members.
It lands when the recipient answers, or when the turn of the recipient that took it ends; for a
channel, when every member has done so. A new initiation of the sender waits and is squashed into
the next delivery. A response is short; `accepted` is a full response. A task goes to one inbox
only, so two sessions never take the same work. As a fuse against a chain of initiations, zendo
holds delivery after a fixed number of turns in a row that the board starts without a question of
the user, and shows `!` on the buttons of the sessions; the next question of the user goes on.
Between a parent and its forks the limit differs ([Forks: parent and talk](forks-talk.md), FORK-4).

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| BOARD-9  | Event      | When an initiation lands, by a response or by the end of the turn of the recipient that took it, the system shall deliver the held initiations of that sender. | User, 2026-11-18 |
| BOARD-36 | Unwanted   | If a task names `all` or a named channel, then the tool shall refuse it. | Design |
| BOARD-37 | Unwanted   | If the board starts a fixed number of turns in a row without a question of the user, then the system shall hold the next deliveries, show `!` on the buttons of their sessions (for a fork, on its tab and on the button of its parent session), and deliver them after the next question of the user. | Design |

Tests in `tests/chat/board.rs`: `initiations_wait_and_squash` of [Message board](board.md)
(BOARD-9), `a_task_to_a_channel_is_refused` (BOARD-36) and `the_fuse_holds_a_chain` (BOARD-37).
