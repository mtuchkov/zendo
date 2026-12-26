# P1: the platform crate `zendo-platform` (plan, revision 3, at `36bcd19a`)

Status: draft; defaults auto-approved for the final review of the user.

## 1. Layout

- **Crate.** `crates/zendo-platform` depends on `zendo-base` only: `MAY_USE` gets
  `platform → [base]`, `runtime → [platform, core, base]` (principles 2, 9).
- **Paths.** `lib.rs` declares `pub mod runtime { pub mod platform; }` and the top module `atomic`,
  so paths stay `runtime::platform::x` (ADR 0049). zendo-runtime re-exports the module by name and
  keeps no folder `runtime/platform`: one path, one crate. In `MEMBER_SRCS` the platform comes after
  the runtime (top layer down), so `at("src/runtime")` still finds the runtime pillars.
- **Groups** of the user's layout, in commit 21: `event_loop/` (`loop` is a keyword) with `exit/`,
  `inbound/`, `outbound/`, `files/`; `mod.rs` re-exports each module by name.
- **Into the crate:** the loop (generic over `Program`) and the terminal; the executor family
  (generic, with `Perform`); sources (with `Start`); the writer service; exit; the file watches
  and walks; `syntax_load`, `clipboard` (§5); `atomic`.
- **To the runtime root** (files beside `runtime/mod.rs`): the
  binding (`Engine(App)`, which implements the traits; `machine()`, `app_identity()`;
  `terminal.rs`, the entry; `terminal_start`; the input with `Mouse`; the exit words; the terminal
  tests);
  the router (`perform`); `Services`; `sink`; the starter of the subscriptions; the driver.
- **Sink.** `sink.rs` moves whole, with the sealed `Owned`, the `owned!` routes and both
  compile_fail doc tests. The platform declares `Outlet<T>` (`send`, `is_closed`) over base types;
  the root implements it for its local `Sink<M>`. COMP-6 stays a compile-time guarantee.
- **★:** `disk_look`, `placed`, `write_locked`, `block_sum` → `runtime/docs`; `terminal_sound` →
  `runtime/media` (commit 13), the binding passes the player in. `line_scan` has no caller and no
  requirement (only the milestone lists it): deleted.
- **Testing.** Feature `testing`: the hooks live in `runtime::platform::testing`, behind
  `cfg(any(test, feature = "testing"))` (ADR 0049), turned on only by dev-dependencies
  (zendo-runtime's `testing` forwards it; a row of `workspace.rs` checks this). A hook uses std only: it takes a closure run at the pause point, where the test waits on
  its own `Signal`. zendo-test-support stays under `cfg(test)`; a hook that names it fails to
  build. The platform holds no model, so no door.

## 2. The 93 pairs and the edges beyond them

| Pairs | Cut | Commit |
| -- | -- | --: |
| Driver 26 | to the root | 1 |
| `perform` 14 | to the root | 2 |
| lane 3 | the router gives lane and cancel keys | 3 |
| `services` 14 | to the root | 4 |
| writer 2, exit 2 | the writer service; exit waits on it | 5, 6 |
| executor 4 (agent side) | `AgentGate` to `runtime/agent` | 7 |
| tree_watch 6 | `Outlet`; watch limit and status notices as base facts | 8 |
| sources 6, polled 1, executor 1 (`docs::Cmd`) | starter; board poll to `runtime/agent`; the router routes writes (5), looks and scans (9) | 9 |
| effects 6 | the router maps pillar commands to a platform `Effect` | 10 |
| Mouse 2 | held by the Engine | 12 |
| start 5 | moves with the binding | 13 |
| `syntax_load` 1 (`Loader → syntax_watch::stamp`) | `stamp()` and `Stamp` move into it | 14 |

Beyond the key: about 110 edges into `core::app`/`ui` (commits 11, 12, 15, 16) and 47 into
libraries (17): setup values given at start; docs knowledge and the git runner given through a
trait (no new program); telemetry through `Measure`. Each commit message records the counts
platform → `core::app`/`ui`, → runtime root, → libraries.

## 3. Commits

Each commit passes the full check alone, commits `app-graph.md` and `.dot`, and raises no key.

0. **Documents** (§6).
1. **Driver** → `zendo::runtime::Driver` (106 files). 93→67.
2. **`perform`** → root, pure move; its `[own_writes]` and `[rename_writes]` items follow;
   `one_arm.rs:53`. 67→53.
3. **Lane and cancel keys** from the router, tests first. 53→50.
4. **`Services`** → root. 50→36.
5. **Writer service**, tests of WRITE-1, WRITE-2, COMMAND-7 at the service first; the router
   sends a write to the queue of its path, so neither the lane nor `gated` matches a write. 36→34.
6. **Exit waits on the service.** 34→32.
7. **`AgentGate`** → `runtime/agent`. 32→28.
8. **Sink → root, `Outlet`**, base facts. 28→22.
9. **Starter**; `Sources` gets no default look; the router gives looks and scans to the sources,
   the executor's last `docs::Cmd`. 22→14.
10. **Effects**; the player comes from above (`run_to` takes `played`). 14→8.
11. **`Program` 1**: update, subscriptions, wakes, view, quit; `Engine` at the root. 8.
12. **`Program` 2**: start, modes, caret, frame, input. 8→6.
13. **Binding → root.** The platform's `terminal.rs` is renamed `event_loop.rs` and keeps the
    generic loop with frame, modes, caret, effects, input, panic and crash. A new root
    `runtime/terminal.rs` takes the entry, `terminal_start` and the terminal tests;
    `terminal_sound.rs` moves to `runtime/media` (pure move, its list item follows), and the root
    `terminal.rs` names it there: no platform file is its parent. Checklist:
    `perf-compare.sh` (newest layout `crates/zendo-runtime/src/runtime`), `boyscout.sh`,
    `boyscout.rs:114`, `boyscout/perf_compare.rs`, `performance.rs:562`, `tea_tests.rs:472`,
    `core_source.rs:689`, `core-and-runtime.md` (reference). Run `perf-compare.sh`. 6→1.
14. **★ and the last pair.** Precondition: no non-test platform file names a ★ module. Pure
    `git mv` of the docs ★; `line_scan` deleted; `syntax_watch::stamp()` and `Stamp` move into
    `syntax_load`; `pillars-move.md` (draft) follows. 1→0: the key stays, strict at 0; only its
    `[numbers]` item leaves; `governance_exceptions` 85→84. The line leaves in a PR whose base has 0
    (D-S6-3).
15. **Generic executor, lane, abort**; tickets stay inside pillar commands (TICKET-1, TICKET-8).
16. **Generic sources, polled, watches.**
17. **Library edges cut.**
18. **Tests 1**: the mechanism tests of `executor` and `exit` on a test `Program` and test
    commands; the app tests move to the root; the hooks of §1. About 4,700 lines; split executor
    and exit if its critic asks.
19. **Tests 2**: `writer`, `sources`, `lane`, `tree_watch`, `folder_watch`, `budget`; the
    `tree_git*` tests that start git move to the root `tests/` (ADR 0049).
20. **The crate**, tests first in the same commit: `MAY_USE`, `MEMBERS`, `MEMBER_SRCS`;
    `the_platform_names_neither_the_core_nor_a_pillar` (PILLAR-18); the `workspace.rs` row on `testing`; planted rows in
    `a_dependency_up_from_the_checks_is_found`; a node test for a file of the crate, which also
    checks that the runtime pillars are still agent, codenav, docs, machine, media and screen. Then `git mv`,
    `Cargo.toml` (0.0.0, `publish = false`, `[lints] workspace = true`, `testing`), `clippy.toml`
    with the root keys, `members` and `default-members`, re-exports, `pub` only for what the
    runtime names. The files with list items stay ≥ 90 % alike, so the items follow: `tty.rs`,
    `clipboard.rs`, `atomic.rs`, `atomic/in_place.rs`, `atomic/lock.rs` (edits of visibility in
    commit 17). `pillars-move.md`; AGENTS.md: new IO code lives in `crates/zendo-runtime/src/runtime`
    or `crates/zendo-platform/src` (§7). Proof in the message: planted `zendo_core::core::docs::Cmd` and
    `crate::runtime::docs::…` type paths fail with E0433, a planted `zendo-core` dependency fails
    `MAY_USE`; reverted.
21. **Groups**: pure `git mv` into the group folders; the list items follow. Checklist:
    `panics.rs:316`, `wrappers.rs`, `user_data_writes.rs:786`, `core_source.rs:689`.

## 4. Risks

- **Keys that can rise:** `graph_cross_edges`, `graph_core_cross_edges`, `tea_runtime_past_update`.
- **Snapshots:** none change; effects keep their place between frames (FONT-35).
- **macOS:** `tree_watcher.rs:68-76`, `given_paths.rs:46`; the macos-15 job lints the crate.
- **Old gap**, to the handoff: three runtime tests start git or sh.

## 5. Open points (auto-approved for the final review of the user)

1. Base only. 2. `syntax_load` and `clipboard` stay in the platform: several owners call each and
neither names an owner type (PILLAR-12); in a pillar, docs would call another pillar's
non-handler (PILLAR-17). 3. `atomic` joins the platform whole (principle 9), re-exported as
`zendo::atomic`; FAIL-2 unchanged. 4. `line_scan` is deleted. 5. Screen, machine and media still
count as pillars. 6. Timings go to the PR body and the C0 details.

## 6. Documents (commit 0, `draft`)

- **pillars.md rev 7:** new **PILLAR-18** "The platform shall name neither the core nor a pillar."
  It replaces retired PILLAR-5, not reused (highest today PILLAR-17; none on `origin/main`).
  Changed: **PILLAR-1** (a runtime module lives in the platform, the runtime root, a pillar folder,
  or screen, machine or media) and **PILLAR-12** (a module that assembles the app goes to the
  runtime root). The open-point row on `screen`, `machine` and `media` now reads: "S6 kept them;
  they still count as pillars. Default: yes." No growth: the notes of the retired IDs get shorter.
- **ADR 0049:** a layer row and a Verification line, ≤ 60 words.
- **ADR 0045** (approved) stays; its revision goes to the user (§7).
- WRITE-1, WRITE-2, COMMAND-7, BUDGET-1 keep their text.

## 7. For the final review of the user

- **Departures from the layout of 2026-12-24 and ADR 0045** (principle 9; app assembly is no
  platform): `services`, router, `sink` routes, starter, driver, binding and `Mouse` to the runtime
  root; `event_loop/`; §5.2–5.4.
- **ADR 0045 revision** (in `review-of-the-user.md`): the platform crate; the runtime root; guard 2
  is the compiler.
- **PILLAR-18 new; PILLAR-1, PILLAR-12 changed;** screen, machine and media still count as pillars.
- **AGENTS.md** (Architecture), commit 20: "New code that does IO shall live in
  `crates/zendo-runtime/src/runtime` or `crates/zendo-platform/src`, or in a module that only the
  runtime calls."
- **`project-structure.toml`**, not changed (the old path is no `main` entry, so the check passes):

```diff
 [[entry]]
-path = "crates/zendo-runtime/src/runtime/platform"
-about = "The platform of the runtime, which belongs to no pillar: the engine, the terminal, the test driver and the file layer."
+path = "crates/zendo-platform/src/runtime/platform"
+about = "The platform crate below the runtime pillars, which names neither the core nor a pillar: the event loop, the executor, the services of IO and the file mechanisms."
```
