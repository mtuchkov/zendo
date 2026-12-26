# Critic review: agent pillar pass 12 (s6-agent12, base d9685477, head 1750febf, 6 commits)

I read the clone `/data0/tmp-s4/s6/agent12` and did not change it. At the end, `git status` is
empty and HEAD is still 1750febf on `s6-agent12`. I ran the per-commit checks, the mutations and
the graph probes in a temporary worktree, `/data0/tmp-s4/s6/critic12-wt`, with the target named
in the brief (`/data0/tmp-s4/s6/agent12-target`). I planted each mutation with `git apply` and
removed it with `git apply -R`. The worktree was clean when I removed it with
`git worktree remove /data0/tmp-s4/s6/critic12-wt`. Because the worktree builds shared the
target, the top-level binaries in that target now come from the worktree at 1750febf (the same
tree). The logs, patches and script are in `/data0/tmp-s4/critic-s6-agent12/`.

## Verdict

**Accepted with low findings.** Pass 12 fixes everything it had to fix: L1, L2, N-a, N-b and N-c
of pass 11, N4 of pass 10, and F1a, n1 and n2 of the integration critic. No number rose, no
snapshot changed, and no door, `testing` hook, `cfg(test)` re-export or exception was added. The
behaviour of the moved code is unchanged. Three moved decisions are under-tested: m1 and m6
below survive, and m3 is caught only by a 30 s timeout of one flow test.

## Gates

| Check | Result |
|---|---|
| Full check of common.md at 1750febf (clippy `-D warnings`, `nextest run --no-fail-fast`, `test --doc`, `fmt +1.100.1 --check`, `baseline-check.sh --base d9685477`) | **EXIT 0**. 5596 tests run: 5596 passed (1 slow), 14 skipped. Log: `/data0/tmp-s4/s6/critic12-logs/full-tip.log` |
| Each code commit on its own (4703ffe0, 695c161b, d4f262a5, e5ad1867, f7cb8297) | `cargo check --all-targets`, `cargo test --doc`, `fmt +1.100.1 --check`, and the governance tests `app_graph`, `code_size`, `core_source`, `core_update` and `pillars` (247 tests) pass at each commit. Summary: `/data0/tmp-s4/critic-s6-agent12/percommit.txt`. Logs: `c-<sha>-*.log`. 1750febf changes only `.agents` |
| Baselines | Only `tests/graph-baseline.toml` changed: `graph_core_cross_edges` 453→422, `graph_platform_to_pillar` 127→126, `graph_root_fan_out` 36→32. The per-commit steps match the report. `graph_cross_edges` stays at 1195. Information keys: `graph_foreign_reads` 496→493, `tea_edges_past_the_parent` 196→182 |
| False drop | The node set of `tests/app-graph-top.dot` is the same at d9685477 and 1750febf. `tea_components_without_shape` stays at 23, `graph_split_structs` at 53, `graph_shared_models_and_decisions` at 0, `graph_component_cycle_cut` at 5. The N4 change (bare `mod` → `pub(in crate::core::agent)` for the constructor modules) changes no graph file. `input_msgs` is declared visibly |
| Doors, `testing`, `cfg(test)` | The only new `#[cfg(test)]` is the module line of `reads_tests.rs`. There is no Cargo change, no `by_design` and no `Exception approved:` line. `review_of` gives `Option<&Review>`, a read of a base type, not a `&mut` |
| Snapshots | `git diff d9685477..1750febf -- tests/snapshots` is empty |
| Commit messages | `.githooks/commit-msg` passes for all 6. The user is author and committer of each, under two addresses. No `Co-Authored-By` line, and no message names an AI tool ("Claude Code" in f7cb8297 is the product) |

## Findings that pass 12 had to fix

| id | outcome | evidence |
|---|---|---|
| L1 (pass 11) | fixed, honest | The doc of `TermKey` says it exists for the graph: the sessions forward the key through it and so do not add `core/sessions → keys`, and it removes no dependency, because the terminals still name `keys`. The plan and `s6-state.md` say the same. This is true: `core/terms_io → keys` stays, and `core/agent → keys` (1) comes from the constructor |
| L2 (pass 11) | fixed | I re-planted the pass-11 patches m1, m2 and m6 and ran only `core::agent::sessions::tests`. Each one fails a sessions test: m1 and m6 fail `claude_code_in_its_terminal_takes_the_board_of_the_sessions`, and m2 fails `the_answer_to_a_question_of_the_board_stays_with_the_board`. Logs: `muts/l2_*.log` |
| N-a | fixed, then moot | 695c161b removed the re-exports. The comments in `mod.rs` describe what is left |
| N-b | fixed | The two comments now sit on the `Msg::Terms` arm of `Sessions::update` |
| N-c | fixed | `side_chat.rs` is wrapped |
| N4 (pass 10) | fixed | `ask_msgs`, `side_msgs`, `term_msgs`, `thread_msgs`, `view_msgs` and the new `input_msgs` are `pub(in crate::core::agent)` |
| F1a | fixed | The pass-11 "Left" list in `s6-state.md` now names `agent/out.rs` (`background_work::{jobs, titles}`). The pass-12 state says the site is gone. That is true: `out.rs` names only `shared::agent::{JobsOut, NamesOut, ProcessesOut, TitlesOut}`, and its line 4 (the report says :5) names `app::Outgoing` |
| n1 | fixed | `pending-doc-fixes.md` no longer has the old sentence |
| n2 | fixed | Both lines are wrapped |

## The deviations the report admits

- **`has_no_job` and `auto_recaps`.** By the letter of the S6 rules, neither is a door, a
  `testing` hook or a `cfg(test)` read: each is a `pub fn` that gives a `bool`. But only tests
  read them. The plan of S6 says that "the facts that only tests read go", and b09b2168 removed
  such facts, so adding two new ones goes against that direction (L4). Still, the net effect is
  clearly better: `Agent::jobs()` handed out the whole model of a grandchild. The report records
  both facts as left, which is honest. `Agent::recap_at` cannot replace `auto_recaps` in
  `new_tests`, because it needs an idle agent, and an app fresh from `init` has none.
- **The title test.** The removed assert checked that the throwaway job carries
  `TitleJob { opened, old: Some("Old") }`. Mutation m3 drops `old` on that path. No test of the
  pillar catches it. Only `zendo::editor float::closing_the_float_titles_or_updates_the_note`
  does, and it fails by its 30 s wait ("not within 30s: the note with the title of 4 lines"),
  not by an assert. So the behaviour is still covered on every path, but on the throwaway path
  only end to end, and only by a timeout (L2). The light-model path is in `wrap_tests`, as the
  report says. For names, the equivalent check survives: `the_answer_of_a_throwaway_name_goes_up…`
  asserts `n: 0, id == "c"` through the outs.
- **The 29 constructors in `agent/input_msgs.rs`.** They narrow the names, not the coupling.
  Each one maps one variant one-to-one, so the root still knows every operation of the composer.
  It now names them as `agent::Msg` functions, and `core/root → core/composer` falls from 21 to 2.
  This is the pattern that the critics accepted for the thread, terminal and side-chat
  constructors, so it is not a re-export in disguise. However, `Msg::input`, `Msg::edit`,
  `ComposerMsg` and `EditMsg` stay public, so the root can still build any variant. Today the
  narrowing holds by convention at 2 sites (N5).
- **`ComposerMsg`/`EditMsg` kept for two messages.** I measured it. Probe g1 adds `input_date`
  and `edit_type` and moves the two root sites to them. Probe g2 also drops the re-export and
  makes `Msg::input`/`Msg::edit` private to the pillar. Both build. Both give
  `graph_cross_edges` 1195→**1197**, `graph_core_cross_edges` 422→420 and `graph_root_fan_out`
  32→31 (logs: `muts/g1_*.log`, `muts/g2_*.log`). The claim of +2 is true, and the rule that no
  baseline may rise forces the choice. The report is right to refuse the macro-hidden
  `keys::DateAct` route.

## Mutations (at 1750febf, `nextest run --workspace --exclude zendo-checks`)

| # | Mutation | Result |
|---|---|---|
| m1 | `Jobs::reads_for_review`: `j.review && j.rel == rel` → `j.rel == rel` | **survives** (L1) |
| m2 | `Jobs::review_of`: drop the `rel` filter | caught: `reads::tests::the_group_tells_the_review_that_it_reads_and_shows` |
| m3 | `asks::unasked`: the throwaway title job loses `old` | caught only by a 30 s timeout in `editor float::closing_the_float_titles_or_updates_the_note` (L2) |
| m4 | `input_put_back` builds `TypeStr` | caught by assert: `sessions_term core_messages::the_queue_after_a_question_that_did_not_go_waits_in_the_input` |
| m5 | the root gives `CONTINUE` after every start | caught: `sessions_term handoff::ctrl_o_during_a_turn_waits_for_its_end` |
| m6 | `edit_move` flips `up` | **survives** (L3). No test sends `EditMsg::Move` |
| m7 | `Recaps::auto_on` always true | caught: `reads::tests::the_automatic_recaps_…`, `app::new::tests::auto_recap_false_…` |
| m8 | `Agent::has_no_job` always true | caught: `asks::tests::a_name_that_no_light_model_takes…`, `reads::tests::the_group_tells_the_review…` |

Results: `/data0/tmp-s4/critic-s6-agent12/muts/results.txt`.

## Interface of `agent/mod.rs`

**22 names, as the report claims**: 19 `pub use` (`Sub`, `Cmd`, `Heard`, the 6 answers, the 3
chat answers, `Out`, `Settle`, `Start`, `ComposerMsg`, `EditMsg`, `Thread`, `Threads`), plus
`Agent`, `Msg` and `lay`.

- **Pillar-level (17):** `Agent`, `Msg`, `Cmd`, `Out`, `Sub`, `Heard`, `Settle`, `Start`, and
  the 9 answers.
- **Left (5):**
  - `ComposerMsg` and `EditMsg`. The reason is right and measured above.
  - `Thread`, `Threads` and `lay` (`root → core/transcript`). The reason is right: the root reads
    the threads and lays rows, and no view function exists for that yet.
- Outside the 22, the left facts that only tests read are also recorded:
  - the board facts, the transcript facts and the 15 `view_in_test` reads;
  - `has_no_job` and `auto_recaps`.
- The claim "the agent level names nothing below a group but `conversation::lay`" holds for the
  non-test files at the agent level (checked by path).

## Findings

| id | location | severity | rule | finding | suggested fix |
|---|---|---|---|---|---|
| L1 | `background_work/jobs.rs:277` `reads_for_review`; `agent/reads_tests.rs` | low | ADR 0048 / COMP-4 (a decision is tested where it lives); TDD | The decision moved from `ui/review.rs` into the jobs, and it has a new alone test. Yet the `j.review` half is not pinned: m1 survives. A recap job of the open file would show "the agent reads the file for its review". The gap is probably older (the same expression was in `ui/review.rs`) | Add to `reads_tests` a case where a recap of `a.md` runs and `reads_for_review("a.md")` is false |
| L2 | `agent/asks_tests.rs` `a_title_that_no_light_model_takes_goes_to_a_throwaway_session` | low | "weaker test" (S6: tests keep their strength) | The `old` title on the throwaway path is now pinned only by one root flow test, and only by a 30 s timeout (m3) | End the throwaway title turn in the pillar test, as the name test does, and assert through the outs `Out::Jobs(TitleAnswered { job: TitleJob { opened, old: Some("Old") }, .. })`. No new fact is needed |
| L3 | `agent/input_msgs.rs:47` `edit_move` | low | TDD; requirement coverage (TEXT-1) | Flipping `up` passes the whole suite (m6). No test sends `EditMsg::Move`. The gap is older than the pass, but the mapping is now a constructor of the pillar | A test of TEXT-1: in a two-line input, `Msg::edit_move(n, true, w)` moves the cursor to the first line |
| L4 | `agent/reads.rs` `has_no_job`, `auto_recaps` | low | S6 plan ("the facts that only tests read go") | Two new public facts that only tests read. Not a door by the letter, recorded as left, and a net gain over `Agent::jobs` | Where possible, test through the outs: in `asks_tests`, a prompt or none; in `tree_worktrees/worktree.rs`, `takes_worktree_recap()` where the agent is ready. Otherwise keep them as recorded |
| N1 | `zendo-base/.../shared/agent/held.rs` `CONTINUE` | nit | ADR 0048 (base holds what crosses) | Only the root reads `CONTINUE` (`events_said.rs:153`). It belongs to the root (`app/cli.rs`) rather than to base | Move it into the root. The edge `root → hold` still goes |
| N2 | `shared/agent/work_out.rs:118` (118 columns); `agent/input_msgs.rs:3` (144 columns) | nit | style (same kind as pass-10 N1 and pass-11 N-c) | Two added doc lines are over 100 columns | Wrap them |
| N3 | `conversation/chat_input/composer.rs:20` | nit | style | `use crate::core::shared::chip_text::shown_chip;` stands alone after the `std` imports | Put it with the other `crate::` imports |
| N4 | `shared/agent/work_out.rs` `JobsOut` | nit (older) | S6 "pillar-level Out" | The base type carries `Ended`, `Prompt` and `Do(JobsCmd)`, which the root ignores (`events_said::jobs_said`). This internal vocabulary of the jobs now lives in base | Add it to "Left", or filter it at the group into a narrower out |
| N5 | `agent/input_msgs.rs` `Msg::input`, `Msg::edit`; `agent/mod.rs:50` | nit | S6 (outside names only pillar-level types) | The narrowing holds by convention: the public `Msg::input`/`Msg::edit` and `ComposerMsg`/`EditMsg` still let the root build any variant. The measured cost of closing the gap is +2 `graph_cross_edges` | Keep it, as recorded. If `DateKey` and `DateFormat` are plain data, moving them where both sides reach them (`shared`) would close the gap without the +2 |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 4703ffe0 findings of pass 11 | accept |
| 695c161b outs of the background work as base types | accept (N2, N4) |
| d4f262a5 `Review` in base, `Agent::jobs` dropped | accept with L1, L2, L4 |
| e5ad1867 constructors of the chat input | accept with L3 (N2, N3, N5) |
| f7cb8297 `CONTINUE` to base | accept (N1) |
| 1750febf plan record | accept. Its statements match the tree; the only slip is that `agent/out.rs` names `app::Outgoing` at line 4, not line 5 |
