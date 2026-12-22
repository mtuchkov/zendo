# Critic review 4 of issue #228 (graph changes comment)

Reviewed: the staged change on `ci/graph-changes` in `.worktrees/4` after the fixes of review 3:
`.githooks/graph-changes.sh`, `.github/workflows/graph-changes.yml`,
`tests/governance/graph_changes.rs`, `tests/governance/main.rs`. The worktree has no unstaged
change in these files; the index holds the full blobs (no intent-to-add entry any more).

## Verdict

**Accept.** The three fixes of review 3 are right. No new finding of medium or high severity. Two
low notes follow; neither blocks the commit.

## Checks run

- `actionlint .github/workflows/graph-changes.yml`: clean.
- `rustfmt +1.100.1 --edition 2024 --check` on `tests/governance/graph_changes.rs` and
  `tests/governance/main.rs`: clean.
- `--base $(git merge-base origin/main HEAD)` (the base has neither file): exit 0, 239 edges added,
  12 keys as `| key | — | N |`. `--base HEAD`: no output, exit 0.
- The script against every commit of `git log --all` that touches `tests/graph-baseline.toml` or
  `tests/app-graph-top.dot`: each run exits 0, so no historical form of either file trips a guard.
- Scratch repository: duplicate keys or edges, an empty node name, and leading zeros behave as
  expected or as noted below. No dash or mawk on this machine (as in review 3); the awk and sh
  constructs are unchanged since review 3 checked them for POSIX.
- Workflow: `pull_request` (not `pull_request_target`), forks skipped by the job `if:`, checkout of
  the head SHA with `persist-credentials: false`, `contents: read` and `pull-requests: write` only,
  untrusted values passed through `env:`, not interpolated into `run:`. Same-repository authors
  already have write access, so a script of the pull request that writes `$GITHUB_ENV` gains nothing.
- Tests: each test has its own repository under `test_folder::own` with a unique name and clears
  what an earlier run left, the same pattern as `baseline_check.rs`. No sleep, no shared state, no
  dependence on time. Functions under 70 lines; the test file has 369 lines, which a test file may
  have. The pre-commit hook runs only `tests/project_structure.rs`, so the tests never inherit
  `GIT_INDEX_FILE` from a hook.

## Findings of review 3

| # | Finding | Status | Note |
| - | ------- | ------ | ---- |
| F1 | Workflow-level `concurrency` lets a skipped `edited` run cancel a push run | fixed | `concurrency` is now on `jobs.comment`. A job that its `if:` skips enters no group, so an edit of the title or body no longer cancels the job of a push; pushes still cancel each other. The comment in the workflow states the reason. |
| F2 | Empty count, number or key name passes the guards | fixed | The guards and the `sed` of both functions use `[0-9][0-9]*` and `[A-Za-z_][A-Za-z0-9_]*`. `an_empty_count_or_name_fails` covers `[label=""]`, `k = ` and ` = 10`. |
| F3 | `each_key_of_the_committed_baseline_is_read` counts comment lines with ` = ` | fixed | The filter is now `!l.starts_with('#') && l.contains(" = ")`. |

## New findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| G1 | `tests/governance/graph_changes.rs`, `an_empty_count_or_name_fails` | low | The test checks only that the script fails, not why. A failure for another reason (for example a missing file or a bad base after a later edit of `repo`) would also pass it. The other failure tests check stderr. | Also assert that stderr contains `of another form`. |
| G2 | `.githooks/graph-changes.sh`, `edges` (`"[^"]*"`) | low | An empty node name, `"" -> "b" [label="2"];`, passes the guard and shows as `` `` → `b` (2) ``. `report_top::dot_top` writes module names, so it cannot occur today. | Optional: `"[^"][^"]*"` for both node names in the guard and the `sed`. |

Note, not a finding: the issue asks that "the test binary gets a way to print the edges as text";
the change reads the committed `tests/app-graph-top.dot`, which `cargo test` keeps equal to the
code. Review 1 accepted this; the pull request description should say so.
