# Critic of the P1 part D fixes, round 2, and of the drop of `DerefMut` (`efffce14..ee436b70`)

Clone `/data0/tmp-s4/s6/crit-p1f` at `ee436b70`. Target `/data0/tmp-s4/s6/crit-p1f-target` (deleted at the end).
Logs: `/data0/tmp-s4/s6/crit-p1f-logs/`. Tools: `/data0/tmp-s4/s6/crit-p1f-tools/` (`mut.sh`, `plants.sh`).

## Verdict

**Not accepted yet: 1 Medium and 1 Low finding, both small.** F1 and F3 to F7 of `critic-p1d.md` are fixed, and
each plant or mutation that I made again is now killed. `a78a3cf7` drops `DerefMut` and adds no accessor. The
rewritten exit tests keep their checks: the split tests kill the same core mutations as at `efffce14`, and both
exit-code mutations are killed. The F2 fix removes the two wide accessors, and the injection at the start is the
right shape. The new entry point is not a door, but it is a test-only public item with no `testing` gate (N1).
The full check and `baseline-check --base 36bcd19a` pass on `ee436b70`.

## Findings

| id | location | severity | rule | what | fix |
| -- | -------- | -------- | ---- | ---- | --- |
| N1 | `crates/zendo-platform/src/runtime/platform/outbound/executor_stop.rs:44` `#[doc(hidden)] pub fn Executor::start_serving(perform, context, results, services)` | Medium | S6 "no new `testing` hook"; plan rev 3 §1 (a hook sits behind `cfg(any(test, feature = "testing"))`); ADR 0049 | **Not a door.** It gives no access to a model, and no access to a running executor: the caller owns `Services` only until the start. But **only tests call it**: the platform's `terminal_effects_tests`, `terminal_frame_tests` and the root's `#[cfg(test)] executor_hooks.rs`. Production goes `terminal_start.rs:73` `Executor::start` → `start_with` → `start_stopping` → `R::services` → `start_served`, and never through `start_serving`. So it is the moved form of the base hooks `adopt_agent` and `slow_services`. It is shipped with no gate, which puts a test-only item into the public API of the crate and keeps it out of the hook audit, which works by its gates. The precedent `start_with` is also `doc(hidden) pub` with no gate, but production uses it. | Put `start_serving` on the production path, so it is the one constructor and no item is test-only: in `executor_stop.rs`, `start_with` becomes `let services = R::services(results.clone(), &context); Self::start_serving(perform, context, results, services)`. `start_stopping` stays only for the `stopped` tests (or builds the services the same way and calls `start_served`). No gate, no new item, and the injection stays. Moving the call into `terminal_start.rs` works too: `Executor::start_serving(Router::perform, context, results, Router::services(..))`. |
| N2 | `crates/zendo-platform/src/runtime/platform/files/tree_watch.rs:27` `#[cfg(any(test, feature = "testing"))] pub use super::tree_watch_hooks::{Hold, hold};` | Low | S6 "never add a `cfg(test)` re-export" | `Hold` is a new test-gated re-export that nothing needs. The runtime only calls `tree_watch::hold(&root)` and never names `Hold`. Plant V2 drops `Hold` from the line, and `cargo clippy -p zendo-platform -p zendo-runtime --all-targets -- -D warnings` stays clean (rc 0, `V2.log`). | Write `pub use super::tree_watch_hooks::hold;`. |

`pub(crate) mod tree_watch_hooks` behind `testing` is fine. It needs `testing` because the production
`tree_watch`/`sources` call `held` and `round`, and the runtime needs `hold`. Its visibility is `pub(crate)` and
not private because the module lives in `files` and `inbound::sources_tests` uses `rounds`. That is the narrowest
form without a re-export. Plant V1 (`V1.log`): from the runtime, `platform::tree_watch::rounds` and
`platform::tree_watch_hooks` give E0432, and `tree_watch::held` and `files::tree_watch_hooks` give E0603. The
other items are `pub(crate)`, and `rounds` is `cfg(test)`. Nothing else is open.

## Each finding of critic-p1d

| id | state | evidence |
| -- | -- | -- |
| F1 | fixed | `starter_tests::the_sources_of_the_program_ask_the_documents_their_own_questions` asserts that the three answers differ, then checks each field of `KNOWS` against its own function. M2 (`notes_folders: tree::notes_of`) is **killed** by it (`M2.log`, left `["n.md","sub/m.md"]`). The test folder is per test (`test_folder::temp` hashes the test's thread name). |
| F2 | fixed (the form is N1) | `services_mut`/`sources_mut` are gone (grep). `set_look`/`hold_looks` sit behind `testing`, pass through to `Sources`, and use std only. The root hooks change the `Services` before the start and use only `adopt_agent` (production `pub`, `services.rs:129`) and `walk` (`pub(in crate::runtime)`). |
| F3 | fixed (N2 aside) | the root re-export is deleted; plant V1 above. |
| F4 | fixed | both waits use `time::timeout(WITHIN, …)`. Plant: delete `let_go("caller")`. The test fails in 32 s with `the answer of the held save comes: Elapsed(())` and does not hang (`F4.log`). |
| F5 | fixed | the table test `the_platform_follows_the_screens_the_disk_and_the_tree` kills M1 (`Sub::Tree → None`) and M5 (`Sub::Disk → None`) at once (`M1.log`, `M5.log`). |
| F6 | fixed | `paths_tests::the_locks_of_the_program_are_in_the_folder_of_the_config` (WRITE-17). It only reads HOME. |
| F7 | fixed | P2 (`zendo-core` as a dev-dependency of the platform) now fails `the_platform_names_neither_the_core_nor_a_pillar` with left `{"zendo-base","zendo-core"}` (`P2.log`). |

## `a78a3cf7`: the drop of `DerefMut`

- `engine.rs` keeps only `Deref`, which `main` uses. There is no new accessor. `Engine::update` is
  `step::update(&mut self.app, …)`, so `Takes for Engine` sends each message the same way as the old `step::update`
  through `DerefMut`.
- I read 9 tests. `a_write_that_fails_at_the_exit_keeps_zendo_open` (split, WRITE-7, WRITE-3),
  `a_failed_write_is_no_write_that_runs` (split), `the_stop_of_the_exit_is_for_each_document` (split, S76-3),
  `a_later_exit_stops_again_for_a_new_failure` (WRITE-7, WRITE-3, S76-3), `the_loop_keeps_one_deadline_for_one_quit`
  (S76-2), `the_quit_from_the_find_panel_saves_first`, `the_quit_key_with_no_modifier_in_the_theme_picker_saves_first`,
  `a_write_that_failed_in_read_mode_is_written_again_at_the_quit` and the helper `quitting`. Each keeps its
  assertions and IDs. The stop that the split tests now reach with `stopped` (answers to the model until
  `!query::quit`) is what `exit::leave` does: `step` each answer, and `Stays` when the quit goes. The draws in
  between change nothing. In S76-2, a write that never ends now starts before the first call. The first call then
  waits to its deadline, and the second call has no time left. A new limit per call would wait 400 ms more and fail
  the 300 ms bound, so the old shift of the deadline by 300 ms is no longer needed.
- Mutations: see the table. The split tests kill the core mutations X3 and X4 with exactly the same tests as at
  `efffce14` (B3, B4), so no check was lost.

## Mutations and plants (each file restored from its copy; `git status` clean after each one; after P2 I restored `Cargo.lock` from HEAD)

| id | where | mutation | result |
| -- | -- | -- | -- |
| X1 | exit code `exit.rs` `leave` | `return Left::Stays` → `Left::Ends` | killed: 6 runtime exit tests (all 4 rewritten WRITE-3/S76-3 tests among them) + 1 platform exit test |
| X2 | exit code `exit.rs` `leaving` | a new deadline on each call (S76-2) | killed: `the_loop_keeps_one_deadline_for_one_quit` |
| X3 | core `files_news.rs` `not_written` | stops at each failure (`let stop = app.quit`) | killed: `a_write_that_fails_at_the_exit_keeps_zendo_open`, `the_stop_of_the_exit_is_for_each_document`. Same at `efffce14` (B3) |
| X4 | core `storage/writes.rs` `written` | a write that ends clears every stop | killed: `the_stop_of_the_exit_is_for_each_document`. Same at `efffce14` (B4) |
| M2, M1, M5, P2 | see F1, F5, F7 | | killed |
| V1, V2, F4 | see F3, N2, F4 | | as stated |

## Other checks

- Full check on `ee436b70`: clippy rc 0; nextest 5,671 passed, 14 skipped, rc 0; doc tests rc 0; fmt rc 0;
  `.githooks/baseline-check.sh --base 36bcd19a` rc 0, with only moves and no number above the base
  (`clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`). No test failed, no SIGSEGV, and no rustc crash.
- No baseline or `Cargo.toml` changes in `efffce14..ee436b70`. Only `tests/app-graph.md` changes (the `deref_mut`
  method line). Snapshots and `docs/book` are byte-equal with `36bcd19a`.
- New gated items in non-test files: `#[cfg(test)] rounds` (a narrowing) and the `Hold` re-export (N2). There is
  no `cfg(test)` re-export of a model and no exception.
- `.githooks/commit-msg` gives rc 0 for all 8 messages. Author and committer are the user. There is no attribution
  line and no version bump.
