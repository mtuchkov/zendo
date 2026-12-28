---
status: "draft"
date: "2026-12-27"
note: "From the request of the user on 2026-12-27 (pull request #126): a copy of wrapped text gives the text as the source holds it, and the word wrap, not a second rule, tells where a line goes on. It replaces the join of a row with its neighbour rows of ADR 0031 for a link in the transcript. Waits for the review of the user."
sources:
  - "The user, 2026-12-27: \"I would like to reuse that word wrap algorithm to combine the lines of the same paragraph so that user would get a meaningful text copied without artificial line breaks.\""
  - "The user, 2026-12-27: \"if Link is torn apart, it should be still a valid link. Or if path to the file is torn apart, it still should be a full path to the file, like as if it would not be word wrapped.\""
  - "../../zendo/panes/wrapped-text.md (PANES-70, PANES-71)"
  - "0031-tabs-of-a-session-and-links-found-on-demand.md"
---

# The word wrap tells how a row goes on

## Context

The note pane in read mode and the chat transcript keep their rows as text with no theme (MODEL-7).
A copy joined the rows of a selection with a line break, so a paragraph came out in the lines of
the screen, and a long path or web address that the wrap cut came out in pieces. A link in the
transcript was looked for in its row joined with one neighbour row (ADR 0031), so a path over three
rows did not open from its middle row.

Only the wrap knows where it broke a line: at a space, inside a word, or at a line break of the
text. A rule that looks at the rows afterwards has to guess, and the user asked for no guess.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A guess from the rows: join a row with the next one when the row is full or the next one starts with the indent of a hang. | Simple; no change of the render. | Wrong for a short line before a long word, a code line that fills a row, and a path that ends at the end of a row; a second rule beside the wrap, which the user asked not to have. |
| The source of each row: map each row back to its source line and copy the source. | Exact for read mode. | Most rows of the transcript have no source line, and the source holds the marks of markdown that the screen does not show. |
| A mark of the wrap on each row: the chars of the row above that hold text, the chars of its own indent, and whether the break was at a space. | The wrap is the one rule; the copy and the search of a link read it; exact for a space, a cut word and code. | A field on each row and a column of the geometry of read mode, which an update of the blocks keeps. |

## Decision

The proposal, which waits for the review of the user, is the third option: a mark of the wrap on each
row.

- `Row` holds an optional `Cont` (`crates/zendo-base/src/text/rejoin.rs`). The word wrap of
  markdown (`wrap_rows`, `wrap_marked`), the cut of a long line of code in a code block, and the
  wrap of a code file set it; a line break of the text, an annotation and the head set none.
- The geometry of read mode keeps the marks in a column beside the text, the code and the
  annotation columns, and puts it together from the blocks as it does them (DOC-7, BUDGET-1).
- `rejoin::joined` makes the text of a selection, and `rejoin::joined_at` the line of a row for
  the search of a link, with the place of the cursor in it.
- A drag of the mouse in read mode takes its text from the rows of the model, as the transcript
  does (PANES-50), and no longer from the cells of the last frame, where the read view keeps rows
  (not for a large document).

The word wrap shall mark each row that it continued, and the copy and the search of a link shall
join rows only by these marks.

## Consequences

- A copy and a link need no other rule; a new wrap that sets no mark copies line by line, as before.
- The marks are data of the model: the core does no more work at a copy than a join of the rows.
- A table keeps its own copy (PANES-40), a rendered comment its source (FILES-123).
- ADR 0031 keeps its decision; only its join of a row with its neighbour rows goes.

## Verification

The acceptance tests of `wrapped-text.md` in `tests/ui_panes/wrapped_text.rs`, the tests of
`crates/zendo-base/src/text/rejoin_tests.rs` and of the wrap in
`crates/zendo-base/src/text/markdown/wrap_tests.rs`, and the property test of the geometry of read
mode, which compares the marks of a change with the marks of the whole document.
