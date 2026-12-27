---
status: "draft"
date: "2026-12-07"
note: "Draft for the review of the user. It records the merge by lines that the code of zendo 7.2b and its fixes (S74-4, S74-5, S74-15, S74-16, S74-19, S74-24, S74-25, S74-29, S74-30, S74-32, S74-33, S74-35) use for a change from outside, while WRITE-12 and UNDO-13 still name OT. It changes no requirement text; the user decides the wording of WRITE-12 and UNDO-13."
sources:
  - "../../zendo/internals/file-writes/write-conflicts.md (WRITE-12, WRITE-18 to WRITE-20)"
  - "../../zendo/panes/text-input/undo-documents.md (UNDO-13)"
  - "ADR 0014 (operations on a text for undo and redo), ADR 0029 (the backup name~~)"
---

# 0034 A change from outside merges by lines

## Context

A file can change on the disk while zendo has text for it that the disk does not have yet.
WRITE-12 asks for a merge with no question "where OT can move the unsaved text over the change",
and WRITE-18 asks the user to decide where the two conflict. UNDO-13 says that OT moves the
unsaved text and the cursor.

The first code moved one span of chars of each side over the other with OT. It broke a line
(S74-4), asked for each edit between two changes (S74-5), and lost a line at two equal lines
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

- A hunk is a run of base lines that a side replaces with its lines, maybe none. The merge is the
  diff3 of `git merge-file`: hunks of the two sides that change a common base line, or that touch,
  form one chunk. A chunk with changes of both sides meets, and the user decides (WRITE-18), unless both
  sides make the same text there. Only hunks that stand apart merge, each whole.
- Two hunks stand apart only at an anchor between them: a base line that every shortest diff of
  each side pairs with the same line of the side: each path of the edit graph that leaves the pair
  out is shorter, which tables of the longest common runs, in the band that a shortest diff can
  reach, decide exactly. A blank line is an anchor when it passes this check. So every shortest diff gives the same merge, and zendo never
  merges where the diff3 of a shortest diff asks. The hunks come from the Myers diff of `similar`,
  bounded like git's and not always shortest: a longer diff only makes zendo ask more.
- git does not always take a shortest diff: it leaves out lines that the other text has often,
  and it limits the work of large diffs. So git asks in a few cases that zendo merges, with no
  loss, and zendo asks in many that git merges. The ignored test `the_sets_of_the_adr` builds the
  sets and counts them against `git merge-file` 2.52 with no user config (git merges / zendo asks
  there); zendo never merges where git asks and never gives another text. Each single edit a side
  (a new, deleted or other line) on each base of up to four lines of `a`, `b` and blank lines, as
  files and as editor texts: 146,466 triples (94,278 /
  38,856). One or two such edits a side on bases of up to five lines of `a` and blank lines:
  692,558 (291,600 / 192,736). The single edits with mixed line ends: 219,699 (81,635 / 33,252).
  Random triples of four seeds: 160,000 (55,439 / 9,667).
- The tables have at most 2,000,000 cells a side. A side with no tables keeps no anchor: its
  hunks and those of the other side form one chunk, which asks unless only one side changes or
  both make the same text; so a note of 20,000 lines asks from about 50 changes a side. Release
  builds: 5,000 lines with 50 changes a side merge in about 30 ms. The diffs of the hunks have no time
  limit: a shuffled text of 300,000 lines takes 3 to 5 s, of 1,000,000 lines 22 s. Notes are far
  smaller; a deadline on the diff, then a question, is the way out if needed.
- In the editor, the changes of the merge go into the text of zendo as they are, with no second
  diff (UNDO-13): a place at the end of a line that both keep stays in that line, and a place at
  the start of such a line, or on such an empty line, stays on it when new lines come right above
  it, also above the first line. Only where the changes do not give the merge (an empty text) does
  the editor diff the merge again (`Op::by_lines`). OT stays for the undo and for a change that
  meets.
- The choice of a version moves the edits that zendo made since the question onto the version that
  stays with the same merge (`Docs::chosen`); edits that meet that version are a new conflict.
- Lines compare with their new lines, as in git. The editor and `meet` give texts with no new line
  after the last line, which merge as files that end with one.

## Consequences

- WRITE-12 and UNDO-13 name OT; if the user accepts this record, their wording changes.
- Changes far apart merge with no question, and none breaks a line.
- A change from outside merges in the core: the tables bound the check of the anchors, not the
  two diffs of the hunks.
- The code is `crates/zendo-base/src/text/merge3.rs` and `merge3_pairs.rs`, used by `Writes::outside`,
  `conflicts::meet`, `Docs::chosen` and `Editor::external`.

## Verification

- `tests/editor/merge_git.rs`: `a_merge_is_one_that_git_makes` (9,000 random texts against `git
  merge-file`) and the ignored `the_sets_of_the_adr`; `crates/zendo-base/src/text/merge3_tests.rs`:
  `the_cases_of_two_edits_merge_as_git_or_ask` (112 cases where an earlier check merged where git
  asks), `a_long_run_of_equal_lines_asks_at_once`,
  `a_large_text_with_many_changes_asks_in_bounded_time`, and the cases of the reviews.
- `the_check_finds_the_pairs_of_every_longest_run` in `crates/zendo-base/src/text/merge3_pairs_tests.rs`: the check
  against every longest common run of the texts of up to five lines of `a` and blank lines.
- The cursor tests in `crates/zendo-base/src/text/editor/history_tests.rs`, and
  `a_change_from_outside_merges_with_no_question` in `tests/tree_worktrees/file_watch.rs`
  (WRITE-12).
