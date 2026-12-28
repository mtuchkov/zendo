---
status: "draft"
approved: "2026-11-18"
revision: "2"
date: "2026-11-18"
parent: "text-input.md"
next: "paragraphs.md"
level: "how a rich editor formats markdown as the user types: marks, lists, quotes, tasks, code blocks"
note: "Written from the requests of the user on 2026-11-17 and 2026-11-18; approved by the user on 2026-11-18. The code implements the requirements; the acceptance tests in tests/editor/text_input.rs pass. On 2026-12-01 the text of TEXT-10 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-01 the text of TEXT-5, 7, 8, 9 and 12 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 1 was approved by the user on 2026-11-18 and its code passed the acceptance tests. Revision 2, a draft for issue #86 (2026-12-27): Enter on an empty item leaves an empty line between the list and the next line, so the next line starts a new block. The requirement text of TEXT-8, TEXT-9 and TEXT-12 changed (TEXT-9 gets the empty item), with the prose of Lists and the acceptance test `write_mode_closes_fences_and_counts_on`; the change waits for the review of the user. Later in revision 2 (2026-12-27), from the study of the line ends that the user accepted (relayed): in write mode and in the float, the next item of a list whose items an empty line parts comes after an empty line (TEXT-8, TEXT-9), a new line on a quote line starts a new paragraph of the quote (TEXT-12), and TEXT-28 is new (a numbered item shows its number); the line ends of prose are in paragraphs.md. Waits for the review of the user."
---

# Formatting

What a rich editor of [Text input](text-input.md) does to markdown as the user types.

**Formatting.** In a rich editor, `ctrl-b` and `ctrl-i` make the selection, or the word at the
cursor, bold or italic, and take the marks away when they are there. On a selection, the typed
char `*` makes it bold, `_` italic, `` ` `` code and `>` a quote; the same char again takes the mark
away. A backtick on a selection of more than one line puts a code block around the lines. Without a
selection, these chars are text.

**Lists.** Enter on a list item starts the next item with the same indent and marker: `-`, `*`, `+`,
a task `- [ ]`, or a number with `.` or `)`. A number counts on from the number of the item, also
from a number with more digits; the whitespace after the marker stays as the user typed it. Enter
on an empty item ends the list with an empty line under it. Write mode parts quote paragraphs and
loose lists with empty lines ([Paragraphs and line ends](paragraphs.md)). A numbered item shows its
number.

**Tasks.** Read mode and write mode show a task as a box: `☐` open, `☑` done. A click on the box
checks the task, or opens it again, in the file. Enter on a done task starts an open task.

**Code blocks.** Enter at the end of a fence that opens a code block puts the cursor on a new line
and puts the closing fence under it. In a code block, Enter keeps the indent and does not go on with
a list. In the chat, `enter` sends; in a code block, and at the end of its opening fence, `enter`
makes a new line, so the user does not send a half block. `alt-enter` and `ctrl-enter` send from
everywhere; `ctrl-j` and `shift-enter` make a new line.

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TEXT-5  | Event      | When the user runs the action `bold` or `italic` of `write` or `chat`, in write mode, in the float or in the chat input, the system shall mark the selection, or the word at the cursor, and take the mark away when it is there. | User, 2026-11-17 |
| TEXT-13 | Event      | When the user types `*`, `_`, `` ` `` or `>` on a selection in a rich editor, the system shall mark the selection bold, italic, code or quote, and take the mark away when it is there. | User, 2026-11-17 |
| TEXT-14 | Event      | When the user clicks the box of a task in read mode or in write mode, the system shall check the task, or open it again, in the text. | User, 2026-11-17 |
| TEXT-7  | Event      | When the user starts a new line at the end of a fence that opens a code block that no fence closes, the system shall put the cursor on a new line and a closing fence with the same indent under it. | User, 2026-11-17 |
| TEXT-8  | Event      | When the user starts a new line on a bullet item, the system shall start the next item with the same indent and bullet; on an empty item, the system shall end the list with an empty line under it; in write mode and in the float, in a list whose items an empty line parts, the next item shall come after an empty line. | User, 2026-11-17 |
| TEXT-9  | Event      | When the user starts a new line on an item that starts with a number of one or more digits, a period and whitespace, the system shall start the next item with the next number, the same indent and the same whitespace; on an empty item, the system shall end the list with an empty line under it; in write mode and in the float, in a list whose items an empty line parts, the next item shall come after an empty line. | User, 2026-11-17 |

### Acceptance tests

**`the_chat_input_marks_bold_italic_code_and_quote`** (unit test; verifies TEXT-5, TEXT-13)

- Given the chat input with `one two three`.
- When the user presses `ctrl-b` at the last word, types `` ` `` on a selected word, presses
  `ctrl-i` at the first word, and types `>` on the selected line.
- Then the input holds `> *one* two` and the code word.

**`a_click_on_a_task_box_checks_it`** (unit test; verifies TEXT-14)

- Given a note with the task `- [ ] milk`, in read mode.
- When the user clicks the box `☐`, and then clicks it again.
- Then the file holds `- [x] milk`, and then `- [ ] milk` again.

**`write_mode_closes_fences_and_counts_on`** (unit test; verifies TEXT-7, TEXT-8, TEXT-9)

- Given write mode at an empty line.
- When the user types `7. seven`, Enter, `eight`, Enter twice, ```` ```sh ````, Enter and `ls`.
- Then the note ends with `7. seven`, `8. eight`, an empty line, ```` ```sh ````, `ls` and
  ```` ``` ````.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TEXT-6  | Event      | When the user types `` ` `` on a selection of more than one line, the system shall put fences around its lines; when the lines start and end with fences, the system shall take them away. | User, 2026-11-17 |
| TEXT-10 | State      | While the cursor of the chat input is in a code block, or at the end of the fence that opens one, the system shall make a new line when the user runs the action `chat.send`, and send when the user runs `chat.send_now`. | User, 2026-11-17 |
| TEXT-12 | Event      | When the user starts a new line on a quote line, the system shall go on with the quote: in the chat input with a line that starts with `>`, in write mode and in the float with a new paragraph of the quote, a line `>` and a line that starts with `> `; on an empty quote line, the system shall end the quote with an empty line under it. | User, 2026-11-17; changed by the user, 2026-12-27 (relayed) |
| TEXT-28 | Ubiquitous | The system shall show a numbered item in read mode and in write mode with its number, and a bullet item with `•`. | Design |

Tests that verify detailed requirements: the tests of `crates/zendo-base/src/text/editor/list_tests.rs` and
`paragraph_tests.rs` (TEXT-8, TEXT-9, TEXT-12, TEXT-13), `quote_paragraphs_stay_apart` (TEXT-12) and
`numbered_items_show_their_number` (TEXT-28) and `crates/zendo-base/src/text/editor/fence_tests.rs` (TEXT-5, TEXT-6, TEXT-7), and in
`tests/editor/text_input.rs`: `a_backtick_on_lines_makes_a_code_block` (TEXT-6),
`a_click_on_a_task_box_in_write_mode` (TEXT-14), `the_chat_goes_on_with_lists` and
`the_chat_closes_a_fence_and_enter_stays_in_the_block` (TEXT-8, TEXT-9, TEXT-10).
