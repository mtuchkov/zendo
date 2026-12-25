# Critic review: agent pillar pass 4 (s6-agent4, base 85c20671, 4 commits)

Clone: `/data0/tmp-s4/critic-s6-agent4/src` at f90072cd. The target has been deleted. The clone is clean after the mutation runs.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5545 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 85c20671` | pass. No number is above the base |
| `.githooks/commit-msg` on the 4 messages | pass. The user is the author, with no AI attribution |
| Snapshots | `git diff --stat 85c20671 -- tests/snapshots` is empty |
| Baselines | `graph_cross_edges` 1202→1200, `graph_core_cross_edges` 547→528, `graph_decisions_outside_owner` 233→229, `graph_component_cycle_cut` 11→5, `tea_components_without_shape` 24→23. These match the claims, and `app_graph` passes on them |
| `cfg(test)` re-exports in `agent/mod.rs` | 12 names → 4 (`FORK_ASK`, `agent_inked`, `user_inked`, `transcript_update`). No new one. The only new `cfg(test)` items are `mod` lines and the root test helper `ui::thread_ink::user_lines` |
| Moved `ui/thread*` tests | I diffed them against the parent f2c8a96d. Only `use` paths changed, plus `threads_mut()` → `&mut agent_in(..).threads`, which is a field read from inside the pillar. The non-path changes in `thread_tests` (`model_rows` and the tail test now use `lay_tail`) are in commit A, where `after::thread_after` went |
| Version | `Cargo.toml` is not bumped (0.165.118). This is the same as the earlier stacked passes, so the PR gate must bump it |

## Mutations (each one run with the whole workspace suite under `timeout 600`, then restored)

| Commit | Mutation | Result |
|---|---|---|
| A | `after_rows` gives no key names | caught by 3 tests (`view::tests::the_row_of_the_session_names_no_key…` and 2 model tests) |
| A | the root sends `lay_tail` for the pane | caught by 27 tests |
| B | `tail_lines` takes the first n rows | caught by 3 tests (`the_tail_is_the_end_of_the_rows` and others) |
| B | `ui/chat.rs` drops `fr.play_buttons = play` | **survives** (F4) |
| B | `decor_ask` asks around row 0, not the window start | **survives** (F4) |
| f90072cd | `Refit` ignores `hold` | caught by 5 tests, among them the new refit test |
| f90072cd | `click_step` always toggles | caught by 11 tests, among them the new click test |
| f90072cd | `toggle_step` drops `view_step_moved` (refreeze) | caught by 15 tests, among them the new F5 test |
| f90072cd | `step_toggle` drops the `run_steps` check | survives. This is likely an equivalent mutant: the cursor gives steps only on runs, and the base guard was not tested either |
| 9a29dc1b | `view_scroll` inverts `up` | 9 tests fail. `links::a_path_in_code_of_a_scrolled_transcript_opens` fails after 32 s with no hang (pass 3 saw a 25-minute hang) |

## Behaviour

I compared each path with the base.

- **Laying the rows after the items.** `after_rows` gives the same rows as `thread_after` + `transcript_after`:
  - the same filter on items or a turn;
  - `down` and `starting` only in the pane;
  - the same session row;
  - the same key and the same `now`.

  `key_names` filled every `Place::Key`. The only producer of such a place is the session row (`lay_after.rs:288`), so `handoff` filtered by `state.is_some()` is equivalent.
- **Draw.** The old draw and `panel_tail` filled keys from the keymap at draw time with `.keyed`. The new code uses the names of the last fit or lay with `.named`. A fit runs after each message, and `fit_shown` runs before a draw when the model is unfit, so the names come from the same keymap. The only edge is frozen rows across a keymap change, where they keep the old name until refreeze. That is negligible. The cursor, the selection, the play rects and the cursor position are the same code, moved.
- **Code asks.** `chat_tail` and `chat_window` give the same rows and start as before.
- **Refit.** `Refit` runs `cycle(Fit)` under the old condition. The no-op arm returns no outs. `before_event` skips `Keep` for `Refit` as it does for `Fit`, so a skipped refit is the same as no message.
- **Step click.** The file case now goes through `events::agent_msg` → `Out::OpenStepFile` → `open_step_file` with the same output. The toggle case is unchanged. `lift` gives `output: None` for the transcript's own `OpenStepFile`, the same as before.

## Pass-3 findings

- **F1: closed.** `fit_shown` decides nothing.
- **F2: closed.** `click_step` is a message, and the root only opens what the group gives.
- **F5: closed.** The new test catches a lost refreeze.
- **F3: closed in part, and stated honestly.** `run_steps` is the one reader of `Item::Tools`. `toggle_step` left the decision key. The f90072cd message names what is left, and the graph lists it: `click_step → ChatView.step_file_at`, `settle_window → ChatView.drawn/start_rows`, `settle_tail → Threads.get`.
- **F4 (pass 3): closed** by 9a29dc1b. The message names the defect and its cause, and the wait uses `WITHIN` (30 s).

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `agent/view_reads.rs:5,61` | medium | PILLAR-11 / ADR 0048 (pillar ownership) | The agent pillar now names the docs pillar: `use crate::core::docs::editor` to pass `shown_to_source_in` into `link_texts`. At the base no production module of `core/agent` named `core::docs`. The commit says "so that the transcript names no other pillar", but the group in the same pillar does. The graph shows `core/editor: core::docs::editor::geometry::map::fn` in the `agent` row. | Move the geometry map into `shared`/`text`, or let the root pass the map (`Agent::link_texts(map)`) |
| F2 | `agent/view_draw.rs:45` `Agent::after_lines`, `transcript/chat_view_msg.rs:301` `ChatView::after_lines`, `agent/steps_at.rs:24,30` `Agent::step_at_cursor` and `step_file_under_cursor`, `transcript/shown.rs:120` `Shown::keyed` (and its `keys` field) | low | S6 "a pillar gives out only its interface"; door for tests | These `pub` items now have no production caller, only tests. `after_lines` is new, and `step_file_under_cursor` lost its last caller with F2. They widen the pillar interface for tests without `cfg(test)`. | Delete them, or have the tests go through `lay_after` + `chat_tail` / `tail_lines` and `click_step` |
| F3 | `transcript/chat_view_msg.rs:36-41,196-197` | low | dead code | `ViewMsg::Tail(Vec<Row>)` is never built, not even in tests. `ViewMsg::After { rows, names }` is built only by tests. So the view's messages still carry `Row` beside `LayAfter`/`LayTail`, and the group's message type names `Row` through `Msg::View`. | Remove `Tail`, and port the tests of `After` to `LayAfter`, or fill `live` in a test helper |
| F4 | `ui/chat.rs:111` (`fr.play_buttons = play`), `app/decor_ask.rs:37` (`near(start, h)`) | low | Tests (COMP-4 coverage) | Neither the play rects of the shell blocks nor the code asks around the window start are tested. Both mutations survive the whole suite. The gap exists at the base too (no test names `play_buttons`), but this pass moved both lines. | Add a test that a click on the play button of a shell block in the transcript runs it, and a test of the asks of a scrolled window |
| F5 | `agent/mod.rs`, `transcript.rs` (`pub use chat_view::{ChatView,…}`), `reads.rs:144` `Agent::view` | low | claim B accuracy | `ChatView` cannot be named outside the pillar, but `pub fn Agent::view(&self) -> &ChatView` still gives the root every `pub` method of the view. Only 3 root tests use it (`.shown()`; `chat_shown()` exists). | Make `view()` pillar-private, and switch those tests to `chat_shown()` |
| F6 | `tests/ui_panes/links.rs:772` | low | Tests | The `#[tokio::test]` calls the sync `wait_for`, whose `thread::sleep` blocks the current-thread runtime. `wait_for_async` exists for this case. It is harmless here, because the loop needs no other task. | Use `wait_for_async(...).await` |

## Verdict per commit

| Commit | Verdict |
|---|---|
| f2c8a96d `AfterFacts`, `lay_after`/`lay_tail` | accept with F2 and F3 |
| ea457d7d chat view into the transcript | accept with F1, F4 and F5. The tests moved with paths only, and the snapshots are byte-equal |
| 9a29dc1b links scroll bound | accept (F6 is a nit) |
| f90072cd refit, step click, `run_steps`, refreeze test | accept. F1, F2 and F5 of pass 3 are closed, and F3 is closed in part and stated honestly. `step_file_under_cursor` is now test-only (F2) |

Overall: I found no behaviour change, and every gate passes. F1 is a new edge from the agent pillar to the docs pillar and should be fixed before the pillar counts as closed. F2–F6 are clean-ups.
