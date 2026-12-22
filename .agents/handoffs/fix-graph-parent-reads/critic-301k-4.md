# Critic review 4 of issue #301 step 0 (key `tea_edges_through_the_root`)

Reviewed: commit `86f9a0c1` on `refactor/root-edges-key` in `.worktrees/4`, against
`critic-301k-3.md` (M1, L1–L4). Read-only: no build, no test run.

## Verdict

**Changes needed (small).** M1 and L1–L4 are fixed, each with a test. The key stays at 82, and
`fit.rs:271` and `input.rs:185` add no pair (see below). One new medium finding comes from the M1
fix: in a let-chain, a guard after the `let` is both the condition and a part of the branches that
it decides, so a guard decides its own work (P1). That is a false route that the `match` form
does not have.

## Findings of review 3

| # | Fixed | Check |
| - | ----- | ----- |
| M1 | yes | `if`, `if let`, let-chains and `while` (with or without `let`) all go through `Scan::conditional`. That runs `decide` with the parts before the first `let`, the `let` values and the guards as the condition. A plain `if` acts as before: `chain` splits only `&&`, and visiting the parts one by one finds the same as visiting the whole condition. `an_if_let_and_a_while_on_the_value_of_an_update_are_routes` covers `if let`, a chain with the `update` in the `let` value, and a plain `while`. |
| L1 | yes | `entries` starts at `step::update` and follows calls only between the functions of `step` that take the root `Msg`. On the real tree that is `update` → `update_into` → `step` → `on_msg`. `step` reaches `on_msg` after `let held::Told::Back(msg) = app.held.update(..) else`, and `Told` belongs to the root (`held_model.rs`), not to a child, so the code after it stays code of the function and the call is found. The test adds `step::helper(app, &Msg)`, which `update` does not call, and it counts (`a → d`). |
| L2 | yes for a bool guard | Parts after the first `let` that are not a `let` run inside the arm. `the_parts_of_a_let_chain_after_the_let_belong_to_the_arm` covers it. A later `let` value is still code of the function (L5). |
| L3 | yes | Case `direct` (`if (write(app), go).1`) fails without `retain`. The two `let`s are now one `let mut reach`. |
| L4 | yes | Renamed `let_patterns_on_an_out_message_are_arms`. |

The key: `tests/app-graph.md` and `graph-baseline.toml` (82) did not change.
- `fit.rs:271`: `model::fit_document` gives a value. Its only root callees that can reach an
  `update` are `files_apply::docs_msg` and `send_read`, and both return `()`. `note_facts` and
  `window_of` take `&App`. So `reach.updates` is empty, and there is no pair.
- `input.rs:185`: `global_of` takes `&App`. `global_key` → `run_global` give a value, but every
  callee in the arms of `run_global` is a unit statement (N1 rule), and `count::did` is unit too.
  So `reach.updates[global_key]` is empty today, and there is no pair. The report's reason ("the
  branch only does `return`") is wrong under the new code: the guard `global_key` is a part of the
  branches (P1). The result is still right because nothing gives a value of an `update`.

Docs: the module doc, the `conditional` doc, the scan module doc, the baseline comment and §11
match the code, apart from P2. Limits: `tea_root.rs` 295, `tea_root_scan.rs` 291,
`tea_root_known.rs` 142 lines (≤300). `conditional` is about 37 lines, `entries` about 40 and
`through_the_root` about 48 (≤70). The commit message has no attribution.

## New findings

| # | Location | Severity | Problem | Fix |
| - | -------- | -------- | -------- | --- |
| P1 | `tea_root_scan.rs` `conditional` (`decided` and the branches given to `decide`) | medium | The guards go into the condition (`decided` visits them) and into the decided branches (`arm` visits them again). So in `if let Some(_) = x && f(app) {}`, where `f -> bool` does `app.a.update(..)` (a value) and `app.b.put()`, the route is `a → b`. The same `f` in `if f(app) {}` or in the guard of a `match` arm (`Some(_) if f(app) => {}`) is no route. The code that the M1 fix added counts a helper's own sequence of calls as a decision. Nothing changes today (`global_key` at `input.rs:185` gives no `update` value), but rewriting a `match` guard as a let-chain raises the key with no change of the design. No test covers it. | Leave the guards out of the decided branches: give `decide` the branches `branch(&pats, line, then)` and `other`, and keep `arm` (guards + `then`) only for the real visit. Or, as `visit_expr_match` does, leave them out of the condition. Add a test: the let-chain with such a guard has no edge. |
| L5 | `tea_root_scan.rs` `conditional` (`values` visits every `let` value) | low | In `if let a::Out::X = o && let Some(_) = app.b.try_put() {}`, the second `let` runs only when the first pattern matches. Its value still counts as code of the function, not of the `a` arm, so the route `a → b` that the nested form `if let a::Out::X = o { if let Some(_) = app.b.try_put() {} }` gives is missing. That is the rest of L2. The module doc says "the parts of a let-chain after its first `let` belong to the arm", but the code does this only for parts that are not a `let`. | Visit the values of the `let`s after the first one inside `arm` (and keep them in the condition for `decide`), or add the form to the module doc and to §11. |
| P2 | `tea_root_known.rs:60-61` (doc of `STEP`); §11 and the known limits of the module doc | low | The `STEP` doc still says "a function of it that takes the `Msg` of the root enters that update again". That was the rule before L1. §11 and the last line of the module doc say "that `step::update` calls", but the code follows calls through the whole chain ("reaches", as the doc of `entries` says). | Write "… and that `step::update` reaches by its calls" in all three places. |
| I1 | `tea_root.rs` `entries` | info | The call search uses `scan.touch.calls`. A call inside an arm on the root `Msg` or on an out-message goes into a route, not into `touch`, so `entries` misses it. Then the function is not set apart, and the key counts more, not less. That is safe and does not apply today. | None needed, or a sentence in the doc of `entries`. |
