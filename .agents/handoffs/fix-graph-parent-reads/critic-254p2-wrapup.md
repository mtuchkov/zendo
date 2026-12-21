# Wrap-up critic review of #254 part 2: the fixes of round 5 (commit e035bf39)

Reviewed: `git show e035bf39` on `fix/graph-pattern-reads`, checked against the round-5 report
`critic-254p2-5.md`. The files are `origins.rs` (`changed_by`, `Changes`, `compound`,
`Values::back`, `assign`, `mutate`, `before_runs`), `reads.rs` (the hooks), `scopes.rs` (`nested`,
moved) and the tests in `returns_tests.rs`. The log of the full check of this tree,
`/tmp/s4-check-254p2f.log`, shows 4932 tests run and passed, the doc tests and the format check
pass, and the baseline check fails only on the three known keys. One probe ran in an archive copy
of e035bf39. The copy and its build folder are removed.

No key item changes, as the commit says. The commit changes no file of the graph output
(`tests/app-graph.md`, `tests/app-graph-top.dot`) and no baseline, and the full check, which
compares the graph with these files, passes.

## Verdict: REJECT

N1 to N5 are fixed. The fix of N6 brings two regressions: a hidden read that the tree before the
commit counted. A tuple swap `(s, t) = (t, s)` gives `t` its own old origin (W1). A labeled block
that leaves early with `break 'a` and then gives a name back its first value keeps that value
(W2). The probe confirmed both. Each is low, with 0 items today, and has a fix of a few lines.

## Round-5 findings

| # | Finding valid | Fix right | Notes |
|---|---|---|---|
| N1 | yes | yes | `*place = …` now goes to `mutate`, and `changed_by` names only the name under `*` (`m`). `let m = &mut n` changes `n` through `visit_expr_reference`, and `s` keeps its origin. The probe of round 5 is a free case in `the_view_or_the_query_of_a_child_and_its_plain_value_stay_free`. The alias case still counts, because `&mut s` forgets `s` where the reference is taken. |
| N2 | yes | yes | `changed_by` walks `Array`, `Call` (its arguments, not the path) and `Struct` (each field value). The three forms of round 5 are in `a_read_on_a_name_that_an_assignment_changed_counts`, and `[q] = […]` is in the `own` test. |
| N3 | yes | yes, wider than needed | `before_runs` forgets each name that a `loop`, a `while` (its condition too), the body of a `for` and the body of a closure may change, before the body. The tests cover `for` and a closure, for `given` and for `own`. `loop` and `while` have no test, but they use the same code path. `Changes` does not skip the names that the body binds, so the outer name forgets its origin when a body shadows it (see Notes). |
| N4 | yes | yes | `Field` and `Index` on the left reach the base name through `changed_by`. The `d.inner = self.b.take_inner()` case is tested. |
| N5 | yes | yes | Any `&mut` of a name or of a part of a name forgets the name, so `mem::replace` and `mem::swap` count. The `mem::replace` case is tested for `given` and for `own`. The module doc of `origins.rs` and §11 of the skill state the rule. |
| N6 | yes | **not right** | The tests pass for the two forms of round 5, but the fix brings W1 and W2. |

## Regressions that a fix brought

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| W1 | `origins.rs` `assign`, arm `(Tuple, Tuple)` | low (regression of N6) | "A drop from a hidden read is not allowed" | The pairs are assigned one after the other, so a later right side reads the name that an earlier pair has just changed. With `let mut s = self.b.take(); let mut t = self.b.view(); (s, t) = (t, s); t.lit`, `s` gets the origin `view`, and then `t` gets the new origin of `s`, also `view`. `t` holds the value of `take`, yet `t.lit` reads nothing: `App → core::b::Shown` is hidden (probe confirmed). Before the commit, the tuple forgot both names and the read counted. The swap `(a, b) = (b, a)` is a common Rust idiom. | Compute `kept_by` for every pair from the state before the assignment, as `memo` does for `let`. Then `change` every name on the left, then `keep` them all. Add the swap to `a_read_on_a_name_that_an_assignment_changed_counts`. |
| W2 | `origins.rs` `Values::back` (the `same` filter) | low (regression of N6, rare form) | "A drop from a hidden read is not allowed" | `same` assumes that each run of the scope reaches its end. A labeled block can leave early: `let mut s = self.b.view(); 'a: { s = self.b.take(); if true { break 'a; } s = self.b.view(); } s.lit` keeps the origin `view`, and the read is hidden (probe confirmed). Before the commit, the block forgot `s`. Loops and closures are safe, because `before_runs` forgets their names first. `return` and `?` leave the function, so no read follows them. | Treat a labeled block like a loop: `visit_expr_block` with a label calls `before_runs` on the block. Or apply `same` only to a scope without a `break` that leaves it. Add the probe to the tests. |

## Notes, not findings

- `Changes` collects every name that a body assigns, also a name that the body binds again
  (`for _ in 0..2 { let mut s = self.b.take(); s = self.b.take(); } s.lit` with an outer
  `s = self.b.view()`). In that case the outer `s` forgets its origin, and the read counts. That
  is a false read, new in this commit, and it errs on the safe side. I found it by reading only,
  with no probe. The fix that round 5 suggested skipped the names that the body binds.
- A `&mut` of a part through a method call (`&mut s.iter()`) forgets `s`, and so does a `&mut` of
  `self.b` for `self`. Both err on the safe side. `back_to_param` reads a parameter from `params`,
  not from `own`, so forgetting a parameter name does not change its parameter chain.
- `nested` moved from `reads.rs` to `scopes.rs` with no change of code.
