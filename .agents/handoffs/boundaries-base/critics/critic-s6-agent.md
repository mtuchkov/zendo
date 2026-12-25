# Critic review: S6 agent pillar, passes 1 and 2 (`s6-agent2`, base c3f04425, 15 commits)

Clone: `/data0/tmp-s4/critic-s6-agent/src`. I removed the targets afterwards. The logs are in `/data0/tmp-s4/critic-s6-agent/`.

## Overall verdict

**Accept with minor findings.** All checks pass. Behaviour is unchanged on every path that I traced. The pillar is closed: all 5 planted outside uses fail with E0603. Nothing reaches past the interface in non-test code. None of the findings below blocks the merge. All of them are small.

## Checks (item 9)

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo +1.100.0 clippy --workspace --all-targets` (own target-ci) | pass |
| `cargo nextest run --workspace` | 5525 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base c3f04425` | pass: no number above the base, no new exception |
| `cargo fmt --all -- --check` (head) | pass |

Baselines against the base: `graph_core_cross_edges` 629→563, `graph_cross_edges` 1203→1202, `graph_decisions_outside_owner` 238→235, `graph_root_fan_out` 44→42, `graph_public_model_fields` 139→137, `governance_exceptions` 87→85, `parent_doors` 26→24, `model_changers` 1→0, `test_arrange` 1→0. These match the claims.

## Behaviour (item 1)

- **`work_meta` (90907e89): equivalent.**
  - Before, the root returned early when nothing was lacking. Now it sends `Want{lacks:false}`, which gives `[]`.
  - `MetaStart` builds the same prompt and the same `RecapJob`. `Out::Prompt` gives the same `Cmd::Prompt{known:None, attach:[], reads:[]}` through `link::Msg::Send`.
  - The md filter is no longer applied at start. This is safe, because `rel` can only be queued by `Want{lacks:true}`, and that needed md.
  - `Answered` waits in the model. The root answers with `Now` in the same update (`take_if(rel==rel)`). With no text, the answer is dropped, as before.
- **Chip and tools keys (56974eb5): equivalent.**
  - `Enters`, `Clicked` and `Synced` behave like the old guarded `Enter` and `Leave`, because `Leave` only sets `cursor = None`.
  - Toggle and Confirm still need `doc_id`. Esc still comes first. `page.max(1)` is kept.
  - New no-op messages are sent: an unmapped chip key, a click with no cursor, and `enter` with a count of 0. They only reach `composer_mut`, which the sync after each message reaches anyway.
- **Constructors (a0ee27ea, 1e9d076f, 251ab626, 3922f4c2): equivalent.**
  - I checked the argument order at each call site where arguments share a type: `name_answer`, `meta_done`, `title_answer`, `title_moved`, `review_text`, `agent_ready(name, false, true)`.
  - `name_question` with no thread asks nothing, as before.
- **`RecapsNews` (3922f4c2): equivalent.** `perform.rs` does `jobs(..).into()` through `From<recaps::News>`, which gives `Jobs(Read(news))`.
- **`hold_again_at` (d4a4d952): equivalent** (stopped + HOLD_AGAIN, plus MOMENT at the caller).
- **Keys move (75ef7718): a pure move.**

## Mutations (item 2)

I broke 10 behaviours, one at a time or in independent batches, and restored each one. `git status` is clean.

| # | Mutation | Failing test |
|---|---|---|
| 1 | Name prompt without `{{TAKEN}}` | `asks::tests::the_question_for_a_name_comes_from_the_thread_of_the_session` |
| 2 | Chip window: Top becomes Bottom | `window::tests::the_chip_window_decides_its_scroll_keys` |
| 3 | Tools: Back does nothing | `tools::tests::the_tools_decide_their_keys_with_the_facts_of_the_root` |
| 4 | Meta: the answer goes into the wrong text | `jobs::tests::the_jobs_ask_for_what_a_file_lacks_and_answer_with_its_text_now` |
| 5 | `lacks_meta` inverted | `agent::tests::the_group_tells_whether_a_text_lacks_a_title_or_front_matter` |
| 6 | Root `meta_done` sends `None` | `editor agent_work::the_title_of_the_agent_comes_while_the_user_writes_again` |
| 7 | `From<RecapsNews>` gives `Jobs(Drop)` | `tree_worktrees work::recaps_on_request_and_when_idle`, `auto_recap_off_keeps_the_recap_on_request` |
| 8 | `title_question` without the `TITLE:` part | 9 tests in `editor float` and `note_to_spec` |
| 9 | Fuse chain with one round fewer | `chat board::the_fuse_holds_a_chain_until_the_user_asks` (the claim holds) |
| 10 | `hold_again_at` doubled, or returns `None` | **no test fails** (finding F4) |

## Printed-message tests (item 3)

| Test | Judgement |
|---|---|
| `msg_tests::the_answers_of_the_agent_group_are_a_message_of_the_root` | Stronger, because it now also checks `text`. Mildly brittle: it hard-codes the inner variant names `Chat` and `News` and the field order. Acceptable: no constructor-free alternative exists outside the pillar. |
| `perform_tests::a_command_of_the_agent_group_answers_its_child` (2 asserts) | Same strength or stronger: exactly one message, every field checked. Same mild brittleness. |
| `executor_tests` | Robust: it compares with the Debug output of `core_agent::Msg::from(LinkNews::ApiChecked(None))`, which comes from the interface. |
| `the_input_of_a_recap_answers_the_jobs` | Now checks only the news. The routing into the jobs is covered by the integration tests (mutation 7). Not weaker overall. |

## Visibility and doors (items 4 and 5)

- 5 plants, each gives E0603:
  - `agent::transcript` from `app/wake.rs`
  - `agent::meta` from `ui/thread.rs`
  - the private `agent::asks` from `docs/editor.rs`
  - `agent::jobs` from the runtime (`perform_docs.rs`)
  - `agent::transcript::lay::after` from `tests/chat/board.rs`
- No module that was private at the base was widened.
- No new public field, no new `*_mut`, and no `testing` feature in `agent`.
- Every user of the 12 `cfg(test)` re-exports and of `threads_mut` is a test or a `#[cfg(test)]` item. In `ui/thread.rs`, `ui/thread_ink.rs` and `ui/questions.rs` those items already existed at the base. No non-test code uses them.
- All named constants of the interface have outside users.

## Limits, test IDs, commits (items 6 to 8)

- `code_size` passes. `mod.rs` has 363 raw lines but is under 300 lines of code.
- New tests live in `*_tests.rs` and name their requirement IDs.
- All 15 messages pass `.githooks/commit-msg`. None has AI attribution. Each states what moved.
- Out-of-scope fixes:
  - The doctor fix (9b5e05e4) names the defect and its cause. I confirmed it works: my clone path contains "agent" and the test passes.
  - The forks doc-test fix (cf3205b5) names the defect and its cause. But the cause is 4efc8e2b on the same branch, so it is a fixup, not an outside defect (F6).

## Findings

| ID | Severity | Location | Finding | Suggested fix |
|---|---|---|---|---|
| F1 | minor (doc defect) | `agent/mod.rs`, `enum Msg`, from 251ab626 | The doc comment of `QuestionNotSent` ("The question of the thread `key` did not go…") now sits above `NameQuestion`. `NameQuestion` carries two unrelated doc paragraphs, and `QuestionNotSent` has none. | Move the COMMAND-7 paragraph back above `QuestionNotSent`. |
| F2 | minor | `chat_input/window.rs` (`Msg::Scroll`), from 56974eb5 | `window::Msg::Scroll { by, width }` is constructed nowhere, not even in tests. rustc does not warn, because the enum is reachable through `agent::Msg`. | Delete the variant and its match arm. |
| F3 | minor | `meta::Msg::Done` (90907e89), `tools::Msg::Enter` (56974eb5) | Production no longer constructs these variants. Only tests do (`meta_tests`, `jobs_tests:182`, `tools_tests`, `input_tests`, `facts_tests`), so those tests drive a path that the program does not take. | Move those tests to `Answered`+`Now` and `Enters`, and drop the old variants. Or record them for pass 3. |
| F4 | minor (TDD) | `Agent::hold_again_at` (d4a4d952) | A new public fact with no test. Doubling it or returning `None` fails no test, so the wake after a stop (HANDOFF-1, VIEW-9) is unguarded. I did not check whether the base had the same gap, but no test was deleted here. | Add a unit test in `mod_tests` or `reads`: after a stop at `t`, it gives `t + HOLD_AGAIN`. |
| F5 | minor | `transcript.rs:185` (4efc8e2b) | `#[cfg_attr(not(test), expect(dead_code, reason = "only the tests read the key"))]` on `Out::Late(String)`: production data that exists only for tests. It is the only `dead_code` suppression in `zendo-core`. | Make it `Late` with no payload and let the tests check the effect, or record it for pass 3. |
| F6 | minor (history) | 1783d881 to 251ab626 | 1783d881 left imports out of rustfmt order, fixed only by cf674356. 4efc8e2b left `cargo test --doc` failing, fixed by cf3205b5. So 5 and 4 intermediate commits fail CI checks, which hurts bisect. | Fold cf674356 into 1783d881, and cf3205b5 into 4efc8e2b. |
| F7 | info | `Cargo.toml` | None of the 15 commits raises the version (0.165.118 stays), against the AGENTS "Commits" rule. Fine if the stack gets its bump at PR time. | Bump before the PR. |
| F8 | info (known gaps) | branch | The known gaps are honest, but only partly recorded. `mod.rs` comments record the chat-view model, Background/AgentLog (D-S6-1) and the `cfg(test)` re-exports (step S6 items 5 and 8). `ui/thread*` and the chat-view decisions (goal 2) are recorded only in `/data0/tmp-s4/s6/agent-pass1.md`, outside the repository. The S6 line of the plan file still says only "Code navigation done". | Add the agent status (78 names, cause, pass-3 list) to the S6 entry of the handoff plan. |
| F9 | info (design) | `work_meta::ask_for_meta` | The root calls `Agent::lacks_meta(text, note)` and sends a bool. The decision runs in pillar code, but it is invoked from the root. `meta_start` already sends the text and `note`, which would be more uniform. | Optional: send the text and `note` in `Want`, and let the jobs decide. |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 9b5e05e4 test(doctor) | accept |
| 75ef7718 keys to `shared::agent` | accept (pure move) |
| 6865b784 fuse by messages | accept (mutation 9 confirms) |
| d4a4d952 threads and hold not via root | accept with F4 |
| 1783d881 interface | accept with F6 (fmt) |
| 4efc8e2b close the pillar | accept with F5, F6 (doc test) |
| cf3205b5 forks doc test | accept (fixup of 4efc8e2b, F6) |
| a0ee27ea constructors of six children | accept |
| 1e9d076f title prompt and review parser | accept |
| 251ab626 name question in the group | accept with F1 |
| cf674356 chore imports | accept (fixup, F6) |
| 90907e89 metadata in the jobs | accept with F3, F9 |
| 3922f4c2 link, jobs, chat constructors | accept |
| 56974eb5 chip and tools keys | accept with F2, F3 |
| 8bf132fc `ran` test into the pillar | accept |
