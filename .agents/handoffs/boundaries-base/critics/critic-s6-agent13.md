# Critic review: agent pillar pass 13 (s6-agent12, 1750febf..25c36bc5, 4 commits)

I reviewed a clone of `/data0/tmp-s4/s6/agent12`, `/data0/tmp-s4/s6/crit-agent13`, at 25c36bc5. I
did not change the implementer's clone. Each mutation was planted in my clone and reverted with
`git checkout HEAD -- <literal path>`. At the end, `git status` is empty and HEAD is 25c36bc5.
Target: `/data0/tmp-s4/s6/crit-agent13-target`, deleted at the end. Logs:
`/data0/tmp-s4/s6/critic13-logs/`.

## Verdict

**Accepted, with one low finding (stale handoff record).** Pass 13 fixes L1-L4 and N1-N4 of
pass 12. The tests it adds pin each decision by an assert. N5 is kept, and the reason is honest
and measured. No baseline number rose. No snapshot changed. There is no new door, `testing` hook,
`cfg(test)` re-export, exception or Cargo change. Code behaviour is unchanged except for the
intended one: the end of a job no longer goes to the root as an out that the root ignored.

## Gates

| Check | Result |
|---|---|
| Full check of common.md at 25c36bc5 (clippy `-D warnings`, `nextest run --no-fail-fast`, `test --doc`, `fmt +1.100.1 --check`) | **EXIT 0**. 5598 run, 5598 passed (10 slow), 14 skipped. Log: `critic13-logs/full.log` |
| `.githooks/baseline-check.sh --base d9685477` | **EXIT 0**: no number is above the base in any baseline. Pass 13 changes no `tests/*-baseline.toml` |
| Each code commit on its own (e4aeee37, 47a07952; ee966657 has the same code tree as the tip) | fmt, clippy `-D warnings`, `nextest -p zendo-checks` (588 governance tests, including `app_graph`) and `test --doc` pass. Logs: `critic13-logs/c-<sha>.log` |
| Graph regenerated per commit | 47a07952 and ee966657 commit `tests/app-graph.*`. e4aeee37 changes no graph input. `app_graph` passes at each commit |
| Snapshots, Cargo, `docs/book` | no diff |
| Commit messages | `.githooks/commit-msg` passes for all 4. The user is the author. No `Co-Authored-By` line and no AI attribution. "Claude Code" in the moved `CONTINUE` doc is the product |
| Lines over 100 columns in the changed lines | none |

## Findings of pass 12

| id | outcome | evidence |
|---|---|---|
| L1 | fixed | `reads_tests::a_recap_of_the_file_is_no_read_for_its_review`. m1 now fails it by an assert |
| L2 | fixed | `asks_tests::a_title_that_no_light_model_takes_goes_to_a_throwaway_session` ends the turn and asserts `TitleAnswered { job: TitleJob { opened, old: Some("Old") } }` through the outs. m3 now fails it in 0.016 s, by an assert, not a timeout |
| L3 | fixed | `input_tests::the_cursor_of_an_input_moves_by_one_row` (TEXT-1, HISTORY-5). m6 fails it |
| L4 | fixed | `Agent::has_no_job` and `Agent::auto_recaps` are gone, with the chain `BackgroundWork::auto_recaps`, `Jobs::auto_recaps` and `Recaps::auto_on`. The replacements check the same thing or more. (a) asks_tests read the outs of the end of the turn: `NameAnswered` while a job runs, and none with a light model or after the job went. These checks are not vacuous: a running job answers. (b) reads_tests use `takes_job`, which already existed as `pub(super)`. (c) `recap_at` is checked on an idle agent, in reads_tests and new_tests. (d) worktree_tests use `!writes_recap_of(".worktrees/1")`; `worktree_diff` uses exactly this `rel`. (e) The flow tests use `takes_worktree_recap()`, which is `has_no_job && ready`, a stronger check. No new public fact |
| N1 | fixed | `CONTINUE` is a private const in `app/events_said.rs`, its only reader. `tests/sessions_term/handoff.rs:158` still pins the text |
| N2 | fixed | both doc lines are wrapped |
| N3 | fixed | the `shown_chip` import is with the other `crate::` imports |
| N4 | fixed | `jobs::Out`/`jobs::Cmd` are pillar types again (`jobs/said.rs`), and `Up(JobsOut)` carries what goes to the root. `JobsOut` in base lost `Ended`, `Prompt` and `Do`, and `JobsCmd` is gone. Each remaining arm of the root's `jobs_said` acts; none is a no-op. Order is kept: `[Forget, answer]`, which `background_work_tests` now pins as an exact slice |
| N5 | kept, honest | I reproduced the claim from `agent13c-graph-n5.log`. The finished WIP (dates in `core::shared::dates`, `input_date`/`edit_type`, private `Msg::input`/`Msg::edit`, no re-export) gives `graph_cross_edges` 1195→1191, but **`graph_top_cycle_cut` 23→28**, because `text` (base) then names `core` while `core` names `text`. The g1/g2 probes of pass 12 gave +2 `graph_cross_edges`. No baseline may rise, so both placements are ruled out. The report's claim that a new top module for the dates would also cost was not measured by me. It is plausible, because the core→dates edges would become cross edges. The drop is recorded, and the patch is saved (`agent13c-n5-dropped.patch`) |
| line slip | fixed | the plan and `s6-state.md` say `agent/out.rs:4` (25c36bc5) |

## New findings

| id | location | severity | rule | what | fix |
|---|---|---|---|---|---|
| H1 | `.agents/handoffs/boundaries-base/s6-state.md` (no "State after pass 13"); `architecture-boundaries-plan.md:352` and `:378-379` | low | AGENTS.md Handoffs (a handoff states what is done and what is next) | Pass 13 records only the line slip. The newest state still lists `has_no_job` and `auto_recaps` as left, though they are gone now. The plan says that `CONTINUE` is a base type and that `JobsOut` holds all the outs of the jobs, and it still says "Pass 12 is not yet reviewed by a critic". There is no record of the N5 drop (the measured `graph_top_cycle_cut` 23→28) | Add "State after pass 13" to `s6-state.md` and a pass-13 sentence to the plan: L1-L4 and N1-N4 fixed, `has_no_job`/`auto_recaps` gone, `CONTINUE` in the root, `JobsOut` without `Ended`/`Prompt`/`Do`, N5 kept with its measured numbers, and pass 12 reviewed |

## Mutations (at 25c36bc5; `nextest -p zendo-core --lib`; m11 also `-p zendo --test tree_worktrees`)

| # | Mutation | Result |
|---|---|---|
| m1 (pass 12) | `reads_for_review`: drop `j.review &&` | caught: `reads::tests::a_recap_of_the_file_is_no_read_for_its_review` |
| m3 (pass 12) | `asks::unasked`: the throwaway title job loses `old` | caught by an assert: `asks::tests::a_title_that_no_light_model_takes_goes_to_a_throwaway_session` |
| m6 (pass 12) | `edit_move` flips `up` | caught: `input::tests::the_cursor_of_an_input_moves_by_one_row` |
| m9 | `Jobs::ended`: the answer before `Ended` (order) | caught by 7 tests, including `background_work::tests::a_job_of_a_throwaway_session_tells_its_prompt_and_its_end` and `event::tests::the_events_of_a_job_go_to_the_jobs` |
| m10 | `Recaps::auto_at` ignores `auto_off` (the old m7, now that `auto_on` is gone) | caught by 4 tests, including the new `reads::tests::the_automatic_recaps_are_on_until_they_are_turned_off` and `app::new::tests::auto_recap_false_or_an_error_turns_the_idle_recaps_off` |
| m11 | `Jobs::has_no_job` ignores the read of a recap input (the old m8) | caught by 2 tests: `jobs::tests::the_jobs_know_when_the_agent_can_take_a_job` and `the_input_of_a_recap_holds_the_work`, where the decision lives. No agent-level test and no `tree_worktrees` test sees it, which is acceptable |

Results: `critic13-logs/muts/results.txt` and `critic13-logs/muts/<id>.log`. A first try of m1/m3/m6
planted nothing: zsh does not split words, so the arguments arrived as one. I removed those logs
and reran all three properly. The rows above are from the rerun.

## Verdict per commit

| Commit | Verdict |
|---|---|
| e4aeee37 tests for L1-L3, N2, N3 | accept |
| 47a07952 drop `has_no_job`/`auto_recaps` (L4) | accept |
| ee966657 inner outs of the jobs stay in the pillar, `CONTINUE` to the root (N4, N1) | accept |
| 25c36bc5 line of `app::Outgoing` | accept, with H1: it fixes the slip but records nothing of pass 13 |
