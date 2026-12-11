---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "zendo.md"
prev: "notes.md"
next: "notes-syntaxes.md"
level: "the forms of a markdown table that zendo renders: the pipe table and the three tables of pandoc, and how write mode shows them"
note: "From the request of the user on 2026-12-10 in chat: the markdown renderer supports the table format of pandoc, as issue #114 asks (pandoc tables with multiline cells, so that a table fits a narrow page); a subtask of code navigation, since comments with markdown and the hover render tables too. Revision 1 was approved by the user on 2026-12-10 in chat. Revision 2 adds NOTE-45, the bound of 256 lines on a multiline or headless table; on 2026-12-11 the user approved it in chat, and decided to renumber NOTE-37 to NOTE-42 as NOTE-46 to NOTE-51, because main names NOTE-37 to NOTE-43 as the first proposal of SYNTAX-1 to SYNTAX-8. Implemented in zendo 0.163.0."
---

# Tables

Parent: [zendo](zendo.md). Before: [Notes](notes.md), which says how a table looks (NOTE-2,
NOTE-34). Next: [Syntaxes](notes-syntaxes.md).

zendo renders a table wherever it renders markdown: a note, the transcript, a
[comment with markdown](files/files-code-comments.md) in code and the
[hover](panes/code-hover.md). Each form below looks the same on the screen: solid borders, a width
that fits the pane, striped body rows, and the cells wrapped (NOTE-46).

## The forms

zendo reads the four forms of pandoc (NOTE-47):

- **Pipe table**, as now, and also without the outer pipes, as pandoc allows:

  ```
  Name  | Size
  :---- | ---:
  a.md  |   12
  ```

- **Simple table**: a row of dashes under the head, one group of dashes for each column, with no
  pipes. The table ends at a blank line. A table with no head starts and ends with a row of dashes.

  ```
    Right Left   Center
  ------- ------ -------
       12 12       12
  ```

- **Multiline table**: as a simple table, but a row of dashes opens and closes it, and a row can
  span lines of the source; a blank line ends a row. The lines of a cell join into one paragraph.

- **Grid table**: borders of `+`, `-` and `|`, a head that ends with a line of `=`. A cell can hold
  more than one line and blocks: paragraphs, lists and code. A cell can span columns or rows, as in
  pandoc 3.

  ```
  +--------+-------------------+
  | Key    | What it does      |
  +========+===================+
  | `g d`  | - the definition  |
  |        | - also `F12`      |
  +--------+-------------------+
  ```

**Alignment.** A colon in the separator line of a pipe table or a grid table, or the place of the
head over its dashes in a simple or multiline table, aligns the column left, right or center, as
pandoc does (NOTE-48).

**Caption.** A line `Table: text`, or `: text`, right before or after a table is its caption. It
shows under the table in the dim color (NOTE-49).

**Not a table.** A row of dashes with one group only, as the line under a heading or a rule, stays
what it is. A simple table needs at least two columns (NOTE-50). A multiline or headless table
whose closing row is more than 256 lines below its top is no table (NOTE-45).

## In write mode

Write mode shows only the row of the table with the cursor as source (NOTE-30). In a grid or a
multiline table, a row of the table is all its lines of the source, so all of them show as source
together, and the rest of the table keeps its borders (NOTE-51). The lines of each form keep their
length: write mode does not break them (NOTE-29).

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| NOTE-46 | Ubiquitous | The system shall render each form of table in every place where it renders markdown, with solid borders, a width that fits the pane, striped body rows and wrapped cells. | User, 2026-12-10; NOTE-2 |
| NOTE-47 | Ubiquitous | The system shall read the pipe table, also without outer pipes, the simple table, the multiline table and the grid table of pandoc, with the cells of a grid table that hold blocks or span columns or rows. | User, 2026-12-10 |

### Acceptance tests

**`each_pandoc_table_renders_with_borders`** (unit test; verifies NOTE-46, NOTE-47)

- Given a note with a pipe table without outer pipes, a simple table, a multiline table and a grid
  table with a list in a cell and a cell that spans two columns, each with three columns.
- When zendo renders the note 80 columns wide.
- Then each table shows with solid borders, three columns and striped body rows; the list shows
  in its cell, and the spanned cell takes the width of two columns.

**`a_table_renders_in_the_transcript_and_in_a_comment`** (mock agent; verifies NOTE-46)

- Given an answer of the agent with a grid table, and `src/a.rs` with a `///` comment with a
  simple table.
- When the transcript shows the answer, and the user opens `src/a.rs` in read mode.
- Then both tables show with solid borders.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| NOTE-48 | Ubiquitous | The system shall align each column as pandoc does: by the colons of the separator line, or by the place of the head over its dashes. | User, 2026-12-10 |
| NOTE-49 | Ubiquitous | The system shall show a line `Table: text` or `: text` right before or after a table as its caption under the table, in the dim color. | User, 2026-12-10 |
| NOTE-50 | Ubiquitous | The system shall not read a row of dashes with only one group as a table. | Design |
| NOTE-51 | State      | While write mode is on and the cursor is in a row of a grid or a multiline table, the system shall show every line of the source of that row as source, and the rest of the table with its borders. | Design; NOTE-30 |
| NOTE-45 | Unwanted   | If a multiline or headless table has no closing row within 256 lines of its top, then the system shall not read it as a table. | Design |
