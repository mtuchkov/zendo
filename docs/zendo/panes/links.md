---
status: "draft"
revision: "1"
date: "2026-12-03"
parent: "panes.md"
prev: "tabs.md"
next: "jumps.md"
level: "links in the note pane and in the transcript: what counts as a link, how the user opens it, where it opens"
note: "Draft from the request of the user on 2026-12-03 in chat: a ctrl-click on a link opens the document or the note in a tab, at its line when the link has one; a plain click keeps placing the cursor; enter opens the link under the cursor in read mode, ctrl-enter in write mode; external URLs open in the program of the system (approved by the user); the most common forms of line references count, a path only when its file is found. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document."
---

# Links

Parent: [Panes and layouts](panes.md). Before: [Tabs of the note pane](tabs.md). Next: [Jumps](jumps.md). The decision is
[ADR 0031](../../architecture/decisions/0031-tabs-of-a-session-and-links-found-on-demand.md).

**What is a link.** zendo finds a link in the text of the line under the pointer or the cursor,
when the user opens it:

- a markdown link `[text](target)`, or `<target>` with a `/`, a `.` or a `:`;
- a note link `[[name]]` in markdown and in the transcript ([Notes list](../notes-list.md), NOTE-11);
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

**Not found.** A note link to no note or a markdown link to no file opens nothing (LINK-11).

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| LINK-1 | Event   | When the user ctrl-clicks a link in the note pane in read mode or in the transcript, the system shall open the target of the link. | User, 2026-12-03 |
| LINK-2 | Event   | When the system opens a link to a document, a note or a file, the system shall show it in a tab of the note pane (TABS-1, TABS-2) with the cursor on the line of the link. | User, 2026-12-03 |
| LINK-3 | Ubiquitous | The system shall treat a path in the text as a link only when its file exists. | User, 2026-12-03 |
| LINK-4 | Event   | When the user opens a link to a web address, the system shall give the address to the program of the system that opens it: `xdg-open` on Linux, `open` on macOS. | User, 2026-12-03 |

### Acceptance tests

The tests are in `tests/links.rs`, and the unit tests in `src/app/link_open_tests.rs`.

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
| LINK-5  | Ubiquitous | The system shall find markdown links, note links, web addresses that start with `http://` or `https://`, and paths, absolute, from `~/` or relative. | User, 2026-12-03 |
| LINK-6  | Ubiquitous | The system shall read a line reference in the forms `path:12`, `path:12:5`, `path:12-20`, `path#L12`, `path#L12-L20`, `path#L12C5`, `path(12)`, `path(12,5)` and `"path", line 12`, where 12 is the line, 5 the column and 20 the last line. | User, 2026-12-03 |
| LINK-7  | Ubiquitous | The system shall look for a relative path in the folder of the document, then in the checkout of the active session; for the transcript, in the checkout of the session. | Design |
| LINK-8  | Event      | When the user presses `enter` in read mode or in the transcript, or `ctrl-enter` in write mode, on a link, the system shall open the link. | User, 2026-12-03 |
| LINK-9  | Event      | When the user clicks a link without ctrl, the system shall place the cursor under the pointer and open nothing (PANES-46). | User, 2026-12-03 |
| LINK-10 | Unwanted   | If the line of a link is past the end of its file, then the system shall open the file at its last line and say once that the file has no such line. | Design |
| LINK-11 | Unwanted   | If a note link names no note or a markdown link names no file, then the system shall open nothing and say which target it did not find. | Design |
| LINK-12 | Unwanted   | If the program that opens a web address fails or is missing, then the system shall say so in the flash line. | Design |

Tests that verify detailed requirements: `each_common_line_reference_is_read` and
`a_python_trace_names_the_file_and_the_line` (LINK-6), `a_markdown_link_gives_its_target_on_the_text_and_on_the_target`
(LINK-5), `a_relative_path_is_looked_for_in_each_base_in_order` (LINK-7),
`a_note_link_counts_only_in_markdown` and `an_angle_word_is_no_link` (LINK-5),
`enter_opens_the_link_under_the_cursor` and `enter_in_the_transcript_opens_the_link` (LINK-8),
`a_plain_click_places_the_cursor` and `a_ctrl_click_off_the_text_opens_nothing` (LINK-9),
`a_line_past_the_end_opens_at_the_last_line` (LINK-10), `a_note_link_opens_its_note_or_says_it_is_not_found`
(LINK-11), `a_failed_program_is_said` (LINK-12).
