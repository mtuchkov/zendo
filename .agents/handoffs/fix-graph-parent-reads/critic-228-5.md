# Critic review 5 of issue #228 (graph changes comment), wrap-up

Reviewed: the staged change on `ci/graph-changes` in `.worktrees/4`, only the fixes of the notes
G1 and G2 of review 4. The files have no unstaged change.

## Verdict

**Accept.** G1 and G2 are fixed and break nothing. No new finding.

## Notes of review 4

| # | Status | Note |
| - | ------ | ---- |
| G1 | fixed | `an_empty_count_or_name_fails` now asserts that stderr contains `of another form`, the text of both guards (`edges` and `keys`). Each of its four replacements (`[label="2"]`, `"agent" -> "mcp"`, `= 10`, `graph_cross_edges = 10`) occurs in `TOP` or `BASELINE`, so each case changes the file and fails at the guard, not for another reason. |
| G2 | fixed | The guard and the `sed` of `edges` both use `"[^"][^"]*"` for each node name, so the two stay the same pattern. The test has the case `empty-node` (`"" -> "mcp"`). |

## Checks run

- Scratch repository: `"" -> "b"`, `"a" -> ""` and `[label=""]` each exit 1 with the line on
  stderr; `"x" -> "y" [label="3"]` and a name with a space or a slash (`"a b" -> "c/d"`) still read
  and show.
- `--base HEAD`: no output, exit 0. `--base origin/refactor/terminal-facts~3`: exit 0, 22 lines.
  `--base $(git merge-base origin/main HEAD)`: exit 0, 263 lines.
- The script against each of the 183 commits of `git log --all` that touch
  `tests/app-graph-top.dot` or `tests/graph-baseline.toml`: each exits 0, so the stricter node
  pattern rejects no historical form of the file.
- Not run here: cargo (a build ran in the worktree at the time of the review).
