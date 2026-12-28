---
status: "implemented"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "forks-parent.md"
next: "forks-talk.md"
level: "how a fork closes: by its tab, and with a new thread of its parent in zendo or in Claude Code"
note: "Split by topic from forks.md on 2026-12-10, with FORK-8 and FORK-19 (approved by the user on 2026-12-03) and FORK-21. FORK-22 and FORK-23 are new identifiers from the decision of the user on 2026-12-10 in chat: every way to start a new thread closes the forks in the same way. Approved by the user on 2026-12-10. On 2026-12-10 the user approved the new text of FORK-22: any agent in a terminal, and the exception of a fork in its terminal."
---

# Forks: close

Parent: [zendo](zendo.md). Previous: [Forks: the parent of a copy](forks-parent.md). Next:
[Forks: parent and talk](forks-talk.md).

A [fork](forks.md) closes when the user closes its tab, and when its parent starts a new thread.
Each way does the same: the same checks, the same question, the same result.

**The close.** Closing the tab of a fork, with `×` or the action `chat.side_close`, ends its session
of the agent. zendo does not remove its worktree or its branch. If the worktree has changes that
are not committed, zendo asks first: a second press within a few seconds closes the fork. A fork
that runs in its terminal does not close; the user ends it there first.

**A new thread in zendo.** `chat.new_thread`, `/new` and `/clear` in the chat of the parent close
each fork of the parent in the same way, before the new thread starts. zendo checks the checkout of
the parent and the worktree of each fork, and asks once.

**A new thread in Claude Code.** While the thread of the parent runs in Claude Code in its terminal,
`/clear` in the chat of zendo is checked and asked for in the same way before zendo sends it to
Claude Code. `/clear` typed in the terminal itself reaches zendo only after Claude Code has cleared
the conversation, through its hook: zendo then closes the side chats and the forks of the thread
without a question. Nothing is lost: the worktrees and the branches stay. Codex reports a new
conversation through the same hook, but only at its first question ([Codex hooks](codex-hooks.md)).

**A fork in its terminal.** A fork that runs in Claude Code in its terminal does not close. A new
thread in zendo, also `/clear` for Claude Code, does not start until the user ends the fork there.
After `/clear` typed in the terminal of the parent, which zendo learns too late to stop, the fork
stays open.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FORK-8  | Event      | When the user closes the tab of a fork, the system shall end its session of the agent, and shall not remove its worktree or its branch. | Design |
| FORK-19 | Unwanted   | If the worktree of a fork has changes that are not committed when the user closes the fork, then the system shall ask the user before it closes the fork. | User, 2026-12-03 |
| FORK-21 | Event      | When the user starts a new thread in the parent of a fork, the system shall first close the fork as when the user closes its tab (FORK-8, FORK-19). | User, 2026-12-10 |
| FORK-22 | Event      | When the agent in the terminal of a thread reports a new conversation (`/clear`, `/new`), the system shall close the side chats and the forks of that thread, but a fork that runs in its terminal, without a question. | User, 2026-12-10 |
| FORK-23 | Event      | When the user sends `/clear` in the chat of a thread that runs in Claude Code, the system shall check and ask as for a new thread (FORK-21, HISTORY-12) before it sends `/clear` to Claude Code. | User, 2026-12-10 |
