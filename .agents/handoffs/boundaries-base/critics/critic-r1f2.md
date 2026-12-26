# Critic of the round 2 fixes of R1 part F (critic round 2 of part F, round 3 of part D)

Change `91d0c8b3..0804dd12` (5 commits) of branch `r1comb`, checked in the clone `/data0/tmp-s4/s6/crit-r1f2` at
`0804dd12`. Inputs: `critic-r1f.md` (F1 to F8), section "Round 2" of `r1f-report.txt`, plan `r1-plan.md` rev 4.

## Verdict

**Changes requested: 2 medium, 2 low.**

The mechanics are clean:

- The full check on `0804dd12` is green.
- `.githooks/baseline-check.sh --base fd6a6e6b` passes. No number is above `fd6a6e6b`.
- The graph is fresh in each of the 5 commits.
- No snapshot changed. Two flow files only gain tests (F4).
- Each message passes `.githooks/commit-msg`. The author and the committer are the user, and there is no attribution.
- There is no new `testing` hook, no `cfg(test)` re-export, no exception and no `by_design` line.

The count of 128 is right. `comm` of the decision lists of `91d0c8b3` and `0804dd12` removes 4 lines and adds 9:

- Back: the 7 reads of F1 and `transcript_text` (F2).
- Gone: `background::place` (2 lines), `cli::forks::fork_slot` and `float::close_float → core/docs`.
- New: `core::agent::Agent::place → core/transcript`.

Fix by fix:

- F1, F2, F4, F6, F7 and F8 are fixed.
- F5 is fixed for its two items. The hold that `Wish::ForkSlot` now reads fails no test (N2 here).
- F3 is fixed for the two planted forms of M1, but two other forms still pass the guard (N1 here).

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| N1 | `crates/zendo-checks/tests/governance/shown_updates.rs` | medium | rule change 3 of common.md (a check that misses a planted violation is at least medium); part D F2, part F F3 | The guard is a list of exact texts. Two forms compile and pass both of its tests (G3 and G4), and each one updates the docs pillar past `app::shown`, so the copy goes stale. G3 destructures: `let App { docs, now, .. } = app; let _ = docs.update(logs, *now);`. G4 uses another binding: `let a: &mut App = app; let d = &mut a.docs; let _ = d.update(logs, a.now);`. The pattern `&mutapp.docs` names the binding `app`. | Make the compiler hold the rule, not the text check. One way: keep the four pillars in a struct of `shown.rs` that gives `&` reads to `core/app` and `&mut` only inside `shown.rs`. If the text check stays, then reject `&mut<any binding>.docs|agent|sound|look`, and reject a pillar bound by a pattern of `App {`. Add G3 and G4 to the fixture test. |
| N2 | `agent/wish.rs` `Wish::ForkSlot` (`let held = self.hold().map(\|h\| h.n)`), test `agent/wish_tests.rs` `a_fork_gets_a_slot_of_its_terminal` | medium | plan §3 (each moved decision is pinned by a test that fails first); HANDOFF-1 | The decision that moved into the agent group is "never the slot that waits for the end of a turn". Mutation MB (`held = None`) passes all 3085 tests of `zendo-core` and `zendo`. The new test checks only a group with no hold, and it compares the act with the raw message. So it would pass with any `held`. | Add a test first: the group holds slot n for the end of a turn, and `Wish::ForkSlot` for a fork whose own slot is n tells another slot, or none. MB must then fail. |
| N3 | `docs/msgs/editor.rs` `editor_float_rect`, `editor_close_float`; `app/float.rs:36` | low | part D F5 and part F F8 (no raw act past the decision) | The new acts `Wish::FloatRect` and `Wish::CloseFloat` decide with the open float. Their raw acts stay `pub`. `editor_float_rect` has no caller outside the docs group now. `editor_close_float` is still sent raw by the root on the notes-off path of `close_float`, and a flow test uses it (`tests/editor/document_text.rs:299`). Unlike the four acts of F8, neither doc says that it is kept for tests. | Narrow `editor_float_rect` to the docs group. For `editor_close_float`, either send the notes-off close through `Wish::CloseFloat`, which tells `FloatClosed` with no path, so no title and no recent file, the same result, or name it as kept for the flow test and for that root path. |
| N4 | report D-RF5: `steps::step_to_chat`, `worktree::worktree_diff`, `chat::toggle_chat`, `syntax_question::ask_agent` | low | brief ("judge the D-RF5 reasons"); plan §2 | I sampled 6 reasons. 4 hold: `toggle_chat`, `ask_agent`, `keep_session`, and `wheel_drag` (a failed flow shows its reason). 2 do not hold. `step_to_chat`: "the chip label of the root input helper" names a thin helper (`chat::input` = `side_info::input_slot` + `agent_update`). The F5 form fits it: `agent::Wish::StepToChat { key, slot }`, the group reads `step_chip` and adds the chip, and the root flashes the `Label` out. `worktree_diff`: "the recaps of the files are state of the root" covers its first checks, not the final read of `takes_worktree_recap`, which only gates an act of the agent and could tell its refusal as `CliBlocks` does. Also, `toggle_chat` and `ask_agent` go against the verdict of plan §2 ("agent pillar"). The report gives reasons, but it does not mark them as deviations for the user. | Move `step_to_chat` with the `Wish` form, test first (count −1), or give a reason that holds. Do the same for `worktree_diff`, or name the part of the act that the agent group cannot do. List `toggle_chat` and `ask_agent` as deviations from §2 in the items for the user's review. |

## Check of each fix

| Fix | State | Evidence |
| -- | -- | -- |
| F1 | Fixed. `Ask`, `Asked`, `Out::Asked`, `ask_docs` and `asks.rs` are gone. `work_meta.rs` and `recap_now`/`agent_settle` are byte-equal to `ba97ac34`, and `work_title.rs` differs only in `title_on_close`. `CloseFloat → FloatClosed` is a real event: the act closes the float (`editor_close_float`) and tells the facts that it took before the close, and with no open float it tells nothing. The root builds `TitleClosed` from it, and the agent decides `quiet`. The title is now asked after the close, not before it. I found no reader of the float state on that path (`agent_settle` runs after the message in both orders), so the change of order is safe. | MA (`FloatClosed` with no path) fails 9 flows: `float::closing_the_float_starts_the_agent_for_its_title`, `find::a_note_from_the_float_is_recent`, `float::closing_the_float_titles_or_updates_the_note`, and others. |
| F2 | Fixed (the implementer's choice, count +1). `Wish::Select` and `Told::Selected` are gone. | item list |
| F3 | Fixed in part. G1 (`let pillar = &mut app.docs; pillar.update(…)`) and G2 (`Docs::update(&mut app.docs, …)`, over several lines) fail the guard. G3 and G4 do not (N1). | `mut-G*.log` |
| F4 | Fixed. C25 and C26 each fail their new flow test. C27 is truly equivalent: `open_panel` sets `Focus::Claude` and `view_focus(false)` exactly when `KeepsKeys` is absent, and `step.rs:53` emits `KeepsKeys` iff `float_in(Front)`, the old `!float_open`. When offline, `open_panel` returns before `view_show`, and `cfg.offline` never changes at run time, so the removed branch never fired there. The only difference is a duplicate `view_focus(false)` message. The new flow tests only add code. | C25: `document_text::a_selection_added_to_the_chat_keeps_the_focus_while_the_chat_shows`; C26: `terminal_mouse::alt_and_a_drag_over_a_terminal_put_its_text_into_the_chat` |
| F5 | Fixed for the two items, with a gap in the tests (N2). `Wish::Place` and `agent/place.rs` are a faithful move: `owner`, `SLACK`, `SCAN_AFTER` and `scan_wanted` are unchanged, and the root gives only the thread of the chat as the fallback. The new item `Agent::place → core/transcript` has a valid reason: the owner needs both the slots and the threads. D-RF5 now has one reason per item (sample in N4). | MB not caught |
| F6 | Fixed. `FloatRect` is not a query in message form: the act changes state (`place_float`) only with an open float, and `FloatFits` is the event of that act. The root decides only on its own pass and layout. The unit test pins the guard. | `wish_tests::the_float_takes_its_rect_only_while_it_is_open` |
| F7 | Fixed. The test holds a peek over `large_shown()`, and removing the guard fails it (the implementer's red log). | |
| F8 | Fixed. The four raw acts are named as kept for tests, each with the act that the root sends in its place. | (the new raw acts: N3) |

## Mutations

Each mutation ran alone and was reverted with `git checkout HEAD -- <literal path>`, and the tree was clean after each.
The guard mutations ran `cargo check -p zendo-core` (exit 0 for all four) and then `nextest -p zendo-checks shown_updates`.
The behaviour mutations ran `nextest -p zendo-core -p zendo` (3085 tests). The logs are in `crit-r1f2-logs/mut-*.log`, with
the summary in `crit-r1f2-logs/muts-summary.txt`.

| Id | Mutation | Result |
| -- | -- | -- |
| G1 | M1 again: `let pillar = &mut app.docs; let _ = pillar.update(logs, app.now);` in `new_loaded.rs` | caught (`&mutapp.docs`) |
| G2 | M1 again: `crate::core::docs::Docs::update(&mut app.docs, …)` over 5 lines in `note_tabs.rs` | caught (`&mutapp.docs`, `::update(&mut`) |
| G3 | own: `let App { docs, now, .. } = app; let _ = docs.update(logs, *now);` in `new_loaded.rs` | **not caught** (N1) |
| G4 | own: `let a: &mut App = app; let d = &mut a.docs; let _ = d.update(logs, a.now);` in `new_loaded.rs` | **not caught** (N1) |
| C25 | `add_to_chat`: `if true` in place of `if app.shown.agent.chat` | caught: 1 flow |
| C26 | `mouse_to_chat`: `pane_slot.is_none()` | caught: 1 flow |
| MA | own: `Docs::close_float` tells `FloatClosed` with `path: None` | caught: 9 flows |
| MB | own: `Wish::ForkSlot` with `held = None` | **not caught**: 3085 passed (N2) |

## Evidence

- **Full check** on `0804dd12` (`CARGO_INCREMENTAL=0`, target `crit-r1f2-target`):
  - clippy `-D warnings`: exit 0.
  - nextest: 5758 run, 5758 passed, 14 skipped.
  - `cargo test --doc`: exit 0.
  - `fmt --check` (1.100.1): exit 0.
  - `baseline-check --base fd6a6e6b`: all five files pass.
  - Log: `crit-r1f2-logs/full.log`.
- **Baselines** against `fd6a6e6b`:
  - `parent_doors` 24 → 1.
  - `graph_core_cross_edges` 250 → 243.
  - `graph_decisions_outside_owner` 217 → 128.
  - `tea_components_without_shape` 22 → 8.
  - No other number moved. 506128a3 raises the numbers in the tree against its parent (123 → 130, the honest count), and stays below `fd6a6e6b`.
- **Graph**: at each commit, `ZENDO_UPDATE_GRAPH=1` with `the_numbers_of_the_graph_of_the_app_only_go_down` exits 0 and leaves no diff. The count goes 130, 128, 128, 128, 128 (`crit-r1f2-logs/graph.log`).
- **Items**: `crit-r1f2-logs/items-91d0c8b3.txt` (123) and `items-0804dd12.txt` (128).
- **Commits**:
  - All 5 messages pass `.githooks/commit-msg` (`crit-r1f2-logs/msg-<sha>.txt`).
  - The author and the committer are the user.
  - There is no `Co-Authored-By` and no AI attribution.
- **Guards**:
  - The only new `cfg(test)` line is the `mod tests` of `agent/place.rs`.
  - `testing::now()` moved with the tests from `background_app_tests.rs` to `place_tests.rs`.
  - No snapshot changed. `tests/` changes only in the graph files and in the two flow files that gain tests.
