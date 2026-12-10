---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-pictures.md"
level: "the evidence tests that make the pictures, the names of the pictures, and the comments that show them"
note: "Draft from issue #122, the answers of the user and a code review of 2026-12-10. Not reviewed by the user. The IDs EVID-21 to EVID-26 are proposals until the review."
---

# Visual evidence: the evidence tests

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md), what the reviewer sees,
and [The pictures](visual-evidence-pictures.md), what one picture holds.

## The evidence test

An evidence test makes the pictures of one change. It lives in `tests/evidence_scratch.rs`, which
git ignores, so the pictures go only into the comments of the pull request and of the issue. The
committed test of the change stays text based: it gives raw input to the view and compares the
lines of the frame (User, 2026-12-10). The agent runs the evidence test by its name once on `main`
and once on the change; the first picture of a scenario is the picture before, the next is the
picture after, so a run after each later change of the code replaces the picture after. The
checks that read the files of `tests/` skip the evidence test; clippy checks it as every test.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-21 | Ubiquitous | The workflow and the agent shall attach the pictures `<scenario>-before` and `<scenario>-after` of one scenario and one file type to one comment, the picture before first. | User, 2026-12-10 |
| EVID-22 | Event      | When a test saves a picture of a scenario, the test renderer shall name it `<scenario>-before` while the folder holds no picture of that scenario and file type, and `<scenario>-after` in all other cases. | Design |
| EVID-23 | Ubiquitous | The tests of zendo shall write into the folder of `ZENDO_EVIDENCE_DIR` only from an evidence test: a test in `tests/evidence_scratch.rs`, which git ignores, that the normal run ignores, that saves the pictures of one scenario, and that checks nothing. | User, 2026-12-10 |
| EVID-24 | Ubiquitous | The scenario of a picture shall be the name of its evidence test, and each further picture of the same test shall add a suffix of its own: `<test>-<suffix>`. | User, 2026-12-10 |
| EVID-25 | Unwanted   | If `ZENDO_EVIDENCE_DIR` is not set, then the test renderer shall fail the evidence test and shall save no picture. | Design |
| EVID-26 | Unwanted   | If a test saves a second picture of one scenario and file type in one run, then the test renderer shall fail the test. | Design |

### Tests

**`a_scenario_gets_one_comment_before_and_after`** (unit test; verifies EVID-21)

- Given the pictures `menu-before.png`, `menu-after.png`, `menu-after.gif`, `new tab-after.gif`
  and `tab-before.gif`.
- When `.githooks/evidence-comment.sh` runs.
- Then one comment holds `menu-before.png` and then `menu-after.png`, and each other picture comes
  alone.

**`the_second_run_saves_the_picture_after`** (unit test; verifies EVID-22, EVID-26)

- Given an empty folder of the evidence.
- When two runs save the picture of the scenario `menu`, and a third save comes in the second run.
- Then the folder holds `menu-before.png` and `menu-after.png`, and the third save fails.

**`the_evidence_test_file_stays_out_of_git`** (unit test; verifies EVID-23)

- Given the repository.
- When the test asks git about `tests/evidence_scratch.rs`.
- Then git ignores it, and git does not ignore `tests/evidence_comment.rs`.

**`the_check_reads_the_tests_but_not_the_evidence_scratch`** and
**`the_check_of_the_writes_skips_the_evidence_scratch`** (unit tests; verify EVID-23)

- Given the paths `tests/board.rs` and `tests/evidence_scratch.rs`.
- When `tests/traceability.rs` and `tests/core_source.rs` choose the files to read.
- Then they read `tests/board.rs` and skip `tests/evidence_scratch.rs`.

**`no_committed_test_writes_evidence`** (source check; verifies EVID-23)

- Given the files of `src` and `tests` that git holds.
- When the check reads them.
- Then no file outside the renderer calls the function of the renderer that reads
  `ZENDO_EVIDENCE_DIR`.

**`an_evidence_test_needs_its_folder`** (unit test; verifies EVID-25)

- Given no folder of the evidence, as the renderer gets it from `ZENDO_EVIDENCE_DIR`.
- When the save function of the evidence saves a frame.
- Then it gives an error, and no picture is saved.

**`more_pictures_of_a_test_get_suffixes`** (unit test; verifies EVID-24)

- Given an empty folder and the test name `menu`.
- When the save function saves a frame, then a frame with the suffix `open`.
- Then the folder holds `menu-before.png` and `menu-open-before.png`.
