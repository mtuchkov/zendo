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

## Part 1, step by step

1. **Freeze** — done. Part C of #363 stopped with no commit; comment on #363 posted.
2. **Remove the promises that D1 drops** — diffs ready, **decided: apply** (see above): [step2-project-structure.diff](boundaries-base/step2-project-structure.diff)
   (six entries lose "Its charter is the AGENTS.md of the folder.") and
   [step2-pillars.diff](boundaries-base/step2-pillars.diff) (PILLAR-5, -8, -9, -10, -14, -15, -16
   to a "Not used" line; `each_pillar_has_a_true_charter` and the term "One page" go;
   `the_graph_keeps_the_pillars` checks PILLAR-6 and PILLAR-7). Apply with `git apply` from the
   repository root; then run the governance and `project_structure` tests.
3. **Full CI** — draft PR #436 (`ci/chain-tip` → `main`, "for CI only — do not merge"; branch
   `ci/chain-tip` = the tip, push the new tip there with `git push origin <rev>:refs/heads/ci/chain-tip`).
   First run (run 51450570912): `baselines` failed (expected: the gates of the chain against `main`),
   `test (2/4)` failed — **read its log** (`gh run view --job 158990689637 --log`, available when
   the run ends) and fix on `boundaries/base`; macOS was still running.
4. **`component_neighbors` 8 → 0** — in work, not committed. The eight items and the plan:
   [step4-neighbors-notes.md](boundaries-base/step4-neighbors-notes.md); fix 1 (`tools` becomes a
   module of `composer`, 8 → 6) is in [step4-neighbors-wip.patch](boundaries-base/step4-neighbors-wip.patch),
   built but not checked; fix 2 (the docs group holds the tabs of each session, `tabs/sessions.rs`
   goes, a private part `docs/tabs_feed.rs`) is not started. No other key may rise on this branch.
5. **Speed** — not done: `PERF_TEST_FROM=origin/test/perf-acceptance .githooks/perf-compare.sh origin/main <tip>`
   on a quiet machine, after a board post `cpu:perf-measurement` (release it after).
6. **Tests of the seven flows** — surveyed: [flows-missing-tests.md](boundaries-base/flows-missing-tests.md)
   (the harness, the mock agent, and the missing tests, highest risk first). None written yet.
7. **Mark the base** — not done: a branch name that does not move, after steps 2–6.
8. **The 17 PRs outside the tip** — surveyed: [prs-outside-tip.md](boundaries-base/prs-outside-tip.md)
   (TAKE / CLOSE / LEAVE for each); the decisions are below.
   **Task from fork 4-10 (task `m1a2a5012a1d1e9c211`, corrected by `m1a2a5029e451e9c212`,
   2026-12-23): take the user-facing bug fixes into the base now**, before the crates move the
   files.
   - **Agreed by the user, take now:** #127 (issue 87), #131 (77), #132 (83), #133 (92), #134 (93),
     #135 (96), #141 (107). Order and porting notes: [prs-outside-tip.md](boundaries-base/prs-outside-tip.md).
   - **Decided by session 4 on the user's word "for the rest — you decide" (2026-12-23), each
     auto-approved for the final review of the user:** take #130 (FAIL-4), #136 (TERM-7), #137
     (CLAUDE-28) with the requirement texts as the PRs word them, listed in the PR body for the
     user's review; take #126 if its tests still fail under dash; take #199 before C2; take #200
     before C5 (one lock for the ACP state; compare with ADR 0044); take #366 before C2 (rewrite
     its fix on the current `baseline-check.sh`); leave #308 open, untouched (a question of the
     user's subscription and secret, outside the plan). #138 and #140 are closed (2026-12-23, with
     their reasons). Nothing else of the 17 is closed.

   For each fix taken: do not merge or cherry-pick blindly. (1) Port its test to the current code
   and run it on `boundaries/base`; (2) if it fails, the bug is still there: fix it in the current
   code, one commit for each bug, naming the issue and the old PR; (3) if it passes, check that the
   ported test really exercises the bug, then report it as already fixed. Tell the user which were
   real on the tip, and report to session 4-10 on the board (status `done` or `failed` on task
   `m1a2a5012a1d1e9c211`). Later plan changes come from 4-10 on the board; its copy of the plan is
   now only a pointer to the one in this folder.

**Done when** the CI of the base is green and each of the seven flows has a test. Then C0.

## From the chain

- The two patches of the chain (decided above: apply, rises as gates):
  `fix-graph-parent-reads/363-door-parents.patch` (`parent_doors` 3 → 66) and
  `fix-graph-parent-reads/363-reexported-module.patch` (`graph_cross_edges` 1054 → 1093,
  `graph_core_cross_edges` 639 → 644, `graph_top_cycle_cut` 32 → 33). The permission system
  refused both rises once: if it refuses again, stop and ask the user.
- Still the user's at the merge review: the gates of the chain (`Exception approved:` lines) and
  the drafts (ADR 0047, ADR 0048, the pillars spec and its open points, the COMP rows after ADR
  0048), listed in the PR bodies #405–#435 and in `fix-graph-parent-reads.md`.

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
