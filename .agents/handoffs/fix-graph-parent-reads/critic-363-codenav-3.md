---
status: "draft"
date: "2026-12-23"
scope: "d949a825 on refactor/pillars-codenav (fixes of round 2), and the range refactor/pillars-media..d949a825, PR #429, #363 step 2"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 3 of the move of the Code navigation pillar (#363 step 2)

The review covers commit `d949a825`, which fixes R2-1 to R2-3 of round 2
(`critic-363-codenav-2.md`), a new look at the range `refactor/pillars-media..d949a825`, and the
description of PR #429. The three fixes are correct. The new `should_panic` test fails without the
R2-1 fix, and the older tests still catch the opposite mutant. The code has no new defect. One low
process note: the head of the PR on GitHub is still `48eba74d`. Verdict: **ACCEPT**.

## Round 2 fixes

| ID   | Round 2 finding | Fix in d949a825 | Result |
| ---- | --------------- | --------------- | ------ |
| R2-1 | A path into a group that only children answer gives no type and no failure | `(true, 2..)`: `of_mine` is the filtered list. If it is empty, `under` is kept, so the assert fails as ambiguous (`core_update.rs:981-984`). The doc comment adds "where none of them is of that component, all count". New test `a_path_into_a_group_that_two_children_answer_fails` (`:1197`) | fixed |
| R2-2 | Two tests still call `ticket_parts` with `core::codenav` paths and read `src/core` | Both call `ticket_parts_in(..., &a_pillar())` with `core::p::nav::...` paths. Their candidates and expected results are unchanged (all in `nav`; `core::app::Why` with one candidate). `a_pillar()` moved above its first user. No test uses a `core::codenav` path. The only mentions left are two doc-comment examples (`:947`, `:1001`), which are correct for the real tree | fixed |
| R2-3 | The closure `is_child` shadows `pillars::is_child` | Renamed to `declares` (`pillars.rs:52`), with the same body and match guard | fixed |

## Scope

Reviewed:

- `git show d949a825`: `ticket_parts_in`, its doc comment, the three tests, `pillars::component_in`.
- How the new rule handles each case. Path into a pillar (`core::p`, component `p`): one type of
  `p` among child candidates wins; two of `p` fail; only child candidates fail (R2-1). Path into a
  plain component (`core::app`): all candidates share `app`, so two fail, as before the move. Path
  `core` (component `None`): no candidate matches, so all count and two fail, as before the move.
  The `(true, 0 | 1)` and `(false, _)` arms are unchanged.
- The callers of `ticket_parts` that read the real tree on purpose (`parts_of` and
  `a_path_of_the_core_names_the_type_of_its_own_module`, with `core::media`, `core::tabs` and
  `core::app` paths). They are tests of the real core, not of `ticket_parts_in`, so the Result line
  of the commit holds.
- The range `refactor/pillars-media..d949a825` (`fce16688`, `81793225`, `48eba74d`, `d949a825`):
  the stat (56 files: renames under `src/core/codenav` and `src/runtime/codenav`, import paths,
  graph, governance), `project-structure.toml` (two entries, the same pattern as Media),
  `core_source.rs` (`codenav` dropped from the plain parents, because it is now a pillar of
  `pillars::children()`), `pillars.rs`, `tests/lsp_end_all.rs`, and the module docs of
  `src/core/codenav/mod.rs` and `src/runtime/codenav/mod.rs`, which match the Media pillar. A
  `git grep` for `core::lsp`, `core::nav`, `runtime::lsp_client`, `runtime::lsp_servers` and
  `src/core/codenav.rs` outside the graph and handoffs finds nothing. No baseline file changes.
- The PR description (`gh pr view 429`). It states the rule of `d949a825` ("when none of them is in
  that component, the check still fails as ambiguous"), the synthetic pillar, the moves, the two
  entries of `project-structure.toml`, "no baseline number changes" and "Requirement changes:
  None". All of these match the code.
- The commit message of `d949a825`: `.githooks/commit-msg` accepts it. It has no AI attribution.

Not reviewed: clippy, the full nextest suite, `cargo test --doc` and fmt. The caller runs them on
the same tree. I built only the `governance` test target.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R3-1 | low | PR #429, head on GitHub | The head on GitHub is `48eba74d` (`git ls-remote`). `d949a825` is not pushed yet, but the description already states its rule, so the description and the pushed code differ until the push. | - | |

### R3-1: the fix commit is not pushed

Suggested fix: push `d949a825`, plus the handoff commit for this round, before the next CI look.
No change to the code or the description.

## Checks run

In a scratch copy (`git archive d949a825`, `CARGO_TARGET_DIR=/data0/tmp-s4/critic-363c3/target`,
`CARGO_INCREMENTAL=0`):

- `cargo test --test governance`: 482 passed, 0 failed.
- Mutant "R2-1 fix removed" (`(true, 2..) => under.into_iter().filter(mine).collect()`):
  `cargo test --test governance -- core_update` gives 29 passed and 1 failed:
  `a_path_into_a_group_that_two_children_answer_fails`, "test did not panic as expected".
- Mutant "never filter" (`if of_mine.len() < 99 { under } else { of_mine }`): 3 failed,
  `a_path_into_a_pillar_names_a_type_of_its_group`, `a_ticket_inside_the_type_of_a_field_counts`
  and `each_answer_of_the_runtime_has_a_ticket_or_a_reason`. The filter is still needed and still
  tested.
- `.githooks/commit-msg` on the message of `d949a825`: exit 0.
