# Critic report: #369 on the stack of #177, round 5 (wrap-up, staged fix of N-1)

Branch `test/perf-acceptance-stack`, worktree `.worktrees/4`. Role: wrap-up critic, fresh
context; did not write the change or its fix. Read-only: no cargo, no change of the worktree but
this file. The scratch work ran in `/tmp/critic369-5.*`: a `--shared` clone with `origin/main`
and `origin/test/perf-acceptance`, and the staged script (`git show :.githooks/perf-compare.sh`).

## Verdict: accept

N-1 is fixed. The success path is unchanged. No new finding.

## N-1

| # | verdict | evidence |
|---|---|---|
| N-1 | fixed | `overlay` now runs `git cat-file -e "$PERF_TEST_FROM:src/runtime/terminal_perf_tests.rs"` first and exits 2 with "PERF_TEST_FROM <rev> has no perf test". Then `git archive … \| tar -x -C "$1"` runs with no `2>/dev/null` and no `\|\| true`. `PERF_TEST_FROM=origin/main --copy origin/main` and `PERF_TEST_FROM=no-such-rev --copy origin/main` both give that message and exit 2, with no git or tar noise. I put a fake `tar` first in `PATH` that passes the first call (the copy of the revision) and fails the second call (the overlay) with "No space left on device". The script then prints tar's own error and stops with tar's status before it patches `terminal.rs` (no `mod perf;`), so the user no longer reads a wrong "has no perf test". The test is renamed `a_perf_test_from_without_the_test_fails_with_exit_2`. The name and its doc comment are exact: it asserts exit 2 and the message for `copy` and `copy2`, and no other `copy*` entry. No other file names the old test name except the earlier critic reports. |

## Checked, no finding

- Success path: `PERF_TEST_FROM=origin/test/perf-acceptance --copy origin/main <dir>` exits 0.
  The five files `terminal_perf{,_data,_reference,_steps,_user}_tests.rs` match their blobs in
  `origin/test/perf-acceptance` (`cmp`). The copy also gets `mod perf;` in `terminal.rs` and
  `pub(super) fn waits_so_with` in `terminal_tests.rs`.
- The branch without `PERF_TEST_FROM` (the `cp` loop) is unchanged. A checkout without the test
  still fails there (exit 1), as before.
- The full run: `measure` calls `copy` in the main shell, not in a subshell, so the `exit 2` of
  `overlay` ends the script and the `EXIT` trap removes `$work`.
- The pipe has no `pipefail`, so only tar's status counts. The `cat-file` check runs first, so git
  can fail there only for reasons outside the revision, such as a broken repository.
- `sh -n` accepts the staged script. The new code lines have 103 and 102 columns. The script
  already has longer code lines.
- The staged diff has no AI attribution.

Not verified here: the build, clippy and the test runs (no cargo, as the brief says). I checked the
test logic by running the same commands by hand.
