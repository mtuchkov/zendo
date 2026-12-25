# Critic review: S6 documents pillar, pass 2 (branch s6-docs2, dc61c5bf..a8175117)

Clone: `/data0/tmp-s4/critic-s6-docs2/src`. It is clean at a8175117 after the review, and the target is deleted. The logs are in
`/data0/tmp-s4/critic-s6-docs2/`.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | pass: 5535 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base dc61c5bf` | pass. Every baseline is at or below the base |
| `git diff --stat dc61c5bf -- tests/snapshots` | empty |
| `.githooks/commit-msg` on all 5 messages | pass. The author is the user, and no message has AI attribution |
| Graph baseline | cross 1202→1199, core_cross 461→447, split_structs 55→54, platform_to_pillar 146→142, root_fan_out 41→39, without_shape 24→23, through_the_root 59→49. All as claimed |
| Interface count (`pub use` names in `docs/mod.rs`) | 80→77: +7 in commit 1 (Base*/Link*/Opening), −8 in commit 2, −2 in commit 5 |
| `-W unnameable_types`, the types of `core::docs` | 34 at dc61c5bf and at a8175117~1, 31 at HEAD (see L2) |
| New `cfg(test)` re-export / `testing` feature use | none. The new `cfg(test)` items are accessors of children inside the pillar, plus one fact (`Docs::writes_when_open`, `pub(in crate::core)`, a bool) that the root unit tests read. No re-export, and no model is given out |

## Behaviour (check 1)
- **Base window.** The old root `set_base` is now `Docs::set_base`, with the same order of steps. First the flash (the same words). Then `tree::SetBase`, which ends the path when it gives no `BaseSet`. Then `work::BaseMoved`, and `library::RecapAgain` only for the worktree. The other outs of the tree still reach `tree::told` through `docs_said`, and the commands keep their order in the step. `Cmd::Base` is now `docs::Cmd::Base`: `with_root` keeps it in `cmds.root`, `in_order` is still false, and it has no task. The runtime performs it in `docs_group`, as before. `msg_kind` keeps the names "Base" and "LinkOpen".
- **Link search.** `here` is still given with the ask and with each answer (`link_news` → `news_here`). `Cmd::Link(Find)` keeps `in_order` = true and `Task::Link`. `Open` and `Comments` keep their old order flags. A `News::Link` that comes without `here` opens nothing, which is safe, and a test covers it.
- **Writes facts.** The six facts pass straight through to `Writes` (`none_runs`, `waits`, `view().running/failed/again`, `unsaved`). The callers keep their logic.
- **Find, conflicts, tabs, FilePrompt (commit 2).** I diffed the removed lines against the added ones: the moves are verbatim, apart from module docs and the rename `View`→`TabsView` (re-exported under the old name). `FilePrompt::moved` became a free function with the same body.

## The facts are reads (check 2)
- All six facts are pure reads with no logic.
- `exit_words.rs` (runtime) keeps the filter and the word building that it had before (`given_up`: running minus held or unsent; `way_out_words`: failed). The pass adds no new decision there, and the root (`cli::writes_done`, `conflict::exit_words`) did not change.

## Mutations: 9 runs, 8 killed

| # | Mutation | Result |
|---|---|---|
| M7 | `in_pass` Screen does not wrap an editor msg | killed (`a_message_for_the_screen_goes_to_the_note_pane_behind_the_float`) |
| M9 | `backup_keep` inverts `chosen` | killed (`the_keep_tells_whether_the_file_holds_the_chosen_version`) |
| B1 | `Docs::set_base` without `RecapAgain` | killed (`a_new_base_refreshes_the_recap_and_the_delta_once`) |
| B2 | the words of the base flash change | killed (`a_base_taken_in_the_window_is_the_base_of_the_tree`) |
| W1 | `writes_running` returns `failed` | killed (`the_group_says_which_writes_run`) |
| C1 | `with_root` without `Base`/`Link` | killed (2 tests) |
| L1 | `link_open::Out::Asked` maps to `Stays` | killed (3 tests) |
| V1 | `BaseView.selection` is always `None` | **survived**: zendo-core lib, and the workspace filtered on base, snapshot and select (342 tests) |

## Visibility plants: 4 of 4 give E0603
- `core::docs::base_pick::BasePick` in `core/app/terminal.rs`
- `core::docs::link_open::LinkOpen` in `core/ui/frame.rs`
- `core::docs::link_open::NoLink` in `runtime/platform/exit_words.rs`
- `zendo::core::docs::base_pick::Stage` in `tests/write_mode_copies.rs`

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| L1 | `docs/base_pick/window.rs` `Window::view`, `ui/base_pick.rs` | low | tests | V1 survives. No test checks the selection of the field of the base window, and that selection now goes through the new copy in `BaseView`. This is likely a gap from before the branch (the old view drew `field::spans` straight from the model), but the copy path is new and has no test | Add a test: a select-all in the open window, then `base_view().selection` (or the selected style in a ui test) |
| L2 | message of a8175117 | low | commit-message accuracy | (a) "The graph does not change" is wrong: `app-graph.dot/md` change. The edges Library→Peek, WorktreeUi and Place go, Docs→Note comes, and docs→shared goes 66→67. Only the baseline numbers stay the same. (b) "31 … down from 36": I count 34 before (as pass 1 did) and 31 after. Peek, `peek::Msg` and WorktreeUi go in commit 5; Writes, `writes::View` and `find::Match` went in commits 2 and 3; commit 1 adds `base_pick::Msg`, `base_pick::Label` and `link_open::Msg` | Correct the message: "the baseline numbers do not change; 34 → 31" |
| L3 | `docs/writes_queries.rs` (`writes_waits`, `writes_unsaved`), `docs/views.rs` (`library_notes`) | low | PILLAR-4 (narrow interface) | Three new `pub` facts have no production caller. Only the root unit tests, the runtime `exit_tests` and `app::testing` read them. This is the same pattern as `backup_keep` (pass-1 F4) | Keep them if the tests need them, but record them as test-only facts in the pass-3 list, or make them `pub(in crate::core)` where only core tests read them |

Info, not findings:
- Commit 1 makes `base_pick::Msg`, `base_pick::Label` and `link_open::Msg` reachable but unnameable, through the pub variants `docs::Msg::BasePick` and `docs::Msg::LinkOpen`. No code outside the pillar names these variants. They are covered by the stated gap "child types".
- `FilePrompt::field_mut` widens from `pub(super)` to `pub` in base. Nothing outside can get a `&mut FilePrompt` from the model, so this is harmless.
- The stated pass-3 gaps match what I measured: Tabs (`tabs::history::History`/`Went`, `whose::Classes`), Large (`large::write::Writing`), Geometry (`geometry::column::*`), TreeView (`tree::Note`/`Open`), the child Msgs, and the views (`find`/`work`/`library`/`conflicts::View`). They are stated honestly. No file in the repository records them yet: the S6 line of `architecture-boundaries-plan.md` has no entry for the documents.
- As in the rest of the stack, no commit bumps the version.

## Verdict per commit

| Commit | Verdict |
|---|---|
| d9953a56: base window and link search in the pillar | accept. Behaviour is unchanged and the E0603 holds; see L1 for the selection test gap |
| 6c7bbaca: plain values of five views to base | accept. The moves are verbatim and the snapshots did not change |
| 8ace7a0a: writes through facts | accept. F1 is closed and the facts are pure reads (see L3) |
| 8133d35e: tests for M7 and M9 | accept. Both mutations are killed now |
| a8175117: Library and FileTree inside the pillar | accept, but fix the message (L2) |

Overall: no regression on any touched path, all checks green, and F1, M7 and M9 closed. F2 is closed in part, as claimed. The three findings are low.
