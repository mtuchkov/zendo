---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "panes.md"
prev: "selection.md"
next: "transcript-selection.md"
level: "text that the word wrap broke over rows: what a copy of it gives, and how a link in it opens"
note: "Draft from the request of the user on 2026-12-27 (pull request #126): a copy gives the text as the source holds it, with no line break that only the word wrap made, in read mode and in the transcript; the word wrap tells where it broke a row, and no other rule finds it; a path or a link that the wrap broke stays whole when the user copies or opens it. PANES-70 and PANES-71 wait for the review of the user. The decision is in ADR 0052."
---

# Text that the word wrap broke

Parent: [Panes and layouts](panes.md). The decision is
[ADR 0052](../../architecture/decisions/0052-the-word-wrap-tells-how-a-row-goes-on.md).

## Copy and links

The note pane in read mode and the chat transcript wrap long lines at the width of the pane. The
wrap breaks a line at a space, or cuts a word that is wider than a row, such as a long path or a
web address. The screen shows each part on a row of its own, but the text has no line break there.

**Copy.** A copy gives no line break that only the wrap made. Rows that the wrap broke join again: with
the space where the wrap broke at a space, and with nothing where it cut a word. The indent that
the wrap put before a row that goes on, such as the hang of a list item or the bar of a quote, is
no text. The line breaks of the text stay: between paragraphs, between list items, between the
lines of a code block, and at a hard break. The same holds for a selection with the keys or the
mouse, for the paragraph under the cursor, and for the text that goes to the chat. A drag of the
mouse in read mode copies no annotation, as the keys do. A selection in a table copies its cells
([Text selection](selection.md), PANES-40), a selection in a rendered comment copies its source
with its marks (FILES-123), and write mode copies the source as it is. The head of a note above its
text, the title and the recap, copies row by row, and so does a drag in a large document, whose
view keeps no rows ([Large documents](../internals/document/large-documents.md)) (Design). What the view draws in place of a mark of
markdown stays as it shows: the `•` of a list item, the `│` of a quote, the indent of a code block,
and a tab of a code file as its spaces. The query that a selection gives the find panel keeps its
own rule ([Find a selection](../find-selection.md), FIND-19).

**Links.** A path or a web address that the wrap broke over rows is one link. The user opens it
from any of its rows, also when it takes three rows or more ([Links](links.md)).

**One rule.** The word wrap tells for each row whether it goes on from the row above it, and how.
The copy and the search of a link read that, and use no second guess of where a line ends (Design).

## Architecturally significant requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| PANES-70 | Event   | When the user copies text of the transcript, or of the note pane in read mode below the head of the note and outside a large document, or adds it to the chat, the system shall join each row that the word wrap broke to the row before it with the space of the break, or with no char where the wrap cut a word, and shall keep each line break of the text. | User, 2026-12-27; Design (the head of the note, a large document) |
| PANES-71 | Event   | When the user opens a link in the note pane in read mode or in the transcript whose text the word wrap broke over rows, the system shall open the whole target from each of its rows. | User, 2026-12-27 |

### Acceptance tests

**`a_copy_in_read_mode_joins_the_rows_that_the_wrap_broke`** (mock agent; verifies PANES-70)

- Given a note in read mode with a paragraph over several rows, a list item over two rows and a
  path over three rows.
- When the user copies the paragraph under the cursor.
- Then the clipboard holds the paragraph as one line, each list item as one line, and the whole
  path.

**`a_copy_in_the_transcript_joins_the_rows_that_the_wrap_broke`** (mock agent; verifies PANES-70)

- Given a message of the agent with a paragraph and a list, and an error with a long path, each
  over several rows of the transcript.
- When the user copies the message under the cursor.
- Then the clipboard holds each paragraph, each list item and the error on one line, with the whole
  path.

**`a_path_over_three_rows_opens_from_each_row_in_the_transcript`** (mock agent; verifies PANES-71)

- Given a message of the agent and an error, each with a path of a file over three rows.
- When the user presses `enter` on each row of the path.
- Then the file of the path opens in a tab.

Tests that verify the requirements also, in the same file: `a_drag_in_read_mode_joins_the_rows_that_the_wrap_broke`
(PANES-70), `a_path_over_three_rows_opens_from_each_row_in_read_mode` (PANES-71), and
`a_drag_copies_no_annotation` in `reader_tests.rs` (PANES-70, DOC-19).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Shall the head of a note (its title and its recap) copy with its wrapped rows joined too? The default: it copies row by row. | PANES-70 | User |
| Shall a drag in a large document join its wrapped rows too? The default: it copies the cells of the screen row by row, as before. | PANES-70 | User |
| Shall a copy give the marks of markdown (`-`, `>`, the fence of a code block) in place of what the view draws (`•`, `│`, the indent of a code block)? The default: it copies what the view draws. | PANES-70 | User |
| Two spaces or more at a break of the wrap copy as one space. Is that enough? The default: yes. | PANES-70 | User |
| Shall the query that a selection gives the find panel join a word that the wrap cut with nothing, as a copy does? The default: it keeps FIND-19, a space. | FIND-19 | User |
