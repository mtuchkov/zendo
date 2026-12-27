---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "questions.md"
next: "threads.md"
level: "the options of a question of the agent in the chat: how they show, their keys and clicks, and their order"
note: "Split from questions.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Not reviewed by the user."
---

# Options of a question

Which questions zendo answers itself and which go to the user are in
[Questions of the agent](questions.md). This document states how a question that goes to the user
shows in the chat, and how the user answers it.

**The quick action.** zendo shows the question at the end of the transcript of the thread: the tool,
and what it will do: the full command, or the input of the tool. The options stand under it in one
row, as for a question of the agent with choices (ACT-4 in [Activity of the agent](activity.md)),
and the status line shows `waits for your answer` (ACT-5).

- For a shell command: `Run in zendo shell`, `No`, `Say what to do instead`.
- For another tool: the options of the agent, for example `Allow once` and `No`, and
  `Say what to do instead`.

**The keys.** While a question waits, `up` on the first line of the chat input moves to the
options (ASK-5). `left` and `right` choose, `enter` answers, `esc` or `down` go back to the input,
which keeps its text. A click on an option answers too. Questions come one at a time, in their
order.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| ASK-8  | State      | While the options have the focus, the system shall move between them with the actions `options.prev` and `options.next`, answer with `options.answer`, and go back to the input with `esc` or `options.back`. | User, 2026-11-17 |
| ASK-9  | Event      | When the user clicks an option, the system shall answer with it. | Design |
| ASK-10 | Ubiquitous | The system shall show one question at a time for each thread, in the order of the requests. | Design |
| ASK-11 | Event      | When the user answers `No` to a shell command, the system shall answer *no* to the agent, and `command_result` shall report the command as refused. | Design |
| ASK-12 | Event      | When the user stops the answer while a question waits, the system shall remove the question and cancel the request. | Design; CLAUDE-11 |
