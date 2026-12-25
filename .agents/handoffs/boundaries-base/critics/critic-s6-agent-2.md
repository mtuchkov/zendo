# Critic review 2: fixes of F1–F5 on `s6-agent2` (8bf132fc..295aeb87, 6 commits)

Clone: `/data0/tmp-s4/critic-s6-agent-2/src`. I deleted its target at the end. The tree is clean.

## Verdict

**Accept.** F1–F5 are closed. I found no new finding.

## Per finding

| ID | Commit | Result |
|---|---|---|
| F1 | 1e912de1 | Closed. The COMMAND-7 doc now sits above `QuestionNotSent`. `NameQuestion` has only its own doc. |
| F2 | be32b9e4 | Closed. `window::Msg::Scroll` and its arm are gone. The keys go through `wrap.rs:44` (`Key`) and the wheel through `wrap.rs:49` (`ScrollRows`). `ScrollRows` calls the same `scroll_view`. |
| F3 | aee2cc28 | Closed. `meta::Msg::Done` and `tools::Msg::Enter` are removed. `meta_tests` keeps all 3 old asserts and adds `Answered → [Out::Text("a.md")]`. `jobs_tests` keeps the final `MetaWrite` assert and adds 2 asserts: `MetaStart → Prompt`, and `Ended → [Ended, MetaAnswered]`. The path is the one the program takes: `ask_msgs.rs:119` `MetaStart`, `said.rs:24` `Text → MetaAnswered`, `events_said.rs:232` `meta_done`, `ask_msgs.rs:125` `Now`. In the 3 tools tests, `Enters { count: 1 or 3 }` replaces `Enter`. `count > 0` gives `Some(0)`, and `wrap.rs:75` is the production sender. All asserts are unchanged. |
| F4 | ddcc3d12 | Closed. Mutation `HOLD_AGAIN * 2` fails the new test (`mod_tests.rs:1303`), and so does `hold_again_at → None`. Restored afterwards. |
| F5 | 34be5447 | Closed. `Out::Late` has no payload, and `zendo-core` has no `dead_code` suppression left. **The key check is stronger.** The old assert `Late(k) if k == "k"` only compared the key with itself. It would pass with `threads.values().any(dropped)`, a mutation that ignores the key. The new assert on the busy thread `j` fails on that mutation (`transcript_tests.rs:1078`). It also fails when `dropped` is swapped for `busy` (`:1072`). Restored afterwards. |

## Scope and numbers

- The diff touches only the 14 agent files and the 2 graph files.
- No baseline file changed.
- The graph numbers only fell: `core` went from 5538/6149 to 5537/6148, and `composer::window` from 10 to 9.
- The 6th commit only rebuilds `tests/app-graph.{dot,md}`.
- F7 (version bump) is still open, as before. It is info only.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5526 passed (one more than before: the new F4 test), 14 skipped |
| `.githooks/baseline-check.sh --base c3f04425` | pass on all baselines |
| `.githooks/commit-msg` on the 6 messages | all pass. None has an AI attribution. |
