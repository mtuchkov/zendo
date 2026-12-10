---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "chat-chips.md"
next: "chat-messages.md"
level: "what the user sees and does with the chat tools under the chat input: the choice of the open document and the keys of the tools"
note: "Draft from the request of the user on 2026-12-10: the line of the open document moves under the chat input, is off by default, and becomes the first of the chat tools, with keys. It replaces CLAUDE-54 to CLAUDE-56 of chat-chips.md. Open point 1 has a default that holds until the user answers."
---

# Chat tools

The chat input is in [Chat](chat.md) and [Chips of the chat input](chat-chips.md); each agent
session has its own input (CLAUDE-43). Parent: [zendo](zendo.md).

**The chat tools.** Under the chat input and its suggestions, the chat shows its tools, one on each
line. A tool is a checkbox or an action that waits for a confirmation. Today the only tool is `open
document`; it does not show for all notes, a slash command, or no document.

**The open document.** By default the tool is `[ ] open document`, and the question goes without the
document; `[x] open document` sends it as CLAUDE-26 says. The choice stays while the same document
stays open, also when its text changes; another document starts off. A `/side`, `/btw`, `/fork` or
`/new` question takes the choice of its input. A task about a named file sends it (TOOLS-14).

**The keys.** `down` on the last row of the chat input, after the history (HISTORY-6), puts the
cursor on the first tool. There the arrows and `h`, `j`, `k`, `l` move it, `space` and `enter` turn
a checkbox on or off, and `enter` confirms an action. `up` or `k` on the top tool, and `esc`, go
back to the place in the input. A click elsewhere takes the cursor off the tools. Like the text of
the input, the tools belong to the input of one agent session or tab.

## Architecturally significant requirements

This document has no architecturally significant requirement of its own. TOOLS-3 changes what goes
to the agent, within CLAUDE-26 of [Claude](claude.md).

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| TOOLS-1  | State      | While a document is open and the question is not across all notes or a slash command, the system shall show the tool `open document` on the first line of the chat tools, under the chat input and its suggestions. | User, 2026-12-10 |
| TOOLS-2  | Event      | When the user opens a document in the session, the system shall show the tool unselected: `[ ] open document`. | User, 2026-12-10 |
| TOOLS-3  | State      | While the tool shows `[ ] open document`, the system shall send a question that names no file of its own (TOOLS-14) without the file, its project rules, its path, the current line, and the text of a new note. | User, 2026-12-10; CLAUDE-26 |
| TOOLS-4  | Event      | When the user clicks a checkbox tool, or runs the action `tools.toggle` or `tools.confirm` while the cursor is on it, the system shall switch it between `[x]` and `[ ]`. | User, 2026-12-10 |
| TOOLS-5  | State      | While the same document stays open, the system shall keep the choice of the tool `open document`, also when the text of the document changes. | Design; open point 1 |
| TOOLS-6  | Event      | When the user presses `down` on the last row of the chat input, no message of the history shows, no suggestions are open, and the chat tools show, the system shall put the cursor on the first tool. | User, 2026-12-10 |
| TOOLS-7  | State      | While the cursor is on the chat tools, the system shall move it with the actions `tools.up`, `tools.down`, `tools.left` and `tools.right`, and ignore the keys that have no action of the pane `tools` or of the pane `global`. | User, 2026-12-10 |
| TOOLS-8  | Event      | When the user runs `tools.up` on the top tool, or `tools.back`, the system shall put the cursor back into the chat input, at the place where it was. | User, 2026-12-10 |
| TOOLS-9  | Ubiquitous | The system shall run a tool that needs a confirmation only on the action `tools.confirm`. | User, 2026-12-10 |
| TOOLS-10 | State      | While the cursor is on a tool, the system shall show the tool in the color of the cursor and show no cursor in the chat input. | Design |
| TOOLS-11 | Event      | When the chat tools stop showing while the cursor is on them, the system shall put the cursor back into the chat input. | Design |
| TOOLS-12 | Ubiquitous | The system shall give the actions of the pane `tools` these keys by default: `up` and `k`, `down` and `j`, `left` and `h`, `right` and `l`, `space` for `toggle`, `enter` for `confirm`, and `esc` for `back`. | User, 2026-12-10 |
| TOOLS-13 | Event      | When the user sends a `/side`, `/btw`, `/fork` or `/new` question, the system shall send the open document with it only while the user selected the tool in the input where the question was written. | Design |
| TOOLS-14 | Event      | When the user asks about a named file, such as the task of `S` or of a note for a spec (SPEC-1), the system shall send that file with the question as CLAUDE-26 says, whatever the tool `open document` shows: for the task of `S`, the version in the checkout of the session (FILES-38), and no file while that checkout has no version of it (FILES-40); for the spec task, the note where the user wrote it (SPEC-11). | Design |
| TOOLS-15 | Ubiquitous | The system shall keep the cursor on the chat tools and the choice of the open document in the chat input of each agent session and each tab, and a change in one input shall not change another. | User, 2026-12-10; CLAUDE-43 |

Tests of detailed requirements: in `tests/chat_tools.rs`,
`the_open_document_is_off_until_the_user_selects_it` (TOOLS-1 to TOOLS-5),
`the_keys_move_between_the_input_and_the_tools` (TOOLS-4, TOOLS-6 to TOOLS-8, TOOLS-10),
`a_click_in_the_input_takes_the_cursor_off_the_tools` (TOOLS-4),
`the_tools_of_one_session_do_not_leak_to_another` (TOOLS-15); in `tests/side_chats.rs`,
`a_side_chat_answers_no_to_each_permission` (TOOLS-13).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| 1. Does a document that opens again keep its earlier choice? Default: no, it starts with `[ ]`. | TOOLS-2, TOOLS-5 | User |
