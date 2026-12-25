# Handoff: `boundaries/base` — part 1 of the plan of real boundaries (2026-12-23)

Branch `boundaries/base`, worktree `.worktrees/4` (zendo session 4), based on `99866ad5` = the tip of
the #177 chain (`refactor/pillars-guards`, PR #435). Notes: [boundaries-base/](boundaries-base/).
The older handoff of the chain is [fix-graph-parent-reads.md](fix-graph-parent-reads.md); its
folder holds every critic report and the two waiting patches.

## The plan and the decisions

- **The plan** is [architecture-boundaries-plan.md](boundaries-base/architecture-boundaries-plan.md)
  in the notes of this handoff (moved here from fork session 4-10 on 2026-12-23, at the user's word; it is the
  copy to follow and to change). Its last change (2026-12-23): C2 is now the crate of the repository
  checks (`crates/zendo-checks`, with `zendo-test-folder`), the demo is C2b; C6 removes only the
  layer checks. When the user changes the plan with fork 4-10, keep this file in step.
- **Nothing merges into `main`.** All work stacks on the tip. The user merges by hand, when and if.
- **Taken with their defaults** (the user: "stop and do this"): D1 (#363 stops after the written
  guards; the narrow interface of a pillar moves to S6; PILLAR-5 to 0, the charters and their skill
  are dropped — recorded on #363), D2 (draft PR #436 from the tip to `main`, for CI only), D5, D6.
- **Decided by session 4 on the user's word "for the rest — you decide" (2026-12-23), each
  auto-approved for the final review of the user:** D3 yes (crate `zendo-base`; update #191 and
  ADR 0045 as drafts), D4 yes (the top folder `crates/`; the exact `project-structure.toml` diff
  goes into the PR body of C2), D7 three pillars (documents, agent, code navigation; the change of
  the approved ADR 0045 is a draft for the user's review); the step 2 diffs are applied; the two
  waiting patches of the chain are applied with their rises as gates in the PR body. IF the
  permission system refuses a baseline rise, THEN stop and ask the user: do not work around it.
- **The user's word of 2026-12-23:** nothing waits for the user before the acceptance (part 4).
  Every gate is decided and marked auto-approved; the documents stay `draft`.

## Part 1, step by step

Commits since `4fba69f6` are listed with their step.

1. **Freeze** — done. Part C of #363 stopped with no commit; comment on #363 posted.
2. **Remove the promises that D1 drops** — done, `6f08be75`: PILLAR-5, -8, -9, -10, -14, -15, -16
   retired to a "Not used" line; the key `graph_platform_to_pillar` is a ratchet. #363 stays open
   while exceptions name it.
3. **Full CI** — draft PR #436 (`ci/chain-tip` → `main`, "for CI only — do not merge"). The
   branch `ci/chain-tip` carries one extra commit on top of the tip that drops the handoffs (the
   test `main_has_no_handoff` fails while they exist). That commit is a merge: its first parent is
   the tip, its second parent the previous `ci/chain-tip` (now `1ecc0aca` on `db79919b`), so no
   force-push is needed. `baselines` fails on the gates below (expected).
4. **`component_neighbors` 8 → 0** — done, `fead6e2b`. The notes and the WIP patch of this step in
   the folder are history only.
5. **Speed** — done: `.githooks/perf-compare.sh origin/main b9e3d85f` passed all 33 gated steps on
   run 1. Slower but within the gates: document-50-mb `write_wheel` +34 %, `write_pages` +34 %,
   `write_save` +19 %, `read_wheel` +18 %; the ungated transcript start went from 1.3 to 2.5 ms.
6. **Tests of the seven flows** — done, 11 commits `5f7ccad1`..`8215beeb`; survey:
   [flows-missing-tests.md](boundaries-base/flows-missing-tests.md). It includes `1e1bb1de`
   (TOOLS-16 defect): write mode follows a rename outside zendo.
7. **Mark the base** — done: the branch `boundaries/part-1-base` marks `c743790f` (pushed; it does
   not move).
8. **The 17 PRs outside the tip** — done for the decided ones; survey:
   [prs-outside-tip.md](boundaries-base/prs-outside-tip.md). Each bug was real on the tip; one
   commit per bug, each names the issue and the old PR:
   #131 `a0d34f97`, #134 `45ed66b8`, #141 `17dcf292` (+ `6c8e34ec`, a clock stop in the chip
   test), #136 `c23d7f49`, #137 `9ea8d2e6`, #130 `32468ac7`, #127 `54808b7c`, #132 `76d6f9a2`,
   #133 `01b06e51`, #135 `db5fbd9f`. Also: #126 `426025e9` (process tests under dash), #199
   `b645b1bb` + `962919ae` (a sync test that passed by chance), #366 `db79919b`. #200 is left
   (see below); #308 stays open, untouched; #138 and #140 are closed. Task `m1a2a5012a1d1e9c211`
   reported `done` to session 4-10.

Outside the plan: `247c7da9` fixes a race of the panic limit (the end limit started before the
report was written; FAIL-11 test failed on a busy machine). `62eec738` fixes the macOS awk of
`baseline-check.sh` (test `hook_awk`). `c743790f` fixes a lint (the queue of a thread is taken
with `mem::take`).

**Part 1 is complete.**

## Part 2, so far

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
  graph and the baselines do not change. Critic reports: `/data0/tmp-s4/critic-s6-codenav.md` and
  `-2.md` (F1 fixed in `53a8797e`; F2 is Follow-up (d)).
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
  pass 3 (plan, S6). Critic reports: `/data0/tmp-s4/critic-s6-agent.md` and `-2.md`.
- **S6, agent, passes 3–5** — done, `2cfb6d40`..`817700f9`, a fast-forward (pass 6 is stacked
  on it): pass 3 `2cfb6d40`..`85c20671`, pass 4 `f2c8a96d`..`f90072cd`, pass 5
  `104ae9a6`..`817700f9`; each pass fixes the findings of the review of the one before. The chat
  view, its cursor, its frozen rows and `Shown` move from the root into the transcript of the
  pillar, and `ui/thread*`, `ui/questions.rs` and `ui/background.rs` go; the root reads facts and
  builds messages with constructors, and the transcript and the view decide the refit, the rounds
  and the click of a step; the background processes and the log of the agent move from the
  leaving group into the pillar (D-S6-1), and the runtime gets their stop and log as plain data;
  the map of shown rows moves into `shared`, so the agent names no docs; the test doors and the
  facts that only tests read go. `agent/mod.rs` gives out 49 names, none under `cfg(test)`.
  Baselines: `graph_cross_edges` 1202 → 1196, `graph_core_cross_edges` 563 → 527,
  `graph_decisions_outside_owner` 235 → 226, `graph_platform_to_pillar` 151 → 146,
  `graph_root_fan_out` 42 → 40, `graph_component_cycle_cut` 11 → 5,
  `tea_components_without_shape` 24 → 23, `tea_edges_through_the_root` 59 → 58. Gates: none.
  Out of the plan: `9a29dc1b` bounds the scroll of a links test that could hang the suite. What
  is left goes to pass 6 (plan, S6). Critic reports: `/data0/tmp-s4/critic-s6-agent3.md`,
  `-agent4.md` and `-agent5.md`; the findings of pass 5 are fixed in pass 6.

## Next

C0–C7, K1, S3–S5, the codenav part of S6 and passes 1–5 of its agent part are done (see Part 2).

1. S6: pass 6 of the agent pillar (in work), then the documents pillar, then the removal of the
   parts that the compiler holds (D-S6-3).
2. P1 after S6, with S8 (the user's word of 2026-12-24): the platform crate
   `zendo-platform` with no dependency on a pillar; it restores the goal of 0 for
   `graph_platform_to_pillar`.
3. R1 after P1 (the user's word of 2026-12-24): `graph_decisions_outside_owner`,
   `tea_components_without_shape` and `parent_doors` to 0 by real changes, then strict; with it,
   the Follow-ups below.
4. Part 4: the acceptance of the user.
5. S7–S8.

K1 (done) and R1 make the target principles of the plan hold with no exception.

## From the chain

- The two patches of the chain are applied: `255bee01` + `ab049502`, and the door check fix
  `a278fc41` (it removed false positives of a struct with the same name in a sibling). No exception
  is written; the rises are gates.
- Still the user's at the merge review: the gates of the chain (`Exception approved:` lines) and
  the drafts (ADR 0047, ADR 0048, the pillars spec and its open points, the COMP rows after ADR
  0048), listed in the PR bodies #405–#435 and in `fix-graph-parent-reads.md`.

## Follow-ups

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
  (F2 of `/data0/tmp-s4/critic-s6-codenav.md`).

Planned for no step yet:

- (e) The follow-up of C5 in the plan: the unit tests of the runtime that start `git` or `sh` move
  to the root `tests/` (ADR 0049, Tests). They still exist, for example
  `crates/zendo-runtime/src/runtime/platform/tree_git_tests.rs` and `docs/disk_tests.rs`.

## For the review of the user

- **Gates** (`.githooks/baseline-check.sh --base 99866ad5`): `parent_doors` 3 → 26,
  `graph_cross_edges` 1054 → 1084, and the new item
  `system_calls.crates/zendo-test-support/src/testing/waits.rs`: git sees the move 87 % alike, below
  the 90 % of the auto approve, and no honest change reaches 90 % in one range (two merges would
  avoid it).
- **The `crates/` entry of `project-structure.toml`** (D4): the exact text is in `cb2bcc22` and in
  the current file.
- **The D6 check pins `macos-15`** in place of `macos-latest`.
- **Release builds run in parallel again:** the earlier serialization was dropped.
- **Decisions of C3:** the counters are always on; the `testing` feature; no enum variant only for
  tests; the test helpers of base live in test-support.
- **The K1 gate** (`.githooks/baseline-check.sh --base e9939b58`): `graph_cross_edges` 1084 → 1203,
  auto-approved for the final review of the user. The rise is honest: the key and mouse types of
  crossterm were outside the repository and no edge; the same uses now count as edges into base
  `keys`. Base has no crossterm, rustix, mio or signal-hook in its tree on any target, and
  `graph_decisions_outside_owner` stays at 258.
- **C4 defect fix `37f2d9e6`**, proposed requirement: "When the core asks for a look at the disk
  under a number, the system shall ask under that number the same branches as the source of the
  disk, so that each number has one answer for them."
- **`main` has no required status checks;** only the owner can change that.
- **Requirement texts taken as the old PRs word them:** TERM-7 in
  `docs/zendo/terminal/shell-blocks.md`, CLAUDE-28 in `docs/zendo/chat.md`, FAIL-4 in
  `docs/zendo/failures.md`. FAIL-4 mixes an Event clause and a State clause.
- **#366 rule:** a changed date of approval must be strictly after the date that it replaces, so a
  re-approval on the same day needs the next day. It changed one AGENTS.md sentence: the window of
  a date of approval is now "the window that the header of `.githooks/baseline-check.sh` states"
  in place of "a date before the date of the base or more than one day after the day of the head
  commit, in UTC".
- **#200 / issue 193 left:** it conflicts with ADR 0044 (recovery of a poisoned lock). The user
  decides the issue.
- **ADR 0044 is approved**, so this sentence (from `247c7da9`) waits for the user: "the time limit
  of the end is 5 seconds from the report; the trace and the report have their own limit of 30
  seconds; an end at either limit prints no message".
- **TOOLS-16:** the proposed requirement that write mode follows an outside rename; its text is in
  the message of `1e1bb1de`.
- **ADR 0049** (draft).
- **The acceptance steps of CORE-1 and CORE-8** (step C6), auto-approved for the final review of
  the user: `the_core_uses_no_io` reads the clippy files and the `lib.rs` of base and the core, and
  `the_core_does_not_name_the_runtime` reads the dependencies in `cargo metadata`, not the source
  (`docs/zendo/internals/core-and-runtime.md`). The requirements did not change.
- **Offer: the numbers of the app graph block nothing** (plan, step C6). Default, auto-approved
  for the final review of the user: yes for the numbers of `tests/graph-baseline.toml`, which
  become a report; no for the rule checks (`core_source`, `core_update`, `pillars`, `wrappers` and
  the keys of `tests/core-baseline.toml`), which keep failing.
- **seams.md:** the owners of the seams, its proposed requirements, and the proposed revisions of
  NOTE-27 and COMMAND-7.
- **pillars.md revision 4:** three pillars; the texts of PILLAR-1, -4, -11 and -12.
- **ADR 0045:** the needed changes listed at the end of seams.md.
- **#191:** the base takes text, keys and shared; the clipboard IO goes to the runtime;
  test-folder becomes test-support; ADR 0049 is its "ADR 0047"; C0–C7 replace P1–W4.
- **The clipboard IO moved to the runtime** (C1).
- **UX question:** the order of the three quits with a background process and a busy terminal.
- **The decision of S4** (2026-12-24), auto-approved for the final review of the user: option 1.
  The owner of the data decides, and the root passes messages; seams are rare. Principle 8 of the
  plan is rewritten to this rule. Where one decision needs the data of two pillars, the decision
  of S5 below applies.
- **The decision of S5** (2026-12-24), auto-approved for the final review of the user: no module of
  `seams/`, also not for `say` and `quit`. Where one decision needs the data of two pillars, the
  nearest common parent, the root, decides (COMP-3), and the graph counts it. It replaces the seam
  modules of the decision of S4; seams.md revision 4 and principle 8 of the plan say so.
- **D-S6-1** (the plan of S6), auto-approved for the final review of the user: the models that the
  root keeps move into their pillar: `base_pick` and `link_open` to the documents, `background`
  and `agent_log` to the agent (ADR 0048); `pillars.md` follows.
- **D-S6-2**, auto-approved for the final review of the user: the documents close with the seam
  work that they still need (constructors, so that the root builds no child messages; value types
  in base; views in the pillar). An interface above about 30 names is recorded with its count and
  cause, and the work goes on.
- **D-S6-3**, auto-approved for the final review of the user: the large removal moves after R1. In
  S6 only the parts that the compiler now holds go, each with a planted proof: the CORE-8 runtime
  path check and the CORE-1 IO and clock checks of `core_source`, and the `graph_core_to_io` part
  of `app_graph`. After R1 the rest goes; `wrappers` stays.
- **D-S6-4**, auto-approved for the final review of the user: the line of `core-and-runtime.md`
  that names `core_source.rs` names the test that replaces it; the acceptance test names stay, as
  metadata tests in `workspace.rs`.

## For the plan (no new tickets)

- The chip column layout chooses by the shape of the text (rows with different leading empty
  cells, code with one tab inside a line). A cleaner rule needs a mark on the chip of where it
  came from.
- One point of the drop of `tea_components_without_shape` comes from the layout: `composer` has no
  folder.
- After a key typed ahead, a prompt that changed since the last command stays in the typed
  command.
- Typing ahead faster than the shell echoes can lose the last characters of a command.
- An outside-in test with the mock agent of esc that cancels a waiting permission request:
  `Conn::cancel` has no test.
- A new thread that drops its queue, or a removed thread, gives no `Withdrawn`: the say arrow stays
  until esc or the exit of the agent.
- Between esc and the end of the turn, a pick on the open question is dropped.
- C5: the runtime tests that use `core::times` need a home (C2 or C3 decides).
- `c0-details.md` names `core::ui::memo`, which C1 moved to `text::memo`.
- The GitHub macOS runners drop jobs for capacity ("not acquired"), on `macos-latest` and on
  `macos-15`: a part may need a manual rerun.
- `move_as_title` should become a real message.
- Under one look number, an older fact can arrive after a newer one; the next look heals it.
- The perf slowdowns of step 5 (document-50-mb writes +34 %).
- S5: the two probe tests that timed out at 30 s on the base are not defects: each probe had a
  wrong setup. The heading link in a new note: the typed lines start on row 2 after `# ` and an
  empty line (FLOAT-17), so the cursor on row 2 sat on the title; with the cursor on the link, on
  row 4, the jump works. The ctrl-click after a new line: the mock language server answered only
  at the old position (LSP-17); zendo sent the right position, and NAV-8 shows "no definition".
  Evidence: `/data0/tmp-s4/probe-defects/0001-*.patch`.

## Reports to the user

Every 5 minutes, in the form of
[status-report-template.md](boundaries-base/status-report-template.md): its table has 21 rows.

## How the work was done (keep it)

- Implementers and critics are subagents with a fresh context; briefs: the templates in this folder
  ([brief-template-move.md](boundaries-base/brief-template-move.md),
  [brief-template-guards.md](boundaries-base/brief-template-guards.md)) and
  `fix-graph-parent-reads/briefs.md`. Critic rounds 1–5 fix every finding; then a wrap-up critic
  (AGENTS.md "Code review": after five rounds a critic only checks the fixes).
- Run your own full check on the exact tree before each commit, never two cargo builds in one
  worktree, `CARGO_INCREMENTAL=0`:
  `CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings && CARGO_INCREMENTAL=0 cargo nextest run --no-fail-fast && CARGO_INCREMENTAL=0 cargo test --doc && cargo +1.100.1 fmt --all -- --check`,
  then `.githooks/baseline-check.sh --base <base>`; before a push also
  `cargo +1.100.1 clippy --all-targets --target-dir target/ci-clippy -- -D warnings`.
- An implementer must not edit while your check runs in the same worktree (it spoiled one check).
- Critics build in a `git archive` copy under `/data0/tmp-s4/` (not `/tmp`: about 5 GB free there)
  and delete it by its literal path.
- Never write a `by_design` date or an `Exception approved:` line that the user did not give; a key
  that rises honestly is a gate in the PR body. The permission system refuses some baseline rises:
  stop and ask the user.
- No AI attribution; commit messages checked with `.githooks/commit-msg`; no version bump
  (ADR 0041); never force-push, `git stash`, `git restore`, `git reset --hard`, `--no-verify`.
- Answer the user in Russian; status reports start with the ticket counter of #177.

## The last commit of the work

deletes this file, its folder and `fix-graph-parent-reads*`: `main` holds no handoff.
