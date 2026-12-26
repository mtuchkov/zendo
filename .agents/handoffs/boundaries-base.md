# Handoff: `boundaries/base`, the plan of real boundaries (2026-12-25)

Branch `boundaries/base`, worktree `.worktrees/4` (zendo session 4). Head at the handoff: the
commit that adds this file, on `dae773e9`. CI branch: `ci/chain-tip`, draft PR #436 (for CI
only, never merge). Notes: [boundaries-base/](boundaries-base/).

## 1. Start here

Read these files first, in this order:

1. This file.
2. [s6-state.md](boundaries-base/s6-state.md): the state of S6 per pillar, the passes on
   `boundaries/base` and the work in the clones, with branches, heads and critic reports.
3. [architecture-boundaries-plan.md](boundaries-base/architecture-boundaries-plan.md): the plan.
   It is the copy to follow and to change.
4. [status-report-template.md](boundaries-base/status-report-template.md): the form of the status
   report, with its 21 rows.
5. [critics/plan.md](boundaries-base/critics/plan.md): the S6 plan with D-S6-1 to D-S6-4.
6. [critics/pending-doc-fixes.md](boundaries-base/critics/pending-doc-fixes.md): the doc fixes that
   the integration owes.
7. When you need them: [part-1.md](boundaries-base/part-1.md) (part 1 step by step and the
   decisions D1–D7), [review-of-the-user.md](boundaries-base/review-of-the-user.md) (gates, drafts
   and notes for the review of the user), and the older handoff of the chain,
   [fix-graph-parent-reads.md](fix-graph-parent-reads.md).

The standing instructions of the user:

- Send a status report every 5 minutes, in the form of the template, in Russian. The first line
  is the ticket counter of #177.
- The main session only steers. All work goes to subagents with a fresh context: implementers,
  critics and the integrator.
- Nothing waits for the user before the manual pass (row 20).
- Decide each gate yourself. Mark it "auto-approved for the final review of the user", and keep
  each document in `status: draft`.
- Never ask the user a design question. Use plain language.
- No AI attribution. No version bump (ADR 0041). No merge into `main`: the user merges by hand. No
  new GitHub issues: a finding outside the scope goes into the PR body, an existing issue or this
  handoff.
- Answer the user in Russian.

## 2. Done

Rows 1–16 of the status report are done. Part 1 (rows 1–4) is detailed in
[part-1.md](boundaries-base/part-1.md); part 2 is detailed below.

| Row | Change | Commits |
|---|---|---|
| 1 | The base: the tip of the chain frozen, CI green | part 1 steps 1, 3, 5, 7, 8; base mark `boundaries/part-1-base` = `c743790f` |
| 2 | No component of the core names its parent or a sibling | `fead6e2b` (`component_neighbors` 8 → 0) |
| 3 | The charters and the goal 0 for the platform dropped (D1) | `6f08be75` |
| 4 | Tests of the seven flows | `5f7ccad1`..`8215beeb` |
| 5 | ADR 0049: layers and visibility (C0) | `413f9311` |
| 6 | The edges up cut (C1) | `17c6c249`..`6ead6b90` |
| 7 | Workspace: checks and test folders in their crates (C2) | `d49bc691`..`ffe1b74b` |
| 8 | The demo as its own crate (C2b) | `bcc3c518`..`9213af22` |
| 9 | The crate `zendo-base` (C3) | `382159de`..`8fba5090` |
| 10 | The narrow interface of the core (C4) | `d04f017d`..`b9e3d85f` |
| 11 | The crates `zendo-core` and `zendo-runtime` (C5) | `8f8db2af`..`c4c603e3` |
| 12 | The layer checks replaced by the compiler (C6–C7) | `e5b8d078`..`556a97fc` |
| 13 | Own key types in base, crossterm removed (K1) | `48c4e50a`..`b6600d3b` |
| 14 | The cards of the seven seams and their owners (S1–S2) | `ad22d293`, fixes `e23ee3d3`, `4039745d`, `f0ae0374`, `c927453a` |
| 15 | The pilot seam "the agent changes a document" (S3–S4) | `8118335a`..`da420c96` |
| 16 | The other six seams (S5) | `c0df63d0`..`e68f67a6` |

Row 17 (S6) is in work. Rows 18 (P1), 19 (R1) and 21 (S7–S8) are not started. Row 20 (the manual
pass) waits for the user.

### Part 2 entries

- **C0** — done, `413f9311` (ADR 0049, draft).
- **S1–S2** — done, `ad22d293`: `docs/zendo/internals/seams.md`, `pillars.md` revision 4 (D7),
  [seam-traces.md](boundaries-base/seam-traces.md). CI of `ad22d293` is green but for the three
  gates.
- **Fixes of the traced defects** — `e23ee3d3` (the say mark ends only with the turn of its own
  question), `4039745d` (the end or cancel of a turn closes its questions and permission requests
  and answers them `cancelled`), `f0ae0374` (wrong requirement IDs in code), `c927453a` (seams
  update).

- **C1** — done, `17c6c249`..`6ead6b90`: the layers guard of ADR 0049 21 → 0;
  `graph_top_cycle_cut` 33 → 23 (no longer a gate).
- **C2** — done, `d49bc691`..`ffe1b74b`: the cargo workspace, `crates/zendo-checks`,
  `crates/zendo-test-support`, and the `crates/` entry of `project-structure.toml` (D4).
- **CI fixes** — `1f3bbe94` and `796a4e26`: the macOS jobs run on `macos-15`; the D6 check now pins
  `macos-15`.
- **C2b** — done, `bcc3c518`..`9213af22`: the demo crate, the check of the version source, and the
  graph reads the member crates.
- **C3** — done, `382159de`..`8fba5090`: `crates/zendo-base`; the counters are always on; the
  `testing` feature; the clippy bans of base, also the terminal IO of crossterm and ratatui; the
  dependency guard, also `event-stream`.
- **C4** — done, `d04f017d`..`b9e3d85f`: the interface of the core is 16 items (about 2 %); each
  `pub(crate)` of `src/core` is `pub(in crate::core)`, so the compiler is the guard; the runtime
  tests build the app through the public `init`. Defect fix `37f2d9e6`: one look number had two
  answers. Review fix `e07be9f3`: the guard counts each `pub(in …)` that leaves the core.
- **C5** — done, `8f8db2af`..`c4c603e3`: `crates/zendo-core` with its own clippy file (80 test
  files take the clock, the seed and the test terminal from test-support), then
  `crates/zendo-runtime`; only the root reads the version and the build values (`46ac31fd`); the
  temporary guard of the layers went, five planted paths up fail the build (E0433), and `MAY_USE`
  of `workspace.rs` checks the layers in `cargo metadata`. Gates: none; the keys of
  `tests/lists-baseline.toml` follow their moved files and folders (Auto approve, `c3746942`).
  Timings of C5 in ADR 0049 and [c0-details.md](boundaries-base/c0-details.md).

- **S3–S4** — done, `8118335a`..`da420c96`: the pilot of seam 2. Each decision of the flow moved
  to the documents, so seam 2 has no seam module; `graph_decisions_outside_owner` 262 → 258;
  `seams.md` revision 2. Gates: none. Critic reports: `/data0/tmp-s4/critic-s3c-r1.md` to
  `-r3.md`.
- **K1** — done, `48c4e50a`..`b6600d3b`: base has its own key, modifier and mouse types; one
  function of the runtime converts the events of crossterm; base has no crossterm, rustix, mio or
  signal-hook in its tree on any target, guarded by `workspace.rs`; ADR 0049 records it. Gate:
  `graph_cross_edges` 1084 → 1203 (see "For the review of the user");
  `graph_decisions_outside_owner` stays at 258.
- **C6–C7** — done, `e5b8d078`..`556a97fc`: the source checks of the interface of the core, of
  CORE-8 and of CORE-1 went, each with a planted mistake as proof; the clippy files of base and the
  core gained the bans that only those checks held, their `lib.rs` forbid the ban lints, and
  `workspace` and `doc_tests` keep both crates lib-only with no doc tests; ADR 0049 has the timings
  of C7, integrated onto the tip after K1; `556a97fc` adds the Limitations of ADR 0049 after the
  integration review. Gates: none, no baseline changes. Result: round 6 accepted with the residuals
  of Follow-ups (a)–(c); the integration critic accepted each commit, `efca196a` and `260d815f`
  with nits; the doc critic accepted `556a97fc` and `e6cf8d3e` with minors, fixed in the doc
  commits of the S5 integration (`/data0/tmp-s4/critic-docs-c6.md`). Critic reports:
  `/data0/tmp-s4/critic-c6-r1.md` to `-r6.md` and `/data0/tmp-s4/critic-c6-int.md`.
- **S5** — done, `c0df63d0`..`e68f67a6`: the other six seams, a test commit before each move, in
  the order 7, 5, 6, 3, 1, 4, then the fixes of the critic rounds. No module of `seams/`: where one
  decision needs the data of two pillars, the root decides (see "For the review of the user").
  `graph_decisions_outside_owner` 258 → 238, `tea_edges_through_the_root` 60 → 59,
  `graph_core_cross_edges` 631 → 629. Gates: none. What stayed in the root is in the plan (S5).
  Integrated after K1 and C6–C7: two test commits import the keys from `zendo::keys`. Critic
  reports: `/data0/tmp-s4/critic-s5-r1.md` to `-r4.md`.
- **S6, codenav** — done, `c19554fc`..`53a8797e`: `LIMITS` moves to `shared::lsp::client`; the
  pillar gives out 13 names from `codenav/mod.rs`; its inner modules are
  `pub(in crate::core::codenav)`, and a path into them from the outside fails with E0603. The
  graph and the baselines do not change. Critic reports: [critic-s6-codenav.md](boundaries-base/critics/critic-s6-codenav.md) and
  [-2](boundaries-base/critics/critic-s6-codenav-2.md) (F1 fixed in `53a8797e`; F2 is Follow-up (d)).
- **S6, agent, passes 1–2** — done, `9b5e05e4`..`1f9a8a95`: the keys of the chat threads move to
  `shared::agent`; the fuse test of the board drives messages, so `board_mut` goes; the threads and
  the hold leave the root; the inner modules are `pub(in crate::core::agent)`, and `agent/mod.rs`
  gives out 78 names, plus 12 under `cfg(test)`; constructors build the messages of the children;
  the title prompt, the review parser, the name question and the metadata of a file move into the
  pillar; the pillar decides the keys of the chip window and the chat tools. Out of the plan:
  `9b5e05e4` keeps the checkout path out of the doctor problem check. Baselines:
  `graph_core_cross_edges` 629 → 563, `graph_cross_edges` 1203 → 1202,
  `graph_decisions_outside_owner` 238 → 235, `graph_root_fan_out` 44 → 42,
  `graph_public_model_fields` 139 → 137, `governance_exceptions` 87 → 85, `parent_doors` 26 → 24,
  `model_changers` 1 → 0, `test_arrange` 1 → 0. Gates: none. The two fixup commits are folded into
  the commits that they fix, so each commit passes fmt and the doc tests. What is left goes to
  pass 3 (plan, S6). Critic reports: [critic-s6-agent.md](boundaries-base/critics/critic-s6-agent.md) and [-2](boundaries-base/critics/critic-s6-agent-2.md).
- **S6, agent, passes 3–5** — done, `2cfb6d40`..`817700f9`, a fast-forward (pass 6 is stacked
  on it): pass 3 `2cfb6d40`..`85c20671`, pass 4 `f2c8a96d`..`f90072cd`, pass 5
  `104ae9a6`..`817700f9`; each pass fixes the findings of the review of the one before. The chat
  view, its cursor, its frozen rows and `Shown` move from the root into the transcript of the
  pillar, and `ui/thread.rs`, the thread tests and inks, `ui/questions.rs` and `ui/background.rs`
  go (the chip inks of `ui/thread_chips*` stay); the root reads facts and
  builds messages with constructors, and the transcript and the view decide the refit, the rounds
  and the click of a step; the background processes and the log of the agent move from the
  leaving group into the pillar (D-S6-1), and the runtime gets their stop and log as plain data;
  the map of shown rows moves into `shared`, so the agent names no docs; the test doors and the
  facts that only tests read go. `agent/mod.rs` gives out 48 names (45 `pub use`, plus `Agent`,
  `Msg` and `lay`), none under `cfg(test)`.
  Baselines: `graph_cross_edges` 1202 → 1196, `graph_core_cross_edges` 563 → 527,
  `graph_decisions_outside_owner` 235 → 226, `graph_platform_to_pillar` 151 → 146,
  `graph_root_fan_out` 42 → 40, `graph_component_cycle_cut` 11 → 5,
  `tea_components_without_shape` 24 → 23, `tea_edges_through_the_root` 59 → 58. Gates: none.
  Out of the plan: `9a29dc1b` bounds the scroll of a links test that could hang the suite. What
  is left goes to pass 6 (plan, S6). Critic reports: [critic-s6-agent3.md](boundaries-base/critics/critic-s6-agent3.md),
  [-agent4](boundaries-base/critics/critic-s6-agent4.md) and [-agent5](boundaries-base/critics/critic-s6-agent5.md); the findings of pass 5 are fixed in pass 6.
- **S6, agent, passes 6–11** — done, rebased from the clones onto `20f5f185` (46 commits, then
  the docs(plan) commit); the code of each commit equals its original commit in the clone
  (map: [integrate-agent-map.txt](boundaries-base/critics/integrate-agent-map.txt)). The four
  groups of the pillar landed: connection, conversation, background work and sessions; the
  answers, outs and commands of the services are base types. `agent/mod.rs` gives out 30 names.
  Baselines against `dae773e9`: `graph_cross_edges` 1196 → 1195, `graph_core_cross_edges`
  527 → 453, `graph_split_structs` 55 → 53, `graph_decisions_outside_owner` 226 → 219,
  `graph_platform_to_pillar` 146 → 127, `graph_root_fan_out` 40 → 36. Gates: none. The bodies of
  four commits were reworded for the critic findings (pass 7 F2, pass 8 F1, pass 9 F1, and N1–N3
  of [critic-s6-integrate-agent.md](boundaries-base/critics/critic-s6-integrate-agent.md)). What
  is left is in [s6-state.md](boundaries-base/s6-state.md).

### S6 state of each pillar

All three pillars are closed to the compiler: each inner module is `pub(in crate::core::<pillar>)`.
The rules of the user of 2026-12-25 for the rest of S6 are in
[s6-state.md](boundaries-base/s6-state.md).

- **Code navigation:** done, on `boundaries/base`, 13 names.
- **Agent:** passes 1–11 on `boundaries/base` (pass 11 ends at `92d2e770`, then the docs(plan)
  commit). After pass 11: 30 names, four of four groups landed. Passes 6–10 are accepted by their
  critics; the critic of pass 11 runs, and its fixes come as pass 12.
- **Documents:** nothing on `boundaries/base`. Passes 1–6 are done and accepted in clones; pass 7
  is in work. After pass 6: 20 names; storage and navigation are groups, editing is not.

## 3. In work at the handoff

The details, with a table per pillar, are in [s6-state.md](boundaries-base/s6-state.md).

- **Agent pillar, pass 11 critic.** Passes 6–11 are on `boundaries/base` (integrated
  2026-12-25). The critic of pass 11 (head `43ef7840` in the clone `/data0/tmp-s4/s6/agent11`,
  `92d2e770` on `boundaries/base`) was running; its fixes come as pass 12, stacked on
  `43ef7840` in a clone, and a second integration adds pass 12 to `boundaries/base`.
- **Documents pillar, passes 1–7.** Clones `/data0/tmp-s4/s6/docs` to `docs7`, branches `s6-docs`
  to `s6-docs7`, stacked on `280f6ab7`, an older base. Passes 1–6 are accepted by their critics.
  Pass 7 had its implementer running in `docs7`.
- **The saved branches.** The head of each clone is on origin, pushed without force:

  | Branch | Head | Branch | Head |
  |---|---|---|---|
  | `wip/s6-agent6` | `6c1e8dad` | `wip/s6-docs` | `dc61c5bf` |
  | `wip/s6-agent7` | `34843b33` | `wip/s6-docs2` | `a8175117` |
  | `wip/s6-agent8` | `d1cd51e6` | `wip/s6-docs3` | `1fef107a` |
  | `wip/s6-agent9` | `2fd1c77e` | `wip/s6-docs4` | `d4e8cac6` |
  | `wip/s6-agent10` | `018a2a69` | `wip/s6-docs5` | `14b11806` |
  | `wip/s6-agent11` | `43ef7840` | `wip/s6-docs6` | `18eb7cb4` |
  | | | `wip/s6-docs7` | `586c4ce4` |

  The `wip/s6-agent*` branches hold the original hashes of the chain; `boundaries/base` holds the
  rebased commits ([integrate-agent-map.txt](boundaries-base/critics/integrate-agent-map.txt)).
- **Check the newest commit in each clone** before you integrate
  (`git -C /data0/tmp-s4/s6/<clone> log -1`): agents ran in `agent11` and `docs7` after these
  heads were saved. A clone can be ahead of its `wip/` branch.
- The clones, the patches of each pass and the build logs are under `/data0/tmp-s4/s6/`. The
  critic reports of S6, the S6 plan and the pending doc fixes are copied into
  [critics/](boundaries-base/critics/), so they do not depend on the scratch disk.

## 4. Next

1. Wait for the critic of agent pass 11 and for pass 7 of the documents pillar. Give each a fresh
   critic; the next pass fixes its findings. Push each new head to its `wip/` branch.
2. Integrate agent pass 12 (the fixes of the critic of pass 11). It is stacked on `43ef7840`,
   whose rebased copy on `boundaries/base` is `92d2e770`: rebase `43ef7840..<pass 12 head>` onto
   the head of `boundaries/base`, and prove that the code of each commit is unchanged.
3. Rebase the documents chain (`280f6ab7` → `s6-docs7`) onto the integrated agent tip. Expect
   conflicts in the root (`app/`), in the graph files and in the baselines. Regenerate the graph
   in each commit with `ZENDO_UPDATE_GRAPH=1`.
4. Apply each open item of [pending-doc-fixes.md](boundaries-base/critics/pending-doc-fixes.md),
   as listed in [s6-state.md](boundaries-base/s6-state.md). The agent rewords and the critic of
   `cc3397a5` and `dae773e9` are done; left: the rewords of `9bbaa479` and `a8175117`, the fold of
   `1fef107a`, and the docs part of the plan line.
5. Run a critic on the integrated range, then the full check, then the push, then the merge commit
   of `ci/chain-tip`. Watch CI after the push.
6. The S6 removal (D-S6-3): remove only what the compiler now holds, each part with a planted
   proof: about 450 lines of `core_source` (the CORE-8 runtime path check and the CORE-1 IO and
   clock checks) and the `graph_core_to_io` part of `app_graph`. Update the spec line (D-S6-4).
   The large removal (about 19,000 lines) moves after R1.
7. P1 (after S6, with S8): the platform crate `zendo-platform`, with no dependency on a pillar. It
   restores the goal 0 for `graph_platform_to_pillar`.
8. R1 (after P1): `graph_decisions_outside_owner`, `tea_components_without_shape` and
   `parent_doors` to 0 by real changes, then strict; with it, Follow-ups (a)–(d); then the large
   removal of D-S6-3.
9. Row 20: the manual pass of the seven flows, by the user, with the guided script
   [row20-guide.md](boundaries-base/row20-guide.md).
10. S7–S8.

## 5. Watch

### Rules learned

- Each pass gets a fresh critic, and the next pass fixes the findings of that critic. Critic
  rounds 1–5 fix every finding; from round 6 a wrap-up critic only checks the fixes.
- Run the integrator alone in the worktree. Implementers and critics work in clones or `git
  archive` copies under `/data0/tmp-s4/` (not `/tmp`: about 5 GB free there), and delete them by
  their literal path.
- Never run two cargo builds in one worktree. An implementer must not edit while a check runs in
  the same tree.
- Disk: `/data0` has about 45–50 GB free. Delete the target of each finished pass, and wait while
  less than 15 GB is free. Build with `CARGO_INCREMENTAL=0`.
- A test that fails once must be investigated. In this session one such failure came from a
  planted mutation.
- The macOS jobs of CI are often cancelled for runner capacity. Rerun them after the run ends.
- Run your own full check on the exact tree before each commit:
  `CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings && CARGO_INCREMENTAL=0 cargo nextest run --no-fail-fast && CARGO_INCREMENTAL=0 cargo test --doc && cargo +1.100.1 fmt --all -- --check`,
  then `.githooks/baseline-check.sh --base <base>`. Before a push also
  `cargo +1.100.1 clippy --all-targets --target-dir target/ci-clippy -- -D warnings`. A doc-only
  commit needs only `cargo nextest run -p zendo-checks` and the baseline check.
- Fold a fixup commit into the commit that it fixes, so that each commit passes fmt and the doc
  tests.
- Never write a `by_design` date or an `Exception approved:` line that the user did not give. A
  key that rises honestly is a gate in the PR body. IF the permission system refuses a baseline
  rise, THEN stop and ask the user.
- Check each commit message with `.githooks/commit-msg`. Never force-push, and never use
  `git stash`, `git restore`, `git reset --hard`, `git checkout -- .` or `--no-verify`.
- `ci/chain-tip` gets, after each push, a merge commit whose first parent is the head of
  `boundaries/base` and whose second parent is the previous `ci/chain-tip`, with a tree that has
  no `.agents/handoffs` (the test `main_has_no_handoff` fails while they exist). Build it with a
  temporary index, so no force-push is needed.
- Older critic reports (`critic-s3c-*`, `critic-c6-*`, `critic-s5-*`, `critic-int-s5.md`,
  `critic-docs-c6.md`) and the probe evidence exist only under `/data0/tmp-s4/`. Their findings
  are recorded in this handoff.

### Gates and drafts

Each is auto-approved for the final review of the user and listed in
[review-of-the-user.md](boundaries-base/review-of-the-user.md). In short: the gates of the base
(`parent_doors` 3 → 26, `graph_cross_edges` 1054 → 1084, the moved `waits.rs`), the K1 gate
(`graph_cross_edges` 1084 → 1203), the decisions of C3, S4, S5 and D-S6-1 to D-S6-4, and the
drafts ADR 0047, ADR 0048, ADR 0049, `pillars.md` revision 4 and `seams.md`.

### Open follow-ups

Planned for step R1 of the plan:

- (a) The check of the doc tests misses four forms that rustdoc runs (L, M, N2 and P of
  `/data0/tmp-s4/critic-c6-r6.md`): a doc block split by an attribute line, a fence inside a
  blockquote, an open fence in a list item, and a doc that any macro metavariable in an attribute
  position writes (the exception for `$doc` covers each). ADR 0049 Limitations names them; the
  plants are in
  [c0-details.md](boundaries-base/c0-details.md) (C6).
- (b) A regression of C6: `code_only` (`clippy_files/code_only.rs`) no longer reads any `br"…"`
  or `cr"…"` as a raw string, since its guard stops at the `r` (the `b` or `c` is an identifier
  char before it). With `#![cfg_attr(any(), x(br"\"))]` in the head of base `lib.rs`, the forbid
  removed and placed in a later string, `the_core_uses_no_io` passes falsely; the check of the doc
  tests reads the source with the same function, so a doc comment can hide the same way. The
  plant is `/data0/tmp-s4/critic-c6-r6/lib_brplant.rs`. Fix: let `b` or `c` stand right before
  the `r`, and test `br"\"` and `cr"\"`. ADR 0049 Limitations names it.
- (c) Not tested: `#[path = "../outside.rs"]` or `include!` of a file outside `src` would also
  carry unread doc comments (the same "reads the source" limit; round 6 of C6).
- (d) `codenav::State` is re-exported because the fact `CodeNav::state` carries it, but only tests
  call that fact (`tests/common/lsp.rs`, `server`): R1 judges whether the fact earns its place
  (F2 of [critic-s6-codenav.md](boundaries-base/critics/critic-s6-codenav.md)).

Planned for no step yet:

- (e) The follow-up of C5 in the plan: the unit tests of the runtime that start `git` or `sh` move
  to the root `tests/` (ADR 0049, Tests). They still exist, for example
  `crates/zendo-runtime/src/runtime/platform/tree_git_tests.rs` and `docs/disk_tests.rs`.

## The last commit of the work

It deletes this file, its folder and `fix-graph-parent-reads*`: `main` holds no handoff. The
`wip/s6-*` branches on origin can go when their work is integrated and pushed.
