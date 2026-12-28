---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "zendo.md"
prev: "forks.md"
next: "forks-close.md"
level: "forks: how zendo checks that the copy of a session that the agent gives for a fork or a side chat is a copy of its own parent"
note: "Draft for issue #79 from the decision of the user on 2026-12-27 (relayed): 'prove that a fork always continues its own parent', with the check of the parent and the last user message that the adapter of zendo reports (option 2, accepted on 2026-12-27, relayed). Split by topic from forks.md, which held FORK-25 in its revision 3. It waits for the review of the user."
---

# Forks: the parent of a copy

Parent: [zendo](zendo.md). Previous: [Forks](forks.md). Next: [Forks: close](forks-close.md).

A fork and a side chat start with a copy of the agent session of their thread
([Forks](forks.md), [Side chats](side-chats.md)). zendo opens a copy only when it is the copy that
the tab asked for.

**The ask.** Each fork that a tab asks for has a ticket and names the session to copy. An answer
to an earlier ask of the tab, or to a tab that is closed, opens nothing (TICKET-1).

**What the agent reports.** Where the agent reports the parent of the copy and the start of its
last user message (Claude through the adapter of zendo), the copy matches the ask when both hold:

- the parent is the session that the tab asked to copy;
- the last user message and one of the texts that the thread sent last start the same, with the
  whitespace collapsed: one of them is the start of the other. The texts that the thread sent last
  are its last texts that reached the agent as user messages, also an urgent send as one text with
  the links of its files and a held message from its hand-over, and its messages that wait in the
  turn. After a restart, before it sends again, they are its last user messages as the agent
  replayed them; the replay joins messages that come one after the other, so the last user message
  may be anywhere in one. A side chat whose agent stopped copies its own session, and its own texts
  count.

A message that the agent could not read checks only the parent. Codex reports nothing: zendo checks
only the ask.

## Detailed requirements

| ID      | Pattern  | Requirement | Source |
| ------- | -------- | ----------- | ------ |
| FORK-25 | Unwanted | If the answer to the last fork that a tab asked for names another session, or the agent reports a parent or a last user message that does not match that ask, then the system shall not open the copy, shall put the question back, and shall say why. | User, 2026-12-27 (relayed) |
