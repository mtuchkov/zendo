---
status: "approved"
approved: "2026-12-11"
date: "2026-12-11"
note: "On 2026-12-11 the user approved in chat that the core may hold the highlight of the code inside the comments with markdown in code and inside the hover, as an exception to DOC-3, and then the same exception to VIEW-4 and ASYNC-4."
sources:
  - "../../zendo/internals/document/document.md (DOC-3)"
  - "../../zendo/internals/view.md (VIEW-4)"
  - "../../zendo/internals/async-io.md (ASYNC-4)"
  - "../../zendo/files/files-code-comments.md (FILES-111, FILES-113)"
  - "../../zendo/panes/code-hover.md (NAV-11, NAV-13, NAV-17, NAV-49)"
  - "ADR 0028 (a core that decides and a runtime that does), ADR 0037 (language servers as plug-ins)"
---

# 0039 The core holds the highlight of code in comments and in the hover

## Context

DOC-3 of [The document](../../zendo/internals/document/document.md) states:

> The decoration of a document shall be in the cache of the view, shall come asynchronously, and
> shall not change the geometry.

So the blocks of a document in the model hold no highlight of code: the view takes the colors of
the code from its cache (VIEW-4), and a command computes them (ASYNC-4).

Two features of code navigation show code inside markdown:

- **The comments with markdown in code** (FILES-111). Read mode renders a comment of documentation
  as a note, inside a code file. A code fence in the comment shows in the colors of its language. A
  line of the comment is a block of the code file (DOC-8), and the state of the parse at its start
  carries the fence that is open in the comment (DOC-16).
- **The hover** (NAV-11, NAV-17). The signature of a name shows in the colors of its language, and
  the documentation as a note in read mode, with its fences in colors.

The code already does both: the render that makes the rows of a comment and of a hover gives the
code of their fences its colors in the same pass, and the model holds these rows. The question is
whether this stays, or whether the colors move to the cache of the view.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. Keep DOC-3: the rows of a comment and of a hover hold no colors; the cache of the view highlights their fences | One rule for every block | The cache must find the fences inside comments, without their comment marks and at their indent, and inside a hover that lives for seconds; the code shows plain first and gets its colors a moment later |
| B. An exception to DOC-3: the core holds the highlight of the code inside comments and inside the hover, in the rows that the render makes | The rows of a comment and of a hover are complete in one pass; no second path in the cache; no plain code first | The model holds colors of code for these blocks; the highlight runs with the parse of the lines of a comment |

## Decision

Option B. The fences of a comment are short, and a parse after an edit stops at the first block
that did not change (DOC-15), so the highlight in the parse costs little. A hover is at most half
as high as the note pane (NAV-13).

The core shall hold the highlight of the code inside the comments with markdown of a code file and
inside the hover, in the rows of these blocks. The rows shall hold the kinds of the highlight, not
the colors of the theme: the view still applies the theme. Every other block keeps DOC-3: the
highlight of a code file and of the fences of a note stays in the cache of the view.

## Consequences

- DOC-3, VIEW-4 and ASYNC-4 have this one exception. A new block that shows code inside markdown
  needs a decision of its own.
- The highlight still does not change the geometry: it gives colors to chars that are already in
  their rows.
- Plain text of a hover gets no colors of a language (NAV-49).
- The core stays free of IO (ADR 0028): the highlight is a calculation on the text.

## Verification

- `src/text/markdown/doc_comment_tests.rs`: a fence in a comment takes the colors of the language
  of the file, and the fence carries from line to line (FILES-111).
- `src/core/app/code_hover_lay_tests.rs`: the signature of a hover has the colors of its language,
  and plain text has none (NAV-11, NAV-17, NAV-49).
