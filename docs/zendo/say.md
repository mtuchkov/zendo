---
status: "draft"
revision: "1"
date: "2026-11-12"
parent: "zendo.md"
prev: "write.md"
next: "notes-list.md"
level: "say it here: the agent turns an idea into text at a place in the note"
note: "Draft: the user reviewed only the text of NOTE-44 (2026-12-11), not the whole document. On 2026-12-11 the user asked in chat to drop the line that names the place a second time, and to send in a code file the code around the mark with a task for code in place of the task of a document (NOTE-44). On 2026-12-01 the text of NOTE-25 and 26 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-11 the user approved in chat the text of NOTE-44."
---

# Say it here

`ctrl-shift-s` or `alt-s` means "here is what I want to say", in read mode and in
write mode: an arrow shows in the empty space left of the line, and the
chat input starts with a chip of the place, `write here :386`, with the number of the line. The
user writes the idea after the chip, and the agent gets the line and the column of the cursor, the
paragraph above and the paragraph below; it proposes connected text for that place. With a
selection, the chip is `rewrite this :386`, and the agent writes the selection again, with the
paragraphs around it. A chip sent alone asks the agent to write what fits there, or to write the
selection again clearer and shorter. The arrow goes away when the answer ends, or with
`esc` in the chat or in the note.

The agent gets the place (the file and the line), the quoted paragraphs, and the task: connect the
idea with the text around it, keep the style and the level of detail of the document, and make
one edit that changes nothing else. zendo allows the edit at once, as
every edit (see [Claude](claude.md)). In a code file the agent gets the code around the mark and a
task to fit the idea into the code and follow the conventions of the file, in place of the task
of a document; the question of a chip sent alone asks for code too (NOTE-33, NOTE-44). The note pane is in
[Notes](notes.md).

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| NOTE-25 | Event      | When the user runs the action `read.say` or `write.say`, the system shall show an arrow left of the line of the cursor, start the chat input with the chip `write here :<line>`, and send the line and the column of the cursor, the paragraph above and the paragraph below with the question. | User, 2026-11-12 |
| NOTE-26 | Event      | When the user runs the action `read.say` or `write.say` with a selection, the system shall start the chat input with the chip `rewrite this :<line>`, and send the selection and the paragraphs around it. | User, 2026-11-12 |
| NOTE-33 | Event      | When the user sends the chip of say here without more text, the system shall send a default question: write what fits there, or write the selection again clearer and shorter. | User, 2026-11-12 |
| NOTE-27 | Event      | When the answer ends, or the user presses `esc` in the chat or in the note, the system shall remove the arrow. | User, 2026-11-12 |
| NOTE-44 | Optional   | Where the note is a code file, the system shall send the code around the mark and a task to fit the idea into the code and follow the conventions of the file, in place of the task of a document. | User, 2026-12-11 |

Tests that verify detailed requirements: `paragraphs_around_a_line` (NOTE-25),
`the_context_quotes_the_text_around_the_mark` (NOTE-25, NOTE-26),
`the_context_names_no_second_place` (NOTE-25), `say_marks_the_place_until_the_answer_ends`
(NOTE-25, NOTE-27), `say_here_is_a_chip_with_the_line_and_sends_a_default_question` (NOTE-25,
NOTE-33), `in_code_the_context_asks_for_code` (NOTE-44), `the_line_of_the_idea_follows_the_context`
(NOTE-44), `the_question_of_a_chip_alone_fits_the_file` (NOTE-33, NOTE-44).
