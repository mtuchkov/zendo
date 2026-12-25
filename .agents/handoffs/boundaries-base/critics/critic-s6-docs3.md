# Critic review: S6 documents pillar, pass 3 (branch s6-docs3, a8175117..1fef107a)

The clone is `/data0/tmp-s4/critic-s6-docs3/src`. It is clean at 1fef107a, and the target is deleted. The logs and
scripts are in `/data0/tmp-s4/critic-s6-docs3/{logs,scripts}`.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | pass: 5536 passed, 14 skipped |
| `cargo test --doc --workspace` | pass. The fix of 1fef107a works on the head |
| `.githooks/baseline-check.sh --base a8175117` | pass. core_cross 447→433, platform_to_pillar 142→118, root_fan_out 39→38; graph_cross_edges is unchanged |
| `git diff --stat a8175117..HEAD -- tests/snapshots` | empty |
| `.githooks/commit-msg` on all 11 messages | pass. The author is the user, and no message has AI attribution |
| `pillars.md` | `status: "draft"`. The only change is the reworded open-point row (D-S6-1) |
| Interface (`pub use` names in `docs/mod.rs`, plus `Docs`) | 77+1 → 37+1, so 78 → 38 as claimed. Per commit: −2, −4, −10, −11, −3, −9, −1 |
| Runtime names of `docs::*` | only `Cmd`, `News`, `Msg`, `LargeMsg`, `LargeOut`, `LargeDocs`. No child Cmd/News type is left; Large is in the stated list |
| New `cfg(test)` re-export, `testing` feature, door | none. The new `pub fn`s are constructors, `for_session`, and pass-throughs inside the runtime. None returns a reference to a model |

## Behaviour (check 1)
- **Type moves (commits 1, 4, 5, 6, 8).** I diffed the removed lines against the added lines, outside the tests. The bodies are verbatim apart from the path. The only reshapes are `see_from` (it now lives in `docs::cmd`), `LinkAsk::has_note`/`notes_in` (now free functions in `link_open`) and `tabs::News::for_session` (now a free function in `tabs::news`). Each has the same body, and each decision stays with its owner. `TreeAct::name` widens from `pub(in crate::core)` to `pub`, which base needs. The test diffs change paths only.
- **Writes variants (fd79d3fb).** At a8175117 the root took only Go, Failed, Placed and Waits (`files_news`, `undo`). Every other `Out::Writes(_)` was dropped in `docs_said`. `writes_said` maps the same four and drops the rest, so behaviour is the same. Side note: the `debug_assert!(said.is_empty())` in `moves.rs` now checks the filtered outs. `Renamed` gives no out, so this is harmless.
- **Constructors (e634dca8).** `work_ask_diff` and `work_ask_changes` fill the same fields. `tree_filter_key` and `library_prompt` build the same child message from `FieldMsg::Key`.

## Base modules (check 2)
- All 12 modules hold data with no IO and no model, and clippy's base bans hold. They still carry the methods that the types had before: `library_io::Cmd::{with_root,in_order,ticket}`, `delta_base::Base::{next,commit,name}`, `base_git::{Found::no_branch, Cmd::failed}`, `backup_io::Cmd::path`, `TreeAct::name`, `News::take_blocks`. See F1.

## Mutations: 15 runs, 15 killed

The core and runtime filter is `package(zendo-core) | package(zendo-runtime)`. Survivors were run again on the whole workspace.

| # | Mutation | Result |
|---|---|---|
| M1 (L1) | `Window::view` `selection: None` | killed (`the_view_of_the_base_window_gives_the_selection_of_its_field`) |
| M2 | `writes_said` Waits → None | survives core and runtime. Killed in the workspace by 4 `zendo::editor undo::*` tests |
| M3 | `WriteFailed.stopped` always false | killed (2 runtime `exit` tests) |
| M4 | `tree_filter_key` drops `act` | survives core and runtime. Killed in the workspace (`find_search::the_tree_filter_takes_a_regex`) |
| M5 | `work_ask_diff` swaps old and new | killed (`driver_screen::the_view_calls_no_renderer`) |
| M6 | `library_prompt` drops `act` | killed (3 `files_apply` tests) |
| M7 | `tabs::for_session` session+1 | killed (2 `tabs_feed` tests) |
| M8 | `see_from` no-op | killed |
| M9 | `notes_in` keeps every note link | killed (3 `link_open` tests) |
| M10 | `library_io::Cmd::in_order` wrong | killed (3 tests) |
| M11 | `NotePlaced` swaps asked and at | killed (3 tests) |
| M12 | `HashFiles` ticket kind wrong | killed (2 tests) |
| L3a | `Writes::renamed` does not move waiting writes | killed (17 tests, among them the L3 tests that changed: `a_move_that_the_core_asks_for_takes_its_failed_write`) |
| L3b | `Writes::renamed` does not move `again` | killed (`a_file_written_again_follows_its_rename_and_its_delete`) |

A note on my own method: my first runner restored files with an old mtime, so the M11 run and the first M4 workspace run were built with an earlier mutation of base still in it. I re-ran M11 cleanly. In the M4 run, the kill named above is the M4 kill.

## L3 (check 4)
The replacements are as strong as the old checks:
- `listed` reads the Notes view, which is what the screen shows.
- `running == {…}` is an exact set, which is stronger than `writes_waits(path)`.
- `again_at_quit` reads the quit's write commands, as `writes_unsaved` did.
- In the runtime, `writes_failed().is_empty()` stands in for `writes_unsaved().is_empty()`.

One assert is a little weaker: "each write keeps its file" is now `running(&app).len() == 2` in place of naming both paths. The writes are a map keyed by path, so a wrong rename makes the set smaller, and the check still catches it.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `shared/library_io.rs` (`with_root`, `in_order`), `shared/delta_base.rs` (`next`, `commit`), `shared/base_git.rs` (`Found::no_branch`) | low | ADR 0028 / S4 "the owner decides", the pass's own rule "so that base holds no decision" | The pass took `see_from`, `has_note`/`notes_in` and `for_session` out of base. Other decisions still moved into base: the lane and the order of the library commands, the cycle of the delta bases (WORK-6), and the words of FILES-99. Behaviour is unchanged. | Either move them to the child as free functions, as `see_from` was moved, or record them as contract metadata in the S6 list |
| F2 | `docs/msgs/tree.rs` `tree_filter_key`, `docs/msgs/library.rs` `library_prompt` | low | COMP-5 shape, tests | The constructors take a `FieldMsg` only so that their signature does not name `KeyEvent` (the graph metric). The `Paste` arm has no caller and no test, and the `act` inside `FieldMsg::Key` is ignored. The signature is shaped by the metric, not by the domain | Record it as a cost of the graph rule, or test the `Paste` arm, or drop the arm |
| F3 | `.agents/handoffs/boundaries-base/architecture-boundaries-plan.md`, S6 line | low | Handoffs (what is left) | Pass 2 found this too, and it is still open. The "what is left" list (Tabs, Large, the reachable types, the grouping, the child Outs the root matches) and the count of 38 are only in the author's report. No file of the branch records them | Add a "Documents" entry next to the Agent entry on the S6 line |

Info, not findings:
- M2 and M4 are killed only by the integration tests of the `zendo` package. No unit test of core or runtime covers `WritesWait` or the `[list]` action of the tree filter.
- In the M6 run, `terminal::scenario::a_key_is_handled_while_a_command_runs` failed at 30.2 s along with the 3 real kills. It passed in the full run on the head. I did not investigate it.
- As in the rest of the stack, no commit bumps the version.

## Verdict per commit

| Commit | Verdict |
|---|---|
| 9955470e library Cmd/News to base | accept (see F1 for `with_root`/`in_order`) |
| 62ad38c1 L1 test | accept. M1 is killed |
| 7a73884a drop three test-only facts | accept. The replacement tests are as strong as the old ones (L3a kills) |
| 3ceb6216 tree and writes Cmd/News to base | accept. It broke a doc test, which 1fef107a fixes; fold the fix in |
| a241ca92 work, editor, find to base | accept |
| 63d8ae97 backup, tabs, base, link to base | accept. Same doc-test note; the decisions stay with their child |
| e634dca8 four constructors | accept (see F2) |
| f68095cf nine plain values to base | accept (see F1 for `Base::next`) |
| fd79d3fb writes as group variants | accept. Behaviour is unchanged |
| 778e5c16 pillars.md | accept. It stays a draft |
| 1fef107a doc-test fix | accept. Fold it into 3ceb6216 and 63d8ae97 |

Overall: no regression on any touched path, all checks are green, and L1 and L3 are closed. The three findings are low.
