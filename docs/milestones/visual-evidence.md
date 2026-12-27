---
status: "approved"
approved: "2026-12-10"
date: "2026-12-10"
parent: "tea-architecture.md"
version: "0.150.9"
spec: "../zendo/visual-evidence.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "From issue #122 and the answers of the user on 2026-12-10. Revised on 2026-12-10: snapshots replace the evidence tests. Revised on 2026-12-11 after the boyscout review: EVID-31 moves out of scope, because no snapshot exists here to check, and the acceptance of the fix prompt names the rule of AGENTS.md, not EVID-31. Revised on 2026-12-11: the open item of the time of the snapshot tests is closed by the Measurement of the next milestone. Revised on 2026-12-11: the open item of `gh` is closed by the first run of the workflow. Revised on 2026-12-11: a second workflow attaches the pictures."
---

# Milestone: visual evidence, the comments before the snapshots

The rules of [Visual evidence](../zendo/visual-evidence.md) and the script that attaches pictures to
comments come first. The snapshot tests, the test renderer and the step of the workflow of a pull
request come in the [next milestone](visual-evidence-snapshots.md).

## Scope

In scope: EVID-5 and EVID-21, the script `.githooks/evidence-comment.sh`; the rule Visual
evidence of `AGENTS.md`, also in the prompt of the fix of an investigation.

Out of scope: the snapshot tests, the test renderer, the step of the workflow of a pull request and
the perception tests: EVID-1 to EVID-4, EVID-6 to EVID-17 and EVID-27 to EVID-43, in a later
milestone.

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
`pictures_after_alone_come_before_the_others`, `a_scenario_gets_one_comment_before_and_after`,
`no_picture_posts_no_comment`, `an_old_gh_posts_nothing_and_names_the_version` (EVID-5, EVID-21),
and `the_fix_updates_the_snapshots_it_means_to_change` (the rule Visual evidence of `AGENTS.md` in
the prompt of the fix, and the request for words of EVID-20). That test names EVID-20 in words only:
`crates/zendo-checks/tests/governance/traceability.rs` reads the IDs of `docs/zendo`, not of the milestones.

## Open items

| Open item | Affected | Needed from |
| --------- | -------- | ----------- |
| Is the cost of GIF snapshots small enough to use them for more than perception tests? | EVID-35 | A measurement on the first perception tests |

The time of the snapshot tests is answered: about 5 % of a full run, so each pull request runs
them all (the Measurement of the [next milestone](visual-evidence-snapshots.md)). The question of
`gh` is answered there too: the runner has `gh` 2.106.0, and a second workflow attaches the
pictures from `main` with the token of the owner, because the token of a pull request cannot.
