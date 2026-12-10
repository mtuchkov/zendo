---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence.md"
level: "what one picture of the test renderer holds: the cells, the font, the marks, the limits, the names; and how the pictures go into comments"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. The IDs are proposals until the review. EVID-21 to EVID-25 come from a code review of 2026-12-10."
---

# Visual evidence: the pictures

Parent: [zendo](zendo.md). Sibling: [Visual evidence](visual-evidence.md), what the reviewer sees and
the architecturally significant requirements.

## A picture

A picture shows the cells of the frame as the terminal shows them, in the theme Ink, on a margin of
at least one cell around the frame. A red rectangle can mark the area of the change (EVID-16). The
margin lets a rectangle around an area at the edge of the frame fit in the picture (User,
2026-12-10). A PNG holds one frame; a GIF holds the steps of a scenario.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-7  | Ubiquitous | The test renderer shall draw each cell with its symbol, its foreground, its background and the modifiers bold, italic, dim, underlined, crossed out and reversed, and shall draw the cursor where the backend shows it. | User, 2026-12-10 |
| EVID-8  | Ubiquitous | The test renderer shall draw a character of two cells across both cells. | User, 2026-12-10 |
| EVID-9  | Unwanted   | If the font has no glyph for a symbol, then the test renderer shall draw a placeholder of the width of the cells of the symbol. | User, 2026-12-10 |
| EVID-10 | Ubiquitous | The test renderer shall take its font only from a dev-dependency crate that carries a free monospace font with its license, never from the system, and the repository shall hold no font file. | User, 2026-12-10; FONT-1 |
| EVID-11 | Ubiquitous | The test renderer shall draw each picture in the theme Ink. | User, 2026-12-10 |
| EVID-12 | Event      | When a test saves one frame, the test renderer shall write one PNG of at most 300 KB, where the frame without the margin of EVID-17 is at most 1600 px wide. | User, 2026-12-10 |
| EVID-13 | Event      | When a test saves a series of frames, the test renderer shall write one GIF of the width of EVID-12, of at most 2 MB, 15 s and 10 frames per second, and shall add each frame that is equal to the frame before it to the time of that frame. | User, 2026-12-10 |
| EVID-14 | Event      | When the test renderer makes a GIF, the test renderer shall take its palette from the colors of the frames, with the colors of the theme and the red of the rectangle first. | User, 2026-12-10 |
| EVID-15 | Unwanted   | If a frame is larger than 200 × 60 cells, or a picture is over its limit, then the test renderer shall fail the test and shall write no file. | Design |
| EVID-17 | Ubiquitous | The test renderer shall add a margin of at least one cell around the frame, so that the rectangle of an area at the edge of the frame fits in the picture. | User, 2026-12-10 |
| EVID-21 | Ubiquitous | The workflow and the agent shall attach the pictures `<scenario>-before` and `<scenario>-after` of one scenario and one file type to one comment, the picture before first. | User, 2026-12-10 |
| EVID-22 | Event      | When a test saves a picture of a scenario, the test renderer shall name it `<scenario>-before` while the folder holds no picture of that scenario and file type, and `<scenario>-after` in all other cases. | Design |
| EVID-23 | Ubiquitous | The tests of zendo shall write into the folder of `ZENDO_EVIDENCE_DIR` only from an evidence test: a test in `tests/` that the normal run ignores, that saves the pictures of one scenario, that checks nothing, and that is not committed. | User, 2026-12-10 |
| EVID-24 | Ubiquitous | The scenario of a picture shall be the name of its evidence test, and each further picture of the same test shall add a suffix of its own: `<test>-<suffix>`. | User, 2026-12-10 |
| EVID-25 | Unwanted   | If `ZENDO_EVIDENCE_DIR` is not set, then an evidence test shall fail and shall save no picture. | Design |

### Tests

**`a_wide_character_takes_two_cells`** (unit test; verifies EVID-8, EVID-9)

- Given a frame with a CJK character and a symbol that the font does not have.
- When the test renderer makes a PNG.
- Then the character covers two cells, and the symbol shows as a placeholder of its width.

**`a_gif_merges_frames_that_do_not_change`** (unit test; verifies EVID-13, EVID-14)

- Given three frames, where the second is equal to the first.
- When the test renderer makes a GIF.
- Then the GIF has two frames, the first for the time of two, and its palette starts with the
  colors of the theme and red.

**`an_oversized_frame_writes_no_file`** (unit test; verifies EVID-15)

- Given a frame of 201 × 60 cells.
- When a test saves it.
- Then the test fails, and the folder has no file.

**`a_scenario_gets_one_comment_before_and_after`** (unit test; verifies EVID-21)

- Given the pictures `menu-before.png`, `menu-after.png`, `menu-after.gif`, `new tab-after.gif`
  and `tab-before.gif`.
- When `.githooks/evidence-comment.sh` runs.
- Then one comment holds `menu-before.png` and then `menu-after.png`, and each other picture comes
  alone.

**`the_second_run_saves_the_picture_after`** (unit test; verifies EVID-22)

- Given an empty folder of the evidence.
- When a test saves the picture of the scenario `menu` two times.
- Then the folder holds `menu-before.png` and `menu-after.png`.

**`no_committed_test_writes_evidence`** (source check; verifies EVID-23)

- Given the tests of zendo in git.
- When the check reads them.
- Then no test saves into the folder of `ZENDO_EVIDENCE_DIR`.

**`an_evidence_test_needs_its_folder`** (unit test; verifies EVID-25)

- Given no `ZENDO_EVIDENCE_DIR` for the child process of an evidence test.
- When the evidence test runs.
- Then it fails, and no picture is saved.

**`more_pictures_of_a_test_get_suffixes`** (unit test; verifies EVID-24)

- Given an evidence test `menu` that saves a frame, then a frame with the suffix `open`.
- When it runs on an empty folder.
- Then the folder holds `menu-before.png` and `menu-open-before.png`.

**`the_margin_holds_a_rectangle_at_the_edge`** (unit test; verifies EVID-17)

- Given an area that touches each edge of the frame.
- When the test renderer makes a PNG with that area.
- Then the whole rectangle is inside the picture and outside the frame.

Not used: EVID-18, a fallback for a machine without a font of the system; the font comes from the
crates since the draft of 2026-12-10.
