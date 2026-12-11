---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-pictures.md"
next: "visual-evidence-perception.md"
level: "the scenarios with snapshots, the files of the snapshots, their update, and the comments that show them"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. The IDs are proposals until the review."
---

# Visual evidence: the snapshots

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md), what the reviewer sees
and the architecturally significant requirements; [The pictures](visual-evidence-pictures.md); and
[Perception](visual-evidence-perception.md).

## The scenarios

A scenario is a test that gives raw input to the view of zendo, as the screen tests do today, and
keeps its frames in a snapshot. Each panel has one scenario, and each main edge case of a panel has
one more, for example an empty list, a long line or a small terminal (User, 2026-12-10). The
committed test stays text based: the snapshot is text, and only the workflow draws pictures of it.

## The files

A snapshot is the text file `tests/snapshots/<scenario>.frames`: the size, the cells with their
symbols and styles, and the cursor of each frame, and for a perception test the time between two
frames. A scenario fixes all that its frames depend on: a root folder in place of its temp folder,
the test time of the view (VIEW-2, VIEW-8), the size of the terminal and the theme Ink. The width of
a character comes from the version of `unicode-width` in `Cargo.lock`. So the frames are the same
on each run and on each machine.

## The comments

The step of the workflow of a pull request lists the snapshots that differ between the merge base
with `main` and the pull request, draws each one before and after, and attaches the pictures with
`.githooks/evidence-comment.sh`. A run after a new push posts only the pictures whose content no comment
holds yet, so a snapshot that changes again shows again.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-30 | Ubiquitous | The scenarios with snapshots shall be one for each panel and one for each main edge case of a panel. | User, 2026-12-10 |
| EVID-32 | Unwanted   | If a pull request changes more than 20 snapshots, then the workflow shall attach the pictures of 20 of them and shall list the names of the others. | User, 2026-12-10 |
| EVID-33 | Event      | When a snapshot is new in the pull request, the workflow shall attach only its picture after; when the pull request deletes it, only its picture before. | Design |
| EVID-5  | Ubiquitous | The workflow and the agent shall attach at most 4 pictures in one comment, and shall attach the same content of a picture to the pull request once. | User, 2026-12-10 |
| EVID-21 | Ubiquitous | The workflow and the agent shall attach the pictures before and after of one snapshot and one file type to one comment, the picture before first. | User, 2026-12-10 |
| EVID-34 | Ubiquitous | The workflow shall take the picture before only from the snapshot at the merge base of the pull request with `main`, never from a run of the code of the pull request. | User, 2026-12-10 |
| EVID-40 | Unwanted   | If two branches change one snapshot, then git shall not merge the lines of the snapshot, so that the branch that merges second writes the snapshot again with `ZENDO_UPDATE_SNAPSHOTS=1`. | Design |

### Tests

**`the_evidence_comments_hold_at_most_four_pictures`** (unit test; verifies EVID-5)

- Given a folder with seven pictures, one with a space in its name, a text file, and a fake `gh`.
- When `.githooks/evidence-comment.sh` runs for a pull request.
- Then `gh` gets two comments with 4 and 3 attachments, each picture once, and no text file.

**`a_second_run_posts_no_picture_again`** (unit test; verifies EVID-5)

- Given pictures that a run of the script posted, one with the extension in capitals.
- When the script runs again, then runs after a change of one picture after and after one new
  picture.
- Then the second run posts nothing; the third posts the changed pair again and the new picture
  alone (also `a_new_picture_after_is_posted_again`, `a_new_picture_alone_is_the_only_post`).

**`a_scenario_gets_one_comment_before_and_after`** (unit test; verifies EVID-21)

- Given the pictures `menu-before.png`, `menu-after.png`, `menu-after.gif`, `new tab-after.gif`
  and `tab-before.gif`.
- When `.githooks/evidence-comment.sh` runs.
- Then one comment holds `menu-before.png` and then `menu-after.png`, and each other picture comes
  alone.

**`twenty_snapshots_at_most`** (unit test; verifies EVID-32)

- Given a branch that changes 25 snapshots.
- When the step of the workflow runs.
- Then it attaches the pictures of 20 snapshots and names the other 5 in the comment.

**`two_branches_do_not_merge_a_snapshot`** (unit test; verifies EVID-40)

- Given two branches that change different lines of one snapshot.
- When the second branch merges.
- Then git reports a conflict in the snapshot.

**`the_picture_before_comes_from_main`** (unit test; verifies EVID-33, EVID-34)

- Given a branch behind `main` that changes the code of a panel and its snapshot, adds a snapshot
  and deletes one.
- When the step of the workflow runs.
- Then the picture before of the changed snapshot is the snapshot at the merge base, no snapshot
  that only `main` changed shows, the new snapshot has only a picture after, and the deleted one
  only a picture before.
