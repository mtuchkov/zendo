---
status: "draft"
date: "2026-12-07"
note: "Draft for the review of the user. It records the merge by lines that the code of zendo 7.2b and its fixes (S74-4, S74-5, S74-15, S74-16, S74-19, S74-24, S74-25) use for a change from outside, while WRITE-12 and UNDO-13 still name OT. It changes no requirement text; the user decides the wording of WRITE-12 and UNDO-13."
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

The first code moved one span of chars of each side over the other with OT. A review found three
problems:

- A change at the start of a line and new lines right above it gave one broken line (S74-4).
- A change between two changes of the other side met them: a question for each edit (S74-5).
- Where two equal lines stand next to each other, a merge lost a line that both sides kept
  (S74-15).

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
- zendo asks wherever git asks, and where both merge, it gives the text of git, blank lines too.
  Where a diff of a side could put its lines in other places, as git can, zendo asks: two hunks
  stand apart only when a line lies between them that each shortest diff of each side keeps
  (checked over three hunks of the side around it). A line that repeats, as a blank line, counts
  only when each shortest diff keeps its partner in the side too: git slides a hunk over a run of
  equal lines. The diffs from the start and
  from the end of the texts must give the same merge.
- zendo asks in some cases that git merges. Against `git merge-file` 2.52 with no user config, on
  texts with and without a new line at the end: of 94,278 merges of git over every single edit of
  each side on bases of up to four lines of `a`, `b` and blank lines, zendo asks in 38,880; of
  55,439 over 160,000 random triples, in 9,825; of 53,664 over 100,000 markdown-like texts, in
  6,043. In these sets zendo never merges where git asks and never gives another text.
- In the editor, the changes of the merge go into the text of zendo as they are, with no second
  diff (UNDO-13): a place at the end of a line that both keep stays in that line, and a place at
  the start of such a line, or on such an empty line, stays on it when new lines come right above
  it, except above the first line of the text. Only where the changes do not give the merge (an
  empty text, such as an empty base and a new file from outside) does the editor diff the merge
  again (`Op::by_lines`). OT stays for the undo and for a change that meets, outside the conflict
  of WRITE-18.
- The choice of a version moves the edits that zendo made since the question onto the version that
  stays with the same merge (`Docs::chosen`); edits that meet that version are a new conflict.
- A text is split at each new line, and a text that ends with one has an empty last line. zendo
  counts no lines as git does: where git counts them otherwise, the check of the anchors asks.
  The editor and `meet` give texts with no new line at the end; the writes and the choice of a
  version give the texts of files.

## Consequences

- WRITE-12 and UNDO-13 name OT. If the user accepts this record, their wording changes to the merge
  by lines; the IDs stay.
- Changes far apart merge with no question, and none breaks a line. Changes of lines next to each
  other ask, as in git, and so do some other merges of git, most of them at runs of equal lines.
- The code is `src/text/merge3.rs` (`merge3`, `merge3_edits`), used by the writes of the core
  (`Writes::outside`), the question of a conflict (`conflicts::meet`), the choice of a version
  (`Docs::chosen`) and the editor (`Editor::external`, through `Op::of_line_edits`).

## Verification

- `a_merge_is_one_that_git_makes` in `src/text/merge3_tests.rs`: on 9,000 random small texts of
  three seeds, as files and as the editor has them, wherever zendo merges, `git merge-file` merges
  to the same text. `a_change_that_a_diff_can_put_elsewhere_asks` and
  `a_last_new_line_merges_as_git_merges_it` keep the cases of the reviews.
- `a_merge_keeps_each_line_of_both_sides`, `changes_of_one_line_meet`,
  `changes_of_other_lines_merge`, `changes_next_to_each_other_meet` and
  `equal_lines_next_to_each_other_lose_no_line`: the cases of the reviews.
- `the_changes_for_mine_make_the_merge`, and `the_cursor_stays_after_two_changes_from_outside`,
  `the_cursor_stays_on_its_line_among_equal_lines`,
  `the_cursor_stays_on_its_line_among_equal_lines_of_a_merge` and
  `the_cursor_at_the_start_of_a_kept_line_stays_on_it` in `src/text/editor/history_tests.rs`.
- `a_change_from_outside_merges_with_no_question` in `tests/file_watch.rs` (WRITE-12).
