---
status: "completed"
date: "2026-12-09"
scope: "commit f727c7cd on the branch tea-architecture: the requirements that the user approved on 2026-12-09"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the approved requirements of 2026-12-09 (f727c7cd)

The review checks that commit f727c7cd writes into the specifications what the user approved on
2026-12-09 (the decisions and the drafts in `.agents/handoffs/tea-architecture-plan.md`), and that
each new requirement states what the code does. By the decision of the user of 2026-12-09, only
findings of medium or high severity are reported. Result: three medium findings; the new IDs are
unique, the links and the directory rule hold, and the checks pass.

## Scope

Reviewed: `docs/zendo/notes-repo.md` (NOTESREP-20, NOTESREP-21),
`docs/zendo/internals/file-writes/waiting-backup.md` (WRITE-35 to WRITE-39),
`docs/zendo/internals/document/large-documents.md` (DOC-27 to DOC-33), the new text of WRITE-10,
WRITE-13, WRITE-14 and WRITE-15 and the prose of `other-writers.md` and `write-conflicts.md`, the
parent and sibling links, and the test comments that name the new IDs. Spot checks of the code:
`src/setup/sync/killed.rs`, `src/setup/config/change.rs`, `src/setup/doctor/checks.rs`,
`src/setup/config/move_old.rs`, `src/core/app/conflict_tests.rs`, `src/core/app/writes_base.rs`,
`src/runtime/perform_files.rs`, `src/text/windows/mod.rs`, `src/text/windows/ring.rs`,
`src/core/docs/large.rs`, `src/core/docs/large/answer.rs`. The reuse of each new ID was checked
with `git log --all -S'<ID>' -- docs`: no earlier use.

Not reviewed: the code of the deferred A6b stages (3b, 4, 6) and of stage 5, which do not exist
at this commit; the book.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| APR-1 | medium | `docs/zendo/internals/document/large-documents.md:50` | DOC-27 says "at most three windows", but the code keeps the head, the tail and any number of place windows in the ring of the document. | DOC-27, DOC-30 || fixed (129582f6; fix review accepted) |
| APR-2 | medium | `docs/zendo/internals/file-writes/other-writers.md:73`, `:51`; `docs/zendo/internals/document/large-documents.md:52` | WRITE-13 and WRITE-10 now say that the base is the text of the file, which a large document does not hold (DOC-27); the code keeps the stamp and the block sums of the scan, and the specs do not say what DOC-31 compares. | WRITE-13, WRITE-10, DOC-31 || fixed (129582f6; fix review accepted) |
| APR-3 | medium | `docs/zendo/internals/document/large-documents.md:97`, `:9` | The record of the decision of the user does not name the scan bound of DOC-33, but the front matter says that the user approved DOC-27 to DOC-33. | DOC-33 || fixed (129582f6; fix review accepted) |

### APR-1: DOC-27 counts three windows; the ring keeps more

DOC-27: "The system shall hold in memory at most three windows of the text of a document [...]".
The code holds the head and the tail as pinned windows, and the place windows in a ring:
`src/text/windows/mod.rs:8-9` ("the place windows cycle in the ring of the document"),
`src/text/windows/mod.rs:127-128` ("a place window goes into the ring and pushes out the oldest
place windows"), `src/text/windows/ring.rs:1-2` ("holds the place windows of the document, the
oldest first"). The ring keeps older place windows while they fit (`ring_tests.rs`,
`the_oldest_window_goes_first` holds two of them), and the read ahead adds one more
(`src/core/docs/large.rs:5`). `Windows::held` can then return more than three windows. What the
code bounds is the memory (`memory() <= budget`), not the number of windows. The user approved
both "three windows" and "a ring of buffers per document"; DOC-27 states only the first, and a
test of DOC-27 as written fails against the code.

Suggested fix: the defect is in the requirement text. Propose to the user a text that agrees with
DOC-30, for example "The system shall hold in memory only the head and the tail of the text of a
document or of the transcript and the windows round the view in its ring, each with a margin,
within 10 MB together, and shall keep the rest of the text on the disk", and record the approval.

### APR-2: "the text of the base" and large documents

The commit changes WRITE-13 to "When the core reads a file, the model shall keep the text of the
file on the disk as the base", and WRITE-10 to compare "the text of the base". The same commit
adds DOC-27 (the text of a large document is not in memory) and DOC-31 (the save of a large
document reads the whole file under its lock, applies the edits and writes it with the rules of
the writes of user data, which include WRITE-10). For a large document the code keeps no text as
the base: `src/core/docs/large.rs:8-10` keeps the stamp of the file and a sum of each block, and
`src/core/docs/large/owner.rs:11-15` holds `sums` and `stamp`. So WRITE-13 states what the code
does not do for each large document that it opens, and DOC-31 has no base that WRITE-10, in its
new words, can compare. With "hash" the two fitted; the new words make them conflict, and stage 5
(the save of a large document) is the next work on the branch.

Suggested fix: the defect is in the requirement text. Ask the user to scope WRITE-10 and WRITE-13
to a document whose text the model holds, and to approve a requirement in `large-documents.md` for
the base of a large document (for example: the stamp and the sums of the blocks of its last scan,
which the save of DOC-31 checks under the lock before it writes).

### APR-3: no record that the user approved DOC-33

The decision of the user (plan, "(Decisions of the user, 2026-12-09)", item 1) names the approved
A6b drafts: "three windows within 10 MB, reads off the loop, read ahead while scrolling, a ring
per document, the save of a large document". The list of drafts for the user (the paragraph
"Draft requirements for the user (no ID)") names the same five. The bound of DOC-33 (2 ×
ceil(length / budget) scans after a rewrite in place, a file of at most the budget checked whole)
comes from the line "(A6W-41, 2026-12-09) Limit for the drafts", a fix of a critic finding that
the journal records as "A6W-41 limit added to the drafts" (progress, 12-09 03:33). No record names
it as approved. The front matter `note` of `large-documents.md` still says "The user approved the
requirements DOC-27 to DOC-33", and three tests name DOC-33. AGENTS.md: new IDs only in a
user-reviewed specification.

Suggested fix: ask the user whether the approval of item 1 covers the scan bound, and record the
answer in the plan. If it does not, take DOC-33 out of the table (the tests keep A6W-41) until the
user approves it, or mark it in the `note` as waiting for the review of the user.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| APR-1 | 129582f6: DOC-27 holds "only the head, the tail and the windows of the places viewed, in the ring of the document, each with a margin, together within 10 MB"; the prose of "The windows" says the same | a critic with a new context that did not write the fix | accepted | Fix review of 129582f6: accepted. The text has the words of the decision of the user (plan, "(Decisions of the user, 2026-12-09, on APR-1 and APR-2)"). It agrees with the code: the head and the tail are pinned, the place windows cycle in the ring, and `BUDGET` is `10 << 20` (`src/text/windows/mod.rs:27`). |
| APR-2 | 129582f6: WRITE-13 keeps as the base the text for a document held whole and the length and the block sums for a large document; DOC-31 writes only if the length and each block sum are those of the last scan, else writes nothing and sends the conflict message; the `note` of both files records the decision | a critic with a new context that did not write the fix | accepted | Fix review of 129582f6: accepted. The words follow the decision of the user. `is_base` (`src/runtime/large_save.rs:108`) compares the length of the stamp and the sum of each block, and does not compare the times of the stamp. `Saved::Changed` is the conflict answer. The "else" part of DOC-31 is the result that WRITE-10 already gives for a base that does not match. WRITE-10 still says "the text of the base". DOC-31 is the specific rule for a large document, so no conflict remains that needs a new decision of the user. |
| APR-3 | 129582f6: DOC-33 retired ("Retired on 2026-12-09"), DOC-34 new (no line numbers for a document larger than the budget of its windows), the `note` says DOC-27 to DOC-32, the tests no longer name DOC-33; test `a_large_document_shows_no_line_numbers` | a critic with a new context that did not write the fix | accepted | Fix review of 129582f6: accepted. The plan records the decision: "do not show line numbers for large files"; DOC-33 is retired; a new requirement says that no line numbers are shown for a document larger than the budget of its windows. DOC-34 has those words. No file of `src`, `tests` or `docs` names DOC-33 outside the `Retired` line and the `note`. Hand mutant L1 (`read_large::draw` puts the line number before each row) fails `a_large_document_shows_no_line_numbers`. The large threshold of the runtime is `BUDGET` (`perform.rs:34`), so "a file of 10 MB or less is held whole" holds. |

## Checks run

- Fix review of 129582f6, at ab2a7d8e, with `-j 8`, in a separate worktree:
  `cargo test --test doc_limits --test traceability --test project_structure`: 4, 5 and 1 pass;
  `cargo test --lib`, 2 sequential runs: 2143 passed, 7 ignored, each time; hand mutant L1
  (restored after its run): the test of DOC-34 fails at `range_read_tests.rs:429`.
- `cargo test -j 8 --test doc_limits --test traceability --test project_structure -- --nocapture`
  at f727c7cd: 4, 5 and 1 tests pass. The traceability output lists `notes-repo.md` (draft) as
  waiting for the review of the user, as expected.
- Each acceptance test and each test that `large-documents.md` and `waiting-backup.md` name
  exists, except `a_large_document_saves_its_edits_from_the_file` and
  `a_large_document_opens_in_write_mode` (DOC-31, DOC-32), which the `approved` status allows;
  no test names DOC-29, DOC-31 or DOC-32, and the `note` does not claim them.
- The code of NOTESREP-20 and NOTESREP-21 (`killed.rs`: record of the state of the lock, removal
  only when it is unchanged and no process uses it, no removal without `/proc`) and of WRITE-35
  (`left_backups` at the start in `move_old.rs:280` and in `zendo doctor`, `checks.rs:186`) and
  WRITE-36 to WRITE-39 (`conflict_tests.rs`) agrees with the approved drafts.
- The write of a document compares the bytes of the text (`BaseHash::Text`, `writes_base.rs:43`),
  as the new words of WRITE-10, WRITE-14 and WRITE-15 say; no spec of `docs/zendo` still calls
  the base a hash.
