# Wrap-up critic report: #369 round 6 (f1da860c)

## Verdict: ACCEPT

f1da860c fixes H1 to H6 of round 5 (`critic-369e-report.md`). All six findings were valid, and each
fix is correct. Each of H1 to H5 has a test that fails when its fix is undone. H6 only rewraps a
comment and needs no test. I found no regression and no high finding. One low residue of H2 is
listed under "For later".

## What I ran

- I read the diff of `.githooks/boyscout.sh`, `tests/boyscout.rs` and `.skills/zendo-boyscout/SKILL.md`,
  the round-5 report, the implementer's report, and `.githooks/perf-compare.sh` (how it chooses "new
  step") and `.github/workflows/pr-requirements.yml` (the arguments of CI).
- `check10.log` ends with 4220 passed, 13 skipped, EXIT 0.
- **One mutation (H3).** I trusted this fix least because it rests on how the stack is set up. In
  the copy `/tmp/critic-369f` I removed the `git merge-base --is-ancestor "$head" "$ref"` guard
  from the top loop and ran `cargo test --test boyscout`. The result was 44 passed and 2 failed:
  `a_lower_pull_request_changed_after_the_top_of_its_stack_was_cut_fails` and
  `a_branch_that_does_not_contain_the_head_does_not_count_for_the_top`. Both failed with an empty
  stderr, so the check passed when it should have failed: the regression is caught. I removed the
  copy afterwards.
- No command wrote to `/data0/src/zendo` or its worktrees. `git status` is clean.

## Round 5 findings

| # | Valid | Verdict | Evidence |
|---|-------|---------|----------|
| H1 | yes | fixed | `disagree` now prints "a new step that main lists". This matches perf-compare.sh, which prints "new step" only when rev-a has no reference (`ref_a[k] > 0` fails). Where main has no table, perf-compare overlays the head's test on main, so every step gets a reference and "new step" never appears. The check's `main = head` fallback agrees with this. The real table has no reference of 0, so no step of main can reach "new step" by that route. The test `a_new_step_that_main_lists_fails` covers the fix: without it, the raised row 20/24/22 passes the reference check (head 20), the gate check and over_rows. `a_new_step_within_the_gate_of_the_head_passes` now uses a step that only the head has, which is correct. |
| H2 | yes | fixed (residue, see "For later") | The commit before `->` must be an ancestor of `$base`, `origin/main` or `main`. Failed `merge-base` calls inside the `&&` list do not trip `set -e`. CI passes `origin/$BASE_REF` with `fetch-depth: 0`, so `origin/main` exists there. Two tests cover it. `a_run_that_names_no_commit_of_main_before_its_arrow_fails` catches the removal of the check. `the_top_pull_request_of_a_stack_compares_with_main_and_not_with_its_base` catches a check that accepts only `$base`. |
| H3 | yes | fixed | The top loop counts a branch only when it contains `$head`. In CI `$head` is `pull_request.head.sha`, not the merge commit, so a rebased or merged top branch can contain it. The mutation above confirms that the two new tests catch the regression. The positive stack test still passes, because `top` is cut after the lower PR's evidence commits. |
| H4 | yes | fixed | The loop now runs over `%(refname)`. Ref names cannot hold spaces, `:` or glob characters, so word splitting and `$ref:$path` stay safe. Every git call in `table_faults`, `changed_after` and `listed_steps` accepts a ref name. Each branch that holds the file adds a line `  <branch>: <fault>`. All seven top tests now match their specific fault, so undoing the fix fails them. |
| H5 | yes | fixed | `listed_steps` prints its reason and returns 1. The caller adds that reason to its fault, for both the head and main. The test asserts the specific message and that stderr has exactly 2 lines. Under the old `fail` inside `$(...)`, stderr had 4 lines, so the test catches the regression. |
| H6 | yes | fixed | No comment line of the script is over 100 columns (checked with awk). |

## Regressions

None found. Points I checked:

- The switch from `objectname` to `refname` in the loop.
- `$base` is used inside `table_faults` on the top path. There it is the lower PR's base, and that is correct.
- `set -e` around the new `merge-base` calls.
- The skill text and the header comment of the script match the new behavior.

## For later (low, not blocking)

- **F1 (low, residue of H2).** `$base` stays in the list of refs that count as main. For the top
  PR of a stack, `$base` is the branch of the lower PR, so any commit of that PR can stand before
  `->`. Example: the lower PR's head, with a reference raised in its own table. That would pass as
  "main". No test needs `$base`: CI always has `origin/main`, and the tests have `main`. Possible
  fix: check only `origin/main` and `main`, and add a test where the commit before `->` is a
  commit of the base branch that is not on main.
