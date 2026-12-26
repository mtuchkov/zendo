# Critic of R1 part F (plan rev 4, parts 8, 9 and 10) and of the part D fixes (round 2 of part D)

Change `ba97ac34..91d0c8b3` (10 commits) of branch `r1comb`, checked in the clone `/data0/tmp-s4/s6/crit-r1f` at
`91d0c8b3`. Inputs: plan `r1-plan.md` rev 4 (§2, §3, §4 parts 8 to 10, §6), the implementer report `r1f-report.txt`,
and the earlier critics `critic-r1c.md`, `critic-r1cfix.md` and `critic-r1d.md`. This is round 1 of part F and round 2
of part D.

## Verdict

**Changes requested: 1 high, 3 medium, 4 low.**

The mechanics are clean:

- The full check on `91d0c8b3` is green.
- `.githooks/baseline-check.sh --base fd6a6e6b` passes, and no number rose.
- The graph is fresh in each of the 10 commits.
- No snapshot and no flow test changed.
- Each message passes `.githooks/commit-msg`. The author and the committer are the user, and there is no attribution.
- There is no new `testing` hook, no `cfg(test)` re-export, no exception and no `by_design` line.

The 28 items are the 28 lines that leave the list of `graph_decisions_outside_owner` (151 → 123).

- 19 of them are real moves (one is a declared deviation, F6).
- 8 are queries in the form of a message (F1): the docs group only answers `Ask` with `Asked`, and the root still decides.
- 1 is a borderline case (F2).

So the honest count is 131, not 123. The stops of D-RF1 to D-RF6 mostly hold, but at least two items of D-RF5 can move
honestly with the `Wish` form of the same commit (F5).

Of the part D fixes:

- F3, F4, F6, F7 and F9 are fixed.
- F2 is fixed, but the new guard can be passed without notice (F3 here).
- F1 is open for 2 of its 7 items (F4 here).
- F5 and F8 are fixed in part (F7 and F8 here).

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| F1 | `docs/asks.rs` (`Ask`, `Asked`, `Docs::asked`), `app/work.rs` `ask_docs`, callers `work_meta::{ask_meta, meta_done}`, `work_recap::{recap_now, agent_settle}`, `work_title::{ask_for_float, ask_for_file, titled, title_on_close → docs}` (commits 0ddf89b4, 15755013) | high | plan §3 "Forbidden: an owner method that only packs a fact into a type named …Out"; §3 D-R1-1 "never from a query"; §4 8.3 "docs decides the need and gives an out"; brief "not a query as a message, no out that only packs a fact" | `ask_docs` sends `Wish::Ask` through `shown::docs` and returns `Out::Asked` at once, on the same call stack. That is `app.docs.<query>()` in another form. `Docs::asked` decides nothing for `MetaStart`, `MetaDone` and `Float`: it reads `body_of`, `in_notes`, `float_opened` and `edit_text`, and packs them. `Recap` and `TitleFile` add only "none when absent". `TitleFloat` adds only the default `"new note"`. The decisions stay in the root: `wants_title` reads the float and decides the run of the agent, `titled` filters the float by `opened == job.opened`, and `ask_for_meta` stays (D-RF3). The docs group does not "decide the need" (8.3), because the root decides when to ask. The graph no longer sees these reads only because they now pass through an update. The same commits reject this form elsewhere: 74605aee (9.4: "an ask of codenav to the docs group would be a query in the form of a message") and 15755013 (10.3). That is a double standard. Eight items leave the count this way: `ask_meta`, `meta_done`, `agent_settle`, `recap_now`, `ask_for_file`, `ask_for_float`, `title_on_close → core/docs` and `titled`. | Drop `docs::Ask`, `Asked`, `Out::Asked` and `ask_docs`. Restore the 8 reads, and record them in D-RF3 or D-RF6 with the true reason (no event of the docs group carries the facts). The count goes to 131. Keep the real moves of the same commit: `AskChanges`, `RecapReady`, and `VisitEnded { text }`, an event out that D-R1-1 allows. An honest form exists where an event carries the facts. For example, the close of the float could tell `{opened, path, text}` in the outs of `editor_close_float`, and `title_on_close` could be built from that out. Any such form needs a test first. |
| F2 | `agent/wish.rs` `Wish::Select` → `Out::Told(Told::Selected(text))`, `app/selection.rs` `transcript_text` (74605aee) | low | same rules as F1 | The settle of the selection is a real act. The text that comes back is a fact packed into an out, with no decision of the group. The item `transcript_text → core/agent` leaves only because the read now comes after an update. This is borderline: it is the result of the act that the caller needs, much as a command gives its answer. | Name it in the report as a judgement for the user. Or keep the update in `shown::agent` and the read of `transcript_text()` (count +1). |
| F3 | `zendo-checks/tests/governance/shown_updates.rs` | medium | rule change 3 of common.md (a check that misses a planted violation is at least medium); part D F2 "guard the invariant" | The guard finds only the text `.docs.update(` (and the same for agent, sound and look). Mutation M1 planted `let pillar = &mut app.docs; let _ = pillar.update(logs, app.now);` in `new_loaded.rs` and `crate::core::docs::Docs::update(&mut app.docs, …)` in `note_tabs.rs`. Both compile, and both tests of the guard pass. Both calls skip `app::shown`, so the copy would go stale. | In `core/app` outside `shown.rs`, also reject `&mutapp.docs` (and agent, sound, look) and `::update(&mut` in the code with no white space. Add both plants to the fixture test. |
| F4 | `app/selection.rs` `add_to_chat` (`if app.shown.agent.chat`), `mouse_to_chat` (pane slot label, focus) | medium | plan §3 D-R1-2 "a test of each item pins it"; part D F1 (open in part) | 5 of the 7 reads of F1 are now pinned. Mutation M5 (= C25: `add_to_chat` ignores the copy) passes all 3084 tests of `zendo-core` and `zendo`. The reason in 91d0c8b3 is that the unit model builds a read selection or transcript rows only through the view. That argues against a unit test only. The flow tests in `tests/` draw the view, and the plan asks for a test, not for a unit test. | Add a flow test for each: `a` on a read paragraph with the chat shown keeps the focus and says "is in the chat", and with the chat closed says nothing; an alt selection in the panel labels "Text from the terminal" by the pane slot, and the focus moves by the copy. Then C25, C26 and C27 must fail. |
| F5 | report D-RF5; `app/cli_forks.rs:26` `fork_slot`, `app/background.rs:83` `place` | medium | brief "items left: could it move honestly? are the stops real?"; plan §2 verdict "`cli::forks::fork_slot` (the agent reads its own hold)"; COMP-7 | D-RF5 gives one reason for about 35 items: they compose root state or a second pillar. Two items do not fit it. `fork_slot` reads `app.agent.hold()` only to put it into `term_fork_slot(zid, held)`, so the agent group can read its own hold. §2 of the plan already judged it an agent move. `place` reads only agent facts (`threads`, `slot_pid`) to answer `Said::Place` of the processes, which are a child of the agent group (S6: background work). The one root fact is the active session for the fallback thread, and the root can give it in a `Wish`, as `TerminalKey` gives the focus. The agent group is the nearest common parent of the processes and the threads, yet the answer goes through the root. | Move both, test first, with the `Wish` form (count −1 for `fork_slot`, −2 for the two lines of `place`). Give each D-RF5 item its own reason in the handoff. This holds in particular for `chat::toggle_chat` and `syntax_question::ask_agent`, which §2 also judged as agent moves. |
| F6 | `app/fit.rs:46` `if app.shown.docs.float_open` | low | plan §2 verdict for `fit::fit` ("docs pillar: the root always gives the float rect; docs uses it only with a float"); §3 D-R1-2 "reads the copy only to pick the receiver" | The item leaves by a read of the copy, not as the plan says. The read decides whether the float is fitted (its rect and `fit_write`), which is more than the pick of a receiver. The deviation is named in f8e8c70a and in the doc of `shared::shown`. Flows pin it (M2 is caught by `chat_flows::marks_in_a_pasted_or_added_text_are_escaped`). | Either follow §2: always send the rect, and let the docs group use it only with a float. Or record the deviation as a user item with its reason. |
| F7 | `docs/wish.rs` `large_start` (`library_view().peek.is_some()`) | low | part D F8 (P9) | The "no held key" guard of `LargeStart` still fails no test. The new fixture `large_shown` in `wish_tests.rs` makes the test a few lines long. Not adding P5 is acceptable: the reopen gives no out in the unit model. The other branches of `ClickRow`, `HoldsOp` and `TreeMovedHere` are acceptable too, because flows pin them (P4 in critic-r1d). | Add the test: with a peek held over `large_shown()`, `LargeStart` tells no `LargeWrites`. |
| F8 | `docs/msgs/editor.rs` `editor_hold`, `editor_document`; `docs/msgs/tree.rs` `tree_scan` | low | part D F5 (the raw act past the decision) | These raw acts of `Fit::Hold`, `Fit::Read` and `ScanTree` stay `pub`. Only tests outside docs call them: `ui/read_plan_tests.rs`, runtime `driver_tests.rs`, flow `tree_worktrees/page_moves.rs` and `app/worktree_tests.rs`. So the root can still send them past the decision. No number counts this. | Send the tests through the `Wish` acts, or name the three in the report as kept for tests, as `editor_anchor` is. |

## The 28 items

- **Real moves (19)**:
  - 8.1: `fit_written`, `hold_document`, `send`, `send_read`. The group decides the live block, the window, the copy of the text and the plain rows. `fit_read` is equal to the old `ui::held_lines`/`doc_lines`, peek guard included.
  - F4: `files_open::shown` (`Fit::HoldRead`).
  - 8.2:
    - `tabs_go`: `TabsGone` comes on `Loaded` before the route, as the old order had it.
    - `sync_active_tab` (`follows`) and `tab_read` (`is_there`).
    - `load_tabs` now routes the outs of `Loaded`, which emits none.
  - 8.3/8.4: `ask_about_delta` (`AskChanges`), `keep_recap` (`RecapReady`), and `visit_ended` (text in the event `VisitEnded`, which D-R1-1 allows).
  - 8.5: `scan_tree` and `key_confirm`.
  - 9: `terminal_key`, `watch_limit_msg` and `cli_blocks`. In each, the group decides with its own facts, and the root gives only its focus or its words.
  - 10.2: `title_on_close → core/agent`. The quiet decision is in the agent (M3 caught).
  - Copy: `delta::key` (F3 of D, pinned).
- **Declared deviation (1)**: `fit::fit` reads the copy (F6).
- **Queries as messages (8)**: F1.
- **Borderline (1)**: `transcript_text` (F2).
- **No `Wish` variant only forwards a root decision.** `Confirm(yes)` and `TabThere` carry a root fact, and the group adds its own fact and decides.

## Items left (D-RF1 to D-RF7)

- **D-RF1** (fit loops), **D-RF2** (tabs and version), **D-RF3** (the text budget of `ask_for_meta`, the root saves) and **D-RF4** (`link_open`, `send_to_cli`, `spec`): the reasons hold. `write_mode_copies` 386211 > 328893 is a real stop. The two dropped attempts that raised `graph_core_cross_edges` are real stops too.
- **D-RF5**: most items compose root state (`keep_session`, `worktree_*`, `chat_keys`, `side_chat`). F5 names two that do not.
- **D-RF6**: the 10.3 reason ("an ask would be a query in the form of a message") is right. It is the same reason that F1 applies to 8.3.
- **D-RF7**: the implementer asked for a judgement on the `Ask` form. F1 rejects it for all six asks.

## Part D fixes (round 2)

| Part D finding | State |
| -- | -- |
| F1 | 5 of 7 reads pinned. `add_to_chat` and `mouse_to_chat` are still open (F4; M5 not caught). |
| F2 | The 3 calls go through `shown::*`, and the guard finds a two-line call (fixture and `f2-red.log`). Bypass forms remain (F3). |
| F3 | Fixed: `delta::key` reads the copy and is pinned. |
| F4 | Fixed: `Fit::HoldRead`. The red run cannot fail, because the editor ignores a hold in write mode. That is accepted: the guard spares the copy of the text. |
| F5 | 15 constructors narrowed. `editor_hold`, `editor_document` and `tree_scan` stay `pub` for tests (F8). |
| F6 | Fixed: no `core::app::Mode` in docs. |
| F7 | Fixed: the doc states the true scope. |
| F8 | DiffWanted is exact, and `LargeStart` is pinned with and without a large document. P9 is still open (F7). P5 and the other branches are acceptable. |
| F9 | Fixed: the four `Shown` arms do nothing, and the dropped answers are named. |

## Mutations

Each mutation ran alone and was reverted with `git checkout HEAD -- <literal path>`. The tree was clean after each.
Logs: `crit-r1f-logs/mut-M*.log`, summary `crit-r1f-logs/muts-summary.txt`.

| Id | Mutation | Result |
| -- | -- | -- |
| M1 | Guard bypass: `let pillar = &mut app.docs; pillar.update(…)` in `new_loaded.rs`, and `Docs::update(&mut app.docs, …)` in `note_tabs.rs` | **not caught**: both compile, and `shown_updates` 2/2 pass (F3) |
| M2 | `fit::fit`: `!app.shown.docs.float_open` | caught: `chat_flows::marks_in_a_pasted_or_added_text_are_escaped` |
| M3 | `Wish::TitleClosed` ignores `offline` | caught: `agent::wish::tests::a_closed_float_asks_quietly_offline` |
| M4 | `Ask::TitleFile` asks with an empty text when the file is gone | caught: `docs::asks::tests::the_question_for_a_title_gets_the_note` |
| M5 | `add_to_chat`: `if true` in place of `if app.shown.agent.chat` (C25) | **not caught**: 3084 passed (F4) |

## Evidence

- **Full check** on `91d0c8b3` (`CARGO_INCREMENTAL=0`, target `crit-r1f-target`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5757 passed, 0 failed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check` (1.100.1): exit 0.
  - `baseline-check --base fd6a6e6b`: all five files pass.
  - Log: `crit-r1f-logs/full.log`.
- **Baselines** against `fd6a6e6b`:
  - `parent_doors` 24 → 1.
  - `graph_core_cross_edges` 250 → 243.
  - `graph_decisions_outside_owner` 217 → 123.
  - `tea_components_without_shape` 22 → 8.
  - No number rose. In this change only `graph_core_cross_edges` (245 → 243) and `graph_decisions_outside_owner` (151 → 123) moved.
- **Graph**: at each of the 10 commits, `ZENDO_UPDATE_GRAPH=1` with `the_numbers_of_the_graph_of_the_app_only_go_down` exits 0 and leaves no diff. The count goes 146, 143, 133, 132, 130, 126, 124, 123, 123, 123 (`crit-r1f-logs/graph.log`).
- **Items**: `comm` of the decision lists at `ba97ac34` and `91d0c8b3` (`crit-r1f-logs/items-<sha>.txt`) removes 28 lines and adds none.
- **Snapshots and flows**: `tests/` changes only in `graph-baseline.toml` and the three graph files.
- **Commits**:
  - All 10 messages pass `.githooks/commit-msg` (`crit-r1f-logs/msg-<sha>.txt`).
  - The author and the committer are the user.
  - There is no `Co-Authored-By` and no AI attribution.
- **Guards**:
  - The new `cfg(test)` lines are only the `mod tests` of `asks.rs`, `agent/wish.rs` and `wish_fit.rs`.
  - `zendo_test_support::testing::clock` is used in tests only.
  - `panics::code` became `pub(crate)` for the new check only.
  - No non-test file outside `shown.rs` updates the four pillars today.
