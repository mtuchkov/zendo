---
status: "implemented"
approved: "2026-11-29"
revision: "2"
date: "2026-11-21"
parent: "document.md"
next: "annotations.md"
level: "the open of a document, the parse after an edit up to the visible part of the screen, the identity of a block, and the answer of a parse"
note: "From the parts about the open, the edit and the parse of the chapter The document of the zendo book, the target architecture (User, 2026-11-20)."
---

# The document: open, edit and parse

Sources: the chapter
[The document: text, geometry and decoration](../../../book/15-document.md) of the zendo book.

Parent: [The document](document.md).

## The open is always asynchronous

To open a document is IO. The read, and the parse and the wrap of the visible part, are one
[command](../commands.md). There is no limit of size and no second path in the code.

While the document loads, the model keeps the previous document, and the view shows the previous
screen. The name of the new file shimmers: an animation of the style only. To prevent a flicker,
the shimmer starts only after 100 ms.

## Only the visible part renders

The rows of a block are needed only on the screen and in the margin of a scroll. The open, an edit
and a scroll parse and wrap only that part; the rest renders when a scroll comes near it.

An edit parses the changed block again, until the structure is the same: usually one block.
When the user opens a code fence (in a code file: `/*`), the rest of the document changes;
the parse stops at the end of the visible part plus the margin, and the blocks after it are not
current.

**The identity of a block** is its text and the parse state at its start (in a code file: the state
of the highlight), not its place. A block that is not current keeps its rows and its state; the
cache keeps the blocks of earlier texts. When the user closes the fence, the parse meets a block
whose text and state are the ones that it keeps, and stops: the tail is current again, and no
block of it renders.

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| DOC-9 | Ubiquitous | The open of a document shall be one command that reads the document and parses and wraps only the visible part of the screen and the margin, for a document of each size. | User, 2026-11-20; revised 2026-12-02 |
| DOC-10 | Event | When an edit changes the structure, `update` shall parse and wrap synchronously from the edit at most to the end of the visible part of the screen plus the margin, and shall mark the blocks after that point as not current. | User, 2026-11-20; revised 2026-12-02 |
| DOC-25 | Event | When a scroll or a move of the cursor brings the bottom of the screen within half of the margin of a block that is not current or not rendered, `update` shall parse and wrap the next blocks synchronously, up to the end of the visible part plus the margin. | User, 2026-12-02 |
| DOC-26 | Ubiquitous | The cache of the rendered blocks shall keep the blocks of earlier texts within a limit of memory, so that a structure that comes back finds its blocks with no render. | User, 2026-12-02 |

Retired: DOC-11 (the answer of a parse of the tail applies only with the current ticket and
version), because the tail is not parsed by a command any more (User, 2026-12-02). Retired
identifiers are never reused.

### Acceptance tests

**`a_document_of_each_size_opens_through_one_command`** (integration test in `tests/document_text.rs`; verifies DOC-9)

- Given a model with an open note.
- When the user opens a file of 1 KB, and in a second run a file of 20 MB.
- Then `update` returns the same open command in both runs, and the model keeps the first note
  until the answer comes.

**`an_open_fence_parses_only_the_visible_part`** (integration test in `tests/document_text.rs`, the
part with the scroll not written yet; verifies DOC-10, DOC-25)

- Given a model with a note of 10,000 lines and a screen of 50 rows.
- When the user types an opening code fence in the fifth visible row.
- Then the rows of the screen are code, only the blocks of the screen and the margin render, and
  `update` returns no command.
- When the user then scrolls until the bottom of the screen is within half of the margin of the
  blocks that are not current.
- Then the next blocks render synchronously, and `update` returns no command.

**`a_closed_fence_keeps_the_rows_of_the_tail`** (integration test in `tests/document_text.rs`;
verifies DOC-17, DOC-18, DOC-26)

- Given the same model.
- When the user opens a code fence and then closes it.
- Then no block of the tail renders again, and the tail has the rows that it had before.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| DOC-12 | State | While a document loads, the model shall keep the previous document, and the view shall show the previous screen. | User, 2026-11-20 |
| DOC-13 | State | While a document loads for more than 100 ms, the name of the new file shall shimmer, as an animation of the style only. | User, 2026-11-20 |
| DOC-14 | Event | When the width changes while a document loads, `update` shall ask for a new wrap, and the cursor shall move on the rows that the user sees until it comes. | User, 2026-11-20 |
| DOC-15 | Ubiquitous | The parse after an edit shall stop at the first block that is the same as before the edit. | User, 2026-11-20 |
| DOC-16 | Ubiquitous | A block shall be the same as an old block only if its text and the parse state at its start are the same. | User, 2026-11-20 |
| DOC-17 | State | While a block is not current, the model shall keep its rows and the state of the parse at its start as they were, and shall not render it until the screen or the margin needs it. | User, 2026-11-20; revised 2026-12-02 |
| DOC-18 | Event | When a parse after an edit reaches a block whose text and state at its start are the same as the ones that the block keeps, the parse shall stop, and the blocks after it shall be current again with their rows, with no render. | User, 2026-11-20; revised 2026-12-02 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| How large is the margin after the visible part? It must be enough for a scroll, and can be larger while the UI loop is not busy (User, 2026-11-21). | DOC-10 | A test of the implementation |
| How large is the limit of memory of the cache of the blocks? | DOC-26 | A test of the implementation |
