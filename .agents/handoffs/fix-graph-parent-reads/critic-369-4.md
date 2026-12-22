# Critic report: #369 on the stack of #177, round 4 (staged fixes of R-1 and R-2)

Branch `test/perf-acceptance-stack`, worktree `.worktrees/4`. Role: critic, fresh context; did not
write the change or its fixes. Read-only: no cargo, no change of the worktree but this file. The
scratch work ran in `/tmp/critic369-4.*`: a `--shared` clone with `origin/main` and
`origin/test/perf-acceptance`, and the staged script (`git show :.githooks/perf-compare.sh`).

## Verdict: accept

R-1 and R-2 are fixed. The success path is unchanged. I found one new nit (N-1), and it does not
block the change.

## Old findings

| # | verdict | evidence |
|---|---|---|
| R-1 | fixed | `overlay` checks `src/runtime/terminal_perf_tests.rs` after the pipe and exits 2 with "PERF_TEST_FROM <rev> has no perf test". GNU tar: `PERF_TEST_FROM=origin/main --copy origin/main` gives git's pathspec error, then the message, and exit 2. I put a fake `tar` first in `PATH` that exits 0 on an empty stream, the way bsdtar does. The result is the same: exit 2 with the message. An invalid revision (`no-such-rev`) gives git's "not a valid object name", then the message, and exit 2. The `exit 2` runs inside `{ … }`, the last command of an AND-OR list, so `set -e` cannot skip it. `copy` calls `overlay` in the same position. |
| R-2 | fixed | The test now runs into `copy`, then into `copy2`. It asserts exit 2 and `PERF_TEST_FROM {old} has no perf test` for each run, so a second run that fails because the folder exists ("File exists", exit 1) fails the test. The check of `copy.test-from` is gone. In its place, a listing check fails on any `copy*` entry except `copy` and `copy2`. The doc's claim about tar holds because the test asserts the script's own message, not tar's exit code. `rustfmt --check --edition 2024` passes on the staged file. |

## Success path and `set -eu`

- `PERF_TEST_FROM=origin/test/perf-acceptance --copy origin/main <dir>` exits 0. It creates the
  five files `terminal_perf{,_data,_reference,_steps,_user}_tests.rs`, and each one is the same
  as its blob in `origin/test/perf-acceptance` (`cmp`). The copy also gets `mod perf;` in
  `terminal.rs` and `pub(super) fn waits_so_with` in `terminal_tests.rs`.
- The branch without `PERF_TEST_FROM` (the `cp` loop) is unchanged. `${PERF_TEST_FROM-}` and
  `${PERF_TEST_FROM:-…}` are safe under `set -u`. `sh -n` and `bash --posix` accept the script.
- What `|| true` hides: a failure of git, which the explicit check now catches, and a failure of
  tar. When tar fails before it writes the main file, the explicit check catches that too. When
  tar fails after it writes the main file, for example on a full disk, the `printf >>` and `sed >`
  that come next almost always fail as well, and `set -e` stops the script. Then the failure shows
  at the build ("no numbers" and the end of the log). I found no case in which the hidden status
  gives a wrong table.

## New findings

| # | location | severity | problem | suggested fix |
|---|---|---|---|---|
| N-1 | `.githooks/perf-compare.sh` `overlay`, `tar -x -C "$1" 2>/dev/null \|\| true` | low (nit) | `2>/dev/null` hides every error of tar, not only the "does not look like a tar archive" error on an empty stream. When tar fails for another reason, such as no space or no permission, the user reads only "has no perf test", and that is wrong. The test name `…_fails_and_leaves_nothing` is also still not exact: `copy/` and `copy2/` stay, which is correct for folders that the user named (R-2 (c), not fixed). | Optional: first check the revision with `git -C "$top" cat-file -e "$PERF_TEST_FROM:src/runtime/terminal_perf_tests.rs"` and print the message there. Then run the pipe without `2>/dev/null \|\| true`, so that `set -e` and tar report any other failure. Rename the test to `…_fails_with_exit_2`. |

## Checked, no finding

- No new comment line is longer than 100 columns. The new `echo` line in `copy` has 106 columns,
  and the script already has code lines of that length.
- The staged diff has no AI attribution.

Not verified here: the build, clippy and the test runs (no cargo, as the brief says). The test
logic was checked by running the same commands by hand. No real bsdtar is installed on this
machine; a shell stand-in took its place.
