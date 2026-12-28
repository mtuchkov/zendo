---
status: "draft"
approved: "2026-12-15"
revision: "3"
date: "2026-12-27"
parent: "zendo.md"
prev: "chat.md"
next: "chat-attachments.md"
level: "the text chips and the file chips of the chat input: their labels, the long paste, `@` file suggestions, templates, and how the cursor treats a chip"
note: "Split from chat.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; chat.md is approved, and these requirements were part of it. Approved by the user on 2026-12-15 (#323). Revision 2, a draft for issue #78: CLAUDE-68, a text chip sent alone goes with no question of zendo; it waits for the review of the user. Revision 3, a draft for issue #78: CLAUDE-71, zendo sends no question in the name of the user that the input did not show; the default question of an action shows in the input as selected text; CLAUDE-68 is retired, as CLAUDE-71 covers it, and its tests verify CLAUDE-71. The user approved the texts of CLAUDE-71, CLAUDE-86 and CLAUDE-87 and the retirement of CLAUDE-68 on 2026-12-27 (\"78 approved\", relayed in the words of the user). On 2026-12-27 the user approved the second text of CLAUDE-71, with the posts of the board, the project rules and the notes folder under headings of their own, and the labels of the say-here, template and note-to-spec chips (\"CLAUDE-71 ok and chip text ok\", relayed in the words of the user)."
---

# Text and file chips

The chat input is in [Chat](chat.md). Attachments and images are in
[Attachments of the chat input](chat-attachments.md), and the chip window in
[Chips of the chat input](chat-chips.md).

**Chips.** A text chip shows the first 15 chars of its text and always the number of its lines, as
`IF a legal hold… · 3 lines`; it brings the text as context. A selection added to the chat is a text
chip. A paste of more than one line, or of more than 200 chars, is a text chip too: it starts with
the pasted text, and a short paste stays text. A text chip sent alone goes with no question. A file chip
shows the last 4 chars of its folder and the first 10 chars of its name, as `ates/specificat`. The
arrows step over a chip as one unit, and the chip at the cursor shows in the accent color;
`backspace` and `delete` remove it. A double-click on a chip shows what it brings ([Chips of the
chat input](chat-chips.md)). `@` and the start of a name show the 4 best files under the input; the
arrows choose, `tab` or `enter` adds the file as a chip. `ctrl-t` does the same for templates: the
chip tells the agent to write a new document from the template, for example a specification from the
notes the user names with `@`.

**Default questions.** zendo sends no question in the name of the user that the input did not show.
When an action of zendo (`delta.ask`, the ask about the selection, say here) gives the chat input a
default question, the question goes into the input as selected text, after the chips: `enter` sends
it, the first typed char replaces it, and `delete` removes it. Words that the user typed before
stay, and no default question comes then.

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| CLAUDE-20 | Ubiquitous | The system shall label a text chip with the first 15 chars of its text.                                 | User, 2026-11-12 |
| CLAUDE-41 | Ubiquitous | The system shall show the number of lines of the text on each text chip, also when the text has one line. | User, 2026-11-13 |
| CLAUDE-42 | Event      | When the user pastes text of more than one line, or of more than 200 chars, into the chat input, the system shall show it as a text chip that starts with the first chars of the text, and send the text as context. | User, 2026-11-13 |
| CLAUDE-71 | Event      | When the system sends a message of the user to the agent, the system shall include only the questions and instructions that the chat input showed as text, as a chip or as a command, and, each under a heading of its own, the posts of the board, the rules of project-structure.toml and the notes folder of a question about all notes. | Issue #78; User, 2026-12-27 |
| CLAUDE-86 | Event      | When an action of zendo gives a default question, the system shall put the question into the chat input as selected, editable text. | Issue #78; User, 2026-12-27 |
| CLAUDE-87 | Ubiquitous | The system shall name in the label of each chip and each command the instruction that it brings to the agent. | Issue #78; User, 2026-12-27 |
| CLAUDE-21 | Ubiquitous | The system shall label a file chip with the last 4 chars of its folder and the first 10 chars of its name.         | User, 2026-11-12 |
| CLAUDE-22 | Event      | When the user types `@` and a part of a file name in the chat input, the system shall show the 4 best matching files under the input, also for a name with a typo, and add the chosen file as a chip. | User, 2026-11-12 |
| CLAUDE-23 | Event      | When the user moves the cursor, or deletes a character, next to a chip, the system shall move over or remove the whole chip. | User, 2026-11-12 |
| CLAUDE-25 | Event      | When the user runs the action `chat.templates`, the system shall suggest only templates, as `@` suggests files, and add the chosen one as a chip that tells the agent to write a new document from it. | User, 2026-11-12 |

Tests that verify detailed requirements: `a_text_chip_says_its_first_chars_and_its_lines`
(CLAUDE-20, CLAUDE-41), `a_long_paste_is_a_chip_and_a_short_one_is_text` and
`a_pasted_text_is_a_chip_that_starts_with_its_text` (CLAUDE-42),
`a_chip_alone_without_a_default_question_sends_only_its_text`,
`a_pasted_text_sent_alone_goes_without_a_question_of_zendo`,
`a_queued_paste_comes_back_into_the_input_as_its_chip_only`,
`a_deleted_default_question_leaves_no_send_in_the_hint` (CLAUDE-71),
`an_action_puts_its_default_question_selected_into_the_input`,
`a_typed_char_or_delete_takes_the_place_of_the_default_question`,
`the_ask_about_the_selection_shows_its_question_selected`,
`a_chip_over_the_default_question_takes_its_place` (CLAUDE-86),
`the_label_names_the_task_the_place_and_the_selection`, `ctrl_t_suggests_only_templates`,
`no_free_session_puts_new_and_the_task_into_the_input`,
`a_label_that_ends_in_a_backslash_keeps_its_chip`, `a_chip_that_goes_first_cleans_its_label` and
the scenario `say_chip` (CLAUDE-87),
`a_file_chip_says_its_folder_tail_and_name_head` (CLAUDE-21), `files_match_by_start_part_and_typo`
(CLAUDE-22), `templates_are_named_ones_and_those_of_templates_folders`,
`ctrl_t_suggests_only_templates` (CLAUDE-25), `at_adds_a_file_chip_that_moves_and_goes_as_one`
(CLAUDE-22, CLAUDE-23).

Retired in revision 3: CLAUDE-68 (text chips sent alone go with no text of zendo), because CLAUDE-71
covers it (issue #78). Retired identifiers are never reused.
