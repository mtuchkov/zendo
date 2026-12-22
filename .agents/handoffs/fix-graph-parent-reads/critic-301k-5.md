# Critic review 5 of issue #301 step 0 (key `tea_edges_through_the_root`)

Reviewed: commit `0ad71aac` on `refactor/root-edges-key` in `.worktrees/4`, against
`critic-301k-4.md` (P1, L5, P2, I1). Read-only: no build, no test run.

## Verdict

**Changes needed (small).** P1, L5, P2 and I1 are fixed, and the tests for P1 and L5 check the
change. The key stays at 82, and `tests/app-graph.md` did not change. But the P1 fix goes too far
and hides a route (Q1): a part after the first `let` is no longer decided by the value of an
`update` in the parts before it. So moving the work of a nested `if` into a let-chain lowers the
key with no change of the design. That is the one kind of loss the key must not allow.

## Findings of review 4

| # | Fixed | Check |
| - | ----- | ----- |
| P1 | yes | `decide` now gets the branches `branch(&pats, line, then)` and `other`. Guards and later `let` values no longer go into the decided touch, so a guard cannot decide its own work. Test `a_guard_of_a_let_chain_does_not_decide_its_own_work` is meaningful: `a::update` gives `Vec<Out>` (valued), and on `86f9a0c1` the guard `both` was in the arm, so `a → b` was found there. But see Q1. |
| L5 | yes | `before` now ends with the first `let`, and `values(s, after)` runs inside `branch`, so a second `let` value is arm code. Case `second` gives `a → b`. It would fail on `86f9a0c1`, where all `let` values were code of the function. |
| P2 | yes | The doc of `STEP`, the known limits of the module doc and SKILL §11 all say "reaches by its calls". |
| I1 | yes | The doc of `entries` states it. |

Not lost: `86f9a0c1..0ad71aac` does not touch `tests/app-graph.md`, and the baseline stays 82. The
real let-chains of `src/core/app` are `fit.rs:271`, `input.rs:185` and `wake.rs:89`. In none of
them does a part before a later part give the value of an `update`. So Q1 drops no route of
today's code. Limits: `tea_root.rs` 298, `tea_root_scan.rs` 290, `tea_root_known.rs` 143 lines
(≤300). `conditional` is about 32 lines (≤70). The commit message has no attribution.

## New findings

| # | Location | Severity | Problem | Fix |
| - | -------- | -------- | -------- | --- |
| Q1 | `tea_root_scan.rs` `conditional` (the `decide` call) | medium | The decided branches are only `then` and `other`, so no part after the first `let` is ever decided. In `if let Some(_) = app.a.update(m).pop() && put_ok(app) {}` (`put_ok` changes `b`), the real visit puts `put_ok` in the arm of `Some(_)`. That pattern names no out-message, so `put_ok` counts as code of the function, and the decided touch is empty: no `a → b`. On `86f9a0c1` this form gave `a → b`. The same work in the nested form `if let Some(_) = app.a.update(m).pop() { if put_ok(app) {} }`, or as a `match` guard (`match app.a.update(m).pop() { Some(_) if put_ok(app) => {} _ => {} }`), gives `a → b`: `visit_expr_match` decides the arms with their guards. The same holds for a later `let` value (`… && let Some(_) = put_some(app)`), which `86f9a0c1` also missed. A group PR could lower the key this way by only rewriting the code. The commit title ("as a match guard") and the module doc ("not to the branches that it decides, as a guard does") are wrong on this point: a `match` guard is in the branches that the scrutinee decides. | Decide each part by the parts before it, never by itself. For example, for each index `i`, `decide` with the condition `value_of(parts[i])`, and with the branches `branch(&pats, line, values(parts[i+1..]) + then)` and `other`. Or, in two steps: `before` decides `after` + `then` + `other`, and `after` decides `then` + `other`. Add a test where the first `let` value calls the `update` of `a` and a guard (and a second `let` value) changes `b`: the result is `a → b`. Keep the P1 test. Fix the module doc, the baseline comment and the commit wording. |
| Q2 | `tests/graph-baseline.toml:134` | low | The line changed by this commit is 152 characters long. The lines around it wrap at about 97. | Wrap the comment again. |

## The branch as a governance check (`test/perf-acceptance-stack..HEAD`)

The key is close to fit to guide the group PRs of #301. The 82 items are listed with their place in
`tests/app-graph.md`. Each rule that cuts the count (N1–N3, arms on the root `Msg`, `step`
entries) has a test that fails when the rule goes. The known limits are written in the module doc
and in SKILL §11, so a reviewer of a group PR can check a lower count against them. After round 5,
Q1 is the one form outside those limits where rewriting code lowers the key with no change of the
design. Once Q1 is fixed, a group PR can lower the key only by removing real routes or by moving
a route into a listed limit, and its reviewer has to reject the second. With that caveat, I accept
the key as the guide for #301.
