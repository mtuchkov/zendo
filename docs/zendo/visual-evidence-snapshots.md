---
status: "implemented"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-pictures.md"
next: "visual-evidence-perception.md"
level: "the scenarios with snapshots, the files of the snapshots, their update, and the comments that show them"
note: "From issue #122 and the answers of the user on 2026-12-10. Revised on 2026-12-11 after the boyscout review, with no change of a requirement: the wording of the scenarios and of the acceptance tests."
---

# Visual evidence: the snapshots

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md), what the reviewer sees
and the architecturally significant requirements; [The pictures](visual-evidence-pictures.md);
[Perception](visual-evidence-perception.md); and [The guidelines](visual-evidence-guidelines.md).

## The scenarios

A scenario is a test that gives keys and events to the core of zendo as messages, as the screen
tests do today, and keeps the frames that the view draws in a snapshot. Each panel has one scenario,
and each main edge case of a panel has one more, for example an empty list, a long line or a small
terminal (User, 2026-12-10). The committed test stays text based: the snapshot is text, and only the
workflow draws pictures of it.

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
`.githooks/evidence-comment.sh`. A run after a new push posts a picture again only when its content
differs from the newest comment with it, so a snapshot that changes again shows again. A quote of
an old comment is no mark, a mark matches the whole name, and a name with `-->` is skipped. Each
picture after joins one pair at most, in the case of its picture before when it can.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| EVID-30 | Ubiquitous | The scenarios with snapshots shall be one for each panel and one for each main edge case of a panel. | User, 2026-12-10 |
| EVID-32 | Unwanted   | If a pull request changes more than 20 snapshots, then the workflow shall attach the pictures of 20 of them and shall list the names of the others. | User, 2026-12-10 |
| EVID-33 | Event      | When a snapshot is new in the pull request, the workflow shall attach only its picture after; when the pull request deletes it, only its picture before. | Design |
| EVID-5  | Ubiquitous | The workflow and the agent shall attach at most 4 pictures in one comment, and shall attach a picture again only when its content differs from the newest comment with it, or when the other picture of its pair changed (EVID-21). | User, 2026-12-10 |
| EVID-21 | Ubiquitous | The workflow and the agent shall attach the pictures before and after of one snapshot and one file type to one comment, the picture before first. | User, 2026-12-10 |
| EVID-34 | Ubiquitous | The workflow shall take the picture before only from the snapshot at the merge base of the pull request with `main`, never from a run of the code of the pull request. | User, 2026-12-10 |
| EVID-40 | Unwanted   | If two branches change one snapshot, then the merge of the second branch shall stop at a conflict in the snapshot, so that the branch writes the snapshot again with `ZENDO_UPDATE_SNAPSHOTS=1`. | Design |

### Tests

**`the_evidence_comments_hold_at_most_four_pictures`** (unit test; verifies EVID-5)

- Given a folder with seven pictures, one with a space in its name, a text file, and a fake `gh`.
- When `.githooks/evidence-comment.sh` runs for a pull request.
- Then `gh` gets two comments with 4 and 3 attachments, each picture once, and no text file.

**`a_second_run_posts_no_picture_again`** (unit test; verifies EVID-5)

- Given pictures that a run of the script posted, one with the extension in capitals.
- When the script runs again.
- Then it posts nothing.

**`a_new_picture_after_is_posted_again`**, **`a_new_picture_alone_is_the_only_post`** and
**`a_picture_back_to_an_earlier_content_is_posted_again`** (unit tests; verify EVID-5)

- Given posted pictures.
- When a picture after changes, a new picture comes, or a picture goes back to an earlier content.
- Then the script posts the changed pair, the new picture alone, or the picture again.

**`a_scenario_gets_one_comment_before_and_after`** (unit test; verifies EVID-21)

- Given the pictures `menu-before.png`, `menu-after.png`, `menu-after.gif`, `new tab-after.gif`
  and `tab-before.gif`.
- When `.githooks/evidence-comment.sh` runs.
- Then one comment holds `menu-before.png` and then `menu-after.png`, and each other picture comes
  alone.

**`a_quoted_mark_does_not_count`**, **`a_stage_word_inside_a_name_does_not_pair`** and
**`a_name_that_ends_a_comment_is_skipped`** (unit tests; verify EVID-5, EVID-21)

- Given a reply that quotes a mark, a name with `-before.` inside, a pair with `.PNG` and `.png`,
  and a name with `-->`.
- When the script runs.
- Then the quote posts nothing, the inner word pairs nothing, the pair comes in one comment, and
  the name with `-->` is skipped with a message.

**`a_mark_matches_its_whole_name`**, **`each_picture_after_goes_into_one_pair`**,
**`a_second_picture_after_of_another_case_comes_alone`**,
**`a_folder_of_skipped_names_needs_no_gh`**, **`an_arrow_in_another_file_is_no_warning`**,
**`a_stage_word_in_capitals_pairs_with_its_like`**,
**`a_stage_word_in_title_case_pairs_with_its_like`** and
**`pictures_after_alone_come_before_the_others`** (unit tests; verify EVID-5, EVID-21)

- Given `a.png` beside `a.png x.png`, two pictures before for one picture after, pictures in two
  cases, and names with `-->`.
- When the script runs, two times.
- Then no picture is posted twice, each picture after is in one pair, and only a picture with
  `-->` is named as skipped.

**`twenty_snapshots_at_most`** (unit test; verifies EVID-32)

- Given a branch that changes 25 snapshots.
- When the step of the workflow runs.
- Then it attaches the pictures of 20 snapshots and names the other 5 in the comment.

**`two_branches_do_not_merge_a_snapshot`** (unit test; verifies EVID-40)

- Given two branches that change different lines of one snapshot.
- When the second branch merges.
- Then git reports a conflict in the snapshot.

**`the_picture_before_comes_from_the_merge_base`** (unit test; verifies EVID-33, EVID-34)

- Given a branch behind `main` that changes the code of a panel and its snapshot, adds a snapshot
  and deletes one.
- When the step of the workflow runs.
- Then the picture before of the changed snapshot is the snapshot at the merge base, no snapshot
  that only `main` changed shows, the new snapshot has only a picture after, and the deleted one
  only a picture before.
