---
status: "completed"
date: "2026-12-23"
scope: "067d882e (fixes R-2 of critic-363-agent-3), the description of PR #430 (R-1 of critic-363-agent-3), and a last look at refactor/pillars-codenav..067d882e against rounds 1 to 3, #363 step 2, the Agent pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the fixes of round 3 of the Agent move (#363 step 2)

This review covers commit `067d882e`, which fixes R-2 of round 3 (three comments of the door check
now name `pub(self)` among the private parts), and the description of PR #430, which fixes R-1 of
round 3. Both fixes are correct, and the commit changes nothing else in the code. Every finding of
rounds 1 to 3 is fixed or deferred with an accurate handoff line. Verdict: **ACCEPT**. No new
findings.

## Scope

Reviewed:

- `git show 067d882e`: the three comments of `tests/governance/core_update/doors.rs` (the `home`
  field at `:22-24`, the comment in `of_the_files` at `:40-43`, the doc of `of_in` at `:73-74`),
  checked against `pillars::parts` and `outside` (`tests/governance/pillars.rs:91-123`),
  `at_home` (`doors.rs:53-58`) and `Doors::open` (`doors.rs:184-193`).
  - `parts` takes the modules for which `outside` is false: `Inherited` and
    `Restricted(self)`. "no visibility or `pub(self)`" matches it, and the wording matches the
    doc of `pillars::parts`.
  - No added line is over 100 columns. The five lines of `doors.rs` over 100 columns
    (`:119`, `:269`, `:270`, `:297`, `:356`) come from the base `7fbce9b1`.
  - The commit also adds `.agents/handoffs/fix-graph-parent-reads/critic-363-agent-3.md`. It is
    byte for byte the report of round 3 (`/tmp/critic-363-agent-3.md`). The commit message does
    not name it, unlike the separate `docs(handoff)` commits of rounds 1 and 2. This is a handoff
    file that the last commit of the work deletes, so I raise no finding.
  - `.githooks/commit-msg` passes on the message, and the message has no AI attribution. The
    version stays `0.165.118`, as for the whole range (round 2 checked the rule: only a release
    commit changes the version).
- `gh pr view 430` at head `067d882e` (draft, base `refactor/pillars-codenav`):
  - A new bullet, "The door check (COMP-11) counts by the private parts of a group", says that a
    `pub(super)` method or free function stays inside the parent only in a private part (a
    module declared with no visibility or `pub(self)`). It says that in the group's `mod.rs` and
    in a child component's file it is a door. It calls the rule stricter for a free function in
    those two places and milder for a method in a private part, which counted at any visibility
    before. All of this matches the diff of `doors.rs` against the base: the old `home` was
    `folder == file.parent()`, and the old method rule was `!Inherited`.
  - Tests: "two new tests" for the parent fix (`a_parent_in_a_pillar_is_no_component`,
    `a_parent_in_a_pillar_stays_out_of_the_components`) and "one new test pins the rule"
    (`only_a_private_part_of_the_group_is_home`). That makes three, which is correct.
  - "`parent_doors` stays 3 with the same entries" agrees with round 2, which listed them.
  - The `image_said` rationale (round 1, R-3) is in the description.
  - The "Checks" line no longer names an old head.
- The PR range `refactor/pillars-codenav..067d882e` (7 commits): the `doors.rs` diff against the
  base, the handoff diff (`.agents/handoffs/fix-graph-parent-reads.md:195-211`), and the reports
  of rounds 1 to 3, to check the outcome of each finding.

Not reviewed: I ran no cargo, as the brief says. The claim "Full check of the head" in the
description is the implementer's. The last commit changes only comments and a Markdown file, so
it cannot change the results of clippy, nextest or fmt. Rounds 1 to 3 covered the rename mapping,
the visibility, the graph diff and the mutants of the door rule, and I did not redo them.

## Findings of rounds 1 to 3

| Round | ID | Severity | Finding | Outcome | Evidence |
| ----- | -- | -------- | ------- | ------- | -------- |
| 1 | R-1 | low | A `pub(super)` method in a home module counted as a door, but a free function did not | fixed | `2bb2406f`: `visit_impl_item_fn` uses `self.open`. Round 2 killed mutant M2 |
| 1 | R-2 | low | `home` covered the files of the children of the pillar | fixed | `2bb2406f`: `at_home` needs a stem in `pillars::parts`. Round 2 killed mutant M1 |
| 1 | R-3 | low | Why `image_said` stays in `mod.rs` was only in the implementer's report | fixed | Module doc of `said.rs` and the PR description |
| 1 | R-4 | low | Stale example path in `nodes.rs:190` | fixed | `2bb2406f` (round 2) |
| 1 | R-5 | low | Three comment lines over 100 columns | fixed | `2bb2406f` (round 2) |
| 2 | R-1 | low | The docs of `of_in` and `Doors::open` stated the old rule | fixed | `20fc2497` (round 3), refined by `067d882e` |
| 2 | R-2 | low | No `pub(super)` free function in the fixture's `mod.rs` | fixed | `20fc2497`: `free_in_mod`. Round 3 killed mutant B |
| 2 | R-3 | low | `chat-tools.md:58` at 107 columns | fixed | `20fc2497` (round 3) |
| 2 | R-4 | low | The parent list of the door check is hard-coded | skipped | Deferred to guard 1 (step 3). The handoff `.agents/handoffs/fix-graph-parent-reads.md:208-211` names the missing parents, the `Look` collision and the fix. The list existed before this PR |
| 3 | R-1 | low | The PR description did not mention the change of the door rule | fixed | `gh pr view 430`, see Scope |
| 3 | R-2 | low | Three comments left `pub(self)` out of a private part | fixed | `067d882e`, see Scope |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |

## Checks run

Read-only git in `/data0/src/zendo/.worktrees/4`:

- `git show 067d882e` and `git diff refactor/pillars-codenav..067d882e -- tests/governance/core_update/doors.rs`.
- An `awk` scan of the lines that `067d882e` adds: none is over 100 columns. `git blame` of the
  long lines of `doors.rs`: all come from the base.
- `.githooks/commit-msg` on the message of `067d882e`: passes.
- `Cargo.toml` version on each commit of the range: `0.165.118` throughout.
- `diff` of the committed round 3 report with `/tmp/critic-363-agent-3.md`: identical.
- `gh pr view 430 --json title,body,headRefOid,isDraft,baseRefName`: head `067d882e`, draft.
