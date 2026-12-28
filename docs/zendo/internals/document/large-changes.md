---
status: "implemented"
approved: "2026-12-28"
revision: "1"
date: "2026-12-27"
parent: "document.md"
prev: "large-documents.md"
level: "a change from outside of a large document while its edits are not saved: the copy of its base, the merge, the question, and the failures of the copy"
note: "The user approved DOC-37 to DOC-44 and ADR 0053 on 2026-12-28 with the answer \"Yes\" (relayed); the code implements them, and their acceptance is incomplete. For issue #72, from the decision of the user of 2026-12-27 (option B and design (a), ADR 0053): while write mode is on in a large document, zendo keeps a copy of the file from the first edit over a base, in the folder of zendo, with no limit of size; one contract gives the base of each document, from memory for a small one and from the copy for a large one. DOC-43 and DOC-44 hold the first part of the fix, the append rule, which needs no copy. The approved save of DOC-31 does not change."
---

# The document: changes from outside of a large document

Parent: [The document](document.md). Previous: [Large documents](large-documents.md), which holds
the save (DOC-31). The decision is in
[ADR 0053](../../../architecture/decisions/0053-the-base-of-a-document-from-memory-or-a-copy.md); the
conflict and the question are in [Write conflicts](../file-writes/write-conflicts.md).

## The copy of the base

The edits of a large document are pieces over its base, the file as one scan saw it. A small
document keeps its base in memory; a large one may not (DOC-27), so it is on the disk: at the
first edit over a base, zendo copies the file into its own folder, off the loop. No key waits.
Each save that writes the file writes the same bytes into the copy. The copy goes when write mode
ends with all edits saved, or when the document closes. At its start, zendo removes the copies
that a crash left.

## A change from outside

The scan that first finds a change of the file while edits are not saved starts their save. The
save makes the text of zendo from the copy and the edits, and merges it with the file by lines
(WRITE-12). Where no change from outside meets an edited line, the file gets the merged text with
no question. Where they meet, the file keeps the version from outside, `name~~` gets
the text of zendo, and the user chooses a version (WRITE-19).

With no copy, while it is not complete or after it failed, only an append keeps the old bytes: the
save puts the edits over them in `name~~`. After any other change the edits
stay unsaved, a conflict (DOC-31).

## What does not change

No copy is in a folder of the user or of the repository. The copy never replaces the file, and it
is never a version that the user chooses. The file keeps the version from outside unless the merge
writes it. A copy or a `name~~` that is not written whole is not there: write mode and the edits
stay, and a warning names the file (FAIL-4).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| DOC-37 | Event | When the first edit over a base is made in a document that is larger than its windows, the system shall copy its file into the folder of zendo off the loop, and shall keep in the copy the bytes of the base of the edits until write mode ends with all edits saved or the document closes. | User, 2026-12-27; issue #72 |
| DOC-38 | Event | When the save of a document that is larger than its windows finds a change of its file and the copy holds the base of the edits, the system shall merge the edits into the file by lines where no change from outside meets them, and else shall keep the edited text in `name~~` and ask the user to choose a version. | User, 2026-12-27; WRITE-12; WRITE-19 |
| DOC-43 | Event | When the save of a document that is larger than its windows finds that its file only grew since the base of the edits and no copy holds that base, the system shall keep the edits over the old bytes in `name~~` and ask the user to choose a version. | Issue #72; WRITE-19 |

### Acceptance tests

**`write_mode_copies_the_base_off_the_loop`** (unit test; verifies DOC-37)

- Given a large file, open in write mode in a test folder with its own folder of copies.
- When a key is typed, and esc saves the edit and ends write mode.
- Then the copy holds the bytes of the file before the key, the file holds the edit, and the copy
  is gone.

**`a_change_from_outside_merges_or_asks`** (unit test; verifies DOC-38)

- Given a large file in write mode with an edit of one line, and its copy.
- When another program changes another line, and then the same line.
- Then the file first holds both changes with no question; then the file keeps the version from
  outside, `name~~` holds the text of zendo, and the question shows.

**`a_grown_file_keeps_the_edited_text_beside_it`** (unit test; verifies DOC-43)

- Given a large file with edits and no copy, and a line that another program appended.
- When the save runs.
- Then the file keeps the appended line, `name~~` holds the text of the edits, and the answer
  names both files for the question.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| DOC-39 | State | While the copy of DOC-37 is not complete, the system shall take each key as an edit with no wait, and a save after a change of the file shall go by DOC-43 and DOC-31. | User, 2026-12-27 |
| DOC-40 | Unwanted | If the copy of DOC-37 or the `name~~` of a save cannot be written whole, for example on a full disk, then the system shall remove what it wrote of it, keep write mode and the edits, show a warning that names the file, and let the next save try again. | User, 2026-12-27; FAIL-4 |
| DOC-41 | Event | When zendo starts, the system shall remove each copy of DOC-37 that no running zendo holds. | User, 2026-12-27 |
| DOC-42 | Ubiquitous | The system shall keep each copy of DOC-37 only in the folder of zendo, shall write the file of the document only by its save, and shall never show the copy as a version. | User, 2026-12-27; FAIL-3 |
| DOC-44 | Event | When a scan first finds a change of the file of a document that is larger than its windows while its edits are not saved, the system shall start the save of the edits. | Issue #72; WRITE-18 |

Tests that verify detailed requirements: `a_save_renews_the_copy_with_the_bytes_that_it_wrote`
(DOC-37); `keys_do_not_wait_for_the_copy`
(DOC-39); `a_copy_that_fails_keeps_the_edits_and_warns`, `a_copy_stopped_halfway_leaves_no_part`
and `a_failed_kept_save_tries_again` (DOC-40);
`the_start_removes_copies_that_a_crash_left` (DOC-41); `no_copy_goes_into_a_folder_of_the_user`
(DOC-42); `an_append_from_outside_keeps_the_edits_beside_the_file_and_asks` (DOC-44).
