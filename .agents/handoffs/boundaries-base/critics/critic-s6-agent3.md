# Critic review: agent pillar pass 3 (s6-agent3, base 280f6ab7, 5 commits)

Clone: `/data0/tmp-s4/critic-s6-agent3/src` at 85c20671. The target has been deleted.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5538 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 280f6ab7` | pass, no number above the base |
| `.githooks/commit-msg` on all 5 messages | pass; the user is the author, no AI attribution |
| Limits | code_size passes; new tests sit in `*_tests.rs` files and name IDs (PANES-15/46/50/65, TERM-11, MODEL-7, VIEW-4, LAYOUT-3, HANDOFF-1, INTER-2/9/10, LINK-1, COMP-5) |
| Doors | none: no public field, no `cfg(test)` re-export, no `testing` feature. The new `cfg(test)` items are only `mod tests` |
| Numbers | `graph_core_cross_edges` 563 → 547 and `graph_decisions_outside_owner` 235 → 233, both confirmed in `tests/app-graph.md` |

## Mutations (each run with the whole workspace suite, then restored)

| Group | Mutation | Caught by |
|---|---|---|
| 1 facts | `selects` ignores `from != to` | 2 tests in `transcript_selection` |
| 1 facts | `follow_time` returns `None` | 14 tests (follow, selection, links, count_tests) |
| 2 constructors | `view_said` drops `Unused` (`KeyUnused`) | 15 tests (interactivity, chat_flows, count_tests) |
| 2 constructors | `view_scroll` inverts `up` | the new constructor test plus 8 others; `links::a_path_in_code_of_a_scrolled_transcript_opens` **hung for 25 min** (see F4) |
| 3 settle | `settle_window` runs one round | only the new `settle_rows` unit test |
| 4 step | `toggle_step` drops `view_step_moved` | 14 tests (interactivity, count_tests), not the new `steps_at` tests |
| 5 links | `link_texts` drops `lead` | the new `view_reads` test |

## Behaviour

I compared each touched path with the base: scroll, follow, focus, selection, fit, settle, the step under the cursor, and links. Each one is the same code moved, with the same order of messages.
- `settle_window`/`settle_tail`: the root dropped the outs of each Settle before, and the group now passes them to the root, which also drops them. `route` runs the same `before_event` as `update`. The `at` value is the same.
- `toggle_step`: before, two `events::agent_msg` calls; now one `ToggleStep` that routes Step and then `Refreeze::Step`. `TranscriptMsg::Step` gives no out, so no root step comes between them. The bool result that nothing used is gone.
- `Out::View(Settle)` never left `view_msg`, so dropping it in `view_said` is safe.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `app/fit_chat.rs` `fit_shown` | medium | ADR 0048 rule 2, check 3 | The new fact `laid_at` feeds a decision that stays in the root: `if hold \|\| !laid_at → transcript_fit`, and in Tail `if !laid_at`. The graph counts it (`fit_shown → core/agent (Agent.laid_at)`), so nothing is hidden, but the decision does not leave the root. | Let the group decide: a message such as `fit_if_stale(key, width, hold)`, or a `Fit` that skips when the rows already have that width. |
| F2 | `app/steps.rs` `click_step` | low–medium | ADR 0048 rule 2, check 3 | The root chooses between "open the file" and "toggle the step" on the fact `step_file_under_cursor`, which is agent data only. The agent already has `Out::OpenStepFile`. | A `click_step(key)` message: the group toggles the step, or gives an out with the place, the line and the output. |
| F3 | `agent/steps_at.rs`, `settle_rows.rs` | low | pillar ownership | The decisions moved into the group but read the children: `Agent::settle_tail/settle_window/toggle_step → core/transcript (Threads.get)` and `settle_window → core/root (ChatView.drawn/start_rows)`, all listed in the graph. `step_chip`, `toggle_step` and `chat_view_facts::step` each match `Item::Tools` by hand. | Accept for now; the move of `ChatView` and a transcript fact `step(key, item, j)` would remove it. |
| F4 | `tests/ui_panes/links.rs:771` (outside the change) | low (defect, AGENTS.md "Tests") | Tests | `while !draw(..).contains("first") { scroll }` has no bound: a broken scroll hangs the suite instead of failing. | Bound the loop (rows + 1 tries) and fail with what it waited for. |
| F5 | `steps_at_tests.rs` | low | COMP-4 coverage | The group test does not check the `Refreeze::Step` after a toggle; only integration tests catch its loss. | Assert the refreeze effect, for example that the selection goes after `toggle_step`. |

I could not check "test first" from the commits, because each commit holds the test and the code together. The facts are reads with no side effect. The only facts that feed a decision kept in the root are those in F1 and F2.

## Verdict per commit

| Commit | Verdict |
|---|---|
| 2cfb6d40 facts of the chat view | accept |
| 452daa76 constructors, `OpenPanel`/`KeyUnused` | accept |
| 3e4a3c0c settle rounds in the group | accept with F1 (and F3) |
| 7c6accb2 step under the cursor | accept with F2, F3, F5 |
| 85c20671 link texts | accept |

Overall: no behaviour change, and every gate passes. F1 and F2 are decisions that stay in the root; they are counted honestly and should go into the plan for the next pass. F4 is a defect outside the change.
