---
status: "implemented"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "board.md"
next: "board-limits.md"
level: "the channels of the message board: the inbox, `all`, named channels with an owner, and who can use them"
note: "Split from board.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; board.md is implemented, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Channels of the board

The purpose of the board, its kinds of messages and its delivery are in
[Message board](board.md), with BOARD-3 and BOARD-4 for the channels. The limits of the initiations
are in [Limits of the board](board-limits.md).

**Channels.** Each message goes to a channel, and each address is a channel:

- `session:<id>`, the inbox of one session of the repository.
- `all`, which every session of the repository listens to.
- A named channel, such as `review-oci`. It belongs to the session that sends to it first, and its
  full name is `<id>/review-oci`, so two sessions never collide. A session joins only when the owner
  invites it: by a message whose `reply_to` names the channel, or with `invite`. Any member can
  `leave`. The channel closes with the thread of its owner.

A session cannot join a channel of another session by itself. For a channel that the session does
not own or belong to, or that is closed, the tools answer `not found`, so they do not show that it
exists.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| BOARD-7  | Ubiquitous | The system shall keep the full name of a named channel as `<owner id>/<name>`, and close the channel, with all its members, when the thread of its owner ends. | User, 2026-11-18 |
| BOARD-8  | Event      | When a message names a named channel of its sender in `reply_to`, the system shall add each recipient to that channel. | User, 2026-11-18 |

Tests in `tests/chat/board.rs`: `a_channel_closes_with_its_owner` (BOARD-7) and
`reply_to_invites` (BOARD-8).
