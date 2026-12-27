---
status: "approved"
approved: "2026-12-10"
revision: "2"
date: "2026-12-10"
parent: "zendo.md"
next: "visual-evidence-pictures.md"
level: "what a reviewer of a change of the screen sees, and the responsibilities of the snapshots, the test renderer, the workflow and the critic"
note: "From issue #122 and the answers of the user on 2026-12-10. The user approved EVID-45 on 2026-12-11. EVID-18 is not used; EVID-20 is in the milestone visual-evidence. Revision 2: the snapshots of the scenarios replace the evidence tests (User, 2026-12-10). Revised on 2026-12-11 after the boyscout review, with no change of a requirement: the acceptance test of the fix prompt verifies the rule of AGENTS.md, not EVID-31, and the snapshot test runs its update in a child process. Revised again on 2026-12-11 with no change of a requirement: a second workflow attaches the pictures (User, 2026-12-11)."
---

# Visual evidence

Parent: [zendo](zendo.md). Siblings: [The pictures](visual-evidence-pictures.md), what one picture
holds; [The snapshots](visual-evidence-snapshots.md), the scenarios and their files;
[Perception](visual-evidence-perception.md), the tests of what the user can notice in time; and
[The guidelines](visual-evidence-guidelines.md), their research.

## What the reviewer sees

A pull request that changes the screen has a comment with a picture of each changed scenario before
the change and after it: a PNG of a frame, or a GIF of a perception test. A red rectangle with a
margin marks the cells that changed, so the change itself stays visible. The pictures are
attachments of the comment, and they show only test data, because the repository is public (User,
2026-12-10).

## Design

- Design: each screen scenario has a snapshot in git: a text file of its frames. Its test compares
  the frames of the code with the snapshot, so a change of the screen that nobody meant fails the
  test. A run with `ZENDO_UPDATE_SNAPSHOTS=1` writes the new snapshot (User, 2026-12-10).
- Design: "before" is the snapshot on `main` where the pull request starts (the merge base),
  "after" is the snapshot of the pull request. The snapshot before never changes during the pull
  request, and it is the snapshot after of the change that wrote it (User, 2026-12-10).
- Design: the pictures show each change to the reviewer, and a critic checks that each changed
  snapshot follows from the change of the code (User, 2026-12-10).
- Design: the test renderer is test code: it draws the cells of a snapshot. Its crates are
  dev-dependencies, and it reads its font from them, so each machine draws the same picture. The
  repository holds no font file, so FONT-1 of [Fonts](fonts.md) stays valid (User, 2026-12-10).
- Design: GitHub has no store of files for a repository. `gh` 2.99.0 and newer attaches the
  pictures to comments with `--attach`; `.githooks/evidence-comment.sh` does it (User, 2026-12-10).

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-1  | Ubiquitous | The test renderer shall make a picture of a snapshot with no terminal, no display, no network and no program outside the tests of zendo and their crates. | User, 2026-12-10 |
| EVID-2  | Ubiquitous | The test renderer and its crates shall be reachable only from test code and shall add nothing to the binary of zendo. | User, 2026-12-10 |
| EVID-3  | Ubiquitous | The same snapshot shall give the same bytes of the picture on every machine. | User, 2026-12-10; VIEW-2 |
| EVID-4  | Ubiquitous | The test renderer shall write a picture only into a folder outside the working tree that its caller names. | User, 2026-12-10 |
| EVID-6  | Ubiquitous | The snapshots and the pictures shall show only test data: no path, user name or file of the machine that runs the test. | User, 2026-12-10 |
| EVID-27 | Ubiquitous | The test of a screen scenario shall compare the frames that the code makes with the snapshot of the scenario in git. | User, 2026-12-10 |
| EVID-28 | Unwanted   | If the frames of a scenario differ from its snapshot, then the test shall fail, unless `ZENDO_UPDATE_SNAPSHOTS=1` asks it to write the new snapshot. | User, 2026-12-10 |
| EVID-29 | Event      | When a pull request changes snapshots, the workflow shall attach to it a picture of each changed snapshot at the merge base with `main` and in the pull request, within the limits of EVID-32 and EVID-33. | User, 2026-12-10 |
| EVID-45 | Unwanted   | If the pull request comes from a fork, then the workflow shall draw the pictures and attach none, with a notice that it attaches none, because the token of a fork only reads. | User, 2026-12-11 |
| EVID-31 | Event      | When a critic reviews a change that changes snapshots, the critic shall check that each changed snapshot follows from the change of the code. | User, 2026-12-10 |

Retired in revision 2: EVID-19, EVID-22 to EVID-26 (the evidence tests that ran on `main` and on
the change, replaced by the snapshots).

### Acceptance tests

**`a_frame_renders_without_a_terminal`** (unit test; verifies EVID-1, EVID-3)

- Given a snapshot of 80 × 24 cells with colors, modifiers and a visible cursor.
- When the test renderer makes a PNG of it two times.
- Then each file is a valid PNG, and both have the checksum that the test holds, on every machine.

**`the_renderer_is_test_code_only`** (source check; verifies EVID-2)

- Given `Cargo.toml` and the source code of zendo.
- When the test reads them.
- Then the image and font crates are only dev-dependencies, and no code outside the tests uses the
  renderer.

**`a_picture_goes_to_the_named_folder`** (unit test; verifies EVID-4)

- Given a folder of the test.
- When the renderer makes a PNG and a GIF into it.
- Then both files are in that folder, and the working tree has no new file.

**`a_snapshot_holds_no_machine_path`** (unit test; verifies EVID-6)

- Given a scenario on a fixed root folder, in a temp folder of the test.
- When the test writes its snapshot.
- Then the snapshot holds no path of the temp folder, the home folder or the user name.

**`a_changed_frame_fails_its_snapshot`** (unit test; verifies EVID-27, EVID-28)

- Given a scenario and its snapshot, and a change of one cell of the frame.
- When the test runs in a child process, and then in a child process with
  `ZENDO_UPDATE_SNAPSHOTS=1` in its environment.
- Then the first run fails and names the scenario; the second run passes and writes the snapshot.

**`the_pull_request_shows_its_changed_snapshots`** (unit test; verifies EVID-29)

- Given a repository where a branch changes one snapshot, adds one and deletes one.
- When the step of the workflow runs.
- Then it attaches before and after of the changed snapshot, only after of the new one, and only
  before of the deleted one.

**`the_workflow_draws_and_attaches_the_changed_snapshots`** (source check; verifies EVID-29,
EVID-45)

- Given `.github/workflows/evidence.yml` and `.github/workflows/evidence-attach.yml`.
- When the test reads them.
- Then the first draws the changed snapshots with a token that only reads, the second attaches
  them from `main` without the code of the pull request, and none is attached for a fork.

**A critic on a real pull request** (review check; verifies EVID-31)

- Given a pull request that changes a snapshot that its change of the code does not explain.
- When a critic reviews it.
- Then the review names that snapshot as a finding.
