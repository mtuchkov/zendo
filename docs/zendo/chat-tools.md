---
status: "implemented"
approved: "2026-12-10"
revision: "2"
date: "2026-12-10"
parent: "zendo.md"
prev: "chat-chips.md"
next: "chat-messages.md"
level: "what the user sees and does with the chat tools under the chat input: the choice of the open document and the keys of the tools"
note: "Draft from the request of the user on 2026-12-10: the line of the open document moves under the chat input, is off by default, and becomes the first of the chat tools, with keys. It replaces CLAUDE-54 to CLAUDE-56 of chat-chips.md. Open point 1 has a default that holds until the user answers. Revision 2, from the user on 2026-12-10: the choice follows a rename and the first save, the cursor belongs to its session, and the tool takes the document that the screen shows (TOOLS-5, TOOLS-15, TOOLS-16). The user approved TOOLS-1 to TOOLS-16 and the answer to open point 1 on 2026-12-10."
---

# Chat tools

The chat input is in [Chat](chat.md) and [Chips of the chat input](chat-chips.md); each agent
session has its own input (CLAUDE-43). Parent: [zendo](zendo.md).

**The chat tools.** Under the chat input and its suggestions, the chat shows its tools, one on each
line. A tool is a checkbox or an action that waits for a confirmation. Today the only tool is `open
document`; it does not show for all notes, a slash command, or no document.

**The open document.** The tool is about the document of the note pane, as the screen shows it when
the question goes; a float over it changes nothing. By default it is `[ ]`, and the question goes
without the document; `[x]` sends it as CLAUDE-26 says. The choice stays with the same document,
also after a rename; another document starts off. `/side`, `/btw`, `/fork` and `/new` take the
choice of their input. A task about a named file sends it (TOOLS-14).

**The keys.** `down` on the last row of the chat input, after the history (HISTORY-6), goes to the
tools; `up` or `k` on the top tool, and `esc`, go back to the place in the input. The keys are in
TOOLS-6 to TOOLS-12. Like the text of the input, the tools belong to one agent session or tab, and
come back with it.

## Architecturally significant requirements

This document has none of its own: TOOLS-3 works within CLAUDE-26 of [Claude](claude.md).

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| TOOLS-1  | State      | While a document is open and the question is not across all notes or a slash command, the system shall show the tool `open document` on the first line of the chat tools, under the chat input and its suggestions. | User, 2026-12-10 |
| TOOLS-2  | Event      | When the user opens a document in the session, the system shall show the tool unselected: `[ ] open document`. | User, 2026-12-10 |
| TOOLS-3  | State      | While the tool shows `[ ] open document`, the system shall send a question that names no file of its own (TOOLS-14) without the file, its project rules, its path, the current line, and the text of a new note. | User, 2026-12-10; CLAUDE-26 |
| TOOLS-4  | Event      | When the user clicks a checkbox tool, or runs the action `tools.toggle` or `tools.confirm` while the cursor is on it, the system shall switch it between `[x]` and `[ ]`. | User, 2026-12-10 |
| TOOLS-5  | State      | While the same document stays open, the system shall keep the choice of the tool `open document`, also when its text changes, a new note gets its file, it or its folder is renamed or moved, or the session gets a checkout of its own. | User, 2026-12-10; open point 1 |
| TOOLS-6  | Event      | When the user presses `down` on the last row of the chat input, no message of the history shows, no suggestions are open, and the chat tools show, the system shall put the cursor on the first tool. | User, 2026-12-10 |
| TOOLS-7  | State      | While the cursor is on the chat tools, the system shall move it with the actions `tools.up`, `tools.down`, `tools.left` and `tools.right`, and ignore the keys that have no action of the pane `tools` or of the pane `global`. | User, 2026-12-10 |
| TOOLS-8  | Event      | When the user runs `tools.up` on the top tool, or `tools.back`, the system shall put the cursor back into the chat input, at the place where it was. | User, 2026-12-10 |
| TOOLS-9  | Ubiquitous | The system shall run a tool that needs a confirmation only on the action `tools.confirm`. | User, 2026-12-10 |
| TOOLS-10 | State      | While the cursor is on a tool, the system shall show the tool in the color of the cursor and show no cursor in the chat input. | Design |
| TOOLS-11 | Event      | When the chat tools stop showing while the cursor is on them, the system shall put the cursor back into the chat input. | Design |
| TOOLS-12 | Ubiquitous | The system shall give the actions of the pane `tools` these keys by default: `up` and `k`, `down` and `j`, `left` and `h`, `right` and `l`, `space` for `toggle`, `enter` for `confirm`, and `esc` for `back`. | User, 2026-12-10 |
| TOOLS-13 | Event      | When the user sends a `/side`, `/btw`, `/fork` or `/new` question, the system shall send the open document with it only while the user selected the tool in the input where the question was written. | Design |
| TOOLS-14 | Event      | When the user asks about a named file, such as the task of `S` or of a note for a spec (SPEC-1), the system shall send that file as CLAUDE-26 says, whatever the tool shows: for `S`, its version in the checkout of the session, and none while there is none (FILES-38, FILES-40); for the spec task, the note where the user wrote it (SPEC-11). | Design |
| TOOLS-15 | Ubiquitous | The system shall keep the cursor on the chat tools and the choice of the open document in the chat input of each agent session and each tab, restore them when that input shows again, and change no other input. | User, 2026-12-10; CLAUDE-43 |
| TOOLS-16 | Ubiquitous | The system shall show, toggle and send the tool `open document` for the document of the note pane, not for a float over it. | User, 2026-12-10 |

Tests: `tests/chat/chat_tools.rs`, `tests/chat/side_chats.rs`,
`crates/zendo-core/src/core/agent/chat_input/tools_tests.rs`.

## Open points

None: the user answered open point 1 on 2026-12-10: a document that opens again starts with `[ ]`
(TOOLS-2).
