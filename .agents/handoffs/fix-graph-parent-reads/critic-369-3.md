# Critic report: #369 on the stack of #177, round 3 (staged fixes of C-1..C-3 and N-1..N-5 on f782c35f)

Branch `test/perf-acceptance-stack`, worktree `.worktrees/4`. Role: critic, fresh context; did not
write the change or its fixes. Read-only: no cargo, no change of the worktree but this file; scratch
in `/tmp/critic369-3*`.

## Verdict: changes needed (two low findings)

All eight old findings are fixed. One gap remains in the fix of N-3: a failure of git stops the
script only because GNU tar fails on an empty input. The new failure test passes on this machine,
but its doc claims a second run that it never makes.

## Old findings

| # | verdict | evidence |
|---|---|---|
| C-1 | fixed | `PERF_TEST_FROM=origin/test/perf-acceptance .githooks/perf-compare.sh --copy origin/main <tmp>/copy` exits 0. `diff -r` of its `src/` against `git archive origin/test/perf-acceptance` finds no difference. `perf-compare-local.sh` and `perf-tool/` are deleted. The handoff names the committed command. |
| C-2 | fixed | `.agents/handoffs/test-perf-acceptance*` is deleted. Its notes that still matter are in the stack handoff: item 9 (#369) and "Tell the user at the review". |
| C-3 | fixed | "The check." is reflowed. Only the whitespace changed. |
| N-1 | fixed | The handoff names `tea-architecture.md`. |
| N-2 | fixed | "Start" names `test/perf-acceptance-stack` as the top, with no PR yet. Item 9 has `Closes #369`, `## Requirement changes` (BUDGET-1, frame-and-budget.md), the label "verifies BUDGET-1", and the note on the part-I critic. |
| N-3 | fixed, with the gap of R-1 | The sibling folder `<folder>.test-from` is gone: the overlay pipes `git archive` into `tar -x`. On a revision with no perf test, git prints "pathspec 'src/runtime/terminal_perf*_tests.rs' did not match any files", GNU tar fails on the empty stream ("This does not look like a tar archive", exit 2), and `set -e` stops the script. I reproduced this in a scratch repo and with `PERF_TEST_FROM=origin/main`. |
| N-4 | fixed | The comments of `--copy` and `copy()`, the header of the script and the module doc of the tests name `PERF_TEST_FROM`. `boyscout.sh` says that the table of references of `PERF_TEST_FROM` must then be the table of the head. The skill says "the test of the checkout" and names `PERF_TEST_FROM` with the same condition. No stack branch is named as an example in the script or the skill. |
| N-5 | fixed | `a_revision_without_the_perf_test_gets_the_test_of_perf_test_from` checks the data file, `mod perf`, the `pub(super)` edit, and that nothing but `copy` starts with "copy". It fails if the script ignores the variable: the checkout's file differs. |

## New findings

| # | location | severity | problem | suggested fix |
|---|---|---|---|---|
| R-1 | `.githooks/perf-compare.sh:55` (`overlay`) and its comment `:52` | low | Under POSIX `sh`, the status of `git archive … \| tar -x` is the status of tar. When git fails, it writes nothing, and the script stops only because GNU tar rejects an empty stream. bsdtar (libarchive, macOS) reads an empty stream as an empty archive and exits 0. Then `--copy` would exit 0 with `mod perf` declared and no perf files. The full run would fail later at the build ("no numbers"), not with the words of git. On GNU tar, the error text is also tar's, not a statement that the revision has no perf test (the second half of N-3). | After the pipe, check the result yourself: `[ -f "$1/src/runtime/terminal_perf_tests.rs" ] \|\| { echo "perf-compare: $PERF_TEST_FROM has no perf test" >&2; exit 2; }`. Then the exit and the message no longer depend on tar. Let the test assert that message. |
| R-2 | `tests/governance/boyscout/perf_compare.rs`, `a_perf_test_from_without_the_test_fails_and_leaves_nothing` | low (nit) | (a) The doc says that "a new run into a new folder is not blocked by what the failed run left", but the closure `run` is called only once. (b) The check `!copy.test-from.exists()` cannot fail with the new code, which never makes that folder. It only pins the old name. (c) "leaves nothing" is not exact: the partial `copy/` stays, which is fine for a folder that the user named. (d) The non-zero exit and "terminal_perf" in stderr come from git's text plus GNU tar's exit (R-1), not from a check of the script. | Call `run("copy2")` and assert that it fails the same way, with no "File exists". Or drop the closure and the sentence. Replace the `copy.test-from` check with the listing check of the first test: no entry starting with "copy" other than `copy`. With the R-1 fix, assert "has no perf test" and exit 2. |

## Checked, no finding

- `--copy` and the full run set `top` before `copy`. `measure` runs at the top level, so `set -e`
  applies in the full run too.
- `rustfmt --check` passes on a copy of `perf_compare.rs`. No new comment line in the scripts or
  the skill is longer than 100 columns.
- The tests set `PERF_TEST_FROM` only on the child `Command`, use their own folders (cleaned
  first), and have no sleep. Part III is named in the module doc and the test doc.
- The handoff still says that the last commit deletes `fix-graph-parent-reads*`, which also covers
  the critic reports in the folder.
- No AI attribution in the staged diff.

Not verified here: the build, clippy and the test runs (no cargo, as the brief says). I did not
run bsdtar's behavior on an empty stream (no bsdtar on this machine); it is libarchive's
documented "empty" format.
