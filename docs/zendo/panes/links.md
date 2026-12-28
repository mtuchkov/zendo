---
status: "implemented"
approved: "2026-12-03"
revision: "2"
date: "2026-12-14"
parent: "panes.md"
prev: "tab-colors.md"
next: "jumps.md"
level: "links in the note pane and in the transcript: what counts as a link, how the user opens it, where it opens"
note: "From the request of the user on 2026-12-03 in chat: a ctrl-click on a link opens the document or the note in a tab, at its line when the link has one; a plain click keeps placing the cursor; enter opens the link under the cursor in read mode, ctrl-enter in write mode; external URLs open in the program of the system (approved by the user); the most common forms of line references count, a path only when its file is found. Approved by the user on 2026-12-03. Implemented in zendo 0.138.3. Revision 2: LINK-5 was reworded by the decision of the user on 2026-12-13 (issue #266): a note link counts in markdown, in the transcript and in each comment of a code file, and in no other text of code; the text of LINK-5 was approved by the user on 2026-12-13."
---

# Links

Parent: [Panes and layouts](panes.md). Before: [Tab colors](tab-colors.md). Next: [Jumps](jumps.md). The decision is
[ADR 0031](../../architecture/decisions/0031-tabs-of-a-session-and-links-found-on-demand.md). A link
that the word wrap broke over rows: [Text that the word wrap broke](wrapped-text.md).

**What is a link.** zendo finds a link in the text of the line under the pointer or the cursor,
when the user opens it:

- a markdown link `[text](target)`, or `<target>` with a `/`, a `.` or a `:`;
- a note link `[[name]]` in markdown, in the transcript, and in a comment of a code file as its
  highlight shows it ([Notes list](../notes-list.md), NOTE-11);
- a web address that starts with `http://` or `https://`;
- a path, absolute, from `~/`, or relative, with or without a line reference.

A path is a link only when its file exists (LINK-7). When the text around a
path could be a part of its name, zendo takes the longest form whose file exists.

**Line references.** A path or a markdown target can name a line in the most common forms (LINK-6).

**Open.** A ctrl-click on a link opens it: a click with ctrl and no drag. A plain click places
the cursor, and a drag with ctrl selects, as before ([Panes and layouts](panes.md), PANES-46). In read mode and in the transcript, `enter` opens the link
under the cursor; in write mode, `ctrl-enter` does. Where no link is under the cursor, `enter` does
what it did before, and `ctrl-enter` does nothing.

**Where it opens.** A document, a note or a file opens in a [tab](tabs.md) of the note pane, in read
mode, with the cursor on the line of the link, or on the first line. A line past the end of the file
opens at the last line, and zendo says so once. A web address
opens in the program that the system has for it: `xdg-open` on Linux, `open` on macOS.

**Not found.** A note link to no note or a markdown link to no file opens nothing (LINK-11). The
float of a new note opens no link (LINK-13).

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| LINK-1 | Event   | When the user ctrl-clicks a link in the note pane in read mode or in the transcript, the system shall open the target of the link. | User, 2026-12-03 |
| LINK-2 | Event   | When the system opens a link to a document, a note or a file, the system shall show it in a tab of the note pane (TABS-1, TABS-2) with the cursor on the line of the link. | User, 2026-12-03 |
| LINK-3 | Ubiquitous | The system shall treat a path in the text as a link only when its file exists. | User, 2026-12-03 |
| LINK-4 | Event   | When the user opens a link to a web address, the system shall give the address to the program of the system that opens it: `xdg-open` on Linux, `open` on macOS. | User, 2026-12-03 |

### Acceptance tests

The tests are in `tests/ui_panes/links.rs`, and the unit tests in
`crates/zendo-runtime/src/runtime/docs/link_resolve_tests.rs`.

**`a_ctrl_click_opens_the_file_at_its_line`** (mock agent; verifies LINK-1, LINK-2)

- Given a repository with `src/a.rs` of 50 lines and a note that has the text `src/a.rs:30`.
- When the user ctrl-clicks the text in read mode, then ctrl-clicks the same text in the transcript.
- Then a tab of `src/a.rs` is active, its cursor is on line 30, and there is one tab of it.

**`a_plain_click_places_the_cursor`** (mock agent; verifies LINK-1)

- Given the same note.
- When the user clicks the text without ctrl.
- Then the note stays in its tab, and the cursor is under the pointer.

**`a_path_counts_only_when_its_file_exists`** (unit test; verifies LINK-3)

- Given a checkout with `src/a.rs` and without `src/b.rs`.
- When zendo looks for a link in `see src/a.rs:3 and src/b.rs:4`.
- Then it finds `src/a.rs` at line 3 and no link at `src/b.rs`.

**`a_web_address_goes_to_the_program_of_the_system`** (mock agent; verifies LINK-4)

- Given a note with the text `see https://example.com/x.`.
- When the user ctrl-clicks the address.
- Then zendo gives `https://example.com/x` to the program of the system, and the note stays.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| LINK-5  | Ubiquitous | The system shall find markdown links, note links, web addresses that start with `http://` or `https://`, and paths, absolute, from `~/` or relative; in a code file, the system shall find note links only in its comments. | User, 2026-12-03; User, 2026-12-13 |
| LINK-6  | Ubiquitous | The system shall read a line reference in the forms `path:12`, `path:12:5`, `path:12-20`, `path#L12`, `path#L12-L20`, `path#L12C5`, `path(12)`, `path(12,5)` and `"path", line 12`, where 12 is the line, 5 the column and 20 the last line. | User, 2026-12-03 |
| LINK-7  | Ubiquitous | The system shall look for a relative path in the folder of the document, then in the checkout of the active session; for the transcript, in the checkout of the session. | Design |
| LINK-8  | Event      | When the user presses `enter` in read mode or in the transcript, or `ctrl-enter` in write mode, on a link, the system shall open the link. | User, 2026-12-03 |
| LINK-9  | Event      | When the user clicks a link without ctrl, the system shall place the cursor under the pointer and open nothing (PANES-46). | User, 2026-12-03 |
| LINK-10 | Unwanted   | If the line of a link is past the end of its file, then the system shall open the file at its last line and say once that the file has no such line. | Design |
| LINK-11 | Unwanted   | If a note link names no note or a markdown link names no file, then the system shall open nothing and say which target it did not find. | Design |
| LINK-12 | Unwanted   | If the program that opens a web address fails or is missing, then the system shall say so in the flash line. | Design |
| LINK-13 | State      | While the float of a new note is open, the system shall open no link on `ctrl-enter` and say that links open from the note pane. | Design |

Tests that verify detailed requirements are in `tests/ui_panes/links.rs`, `tests/ui_panes/jumps.rs`, `tests/ui_panes/tab_waits.rs`,
`crates/zendo-base/src/text/link_ref_tests.rs` and `crates/zendo-runtime/src/runtime/docs/link_resolve_tests.rs`; each test names its
requirements.
