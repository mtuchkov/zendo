# Critic of R1 part K (critic-r1k)

Head 2185319ca8b1924c5501c8545ec3f69366488132 (branch r1k, 3 commits on 938dd936). Clone
/data0/tmp-s4/s6/crit-r1k, target /data0/tmp-s4/s6/crit-r1k-target (deleted at the end). Logs
/data0/tmp-s4/s6/crit-r1k-logs/.

## Verdict

Accepted with findings: one medium (a coordination row that meets the three debt conditions by the
decisions of the change itself), three low. The moves keep the behavior, the decisions sit in the
owner's `update`, every key went down in the commit that moved it, and the full check is green.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| 1 | r1k-classes.md row 102, `core::app::terminal::insert_output → core/agent` | medium | test of the user (debt), D-RK2, D-RK5 | Marked coordination with "data of the root: the name of the terminal from the keymap; results fall on the root: the flash". Both clauses contradict the change's own decisions. D-RK2 says a flash that X can give by `Out::Flash` is a result of X, and D-RK5 says words that the root builds from its keymap are event data. Every other result is a message to the agent: `input_drop_pick`, `next_pick` (input of the agent), `result_text` and then `input_type`. The root reads `terminal_results` and `result_text` only to command the agent. All three debt conditions hold: the event can carry the names of the terminals by slot, and the agent names its own forks from `zendo_id`. | Move it: the agent takes `InputWish::TerminalResult { slot, names, none_words }`, picks the next terminal and gives the text and the flash itself. Or name a clause that truly holds. If none holds, it is debt. | open |
| 2 | `agent/wish_input_tests.rs`, `agent/sides_back_tests.rs` | low | COMP-4 | Two moved decisions have no component test that fails when the decision is removed. (a) In `spec_task`, removing the Claude Code block (`task.blocks` + `cli_blocks`) breaks only the flow test `zendo::editor note_to_spec::no_task_goes_into_the_input_of_a_claude_code_session`. `the_task_of_a_spec_goes_while_claude_code_does_not_run` covers only the slot where Claude Code does not run. (b) In `reopen_sides`, removing `side_refork` breaks only the flow test `zendo::chat side_chats::a_stopped_agent_keeps_the_side_chats_read_only`. The `fork` branch (`side_waits`) and the put back of an unsent first question have no component test either. | Add agent component tests: a slot where Claude Code runs blocks the task (`Told::CliBlocks`, the thread item, the input unchanged); after `ReopenSides` the side tab asks a refork, a fork tab waits, and an unsent first question goes back into its input. | open |
| 3 | `agent/wish_input.rs` `Agent::answer` (l.163-183) | low | COMP-3 (one routing rule) | `answer` copies the list of command outs (`LinkAsk`, `TermsAsk`, `Ask`, `ChipCancel`) that `app::events::agent_update` routes. If a new command out is added to `agent_update` but not to `answer`, the group drops it without a word in every `answer` call (paste, question send, side refused, reopen sides). | Use one predicate, such as `Out::is_command()` in the agent pillar, in both places. | open |
| 4 | r1k-classes.md row 12 / D-RK4 `chat::toggle_chat` | low | test of the user | The example in the user's test ("asks 'is the chat shown?' and sends hide/show, where X could decide on toggle") describes this function. By the letter it is coordination: the hide cancels `step_read` and moves the focus, and the show runs `open_panel`. The implementer already flagged this, but the classification still contradicts the user's own example. | In the user's review, name D-RK4 as an open question and give the alternative: the agent takes `Toggle` and returns `Hidden` or `WantsShow`, and the root does the focus, `step_read` and `open_panel`. | open |

## Evidence

1. Classes. Rows read against the code at the head:
   - Coordination rows checked: 1, 12, 13/15, 14, 16, 18, 19, 20, 44, 62, 66, 74, 84, 88, 96, 99, 102, 103, 121. A real clause holds in each except 102 (finding 1). Examples:
     - `remember_input` writes `app.state.history` and saves.
     - `wheel_drag` tells the pointer `Shifted`.
     - `file_done` sends `TreeMove`, calls `library::done` and sets `state.moves`.
     - `close_side` → `close_tab` → `close_fork` for a fork.
     - `ask_agent` reads `cfg.offline`, then calls `chat::ask_question`.
   - All 11 debt rows checked the other way (5, 10, 40, 41, 45, 77, 78, 89, 90, 93, 98). Each reads only X and the event, and its results are messages to X, an X flash (D-RK2) or an X move command (D-RK3).
2. Moves:
   - Ownership. Each decision now runs in the owner's `update`:
     - `Wish::Input(InputWish::…)`, `Wish::QuestionBack` and `Wish::ReopenSides` in the agent.
     - `Event::Refused` in `Agent::event`; `Msg::QuestionNotSent` → `not_sent`.
     - `Moved { follow: Asked }` → `Out::MoveNow` in the storage.
   - The root no longer reads X in these functions. It builds only event data: slot, words, and `blocks_of` from the keymap and profile. `app-graph.md` loses exactly the 11 items and gains no new decision item.
   - Behavior kept, checked line by line against 938dd936:
     - the outs that `answer` drops are the outs that the root dropped (`input_of_key`, `sides_msg`, `take_pending`, `take_message`, `take_text`, `label_of`);
     - `slot_of` equals `slot_of_key` with the fallback now in `QuestionBack { fallback: app.state.session }`;
     - the last question is still read after the error, the queue and the turn end (none of them adds an `Item::User`);
     - `Out::Flash` → `info::flash(names.fill(..))`: `fill` replaces only `{agent}` and `{cli}`;
     - the `MoveNow` command goes after `keys_moved` in the same lane (`cmds.push(Cmd::File)`);
     - `Follow::Asked` has a single sender (`files_moves::move_file`).
   - Mutations (log `crit-r1k-logs/mut.log`, all killed by component tests):
     - 68336f4b: `AnswerKey::Up if empty` → `AnswerKey::Up` kills `the_keys_of_a_question_go_to_it_while_the_thread_asks`; `ImagesAsLinks` always flashes kills `the_group_tells_that_images_go_as_links`.
     - 33ec1da2: the draft dropped from `side_refused` kills `a_refused_fork_closes_its_tab_and_gives_its_draft_back`; the queue words always off kill `the_group_says_why_a_question_did_not_go`.
     - 2185319c: storage always gives `MoveNow` kills `a_move_from_the_name_of_a_waiting_move_waits_for_it`.
     - Extra (log `mut2.log`): removing the spec block or `side_refork` is caught only by flow tests (finding 2).
   - No door, `testing` hook, `cfg(test)` re-export, exception or text check was added. The only `#[cfg(test)]` lines attach the test files. New public names: `agent::{InputWish, AnswerKey, SpecTask}`, all payloads of `Msg::Wish` (a recorded fact only).
   - Snapshots and flow tests unchanged.
   - Keys per commit:
     - `graph_decisions_outside_owner`: 127 → 122 → 117 → 116;
     - `graph_core_cross_edges`: 242 → 241 in 68336f4b;
     - the graph is regenerated in each commit, and `zendo-checks` passes at 68336f4b and at 33ec1da2 (628/628 each).
3. Blocked rows: none claimed, and `/data0/tmp-s4/s6/patches` has no r1k patch. Nothing to check.
4. Full check at the head (`crit-r1k-logs/full.log`):
   - clippy `-D warnings` OK;
   - nextest 5828 passed, 0 failed, 14 skipped;
   - `cargo test --doc` OK;
   - `fmt --check` OK;
   - `baseline-check.sh --base 172b1108` OK (all five baselines).

   The three commit messages pass `.githooks/commit-msg`. The author and committer is the user. No attribution, no version bump.
