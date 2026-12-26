# Critic of P1 part D (P1 fix, commits 16-21, F3; `3569d5a1..efffce14`)

Clone `/data0/tmp-s4/s6/crit-p1d` at `efffce14`, target `/data0/tmp-s4/s6/crit-p1d-target` (deleted at the end).
Logs: `/data0/tmp-s4/s6/crit-p1d-logs/` (full check and hook lists of the earlier critic, reused after a check) and
`crit-p1d-logs/r3/` (my plants and mutations). Tools: `/data0/tmp-s4/s6/crit-p1d-tools/` (`hooks.py`, `run3.sh`, `run4.sh`).

## Verdict

**Not accepted yet: 3 Medium and 4 Low findings, which go to one fix round.** Each commit does what plan rev 3 §3
says. The counts I recomputed from each commit's `tests/app-graph.dot` equal the report. The crate
`zendo-platform` truly depends on base only: a planted `zendo_core::…` or `crate::runtime::docs::…` path fails
to build with E0433. A planted `zendo-core` dependency, also a dev-dependency, fails `MAY_USE`. There is no door,
no `cfg(test)` re-export of a model, no exception, no new `by_design` date and no baseline rise. Snapshots and
`docs/book` are byte-equal. The full check and `baseline-check --base 36bcd19a` pass on `efffce14`.

Three things block it:
- **F1:** the production table `starter::KNOWS` has no test. A wrong `notes_folders` survives all 5,668 tests.
- **F2:** two new accessor hooks.
- **F3:** a new `testing`-gated re-export.

The other new hook forms are moves (see the hook table).

## Findings

| id | location | severity | rule | what | fix |
| -- | -------- | -------- | ---- | ---- | --- |
| F1 | `crates/zendo-runtime/src/runtime/starter.rs:40` `KNOWS` (commits 17, 19) | Medium | AGENTS.md Tests (tests keep strength); SUB-2; the brief | At `3569d5a1` the tree source called `docs::tree::notes_folders`, `notes_of` and `named_of` itself, so its tests ran the real knowledge. Now the platform tests run on `test_sources::KNOWS`, which is a copy of that logic. Nothing tests the root table that the program uses. Mutation M2 (`notes_folders: tree::notes_of`) **survives the whole workspace** (5,668 passed). | Add a root test, for example in `starter_tests.rs`, that checks each field of `KNOWS` on a scan with notes, where `notes_of`, `notes_folders` and `named_of` give different results: each field must give the result of its own `docs::tree` function, and the look and the scan must be the real ones. Better: run the tree source of `starter::sources` over a test repo and check that a new notes folder gives a new notes list. Re-plant M2: it must fail. |
| F2 | `crates/zendo-platform/src/runtime/platform/outbound/executor_hooks.rs:11,16` `Executor::services_mut`, `sources_mut` (commit 18, D-D5) | Medium | S6 rule "no new `testing` hook"; plan §1 (a hook is a closure at a pause point) | At the base the hooks were three narrow `cfg(test)` functions: `adopt_agent`, `slow_services` and `hold_looks`. They are now two new public accessors that give any `testing` user `&mut` of all the services and of all the sources. The root trait `executor_hooks::Hooks` rebuilds the three narrow hooks on top of them. The access is wider than before, and the form is not that of plan §1. | `sources_mut`: replace it with the two old hooks made generic on `Executor`, `set_look(look)` and `hold_looks(around)`. They are the same names as at the base, they pass through to `Sources`, and they use std only. `services_mut`: the platform cannot name `AgentHandle` or `find::Walk`, so a narrow generic form is not possible. Keep it only as the moved form of `adopt_agent` + `slow_services`, with the root as its only user: the platform's own tests (`terminal_effects_tests`, `terminal_frame_tests`) read the field `executor.services`. List it for the user in the handoff hook list. If the orchestrator rejects even that, inject the two values at construction through the existing seam `Route::services(results, &context)`. |
| F3 | `crates/zendo-platform/src/runtime/platform/mod.rs:23` `#[cfg(any(test, feature = "testing"))] pub use files::tree_watch_hooks;` (commit 21); `files/mod.rs` `pub mod tree_watch_hooks`; `files/tree_watch_hooks.rs` items (commit 20) | Medium | S6 rule "never add a `cfg(test)` re-export"; plan commit 20 "`pub` only for what the runtime names" | This re-export is new and gated for tests. Its only user is the platform's own `tree_watch_tests.rs`. At the base the module was `#[cfg(test)] pub(super) mod`. Commit 20 also made `round`, `rounds`, `Gate`, `HOLDS` (a `pub static Mutex`) and `Signal` public, but the runtime names only `tree_watch::hold` (`terminal_scenario_tests.rs:1085`). | Delete the re-export, and import `super::tree_watch_hooks` (or the `files::` path) in `tree_watch_tests.rs`. Make the module private, keep `hold`/`Hold` `pub` behind `testing` through `tree_watch`, make the other items `pub(crate)`, and move `rounds`, which only platform tests use, to `cfg(test)`. |
| F4 | `crates/zendo-platform/src/runtime/platform/outbound/executor_tests.rs:129,146-148` (moved in commit 18) | Low (old gap, at the base too) | AGENTS.md Tests (a wait has a `WITHIN` deadline and its failure names what it waited for); same cause as F3 of critic-p1c | `answers.recv().await` has no deadline in `a_command_does_not_hold_its_caller` and `writes_end_in_the_order_of_their_requests`. The executor holds a sender, so a missing answer hangs the test instead of failing it. Commit F3 fixed only the two waits in the root `executor_tests.rs`. | Wrap each wait in `time::timeout(WITHIN, answers.recv())`, with a message that names the answer. Fold the fix into F3 or make it a commit of its own. |
| F5 | `crates/zendo-runtime/src/runtime/starter.rs:50` `own` (commit 16) | Low | AGENTS.md Tests (strength), SUB-2 | No unit test checks the map `Sub → Own`. M1 (`Sub::Tree → None`) and M5 (`Sub::Disk → None`) are killed, but only by scenario and flow tests that fail at their 30 s `WITHIN`. The arm `Sub::Pty` is not covered by a direct test either. | Add a table test in `starter_tests.rs` with one row for each arm (Pty, Disk, Tree, and a pillar sub → `None`). |
| F6 | `crates/zendo-platform/src/atomic/lock.rs:25` `user_locks` (commit 20, D-D7) | Low | WRITE-17 (one lock folder for all zendo of a user) | `user_locks` now builds `$HOME/.zendo/locks` itself, a second copy of `setup::config::config_dir`. The two are equal today, but no test ties them together: a change of `config_dir` would leave the locks behind. | Add a runtime test: `atomic::user_locks() == config::config_dir().join("locks")` (WRITE-17). |
| F7 | `crates/zendo-checks/tests/governance/app_graph.rs:1364` (commit 20) | Low | PILLAR-18 (its named test) | The PILLAR-18 test leaves out dev-dependencies. Plant P2 (`zendo-core` as a dev-dependency of the platform) **passes** `the_platform_names_neither_the_core_nor_a_pillar`. Only the `MAY_USE` test catches it. This is no bypass today, but the test of the requirement alone does not hold the rule. | Delete `&& d.kind != "dev"` (zendo-test-support is not in its member list anyway), and re-plant P2. |
| I1 | hooks (table below) | Info | S6 hooks rule | These are moves of an existing hook whose form had to change at the crate boundary: `atomic::pause_by` (the pause point `waits::paused_by_test` of the base, now injected), `budget::without_stalls(stalled)`, `platform::testing::{Watch, watch}` (the `scenario`/`tests::waits` calls of the loop, named in plan §1), `Sources::hold_looks(Around)`/`set_look`, `Executor::idle/drain`, `Writer::idle/waiting`, `Lane::idle`, `on_way`, `on_first_pause`, `pauses`. They use std only and the runtime uses them. Accepted. | No change needed. |
| I2 | MSG-8 (commit 18) | Info | MSG-8 | The old frame test through the loop is now split: the platform test checks the loop → `Told::Frame`, `engine_tests` checks `Told::Frame → Msg::Frame`, and `chat_draw_model_tests` checks the core laying on `Msg::Frame`. M4 (`Told::Frame → Msg::Tick`) is killed by 6 tests, so no coverage is lost. | No change needed. |
| I3 | `/data0/tmp-s4/s6/p1-project-structure.diff` | Info | project structure | The diff is complete: the only entry with the old path is the one it replaces. Its `about` does not name `atomic` (FAIL-2), which lives in the crate but outside `src/runtime/platform`. | Optional, for the user: path `crates/zendo-platform`, with "and the writes of user data" in the `about`. |
| I4 | `inbound/mod.rs` (commit 21, D-D9) | Info | the user's layout | The writer service is in `inbound` ("its answers come through the queue"), but it does the write commands that leave the core, and the executor, the lane and the exit feed it. | For the final review of the user; no change needed. |
| I5 | `engine.rs` `impl DerefMut` | Info | critic-p1c F2 | This finding is still open (report: "decision needed"). It is not part of this review. | The orchestrator decides. |

## Hooks (`cfg(test)`/`testing` items of non-test files; `crit-p1d-logs/hooks-*.txt` by `hooks.py`)

Line counts (T = `testing`-gated, t = `cfg(test)`): `36bcd19a` 8 T / 138 t, `3569d5a1` 8 / 134, `efffce14`
49 / 96. Most of the T lines are `cfg(test)` items that became `testing` items, because the runtime's tests
now reach them across the crate boundary.

| hook | at `36bcd19a` | at `efffce14` | verdict |
| -- | -- | -- | -- |
| lock pause point | `cfg(test)` `waits::paused_by_test()` in `lock::pause` | `testing` `pause_hooks::paused()` + `pub fn pause_by(fn)` | moved (I1) |
| `on_first_pause`, `pauses` | `testing` / `cfg(test)`, `pub(crate)` | `testing`, `pub` (`pause_hooks.rs`) | moved |
| clock without stalls | `cfg(test) pub(crate) without_stalls()` | `testing pub without_stalls(fn() -> Duration)` | moved |
| `Executor::idle`, `drain` | `cfg(test)` | `testing` (+ a `WITHIN` const) | moved |
| `adopt_agent`, `slow_services`, `hold_looks` | `cfg(test) pub(crate)` on `Executor` | `testing pub services_mut`, `sources_mut` + root `cfg(test)` trait `Hooks` | **new, wider (F2)** |
| `Sources::hold_looks`, `set_look`, `HeldLooks` | `cfg(test)` | `testing pub hold_looks(Around)`, `set_look`; `HeldLooks` at the root | moved |
| `Writer::idle`, `waiting`; `Lane::idle` | `cfg(test)` | `testing` | moved (root `writer_tests` reads `waiting`) |
| `terminal_frame::on_way` | `cfg(test)` | `testing` | moved |
| scenario/waits of the loop | `cfg(test)` calls into `scenario`/`tests` | `platform::testing::Watch` registry; root `testing::watch(&scenario::Watcher)` | moved (plan §1) |
| `tree_watch_hooks` | `cfg(test) pub(super) mod`, items `pub(in crate::runtime)`/`pub(crate)` | `testing pub mod`, `pub` items, **`pub use` at the platform root** | **re-export new, too wide (F3)** |
| `abort::len`, `Lane::closes`, folder_watch, tty, panic | `cfg(test)` | `cfg(test)` | unchanged |
| test modules | `test_app` | `test_program`, `test_route`, `test_sources` (`cfg(test)`); `use super::test_route` in group mods | test-only, no re-export |

## Mutations (each one reverted with `git checkout HEAD -- <literal path>`; the tree is clean after each one and at the end)

| id | commit | mutation | result |
| -- | -- | -- | -- |
| M1 | 16 | `starter::own`: `Sub::Tree(_) => None` | killed: `terminal::scenario::a_key_is_handled_while_a_command_runs` (at its 30 s wait), graph summary |
| M2 | 17 | `KNOWS`: `notes_folders: tree::notes_of` | **survived** the workspace, 5,668 passed (F1) |
| M3 | 20 | `pause_hooks::paused`: ignores `PAUSED_BY` | killed in 1 s: `docs::disk::…wait_for_a_write_of_zendo`, 2 `setup::sync::git` tests |
| M4 | 18 | `engine`: `Told::Frame => Msg::Tick` | killed: `engine::…each_thing_the_loop_tells…`, `a_burst_of_messages_gives_one_frame`, 3 more scenario tests, `program_terminal::an_action_gets_the_time_to_its_frame` |
| M5 | 16 | `starter::own`: `Sub::Disk(_) => None` | killed: `route::executor_tests::a_look_…one_sequence`, `core_messages::a_look_…does_not_hide_a_change…`, 2 scenario tests (each at 30 s) |

## Plants

- P1: in `outbound/gate.rs` (not a test file) I planted `type PlantedCore = zendo_core::core::docs::Cmd;` and
  `type PlantedPillar = crate::runtime::docs::find::Walk;`. `cargo check -p zendo-platform` fails with E0433 for
  both (`r3/p1.log`).
- P2: I planted `zendo-core` as a dev-dependency of the platform. The workspace `MAY_USE` test fails, but the
  PILLAR-18 test passes (F7, `r3/p2.log`). The earlier critic's `plant2.log` showed a normal dependency failing
  both tests.

## Checks per commit

- Counts (`p1a-tools/counts.py` and `crit-p1c-tools/key.py` on each commit's `tests/app-graph.dot`):
  3/0/29 at P1, then 0/0/29 at 16, then 0/0/18 from 17 on. The key is 0 throughout.
  `graph_cross_edges` goes 1188 → 1180 (17) → 1179 (20), and `graph_top_cycle_cut` 23 → 22 (20). Each matches
  the report and its baseline. Against `36bcd19a`, only numbers that go down and list items that follow a move
  change (all keep their old dates).
- Commit messages: `.githooks/commit-msg` gives rc 0 for all 8 commits. The author is the user. There is no
  attribution line and no version bump.
- Stale paths: every `crates/zendo-{platform,runtime}/src/**.rs` path in docs, skills, checks, hooks and tests
  exists, except for the two perf-compare fallbacks of older layouts (known).
- The deviations hold up. 17: `tree_git` moves to `runtime/docs` (D-D2) and the `Knows` table replaces a trait
  (F1 is the gap that comes with this). 18: the app exit tests move whole, and the platform has 5 mechanism tests
  (I2). 21: the groups are real modules with re-exports by name (D-D9), and only F3 is a problem.

## Evidence

- Full check on `efffce14`: the earlier critic's logs (`crit-p1d-logs/status`: clippy, nextest, doc, fmt and
  baseline all 0; nextest 5,668 passed and 14 skipped, the count of the tip; `baseline.log` names the
  `zendo-platform` moves). It ran 20:32-20:36, before its plants (20:37). I did not run it again, as the brief
  allows.
- My runs: `crit-p1d-logs/r3/{status,status4,p1,p2,m1..m5}.log`. No SIGSEGV and no rustc crash. Each failure
  above is caused by its mutation; no test failed without one.
