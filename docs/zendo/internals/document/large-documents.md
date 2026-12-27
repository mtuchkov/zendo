---
status: "draft"
approved: "2026-12-09"
revision: "2"
date: "2026-12-27"
parent: "document.md"
prev: "annotations.md"
level: "a document larger than the budget of its windows: what stays in memory, the reads off the loop, the edit and the save"
note: "The user approved the requirements DOC-27 to DOC-32 on 2026-12-09, with two decisions: the save of a large document reads the whole file under the lock (DOC-31), and a large document is editable (DOC-32). Decisions of the user of 2026-12-09 after the review: DOC-27 holds the head, the tail and the windows of the places viewed, in the ring of the document, together within 10 MB, not at most three windows; the base that the save of DOC-31 checks is the length and the block sums of the file; a large document shows no line numbers (DOC-34), a file of 10 MB or less is held whole and read again after a change from outside, and DOC-33, the bound on the scans that make the line numbers right, is not a requirement any more. The code implements DOC-27, DOC-28, DOC-30 and DOC-34 for the documents, and the save of DOC-31 without its wiring into write mode; the transcript (DOC-27), the read ahead of DOC-29, the wiring of DOC-31 and DOC-32 are not implemented yet. On 2026-12-09 the user approved DOC-35: an open note that grows past the budget shows as plain rows, whole and at its place (A6W-121). Revision 1 was approved on 2026-12-09. Revision 2, a draft for issue #72 (2026-12-27), not reviewed by the user: DOC-31 keeps the edited text in `name~~` when the file only grew since the last scan, and the scan that finds a change sends the save; the prose of the save states what the save does not change and what happens when `name~~` is not written."
---

# The document: large documents

Parent: [The document](document.md). The writes of user data are in
[File writes](../file-writes/file-writes.md).

## The windows

The text of a large document is not all in memory. In memory are the head, the start of the
file; the tail, its end; and the windows of the places viewed, the lines round each view, in the
ring of the document. Each window has a margin, and together they stay within 10 MB. The rest of
the text stays on the disk, also for the transcript.

Each document keeps its buffers in a ring of its own. A read for one document never pushes out
the buffers of another.

## Reads off the loop

A key never waits for the disk. When the view needs text that no window holds, the core asks for a
read as a [command](../commands.md), and the read runs off the loop. Until it ends, the view shows
a "loading" row in place of each line that it does not have; then it shows the text.

While the user scrolls, the core reads ahead of the view as many screens as the user has scrolled
so far, so that a long scroll does not wait for a read at each screen.

The scans find a change of a part that no window holds only later, so a large document shows no
line numbers. A file of 10 MB or less is held whole and read again after a change.

## Edits and the save

The user edits a large document as any other document. The save reads the whole file under its
lock. If the length and the block sums of the file are those of the last scan, the base of a large
document, the save applies the edits and writes the file with the rules of the
[writes of user data](../file-writes/file-writes.md). The memory holds the whole text only then.

An append from another program keeps the old bytes: the save puts the edits over them in
`name~~` (WRITE-19), and the file keeps the append. The scan that finds the change sends this
save. A `name~~` not written whole is not there; the edits stay.

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| DOC-27 | Ubiquitous | The system shall hold in memory, of the text of a document or of the transcript, only the head, the tail and the windows of the places viewed, in the ring of the document, each with a margin, together within 10 MB, and shall keep the rest of the text on the disk. | User, 2026-12-09 |
| DOC-28 | State | While the view needs text that is not in memory, the system shall read it off the loop, and the view shall show a "loading" row in its place until the read ends and then the text. | User, 2026-12-09 |
| DOC-31 | Event | When the system saves a document that is larger than its windows, or a scan finds a change of its unsaved file, the system shall read the whole file on the disk under its lock, and, if the length and each block sum of the file are those of the last scan, apply the edits and write the file with the rules of the writes of user data; else, if the file only grew, keep the edits over its old bytes in `name~~` (WRITE-19); else it shall write nothing and send the conflict message. | User, 2026-12-09; issue #72 |
| DOC-32 | Ubiquitous | The system shall let the user edit a document of each size in write mode. | User, 2026-12-09 |

### Acceptance tests

**`the_windows_hold_the_file`** (property test, `crates/zendo-base/src/text/windows/mod_tests.rs`; verifies DOC-27)

- Given a generated file and a budget, and windows over it.
- When the user scrolls to generated views.
- Then each line that the windows hold is the line of the file, the memory stays within the
  budget, and the head and the tail stay.

**`a_large_document_shows_loading_rows_then_its_text`** (unit test, `crates/zendo-core/src/core/app/read_large_tests.rs`; verifies DOC-27, DOC-28)

- Given a file larger than the budget of its windows.
- When the user opens it.
- Then the view shows "loading" rows until the scan and the read of the head end, and then the
  first lines, and the file is not read whole.

**`a_page_down_reads_the_place_and_shows_loading_then_text`** (unit test, `crates/zendo-core/src/core/app/read_large_tests.rs`; verifies DOC-28)

- Given an open large document.
- When the user presses page down far from the head and the tail.
- Then the key asks for a read of the place and does not wait for it; the view shows "loading"
  rows until the read ends, and then its lines.

**`a_large_document_saves_its_edits_from_the_file`** (unit test; verifies DOC-31)

- Given a file larger than the budget of its windows, open in write mode, with an edit.
- When the save runs.
- Then the file holds the whole text of the file with the edit, and the write took the lock and
  the backup of the writes of user data; a changed file is not written.

**`a_large_document_opens_in_write_mode`** (unit test; verifies DOC-32)

- Given a file larger than the budget of its windows, open in read mode.
- When the user turns on write mode and types a word.
- Then the editor shows the word in the document.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| DOC-29 | State | While the user scrolls a document, the system shall read ahead of the view as many screens as the user has scrolled so far. | User, 2026-12-09 |
| DOC-30 | Ubiquitous | Each document shall keep its buffers in a ring of its own, so that the buffers of one document never push out those of another. | User, 2026-12-09 |
| DOC-34 | Ubiquitous | The system shall show no line numbers for a document that is larger than the budget of its windows. | User, 2026-12-09 |
| DOC-35 | State | While an open note is larger than the budget of the windows of a document, the system shall show it as plain rows without markdown formatting, and shall keep it whole, at its place in the view, with its write mode and its unsaved edits. | User, 2026-12-09 |

Tests that verify detailed requirements: the tests of `crates/zendo-base/src/text/windows/ring_tests.rs` (DOC-30);
`a_large_document_shows_no_line_numbers` (DOC-34);
`an_open_note_past_the_budget_shows_plain_rows` (DOC-35).

Retired on 2026-12-09: DOC-33 (a bound on the scans that make the line numbers right).
