---
status: "draft"
approved: "2026-12-11"
revision: "2"
date: "2026-12-27"
parent: "zendo.md"
prev: "write.md"
next: "notes-list.md"
level: "say it here: the agent turns an idea into text at a place in the note"
note: "On 2026-12-11 the user asked in chat to drop the line that names the place a second time, and to send in a code file the code around the mark with a task for code in place of the task of a document (NOTE-44). On 2026-12-01 the text of NOTE-25 and 26 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-11 the user approved in chat the text of NOTE-44. The user approved this document on 2026-12-11 in chat. Revision 2, a draft for issue #78: NOTE-33, the default question shows in the chat input as selected text after the chip, in place of a question that goes when the chip is sent alone (CLAUDE-71). The user approved the text of NOTE-33 on 2026-12-27 (\"78 ok\", relayed in the words of the user). On 2026-12-27 the user decided, relayed in chat, that the chip of say here names the line and the column, and with a selection the first 15 chars of the selected text (CLAUDE-87); the new text of NOTE-25 and NOTE-26 waits for the review of the user."
---

# Say it here

`ctrl-shift-s` or `alt-s` means "here is what I want to say", in read mode and in
write mode: an arrow shows in the empty space left of the line, and the
chat input starts with a chip of the place, `write here :386:5`, with the line and the column. The
user writes the idea after the chip, and the agent gets the line and the column of the cursor, the
paragraph above and the paragraph below; it proposes connected text for that place. With a
selection, the chip is `rewrite this :386:5 IF a legal hold…`, with the first 15 chars of the
selection, and the agent writes the selection again, with the
paragraphs around it. After the chip, the input shows the default question as selected text: write
what fits there, or write the selection again clearer and shorter. `enter` sends it, and the idea
that the user types takes its place ([Text and file chips](chat-text-chips.md)). The arrow goes away when the answer ends, or with
`esc` in the chat or in the note.

The agent gets the place (the file and the line), the quoted paragraphs, and the task: connect the
idea with the text around it, keep the style and the level of detail of the document, and make
one edit that changes nothing else. zendo allows the edit at once, as
every edit (see [Claude](claude.md)). In a code file the agent gets the code around the mark and a
task to fit the idea into the code and follow the conventions of the file, in place of the task
of a document; the default question asks for code too (NOTE-33, NOTE-44). The note pane is in
[Notes](notes.md).

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| NOTE-25 | Event      | When the user runs the action `read.say` or `write.say`, the system shall show an arrow left of the line of the cursor, start the chat input with the chip `write here :<line>:<column>`, and send the line and the column of the cursor, the paragraph above and the paragraph below with the question. | User, 2026-11-12; User, 2026-12-27 |
| NOTE-26 | Event      | When the user runs the action `read.say` or `write.say` with a selection, the system shall start the chat input with the chip `rewrite this :<line>:<column> <the first 15 chars of the selection>`, and send the selection and the paragraphs around it. | User, 2026-11-12; User, 2026-12-27 |
| NOTE-33 | Event      | When the user starts say here, the system shall put the chip and, after it, the default question as selected text into the chat input: write what fits there, or write the selection again clearer and shorter (CLAUDE-86). | User, 2026-11-12; Issue #78 |
| NOTE-27 | Event      | When the answer ends, or the user presses `esc` in the chat or in the note, the system shall remove the arrow. | User, 2026-11-12 |
| NOTE-44 | Optional   | Where the note is a code file, the system shall send the code around the mark and a task to fit the idea into the code and follow the conventions of the file, in place of the task of a document. | User, 2026-12-11 |

Tests that verify detailed requirements: `paragraphs_around_a_line` (NOTE-25),
`the_context_quotes_the_text_around_the_mark` (NOTE-25, NOTE-26),
`the_context_names_no_second_place` (NOTE-25), `say_marks_the_place_until_the_answer_ends`
(NOTE-25, NOTE-27), `say_here_is_a_chip_with_the_line_and_a_selected_default_question` (NOTE-25,
NOTE-33), `in_code_the_context_asks_for_code` (NOTE-44), `the_line_of_the_idea_follows_the_context`
(NOTE-44), `the_default_question_fits_the_file` (NOTE-33, NOTE-44),
`the_label_names_the_task_the_place_and_the_selection` (NOTE-25, NOTE-26).
