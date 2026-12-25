# Part 1 of the plan of real boundaries and its decisions

Parent: [boundaries-base.md](../boundaries-base.md). Moved here from the handoff of session 4 on
2026-12-25, unchanged. Commits since `4fba69f6` are listed with their step.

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
   [flows-missing-tests.md](flows-missing-tests.md). It includes `1e1bb1de`
   (TOOLS-16 defect): write mode follows a rename outside zendo.
7. **Mark the base** — done: the branch `boundaries/part-1-base` marks `c743790f` (pushed; it does
   not move).
8. **The 17 PRs outside the tip** — done for the decided ones; survey:
   [prs-outside-tip.md](prs-outside-tip.md). Each bug was real on the tip; one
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

## The plan and the decisions

- **The plan** is [architecture-boundaries-plan.md](architecture-boundaries-plan.md)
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
