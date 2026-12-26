# Critic of R1 part K, round 2 (critic-r1k2)

Head a995ea2598423a417f6aa4ffc95fae1994aae885 (branch r1k, 4 commits on 2185319c). Clone
/data0/tmp-s4/s6/crit-r1k2, target /data0/tmp-s4/s6/crit-r1k2-target (deleted at the end). Logs
/data0/tmp-s4/s6/crit-r1k2-logs/.

## Verdict

Accepted with four low findings. The change has no medium or high finding.

The round-1 findings are fixed as follows:

- M1: row 102 moved; the agent picks, types and flashes.
- L2: the tests are added, and the implementer's mutations M-a to M-d are plausible.
- L3: `Out::is_command` is used in both places, but the arms stay duplicated (finding 3).
- L4: done by D-O7; the agent decides the toggle.

The full check is green, every key went down in the commit that moved it, and nothing rose.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| 1 | `agent/wish_tests.rs` `the_chat_key_hides_the_chat_or_asks_the_root_to_show_it` | low | COMP-4, PANES-15 | The test asserts `g.chat_pinned().is_none()` after the hide, but it never pins the chat first, so the assertion holds anyway. Mutation MC removed `self.route(Msg::view_unpin(), at, out)` from `Wish::ToggleChat` (wish.rs:144), and it survived: 3182/3182 tests of `zendo-core` and `zendo` passed. The unpin is part of the moved decision and has no test. | Pin before the second toggle (`g.update(Msg::view_pin("all".into()), now)`), then assert `chat_pinned() == None` after `ToggleChat`. | open |
| 2 | `agent/wish_input_tests.rs` `the_result_of_a_terminal_goes_into_the_input` | low | COMP-4, TERM-31 | Only one terminal has a result, so the test does not check the choice of the next terminal. That choice now lives in `Agent::terminal_result` (`order[next.unwrap_or(0)]`). Mutation MB (`order[0]`) is caught only by the flow test `zendo::sessions_term terminal_output::alt_o_again_goes_through_the_terminals`, not by a component test. | Add a component test with two terminals that have results: two `TerminalResult` wishes in a row put the result of different terminals into the input. | open |
| 3 | `app/events.rs` `agent_update` (l.37-45) with `app/events_said.rs` `asks_said` | low | COMP-3 (one routing rule; round-1 L3) | The guard `other if !other.is_command()` comes first, but the four command arms stay below it, plus a trailing `other => rest.push(other)` that can no longer be reached. The same four arms are also in `asks_said`. Suppose a new variant goes into `is_command` and into `asks_said` but gets no arm in `agent_update`. Then the variant falls to `rest`, and every caller that drops the rest (`chat::input`, `Agent::answer` callers) drops the command silently. So the rule still has three lists to keep in sync. | Use `o if o.is_command() => asks_said(cmds, o), o => rest.push(o)` in `agent_update`: make `asks_said` visible to `events`, or move it there. | open |
| 4 | `agent/out.rs` `Told::ChatWantsShow`, `app/chat.rs` `toggle_chat` | low | COMP-3 (one out per meaning) | The agent already has an out for "the root opens the panel": `Out::OpenPanel`, which comes from `ViewOut::Open` (`conversation/said.rs:109`). `agent_said` already answers it with `chat::open_panel` (`events_said.rs:70`). `ChatWantsShow` is a second name for the same thing, and `toggle_chat` has to match it by hand. | `Wish::ToggleChat` pushes `Out::OpenPanel` (or routes the view `Open`), and `toggle_chat` keeps only the `ChatHidden` branch. `agent_said` then opens the panel at the same point in the step as now. | open |

## Evidence

1. **Classes.**
   - Rows 12 and 102 are now debt. Both meet the three debt conditions under D-O7 and D-RK5.
     - Row 102: the names of the slots are the screen names that the root builds (`ui::cli::name`), so they are event data. The rest is the agent's own `terminal_results` and `result_text`, and the results are input messages and its own `Out::Flash`.
     - Row 12: `chat_shown` belongs to the agent. The effects on the root follow the out of the agent.
   - Coordination rows read against the code, beyond the 19 rows that round 1 checked: 9, 38, 47, 53, 62, 66, 84, 85, 87, 96, 99, 121. A real clause holds in each. Examples:
     - `fork_side` reads `app.state.session(...)` (root state).
     - `close_children_of` → `end_fork` takes the session from `app.state` and saves it.
     - `ask_agent` asks through `chat::ask_question` with the root scope.
     - `rewrap` takes its wrap from `ui::layout` and `ui::column`.
     - `jump_to` sets the focus and goes through `when_open`.
     - `transcript_text` returns the text to the caller and gives no command to X after the read.
   - Debt rows the other way: all 13 are moved. Round 1 checked 11; rows 12 and 102 are checked above.
2. **The moves.**
   - The decision of each item now runs in the agent's `update`:
     - `InputWish::TerminalResult` → `Agent::terminal_result`;
     - `Wish::ToggleChat` → hide and unpin, then `Told::ChatHidden`, or else `Told::ChatWantsShow`.
   - The root no longer reads `terminal_results`, `result_text` or `chat_shown` in these functions (`app-graph.md` lost exactly these two lines).
   - Behavior is kept:
     - `answer(..., drop_all)` keeps the commands and drops the rest, as `chat::input`/`agent_update` did;
     - `input_slot` is the same slot;
     - the flash text has no `{agent}`/`{cli}`;
     - in the hide branch, `drop_step_read` now comes after the hide, but it touches only `app.step_read` and the hide or unpin gives no command, so the order of the step is unchanged;
     - `cli::name` for an empty fork slot is safe (`zendo_id` → 0, `ids::show`).
   - Mutations (one per commit, `crit-r1k2-logs/mut.log`; each run was `nextest -p zendo-core -p zendo`, and the source was restored from a copy; tree clean after):

     | Mutation | Commit | Change | Result |
     | -- | -- | -- | -- |
     | MA | adabcf0b | `ChipCancel` taken out of `is_command` | KILLED by `core::app::chat::tests::the_cancel_of_an_older_open_of_a_chip_goes_first`. This is a root test; there is no agent component test, which is acceptable for a refactor that moves no decision. |
     | MB | d7347b2d | pick ignored | KILLED only by a flow test (finding 2) |
     | MC | 34b5fc06 | unpin removed | SURVIVED (finding 1) |
     | (implementer) | a995ea25 | M-a to M-d | tests only; the implementer's mutations M-a to M-d match the code paths. |
   - No door, `testing` hook, `cfg(test)` re-export, exception or text check was added. The new public names are `Out::is_command`, `InputWish::TerminalResult`, `Wish::ToggleChat` and `Told::ChatHidden`/`ChatWantsShow`; per the S6 rules they are only recorded.
   - Snapshots, flow tests, docs and the book: unchanged since 938dd936.
   - Keys per commit, `graph_decisions_outside_owner`: 116 (adabcf0b, no graph change, `is_command` is not a graph name), 115 (d7347b2d), 114 (34b5fc06), 114 (a995ea25, tests only). The graph is regenerated in d7347b2d and 34b5fc06. `graph_core_cross_edges` stays at 241, `graph_cross_edges` at 1167 and `tea_edges_through_the_root` at 48. The root → agent label went from 167 to 170; it is a count of names, not a key.
3. **Blocked rows.** No row is blocked, and there is no r1k patch in `/data0/tmp-s4/s6/patches`. The first form of M1 (`text::session_ids` in the agent, 1167 → 1168) was dropped before the commit.
4. **Full check at the head** (`crit-r1k2-logs/full.log`):
   - clippy `-D warnings`: OK;
   - nextest: 5834 run, 5834 passed, 14 skipped;
   - `cargo test --doc`: OK;
   - `fmt --check`: OK;
   - `baseline-check.sh --base 172b1108`: OK.

   The four commit messages pass `.githooks/commit-msg`. The author and committer of each is the user. There is no attribution and no version bump. "Claude Code" in the new tests names the product feature.
