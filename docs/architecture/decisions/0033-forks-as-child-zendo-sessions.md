---
status: "approved"
approved: "2026-12-03"
date: "2026-12-03"
note: "Draft of the decision of the user on 2026-12-03 in chat: `/fork` is a normal fork in its own worktree, a child zendo session that its parent knows and talks to. Approved by the user on 2026-12-03."
sources:
  - "../../zendo/forks.md (FORK-1 to FORK-9)"
  - "../../zendo/zendo-session.md (SESSIONS-21, SESSIONS-23): the id, the worktree and the instructions of a zendo session"
  - "../../zendo/board.md (BOARD-2, BOARD-12): messages as questions of the user; the board as an emergency channel"
  - "0032-side-chats-through-a-fork-of-the-session.md: the copy of a session over ACP"
  - "The user, 2026-12-03: each fork works in its own worktree `.worktrees/0-0`, `0-1`, `0-2`; the parent knows its forks through the MCP server `zendo` and a user message; the sessions talk freely through the board"
---

# 0033 Forks as child zendo sessions

## Context

A side chat only reads (ADR 0032). The user also wants a fork that goes on with the work of a thread
and changes code ([Forks](../../zendo/forks.md)). A fork and its parent then write at the same time.
Today each zendo session has its own worktree for that reason (SESSIONS-23), except session 0 in the
main checkout. The parent must also know its forks, and the two must be able to talk.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A fork works in the checkout of its parent | No new worktree; it sees the changes of the parent that are not committed | Two writers on the same files; the reason for the worktrees of sessions comes back |
| A fork is a child zendo session with its own worktree `.worktrees/<parent id>-<n>`, its own MCP server `zendo` and an inbox on the board | The rules of zendo sessions hold as they are; the board carries the talk | Ids are no longer only 0 to 4; the changes of the parent that are not committed are not in the fork |
| A fork takes a free agent session, 1 to 4 | No new kind of session | Five places in all; no link from the fork to its parent |

## Decision

Proposal, chosen by the user on 2026-12-03: the second option.

zendo shall make a fork as the copy of ADR 0032, without the read-only mode and without the *no* to
each permission, and start it as a zendo session with the id `<parent id>-<n>`. The copy shall get
an MCP server `zendo` of the new id in place of the one of the thread, with the rules of the worktree
`.worktrees/<id>`, as SESSIONS-23 does for sessions 1 to 4; the agent makes the worktree, not zendo.
The worktree is the limit of the task of the fork for the edits that zendo allows at once (ASK-1).
zendo shall tell the parent with a notice in the context of the next question of the user, and list
the forks of a session with the tool `children`. `chat.handoff` continues a fork in Claude Code or
Codex in a terminal, with the MCP server `zendo` of the fork. The instructions of each session shall
allow free talk between a session, its parent and its forks.

## Consequences

- Changed: the definition of the zendo session and its id (zendo-session.md, revision 5), BOARD-12
  (an exception between a parent and its forks), ASK-1 (the limits of the task of a fork), and
  SESSIONS-2 (FORK-20).
- The id of a zendo session is a text: `0` to `4`, or `<parent id>-<n>`. The board, the inboxes
  `session:<id>`, `zendo board watch --session <id>` and the state of zendo take both forms.
- The worktrees of forks stay after a fork closes, as the worktrees of sessions do; the user removes
  them.
- A fork that starts or closes gives the parent no turn; its notice goes with the next question of
  the user (FORK-2, FORK-16).
- SESSIONS-2 counts five Claude Code sessions, one for each agent session; with FORK-20 a fork can
  have one more.
- BOARD-12 gets an exception: between a parent and its forks, the board is not only for
  emergencies. BOARD-37 still limits turns in a row without a question of the user.
- The state of zendo keeps the session ID of each open fork, so that the forks come back after a
  restart (FORK-5).

## Verification

The acceptance tests of [Forks](../../zendo/forks.md) in `tests/tree_worktrees/forks.rs` with the mock agent; a check
with real Claude and real Codex: the agent of a fork of session 0 makes `.worktrees/0-0`,
changes code only there, and session 0 sees it in `children` and gets the message of its start.
