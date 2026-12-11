---
status: "draft"
date: "2026-12-10"
parent: "tea-architecture.md"
version: "0.145.25"
spec: "../zendo/visual-evidence.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. EVID-20 is a proposal until the review. Revised on 2026-12-10: snapshots replace the evidence tests."
---

# Milestone: visual evidence, the comments before the snapshots

The rules of [Visual evidence](../zendo/visual-evidence.md) and the script that attaches pictures to
comments come first. The snapshot tests, the test renderer and the step of the workflow of a pull
request come in a later milestone, after the review of the specification.

## Scope

In scope: EVID-5 and EVID-21, the script `.githooks/evidence-comment.sh`; EVID-31 in the prompt
of the fix of an investigation; the rule Visual evidence of `AGENTS.md`.

Out of scope: the snapshot tests, the test renderer, the step of the workflow of a pull request and
the perception tests: EVID-1 to EVID-4, EVID-6 to EVID-17, EVID-27 to EVID-30 and EVID-32 to
EVID-43, in the milestone after the review of the specification.

## Temporary behavior

Until the snapshot tests are in the code, a change of the screen has no picture.

| ID      | Pattern | Requirement | Source |
| ------- | ------- | ----------- | ------ |
| EVID-20 | State   | While the code has no snapshot tests, the agent shall describe a change of the screen in words in the pull request, in place of the pictures of the rule Visual evidence of `AGENTS.md`. | User, 2026-12-10 |

## Acceptance

The milestone is accepted when these tests pass: `the_evidence_comments_hold_at_most_four_pictures`,
`a_second_run_posts_no_picture_again`, `a_new_picture_after_is_posted_again`,
`a_new_picture_alone_is_the_only_post`, `a_picture_back_to_an_earlier_content_is_posted_again`,
`a_quoted_mark_does_not_count`, `a_stage_word_inside_a_name_does_not_pair`,
`a_name_that_ends_a_comment_is_skipped`, `a_mark_matches_its_whole_name`,
`each_picture_after_goes_into_one_pair`, `a_second_picture_after_of_another_case_comes_alone`,
`a_folder_of_skipped_names_needs_no_gh`, `an_arrow_in_another_file_is_no_warning`,
`a_stage_word_in_capitals_pairs_with_its_like`, `a_stage_word_in_title_case_pairs_with_its_like`,
`pictures_after_alone_come_before_the_others`,
`a_scenario_gets_one_comment_before_and_after`,
`no_picture_posts_no_comment`, `an_old_gh_posts_nothing_and_names_the_version` (EVID-5, EVID-21),
and `the_fix_updates_the_snapshots_it_means_to_change` (EVID-31, and the request for words of
EVID-20). That test names EVID-20 in words only: `tests/traceability.rs` reads the IDs of
`docs/zendo`, not of the milestones.

## Open items

| Open item | Affected | Needed from |
| --------- | -------- | ----------- |
| How much time do the snapshot tests add to `cargo nextest run`? Default: if the full set adds more than 20 %, a pull request runs the snapshots of the panels that it changes, and a job runs all of them each night. | EVID-27 | The milestone of the snapshot tests |
| Is the cost of GIF snapshots small enough to use them for more than perception tests? | EVID-35 | A measurement on the first perception tests |
| The runner of GitHub has `gh` 2.99.0 or newer. | EVID-5 | The first pull request with pictures |
| Has zendo a setting that stops its spinners and pulses? Without it, a spinner of more than 5 s beside text fails EVID-43. | EVID-43 | The milestone of the perception tests |
