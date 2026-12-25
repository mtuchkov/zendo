# Critic review: agent pillar pass 9 (s6-agent9, base d1cd51e6, head 2fd1c77e, 6 commits)

My clone is `/data0/tmp-s4/critic-s6-agent9/src` at 2fd1c77e. I restored each mutation with
`git checkout HEAD -- <file>`, and `git status` is empty afterwards. The patches, logs and
`results.txt` are in `/data0/tmp-s4/critic-s6-agent9/muts/`. I deleted the target.

## Gates

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5585 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base d1cd51e6` | pass. Only `graph_core_cross_edges` changed (483→482). `parent_doors` is still 24 and `model_changers` is still 0 |
| `.githooks/commit-msg`, 6 messages | pass. The user is author and committer. No message has a `Co-Authored-By` line or names an AI tool |
| Snapshots | `git diff d1cd51e6 HEAD -- tests/snapshots` is empty |
| `pillars.md` | `status: draft`. It has exactly 1,000 words by the rule of `doc_limits.rs`. The changed text is design |
| `cfg(test)` / `testing` | No `cfg(test)` re-export, and no `testing` feature or Cargo change. One new `#[cfg(test)]` read, `Conversation::view_in_test() -> &ChatView`. It is a read, not a door (F3) |

## 1. Behaviour (compared with the base)

- **Routing.** I checked these old paths against the new ones:
  - Old: `Agent::route` for `Msg::Transcript` and `Msg::View` (`view::before_event`, `rounds::update`, `view::view_msg`, `lift::transcript_said`, `out::view_said`). New: `Conversation::route`, `transcript::rounds::update` (which now calls `before_event` itself), `transcript::view_rounds::update`, `Conversation::transcript_said` and `said::view_said`. The same order and the same arms.
  - In `ViewOut::Step`, the old code ran `before_event` and then `transcript::update`. The new code calls `rounds::update`, which does the same thing for a `Step`.
- **Outs.** The guarded `T::Queued` arm still puts the queue back into the input for `session_of(key) < SESSIONS`, and other threads still go up as `Out::Queued`. `T::OpenStepFile` still gets `output: None`. `T::Late` stays in the group. `Held` still pushes `Reload` first and then `hold_turn_ended(slot_of_key)`. `Reply` still goes to `Agent::replied`.
- **`event::news`.** The old code called `transcript::update` and dropped every out except `Late`. The new code goes through `Conversation::update`, so other outs would now be lifted. But `Msg::News` returns only `[Late]` or `[]`, so the behaviour is the same.
- **Constructors.**
  - The 24 thread constructors and the 4 `Choose` constructors are identical, now in `conversation/thread_msgs.rs`.
  - The view constructors and `view_lay` are one for one.
  - `settle_*` and `transcript_*fit` are one for one.
  - The chip and tools constructors in `chat_input/kinds.rs` and `window.rs` build the same `window::Msg` and `tools::Msg` variants.
- **Facts.** `view_reads`, `view_draw`, `steps_at`, `answers` and `threads` forward one for one. `link_texts` still passes `row_map::shown_to_source_in`.
- **Governance tests.** The edits to `core_update.rs` and `ink_source.rs` change only paths. No assert got weaker.

## 2. Test helpers and rewritten tests

- **`support_tests.rs`.** `items`, `busy`, `transcript`, `to_thread` and `to_view` only send `Agent::update` messages. `chat_view` reads. No helper writes a field.
- **`entry_in_test`.** It is now `pub(in …transcript)`. Outside the transcript, only `steps_at_tests` (the conversation's own test) calls `view.update` on its own fields.
- **Sample of 12 rewritten tests, each compared with the base version:**
  - `a_view_at_the_end_stays_there_…`, `a_fit_settles_its_window_…`, `the_walk_to_the_next_guess_…`, `the_counts_arrive_after_…`, `the_frozen_rows_keep_the_limit_…`, `the_threads_shown_in_turn_…`, `an_event_of_the_agent_leaves_the_rows_…`, `the_group_lays_the_rows_that_the_view_asks_for`, `the_waiting_view_and_the_transcript_talk_in_the_group`, `the_group_tells_when_the_agent_can_take_a_job`, `running_turn_app` (and the tests that use it), and `the_transcript_lays_the_rounds_on_its_own_data` (moved).
  - Each assert is unchanged. Only the setup changed. The setup now also runs the view's `Keep`/`follow` and lifts the outs, and no assert depends on that.
- **Two setups that are equivalent but not identical:**
  - `busy` uses `Msg::thread_hold`, which pushes the question as a user item and sets `busy`. That is why `…status_of_the_turn` now pushes 4 items plus the question.
  - `off_step` now reads `rows.step_at(cursor)` plus `run_steps`, which is exactly what `ChatView::step_toggle` decides.

  Same strength.

## 3. COMP-2

The conversation and its children name no sibling group: no `connection`, `background_work`, `side_chats`, `terms_io`, `board_link` or `names`. The transcript names no `chat_input`, `hold` or `images`. `Agent` routes between the groups (`said.rs`). See F1 for the grandchild types.

## 4. Mutations (each run under `timeout 600`, nextest --workspace --exclude zendo-checks)

All 14 were caught.

| # | Mutation | Caught by (examples) |
|---|---|---|
| m01 | queued questions of a session go up instead of back into the input | `conversation::tests::the_queue_of_a_session_goes_back…` |
| m02 | `News` never tells `Late` | 3, among them `event::tests::a_late_event…` and `handoff::claude_code_starts_if_the_turn_does_not_stop` |
| m03 | `before_event` drops `ViewMsg::Keep` | 1: `the_cursor_keeps_its_text_through_events…` (thin) |
| m04 | `before_event` drops `Replayed` | 1: `a_draw_after_events_of_the_agent_shows_the_end…` (thin) |
| m05 | `view_rounds` does not go on with `Settled` | 7, unit tests and flows |
| m06 | `settle_window` stops after one round | 2, among them `rounds::tests::the_transcript_lays_the_rounds…` |
| m07 | `C::Held` does not route `hold_turn_ended` | 4, among them `ctrl_o_during_a_turn_waits_for_its_end` |
| m08 | an image name does not reach its chip | 4 (agent and flows) |
| m09 | `chat_window` with `!on` | 1: `the_asks_of_the_code_follow_the_window_of_the_chat` |
| m10 | `follow_at` gives `None` | 14 |
| m11 | `transcript_selects` negated | 16 |
| m12 | `chip_scroll` with the rows negated | 1: `the_wheel_and_the_keys_move_by_the_rows_on_the_screen` |
| m13 | `T::Open` becomes `KeepSession` | 6 flows |
| m14 | `HoldLate` maps to the wrong slot | 2 |

## 5. ADR 0043 addendum and F4

- **The addendum is accurate.** It says the dispatch does not prove that each arm calls the function of its own effect, which is the case of pass-8 c5 (`DroppedFiles` returning `files_listed(..)`). It also says the review checks the arms. The front matter calls it auto-approved for the user's final review.
- **F4's reason holds.** Only tests read the board facts. `board_posts`/`has`/`taken`/`history` are read only by `tests/chat/board.rs` waits and `board_tests`. `board_dir`/`board_repo` are read only by the MCP server of the test (`tests/chat/board.rs::server`) and `new_tests`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `agent/mod.rs:74-83`, `agent/reads.rs:4`, `agent/view_draw.rs:4-5,17`; body of c4d3966a | low | COMP-5, commit accuracy | The body says "`Agent` names no type below the conversation but what the conversation gives out". But cc9d95a4 moved the transcript under the conversation as `pub(in crate::core::agent) mod transcript`, and `Agent` names its types directly: `conversation::transcript::{Thread, Threads, Drawn, Shown}`, `transcript::lay::{Known, after::*, chips::chip_inks}`. `Agent::known` also builds the transcript type `Known`. This is the pass-8 F1 pattern again with the transcript in place of `chat_input`. It does not break COMP-2 (no parent or sibling is named) | Let `conversation` re-export `Thread`, `Threads`, `Drawn`, `Shown`, `Known` and the `lay` items, and use those in `Agent`. Or reword the claim in the PR text and record the gap in the plan |
| F2 | `conversation_tests.rs:90-106` | nit | COMP-4 (pass-8 F5, half done) | The agent tests now check the chip and the session end, as claimed. But the conversation test still asserts the `cfg(test)` read `images_idle()`. It says "the name goes to its chip" and does not check the chip, though `Conversation::chip_labels` exists | Assert `c.chip_labels(n)` after pasting into an input, and drop `images_idle` |
| F3 | `conversation/reads.rs:169-181`; `support_tests.rs` | nit | COMP-4 | The agent-level helpers name grandchild types (`conversation::transcript::{ChatView, Msg, ViewMsg}`), and they read the view through the new `cfg(test)` `view_in_test`. These are reads and messages, not doors. Note only | Optional: read through the `Agent` facts (`transcript_rows`, `transcript_row`) where a test only needs the rows |
| F4 | `governance/ink_source.rs:37` (111 cols); ADR 0043 addendum line "…of the dispatch" (>100) | nit | style | The path rename and the addendum left lines over 100 columns. No check catches them | Wrap them |

## Verdict per commit

| Commit | Verdict |
|---|---|
| cc2ba5d7 tests set up threads by messages | accept |
| cc9d95a4 threads and view into the conversation | accept with F1 (re-opened grandchild names) |
| c4d3966a chat input messages built in the conversation (F1, F5 of pass 8) | accept with F1 (claim too broad) and F2 |
| 17493907 docs (F2, F6 of pass 8) | accept |
| a57d7313 ADR 0043 addendum (F3 of pass 8) | accept with F4 nit |
| 2fd1c77e plan | accept. Consider recording F1 as a gap |
