# Critic review: agent pillar pass 5 (s6-agent5, base f90072cd, 12 commits)

Clone: `/data0/tmp-s4/critic-s6-agent5/src` at 817700f9. The target has been deleted. The clone is clean after the mutation runs: each mutation was undone with `git apply -R`, and `git status` is empty. The logs and patches of the mutations are in `/data0/tmp-s4/critic-s6-agent5/muts/`.

## Gates

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5555 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base f90072cd` | pass. Every baseline is at or below the base |
| `.githooks/commit-msg` on the 12 messages | pass. The user is the author and committer, with no AI attribution and no `Co-Authored-By` |
| Baselines | `graph_cross_edges` 1200→1196, `graph_core_cross_edges` 528→527, `graph_decisions_outside_owner` 229→226, `graph_platform_to_pillar` 151→146, `graph_root_fan_out` 42→40, `tea_edges_through_the_root` 59→58. All of them went down |
| Interface | `agent/mod.rs` gives out 49 names. The only `cfg(test)` in it is the `mod tests` line. `threads_mut` and the 4 re-exports are gone |
| Snapshots | `git diff f90072cd HEAD -- tests/snapshots` is empty, so the snapshots are byte-equal |
| Size | `ui/chat.rs` has 262 lines, `agent/processes.rs` 240 and `transcript/rounds.rs` 79. `code_size` passes |
| Version | `Cargo.toml` stays at 0.165.118, the same as the base. As in earlier stacked passes, the gate of the pull request must bump it |

## 1. Behaviour

I compared each moved path with the base.

- **Quit flow.** `background::quit_msg` takes the last `MayQuit` or `Answered` in the outs. The old `leaving_msg` had the same "last one wins" rule. `said` applies `app.quit &= may` and `app.quit = true` as before. `settle_quit` and `undo::on_key` keep the same calls and return values. The ending group now keeps only the ending, and its root handler is the same three arms.
- **Background.** A process line now goes to the transcript inside the group through `route(Msg::Transcript(..))`, the same branch that the root's `agent_msg` used before, with `before_event` and `transcript_said` unchanged. `terminal_pids` is the old `background::terminals`, slot for slot. The stop commands go through `AgentOut::Ask` into the same main lane, so `cmd_order` and `lane::change_of` keep both in order.
- **Order of side effects.** All asks of one group update are now pushed before the root handles `Place`. In the old code they were interleaved. Background never gives a `Do` and a `Place` in one update, so nothing changes in practice.
- **Telemetry.** The scans and stop answers now come in as `Msg::Agent`, so `Msg::kind()` records them as "Agent" instead of "Leaving" in the budget records (BUDGET-3). This change is harmless and is not stated in the commit message.
- **Rounds.** `rounds::update` runs the same loops as the old `Agent::settle_window` and `settle_tail`. `before_event` now excludes `SettleWindow` and `SettleTail`. The old group variants never reached it, so the result is the same. One thing differs: the group now runs `transcript_said` on the outs of a round after the loop, not after each round. I checked `transcript_said`: it never touches `view`, so the `drawn` and `start_rows` of the next round are the same.
- **Step toggle and click.** `ViewOut::Step` runs `before_event(Step)` (Keep), then the transcript `Step`, then `step_moved`. The old order was route(Transcript) followed by route(view_step_moved). The outs of the transcript are now lifted after the refreeze, not before, and that is harmless for the same reason. `OpenStepFile` keeps `output` from the view.

I found no behaviour change.

### ADR 0043 after the coarser types

`background()` and `logged()` in `perform.rs` now return `agent::Msg`, and the procs sink is a `Sink<agent::Msg>`. The ADR asks for "a function whose type of return holds only the answers of that component", and a channel typed by the group only "where one worker answers several children". Here the procs worker answers only the background processes.

- **What still holds.** A misroute to another pillar or to the root still fails to compile. The runtime can still build only what the public constructors allow, because `background::Msg` and `agent_log::Msg` cannot be named outside the pillar.
- **What is lost.** Inside the agent group, the check went from about 11 variants (`background::Msg`) and 2 variants (`agent_log::Msg`) to any of about 100 public constructors of `agent::Msg`. A stop answered with `stop_process` (another kill), `quit_answer`, or a link message would now compile.
- **`Cmd::signal()` and `log_lines()`.** Both return `Option`. In `perform`, `map_or_else(Vec::new, ..)` drops a mismatch with no sign of it, where the old match was exhaustive.
- **Tests.** `perform_tests` now matches answers by their `Debug` text. The substring `Failed(LogFailure {` also matches `LogFailed(LogFailure {`, so a swap of `start_log_failed` and `stop_log_failed` would pass. It would also behave the same, because the group routes both to the log.

In spirit the ADR holds at the level of the pillar, not of the component. It is weaker by one level for these two children only. It is not recorded in ADR 0043 or in a decision of S6.

## 2. Mutations

Each mutation ran with the workspace suite without `zendo-checks`, under `timeout 600`. Each one was undone afterwards.

| # | Area | Mutation | Result |
|---|---|---|---|
| m01 | quit | `Said::Answered` gives `goes = false` | **survives** (F4) |
| m02 | ending | the root never sends `settled(ends)` | caught by 60 tests |
| m03 | background | a process line does not go to the transcript | caught by 3 tests, among them the pinned `a_scan_places_a_new_group_and_tells_its_end` |
| m04 | log | the log failure of a stop does not go to the log | caught by 2 tests |
| m05 | log | the start append gives no command | caught by 5 tests |
| m06 | background | `terminal_pids` is empty (the scans do not skip the terminals) | **survives** (F4) |
| m07 | rounds | `SettleWindow` does nothing | caught by 13 tests |
| m08 | rounds | the window settles in one round only | caught by 2 tests |
| m09 | rounds | the tail lays rows `0..h` | caught by 1 test |
| m10 | step click | a click always toggles | caught by 12 tests |
| m11 | step | no refreeze after a toggle | caught by 15 tests |
| m12 | step | no `Keep` before the transcript `Step` | survives. Likely an equivalent mutant: the rows above the cursor do not move on a toggle under it |
| m13 | order | the agent's Background and Log commands leave the lane | caught by 1 test |
| m14 | runtime | `perform` drops the log append | caught by 2 tests |
| m15 | quit | `Said::MayQuit` is ignored | caught by 3 tests |
| m16 | pass-4 F4 | `fr.play_buttons = play` dropped | caught by the new play test |
| m17 | pass-4 F4 | asks around row 0 | caught by the new asks test |

## 3. The three `transcript_*` facts

`transcript_rows`, `transcript_row` and `transcript_selection` (`agent/view_reads.rs:47-59`), with `ChatView::row_text` and `ChatView::selection`, have no caller in the program. Only 3 test files inside the pillar and 10 test files of the scenarios read them.

They do not reach past the interface, because they are part of it. They are also read-only, so they are no door into the model in the sense of AGENTS.md. But they widen the interface for tests alone. That is the kind of item that pass-4 F2 removed, and S6 says "a use that is left gets a fact ... never a wider visibility".

This pass added more items of the same kind:

- `Agent::processes()`, read only by `tests/sessions_term/core_messages.rs:1358`;
- `Agent::processes_open()`, read only by tests;
- `agent::Msg::process_found`, whose doc says "a step of a test with no scan", called only by tests.

`processes()` returns `&[Bg]` with public fields. So `Bg` still leaks out of the pillar as a type that outside code cannot name, though the commit says that `Bg` left the interface. `Agent::log_failed` is also test-only, but its doc records the user's decision (#355).

**Fix.** Put these items under `#[cfg(any(test, feature = "testing"))]` (ADR 0049; `core_update` already treats such items as test items), so that no build of the program has them. Better, let the scenario tests read the drawn frame (row text and selection in the screen buffer), and let the pillar tests read `g.view` and `g.background` directly. For `processes()`, give out `(pgid, label, key)` tuples or nothing, not `&[Bg]`.

## 4. Edges between the agent and docs pillars

- `grep core::docs` in the production code of `core/agent`: none (at the base there was `view_reads.rs:5`).
- `grep core::agent` in `core/docs`: none.
- `app-graph-top.dot`: the base edge `"core/agent" -> "core/editor"` is gone, and no edge goes between a node of either pillar and the other.
- `app-graph.md`: the `agent` row no longer lists `core/editor: …geometry::map::fn`.
- Test files only: 6 pillar tests (`chat_draw_*_tests.rs`) still name `core::docs::editor`, as at the base, for `Pass` and the probe app.

F1 is closed.

## 5. Visibility, doors, `cfg(test)` and the `testing` feature

- There is no `cfg(test)` re-export in `agent/mod.rs`. `agent_inked` and `user_inked` are now `pub(in crate::core::agent)`. `rounds` is `pub(in crate::core::agent)`. `processes` is private.
- The `testing` feature is not used by the agent pillar. The test-only public items are listed in section 3.
- `agent_in(&mut App) -> &mut Agent` (cfg(test), `new_tests.rs`) is still used by pillar tests, among them the new buttons test. It is the same as in pass 4.
- 49 names is above the "about 30" of S6. D-S6-2 asks to record the count and its cause, and the plan text in the handoff does not yet record 49 or its cause.

## 6. `ui/background.rs` folded into `ui/chat.rs`

`draw_processes` is the old `background::draw` with `query::leaving(..).background().draw` replaced by `Agent::draw_processes`. `height` went to `processes_height` in `chat_plan`. The snapshots are byte-equal, and `chat.rs` has 262 lines (the limit is 300).

## 7. Docs

- `pillars.md` (status `draft`): one row of the open-items table drops "Agent's `background` and `agent_log` (in `leaving`)". No requirement text changed.
- `commands.md` (status `implemented`): one acceptance-test step changes a path from `leaving_group::Cmd::Log` to `agent::Cmd::Log`, and the test it names still exists. This is a reference-only edit, which the project accepts without a new review.
- EARS and the word limits hold (`doc_limits` passes). Neither file has AI attribution.
- The doc comments in the code are stale in two places:
  - `agent/agent_log.rs:2` still says "its parent, the leaving group, gives it the lines";
  - `agent/background.rs:3-4` says "the parent finds the thread", but the root finds it now.

## Pass-4 findings

- **F1: closed.** See section 4.
- **F2: closed** for the five items named in pass 4. New test-only items took their place (section 3).
- **F3: closed.** `ViewMsg::Tail` and `ViewMsg::After` are gone, and the tests use `LayAfter`.
- **F4: closed.** m16 and m17 are caught.
- **F5: closed.** `Agent::view`, `ChatView::transcript` and `ChatView::after` are gone. The cost is three facts that only tests read (section 3).
- **F6: closed.** The test uses `wait_for_async`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `runtime/platform/perform.rs` `background`, `logged`; `sources.rs` `procs: Sink<agent::Msg>`; `agent/processes.rs` `Cmd::signal`, `Cmd::log_lines` | medium | ADR 0043 (typed answers) | The answers of the background processes and the log are typed by the group, not the child. About 100 constructors are now allowed where about 11 and 2 were. A mismatch in `signal()` and `log_lines()` is dropped with no sign. The tests match `Debug` substrings, and `Failed(LogFailure` also matches `LogFailed(LogFailure`. The ADR is not amended, and no decision of S6 records it | Give the runtime two typed entry points that return a child-typed answer, wrapped by `From` in `perform` (for example `agent::StopAnswer` and `agent::LogAnswer` as opaque newtypes with private variants), or record the coarser rule as a decision under ADR 0043 and say how much weaker it is |
| F2 | `agent/view_reads.rs:47-59`, `agent/processes.rs` `process_found`, `processes`, `processes_open`, `Background::list` | low | S6 "a pillar gives out only its interface"; pass-4 F2 | Public items that only tests use. `processes()` leaks `Bg` with public fields | Use `cfg(any(test, feature = "testing"))` (ADR 0049), or make the tests read the frame or the pillar-private fields. Return no `&[Bg]` |
| F3 | `perform_tests.rs` (`a_group_that_zendo_may_not_stop…`, `a_command_whose_success_tells_nothing…`, `a_stop_whose_line_of_the_log_fails…`) | low | ADR 0043 "the tests of the runtime compare the answer of a component" | The assertions became `Debug`-substring checks, and they cannot tell the answer of the log from the answer of a stop | Compare the answers with `PartialEq` against the constructor (`agent::Msg::start_log_failed(..)`), or let `agent::Msg` give a fact that names the child |
| F4 | `app/background.rs:57` (`Said::Answered => Some(true)`); `agent/processes.rs:184` (`terminal_pids`) | low | Tests (COMP-4 coverage) | m01 survives: no test checks that the key which answers the quit question is used up and does not also reach `input::key_in`. m06 survives: no test checks that the scans skip the subtrees of the user's terminals (BG-2) at the level of the group or the root. Both gaps are likely already at the base, but this pass moved both lines | Add to the pinned quit tests that `Enter` after the question does not send the chat input. Add a group test where a scan with a terminal slot pid as parent places nothing |
| F5 | `agent/agent_log.rs:2`, `agent/background.rs:3-4` | nit | doc accuracy | The module docs still name the leaving group as the parent and the parent as the one that places | Reword them for the agent group and the root's `Place` |
| F6 | `core/app/msg_kind.rs` (behaviour) | nit | BUDGET-3 | The budget records now count scans and stop answers as "Agent", not "Leaving". This is not stated | Mention it in the message of 9bdb5fed's pull request, or accept it |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 104ae9a6 drop the last test doors | accept. The fork test now drives the permission event, and the ink tests moved without changes |
| 1c1ecb2e pin the quit flow | accept, with F4 (the key use and the terminal skip are not pinned) |
| 9bdb5fed background and log into the group | accept with F4 and F5. The behaviour is the same, the pinned tests changed only paths, and the snapshots are byte-equal |
| d74ffd28 rounds and steps in the transcript | accept. Equivalent, and m07–m11 are caught |
| 0172e2ba row map into shared | accept. F1 of pass 4 is closed |
| 6c839a90 drop the test-only facts | accept |
| 740a9299 drop `ViewMsg::After`/`Tail` | accept |
| 43404abd no `Agent::view` | accept with F2 (three test-only facts) |
| 4ce9372d async wait | accept |
| c41bcfb3 play buttons and code asks tests | accept. m16 and m17 are caught |
| 2d716a0f drop `HOLD_AGAIN` and `NAME_STEP_TIME` | accept |
| 817700f9 stop and log as plain data | accept with changes: F1 and F3 (weaker ADR 0043 not recorded), and F2 (`process_found`, `processes()` leaking `Bg`) |

Overall: every gate passes. I found no behaviour change, and F1–F6 of pass 4 are closed. The main open point is F1: the runtime's typed answers for the background processes and the log are now typed by the group, and the docs do not record this weaker rule. F2 is a smaller set of test-only items that took the place of the ones pass 4 removed.
