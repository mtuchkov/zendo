# Critic of P1 part C (commits 11-15, `16b8f320..3569d5a1`)

Clone `/data0/tmp-s4/s6/crit-p1c` at `3569d5a1`, target `/data0/tmp-s4/s6/crit-p1c-target` (deleted at the end).
Logs: `/data0/tmp-s4/s6/crit-p1c-logs/`. Tools: `/data0/tmp-s4/s6/crit-p1c-tools/` (`key.py`, `mut.sh`).

## Verdict

**Accepted, with three Low fixes.** Each of commits 11-15 does what plan rev 3 §3 says. The counts I
recomputed from each commit's `tests/app-graph.dot` equal the commit messages and the report. The `Program`
trait, the `Engine`, the generic loop, the effects, the exit and the generic executor keep the behaviour:
MOUSE-1/2, the exit words, the bell, the panic and crash paths, tickets and aborts, the lane, the writer's
single queue, and the late writes. The strict `graph_platform_to_pillar = 0` is honest: no non-test platform
file names a pillar or the runtime root by any path, alias, `super` chain or macro. There is no door, no new
`testing` hook, no `cfg(test)` re-export, no exception, no new `by_design` date and no baseline rise.
Snapshots, `docs/book` and every `Cargo.toml` are byte-equal to `36bcd19a`. The full check and
`baseline-check --base 36bcd19a` pass on `3569d5a1`. All 6 mutations are killed (one only by a hang, see F3).

## Findings

| id | location | severity | rule | what | fix |
| -- | -------- | -------- | ---- | ---- | --- |
| F1 | `docs/zendo/internals/file-writes/waiting-backup.md:52` (commit 14) | Low | AGENTS.md Project structure / the commit's own "callers take the new path"; checklist completeness | The spec still names `crates/zendo-runtime/src/runtime/platform/disk_look_tests.rs` (WRITE-40). Commit 14 moved that file to `runtime/docs/`. This is the only stale path left: I checked every `crates/zendo-runtime/src/runtime/**.rs` path in docs, skills, checks, src and tests. The other miss, `perf_compare.rs:610`, is a fixture of the older layout and is correct. | Change it to `crates/zendo-runtime/src/runtime/docs/disk_look_tests.rs` and fold the fix into commit 14. A reference-only edit needs no approval. |
| F2 | `crates/zendo-runtime/src/runtime/engine.rs`, `impl DerefMut for Engine` (commit 11, D-C2) | Low | MODEL-3 (only `update` changes the model); ADR 0028 | `DerefMut` is public, so any code at the runtime root or in `main` can take `&mut App` from the engine outside `update`. With the impl removed, `cargo check --workspace --lib --bins` passes: no production code uses it. `cargo check --tests` gives 46 errors, all in zendo-runtime unit tests: `exit_tests.rs` 34, `terminal_frame_tests.rs` 7, `terminal_{tests,scenario_tests,measure_tests,perf_tests}.rs` 5. It opens no new access, because the owner held the `App` before, but the engine is now the one place that steps the model. | Drop `DerefMut` (keep `Deref`) when commit 18 moves the exit and frame tests onto a test `Program`. Until then, the tests can set up the state on the `App` before `Engine::new`. State it in commit 18's message. |
| F3 | `crates/zendo-runtime/src/runtime/platform/executor_tests.rs:479`, `the_highlight_of_a_window_starts_a_parse_only_when_the_cache_needs_one` | Low (old gap, since `b87e748f`) | AGENTS.md Tests (a wait has a deadline far above normal, `WITHIN`, and its failure names what it waited for) | `answers.recv().await` has no deadline, and the executor holds a sender, so the channel never closes. Mutation M3 (the executor drops the spread highlight runs) made the test hang for 58 minutes, until the run was killed by SIGTERM, when it should have failed. A real regression of DOC-3 would stall CI in the same way. | Wrap the wait: `tokio::time::timeout(waits::WITHIN, answers.recv())` with the message "the window has its colors". Per AGENTS.md "Defects", this goes in a commit of its own that names the cause. |
| F4 | `docs/milestones/pillars-move.md` table (commit 14) | Info | none yet | The platform rows still list `exit_words`, `perform`, `services`, `sink` and the driver as platform modules, and `terminal` where the code now has `event_loop`. Commit 14 updated only the ★ modules and `line_scan`, as plan §3 says; the platform rows are planned for commit 20. | No change now; commit 20 must update these rows. |
| F5 | `platform/writer.rs` `trait Told` (commit 15, D-C15) | Info | WRITE-2, ADR 0043 | One queue for the answers and the end of a path used to be guaranteed by one `Sink` type. It is now a trait contract: `queue()` must be the queue under the outlet. `impl writer::Told<Msg> for Sink<writes_io::News>` keeps it (`Sink::queue`), and the const checks in `writer_tests` pin the types. | No change needed. |
| F6 | perf-compare run of the report | Info | BUDGET-1 | The report says "the test of <rev> failed" for both revisions and gives no cause. The cause is clear: `best_of_three` fails when a step is over its gate, the base had 8 steps over (for example `open` at 1.447 ms against a 1.200 ms gate), and the tip had 1 (`transcript_on` at 4.828 ms against 4.800 ms) on a busy machine. Everywhere else the tip is faster than or close to the base. | Rerun perf-compare on a quiet machine once, on the top of the stack (boyscout part III). |

## Counts per commit (recomputed from each commit's `tests/app-graph.dot`)

`p1a-tools/counts.py` for platform → `core::app/ui` / root / libs; `crit-p1c-tools/key.py` (the rule of
`pillar_keys::platform_to_pillar`: a platform node → a node of a core or runtime pillar) for the key.

| commit | key (dot) | key (baseline) | app/ui / root / libs | message |
| -- | --: | --: | -- | -- |
| 16b8f320 | 8 | 8 | 64 / 16 / 45 | start |
| 11 9d9d6c48 | 8 | 8 | 47 / 16 / 46 | equal |
| 12 9c110ed9 | 6 | 6 | 41 / 15 / 45 | equal (Mouse ×2 gone) |
| 13 e27f7517 | 1 | 1 | 38 / 12 / 41 | equal (`terminal::start` ×5 gone) |
| 14 ddd5d70a | 0 | 0 | 38 / 12 / 30 | equal (`syntax_load → syntax_watch` gone) |
| 15 3569d5a1 | 0 | 0 | 3 / 0 / 29 | equal |

Commit 14 also changes `graph_cross_edges` from 1189 to 1188 (`line_scan` deleted) and `governance_exceptions` from 85 to 84 (only the
`[numbers]` item of the key leaves; the strict line stays, D-S6-3). These are the only number changes against `36bcd19a`, besides
93 → 0. The list items that move follow their files (`terminal_sound.rs` → `media`, `perform.rs` × 2), and
baseline-check accepts them as moves.

## Honest 0

- The non-test platform files name `crate::core::shared` (base) and `core::app::At` (`clock.rs`, already
  there at `36bcd19a`), plus `core::app::Sub` (`sources.rs`, the 3 app edges planned for commit 16). No
  `crate::runtime::<pillar|root>` path, no `super::super::super` path and no macro of the program appear.
- Only `cfg(test)` files name the root or a pillar: `executor_hooks.rs` (Router, `docs::find`) and the test
  hooks of `event_loop.rs`. These are the old `cfg(test)` items of the app executor, moved by D-C18 and not
  new; commit 18 moves them.
- Every platform module with code is a graph node, including the `#[path]` children of `event_loop` and
  `executor::stop`. `executor_due/late/news` hold only `impl Executor` blocks, which the graph counts on `Executor`.
- `a_pillar_declares_each_component_visibly` passes. No core `mod` declaration changed in the range: the only
  core edit is one doc comment in `core/app/new.rs`.

## Behaviour checked by reading

- MOUSE-1/2: `Shown.mouse` became `Engine.mouse`. `Writes::wrote` gives back the hits of the written frame, and
  the program then calls `show`, at the same point where the old code called `shown().mouse.show`. The screen read
  takes `shown().frame` and the engine's mouse, and sends through `Sink::new(executor.results())`, which equals the
  old `Executor::tell`.
- The bell: `Effect::Ring if !played()` writes `BELL` (moved into effects); `played` is `P::ring`, which is
  `terminal_sound::ring`. The Copy, Bytes and Read arms are unchanged.
- The exit words: `exit_words.rs` was moved without any change, and `Program::{moves, given_up, way_out_words}` call it.
  `Told::Settle`, `Told::WayOut` and `Told::Say` map to the old messages (engine test).
- Start: the order is still screen, executor (`begin`), start messages, size, keyboard. `tell_the_sync` now runs
  after `open_screen` (D-C9). It only installs a callback into the queue, so nothing changes. `given_up` is
  restored on every path.
- Panic and crash: `terminal_panic` and `terminal_crash` are unchanged, except that `given_back` became
  `pub(in crate::runtime)`. The `Caret` → `Cursor` change keeps the same two fields, so cursor writes are unchanged.
- Executor: cancel, keep and take now go through `R::cancel` and `R::key`. The highlight spread is in
  `Router::spread`, in the same order after `in_order`, and its lock is dropped before the spread runs. `of_files` is
  the old closure. The lane's `write_of` is the old `keys::write_of`.

## Mutations (each reverted with `git checkout HEAD -- <path>`; clean tree at the end)

| id | mutation | result |
| -- | -------- | ------ |
| M1 | `engine.rs` `show`: `drop(hits)` in place of `self.mouse.show(hits)` | killed: `terminal::scenario::each_event_becomes_one_message` |
| M2 | `terminal_effects.rs`: `Effect::Ring if played()` | killed: `effects::tests::the_loop_writes_the_copy_and_the_bell_to_the_terminal_itself` |
| M3 | `executor.rs`: drop the runs of `R::spread` | killed only by a hang: `the_highlight_of_a_window_starts_a_parse_only_when_the_cache_needs_one`, SIGTERM after 3,497 s (F3) |
| M4 | `executor.rs`: `self.aborts.keep(None)` | killed: `a_cancelled_request_that_waits_does_not_start` |
| M5 | `route.rs` `of_files`: drop `Cmd::File(FileOp::Move { .. })` | killed: `a_way_out_does_a_held_move_that_its_drain_releases`, `a_way_out_does_the_moves_that_its_drain_releases` |
| M6 | `engine.rs`: `FocusGained → Msg::Focus(false)` | survives the zendo-runtime lib tests (the engine test has no `FocusGained` row); killed by `sessions_term::core_messages::each_event_of_the_terminal_becomes_a_message` |

## Evidence (on `3569d5a1`, `CARGO_INCREMENTAL=0`)

- `cargo clippy --all-targets -- -D warnings`: exit 0 (`clippy.log`).
- `cargo nextest run --no-fail-fast`: 5650 run, 5650 passed, 14 skipped (`nextest.log`). No failure, no SIGSEGV.
- `cargo test --doc`: exit 0, including both `runtime::sink` compile_fail tests (`doc.log`).
- `cargo +1.100.1 fmt --all -- --check`: exit 0.
- `.githooks/baseline-check.sh --base 36bcd19a`: exit 0 (`base.log`).
- `git diff --stat 36bcd19a 3569d5a1 -- tests/snapshots docs/book '*Cargo.toml' Cargo.lock`: empty.
- The commit 13 checklist is complete (`perf-compare.sh`, `boyscout.sh`, `boyscout.rs`, `perf_compare.rs`,
  `performance.rs`, `tea_tests.rs`, `core_source.rs`, `core-and-runtime.md`, and more). A grep finds no
  `platform::terminal`, `platform::{app_identity, machine, system_dates, exit_words, disk_look, …}`,
  `syntax_watch::stamp`, `Executor::tell` or `executor.decor()` outside `.agents` handoff history and the fixtures
  of older layouts. The only miss is F1.
- DerefMut probe (F2): `derefmut.log` (lib and bins exit 0) and `derefmut-tests.log` (46 errors in zendo-runtime tests).
