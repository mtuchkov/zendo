---
status: "draft"
date: "2026-12-07"
note: "Draft for the review of the user. It records the merge by lines that the code of zendo 7.2b and its fixes (S74-4, S74-5, S74-15, S74-16, S74-19) use for a change from outside, while WRITE-12 and UNDO-13 still name OT. It changes no requirement text; the user decides the wording of WRITE-12 and UNDO-13."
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
- The merge is the diff3 of `git merge-file`: hunks of the two sides that change a common base
  line, or that touch (a change right above or below the other, new lines at one place), form one
  chunk. A chunk with changes of both sides meets, and the user decides (WRITE-18), unless both
  sides make the same text there. Only hunks that stand apart merge, each whole.
- zendo asks at least where git asks. Where the diff of a side could put its lines in other places,
  as git can, zendo asks too: two hunks stand apart only when a blank line or a line that each of
  the three texts has once lies between them, and the diffs from the start and from the end of
  the texts must give the same merge.
- In the editor, the changes of the merge go into the text of zendo as they are, with no second
  diff, so a place in a line that both keep stays in that line (UNDO-13). OT stays for the undo
  and for a change that meets, outside the conflict of WRITE-18.
- The choice of a version moves the edits that zendo made since the question onto the version that
  stays with the same merge (`Docs::chosen`); edits that meet that version are a new conflict.
- Three texts that end with a new line count lines as git does; a last line with no new line is
  the same line as with one.

## Consequences

- WRITE-12 and UNDO-13 name OT. If the user accepts this record, their wording changes to the merge
  by lines; the IDs stay.
- Changes far apart merge with no question, and none breaks a line. Changes of lines next to each
  other ask, as in git; zendo also asks in some cases that git merges.
- The code is `src/text/merge3.rs` (`merge3`, `merge3_edits`), used by the writes of the core
  (`Writes::outside`), the question of a conflict (`conflicts::meet`), the choice of a version
  (`Docs::chosen`) and the editor (`Editor::external`, through `Op::of_line_edits`).

## Verification

- `a_merge_is_one_that_git_makes` in `src/text/merge3_tests.rs`: on random small texts, wherever
  zendo merges, `git merge-file` merges to the same text.
- `a_merge_keeps_each_line_of_both_sides`, `changes_of_one_line_meet`,
  `changes_of_other_lines_merge`, `changes_next_to_each_other_meet` and
  `equal_lines_next_to_each_other_lose_no_line`: the cases of the reviews.
- `the_changes_for_mine_make_the_merge`, and `the_cursor_stays_after_two_changes_from_outside` and
  `the_cursor_stays_on_its_line_among_equal_lines` in `src/text/editor/history_tests.rs`.
- `a_change_from_outside_merges_with_no_question` in `tests/file_watch.rs` (WRITE-12).
