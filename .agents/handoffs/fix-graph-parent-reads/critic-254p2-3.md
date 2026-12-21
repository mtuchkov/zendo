# Critic review of #254 part 2, round 3: the fixes of round 2 (commit 9af3da88)

Reviewed: `git show 9af3da88` on `fix/graph-pattern-reads`, checked against the round-2 report
`critic-254p2-2.md` on 3a39eb4b. The files are the new `origins.rs`, the per-read origin in
`Found` and `Graph`, the scoped `Values` in `scopes.rs`, the origin-based excuse and `parts` in
`delegations.rs`, `reads.rs`, `returns.rs`, `edges.rs`, the tests, the skill §11, the key comments
and the report. I read the full-check log `/tmp/s4-check-254p2c.log` of this exact tree (HEAD
9af3da88): clippy, 4930 tests, doc tests and format pass. The baseline-check failure on the three
raised keys is known and is no finding. `.githooks/commit-msg` accepts the message, and it has no
AI attribution. Probes and mutations ran in an archive copy of the tree (results below). The copy
and its build folder are removed.

## Verdict: ACCEPT

The five round-2 findings are fixed, and each fix has a test that fails when the fix is reverted.
No key item changes: `graph_core_cross_edges` stays 903 and `graph_foreign_reads` 747. The
regenerated report changes one line only, in "Cohesion of the modules" (`Change.same` leaves
`text::markdown::kept`), and "Items of the keys" is unchanged. The new findings below are all low:
two narrow false reads, one narrow hidden read, and one inconsistency. None changes a key today.
They can go into the next round or into the handoff.

## Round-2 findings

1. **N1: fixed.** `Values::locals` starts with the names of the signature. `hide` and `set` add
   to it, and `scoped` restores it at the end of each block, closure, arm, `if`, `while` and `for`.
   `visit_local` visits the init before `bind`, so `let seen = seen(1); seen.top` reads
   `Reader.top`. A later closure parameter and a name bound in an inner block hide nothing. Probes
   on this tree:
   - `let seen = |n| ..; seen(1).top`: no read. `if let Some(seen)`, `match .. Some(seen) =>`,
     `|seen| seen(1).top` and `for seen in ..`: no read.
   - `let n = { let seen = 2; seen }; seen(n).top`: reads.
   - One regression remains, a parameter of a nested `fn` (L1).
2. **N2: fixed.** `Found::origins` keeps, for each read, the `(type, method)` whose value it reads,
   or none. `delegations::through` excuses a read edge only when every origin of the edge is a
   plain view or query. `self.b.take().lit` now counts `App → Shown`. When one body of the same
   `from` reads with another origin, the whole edge counts (probe `g` via `view`, `h` via `take`).
   This is conservative and correct. One hole remains: a later assignment (L2).
3. **N3: fixed.** `parts` takes the union of `reach` over every model of the component.
   `self.b.kept().k` counts `App → Kept`. When `parts` is reverted to `reach(has, model)`, this
   case fails, so the test does discriminate.
4. **N4: fixed.** `remember` puts a name into `own` when its value is a chain back to a parameter
   of its type. `back_to_param` accepts such a name only while its bound type is the type of the
   receiver. `let q = r.again(); q.page()` reads nothing, and `q.again().top` and `q.page().n`
   still read. When the `own` insert is removed, the test fails with `Reader.again` and
   `Reader.page`.
5. **N5: fixed.** §11 now says "a type of another component".

The tuple case of `remember` is load-bearing on the real code. When it is removed, the test
`the_view_or_the_query_of_a_child_and_its_plain_value_stay_free` fails, and
`src/core/ui/status.rs:185` (`let (pass, themes) = (fr.pass, query::picker(app).view())`) adds
`core::ui::status::fn → core::picker::Shown` to both keys (904/748). Each of the three mutations
(N3 `parts`, N4 `own`, tuple) failed its test.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| L1 | `edges.rs` `body` (`named.visit_signature(body.sig)` only); `reads.rs` (no `visit_item_fn`) | low | "A rise from a false read is not allowed"; `returns.rs` docs ("a call of a name that is bound in its scope … gives no type") | The old `Locals` visited the whole block, so the parameters of a nested `fn` item were local. Now only the outer signature is. The probe `use crate::core::a::seen; pub fn f() -> usize { fn inner(seen: fn(usize) -> Reader) -> usize { seen(1).top } 0 }` gives `runtime::fn → core::a::Reader.top`, a false read. At 3a39eb4b this probe gave no read. 0 items today. | Override `visit_item_fn` in `Reads`. Visit the nested function in a `scoped` scope whose `values.locals` holds its signature names, and clear `bound`/`params`, because a nested `fn` captures nothing. Or skip nested items. Add the probe to `a_call_of_a_local_name_has_no_type`. |
| L2 | `origins.rs` `Values` (`given`, `own`); `reads.rs` (no `visit_expr_assign`) | low | "A drop from a hidden read is not allowed"; decision of 2026-12-18 (free only through a view or a query) | An assignment does not clear `given` or `own`. The probe `let mut s = self.b.view(); s = self.b.take(); s.lit` hides `App → core::b::Shown`, and only `App → B (reads)` from the `take` call stays. If the assigned value comes from a parameter of type `Shown`, nothing of the read stays. The same applies to `own`: `let mut q = r.again(); q = …; q.m()`. 0 items today, so the keys show nothing. | In `visit_expr_assign`, when the left side is a bare name, call `values.bind`-like clearing of `given` and `own` (keep it in `locals`), or call `remember` with the new right side. Add the probe to `a_read_on_the_value_of_a_view_or_a_query_counts_but_for_its_parent`. |
| L3 | `reads.rs` `bind` (early return on `alias`); `scopes.rs` `set` (clears `given`) | low | "A rise from a false read is not allowed"; §11 ("also through a name bound to it") | A name keeps the origin only when its pattern is a bare name and its value is the call itself. Three forms lose the origin, and the parent's read counts, though §11 and the key comments say "also through a name bound to it". The type annotation `let s: crate::core::b::Shown = self.b.view(); s.lit` counts `App → Shown` (and adds a `uses`). The alias `let s = self.b.view(); let t = s; t.lit` counts. A tuple with a rest of zero length, `let (.., s) = (self.b.view(),)`, counts. At 3a39eb4b the first two were free (excuse by type). No key changed, so 0 items today. | In `alias` and `annotated`, carry `given` (and `own`) from the aliased name, or from the init when it is a call. Then call `remember` for an annotated bare name too. Or name these limits in `origins.rs` docs and §11. |
| L4 | `reads.rs` `bind` (`origin` of the whole init passed to every read of `take`) vs `visit_expr_field` (`origin(&field.base)`) | low | Consistency of the origin rule (`origins.rs` docs: "a read on the value of a method call … keeps that method as its origin") | A nested struct pattern gives the origin of the whole value to the reads of inner fields, but a field chain does not. With `B::deep(&self) -> Deep { inner: Inner { x } }` (plain), `let Deep { inner: Inner { x } } = self.b.deep(); x` is free. `self.b.deep().inner.x` and `let i = &self.b.deep().inner; i.x` count `App → core::b::Inner`. One of the two is wrong: either the pattern hides a read on a part, or the chain counts a read of plain data of the child's view. 0 items today. | Decide one rule and write it in §11 and in `origins.rs`. Either give origins only to the reads on the top level of the value in `take`, or let `origin` follow a field of a plain origin value (`Field` → origin of the base). Add both forms to one test. |

## Notes, not findings

- `paths.retain` in `edges.rs` still drops a `uses` path of a single name that the function binds
  anywhere (`let seen = seen(1)` drops the `uses` of the free fn `seen`). This is older than
  part 2 and outside the reads. It is out of the scope of this round.
- `plain_values` computes `parts` once per door, and `Returns` and `Types` again. This only costs
  time.
- `edges.rs` has 483 physical lines, and `code_size` counts lines of code and passes. The growth
  of 6 lines is in `body`.
