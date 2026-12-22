# Critic review 2 of issue #228 (graph changes comment)

Reviewed: the uncommitted change on `ci/graph-changes` in `.worktrees/4` after the fixes of review 1:
`.githooks/graph-changes.sh`, `.github/workflows/graph-changes.yml`,
`tests/governance/graph_changes.rs`, `tests/governance/main.rs`.

## Verdict

**Changes needed.** The fixes of findings 1 to 7 are right. One new defect fails CI: the new test file
does not have the rustfmt format, so the job `format` fails (N1). The other new findings are low.

## Checks run

- `actionlint .github/workflows/graph-changes.yml`: clean.
- `--base origin/refactor/terminal-facts~3`: 6 recounted edges and 4 keys, the same as review 1.
- `--base e6352f58~1` (the base has no baseline): 239 edges added. Each key now shows as `| key | — | N |`,
  so finding 1 is fixed.
- `--base 03fe8cf0~1`: 239 edges added, and 7 keys with both numbers.
- `--base no-such-rev`: exit 2, `graph-changes: no commit no-such-rev`. Finding 2 is fixed.
- `--base HEAD`: no output, exit 0.
- Scratch repo: an edge line `[label="1", x=y]` at the head exits 1, prints the line, and leaves no
  temporary folder. So `exit` inside `edges` with redirections ends the script, and the EXIT trap runs.
  A missing head baseline exits 2 with a clear message.
- POSIX: there is no dash or mawk on this machine (`/bin/sh` is bash; `/usr/bin/grep` is GNU grep
  3.11, the same as ubuntu-24.04). Under `bash --posix` with `awk` = `gawk --posix`, the output for two
  bases is byte-identical to the normal run. GNU grep 3.11 gives no "stray \" warning for `\[` and
  `\]`. `FILENAME == ARGV[1]`, a newline before `else`, and `sed '/^\[/q; …'` are all POSIX. No
  `local` and no `pipefail` are used. `at_base | keys`: `sed q` can SIGPIPE `git show`, but sh takes the
  status of the last command (`sort`), so it is harmless.
- rustfmt 1.100.1 (`--edition 2024 --config-path /dev/null`, the same as `.githooks/format-check.sh`)
  on the test files: `main.rs` is formatted. `graph_changes.rs` differs in 14 places (N1).

## Old findings

| # | Finding | Status | Note |
| - | ------- | ------ | ---- |
| 1 | `NR == FNR` with an empty first file | fixed | `FILENAME == ARGV[1]` in all three awks. The test `a_base_without_a_baseline_lists_each_key_as_new` fails on the old code. The real base `e6352f58~1` is right now. |
| 2 | A bad base looks like an empty base | fixed | `rev-parse --verify -q "$base^{commit}"` exits 2 and names the base, and `cat-file -e` tells a missing file apart. Test `a_base_that_is_no_commit_fails`. |
| 3 | `paths` filter leaves a stale comment | fixed | The filter is gone, `edited` was added, and the header explains why. See N6 for the cost of `edited`. |
| 4 | The parser is only tested against a hand-made fixture | fixed (partly) | A guard rejects an edge line of another form, and `each_edge_of_the_committed_top_graph_is_read` reads the real file. The guard only sees lines with ` -> ` (N3), and keys have no such guard (N4). |
| 5 | No `pipefail` masks a failed `gh api` | fixed | `shell: bash` gives `-eo pipefail`, but this adds a SIGPIPE risk with `head -n 1` (N2). |
| 6 | A missing head file gives a raw shell error | fixed | There is an explicit check and message (exit 2), and the header states it. No test covers it (N5). |
| 7 | The named exceptions are not listed | fixed (accepted) | The header and the comment text say "the numbers … before its tables". |
| 8 | Version bump | no change needed | ADR 0041 removed the version-per-commit rule. `## Requirement changes` goes into the PR body. |

## New findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| N1 | `tests/governance/graph_changes.rs` (lines 47-50, 84, 96, 129-131, 136-137, 143, 151, 162, 173, 175, 185, 187, 195-196, 202) | medium | The new tracked file differs from the output of rustfmt 1.100.1 (default `fn_call_width` 60). `.githooks/format-check.sh` checks each tracked `.rs` file that is not in `tests/unformatted-files.txt`, so the CI job `format` fails. AGENTS.md "Code": a new file shall be formatted with `format-check.sh --fix`. | Run `.githooks/format-check.sh --fix tests/governance/graph_changes.rs`, then `.githooks/format-check.sh`. |
| N2 | `.github/workflows/graph-changes.yml`, the post step, `gh api --paginate … \| head -n 1` | low | With `pipefail`, when two or more comments carry the marker, `head` exits after the first id. A later write of `gh` (a second line, or the output of the next page) then gets SIGPIPE, and the step fails with 141. This is a race and needs a duplicate comment, so it is rare, but the fix of finding 5 brought it. | Read all of the input: `… \| sed -n 1p` (or `awk 'NR == 1'`). Or split: `ids=$(gh api …)`, then `old=${ids%%$'\n'*}`. |
| N3 | `.githooks/graph-changes.sh`, `edges`, `grep -e ' -> '` | low | The guard only sees edge lines with a space on each side of `->`. A line `"a"->"c" [label="1"]` is silently dropped (checked: the comment then lists only the removal of `a → b`). This contradicts the header ("an edge line of another form … fails"). The committed-graph test only catches a change of every line, because it counts ` -> ` too. | Use `grep -e '->'` in the guard, and `l.contains("->")` in `each_edge_of_the_committed_top_graph_is_read`. |
| N4 | `.githooks/graph-changes.sh`, `keys` | low | Unlike edges, keys have no guard. A key line of another form before the first table (`key=3`, `key = 1_000`, `key = 3 # note`) is silently skipped. The comment then shows the key as removed, or hides its change. Today every key line of `tests/graph-baseline.toml` matches. | Fail on a line before the first table that is not blank, not a comment and not `name = number`, like `edges` does. Add a test that reads the committed baseline and checks that each key shows with `—` against a base without a baseline. |
| N5 | `tests/governance/graph_changes.rs` | low | The new behavior of finding 6 (exit 2, `the checkout has no <file>`) has no test. AGENTS.md "Tests" asks for test-first. | Add `a_checkout_without_the_baseline_fails`: delete the file in the checkout, assert a failure, and check that stderr names `tests/graph-baseline.toml`. |
| N6 | `.github/workflows/graph-changes.yml`, `types: [ …, edited ]` | low | `edited` also fires on each edit of the title or the body. Each edit runs a full-history checkout and re-PATCHes the same text. The result is right, so this only wastes runner time. The header says "`edited` covers a new base". | Optional: add `if: github.event.action != 'edited' \|\| github.event.changes.base` to the job, combined with the fork condition. Or reword the header. |

## No change needed

- Tests: each test has its own repo under `test_folder::own` + `tag`, and the first call removes what an
  earlier run left. They have no shared state, no sleep and no dependence on time, so they are safe in
  parallel. They follow the pattern of `baseline_check.rs`. There is no requirement ID for this CI
  tool: the module doc names issue #228 and ADR 0040, as in review 1. On CI, `sh` is dash, so the
  tests run the script under dash there.
- Workflow security is the same as in review 1: forks are skipped, the script runs without
  `GH_TOKEN`, the inputs go through `env`, and the permissions are minimal.
- The flow for a deleted old comment is right. With no old comment and an empty `OUT`, nothing is
  posted. With a non-empty `OUT`, a new comment is posted. A comment deleted between the list and the
  PATCH fails with a 404 and a red step, and the next push recovers.
