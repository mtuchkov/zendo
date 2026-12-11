---
status: "draft"
revision: "2"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence.md"
next: "visual-evidence-snapshots.md"
level: "what one picture of the test renderer holds: the cells, the font, the marks, the limits"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. The IDs are proposals until the review. Revision 2: the pictures come from snapshots; the rectangle marks the cells that changed; a GIF keeps the times of its perception test."
---

# Visual evidence: the pictures

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md), what the reviewer
sees and the architecturally significant requirements;
[The snapshots](visual-evidence-snapshots.md); [Perception](visual-evidence-perception.md); and
[The guidelines](visual-evidence-guidelines.md).

## A picture

A picture shows the cells of a snapshot as the terminal shows them, in the theme Ink, on a margin
of at least one cell around the frame. A red rectangle marks the cells that differ between the
picture before and the picture after (EVID-16). The margin lets a rectangle at the edge of the
frame fit in the picture (User, 2026-12-10). A PNG holds one frame; a GIF holds the frames of a
perception test with their times.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-16 | Event      | When the test renderer draws the pictures before and after of one snapshot, the test renderer shall draw a red rectangle around the cells that differ, at least one cell outside them on each side, and shall cover no cell that differs. | User, 2026-12-10 |
| EVID-7  | Ubiquitous | The test renderer shall draw each cell with its symbol, its foreground, its background and the modifiers bold, italic, dim, underlined, crossed out and reversed, and shall draw the cursor where the backend shows it. | User, 2026-12-10 |
| EVID-8  | Ubiquitous | The test renderer shall draw a character of two cells across both cells. | User, 2026-12-10 |
| EVID-9  | Unwanted   | If the font has no glyph for a symbol, then the test renderer shall draw a placeholder of the width of the cells of the symbol. | User, 2026-12-10 |
| EVID-10 | Ubiquitous | The test renderer shall take its font only from a dev-dependency crate that carries a free monospace font with its license, never from the system, and the repository shall hold no font file. | User, 2026-12-10; FONT-1 |
| EVID-11 | Ubiquitous | The test renderer shall draw each picture in the theme Ink. | User, 2026-12-10 |
| EVID-12 | Event      | When the test renderer draws one frame, the test renderer shall write one PNG of at most 300 KB, where the frame without the margin of EVID-17 is at most 1600 px wide. | User, 2026-12-10 |
| EVID-13 | Event      | When the test renderer draws the frames of a perception test, the test renderer shall write one GIF of the width of EVID-12, of at most 2 MB and 15 s, with the time of each frame from the snapshot, and shall add each frame that is equal to the frame before it to the time of that frame. | User, 2026-12-10 |
| EVID-14 | Event      | When the test renderer makes a GIF, the test renderer shall take its palette from the colors of the frames, with the colors of the theme and the red of the rectangle first. | User, 2026-12-10 |
| EVID-15 | Unwanted   | If a frame is larger than 200 × 60 cells, or a picture is over its limit, then the test renderer shall fail the test and shall write no file. | Design |
| EVID-17 | Ubiquitous | The test renderer shall add a margin of at least one cell around the frame, so that the rectangle of an area at the edge of the frame fits in the picture. | User, 2026-12-10 |

### Tests

**`a_red_rectangle_frames_the_change`** (unit test; verifies EVID-16)

- Given two snapshots of 20 × 5 cells that differ in 4 × 2 cells in the top left corner.
- When the test renderer draws the pictures before and after.
- Then the rectangle is red and lies outside the cells that differ, and each pixel of those cells
  is the same as in the picture without the rectangle.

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

**`the_margin_holds_a_rectangle_at_the_edge`** (unit test; verifies EVID-17)

- Given an area that touches each edge of the frame.
- When the test renderer makes a PNG with that area.
- Then the whole rectangle is inside the picture and outside the frame.

Not used: EVID-18, a fallback for a machine without a font of the system; the font comes from the
crates since the draft of 2026-12-10.
