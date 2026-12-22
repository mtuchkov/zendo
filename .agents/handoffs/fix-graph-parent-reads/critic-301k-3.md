# Critic review 3 of issue #301 step 0 (key `tea_edges_through_the_root`)

Reviewed: commit `32d8d11a` on `refactor/root-edges-key` in `.worktrees/4`, against
`critic-301k-2.md` (N1–N5). Read-only: no build, no test run.

## Verdict

**Changes needed (small).** N1–N5 are fixed, and each fix has a test that fails without it. The 7
removed items are false, and no real item went: the diff of `app-graph.md` removes exactly
`docs → pointer` and the 6 agent pairs and adds nothing. The N2 rule is narrow today, but it rests
on a convention that §11 has to guard (L1). One new medium finding: an `if let` and a `while let`
never decide by the value of an `update`, so the code does not do what the module doc says, and
the let-chain change removed the value route that a chain had before (M1).

## Findings of review 2

| # | Fixed | Check |
| - | ----- | ----- |
| N1 | yes | `scan` records the functions with a return type (`valued`). `reach` for `updates` follows only callees in it, and `retain` drops the unit functions. `the_value_of_an_update_that_decides_a_message_is_an_edge` (`dropped`: `-> bool` → unit `write` → valued `a.update`) expects no edge and fails without `follow`. `docs → pointer` is false: `click_task` and `click_task_in_write` decide by queries of `docs` and the hit, and `write_doc` and `docs_msg` return `()`. |
| N2 | yes | `entries` holds the functions of `core::app::step` that take the root `Msg` (today `update`, `update_into`, `step`, `on_msg`), and `Known::function` follows no call into them. The only caller outside `step.rs` is `held::play_held`, which replays held input: those messages reach their owner by their content, not because of `AgentOut::Dropped`. The arguments of such a call are still visited, so a message of B built at the call still counts. Tested both ways (`step` set apart, `other` followed). |
| N3 | yes | `chain` splits `&&`. `if let` in a chain and `while let` are arms. Both cases are tested and fail without the fix. See M1 and L2 for side effects. |
| N4 | yes | §11 names the unit `update` with a query read right after it. |
| N5 | yes | `outs` uses `filter` and `for_each`, as `scan` does. `functions` moved to `tea_root_known.rs`. |

Limits: `tea_root.rs` 288, `tea_root_scan.rs` 273, `tea_root_known.rs` 126 lines; each function is
under 70 lines (`through_the_root` is about 48). The `Cargo.toml` version is unchanged, as
VERSION.md (ADR 0041) requires. The commit message has no attribution.

## New findings

| # | Location | Severity | Problem | Fix |
| - | -------- | -------- | ------- | --- |
| M1 | `tea_root_scan.rs` `lets`, `visit_expr_if`, `visit_expr_while` | medium | `decide` runs only for a `match` and for an `if` with no `let`. `if let Some(_) = app.a.update(m) { app.b.put() }`, or a pattern that names no out-message, is no route, but the same `match` is. The module doc says "an `if` … whose condition calls an `update` of A that gives a value", and an `if let` is such an `if`. Before this commit a let-chain was an `Expr::Binary` and went through `decide`, so N3 also removed that value route (`fit.rs:271` `model::fit_document`, `input.rs:185` `global_of`/`global_key`). No pair changed today, but rewriting a `match` as an `if let` lowers the key, and §11 does not list that form. A plain `while cond` on the value of an `update` is not decided either. | In `lets`, run `decide` with the `let` values and the other parts as the condition and the body as the branch, as `visit_expr_match` does. Do the same for a `while` with no `let`. Add fixture tests (`if let Some(_) = app.a.update(..)`, a let-chain, `while app.a.update(..)`), then count again. The pairs from `fork_waits` keep their source; `fit.rs:271` may add pairs, which are real under the definition. |
| L1 | `tea_root.rs` `entries` | low | Every function of `core::app::step` that takes the root `Msg`, also a parameter it never uses (`_: &Msg`), hides all that it does from each caller. Today that is 4 functions, and §11 names the form. But only a critic stops a helper that moves into `step` with such a parameter. | Narrow it to the seam: `step::update` and the functions of `step` that take the `Msg` and that `update` reaches by its calls (`update_into` → `step` → `on_msg`). A helper moved into `step` that `update` does not call then still counts. Or pin the set with an assertion on the real tree, so that a new entry shows in the diff. |
| L2 | `tea_root_scan.rs` `lets` | low | The parts of a let-chain after a `let` run only when the pattern matches, but they count as code of the function, not of the arm. `if let a::Out::X = o && app.b.try_put() {}` is no route, while a guard on the same `match` arm (`Out::X if app.b.try_put()`) is. | Scan the parts after the first `let` inside the branch, or list the form in the module doc and in §11. |
| L3 | `tea_root.rs` `through_the_root` | low | No test covers `reach.updates.retain(..)`: every test passes without it. The two steps `let reach = Reach {..}; let mut reach = reach;` can be one. | Add a fixture where a unit helper is called in a condition, or remove the `retain` if `follow` covers all cases. Write `let mut reach = Reach {..}`. |
| L4 | `tea_root_tests.rs` `an_if_let_and_a_let_else_on_an_out_message_are_arms` | info | The test now also checks let-chains and `while let`, and its name says less than it checks. | Rename it, for example `let_patterns_on_an_out_message_are_arms`. |
