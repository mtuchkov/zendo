# Critic review 3 of issue #228 (graph changes comment)

Reviewed: the uncommitted change on `ci/graph-changes` in `.worktrees/4` after the fixes of review 2:
`.githooks/graph-changes.sh`, `.github/workflows/graph-changes.yml`,
`tests/governance/graph_changes.rs`, `tests/governance/main.rs`.

## Verdict

**Changes needed.** Each fix of N1 to N6 is right in itself. The fix of N6 adds a defect (F1): the
workflow-level `concurrency` with `cancel-in-progress` lets a run that its job `if:` skips (an edit of
the title or the body) cancel the running job of a push, so the comment stays old or never comes. F2
and F3 are low.

## Checks run

- `actionlint .github/workflows/graph-changes.yml`: clean.
- `rustfmt +1.100.1 --edition 2024 --config-path /dev/null --check` on both test files: clean.
- `--base origin/refactor/terminal-facts~3`: exit 0. 6 edges counted again and 4 keys, the same as
  reviews 1 and 2.
- `--base e6352f58~1` (the base has no baseline): exit 0. 239 edges added, and each of the 12 keys
  shows as `| key | — | N |`.
- `--base 03fe8cf0~1`: exit 0. 239 edges added, and 7 keys with both numbers.
- `--base HEAD`: no output, exit 0. `--base no-such`: exit 2, `graph-changes: no commit no-such`.
- POSIX: this machine has no dash, mawk or busybox (`/bin/sh` is bash, `awk` is gawk 5.3). For three
  bases, the output under `sh`, `ksh` and `bash --posix` is byte-identical, and so is the output with
  `awk` = `gawk --posix`. The awk programs use only POSIX features: `FILENAME == ARGV[1]`, `in`, and a
  newline before `else` after a terminated statement. `new` and `old` are no reserved words. There is
  no `local`, no `pipefail`, and no pipe into a command that ends early: `at_base` now writes to a
  file. On CI, `sh` is dash, so the tests run the script under dash there.
- `set -eu` paths: `exit 1` in `edges` and `keys`, which run with redirections in the current shell,
  ends the script, and the EXIT trap removes the folder. `git show` in `at_base` fails the script
  under `-e`. `other=$(… || true)` cannot fail.
- The guard of key lines: `sed '/^\[/,$d'` keeps the lines before the first line that starts with
  `[`, also `[[x]]`. A table header with leading space, an inline table, a dotted key, a quoted key,
  a trailing comment and a tab all fail the guard, so the guard fails closed. The 12 key lines of
  `tests/graph-baseline.toml` match.
- The comment flow: `ids=$(gh api --paginate …)` fails the step under `bash -eo pipefail` when `gh`
  fails, and `printf '%s\n' "$ids" | sed -n 1p` reads all its input, so there is no SIGPIPE.
  `pull-requests: write` covers the PATCH of an issue comment on a pull request and `gh pr comment`.
- Tests: each of the 15 tests has its own repository under `test_folder::own` with its own name, and
  removes what an earlier run left. They share no state, do not sleep and do not depend on time.
  Functions are under 70 lines. The test file has 340 lines, which a test file may have.
- Note for the commit: the two new files are intent-to-add (`git add -N`): the index holds the empty
  blob for `.githooks/graph-changes.sh`. `git add` them before the commit.

## Findings of review 2

| # | Finding | Status | Note |
| - | ------- | ------ | ---- |
| N1 | The test file is not formatted | fixed | rustfmt 1.100.1 reports no difference. |
| N2 | SIGPIPE of `head -n 1` under `pipefail` | fixed | The ids go into a variable first, and `sed -n 1p` reads all of `printf`. |
| N3 | The guard only sees ` -> ` with spaces | fixed | `grep -e '->'`. The test `an_edge_line_without_spaces_fails` covers it, and `each_edge_of_the_committed_top_graph_is_read` counts `->`. |
| N4 | Keys have no guard | fixed | `keys` fails on a line that is no key, no comment and not blank. Tests `a_key_line_of_another_form_fails` and `each_key_of_the_committed_baseline_is_read`. An empty number still passes (F2). |
| N5 | No test for a missing head file | fixed | `a_checkout_without_the_top_graph_fails`. It removes the top graph, not the baseline, but both files go through the same loop. |
| N6 | `edited` runs on every edit of the title or the body | fixed, with a new defect | The job `if:` with `github.event.changes.base != null` skips such an edit; a missing property is `null`, and an object differs from `null`. The skipped run still cancels a running push run (F1). |

## New findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| F1 | `.github/workflows/graph-changes.yml`, top-level `concurrency` with the job `if:` | medium | Workflow-level concurrency applies when the run is created, before the job `if:` is evaluated. A push starts run A. An edit of the title or the body a few seconds later starts run B in the same group, and `cancel-in-progress: true` cancels A. Then B skips its job. The comment of that push is never written or updated, and A shows as cancelled, until the next push. Agents of this project often edit the body of a pull request right after a push (`## Requirement changes`). Before the fix of N6, B ran the full job, so this did not happen. | Move `concurrency` into `jobs.comment`. A job that its `if:` skips does not join the group, so it does not cancel the job of a push. Pushes still cancel each other. To check it, edit the title of the pull request while a push run is in progress. |
| F2 | `.githooks/graph-changes.sh`, the guards and the `sed` of `edges` and `keys` (`[0-9]*`, `[A-Za-z0-9_]*`) | low | `*` also matches an empty string. The guard accepts `"a" -> "b" [label=""];`, `k = ` and ` = 5`, and the comment then shows `2 → ` or a row with an empty key or an empty number, with exit 0 (checked in a scratch repository). The header promises that a line of another form fails. | Use `[0-9][0-9]*` for the count and the number, and `[A-Za-z_][A-Za-z0-9_]*` for the key, in both guards and in both `sed`. Add the empty-number case to `a_key_line_of_another_form_fails` or to a new test. |
| F3 | `tests/governance/graph_changes.rs`, `each_key_of_the_committed_baseline_is_read` | low | The test counts each line before the first table that contains ` = `, comments included. A later comment in `tests/graph-baseline.toml` with ` = ` in it, such as `` `x = 1` ``, makes the test fail with "each key should show as new", although the script is right. Today the count is 12 for both. | Count only lines that do not start with `#`: `.filter(\|l\| !l.starts_with('#') && l.contains(" = "))`. |
