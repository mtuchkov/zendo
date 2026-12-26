# Critic of R1 part K, round 3 (critic-r1k3)

Head ce296c2d2633db73c3f85d1120a12ae137048fe9 (branch r1k, 3 commits on a995ea25). Clone
/data0/tmp-s4/s6/crit-r1k3, target /data0/tmp-s4/s6/crit-r1k3-target (deleted at the end). Logs
/data0/tmp-s4/s6/crit-r1k3-logs/.

## Verdict

Accepted. All four low findings of round 2 are fixed, and the round adds no new finding of any
severity. The full check is green. No number rose, and the graph key stays at 114.

| Round-2 finding | Fix | Check |
| -- | -- | -- |
| 1 (unpin untested) | 80a3c211: the test pins the chat (`view_pin`) and asserts `chat_pinned() == None` after the hide | MC (unpin removed) is now KILLED by `the_chat_key_hides_the_chat_or_asks_the_root_to_show_it` |
| 2 (pick of the next terminal) | ce296c2d: `the_key_again_takes_the_next_terminal` uses two terminals with results: next, next, first again, one result at a time | MB (`order[0]`) is now KILLED by that component test, and also by the flow test |
| 3 (three lists of commands) | f5848324: `agent_update` routes `out if out.is_command() => said::asks_said(cmds, out), out => rest.push(out)`. The repeated arms and the dead arm are gone | MF (commands to `rest`) is KILLED by 56 tests |
| 4 (`ChatWantsShow` duplicates `OpenPanel`) | 80a3c211: `Wish::ToggleChat` pushes `Out::OpenPanel`, `Told::ChatWantsShow` is removed, and `toggle_chat` keeps only the hidden branch | MD (no `OpenPanel`) is KILLED by the component test (plus 54 other tests) |

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |

(none)

Observation, not a finding: `agent_said` still lists the four command arms by name
(`events_said.rs`, `out @ (LinkAsk | TermsAsk | Ask | ChipCancel) => asks_said`). The match is
exhaustive, so the compiler catches a new variant that has no arm. If an arm disagrees with
`is_command`, the `debug_assert` in `asks_said` catches that in tests. No change is needed.

## Evidence

1. **Classes.** Round 3 changes only the text of row 12 (it now names `Out::OpenPanel`). Row 12 stays
   debt and moved, which is correct: `chat_shown` belongs to the agent. The open (float, look,
   focus) falls on the root through the out. Round 2 already checked the other rows. Round 3
   changes no other class.
2. **The moves.**
   - Show path: before, `agent_said(outs)` ran first and then `open_panel`. Now `agent_said` handles
     `Out::OpenPanel` by calling the same `chat::open_panel` (`events_said.rs:70`). The show branch
     gives only that out, so the order in the step is the same. `toggle_chat` is the only caller of
     `Wish::ToggleChat`, so no `answer(.., drop_all)` path can drop the `OpenPanel`.
   - The root reads only the outs (`ChatHidden`). It no longer reads agent state to command the
     agent.
   - The arms of `asks_said` match `Out::is_command` exactly.
   - The change adds no door, `testing` hook, `cfg(test)` re-export, exception or text check.
     `asks_said` became `pub(super)` inside `app::events`.
   - The graph was regenerated in f5848324: `events::fn` lost 4 edges (Cmd, SafeCmd,
     Commands-reads, Task), and the `root` and `core` counts went down by 3. 80a3c211 and
     ce296c2d need no regeneration: the graph test passes on the tip, and ce296c2d changes only a
     test file.
   - Snapshots, docs, baselines and `Cargo.toml` are unchanged.
   - Mutations: one source line each, `nextest -p zendo-core -p zendo`, restored from a copy, and the
     tree was clean after (`mut.log`):

     | Mutation | Commit | Result |
     | -- | -- | -- |
     | MF: `agent_update` puts the commands into `rest` | f5848324 | KILLED, 56 failures (root tests in `app::cli`, `app::forks`, and flow tests) |
     | MD: the show path gives no `OpenPanel` | 80a3c211 | KILLED, 55 failures, including `agent::wish::tests::the_chat_key_hides_the_chat_or_asks_the_root_to_show_it` |
     | MC: `view_unpin` removed from the hide | 80a3c211 | KILLED, 1 failure: `the_chat_key_hides_the_chat_or_asks_the_root_to_show_it` |
     | MB: `order[next.unwrap_or(0)]` changed to `order[0]` | ce296c2d | KILLED, 2 failures: `agent::wish_input::tests::the_key_again_takes_the_next_terminal` and the flow test `alt_o_again_goes_through_the_terminals` |

3. **Blocked rows.** No row is blocked in this round.
4. **Full check on the head** (`full.log`):
   - clippy `-D warnings`: OK;
   - nextest: 5835 run, 5835 passed, 14 skipped;
   - `cargo test --doc`: OK;
   - `fmt --check` (1.100.1): OK;
   - `baseline-check.sh --base 172b1108`: OK.

   No test failed or crashed. All three commit messages pass `.githooks/commit-msg`. The author and
   committer of each commit is the user. The messages have no attribution and no
   Co-Authored-By line, and there is no version bump.
