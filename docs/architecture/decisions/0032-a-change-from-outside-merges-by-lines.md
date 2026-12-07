---
status: "draft"
date: "2026-12-07"
note: "Draft for the review of the user. It records the merge by lines that the code of zendo 7.2b and its fixes (S74-4, S74-5, S74-15, S74-16) use for a change from outside, while WRITE-12 and UNDO-13 still name OT. It changes no requirement text; the user decides the wording of WRITE-12 and UNDO-13."
sources:
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-12, WRITE-18 to WRITE-20)"
  - "../../zendo/panes/text-input/undo-documents.md (UNDO-13)"
  - "ADR 0014 (operations on a text for undo and redo), ADR 0029 (the backup name~~)"
---

# 0032 A change from outside merges by lines

## Context

A file of a document can change on the disk while zendo has text for it that the disk does not
have yet: text in the editor that the autosave did not ask to write, or a write that waits in the
queue of the path. WRITE-12 asks for a merge with no question "where OT can move the unsaved text
over the change", and WRITE-18 asks the user to decide where the two conflict. UNDO-13 says that
OT moves the unsaved text and the cursor over the change.

The first code took each side as one span of chars, from the longest same start to the longest
same end, and moved one span over the other with OT. A review found three problems:

- A change at the start of a line and new lines right above it gave one broken line: "the first"
  and a new line "new" above "first" made "the new\nfirst" (S74-4).
- A change between two changes of the other side met them, so a change at the top and at the end
  of a note asked a question for each edit between them (S74-5).
- Where a text has two equal lines next to each other, the two sides can be aligned with different
  copies, and a merge lost a line that both sides kept (S74-15).

No requirement says when two changes conflict.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| A. OT over one span of chars for each side | The code of ADR 0014 | Breaks lines; asks about changes far apart |
| B. A merge by lines from the common base, as `git merge-file` | Changes far apart merge; no line breaks | A rule for each case where two hunks are near, which no requirement states yet |
| C. Always ask | Simple; loses nothing | Contradicts WRITE-12: a question for each change from outside |

## Decision

Proposed: option B. This draft waits for the review of the user.

- Each side is compared with the base line by line. A hunk is a run of base lines that a side
  replaces with its lines; a hunk that replaces no base line puts new lines between two lines.
- Two hunks of the two sides meet, and the user decides (WRITE-18), when they change a common base
  line, or when one side puts new lines right above a line that the other side changes.
- New lines of both sides at one place both stay, the lines of zendo first. New lines right below a
  line that the other side changes do not meet. Changes of two lines next to each other do not
  meet. The same change on both sides goes in once.
- A merge that keeps fewer copies of a line than both sides keep took equal lines next to each
  other for each other: it counts as a meet.
- In the editor, the changes from outside go into the text of zendo as these hunks, so a place in
  a line that both keep stays in that line (UNDO-13). OT stays for the undo and for a change that
  meets, outside the conflict of WRITE-18.
- A last line with no new line is the same line as with one.

## Consequences

- WRITE-12 and UNDO-13 name OT. If the user accepts this record, their wording changes to the merge
  by lines; the IDs stay.
- More changes from outside merge with no question than with option A, and none breaks a line.
- Some merges that `git merge-file` makes ask here: a merge that would lose a copy of a repeated
  line.
- The code is `src/text/merge3.rs` (`merge3`), used by the writes of the core (`Writes::outside`),
  the question of a conflict (`conflicts::meet`) and the editor (`Editor::external`).

## Verification

- `a_merge_keeps_each_line_of_both_sides` and `a_merge_keeps_each_line_that_both_sides_keep` in
  `src/text/merge3_tests.rs`: every pair of single edits of a base of distinct lines and of bases
  with repeated lines.
- `changes_of_one_line_meet`, `changes_of_other_lines_merge` and
  `equal_lines_next_to_each_other_lose_no_line`: the cases of the review.
- `the_cursor_stays_on_its_line_among_equal_lines` in `src/text/editor/history_tests.rs`.
- `a_change_from_outside_merges_with_no_question` in `tests/file_watch.rs` (WRITE-12).
