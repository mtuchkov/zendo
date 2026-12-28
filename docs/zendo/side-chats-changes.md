---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "zendo.md"
prev: "side-chats.md"
next: "forks.md"
level: "side chats: how the agent of a side chat answers a request for a change, and how the side chat shows a request that zendo refused"
note: "Split by topic from side-chats.md for issue #99 (finding AT-27 of the manual acceptance test): a request for an edit in a side chat went through questions and a plan before zendo refused it, and the side chat called the refused plan a shell command. Decision of the user on 2026-12-27 (relayed): a side chat of Claude Code keeps the plan mode with the boundary of ASIDE-25, and does not take a read-only mode with no plan step such as `dontAsk`; this closed the open point. ASIDE-25 and ASIDE-26 accepted by the user on 2026-12-27 (\"yes\", relayed by the main session)."
---

# Side chats: a request for a change

Parent: [zendo](zendo.md). Previous: [Side chats](side-chats.md). Next: [Forks](forks.md).

A side chat only reads ([Side chats](side-chats.md), ASIDE-2, ASIDE-17). The read-only mode of an
agent can still let it prepare a change: the plan mode of Claude Code asks the user about the
change, then asks the user to approve a plan, and zendo refuses that approval. So the user waits
through questions for a change that cannot come.

**Answer.** The boundary of the first question of a side chat (ASIDE-3) tells the agent that a
side chat changes nothing: when a question asks for a change, the agent answers at once that a
side chat only reads, and that the change belongs in the thread or in a fork (`/fork`). It asks no
questions about the change, makes no plan of it, and does not ask to leave the read-only mode.

**Limit.** The boundary asks the agent; it does not make the agent obey. The read-only mode of
Claude Code tells the agent to end each turn with a question or a plan, and the boundary competes
with that text. When the agent ignores the boundary, the user still sees its questions, then the
refusal of the plan with its reason (ASIDE-26), and then `stopped`, as Claude Code ends a turn whose
plan the user refused. The file does not change in either case (ASIDE-2). The user chose the plan
mode with the boundary on 2026-12-27: a read-only mode with no plan step, such as `dontAsk`, would
run each tool that the settings of the user allow with no permission request.

**Refusal.** zendo answers *no* to each permission request of a side chat (ASIDE-2), also to a
request to approve a plan or to leave the read-only mode. The side chat shows the title of the
request with the reason: `a side chat only reads: refused <title>`. The words
`blocked a shell command` stay for a shell command, which zendo refuses in each session.

## Detailed requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| ASIDE-25 | Event   | When the user sends the first question of a side chat, the system shall add to its boundary that the agent shall answer a request for a change at once with the reason that a side chat only reads, and shall not ask questions about the change, plan it, or ask to leave the read-only mode. | Issue #99 |
| ASIDE-26 | Event   | When the system answers *no* to a permission request of the agent of a side chat that is not a shell command, the system shall show the title of the request in the side chat with the reason that a side chat only reads. | Issue #99 |
