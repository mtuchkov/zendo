# Critic review 6 of issue #301 step 0 (key `tea_edges_through_the_root`)

Reviewed: commit `52600303` on `refactor/root-edges-key` in `.worktrees/4`, against
`critic-301k-5.md` (Q1, Q2). Wrap-up review, read-only: no build, no test run.

## Verdict

**Accept.** Q1 and Q2 are fixed. The P1 case is kept, the key stays 82, and the docs match the
code.

## Findings of review 5

| # | Fixed | Check |
| - | ----- | ----- |
| Q1 | yes | `conditional` now calls `decide` once for each part `i`. The condition is `value_of(parts[i])`, and the branches are `rest(i + 1)` plus `other`. So a part is decided by each part before it and never by itself. `rest` slices correctly in every case. Where `start <= split`, the parts from `start` up to `split` are code around the branch, and `parts[split..]` plus `then` are the branch of `pats`. Where `start > split`, the outer slice is empty. Where there is no `let`, `split = len` and the inner slice is empty. No slice can panic, because `i + 1 <= len`. The code of the function itself (`rest(0)` plus `other`) is the same as on `0ad71aac`. The new cases `put_ok(app)` and `let Some(_) = put_some(app)` come after `let Some(_) = app.a.update(..).pop()`. On `0ad71aac` they gave no route, because `put_ok`/`put_some` were only arm code of a pattern that names no out-message. Now `decide` for part 0 visits them, so the test checks the fix. The expected line `app.rs:7` is right: `APP` has 3 lines and the `if` is on line 4 of the route. The commit message corrects the wrong wording ("as a match guard") of `0ad71aac`. |
| P1 kept | yes | The first assertion is unchanged: `if let Some(_) = x && both(app) {}` gives no route. The value of part 1 (`both`) decides only `rest(2)` (the empty `then`), not itself. If a part decided itself, `a → b` would show up and the assertion would fail, so the test still checks P1. |
| Q2 | yes | The comment of `tests/graph-baseline.toml` (lines 125–138) is wrapped again. Each line is under 100 characters. |

Docs: the module doc of `tea_root.rs`, the doc of `conditional`, the doc of `rest`, the comment
of the test and the baseline comment all say the same rule: "a part of a condition is decided by
the parts before it, never by itself, as a nested `if` and a `match` guard are". `visit_expr_match`
decides the arms together with their guards, so the comparison holds. The known limits and SKILL
§11 needed no change.

Key: `tests/app-graph.md` and the number 82 did not change. The new rule also decides the later
parts of a plain `&&` chain that has no `let`, which no earlier version did. I read the `if` and
`while` conditions with `&&` in `src/core/app`. In none of them does an earlier part give the value
of an `update` of a child. For example, `work_recap.rs:116` has the two `agent_step` calls inside
one `||` part, and `input.rs:185` has `local.is_none()` and `global_of` before `global_key`. So
the claim "no route changes" is plausible. I did not run the test: the implementer's run is the
evidence for it.

Limits: `tea_root.rs` 298, `tea_root_scan.rs` 277, `tea_root_known.rs` 167 lines (≤300).
`conditional` is about 21 lines and `rest` about 18 (≤70). The commit message has no
attribution.

## New findings (recorded for later, not fixed now)

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| R1 | branch `refactor/root-edges-key` (`17029008..52600303`) | low | None of the six key commits changes the version in `Cargo.toml`, but AGENTS.md "Commits" asks each commit to raise it. This may be deliberate if the branch is squashed or bumped before the PR. | Bump the version before the PR, or squash the commits into one commit that has the bump. |
