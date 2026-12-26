# Critic of the P1 part D fixes, round 3: N1 and N2 of critic-p1f (`3d004aca..e32a71fa`)

Clone `/data0/tmp-s4/s6/crit-p1g` at `e32a71fa`. Target `/data0/tmp-s4/s6/crit-p1g-target`, deleted at the end.
Logs are in `/data0/tmp-s4/s6/crit-p1g-logs/`. Tools are in `/data0/tmp-s4/s6/crit-p1g-tools/` (`plantA.sh`, `plantB.sh`,
`plantC.sh`, and the copy of `executor_stop.rs` that each plant was restored from).

## Verdict

**Accepted.** N1 and N2 are fixed. This round adds no door, no `testing` hook, no `cfg(test)` re-export and no
exception. No baseline number is above `36bcd19a`. The full check and `baseline-check --base 36bcd19a` pass on
`e32a71fa`. I found two Low findings. Under the round-3 rule, both go to the handoff list and get no fix round.

## Findings

| id | location | severity | rule | what | fix |
| -- | -------- | -------- | ---- | ---- | --- |
| L1 | `crates/zendo-platform/src/runtime/platform/outbound/executor_stop.rs:33` `start_with` | Low | S6 "no new `testing` hook" (checked only by review) | No check guards the N1 shape. Plant A: `start_with` skips `start_serving` and calls `start_served((perform, stopped), …)` itself, so `start_serving` is test-only again. With plant A, `cargo clippy --all-targets -D warnings` gives rc 0, and `nextest -p zendo-platform -p zendo-checks` gives rc 0 with 821 passed (`A-clippy.log`, `A-nextest.log`). No current check covers an ungated `pub` item that only tests call, so this is not a bypass of a guarded rule. | Handoff: a governance check for a `doc(hidden) pub` item of the platform that no non-test code calls, or a note for review. |
| L2 | `crates/zendo-runtime/src/runtime/executor_hooks.rs:50` `start_slow` (`services.walk = walk`) | Low (existed before this change) | S81-31, CORE-3 tests | No test observes the injected walk of the find panel. Plant B makes `start_serving` drop the services that it gets. The agent injection is caught (see Plant B below), but the two tests that inject the slow walk still pass: `terminal_tests` `begin_slow` (S81-31) and `the_runtime_does_only_what_the_core_asks` (CORE-3). The real walk is fast, and neither test asserts that the walk is called. The tests at `36bcd19a` use `slow_services` in the same way, so the gap is older than part D. | Handoff: S81-31 should assert that the walk that never answers was reached, for example with a counter in the walk of the test. |

## N1: `start_serving` on the production path

- Production goes `terminal_start.rs:73` `Executor::start` → `start_with` → `R::services(results.clone(), &context)`
  → `start_serving` → `start_served((perform, stopped), …)` (`executor_stop.rs:27-52`). `start_serving` is no longer
  test-only, and no new item is added. `start_stopping` is deleted, because nothing in production called it any more.
- The old and the new path are the same: `start_stopping` built `R::services` and called `start_served` with
  `(perform, stopped)`, and the new `start_with` does the same through `start_serving`.
- The four stop tests now call `pub(crate) start_served((f, stopped), (), results, Services::default())`.
  `TestRoute::services` returns `Services::default()` (`test_route.rs:170`), so the arguments match the old
  `start_stopping` call exactly. Plant C turns `unless_stopped` into one that ignores the stop (`stopped() && false`).
  All four stop tests fail with it (`C-nextest.log`): `no_command_starts_once_zendo_ends_by_a_panic`,
  `no_command_of_the_loop_starts_once_zendo_ends_by_a_panic`,
  `a_command_on_its_own_thread_is_not_performed_after_the_stop` and
  `a_late_command_is_not_performed_after_the_stop`.
- **Plant B (dropped injection):** `start_serving` drops its `services` and builds `R::services` itself. 8 tests fail
  (`B-nextest.log`):
  - Platform: `effects::tests::the_loop_writes_the_copy_and_the_bell_to_the_terminal_itself` and three
    `frame::tests` (`a_slow_write_of_a_frame_is_a_record`, `the_writes_of_one_minute_are_one_digest_of_their_times`,
    `a_slow_write_at_the_exit_is_a_record`).
  - Runtime, through `executor_hooks::start_with_agent`: four `route::executor_tests`, for example
    `a_question_goes_after_the_write_of_its_note` ("the question went before the write ended", left `[]`).
  - Only the walk injection goes unseen (L2).

## N2: `Hold`

- `tree_watch.rs:25` is now `#[cfg(any(test, feature = "testing"))] pub use super::tree_watch_hooks::hold;`.
  No code in the workspace names `tree_watch_hooks::Hold`. The `Hold` values that `git grep` finds are other types of
  the core. The module doc no longer names `Hold`.
- `pub struct Hold` stays inside the `pub(crate)` module, and the runtime only calls `.open()` on the value that
  `hold` returns. This is the narrowest form.

## Other checks

- The full check on `e32a71fa` passes, with every step at rc 0: clippy; nextest (5,671 passed, 14 skipped); doc
  tests; fmt; and `.githooks/baseline-check.sh --base 36bcd19a`, which shows only moves and lower numbers
  (`clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`). There was no failure, no SIGSEGV and no rustc
  crash.
- `git diff ee436b70 e32a71fa` touches only 5 platform files and adds no gate (two gated lines were reordered and
  `Hold` was dropped). It changes no baseline, `Cargo.toml`, snapshot, graph or `docs/book` file.
- `.githooks/commit-msg` gives rc 0 for `eb43f407` and `e32a71fa`. Both messages describe the new form (the deletion
  of `start_stopping`, `hold` only). The author and the committer are the user. There is no attribution line and no
  version bump.
- After each plant, the file was restored from its copy, and `git status` was clean at the end.
