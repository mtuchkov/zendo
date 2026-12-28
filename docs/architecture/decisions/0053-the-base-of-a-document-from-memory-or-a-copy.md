---
status: "implemented"
approved: "2026-12-28"
date: "2026-12-27"
note: "The user approved this decision record on 2026-12-28 with the answer \"Yes\" (relayed), together with DOC-37 to DOC-44; the code implements it, and its acceptance is incomplete. It comes from two decisions of the user of 2026-12-27 on issue #72: zendo keeps the base of a large document in write mode as a copy of the file in the folder of zendo, with no limit of size (option B); and one contract gives the base of each document, from memory for a small one and from the copy for a large one, chosen once at the open (design a). The requirements are DOC-37 to DOC-44 in docs/zendo/internals/document/large-changes.md."
sources:
  - "The user, 2026-12-27, issue #72: option B, a copy of the file in the folder of zendo, no limit of size."
  - "The user, 2026-12-27, issue #72: design (a), one contract for the base; no branch on the size in the save, the merge or the question."
  - "../../zendo/internals/document/large-documents.md (DOC-27, DOC-31)"
  - "../../zendo/internals/document/large-changes.md (DOC-37 to DOC-44)"
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-12, WRITE-18, WRITE-19, WRITE-26)"
  - "0029-user-data-written-in-place-with-a-backup.md, 0034-a-change-from-outside-merges-by-lines.md"
---

# 0053 The base of a document, from memory or from a copy

## Context

The safe writes of zendo ([File writes](../../zendo/internals/file-writes/file-writes.md)) need
the base of a document: the text of the file as zendo last read or wrote it. With the base, a
change from outside merges by lines (WRITE-12, ADR 0034), or the text of zendo goes into `name~~`
and the user chooses (WRITE-19). A small document has its base in memory. A large document holds
only its windows (DOC-27): its base is only the length and the block sums of the file, so after a
change from outside it has no base, and issue #72 lost typed text. An append still keeps the old
bytes (DOC-43); every other change does not.

## Options

| Option | Benefit | Cost or constraint |
| -- | -- | -- |
| (a) One contract, "the base of this document": a small document answers from memory, a large one from a copy on disk; the choice is made once, at the open | The save, the merge, `name~~` and the question do not know the size. | A copy on disk for each large document in write mode: one more read at the start, one more write at each save. |
| (b) A copy on disk for each document | No choice at all. | A disk write for each open note and each save of it; copies of all notes to clean; the memory already holds the base of a small document. |

## Decision

Option (a), the user, 2026-12-27; a copy has no limit of size.

1. **One choice, at the open.** The open of a document decides where its base lives: in memory,
   the text that zendo read, as today; or, for a document larger than its windows, in a copy of
   its file in the folder `~/.zendo/bases`, open to its user only (a test gives a folder of its
   own). No later step asks for the size again.
2. **One contract.** The save, the merge and the conflict take the base through one interface, "the
   base of this document", and get its text. The merge is the one merge by lines (ADR 0034). The
   conflict is `name~~` and the question of the backup that waits (WRITE-19, WRITE-26). Both are the
   same for each size.
3. **The merge runs where the texts are.** For a small document the texts are in the core, which
   merges as today and gives the changes to the undo of the editor. For a large document the texts
   may not enter the core (DOC-27): the save runs the same merge off the loop, under the lock of
   the file, and the core names in the command of the save what the save may do. To merge each
   size at one place, the merge of the notes must move off the loop too: a later step, not issue
   #72.
4. **The copy follows the base.** The copy is taken at the first edit over a base, through a command
   with a ticket; no key waits for it. The runtime reads the file whole, checks its block sums against
   the base, and writes the copy with the write of user data (`Locked::write`, ADR 0029), each
   copy under a new name, so no backup is kept; the copy before it goes after it. A save that
   writes the file writes the same bytes into the copy. Until a copy holds the base, only the
   append rule holds (DOC-43). The memory holds the whole text only during the copy and the save.
5. **The copy lives as long as the edits need it.** Each running zendo holds a lock of the file
   system on the name of its process, which its copies carry. The core removes it when write mode ends with all edits saved, or when the
   document closes. At its start, zendo removes each copy that no running zendo holds.
6. **A failure costs only the copy.** A copy or a `name~~` that is not written whole is removed;
   write mode and the edits stay, a warning names the file (FAIL-4), and the next save tries again.
7. **What the copy never does.** No copy is in a folder of the user or of the repository. The file
   is written only by the save, and the copy is never a version that the user chooses.

## Consequences

- The size of a document matters at the open, and in the view and the edit of the windows
  (DOC-27). It does not matter in the save, the merge, `name~~` or the question.
- The disk holds each large document in write mode once more; the user accepts it.
- The merge by lines has one more caller, off the loop. A later step can merge each size there.
- The copies are written with `Locked::write` and removed with `fs::remove_file`: no item of the
  lists of `tests/lists-baseline.toml`. The runtime holds the lock of its process; no model holds a
  handle (MODEL-2).

## Verification

Each requirement DOC-37 to DOC-44 has a test in `cargo test`, with folders of its own for the
files and the copies, and no wait for time; a write hook of the test makes a copy fail halfway.
The tests of the conflict give a small and a large document the same change from outside, and
check the same `name~~` and the same question.
