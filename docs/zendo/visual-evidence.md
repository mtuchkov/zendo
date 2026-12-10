---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
next: "visual-evidence-pictures.md"
level: "what a reviewer of a change of the screen sees, and the responsibilities of the test renderer and the investigation"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. The IDs EVID-1 to EVID-26 are proposals until the review; EVID-18 is not used; EVID-20 is in the milestone visual-evidence."
---

# Visual evidence

Parent: [zendo](zendo.md). Siblings: [The pictures](visual-evidence-pictures.md), the detailed
rules of a picture, and [The evidence tests](visual-evidence-tests.md). The view is a function of
the model and of `now` ([The view](internals/view.md), VIEW-2, VIEW-8), so a test makes the same
frames each time.

## What the reviewer sees

An issue or a pull request about a change of the screen has pictures of the screen in a comment: a
PNG of one frame, or a GIF of the steps of a scenario, before the change and after it. A red
rectangle marks the area that shows the change, with a margin, so the change itself stays visible.
A test makes the pictures from test data in its own folder. They are attachments of the comment.
The repository is public, so the pictures hold only test data (User, 2026-12-10).

## Design

- Design: the test renderer is test code. It draws the buffer and the cursor of the test backend of
  ratatui, which the screen tests use already. Its crates are dev-dependencies (User, 2026-12-10).
- Design: zendo needs no utility (`AGENTS.md`): the renderer reads the font file itself and starts
  no program.
- Design: the font comes with the crates of the tests, so each machine has the same font and the
  pictures of two machines can be compared (User, 2026-12-10). A font of the system differs from
  machine to machine. The repository holds no font file, so FONT-1 of [Fonts](fonts.md) stays valid.
- Design: a scenario uses a fixed root folder in place of the temp folder, so no path of the
  machine shows on the screen.
- Design: "before" is the scenario on `main`, "after" is the same scenario on the change.
- Design: GitHub has no store of files for a repository. The pictures are attachments of comments,
  which `gh` 2.99.0 and newer uploads with `--attach`; no branch holds them (User, 2026-12-10).
  `.githooks/evidence-comment.sh` attaches them for the workflow and for each agent.

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-1  | Ubiquitous | The test renderer shall make a picture of a frame of the test backend with no terminal, no display, no network and no program outside the tests of zendo and their crates. | User, 2026-12-10 |
| EVID-2  | Ubiquitous | The test renderer and its crates shall be reachable only from test code and shall add nothing to the binary of zendo. | User, 2026-12-10 |
| EVID-3  | Ubiquitous | The same frames and the same cursor shall give the same bytes of the picture on every machine. | User, 2026-12-10; VIEW-2 |
| EVID-4  | Ubiquitous | The test renderer shall write a picture only into the folder of the test or into the folder that `ZENDO_EVIDENCE_DIR` names, and never into the working tree. | User, 2026-12-10 |
| EVID-5  | Event      | When an investigation makes pictures, the workflow shall attach them to comments on the issue and on the pull request of the fix, at most 4 pictures in one comment. | User, 2026-12-10 |
| EVID-6  | Ubiquitous | The pictures shall show only test data: no path, user name or file of the machine that runs the test. | User, 2026-12-10 |
| EVID-16 | Optional   | Where a test names the area that shows the change, the test renderer shall draw a red rectangle around the area, at least one cell outside it on each side, and shall not cover a cell of the area. | User, 2026-12-10 |
| EVID-19 | Event      | When the fix of an investigation changes what the screen shows, the investigation shall save the pictures of the scenario on `main` and on the fix. | User, 2026-12-10 |

### Acceptance tests

**`a_frame_renders_without_a_terminal`** (unit test; verifies EVID-1, EVID-3)

- Given a frame of 80 × 24 cells on the test backend, with colors, modifiers and a visible cursor.
- When the test renderer makes a PNG of it two times.
- Then each file is a valid PNG, and both have the checksum that the test holds, on every machine.

**`the_renderer_is_test_code_only`** (source check; verifies EVID-2)

- Given `Cargo.toml` and the source code of zendo.
- When the test reads them.
- Then the image and font crates are only dev-dependencies, and no code outside the tests uses the
  renderer.

**`a_picture_goes_to_the_test_folder`** (unit test; verifies EVID-4)

- Given a test folder and no folder from the environment.
- When a test saves a PNG and a GIF.
- Then both files are in the test folder, and the working tree has no new file.

**`a_scenario_picture_holds_no_machine_path`** (unit test; verifies EVID-6)

- Given a scenario on a fixed root folder, in a temp folder of the test.
- When the test saves its frames.
- Then no frame holds the path of the temp folder, the home folder or the user name.

**`a_red_rectangle_frames_the_change`** (unit test; verifies EVID-16)

- Given a frame of 20 × 5 cells and an area of 4 × 2 cells in its top left corner.
- When the test renderer makes a PNG with that area.
- Then the rectangle is red and lies outside the cells of the area, and each pixel of the area is
  the same as in the PNG without the area.

**`the_evidence_comments_hold_at_most_four_pictures`** (unit test; verifies EVID-5)

- Given a folder with seven pictures, one with a space in its name, a text file, and a fake `gh`.
- When `.githooks/evidence-comment.sh` runs for a pull request.
- Then `gh` gets two comments with 4 and 3 attachments, each picture once, and no text file.

**`the_fix_asks_for_pictures_before_and_after`** (source check; verifies EVID-19, EVID-5)

- Given `.github/workflows/investigate.yml`.
- When the test reads it.
- Then the prompt asks for an evidence test, run by name once on `main` before any change of the
  code and once on the fix, not committed; the step after it attaches the pictures to the issue
  and to the open pull request, and its failure does not fail the investigation.

**Evidence on a real issue** (GitHub check; verifies EVID-5, EVID-19)

- Given a Bug whose fix changes the screen.
- When the investigation runs.
- Then the issue and the pull request show the pictures in comments.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| None. | | |
