# Handoff: `boundaries/base`, the plan of real boundaries (2026-12-25, R1 and the end of the graph on 2026-12-26)

Branch `boundaries/base`, worktree `.worktrees/4` (zendo session 4). Head at the handoff: the
docs commit `docs(handoff): complete the records of parts A, C and B` on `a8a31821`; origin
`a8a31821` (the docs commit of the end of the graph) until the next push. CI branch:
`ci/chain-tip` at `dac06a6a` (parents `a8a31821`, `d0b2b75a`), draft PR #436 (for CI only, never
merge). Notes: [boundaries-base/](boundaries-base/).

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
6. [critics/pending-doc-fixes.md](boundaries-base/critics/pending-doc-fixes.md): the doc fixes of
   the S6 integrations; all are done (s6-state.md, "The open doc fixes of the integration").
7. When you need them: [part-1.md](boundaries-base/part-1.md) (part 1 step by step and the
   decisions D1–D7), [review-of-the-user.md](boundaries-base/review-of-the-user.md) (gates, drafts
   and notes for the review of the user), and the older handoff of the chain,
   [fix-graph-parent-reads.md](fix-graph-parent-reads.md).

For row 20 (the manual pass), start a new session: it reads
[row20/START.md](boundaries-base/row20/START.md) and runs `row20/setup.sh` itself, with no
prerequisite step by hand.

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

Rows 1–19 of the status report are done. Part 1 (rows 1–4) is detailed in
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
| 17 | The three pillars closed (S6), the large removal | `36bcd19a`..`3e16bfcc`; the removal in R1 and parts A, C, B: `678a7b9b`, `1a87459c`, `01dc207a` |
| 18 | The platform crate (P1) | `5b5286b8` |
| 19 | The ratchets to zero (R1) | `a62dcbb4`..`0a319e26` |

Row 17 (S6) is done: the three pillars are closed, and the large removal of D-S6-3 (12a.3 and
12b) is part B, `01dc207a`, after the steering of the user of 2026-12-26 (evening): the graph and
its checks go, AGENTS.md and the architecture documents hold the rules, and each pull request has
an architecture note. Rows 18 (P1) and 19 (R1) are pushed. Row 20 (the manual pass) is next and
waits for the user. Row 21 (S7–S8) is not started.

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

- **S6, agent passes 12–13, documents passes 1–10, the S6 removal** — done, on
  `boundaries/base`: `36bcd19a` (documents passes 1–7, one squashed commit), `26ed714d` (agent
  passes 12–13, squashed), `232afa14` (docs(plan)), `3b1fde36` (the S6 removal: the key
  `graph_core_to_io` and its rule go, and the clippy files of base and the core ban the channels,
  the crossterm queries and the syntect disk reads and dumps), `3e16bfcc` (documents passes
  8–10, squashed) and `fd6a6e6b` (docs(plan)). Each squash equals its source; the critics:
  [critic-s6-docs-squash.md](boundaries-base/critics/critic-s6-docs-squash.md),
  [critic-s6-agent13.md](boundaries-base/critics/critic-s6-agent13.md),
  [critic-s6rm3.md](boundaries-base/critics/critic-s6rm3.md),
  [critic-s6-docs9.md](boundaries-base/critics/critic-s6-docs9.md), and the integration critic
  `/data0/tmp-s4/s6/critic-int-s6rm-docs.md` (accepted; its L1 is this refresh). Gates: none.
  The large removal of D-S6-3 (about 19,000 lines) moved into R1, parts 12a and 12b.
- **P1, the platform crate** — done, `5b5286b8` on `f9f299dd`, one squashed commit from
  `/data0/tmp-s4/s6/p1` (`36bcd19a..e32a71fa`), pushed with its docs commit `172b1108`; `graph_platform_to_pillar` 92 → 0;
  integration critic [critic-int-p1.md](boundaries-base/critics/critic-int-p1.md) (L1, L2 fixed
  in the docs commit).
- **R1, the ratchets to zero** — done locally, five code commits on `172b1108`: `a62dcbb4`,
  `55ea7219`, `38d586b7` (parts A–G, from the join `r1j`), `ca832bf6` (part H, squash of
  `r1j-h3`) and `0a319e26` (part K, squash of `r1k`); not pushed. `graph_decisions_outside_owner`
  217 → 114 (debt 0, coordination 114 by the Elm debt test), `tea_components_without_shape`
  22 → 8, `parent_doors` 24 → 0, `model_cells` 2 → 0, `frame_reads` 3 → 0. The compiler holds the
  rules of the core (ADR 0050, draft); about 6,000 lines of text checks went. Parts, critics and
  numbers: [s6-state.md](boundaries-base/s6-state.md), R1; open items:
  [review-of-the-user.md](boundaries-base/review-of-the-user.md), "From R1".
- **The end of the graph, parts A, C and B** — done, three squashed commits on `229dfba5`:
  `678a7b9b` (A: the cycle between `docs` and `app` cut, `graph_component_cycle_cut` 5 -> 0),
  `1a87459c` (C: the architecture note in every pull request, checked by
  `.githooks/pr-requirements.sh`; AGENTS.md, Architecture) and `01dc207a` (B: `app_graph`,
  `core_source`, `core_update`, `graph_changes`, the graph and core baselines and the workflow
  Graph changes go, about 36,700 lines; ADR 0051, draft). Critics:
  [critic-a](boundaries-base/critics/critic-a.md), [critic-c](boundaries-base/critics/critic-c.md),
  [critic-b](boundaries-base/critics/critic-b.md), [critic-b2](boundaries-base/critics/critic-b2.md),
  and the integration critic [critic-int-abc](boundaries-base/critics/critic-int-abc.md) (M1, M2,
  L1–L3 fixed in the docs commit that completes the records).
  Parts and numbers: [s6-state.md](boundaries-base/s6-state.md), "A, C and B"; the decisions,
  gate G1 and the open items: [review-of-the-user.md](boundaries-base/review-of-the-user.md),
  "From the steering of 2026-12-26 (evening)".

### S6 state of each pillar

All three pillars are closed to the compiler: each inner module is `pub(in crate::core::<pillar>)`.
The rules of the user of 2026-12-25 and the tables per pass are in
[s6-state.md](boundaries-base/s6-state.md).

- **Code navigation:** done, 13 names.
- **Agent:** passes 1–13 done, 22 names, four groups: connection, conversation, background work
  and sessions.
- **Documents:** passes 1–10 done, 15 names, three groups: navigation, editing and storage.

## 3. In work at the handoff

- **Parts A, C and B**: on `boundaries/base`, pushed with their docs commit `a8a31821`. The stacked
  branch `r1-12a-removal` (`c5c48419`, also `wip/r1-12a-removal-2`) and the gate PR of 11.4 (the
  draft patch [critics/r1g-gate-pr.patch](boundaries-base/critics/r1g-gate-pr.patch)) are
  superseded: part B removes 12a.3 and 12b (D-O10). G1 resolved by decision of the user, 2026-12-26: the checks relying on the graph are removed; baseline-check skips the retired core and graph baselines; no Exception approved line is needed.
  (review-of-the-user.md, "From the steering of 2026-12-26 (evening)", Gates).
- **The saved branches.** The head of each clone is on origin, pushed without force:

  | Branch | Head | Branch | Head |
  |---|---|---|---|
  | `wip/s6-agent6` | `6c1e8dad` | `wip/s6-docs` | `dc61c5bf` |
  | `wip/s6-agent7` | `34843b33` | `wip/s6-docs2` | `a8175117` |
  | `wip/s6-agent8` | `d1cd51e6` | `wip/s6-docs3` | `1fef107a` |
  | `wip/s6-agent9` | `2fd1c77e` | `wip/s6-docs4` | `d4e8cac6` |
  | `wip/s6-agent10` | `018a2a69` | `wip/s6-docs5` | `14b11806` |
  | `wip/s6-agent11` | `43ef7840` | `wip/s6-docs6` | `18eb7cb4` |
  | `wip/s6-agent12` | `25c36bc5` | `wip/s6-docs7` | `35847d5d` |
  | `wip/s6-removal` | `780b1ed2` | `wip/s6-docs9` | `ea39b20c` |
  | `wip/p1-platform-3` | `e32a71fa` | | |

  The branches of R1 (each the last head of its clone under `/data0/tmp-s4/s6/`):

  | Branch | Head | Branch | Head |
  |---|---|---|---|
  | `wip/r1` | `9ed5cae3` (part C) | `wip/r1g-4` | `6c07361f` (part G) |
  | `wip/r1fix` | `fd56d0bb` (part A fixes) | `wip/r1j-6` | `98e27d6a` (part H, rounds 1–5) |
  | `wip/r1bfix` | `f8b0c11e` (part B fixes) | `wip/r1j-h3-2` | `aac5b3e1` (part H3) |
  | `wip/r1comb-2` | `abfff3b0` (parts A–F) | `wip/r1j-h3-removal` | `fb847a7c` (12a.3, stacked) |
  | `wip/r1e-3` | `c534157b` (part E) | `wip/r1k` | `ce296c2d` (part K) |

  The parts of the end of the graph, each the head of its clone under `/data0/tmp-s4/s6/`, are on
  origin: `wip/part-a` `d708af53` (clone `cyc`), `wip/part-c` `94298069` (clone `archnote`) and
  `wip/part-b` `5d4d9da7` (clone `rmg`).

  `wip/r1comb`, `wip/r1e`, `wip/r1e-2`, `wip/r1g`..`wip/r1g-3`, `wip/r1j`..`wip/r1j-5` and
  `wip/r1j-h3` are older heads. The local branch `r1-12a-removal` of the worktree holds the
  stacked removal on the R1 docs commit.

  The S6 branches hold the original hashes; `boundaries/base` holds the rebased or squashed
  commits ([integrate-agent-map.txt](boundaries-base/critics/integrate-agent-map.txt),
  [s6-state.md](boundaries-base/s6-state.md)). `wip/s6-docs8`, `wip/s6-docs8b`,
  `wip/p1-platform` and `wip/p1-platform-2` are older copies.
- **Check the newest commit in each clone** before you integrate
  (`git -C /data0/tmp-s4/s6/<clone> log -1`): a clone can be ahead of its `wip/` branch.
- The clones, the patches and the build logs are under `/data0/tmp-s4/s6/`. The S6 critic
  reports, the S6 plan, the P1 plan and its critics are copied into
  [critics/](boundaries-base/critics/), so they do not depend on the scratch disk.

## 4. Next

State of 2026-12-27: the manual pass (row 20) is recorded (`row20/results.md`), its one fix is in
(`18a1f667`, UNDO-18), and the user went to the merge without S7–S8. The squash of this branch
without the handoffs is PR #438 (branch `boundaries/squash-2`, commit `c45cbcb0` plus the
boyscout commit `c5f6cce4`, `.boyscout/pr-438.boyscout`); it closes #177 and its 66 open
sub-issues. PR #437 (`boundaries/squash`, the first squash) is closed: the boyscout review found
changes (`1a21261a`, `6951d811`, `1aa9aff3` here). Its PR body parts and the findings are under
`/data0/tmp-s4/squash-prep/`.

1. The user reviews and merges #438 by hand (GitHub "Squash and merge" keeps one commit on `main`).
2. After the merge: close the superseded draft PRs that #438 lists (#195 to #436) and delete
   their branches, `boundaries/squash`, `boundaries/squash-2`, `ci/chain-tip` and `wip/s6-*`.
3. A change of a Rust file or of `docs/` on #438 needs the boyscout review again; a fix goes into
   this branch first, then a new squash branch (no force-push).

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
drafts ADR 0047, ADR 0048, ADR 0049, `pillars.md` revision 4 and `seams.md`; from R1, ADR 0050,
`pillars.md` revision 8, `seams.md` revision 5, the decisions D-R1-*, D-R*, D-O1 to D-O8 and the
known limits L1–L27; from the end of the graph, ADR 0051, `pillars.md` revision 9, D-A1, D-A2,
D-B1 to D-B7, D-C1 to D-C8, D-O9 to D-O11, LA-1, LA-2, G-C1 (the missing `CLAUDE.md`), G-C2 and the status changes
of approved documents. G1 resolved by decision of the user, 2026-12-26: the checks relying on the graph are removed; baseline-check skips the retired core and graph baselines; no Exception approved line is needed.

### Open follow-ups

Done in R1: (a), (b) and (c) in part 1 (`a62dcbb4`), (d) in part 2.1 (`CodeNav::state` went,
`55ea7219`), and (e) in part 2 but for about 63 unit tests of the runtime: 28 with a start of their own,
each needing an item only the crate reaches, and about 35 through the git of the crate
(review-of-the-user.md, "From R1", part E). The text of each, as it was:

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
