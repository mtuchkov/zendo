---
status: "draft"
date: "2026-12-10"
parent: "tea-architecture.md"
version: "0.144.35"
spec: "../zendo/visual-evidence.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. EVID-20 is a proposal until the review."
---

# Milestone: visual evidence, the comments before the renderer

The rule and the workflow of [Visual evidence](../zendo/visual-evidence.md) come first: the script
that attaches the pictures to comments, and the fix job of the investigation that asks for them.
The test renderer comes in a later milestone, after the review of the specification.

## Scope

In scope: EVID-5, EVID-19 and EVID-21, the script `.githooks/evidence-comment.sh` and the step of
the investigation that runs it; of EVID-23, the file `tests/evidence_scratch.rs` that git ignores
and that the checks of `tests/` do not read.

Out of scope: the test renderer, EVID-1 to EVID-4, EVID-6 to EVID-17, EVID-22, the rest of EVID-23,
and EVID-24 to EVID-26, in the milestone after the review of the specification.

## Temporary behavior

Until the test renderer is in the code, no test makes a picture. The step of the investigation finds
no picture and posts no comment.

| ID      | Pattern | Requirement | Source |
| ------- | ------- | ----------- | ------ |
| EVID-20 | State   | While the code has no test renderer, the agent shall write no evidence test and shall describe a change of the screen in words in the pull request, in place of the pictures of the rule Visual evidence of `AGENTS.md`. | User, 2026-12-10 |

## Acceptance

The milestone is accepted when these acceptance tests of the specification pass:
`the_evidence_comments_hold_at_most_four_pictures`, `the_fix_asks_for_pictures_before_and_after`
and `a_scenario_gets_one_comment_before_and_after`. In addition: `no_picture_posts_no_comment` and
`an_old_gh_posts_nothing_and_names_the_version` pass (EVID-5), and
`the_fix_asks_for_pictures_before_and_after` finds the request for words in the prompt (EVID-20);
`the_evidence_test_file_stays_out_of_git`, `the_check_reads_the_tests_but_not_the_evidence_scratch`
and `the_check_of_the_writes_skips_the_evidence_scratch` pass (EVID-23).
That test names EVID-20 in words only: `tests/traceability.rs` reads the IDs of `docs/zendo`, not
of the milestones.

## Open items

| Open item | Affected | Needed from |
| --------- | -------- | ----------- |
| The runner of GitHub has `gh` 2.99.0 or newer. Default: with an older one, the step fails with the version in its log, and the investigation goes on. | EVID-5 | The first investigation with pictures |
