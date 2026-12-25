# Critic review: agent pillar pass 8 (s6-agent8, base 34843b33, head d1cd51e6, 10 commits)

My clone is `/data0/tmp-s4/critic-s6-agent8/src` at d1cd51e6. I undid each mutation and each compile experiment by restoring the file from a copy, and `git status` is empty afterwards. The patches and logs are in `/data0/tmp-s4/critic-s6-agent8/muts/`. I deleted the target.

## Gates

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5582 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 34843b33` | pass. Five numbers went down and none went up: core_cross 520→483, split_structs 55→53, decisions_outside_owner 226→219, platform_to_pillar 139→137, root_fan_out 40→39 |
| `.githooks/commit-msg`, 10 messages | pass. The user is author and committer. No message has a `Co-Authored-By` line or AI attribution. I checked that the hook does reject a bad header |
| Snapshots | `git diff 34843b33 HEAD -- tests/snapshots` is empty |
| Interface | `agent/mod.rs` gives out 43 names, plus the 4 items of `lay`, so 47. That matches the report |
| Version | `Cargo.toml` is unchanged, as in the earlier stacked passes. The PR gate must bump it |

## 1. Behaviour

- **Tabs (128a631d).** I checked each `sides()` read against its fact, and they match one for one: `session_of`, `shown`, `of(s)` with `key`/`fork`/`input`, and `fork_tabs`. `zendo_name` now walks `0..SESSIONS` through `side_tabs` with a filter on `fork == Some(id)`. That is the same as `forks()`. `closed_side` now also compares the key of `Out::Late`. The child echoes the key it was given, so the result is the same.
- **Board (c6f8209b).** The facts give the same values that the tests read before (`dir`, `repo`, `live_posts().expired()`, `history().count()`, `msg(id).is_some()`, `taken(repo, r)`).
- **Thread constructors (4dfe91f4).** I compared all ~90 call sites with the base. Each constructor maps its arguments to the same fields in the same order. In `TurnEnd`, `held` is still computed before `key` moves. In the question path, the four `Choice` arms and the `_ => return false` arm are unchanged.
- **InputOut/AtKey (4e092cec)** is a pure move. **Held (7e6b243d)** has the same fields, now read by value.
- **Conversation (d1cd51e6).**
  - `hold_said` keeps the order: cancel, late, start, then the late flash last.
  - `image_said` keeps `Named`→`LabelImage` inside the group.
  - `Forget` goes to `Msg::send`, and `naming_off` still drops `ImageAskApi` (now in the agent).
  - `ChatOut::Do` still becomes `Out::Ask(Cmd::ChatInput)`.
  - `HoldStart` still takes the queue before `StartCli`.
- **Chat service.** `files_listed`, `chip_opened` and `files_dropped` are the old arms, split up. The answer of each is wrapped once into `agent::Msg::{FilesListed,ChipOpened,FilesDropped}`, then routed as `conversation::Msg::chat_news`.

## 2. Answer types (ADR 0043 addendum)

| # | What I planted | Result |
|---|---|---|
| c1 | `chip_opened()` returns `FilesListed::listed(..)` | E0308 |
| c2 | `files_listed()` returns `ChipOpened::opened(..)` | E0308 |
| c3 | the runtime builds `FilesListed(ChatRead::..)` directly | E0423 (private field) |
| c4 | `agent::Msg::FilesDropped(files_listed(..))` | E0308 |
| c5 | the `DroppedFiles` arm of `chat_read` returns `files_listed(..).into()` | **compiles**. This is the same limit as pass-7 c6 and F2: `chat_read` returns `agent::Msg`. The addendum does not claim the dispatch, and the body of d1cd51e6 does not overclaim. Note only |

## 3. Facts are reads, and the base types are plain data

- `Tab` and `Held` are plain data: `Clone`, `PartialEq`, pub fields, no handle. `ChatAsk`, `ChatRead` and `Opened` are plain enums.
- The root reads the facts where it read the getters before. I found no new decision in the root: `side_info::zendo_name`, `fork_io::checkout_of` and `attention` do the same lookups as at the base, and `decisions_outside_owner` went down by 7.
- The six board facts have no reader in production; only tests read them (F4).

## 4. Mutations

Each ran under `timeout 600` with `nextest --workspace --exclude zendo-checks`. All 18 were caught.

| # | Mutation | Caught by |
|---|---|---|
| m01 | conversation: `Named` does not reach the chip | 4, among them the agent group test and 2 flows |
| m02 | conversation: the late flash dropped | 3, among them `conversation::tests::the_waiting_view_tells…` |
| m03 | conversation: `ChatOut::Do` dropped | about 20 flows |
| m04 | conversation: the outs of the hold dropped | 8, among them the conversation test |
| m05 | agent: `HoldCancel` maps to the wrong slot | `the_group_asks_the_agent_in_order` |
| m06 | agent: `HoldStart` takes no queue | `handoff::queued_questions_go_to_the_input` |
| m07 | `Msg::FilesDropped` not routed | about 15 |
| m08 | `Msg::ChipOpened` not routed | 3 |
| m09 | `Msg::FilesListed` not routed | 2 |
| m10 | runtime: `image` flipped in the chip open | 3 |
| m11 | runtime: `files_listed` gives no files | 2 |
| m12 | **F1**: `procs::stop(pgid, !force)` | `a_stop_by_force_kills_a_group_that_ignores_the_end` |
| m13 | **F3**: metadata before review | `a_job_turn_starts_the_review_before_the_metadata` |
| m14 | `Tab.input = 0` | 2, among them `tab_reads::tests` |
| m15 | `Held.stopped = None` | `handoff::ctrl_o_again_stops…` |
| m16 | `board_posts` negated | 2 board tests |
| m17 | `question_move` with up and down swapped | 1 (a board flow). That is thin, but the mutation is caught |
| m18 | `thread_turn_end` with `held: false` | 3 |

## 5. Pass-7 findings

| Finding | Status |
|---|---|
| F1 | Closed. The test is real (`trap '' TERM`, own group, SIGKILL status 9) and catches m12. It uses `Drop` for cleanup and `wait_until` with no sleep |
| F2 | Left to the integrator, as the report says. c5 is the same limit |
| F3 | Closed (m13) |
| F4 | Closed. The match is now exact (`== RecapRead::read(true, None)`) |
| F5 | Closed. `pillars.md` names the four target groups as design. The progress moved to the plan |

## 6. COMP-2, doors, `cfg(test)`, `testing`

- No model field became public, and no `cfg(test)` re-export was added. The pass does not use the `testing` feature; the only new test import is `zendo_test_support::testing::waits`.
- The pass adds three `#[cfg(test)]` read methods: `Side::input` and `Side::waits` (they were `pub` before) and `Conversation::images_idle`. These are reads, not doors. The agent `mod_tests` reads the image state of the grandchild through the last one (F5).
- No sibling names a sibling. But the agent group still names types of grandchildren. `wrap.rs` uses `conversation::chat_input::{ComposerMsg, EditMsg}` and `composer::{tools, window}`. `mod.rs` re-exports `ComposerMsg`, `EditMsg`, `AT_ROWS`, `shown_chip` and `CONTINUE` from inside the conversation. `chat_input` is `pub(in crate::core::agent)`, the same visibility as the inside of `background_work` in pass 7 (F1).
- The transcript stays a child of `Agent`. The reason is recorded in the plan and in the commit body. The design in `pillars.md` puts it into `conversation`, so the plan holds the gap. That is acceptable.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | body of d1cd51e6; `agent/wrap.rs`, `agent/mod.rs` | low | COMP-5, commit accuracy | The body says "so no group names a type of a grandchild". But `Agent::input`, `edit`, `window` and `chip_*` take `ComposerMsg`, `EditMsg` and `window::Msg` of `conversation::chat_input`, and `mod.rs` re-exports five items of the conversation's children. This is not a break of COMP-2 (parent or sibling), but the claim is false | Reword the body in the PR text, or let `conversation` re-export the message types and constructors that the agent forwards |
| F2 | `agent/said.rs` lines 1–4; `agent/wrap.rs` line 3 | nit | doc accuracy | The doc of `said.rs` still says "``Agent::image_said`` stays in `mod.rs`…", and "the connection and the hold". `image_said` is now in `conversation/said.rs`, and the hold is in the conversation. `wrap.rs` cites `Msg::agent(chat_input::News::..)`, but the `From<chat_input::News>` impl is gone | Update both docs |
| F3 | `runtime/agent/perform_agent.rs` `chat_read` | nit | ADR 0043 addendum | c5: an arm can chain the answer of another chat read. The addendum is accurate; this is the same limit as pass-7 F2 | Optional: give `chat_read` a typed return, or note it in the PR |
| F4 | `agent/board.rs` `board_dir…board_taken` | nit | interface size (S6) | Six public facts whose only readers are tests. `board_posts() -> Vec<bool>` is a weak type | Keep them and note them as test reads, or fold them into one plain `BoardFacts` |
| F5 | `conversation/reads.rs` `#[cfg(test)] images_idle`; `agent/mod_tests.rs:348,369`; `conversation_tests.rs` image test | nit | COMP-4 | The agent tests read the state of a grandchild through a `cfg(test)` read. The conversation image test says "the name goes to its chip" but does not check the chip (m01 is still caught elsewhere) | Assert the chip label in the conversation test, and drop the agent-level read of `images_idle` |
| F6 | `docs/zendo/internals/pillars.md` | nit | clarity | "`Agent` holds only them and the root (COMP-7)": it is not clear what "the root" means here | For example: "`Agent` holds only them and routes between them (COMP-7)" |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 128a631d tabs as facts | accept |
| c6f8209b board as facts | accept with F4 |
| 4dfe91f4 thread constructors | accept |
| ac37ade3 exact recap match (F4 of pass 7) | accept |
| 5a979a4a review before metadata (F3 of pass 7) | accept |
| 6ad9ee90 kill signal (F1 of pass 7) | accept |
| e4d126bc pillars names four groups (F5 of pass 7) | accept with F6 |
| 4e092cec InputOut/AtKey to base | accept |
| 7e6b243d Held as a fact | accept |
| d1cd51e6 conversation group, chat service | accept with F1, F2, F3, F5 |
