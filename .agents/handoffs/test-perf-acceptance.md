# Handoff: test/perf-acceptance (#369)

Branch `test/perf-acceptance` from `main` 31f37065, in `.worktrees/4-9`. No pull request yet.

## Done

- The perf tests of the real loop (`src/runtime/terminal_perf_*_tests.rs`): a document of 10 MB
  and of 50 MB, a transcript of the shape of the longest session, a tree of 5,000 files; open,
  scroll, page up and down, home and end. Each step has a reference (its longest cycle on `main`,
  rounded up to whole ms, from three quiet runs) and a gate (+20 %).
- `.githooks/perf-compare.sh origin/main <head>` prints the table of part III.
- Part III of the boyscout review in `AGENTS.md`, the skill and `.githooks/boyscout.sh`, with 46
  tests in `tests/boyscout.rs`.
- Six critic rounds; the last (wrap-up) accepted f1da860c. Full check of f1da860c green: 4220
  passed, 13 skipped.
- Boyscout part I (TEA): no finding (`test-perf-acceptance/bs-tea-report.md`); its critic has not
  run yet.

## Next

1. Fix the findings of boyscout part II (`test-perf-acceptance/bs-req-report.md`) with the brief
   `test-perf-acceptance/brief-part-ii-fixes.md`: B-1 to B-5, and B-7 (the wording of the step
   `start`, note 1 of the part I report). An implementer stopped on the API limit before any edit.
2. B-6 waits for the user: a change of `project-structure.toml` (the `about` of `.boyscout` and
   `.skills` do not name part III). Show the diff, get the approval, or the user decides "no change
   needed".
3. A critic for each part (I and II) with the fixes.
4. Part III: on a quiet machine (board post `cpu:perf-measurement`, the other sessions paused, no
   cargo in `ps`), run `.githooks/perf-compare.sh origin/main HEAD` on the final head. The earlier
   table `test-perf-acceptance/compare3.out` is of ac864d70 and is stale for the check.
5. Write `.boyscout/pr-<n>.boyscout`, delete this handoff and its folder, push, open the draft pull
   request with `Closes #369` and `## Requirement changes` (BUDGET-1: acceptance tests added,
   `docs/zendo/internals/frame-and-budget.md`).

## Watch

- The pull request body names: the label "verifies BUDGET-1" for the review of the user; the perf
  tests are lib tests in `src/runtime`, not `tests/perf.rs`; `main` is already over 8 ms on chat
  open of a long transcript and on expand of every folder.
- For later (wrap-up round, `test-perf-acceptance/critic-369f-report.md`, F1): `boyscout.sh` still
  accepts a commit of the base before `->` in `compared`; accept only `origin/main` and `main`.
  Put it in the pull request body.
- The machine has memory faults: a test binary that dies with SIGSEGV in `ld-linux` before it runs
  was corrupted at link; delete it by its path, rebuild, check again.
- Each commit raises PATCH by one (now 0.163.83); never `--no-verify`.
