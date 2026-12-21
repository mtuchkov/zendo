# Critic review of #254 part 2, round 5: the fixes of round 4 (commit 98c544cb)

Reviewed: `git show 98c544cb` on `fix/graph-pattern-reads`, checked against the round-4 report
`critic-254p2-4.md` on 2a2c5c60, in the context of the part `7bb04edf..98c544cb`. The files are
`origins.rs` (`Values::fresh`, `changed`, `change`, `inner`, `back`, `assign`), `scopes.rs`
(`scoped`), `reads.rs` (`nested`, `visit_item_fn`, `visit_item_impl`, `visit_item_trait`),
`edges.rs` (`params_of`) and the tests in `returns_tests.rs`. I read the full-check log
`/tmp/s4-check-254p2e.log`: clippy, 4932 tests (all pass), doc tests and format pass; the
baseline-check failure on the three raised keys is known and is no finding. `.githooks/commit-msg`
accepts the message, and it names no AI tool and has no `Co-Authored-By` line. Probes ran in an
archive copy of 98c544cb. The copy and its build folder are removed.

No key item changes, as the commit says. With `ZENDO_UPDATE_GRAPH=1` on the copy,
`tests/app-graph.md` and `tests/app-graph-top.dot` are rewritten byte for byte as committed, and
`tests/graph-baseline.toml` does not change.

## Verdict: REJECT

R1, R2 and R4 are fixed. R3 is fixed only for a tuple and for `*`: a destructuring assignment of
an array, a tuple struct or a struct still keeps the old origin (N2). The `*` rule forgets every
name of the function on any `*place = …`, so a read on a view value after an unrelated `*m = 1`
now counts: a false read that this commit brings (N1). Both have cheap fixes. The other findings
are older gaps of the same family (a loop-carried assignment, a field assignment, a change through
a call); all findings are low, with 0 items today.

## Round-4 findings

1. **R1: fixed.** `scoped` now starts the inner scope with `Values::inner` (empty `fresh` and
   `changed`) and ends with `back`, which calls `change` on the restored outer values for each
   name that the inner scope assigned and did not bind. `change` records the name again when the
   outer scope did not bind it either, so the change reaches the scope that binds the name. A name
   that the inner scope binds (shadowing) is in `fresh` and stays out of `changed`; a name that the
   inner scope assigns first and binds later is still changed, which is right. Closure parameters,
   `for` patterns, arm patterns and `if let` patterns go through `Values::bind` (`Patterns::bind`
   pushes each `Pat::Ident`, also untyped), so they are `fresh`. The tests cover `if`, a block,
   `loop`, `match`, a closure for `own`, `if` and a closure for `given`, and the shadowing name.
2. **R2: fixed.** `nested` types the parameters with `params_of` (now shared with
   `Builder::params`) and fills `foreign` with the same `foreign` function and module as the
   builder. The round-4 probe `fn inner(r: &Reader) -> usize { r.page().n }` inside `f` gives
   `Page.n`. A nested fn does not hide a later read of the outer function either.
3. **R3: partly fixed.** `(s, _) = (self.b.take(), 1)` and `*p = self.b.take()` now count
   `App → Shown`, and the alias case is covered because `*` forgets every name. Open: an array, a
   tuple-struct or a struct pattern on the left (N2), and the `*` rule is too wide (N1).
4. **R4: fixed.** `visit_item_impl` and `visit_item_trait` run each method with a body through
   `nested`, with `Self` of an `impl` resolved where the graph knows the type. Probes: a method of
   a nested `impl` or a default method of a nested trait with a parameter `r: &Reader` reads
   `Page.n`; `impl Page { fn h(&self) -> usize { self.scroll().top } }` nested in a fn reads
   `Scroll.top`; the outer parameter `seen` no longer hides `seen(1).top` (in the tests). `Reads`
   visits only function bodies, so the overrides do not touch top-level items.

## New findings

Probes use `family("core::app", …)` with `impl App { pub fn g(&mut self) -> bool { let mut s =
self.b.view(); <code> s.lit } }`, and `reads_of` for the `own` cases. The base (no code) reads
nothing.

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| N1 | `origins.rs` `assign`, arm `Expr::Unary(Deref)` | low (new in this commit) | "A rise from a false read is not allowed" | Any `*place = …` forgets every name in `given` and `own`, in this scope and (through `changed`) in the outer scopes. `let mut n = 0; let m = &mut n; *m = 1;` before `s.lit` counts `App → core::b::Shown` although `s` still holds the value of the view. `*x = …` on a `&mut` parameter or field is a common form in update code. 0 items today. | Forget only the names that can be changed through `*`: the bare name under the `*` and each name whose `&mut` the function took (`Expr::Reference` with `mutability` of a bare path, recorded when visited, also into a `let`), not every name. Add the probe above as a free case beside the `*p` case. |
| N2 | `origins.rs` `assign` (only `Path`, `Tuple`, `Paren`, `Unary` handled) | low (rest of R3) | "A drop from a hidden read is not allowed" | A destructuring assignment of another shape keeps the old origin: `[s] = [self.b.take()];`, `Wrap(s) = Wrap(self.b.take());` and `Wrap2 { s: s, .. } = Wrap2 { s: self.b.take() };` each hide `App → Shown` (only `App → B (reads)` of the `take` call stays). 0 items today. | Handle `Expr::Array` and `Expr::Call` like `Tuple` (each element with `None`), and `Expr::Struct` with each field value; or walk the left side and `change` each bare name that is not under a `Field` or an `Index`. Add the three forms to `a_read_on_a_name_that_an_assignment_changed_counts`. |
| N3 | `reads.rs` loops (`visit_expr_for_loop`, `visit_expr_while`, default `loop`) and `visit_expr_closure` | low (older; the L2 family) | "A drop from a hidden read is not allowed" | An assignment later in a loop body changes the value that an earlier read of the same body sees in the next run, but the read is visited once, with the origin before the loop. `for _ in 0..2 { let _ = s.lit; s = self.b.take(); } true` hides `App → Shown`; the same in a closure called twice (`let mut f = \|\| { let _ = s.lit; s = self.b.take(); }; f(); f();`). For `own`: `let mut q = r.again(); loop { k += q.page().n; q = seen(1); }` hides `Reader.page`. 0 items today. | Before a loop body or a closure body, collect the bare names that it assigns (a small visitor over `ExprAssign` left sides, the shapes of N2 too) and `change` each one that the body does not bind, then visit the body. Add the three probes to the tests. |
| N4 | `origins.rs` `assign`, `_ => {}` | low (older) | "A drop from a hidden read is not allowed" | An assignment to a part of a name keeps the origin of the whole: `let mut d = self.b.deep(); d.inner = self.b.take_inner(); d.inner.x` hides `App → Inner`, which `self.b.take_inner().x` counts (probe with `take_inner(&mut self) -> Inner` added to the fixture). An `Index` place (`s[0] = …`) is the same. 0 items today. | For `Expr::Field` and `Expr::Index` on the left, `change` the bare name at the base of the place (the field rule of `origin` then gives no origin to the parts). |
| N5 | `origins.rs` (no rule for a change through a call) | low (older) | "A drop from a hidden read is not allowed" | A change of a name through a `&mut` that a call gets keeps the old origin: `std::mem::replace(&mut s, self.b.take())` and `let mut t = self.b.take(); std::mem::swap(&mut s, &mut t);` each hide `App → Shown`. 0 items today. | With the `&mut` record of N1, forget a name whose `&mut` goes into a call (or any `&mut name` expression). Otherwise state the limit in the module doc of `origins.rs`. |
| N6 | `origins.rs` `Values::back`, `assign` arm `Tuple` | low | "A rise from a false read is not allowed" | The forgetting is wider than the change. `if true { s = self.b.view(); }` and `(s, _) = (self.b.view(), 1);` give `s` the value of the same view, yet `s.lit` counts `App → Shown`; the straight-line `s = self.b.view();` is free. 0 items today. | In `back`, keep the outer origin of a changed name when the inner scope ends with the same `given` (and the same `own`) for it. For a tuple on the left, pair it with a tuple on the right as `memo` does, and forget only the names without a pair. |

## Notes, not findings

- A nested fn passes its `changed` to the outer function through `back`. In Rust a nested fn
  cannot assign a local of the outer function, so only a `static mut` of the same spelling as an
  outer local could make the outer name forget its origin. `nested` could drop `changed`, but no
  real case is affected.
- `visit_item_impl` resolves the type of `Self`, and `params_of` the types of the parameters,
  through the module: a struct declared inside the function with the name of a module type takes
  that type. This is the same rule as the builder, and no such code is in `src`.
- `visit_item_impl` and `visit_item_trait` no longer visit the consts and the other items of a
  nested `impl` or trait. A const cannot name a local, so no read is lost in practice.
- `edges.rs` has 493 lines at this commit and had 508 before the part; the code-size check counts
  lines of code without comments and passes in the log.
