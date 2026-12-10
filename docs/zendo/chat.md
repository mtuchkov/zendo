---
status: "draft"
revision: "7"
date: "2026-12-10"
parent: "zendo.md"
prev: "board-watch.md"
next: "chat-settings.md"
level: "the chat input: lines, chips, attachments and @ file suggestions"
note: "Split from claude.md; the user approved the requirements in the chat on 2026-11-14, with CLAUDE-17 for `Image #n` chips and CLAUDE-37 to CLAUDE-39 for image names. Revision 3: CLAUDE-41 and CLAUDE-42 (text chips, approved by the user on 2026-11-13 as CLAUDE-35 and CLAUDE-36 in feat/paste-chips) got new numbers, because main gave those numbers to other requirements. Revision 4: a link to the chip window and the open document in chat-chips.md, asked and approved by the user on 2026-11-17. Revision 5: the queue was CLAUDE-33, the same ID as a requirement of claude.md; it is now CLAUDE-66 (the user, 2026-11-17). Revision 6, asked and approved by the user on 2026-11-19: CLAUDE-28 keeps the commands of zendo, `/new` (ADR 0027). On 2026-12-01 the text of CLAUDE-19, 23, 29, 30 and 36 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-01 the text of CLAUDE-25 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 7, a draft for issue #103: CLAUDE-28 suggests the commands of the agent also after a space in the input, and the commands of zendo, with `/side`, `/btw` and `/fork`, at the start; it waits for the review of the user."
---

# Chat

The chat input is where the user writes to the agent. The connection, threads and edits are in
[Claude](claude.md).

**The chat input** is an editor: the arrows and the word keys move in it, every word can change.
`ctrl-j` (or `shift-enter`) adds a line; the status bar names `ctrl-j`, because
a terminal without the kitty keyboard protocol sends `shift-enter` as `enter`. `alt-enter` (or
`ctrl-enter`) sends, also from a code block ([Text input](panes/text-input/text-formatting.md)). A `\` at the end of the line and `enter`
also add a line, in every terminal. The input grows up to a quarter of the panel, then scrolls.

**Chips.** A text chip shows the first 15 chars of its text and always the number of its lines, as
`IF a legal hold… · 3 lines`; it brings the text as context. A selection added to the chat is a
text chip. A paste of more than one line, or of more than 200 chars, is a text chip too: it starts
with the pasted text, and a short paste stays text. A file chip shows the last 4 chars of its folder and the first 10 chars of its
name, as `ates/specificat`. The arrows step over a chip as one unit, and the chip at the cursor
shows in the accent color; `backspace` and `delete` remove it. A double-click on a chip shows what it brings ([Chips and the open document](chat-chips.md)). `@` and the start of a name show the
4 best files under the input; the arrows choose, `tab` or `enter` adds the file as a chip. `ctrl-t`
does the same for templates: the chip tells the agent to write a new document from the template, for
example a specification from the notes the user names with `@`.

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

**Slash commands.** zendo passes the slash commands of the agent through. The agent sends its
list (ACP `available_commands_update`). `/` and the start of a name show the 4 best commands with
their descriptions; the arrows choose, `tab` (or `enter` on a name that is not complete) takes one.
A command of the agent shows at the start of the input and after a space anywhere in it, as in
Claude Code; the input goes to the agent as the user typed it. zendo has commands of its own, which
it does itself and does not send: `/new` ([Chat history](chat-history.md)), `/side`, `/btw` ([Side
chats](side-chats.md)) and `/fork` ([Forks](forks.md)). They work only at the start of the input,
so they show only there, with the commands of the agent, and win over a command of the agent with the same name
([ADR 0027](../architecture/decisions/0027-zendo-slash-commands.md)). Where the agent lists no `/model` or `/effort`, zendo has them
([The model and the effort of the session](chat-settings.md)).

**Attachments.** When the user drops files on the terminal, or pastes their paths, the chat input
gets one chip for each file: `[image name]` for an image, `[file name]` for any other file. `ctrl-v`
in the chat pastes an image from the clipboard as an `Image #1` chip, then `Image #2`, and so on;
when the name model has named the image, the chip says `Image: <name>`. zendo sends an image as image
data when the agent takes images, and every other file as a link to it.

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| CLAUDE-15 | Ubiquitous | The system shall let the user move and edit anywhere in the chat input, and show it on up to a quarter of the panel height. | User, 2026-11-11 |
| CLAUDE-30 | Event      | When the user runs the action `chat.newline`, the system shall add a line, and the status bar shall name the key of the action. | User, 2026-11-12; changed by the user, 2026-11-17: `alt-enter` sends |
| CLAUDE-16 | Event      | When the user drops or pastes the paths of existing files into the chat input, the system shall show one chip for each file and send the files with the question. | User, 2026-11-12 |
| CLAUDE-17 | Event      | When the user pastes an image from the clipboard into the chat input, the system shall save it and show it as an `Image #n` chip, where n is the lowest number that no chip in the input has. | User, 2026-11-12 |
| CLAUDE-37 | Event      | When the user pastes an image from the clipboard into the chat input, the system shall ask the model that `[name_models]` names (NAMES-12) for a name of 1 to 3 words of what the image shows, without a message in the thread. | User, 2026-11-14 |
| CLAUDE-38 | Event      | When the name of a pasted image comes while its chip is in the chat input, the system shall label the chip `Image: <name>`, unique in the input. | User, 2026-11-14 |
| CLAUDE-39 | Unwanted   | If the agent takes no images or gives no name, then the system shall keep the label `Image #n`. | User, 2026-11-14 |
| CLAUDE-29 | Event      | When the user runs the action `global.next_pane` in the chat input, the system shall move the keys to the transcript, where the actions of `transcript` work: the cursor, the selection, `transcript.copy`, and `transcript.add_to_chat`, which adds the text to the input as a chip of its own color. | User, 2026-11-12 |
| CLAUDE-36 | Event      | When the user runs the action `global.next_pane` in the chat input or the transcript after another key, a click, a paste, or a pause of 2 seconds, the system shall move the keys to the other pane of the two; when the user runs it again, the system shall move the focus around the panes and back into the chat at the pane where the runs started. | User, 2026-11-13 |
| CLAUDE-66 | Event      | When the user sends a question while the agent answers, the system shall show it in a queue under the answer, and send it when the turn ends. | User, 2026-11-12 |
| CLAUDE-34 | Event      | When the user presses `esc` while the agent answers, the system shall stop the answer and put the queued questions back into the chat input. | User, 2026-11-12 |
| CLAUDE-28 | Event      | When the user types `/` at the start of the chat input or after a space in it, the system shall show the slash commands of the agent that match, and at the start of the input also the commands of zendo that match, do a command of zendo itself, and send a command of the agent to the agent as the user typed it. | User, 2026-11-12; User, 2026-11-19; issue #103 |
| CLAUDE-18 | Optional   | Where the agent takes images, the system shall send an attached image as image data; otherwise as a link to the file.         | User, 2026-11-12 |
| CLAUDE-19 | Event      | When the user runs the action `chat.send` after a `\` at the end of the chat input, the system shall replace the `\` with a new line.    | User, 2026-11-12 |
| CLAUDE-20 | Ubiquitous | The system shall label a text chip with the first 15 chars of its text.                                 | User, 2026-11-12 |
| CLAUDE-41 | Ubiquitous | The system shall show the number of lines of the text on each text chip, also when the text has one line. | User, 2026-11-13 |
| CLAUDE-42 | Event      | When the user pastes text of more than one line, or of more than 200 chars, into the chat input, the system shall show it as a text chip that starts with the first chars of the text, and send the text as context. | User, 2026-11-13 |
| CLAUDE-21 | Ubiquitous | The system shall label a file chip with the last 4 chars of its folder and the first 10 chars of its name.         | User, 2026-11-12 |
| CLAUDE-22 | Event      | When the user types `@` and a part of a file name in the chat input, the system shall show the 4 best matching files under the input, also for a name with a typo, and add the chosen file as a chip. | User, 2026-11-12 |
| CLAUDE-23 | Event      | When the user moves the cursor, or deletes a character, next to a chip, the system shall move over or remove the whole chip. | User, 2026-11-12 |
| CLAUDE-24 | Ubiquitous | The system shall show the messages of the user on a block of their own color, and the messages of the agent on the panel, with inline code that stands out from the panel. | User, 2026-11-12 |
| CLAUDE-25 | Event      | When the user runs the action `chat.templates`, the system shall suggest only templates, as `@` suggests files, and add the chosen one as a chip that tells the agent to write a new document from it. | User, 2026-11-12 |

Tests that verify detailed requirements: `dropped_files_are_paths_and_nothing_else` and
`a_dropped_macos_screenshot_is_one_file` (CLAUDE-16), `pasted_images_are_numbered_chips` (CLAUDE-17),
`a_pasted_image_gets_its_name_from_the_name_model` (mock agent; CLAUDE-37, CLAUDE-38, CLAUDE-39),
`images_and_files_go_with_the_prompt` (mock agent; CLAUDE-16, CLAUDE-18),
`a_text_chip_says_its_first_chars_and_its_lines` (CLAUDE-20, CLAUDE-41),
`a_long_paste_is_a_chip_and_a_short_one_is_text` and `a_pasted_text_is_a_chip_that_starts_with_its_text` (CLAUDE-42), `a_file_chip_says_its_folder_tail_and_name_head`
(CLAUDE-21), `files_match_by_start_part_and_typo` (CLAUDE-22), `user_and_agent_messages_look_different` (CLAUDE-24), `templates_are_named_ones_and_those_of_templates_folders`,
`ctrl_t_suggests_only_templates` (CLAUDE-25), `a_name_that_starts_with_the_query_comes_first` and
`slash_commands_come_from_the_agent_and_go_to_it_as_typed` (CLAUDE-28),
`ctrl_j_is_a_new_line_and_the_status_bar_says_so` (CLAUDE-15, CLAUDE-30),
`the_cursor_moves_and_selects_in_the_transcript` and `tab_goes_to_the_transcript_to_select_copy_and_add` (CLAUDE-29),
`the_first_tab_goes_to_the_sister_pane_of_the_chat` (CLAUDE-36), `at_adds_a_file_chip_that_moves_and_goes_as_one`
(CLAUDE-22, CLAUDE-23), `a_question_while_the_agent_answers_waits_in_the_queue` (CLAUDE-66) and
`esc_stops_and_puts_the_queue_back_in_the_input` (CLAUDE-34) in `tests/chat_queue.rs`.
