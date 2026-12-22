# Critic report: #369 on the stack of #177, round 2 (staged fixes of C-1 to C-3 on f782c35f)

Branch `test/perf-acceptance-stack`, worktree `.worktrees/4`. Role: critic, fresh context; did not
write the change or its fixes. Read-only: no cargo, no change of the worktree but this file; scratch
in `/tmp/critic369-2.*`, removed.

## Verdict: changes needed

C-1, C-2 and C-3 are fixed. The overlay gives the right tree. Five low findings remain: one wrong
file name in the handoff, notes of the deleted handoff that the stack handoff does not keep, the
failure paths of `PERF_TEST_FROM`, docs that do not mention `PERF_TEST_FROM`, and a small gap in the
new test.

## Round 1 findings

| # | verdict | evidence |
|---|---|---|
| C-1 | fixed | `PERF_TEST_FROM=origin/test/perf-acceptance .githooks/perf-compare.sh --copy origin/main <tmp>/copy` exits 0 and prints "it gets the test of origin/test/perf-acceptance". `diff -r` of `src/` of the copy against `git archive origin/test/perf-acceptance` finds no difference: the five perf files, `mod perf` in `terminal.rs` and `pub(super) fn waits_so_with` are the same. `origin/test/perf-acceptance` is `origin/main` (31f37065) plus only those seven files, so the overlay of `main` is exactly the branch that was measured. In the full run, the temporary folder is `$work/a.test-from`, inside `$work`, so the EXIT trap removes it also when `set -e` stops the script. In the full run, the reference tables of `origin/test/perf-acceptance` and HEAD differ only in rustfmt, so the references that `boyscout.sh` takes from the head (main has no table) are the ones that the script prints. The new test fails without the fix: the checkout's uncommitted file and "this checkout" would show. `perf-compare-local.sh` and `perf-tool/` are deleted, and the stack handoff names the new command. |
| C-2 | fixed (see N-1, N-2) | `.agents/handoffs/test-perf-acceptance*` is deleted. B-6, the 8 ms gap, "lib tests, not `tests/perf.rs`" and the ADR 0041 versus AGENTS.md version note moved to "Tell the user at the review". The stale PATCH line is gone. |
| C-3 | fixed | "The check." is reflowed. No line is over 100 columns, and the words are the same as before (whitespace-normalized diff is empty). |

## New findings

| # | location | severity | problem | suggested fix |
|---|---|---|---|---|
| N-1 | `.agents/handoffs/fix-graph-parent-reads.md:175` | low | "the milestone `structural-refactor.md` holds the gap": 4bed17da put the gap of BUDGET-1 into `docs/milestones/tea-architecture.md` (line 91). `structural-refactor.md` does not mention it. | Name `docs/milestones/tea-architecture.md`. |
| N-2 | `.agents/handoffs/fix-graph-parent-reads.md:9`, `:157-159` (deleted `test-perf-acceptance.md`, Next 3 and 5, Watch 1) | low | The stack handoff lost four notes of the deleted handoff. (a) The pull request of #369 needs `Closes #369` and `## Requirement changes` (BUDGET-1: the release-build acceptance tests added, `docs/zendo/internals/frame-and-budget.md`). `pr-requirements.sh` checks that section only when `Closes` is there, so if `Closes #369` is missing, nothing flags it. (b) The body names the label "verifies BUDGET-1" for the review of the user. (c) The critic of boyscout part I of #369 never ran. (d) "Start" still names `refactor/chat-input-facts` (#404) as the top of the stack, but `test/perf-acceptance-stack` now sits on it with no pull request. | In item 9 (#369), add: the branch is the new top above #404 and needs a draft pull request with `Closes #369`, `## Requirement changes` (BUDGET-1, frame-and-budget.md) and the label note. Its boyscout report runs both parts with critics. Update "Start" to the new top. |
| N-3 | `.githooks/perf-compare.sh:54-63` (`overlay`) | low | In the `--copy` mode, `<folder>.test-from` is a sibling of the copy, outside any trap. On a failure it stays behind, and the next run then fails at `mkdir`. I reproduced this with `PERF_TEST_FROM=no-such-rev` (exit 2) and with `PERF_TEST_FROM=origin/main`, a revision with no test (exit 1). The second case fails with `cp: cannot stat '…/terminal_perf*_tests.rs'`, which does not say that the revision has no perf test. | Drop the temporary folder: `git -C "$top" archive "$PERF_TEST_FROM" 'src/runtime/terminal_perf*_tests.rs' \| tar -x -C "$1"`. I checked that this pathspec lists the five files of `origin/test/perf-acceptance`, and that on `origin/main` git fails with "pathspec … did not match any files". Keep the `cp` loop for the checkout case only. |
| N-4 | `.githooks/perf-compare.sh:38-39` (`--copy` usage), `:70-71` (comment of `copy`); `.githooks/boyscout.sh:184-185`; `.skills/zendo-boyscout/SKILL.md:145-147`, "The check." ("the table of the head where `main` has none"); `tests/governance/boyscout/perf_compare.rs:1-4` | low | (a) The comments of `--copy` and `copy()` and the module doc of the tests still say "the test of this checkout". (b) `boyscout.sh` says that perf-compare then gives main "the test of the checkout", and it checks the references of main against the head's table. With `PERF_TEST_FROM`, the references come from that revision's table. The check passes only while the two tables agree, which holds today. (c) The skill says that main "gets the test of the head", but the script takes the checkout. (d) The skill and the script header name a branch of the stack of #177 as the example. That example goes stale when the branch merges. | Name `PERF_TEST_FROM` in (a) and (b). In (b), add that the table of `PERF_TEST_FROM` must hold the head's references. Write "of the checkout" in (c). Put the stack example only in the handoff. |
| N-5 | `tests/governance/boyscout/perf_compare.rs:354-387` | low (nit) | The new test checks only `terminal_perf_tests.rs` and `terminal_tests.rs`. It does not check that the other perf files (`terminal_perf_data_tests.rs`) and the `mod perf` of `terminal.rs` come in, or that nothing is left beside the copy. | Assert the data file and `terminal.rs` as the overlay test does. With the N-3 fix, also assert that the folder holds only `copy` (and the repo). |

## Rules checked, no finding

- Tests: the new test has its own folder (`folder("test-from")`, cleaned first). It sets the
  variable only on the child `Command`, with no process env and no cwd change. There is no sleep.
  It names part III of the boyscout review.
- Handoffs: the work branch has one handoff. The `test-perf-acceptance` handoff and its folder are
  gone. The last commit of the work must still delete `fix-graph-parent-reads*`, as the handoff
  says.
- No AI attribution: the staged diff names no tool, model or agent author.
- POSIX sh: `${PERF_TEST_FROM-}` and `${PERF_TEST_FROM:-this checkout}` are valid under `set -u`.
  The `[ "$from" = "$top" ] || rm -r` line does not trip `set -e`.

Not verified here: the build and the test runs (no cargo, as the brief says).
