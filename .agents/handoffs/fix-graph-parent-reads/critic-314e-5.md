---
status: "draft"
date: "2026-12-22"
scope: "2816fa9c..a38f6cf3 on refactor/link-throwaway (PR #424, #314), focus on a38f6cf3"
reviewer: "critic with a new context (critic-314e-5)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2816fa9c..a38f6cf3 (#314, round 5)

This review checks a38f6cf3, which fixes the low findings R4-1, R4-3, R4-4 and R4-5 of round 4
(R4-2 goes to the description of the pull request, not to the code). Each new test fails on the
mutant that round 4 named, and on two more mutants of the same guards. The tests name their
requirements, check the model, its outs and nothing of another component, and do not depend on
time. `tick_with` is back with the shape of the new message. I also skimmed the whole range again
and found nothing that rounds 1 to 4 missed and that blocks. One low finding remains: the new
recap test only asserts an absence. Verdict: **ACCEPT**.

## Scope

Reviewed: `git show a38f6cf3`; `src/core/agent/settle.rs`, `settle_tests.rs`, `src/core/names.rs`,
`names_tests.rs`, `src/core/board_link_tests.rs` (and its form at 2816fa9c and b680fcf5),
`src/testing.rs::now`, `src/core/titles.rs` (`Typed`, `Next`), `src/core/agent/reads.rs`
(`takes_job`, `idle`), `src/core/jobs.rs::takes_job`. Skim of `git diff 2816fa9c..a38f6cf3` over
`agent.rs`, `agent/asks.rs`, `agent/board.rs`, `agent/reads.rs`, `names.rs`, `app/files_news.rs`,
`app/work.rs`, `app/work_names.rs`, and the PR base and handoff folder.

Not reviewed again: the behavior traces of rounds 1 to 4 (old root ticks against
`agent/settle.rs`), which round 4 did step by step.

### Round 4 findings

| Finding | State | Note |
| ------- | ----- | ---- |
| R4-1 | fixed | `a_recap_waits_while_the_agent_answers` (WORK-2, WORK-9, COMP-3): agent up, recap and review asked, session 1 busy, `Settle::default()` (no float, nothing unnamed). It reaches the `!idle` guard: with `\|\| !idle` removed (M1) it fails, and only it fails among the 22 settle tests. See R5-1 for a weakness. |
| R4-2 | out of code | Handled in the PR description, as the brief says; not checked here. |
| R4-3 | fixed | `the_names_ask_only_for_a_told_conversation` (COMP-4, NAMES-1): `Check` with `asked: false` and with `complete: false` gives `[]`, and `asked("s")` stays `None`. It fails when `update` skips `told` (M3a: `Some(conversation_told.size)`), where it is the only failing test; it also fails when `told` itself drops its guard (M3b), with the older `told_needs_a_question_and_a_complete_agent_message`. Each assertion is independent of the order: the first `Check` records nothing, so a mutant that keeps only `asked` or only `complete` is caught too. |
| R4-4 | fixed | `tick_with(b, sessions, offline) -> Vec<Out>` sends the one `Msg::Tick { sessions, offline }`; at b680fcf5 it sent `Sessions` then `Tick`, the form of that message. All ten sites and `poll`, `tick`, `tick_all` use it; no `Msg::Tick` literal is left in the file outside the helper. |
| R4-5 | fixed | `the_light_model_asks_a_title_before_a_name` (ADR 0010, FLOAT-18, NAMES-1, COMP-3): agent down (so `job_tick` returns at `takes_job`), light model up, float due, session 0 due. First settle: title, no name; second: name, no title. It fails with title and name swapped (M2), and with both asked in one settle (M2b); in each case it is the only failing settle test. |

### Checks of the new tests (no finding)

- **Requirements.** Each new test names its requirement IDs and the issue in its comment.
- **COMP-4.** The settle tests give the agent group a `Msg::Settle` and check its outs; the names
  test gives `Names` a `Check` and checks its outs and its model (`asked`). No other component, no
  root, no runtime.
- **Time.** `testing::now()` reads the clock, but no assertion depends on a duration: titles
  `Typed` decides from `live(opened, text)` (text and title, not time), and names `due` is true for
  the first question whatever the time. The names test uses one `Instant` as a value.
- **Parallel.** No shared state, no files.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R5-1 | low | `src/core/agent/settle_tests.rs:229-237` | `a_recap_waits_while_the_agent_answers` asserts only that no recap starts, with no positive control: a review is asked too (`asked_jobs`), so even an idle agent would not start the recap in that settle. The test is real today (M1 fails it), but if a later change holds the recap for another reason, the test stays green and no longer tests the guard. | WORK-2, COMP-4 | |

### R5-1: no positive control in the recap test

Suggested fix: ask only the recap (not the review), and assert both sides in one test: a twin group
without `busy` starts the recap on `Settle::default()`, and the busy group does not. Then the test
shows that the only difference is the answer that runs.

## Checks run

- Only read-only git commands in the worktree; no cargo there.
- `git archive a38f6cf3` into `/data0/tmp-s4/critic-314e-5`, own target, `CARGO_INCREMENTAL=0`,
  deleted afterwards.
  - Baseline `cargo nextest run --lib -E 'test(/settle|names|board_link/)'`: 149 passed.
  - M1 (`|| !idle` removed in `job_tick`): settle tests 21 passed, 1 failed
    (`a_recap_waits_while_the_agent_answers`).
  - M2 (name before title in the light-model phase): 1 failed
    (`the_light_model_asks_a_title_before_a_name`).
  - M2b (title and name both asked in the light-model phase): 1 failed (same test).
  - M3a (`update` of the names skips `told`): names + settle tests 138 passed, 1 failed
    (`the_names_ask_only_for_a_told_conversation`).
  - M3b (`told` gives `Some(size)` always): 2 failed (the new test and
    `told_needs_a_question_and_a_complete_agent_message`).
  - Each mutant was restored from the commit and the files were compared with `git show`.
  - `cargo clippy --all-targets -- -D warnings`: clean. The first run did not check the crate; a
    second run after a touch of `src/lib.rs` showed `Checking zendo` and no warning.
  - `cargo nextest run --lib --test governance --no-fail-fast`: 3956 run, 3955 passed, 1 failed,
    12 skipped. The one failure, `setup::doctor::tests::this_checkout_is_the_zendo_repo`, comes from
    the archive, which has no `.git`, as in rounds 2 to 4. Graph baseline, traceability, code size
    and doc limits pass.
- `.githooks/commit-msg` accepts the message of a38f6cf3.
- PR #424 is a draft with the base `docs/pillars-spec`, so the handoff folder on the branch is
  allowed (`tests/handoffs.rs` checks only `main` and pull requests to `main`). No version change is
  due (VERSION.md, ADR 0041; AGENTS.md of the branch agrees).
- Not run: doc tests, and the integration tests other than governance.
