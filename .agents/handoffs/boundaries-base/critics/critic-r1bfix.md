# Critic of the R1 part B fixes: `00544380..f8b0c11e` (4 commits, branch `r1bfix`)

Clone `/data0/tmp-s4/s6/crit-r1bfix` at `f8b0c11e` (read-only review, no commit). Logs:
`/data0/tmp-s4/s6/crit-r1bfix-logs/`. Target dir `/data0/tmp-s4/s6/crit-r1bfix-target` (deleted at the end).

## Verdict

**Approved.** F1-F4 of `critic-r1b.md` are fixed. There is no new finding of severity low or higher, and three
notes (N1-N3) need no code change. Two of the notes are text for the orchestrator to carry into the squash and the plan.
The full check is green on `f8b0c11e`, and no baseline number rose.

## Per finding

| # | Outcome | Evidence |
| -- | -- | -- |
| F1 (high) | **fixed** | `KeySeq::view(keys, pane, served) -> key_seq::Shown { waits: Option<(Key, Vec<(Key, &'static str)>)> }` replaces `follows`. The record is a struct, not an `Option`. `input::seq_follows` reads `.view(..).waits`, and `ui/status_seq.rs::sequence` (the SEQUENCE badge) reads `seq_follows` without a change. So the view is real: mutation k2 (the view always gives `waits: None`) is killed by the flow tests `code_nav::code_keys::the_help_and_a_click_drop_the_sequence` and `g_d_opens_the_definition_only_where_the_server_is_on`, as well as by the unit test. `tea_components_without_shape` went 9 → 8 in `tests/graph-baseline.toml` and `tests/app-graph.md` in the same commit (64740c40). `core/key_seq (no view)` is gone from the member list, and the 8 that remain are the ones that `critic-r1b.md` agreed with. The reduction is honest: the component is drawn, and the record carries exactly what the draw reads. The helper `follows` is now private and only moved (one loop with `any`, not a nested loop). The test was renamed to `the_view_gives_the_first_key_and_the_keys_that_can_follow` and still names NAV-19. |
| F2 (low) | **fixed** | `Sessions::side_shown` reads `self.sides.view(s).shown`. The draw `ui/side_tabs.rs:115` and the root readers (`app/attention.rs`, `info.rs`, `side_info.rs`, `side_chat_keys.rs`) now reach the shown tab through `SidesView`. I planted mutation m5 again (`SidesView.shown: None`). In r1b only the unit test killed it. Now `cargo nextest run side` shows **14 failures**: the 2 unit tests and 12 flow tests (`chat::side_chats::the_second_row_chooses_and_closes`, `..._marks_its_tab_and_session`, `tree_worktrees::forks::*`, and others). `SideChats::shown` stays public for the decision in `sessions.rs:140` and for the view itself, which is fine. |
| F3 (low) | **fixed** | The docs of `PeekView` (`shared/other.rs`) and of `Peek::view` now say that the screen draws `on` and that only the wake reads `ends`, and that `library::View` carries both. That is true: the only reader of `peek_ends` outside tests is `app/version.rs:222 peek_ends_at` → `app/wake.rs:177`. The D-RB1 addendum (a field that the parent's existing record already carried stays in the child's view) is written only in `r1bfix-report.txt` (see N3). |
| F4 (low) | **fixed** | `grep '\.sound()'` over `crates src tests` finds only `crates/zendo-runtime/src/runtime/platform/perform_tests.rs:1303,1338`, which are P1 paths and are not touched. The 7 readers that are not P1 paths now read `view().sound`: 2 in `tests/sessions_term/attention.rs`, 3 in `tests/cli_ops/user_config.rs` and 2 in `media/attention_tests.rs`. `Attention::sound` changes no state, so it is no door. |
| F5 (note) | no change needed | It was unchanged, as `critic-r1b.md` intended. |

## New findings

| # | Location | Severity | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- |
| N1 | `agent/sessions/reads.rs:171` `side_shown` | note | Each call now builds the whole `SidesView`, including a `Vec` of the tab facts, only to read `shown`. It runs in the draw of the tab row and in key handling. There are few tabs per session, so the cost is negligible, and it is the price of one path through the view. | none | no change needed |
| N2 | message of 00544380 (4.6) | note | The message still says "`codex_trust` and `key_seq` keep their items: no draw reads them", which is false after F1. The implementer reported it and did not rewrite history. | When the orchestrator squashes the chain, correct the message to 8 kept components (key_seq gets a view in 64740c40) and update the plan line. | for the squash (orchestrator) |
| N3 | `r1bfix-report.txt` (F3, F4 records) | note | The D-RB1 addendum (a field of an existing parent record stays in the child's view, even when only a wake reads it) and the D-RB5 plan line (`Attention::sound()` goes once P1 has moved `perform_tests.rs`) exist only in the fix report. They are not yet in the plan or the D-R* records that the user will review. | Carry both lines into the plan or the decision list at the squash. | for the plan (orchestrator) |

## Mutations (each reverted with `git checkout HEAD -- <literal path>`, tree clean after each)

| # | File, change | Tests run | Result |
| -- | -- | -- | -- |
| m5 | `agent/sessions/side_chats.rs`: `SidesView { shown: None }` | `cargo nextest run side` (160) | **killed** by 14 tests, 12 of them flow tests (in r1b: 1, the unit test only) (`mut-m5.log`) |
| k1 | `screen/key_seq.rs` `view`: drop the pane guard (`self.waiting.filter(|w| w.pane == pane)` → `self.waiting`) | filter `seq\|sequence\|status\|code_key\|snapshot\|follow` (173) | **killed** by the unit test `the_view_gives_the_first_key_and_the_keys_that_can_follow` ("another pane"). No flow test covers the badge in another pane, but that gap existed before this change (`mut-k1.log`). |
| k2 | `screen/key_seq.rs` `view`: `waits` always `None` | same filter + `nav` (457) | **killed** by 3 tests: the unit test and 2 flow tests of `code_nav::code_keys`. The status bar really draws from the view (`mut-k2.log`). |

## Other checks

- Snapshots: `git diff --stat 00544380..f8b0c11e -- tests/snapshots` is empty, so they are byte-equal. There is also no change to `Cargo.toml` (no version bump), `docs/` (also `docs/book`) or `crates/zendo-runtime` (P1 paths).
- The added lines contain no `cfg(test)`, no `testing::`, no `by_design`, no `Exception approved:` and no door.
- The graph was regenerated in F1 (`Shown` node, root → key_seq weight 6 → 7, LCOM rows) and in F2 (the sessions fan-out rows). The check passes on the committed files.
- All 4 messages pass `.githooks/commit-msg`, the author is the user, and there is no attribution line.

## Evidence

- Full check on `f8b0c11e` (`CARGO_INCREMENTAL=0`, target `/data0/tmp-s4/s6/crit-r1bfix-target`), **RC 0**:
  - clippy `--all-targets -D warnings` clean (`clippy.log`);
  - nextest `--no-fail-fast`: 5664 run, 5664 passed, 14 skipped (`nextest.log`), the same count as the implementer and r1b;
  - `cargo test --doc` ok (`doc.log`);
  - `cargo +1.100.1 fmt --all -- --check` clean (`fmt.log`, empty).
- `.githooks/baseline-check.sh --base fd6a6e6b`: all five baselines are at or below the base, with no new named exception (`baseline.log`).
- No test failed outside the planted mutations, and no binary crashed.
