---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "text-input.md"
prev: "text-formatting.md"
next: "date-selector.md"
level: "what the two line ends of write mode write in each block of markdown"
note: "Draft for issue #86 (2026-12-27), from the study of the line ends that the user accepted (relayed: Enter in prose writes an empty line; a second key writes one line end; an empty line that enter made and the user left untouched goes away). Waits for the review of the user."
---

# Paragraphs and line ends

Read mode, write mode and GitHub join a single line end into the paragraph, the item or the quote
above it ([Notes](../../notes.md), NOTE-1), and zendo's own wrap writes the same line end ([Write
mode](../../write.md), NOTE-29). So in write mode and in the float, `enter` (`write.newline`) parts
the blocks: in prose it writes an empty line, so the text before the cursor and the text after it
stay apart in read mode, in the file and on GitHub. The second key, `write.line_end` (`ctrl-j`,
`shift-enter`), writes one line end that read mode joins: the line end of the wrap. The chat input
keeps its keys ([Formatting](text-formatting.md)).

**What `enter` writes.** "One empty line": never a second empty line between the cursor line and
text.

| Block | Start | Middle | End | On an empty line |
| - | - | - | - | - |
| Paragraph | a new empty line above, one empty line to the paragraph | two paragraphs, an empty line between, the cursor at the tail | an empty line, the cursor on a new line | one empty line to the text above and below |
| Heading | a new empty line above | the tail under the heading as a paragraph | an empty line, a new paragraph | as paragraph |
| Quote line | a new quote paragraph above | `> head`, `>`, `> tail` | `>`, then `> ` | the quote ends ([Formatting](text-formatting.md)) |
| Item | an empty item above | the tail is the next item | the next item ([Formatting](text-formatting.md)) | the list ends |
| Later paragraph of an item | as paragraph, with the indent | split inside the item | the next item, after an empty line | as paragraph |
| Code, front matter, HTML | one line end | one line end | one line end; at an open fence the closing fence | one line end |
| Table row | one line end | one line end | last row: an empty line, the cursor under the table | as paragraph |

`write.line_end` goes on with the paragraph with its indent, with an item with the indent of its
text, and with a quote with `> `. In code, the front matter, a table or a heading, and at the start
of the text of a line, it writes what `enter` writes. A legacy terminal sends `shift-enter` as
`enter` (a paragraph) and `ctrl-shift-j` as `ctrl-j` (`shift-down` still selects); `ctrl-j` arrives
in every terminal, so the status bar names it. Old notes keep their single line ends, as GitHub
shows them. In write mode of a large document
([Large documents](../../internals/document/large-documents.md), DOC-32), both keys write one
line end.

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TEXT-19 | Event      | When the user runs the action `write.newline` in a paragraph, the system shall end the paragraph at the cursor with an empty line, and start a new paragraph with the rest of the paragraph, or with an empty line at its end, and put the cursor at its start. | User, 2026-12-27 (relayed) |
| TEXT-21 | Event      | When the user runs the action `write.newline` on an empty line, the system shall leave one empty line between the cursor line and each line of text above and below it, and shall add no other line. | User, 2026-12-27 (relayed) |
| TEXT-22 | Event      | When the user runs the action `write.line_end` in prose, the system shall start a new line that continues the paragraph, the item or the quote at the cursor: with the indent of the text of the item, or with the `>` of the quote. | User, 2026-12-27 (relayed) |

### Acceptance tests

**`write_mode_parts_paragraphs_and_the_line_end_goes_on`** (unit test; verifies TEXT-19,
TEXT-22, TEXT-27)

- Given write mode at the end of a paragraph of a note.
- When the user presses `enter` and types a word, presses `ctrl-j` and types a word, and presses
  `enter` and `up`.
- Then the file holds the paragraph, an empty line, and the two words on two lines of one
  paragraph, and no empty line after them stays.

**`an_empty_line_keeps_one_empty_line_on_each_side`** (unit test; verifies TEXT-21)

- Given an empty line between two paragraphs, at their end, or with empty lines around it.
- When the user runs `write.newline` on it.
- Then one empty line is between the cursor line and each paragraph, and a second run adds nothing.

The property `a_new_line_keeps_the_text_before_and_after_apart` checks the rules of this document,
TEXT-8, TEXT-9 and TEXT-12 over each kind of block and each place of the cursor: the text before
the cursor and the text after it show apart in read mode while the user types and the line wraps,
after a save, an undo and a redo, and in the file opened again.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TEXT-20 | Event      | When the user runs the action `write.newline` at the start of a paragraph or a heading, the system shall put the cursor on a new empty line above it, with one empty line between. | User, 2026-12-27 (relayed) |
| TEXT-23 | Event      | When the user runs the action `write.newline` in a heading, the system shall start a paragraph under it after one empty line, with the part of the heading after the cursor. | User, 2026-12-27 (relayed) |
| TEXT-24 | Event      | When the user runs the action `write.newline` at the end of the last row of a table, the system shall put the cursor on a new line under the table after one empty line. | User, 2026-12-27 (relayed) |
| TEXT-25 | Event      | When the user runs the action `write.newline` in a paragraph of an item after its first, the system shall start the next item after one empty line at the end of the paragraph, and split the paragraph inside the item at any other place. | User, 2026-12-27 (relayed) |
| TEXT-26 | State      | While the cursor is in a code block, in the front matter, in HTML or in a table row but the end of the last, the system shall start one new line for `write.newline` and `write.line_end`. | User, 2026-12-27 (relayed) |
| TEXT-27 | Event      | When the cursor leaves an empty line that `write.newline` made and the user left untouched, the system shall take away the empty lines that `write.newline` made, and keep the line of the cursor and one empty line between two lines of text that were not next to each other before. | User, 2026-12-27 (relayed) |

Tests that verify detailed requirements: the tests of
`crates/zendo-base/src/text/editor/paragraph_tests.rs` (TEXT-20, TEXT-23 to TEXT-27).
