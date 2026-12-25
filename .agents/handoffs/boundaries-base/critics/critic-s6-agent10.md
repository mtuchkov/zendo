# Critic review: agent pillar pass 10 (s6-agent10, base 2fd1c77e, head 018a2a69, 8 commits)

I read the clone `/data0/tmp-s4/s6/agent10` and did not change it: `git status` is empty, and HEAD is
still 018a2a69. I ran the per-commit checks and the mutations in a temporary worktree,
`/data0/tmp-s4/s6/critic10-wt`, with its own target. I removed that worktree (`git worktree remove`)
and its target afterwards. The logs and scripts are in `/data0/tmp-s4/critic-s6-agent10/`.

## Verdict

**Accepted.** All three findings of pass 9 that asked for a change are fixed, and F3 was a note. The
new findings are nits.

## Gates

| Check | Result |
|---|---|
| Full check of common.md at the head: clippy `-D warnings`, `nextest run --no-fail-fast`, `test --doc`, `fmt --check`, `baseline-check.sh --base 2fd1c77e` | **EXIT=0**. 5589 tests run: 5589 passed (2 slow), 14 skipped. Log: `/data0/tmp-s4/critic-s6-agent10/full-check.log` |
| Baselines | Only `tests/graph-baseline.toml` changed, and each number went down: `graph_cross_edges` 1196→1195, `graph_core_cross_edges` 482→467→463, `graph_platform_to_pillar` 137→136→134, `graph_root_fan_out` 39→38. Each number matches the body of its commit. No number rose and no exception is new |
| Doors, `testing` and `cfg(test)` | No `testing` feature and no Cargo change. The only new `#[cfg(test)]` is the module line of `view_events_tests.rs`. Pass 10 removed one `cfg(test)` read (`images_idle`) |
| Snapshots | `git diff 2fd1c77e..018a2a69 -- tests/snapshots` is empty |
| Each commit on its own, 7 code commits | `cargo check --all-targets`, `cargo test --doc`, `fmt --check`, and the governance tests `app_graph`, `code_size`, `core_source` and `core_update` (233 tests) pass at each commit. Logs: `c-<sha>-*.log`, summary in `percommit.txt`. 018a2a69 changes only the plan |
| Commit messages | `.githooks/commit-msg` passes for all 8. The user is author and committer. No message has a `Co-Authored-By` line or names an AI tool |

## Findings of pass 9

| Pass-9 # | Status | Evidence |
|---|---|---|
| F1: `Agent` named transcript types | **fixed** in 074c5254 | `conversation` now re-exports `Thread`, `Threads`, `Drawn`, `Shown`, `Known` and `lay::{quiet_at, room_ends_at, spin, chip_inks}`. No non-test file of `agent/` outside `conversation/` names `conversation::transcript` or `conversation::chat_input`. The graph did not change, as the body says |
| F2: `images_idle` assert | **fixed** in 5fb014fc | The test loads a draft with an image chip, then asserts `chip_labels(1) == ["⟦Image: red car⟧"]`. The `cfg(test)` read `images_idle` is gone, and clippy finds no dead code |
| F3: helpers read through `view_in_test` (note only) | **partly done**, which is acceptable for a note | One site (`chat_draw_rows_tests::model_rows`) now reads `Agent::chat_tail`. 15 `support::chat_view` reads remain (16 at the base) |
| F4: lines over 100 columns | **fixed** in abc070ad | Both lines are wrapped. See N1 for two new long lines |
| Thin m03/m04 (pass-9 §4) | **fixed** in 0221e526 | I re-ran both mutations of `rounds::before_event` against the two new tests. Dropping `ViewMsg::Keep` makes `the_cursor_keeps_its_text_through_an_event_routed_by_the_group` fail. Dropping `ViewMsg::Replayed` makes `a_replay_through_the_group_shows_the_end_at_the_next_fit` fail. That matches the claim "each fails when the group does not tell the view" (`m1.log`, `m2.log`) |

## Review of each commit

- **5fef533e (terminal constructors).** There are 33 `Msg::term_*` constructors in `term_msgs.rs` (187 lines). I compared each root call site with its base version, and the mapping is one for one: argument order, `soft`/`submit`, `rows`/`cols`, and height and width for `term_resize_pane` are all kept.
  - `session::Mouse` moved to base as plain data.
  - `msg_tests` now compares the full `Debug` text instead of using `matches!`. That check is the same strength or stronger.
  - Every constructor has at least one caller outside tests.
- **948267cd (side-chat constructors).** There are 18 `Msg::side_*` constructors, mapped one for one, and every one is used outside tests. `side_chat::sides_msg` is now a pure pass-through (N3).
- **074c5254.** See F1 above.
- **5fb014fc and 0221e526.** See F2 and the mutation results above. The new tests name their requirements and do not sleep.
- **a8e450c8 (commands to base).** `TermCmd`, `board::{Cmd, BoardAsk}` and `agent::{ForkCmd, ForkEdit}` moved unchanged into `zendo-base`. They are plain data: they carry `Command`, `Choice`, paths and maps, and have no `update`. The children re-export them under their old names, and the runtime imports them from `shared`. The body is accurate.
- **018a2a69 (plan).** It records pass 10 and why the `sessions` group move was not done (+28 `graph_core_cross_edges`). I did not re-measure that discarded attempt.

## Interface of `agent/mod.rs`

- **Count.** The interface has **37 names**, down from 43 at the base. The 6 removed names are `SidesMsg`, `TermMsg`, `BoardAsk`, `BoardCmd`, `ForkCmd` and `TermCmd`. The 37 names are:
  - Pillar-level: `Agent`, `Msg`, `Cmd`, `Out`, `Sub`, `Heard`, `Settle`, `Start`, and the answer types `LightModel`, `LogLines`, `NotSent`, `RecapRead`, `Scan`, `Stop`, `ChipOpened`, `FilesDropped`, `FilesListed`.
  - Not yet pillar-level: the rest (next item).
- **Left.** Outside code still names these items that are not pillar-level:
  - **Child messages.** `ComposerMsg` is named in 19 non-test and 12 test files outside the agent folder, through `app::ComposerMsg`. `BoardMsg` is in 5 non-test and 4 test files, and `EditMsg` in 1.
  - **Child outs and news.** `JobsOut`, `TitlesOut`, `NamesOut`, `ProcessesOut`, `TermNews` and `Told`. The last two are runtime answers that come in through `From`.
  - **Carried types.** `BoardWatch`, `Review`, `Reviews`, `Thread` and `Threads`.
  - **Constants and helpers.** `CONTINUE`, `TAB_CONFIRM`, `MOST_TABS`, `AT_ROWS`, `shown_chip`.
  - **Layout functions.** The `lay` module's 4 functions. The graph's root row still shows them as transcript functions (`core/transcript: …lay::after::fn, …lay::chips::fn`).
- **Sessions group.** It is still not formed: `cli`, `sides`, `names` and `board` are not grouped, as the plan records.
- **Services.** The board, fork and terminal services now take base commands, but `Told`, `TermNews`, `BoardWatch` and `Permission` are still child types.
- **Board facts that only tests read.** `board_posts`, `board_has`, `board_taken`, `board_history`, `board_dir` and `board_repo` have no reader outside tests in app, ui or runtime.
- **`transcript_*` facts.** These are `transcript_on`, `_cursor`, `_selecting`, `_selects`, `_text`, `_rows`, `_row`, `_selection` and `_block` (`view_reads.rs`), plus `transcript_fit` and `_refit` as constructors.
- **`view_in_test`.** It is still one `cfg(test)` read (`conversation/reads.rs:173`), used by `support::chat_view` at 15 sites. Test files outside `conversation/` still name grandchild paths at 36 sites in 18 files. The new `view_events_tests.rs` adds one of them: `conversation::transcript::Msg`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| N1 | `agent/term_msgs.rs:36` (101 cols), `agent/term_msgs.rs:133` (106 cols) | nit | style (same kind as pass-9 F4) | 5fef533e added two doc-comment lines over 100 columns, in the same pass that wrapped the two from pass 9 | Wrap them |
| N2 | `agent/view_msgs.rs:150-152` → `view_events_tests.rs` | nit | Code: unit tests beside the code that they test | The new tests check the routing of `conversation`/`transcript::rounds::before_event` through the group, but they hang off `view_msgs.rs`, whose constructors they barely use | Attach them to `said.rs` or `conversation.rs`, or note in the module doc why `view_msgs` is the host |
| N3 | `app/side_chat.rs:13-15` | nit | simplicity | `sides_msg(app, cmds, msg: AgentMsg)` is now only `events::agent_update(app, cmds, msg)` and has 20+ callers | Optional: call `events::agent_update` directly, or keep it as a named seam and say so in its doc |
| N4 | `agent/mod.rs`: `mod term_msgs;`, `mod side_msgs;` | nit | plan §2, "declare each inner module as `pub(in crate::core::<p>) mod x`" | The two new modules are bare `mod`, like their siblings `thread_msgs` and `view_msgs` | Leave it for the visibility commit at the end of the pillar, which should cover all of them |
| N5 | `view_events_tests.rs:5` | nit | COMP-4 (pass-9 F3, note) | A new test names the grandchild `conversation::transcript::Msg` through `support::to_thread`. It is a message, not a door | Optional: a `Msg::thread_*` constructor for `Replay` and `Session`, if they exist or are added |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 5fef533e terminal constructors | accept with N1 |
| 948267cd side-chat constructors | accept with N3 |
| 074c5254 transcript only through the conversation (pass-9 F1) | accept |
| 5fb014fc chip of a named image, tail by fact (pass-9 F2, F3) | accept |
| abc070ad wrap two lines (pass-9 F4) | accept |
| 0221e526 keep and replay through the group (pass-9 m03/m04) | accept with N2 and N5 |
| a8e450c8 board, fork and terminal commands as base types | accept |
| 018a2a69 plan | accept |
