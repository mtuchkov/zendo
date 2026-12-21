# Critic review of #254 part 2, round 4: the fixes of round 3 (commit 2a2c5c60)

Reviewed: `git show 2a2c5c60` on `fix/graph-pattern-reads`, checked against the round-3 report
`critic-254p2-3.md` on 9af3da88, in the context of the part `7bb04edf..2a2c5c60`. The files are
`origins.rs` (`memo`, `kept_by`, `keep`, `assign`, `Values::forget`, the field rule of `origin`),
`reads.rs` (`bind`, `visit_item_fn`, `visit_expr_assign`), `bindings.rs` (`positions` made
`pub(super)`), the tests in `returns_tests.rs`, the skill §11 and the comment of
`graph_core_cross_edges`. I read the full-check log `/tmp/s4-check-254p2d.log` of this exact tree
(HEAD 2a2c5c60): clippy, 4930 tests, doc tests and format pass. The baseline-check failure on the
three raised keys is known and is no finding. `.githooks/commit-msg` accepts the message, and it
has no AI attribution. The commit changes no version, and VERSION.md allows that (a commit that is
not a release does not change the version). Probes ran in an archive copy of the tree. The copy
and its build folder are removed.

No key item changes, as the commit says. When `tests/app-graph.md` is regenerated with
`ZENDO_UPDATE_GRAPH=1` on this tree, it is byte for byte the committed file. The file last changed
in 9af3da88, so 2a2c5c60 changes no item and no number.

## Verdict: REJECT

The L1, L3 and L4 fixes are right. The L2 fix works only when the assignment is in the same block
as the read. An assignment inside an `if`, a block, a loop, a match arm or a closure is undone when
that scope ends, because `scoped` restores `values`. Conditional assignment is the common form, so
the read that L2 was about stays hidden there (R1). The other new findings are low.

## Round-3 findings

1. **L1: fixed.** `visit_item_fn` runs a nested `fn` in a scope of its own. `bound`, `params` and
   `foreign` are empty, and `values.locals` holds the names of its signature. The test probe
   (`fn inner(seen: fn(usize) -> Reader) -> usize { seen(1).top }`) reads nothing. A free call in
   a nested fn still reads (`fn inner() -> usize { seen(1).top }` gives `Reader.top`). One side
   effect is in the table (R2): the parameters of the nested fn get no type.
2. **L2: partly fixed.** `visit_expr_assign` calls `assign` after it visits both sides. `assign`
   finds what the name keeps of the new value, then calls `forget`, then `keep`. In straight-line
   code this works, for `given` and for `own`: `let mut s = self.b.view(); s = self.b.take();
   s.lit` counts `App → Shown`, and `let mut q = r.again(); q = seen(1); q.page().n` counts
   `Reader.page`. The fix does not hold through a nested scope (R1), and a destructuring or deref
   assignment is not handled (R3).
3. **L3: fixed.** `memo` runs before the pattern binds, also on the `alias` path. It sees through
   `Pat::Type`, and through a tuple pattern of a tuple with a rest (`positions` with the known
   length). The annotation, `let t = s;`, `let s = s;` and `let (.., s) = (self.b.view(),)` are
   free, and each is in the test. An alias of a non-door value still counts: `let s =
   self.b.take(); let t = s; t.lit` gives `App → Shown`.
4. **L4: fixed, and it frees no read that should count.** `origin` follows `Expr::Field` to its
   base, so a field chain gets the origin that a nested pattern already gave. The excuse still
   needs `plain.contains(origin)`, and `Facts::value` checks every type in `reach(has, view type)`.
   That reach covers each type that a field chain from the value can reach, because the `has`
   edges come from every path of each field type, and `Shapes` uses `inner_path` of the same type.
   So a part that is outside the child, or that a model holds, makes the whole value non-plain, and
   every read on it counts. Probes, with the fixture extended:
   - `self.b.far().inner.on`, where `Far { inner: core::c::Lamp }` holds a type of another
     component: counts `App → Far` and `App → Lamp`. The same through `let f = self.b.far();`.
   - `self.b.near().held.y`, where `Held` is also a field of a second model `B4` of `b`: counts
     `App → Near` and `App → Held`. The same through a struct pattern.
   - `self.b.deep().inner.x` (all plain): free.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| R1 | `origins.rs` `assign` with `scopes.rs` `scoped` (it restores `values`) | low (it blocks the L2 fix) | "A drop from a hidden read is not allowed"; decision of 2026-12-18; §11 as changed by this commit ("also after an assignment of it to a name that held the value of a view") | `scoped` restores `values` when a block ends, so the `forget` of an assignment inside a nested scope is undone, and the name gets back the origin of the view. Probes, each with `let mut s = self.b.view(); …; s.lit`: `if true { s = self.b.take(); }`, `{ s = self.b.take(); }`, `for _ in 0..1 { s = self.b.take(); }`, `match 1 { _ => s = self.b.take() }` and `let mut f = \|\| s = t; f();` hide `App → core::b::Shown`. Only `App → B (reads)` from the `take` call stays, and nothing stays when the new value comes from a parameter. `own` has the same hole: `let mut q = r.again(); if true { q = seen(1); } q.page().n` hides `Reader.page`. 0 items today. | Make an assignment reach the scope where the name is bound. For example, keep in `Values` the names that were assigned in the scope and not bound again in it. When `scoped` ends, `forget` those names in the restored outer `values`; a name that the inner scope bound itself (shadowing) stays as it was. Add the `if` and the loop forms, for `given` and `own`, to the two tests that L2 extended. |
| R2 | `reads.rs` `visit_item_fn` (`params` and `foreign` set empty) | low | "A drop from a hidden read is not allowed" | A nested fn is visited only inside its outer body (`walk` does not list it as a function of its own). Its parameters now get no type at all, so every read through them is hidden. `pub fn f(r: &Reader) -> usize { fn inner(r: &Reader) -> usize { r.page().n } inner(r) }` gives no read. At 9af3da88 the outer `r` gave it the type by chance, and the read was `Page.n`. With another name (`q`) the read was hidden before this commit too, so most of this gap is older. The real code has one nested fn (`src/session/mod.rs:74`, no parameters), so 0 items today. | Type the parameters of the nested fn from its signature, as `Builder::params` does for a body (resolve `inner_path` of each typed argument with `index`, `module` and `this`), and fill `foreign` the same way. Add the probe above with the read `Page.n` to `a_call_of_a_local_name_has_no_type` or a test of its own. |
| R3 | `origins.rs` `assign` (left side must be a bare path) | low | "A drop from a hidden read is not allowed" | Two forms of assignment keep the old origin. A destructuring assignment `let mut s = self.b.view(); (s, _) = (self.b.take(), 1); s.lit` hides `App → Shown`. A deref assignment `let mut v = self.b.view(); let s = &mut v; *s = self.b.take(); s.lit` hides it too, and the alias `s` keeps the origin of `v`. 0 items today. | For a tuple on the left, pair it with a tuple on the right as `memo` does, or `forget` each bare name in it. For `*name = …`, `forget` the name. If a name holds `&mut` of another name, forget that name as well, or document that limit in `origins.rs`. |
| R4 | `reads.rs` (only `visit_item_fn` is overridden) | low | L1 principle "a nested item captures nothing" | A method of an `impl` block, or a body of a trait item, that is declared inside a function still goes through `visit_impl_item_fn` / `visit_trait_item_fn` with the outer `bound`, `params`, `foreign` and `values`. The outer names then hide or type names inside the method, as nested fns did before L1. This is from reading the code; I did not probe it. 0 items today: no such item in `src`. | Override `visit_item_impl` and `visit_item_trait` (or `visit_impl_item_fn` and `visit_trait_item_fn`) with the same scope as `visit_item_fn`, or skip nested items. |

## Notes, not findings

- The field rule follows only fields. A getter of the plain value (`self.b.view().inner().x`, or
  `let t = s.clone(); t.lit`) gives the origin `(Shown, inner)` or `(Shown, clone)`, which is no
  door, so the read counts. That matches §11 as written ("a part of it (a field chain or a
  pattern)"), and it is older than this commit. If the user wants a method of a plain value to keep
  the origin, that is a new rule.
- `own` is now taken from `chain(expr)` before the bind, not from `bound` after it. `back_to_param`
  still needs `bound == node` for a name in `own`, so an extra entry has no effect. I found no case
  where the result differs.
- An assignment does not change the type in `bound`. This is right: Rust keeps the type of the
  name.
