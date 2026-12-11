---
status: "implemented"
approved: "2026-12-11"
revision: "3"
date: "2026-12-11"
parent: "files.md"
prev: "files-code.md"
next: "files-worktree.md"
level: "comments with markdown in a code file: how read mode renders them, and what stays as in the source"
note: "From the requests of the user on 2026-12-10 in chat: render the comments with markdown in code, only in a language whose language server is on, so that the server says where the comments are. The IDs started at FILES-111, because the watches of the tree on main took FILES-101 to FILES-110 (renumbered on 2026-12-11 from FILES-101 to FILES-106). Revision 1 was approved by the user on 2026-12-10 in chat. Revision 2 (2026-12-11) adds FILES-125: on 2026-12-11 the user decided in chat that a comment renders as the renderer of notes renders markdown, with the lines of a paragraph joined, as rustdoc and the editors do. The user approved revision 2 on 2026-12-11 in chat. Renumbered on 2026-12-11 from FILES-111..116 and FILES-118 to FILES-119..125, because main took FILES-111..116 for the submodules of the worktree view. Revision 3: on 2026-12-11 the user approved in chat that a joined paragraph shows the number of its first line only (FILES-121). Implemented in zendo 0.163.0."
---

# File tree: comments with markdown

Parent: [File tree](files.md). Before: [Code files](files-code.md). The hover renders the
documentation of a name in the same way ([Hover in code](../panes/code-hover.md), NAV-17).

Some languages write their documentation in markdown inside comments: in Rust, `///` and `/** */`
document the item below them, and `//!` and `/*! */` the module or the crate. In a code file whose
[language server](../language-servers.md) is on, read mode renders such a comment as a note in read
mode, inside the code (FILES-119):

```rust
/// The store of the notes.
///
/// Each note is a **file**; see [`Note`] and `docs/notes.md`.
///
/// ```
/// let s = Store::open("~/notes")?;
/// ```
pub struct Store {
```

shows as a block at the indent of the comment, with no `///`, with *The store of the notes.* as a
paragraph, **file** in bold, the code example in the colors of the language of the file (the core holds them,
[ADR 0039](../../architecture/decisions/0039-the-core-holds-the-highlight-of-code-in-comments-and-in-the-hover.md)), and a
thin bar in the dim color at its left, so that the block reads as a comment. The code around the
block does not change.

**Lines.** As in a note and in rustdoc, the lines of a paragraph join and wrap at the width of
the pane; a block of code keeps its lines, so a drawing in ASCII belongs in a fence (FILES-125).

**What counts.** The language server says where the comments of documentation are; zendo does
not guess them from the text. An ordinary `//` comment stays as it is: it often holds text that markdown
would break, as `a * b * c`. Where the server is off or missing, every comment stays as it is
(FILES-120).

**While the server reads the code.** Until the server gives the places of the comments, they show
as in the source. Then the blocks render, and the text of the top row stays at the top (FILES-124).

**Line numbers.** Each row of the block that starts a line of the source or a joined paragraph
shows the number of that line, or of the first line of the paragraph, so a
line reference as `src/store.rs:3` still lands on the right row (FILES-121).

**Links.** A markdown link or a path in the block opens as any [link](../panes/links.md). A link
to a name, as [`Note`], opens the definition of the name through the language server, where the
server of the language is on ([Code navigation](../panes/code-navigation.md)); where it is off, it
opens nothing (FILES-122).

**Write mode.** Write mode shows the comment as it is in the source, with its `///` (FILES-23). The
cursor that comes back to read mode stands on the same line of the source.

**Copy.** A selection in the block copies the text of the source, with its comment marks, so a
paste into code stays valid (FILES-123).

## Architecturally significant requirements

| ID        | Pattern | Requirement | Source |
| --------- | ------- | ----------- | ------ |
| FILES-119 | State   | While a code file whose language server is on shows in read mode, the system shall render each comment that the server marks as documentation as a note in read mode, at the indent of the comment, with no comment marks and a bar in the dim color at its left, and shall show the rest of the code as before. | User, 2026-12-10 |

### Acceptance tests

**`a_doc_comment_renders_as_markdown_in_read_mode`** (mock agent; verifies FILES-119, FILES-121)

- Given `src/store.rs` with the comment of the example above over `pub struct Store`, a plain
  `// a * b * c` comment in the body, the choice of `rust` on, and a mock server that marks lines 1
  to 7 as documentation.
- When the user opens the file in read mode, then presses the action `read.write`.
- Then read mode shows no `///`, shows `file` in bold and the example code in the colors of Rust,
  shows `// a * b * c` as it is, and shows the line number 3 on the row that starts with `Each
  note`; write mode shows each `///` of the source.

**`with_the_server_off_comments_stay_as_they_are`** (mock agent; verifies FILES-120)

- Given the same file and the choice of `rust` off.
- When the user opens the file in read mode.
- Then each `///` line shows as it is in the source.

## Detailed requirements

| ID        | Pattern | Requirement | Source |
| --------- | ------- | ----------- | ------ |
| FILES-120 | Ubiquitous | The system shall take the places of the comments of documentation from the language server, and shall show every comment as it is in a file whose server is off, missing, or has not given the places yet. | User, 2026-12-10 |
| FILES-121 | Ubiquitous | The system shall show on each row of a rendered comment that starts a line of the source or a joined paragraph the number of that line, or of the first line of the paragraph. | Design; User, 2026-12-11 |
| FILES-122 | Event   | When the user opens a link to a name in a rendered comment, the system shall open the definition of the name through the language server where the server of the language is on, and open nothing where it is off. | Design; NAV-1 |
| FILES-123 | Event   | When the user copies a selection in a rendered comment, the system shall copy the text of the source with its comment marks. | Design |
| FILES-124 | Event   | When the server gives the places of the comments after the file shows, the system shall render the blocks and keep the text of the top row of the screen at the top. | Design; DOC-2 |
| FILES-125 | Ubiquitous | The system shall render the markdown of a comment of documentation as it renders the markdown of a note: the lines of a paragraph join and wrap at the width of the pane, and a fenced or indented block of code keeps its lines. | User, 2026-12-11 |
