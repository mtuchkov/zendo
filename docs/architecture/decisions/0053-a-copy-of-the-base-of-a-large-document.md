---
status: "draft"
date: "2026-12-27"
note: "Draft for the review of the user, from the decision of the user of 2026-12-27 on issue #72 (option B): while write mode is on in a large document, zendo keeps a copy of the file as it was at the start, in the folder of zendo, with no limit of size. The requirements are DOC-37 to DOC-44 in docs/zendo/internals/document/large-changes.md, a draft too."
sources:
  - "The user, 2026-12-27, issue #72: option B, a copy of the file in the folder of zendo, no limit of size."
  - "../../zendo/internals/document/large-documents.md (DOC-27, DOC-31)"
  - "../../zendo/internals/document/large-changes.md (DOC-37 to DOC-44)"
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-12, WRITE-18, WRITE-19, WRITE-26)"
  - "0029-user-data-written-in-place-with-a-backup.md, 0034-a-change-from-outside-merges-by-lines.md"
---

# 0053 A copy of the base of a large document

## Context

A large document holds in memory only its windows (DOC-27). Its edits are a list of pieces over
the lines of the file as one scan saw it, the base; the base itself is only the length of the file
and the sum of each block. When another program changes the file, the old bytes are gone: zendo
can neither merge the edits into the new file (WRITE-12) nor make its own text for `name~~`
(WRITE-19). Issue #72 lost the typed text that way. The first part of the fix covers the case where
the file only grew: its first bytes are still the base (DOC-43). Every other change, a line
changed in place, a file that an editor or `git checkout` replaced, still leaves no base.

## Options

| Option | Benefit | Cost or constraint |
| -- | -- | -- |
| A. The append rule only | No disk and no extra read. | Other changes leave the edits only in memory. |
| B. A copy of the file in the folder of zendo while write mode is on | Each change from outside merges or asks, as for a note. | The disk holds one more copy of each large document in write mode; one more full read at the start and one more full write at each save. |
| C. The file held open by zendo | No copy for a file that another program replaces by a rename. | A write in place changes the open file too; the rules differ from system to system. |
| D. The edits on the disk as a patch | Small. | No merge without the base; no version to choose. |

## Decision

Option B (the user, 2026-12-27), with no limit of size.

1. **The copy starts with write mode.** When write mode gets a new base, the core sends a command
   with a ticket. Off the loop, the runtime reads the file whole, as the save does, and checks its
   block sums against the base. It writes the bytes into the copy, a file of zendo in the folder
   `~/.zendo/bases`, open to its user only (a test gives a folder of its own), with the write of
   user data (`Locked::write`, ADR 0029). Each copy is a new name, so the write keeps no backup;
   the copy before it goes after it. A copy whose bytes are not those of the base is not written. The answer is a message of the
   large documents with the ticket, and the core takes it only while it waits for it (COMP-6,
   TICKET-1). The memory holds the whole text only during the copy, as during a save (DOC-27).
2. **No key waits.** The keys edit the draft while the copy runs. Until a copy holds the base, a
   change from outside goes by the append rule of DOC-43.
3. **The copy follows the base.** A save that writes the file writes the same bytes into the copy,
   in the same job, after the file. The answer says whether the copy holds them.
4. **The core decides, the save does.** The command of the save names what it does when the file
   is not the base: nothing, the append rule, or the merge over the copy. The core chooses: the
   merge once a copy holds the base, else the append rule. The runtime does it
   under the lock, as only it holds the texts (DOC-27). For the merge it reads the copy, checks its
   sums against the base, makes the text of zendo from the copy and the edits, and merges that text
   with the file by lines (`merge3`, ADR 0034). If no change from outside meets an edited line, the
   save writes the merged text with the rules of the writes of user data (ADR 0029). Else the text
   of zendo goes into `name~~`, and the user chooses a version (WRITE-19). The memory holds the
   three texts only during that save. The scan that first finds a change starts the save
   (DOC-44); a save whose `name~~` failed goes again at the next save or quit (DOC-40).
5. **The copy lives as long as the edits need it.** While a copy lives, the runtime holds it open
   with a lock of the file system. The core sends a command that removes the copy when write mode
   ends with all edits saved, or when the document closes. At its start, zendo removes each copy
   in the folder that no running zendo holds: the copies that a crash left.
6. **A copy that fails costs only the copy.** A copy that is not made whole, for example on a full
   disk, is removed. Write mode and the edits stay, and a warning names the file while no copy
   holds the base (FAIL-4). The append rule still holds.
7. **What the copy never does.** No copy is in a folder of the user or of the repository. The file
   of the document is written only by the save. The copy is never shown as a version.

## Consequences

- The disk holds the size of each large document in write mode once more; the user accepts it.
- A start of write mode reads the file once more; a save writes it twice. A save after a change
  from outside holds up to three whole texts for its time.
- The copies are written with `Locked::write`, the write of user data, and removed with
  `fs::remove_file`: no item of `own_writes` or `rename_writes` in `tests/lists-baseline.toml`.
  A copy written as a stream, with no whole text in memory, would need such items.
- The runtime holds a handle of each copy; no model holds one (MODEL-2).
- The large documents get two commands (the copy, its removal), their answers, and two answers of
  the save: the merged write and the text kept in `name~~`.

## Verification

Each requirement DOC-37 to DOC-44 has a test in `cargo test`, with folders of its own for the
files and the copies, and no wait for time; a write hook of the test makes a copy fail halfway.
