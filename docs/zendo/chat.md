---
status: "draft"
revision: "8"
date: "2026-12-23"
parent: "zendo.md"
prev: "board-watch.md"
next: "chat-text-chips.md"
level: "the chat input: lines, chips, attachments and @ file suggestions"
note: "Split from claude.md; the user approved the requirements in the chat on 2026-11-14, with CLAUDE-17 for `Image #n` chips and CLAUDE-37 to CLAUDE-39 for image names. Revision 3: CLAUDE-41 and CLAUDE-42 (text chips, approved by the user on 2026-11-13 as CLAUDE-35 and CLAUDE-36 in feat/paste-chips) got new numbers, because main gave those numbers to other requirements. Revision 4: a link to the chip window and the open document in chat-chips.md, asked and approved by the user on 2026-11-17. Revision 5: the queue was CLAUDE-33, the same ID as a requirement of claude.md; it is now CLAUDE-66 (the user, 2026-11-17). Revision 6, asked and approved by the user on 2026-11-19: CLAUDE-28 keeps the commands of zendo, `/new` (ADR 0027). On 2026-12-01 the text of CLAUDE-19, 23, 29, 30 and 36 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-01 the text of CLAUDE-25 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 7 (2026-12-15, issue #238), to keep each document within two pages: rows CLAUDE-20 to CLAUDE-23, CLAUDE-25, CLAUDE-41 and CLAUDE-42 moved unchanged to chat-text-chips.md; rows CLAUDE-16 to CLAUDE-18 and CLAUDE-37 to CLAUDE-39 moved unchanged to chat-attachments.md. Revision 8, a draft for issue #103: CLAUDE-28 suggests the commands of the agent also after a space in the input, and the commands of zendo, with `/side`, `/btw` and `/fork`, at the start; it waits for the review of the user."
---

# Chat

The chat input is where the user writes to the agent. The connection, threads and edits are in
[Claude](claude.md).

**The chat input** is an editor: the arrows and the word keys move in it, every word can change.
`ctrl-j` (or `shift-enter`) adds a line; the status bar names `ctrl-j`, because a terminal without
the kitty keyboard protocol sends `shift-enter` as `enter`. `alt-enter` (or `ctrl-enter`) sends,
also from a code block ([Formatting](panes/text-input/text-formatting.md)). A `\` at the end of the
line and `enter` also add a line, in every terminal. The input grows up to a quarter of the panel,
then scrolls.

**Chips.** A chip in the input brings a text, a file or a template to the agent; `@` suggests files
and `ctrl-t` templates ([Text and file chips](chat-text-chips.md)).

**The transcript.** `tab` in the chat input moves the keys to the transcript. The chat input and
the transcript are a pair: the first `tab` of a run goes to the other pane of the pair, so `tab` in
the transcript goes back to the input. More `tab`s go around the panes and come back into the chat
at the pane where the run started. Another key, a click, a paste, or a pause of 2 seconds starts a
new run. The cursor and the selection keys of read mode work in the transcript. `y` copies the
selection, or the message under the cursor; `a` adds it to the chat input as a chip with `↩` in
its own color. `esc` or `i` goes back to the input.

**The queue.** While the agent answers, `enter` puts the question in a queue under the answer; the
next question of the queue goes when the turn ends, as in Claude Code and Codex. `esc` stops the
answer and puts the queued questions back into the input. While the Claude Code session of the
agent session runs, the question goes to it (see [Sessions](sessions.md)).

**Slash commands.** zendo passes the slash commands of the agent through. The agent sends its list
(ACP `available_commands_update`). `/` and the start of a name show the 4 best commands with their
descriptions; the arrows choose, `tab` (or `enter` on a name that is not complete) takes one. A
command of the agent shows at the start of the input and after a space in it, as in Claude Code; the
input goes to the agent as typed. zendo does its own commands itself and does not send them: `/new`
([Chat history](chat-history.md)), `/side`, `/btw` ([Side chats](side-chats.md)) and `/fork`
([Forks](forks.md)). They work and show only at the start of the input, and win over a command of
the agent with the same name ([ADR 0027](../architecture/decisions/0027-zendo-slash-commands.md)). Where the agent lists no
`/model` or `/effort`, zendo has them ([The model and the effort of the session](chat-settings.md)).

**Attachments.** Dropped files, pasted paths and pasted images become chips in the input
([Attachments of the chat input](chat-attachments.md)).

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| CLAUDE-15 | Ubiquitous | The system shall let the user move and edit anywhere in the chat input, and show it on up to a quarter of the panel height. | User, 2026-11-11 |
| CLAUDE-30 | Event      | When the user runs the action `chat.newline`, the system shall add a line, and the status bar shall name the key of the action. | User, 2026-11-12; changed by the user, 2026-11-17: `alt-enter` sends |
| CLAUDE-29 | Event      | When the user runs the action `global.next_pane` in the chat input, the system shall move the keys to the transcript, where the actions of `transcript` work: the cursor, the selection, `transcript.copy`, and `transcript.add_to_chat`, which adds the text to the input as a chip of its own color. | User, 2026-11-12 |
| CLAUDE-36 | Event      | When the user runs the action `global.next_pane` in the chat input or the transcript after another key, a click, a paste, or a pause of 2 seconds, the system shall move the keys to the other pane of the two; when the user runs it again, the system shall move the focus around the panes and back into the chat at the pane where the runs started. | User, 2026-11-13 |
| CLAUDE-66 | Event      | When the user sends a question while the agent answers, the system shall show it in a queue under the answer, and send it when the turn ends. | User, 2026-11-12 |
| CLAUDE-34 | Event      | When the user presses `esc` while the agent answers, the system shall stop the answer and put the queued questions back into the chat input. | User, 2026-11-12 |
| CLAUDE-28 | Event      | When the user types `/` at the start of the chat input or after a space in it, the system shall show the slash commands of the agent that match, and at the start of the input also the commands of zendo that match, do a command of zendo itself, and send a command of the agent to the agent as the user typed it. | User, 2026-11-12; User, 2026-11-19; issue #103 |
| CLAUDE-19 | Event      | When the user runs the action `chat.send` after a `\` at the end of the chat input, the system shall replace the `\` with a new line.    | User, 2026-11-12 |
| CLAUDE-24 | Ubiquitous | The system shall show the messages of the user on a block of their own color, and the messages of the agent on the panel, with inline code that stands out from the panel. | User, 2026-11-12 |

CLAUDE-20 to CLAUDE-23, CLAUDE-25, CLAUDE-41 and CLAUDE-42 are in
[Text and file chips](chat-text-chips.md); CLAUDE-16 to CLAUDE-18 and CLAUDE-37 to CLAUDE-39 are in
[Attachments of the chat input](chat-attachments.md).

Tests that verify detailed requirements: `user_and_agent_messages_look_different` (CLAUDE-24),
`a_name_that_starts_with_the_query_comes_first` and
`slash_commands_come_from_the_agent_and_go_to_it_as_typed` (CLAUDE-28),
`ctrl_j_is_a_new_line_and_the_status_bar_says_so` (CLAUDE-15, CLAUDE-30),
`the_cursor_moves_and_selects_in_the_transcript` and
`tab_goes_to_the_transcript_to_select_copy_and_add` (CLAUDE-29),
`the_first_tab_goes_to_the_sister_pane_of_the_chat` (CLAUDE-36),
`a_question_while_the_agent_answers_waits_in_the_queue` (CLAUDE-66) and
`esc_stops_and_puts_the_queue_back_in_the_input` (CLAUDE-34) in `tests/chat/chat_queue.rs`.
