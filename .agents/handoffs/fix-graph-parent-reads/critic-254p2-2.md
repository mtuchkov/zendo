# Critic review of #254 part 2, round 2: the fixes of round 1 (commit 3a39eb4b)

Reviewed: `git show 3a39eb4b` on `fix/graph-pattern-reads` (`delegations.rs`, `facts.rs`,
`returns.rs`, `reads.rs`, `edges.rs`, `returns_tests.rs`, the skill, the key comments, the
regenerated reports) against the round-1 report `critic-254p2-1.md` on 7bb04edf. The full-check log
`/tmp/s4-check-254p2b.log` was read: clippy, 4930 tests, doc tests and format pass. The
baseline-check failure on the three raised keys is known and is no finding. `.githooks/commit-msg`
accepts the message, and it has no AI attribution. In a copy of the tree, probe tests ran on
fixtures and on the real `src/` (results below). The copy and its build folder are removed.

## Verdict: REJECT

The main point of round 1 is fixed well. Each of the 13 pairs that leave `graph_foreign_reads` and
each of the 12 that leave `graph_core_cross_edges` is a read by the direct parent of plain data that
the view of its child gives. Copies of the model state, borrowed views, values that hold a type of
another component, and reads by a grandparent, a sibling or the runtime still count. The verdict is
REJECT for one medium regression in the fix of finding 3 (N1). The set of local names covers the
whole function, so the common `let x = x(..); x.field` hides the read. The low findings can go in
the same round.

## Round-1 findings

1. **Fixed.** `delegations` excuses a `reads` edge into a type `T` only where the edge goes from the
   component `x` to the component `y = owner(T)` and `x` is a parent of `y` (`parents`, the direct
   parent). `T` must also be the value of a view or a query of a model, and plain by `Facts::value`
   against that model. `Facts::value` needs the component of the model, so a type of `shared` has
   no owner and gets no excuse. I checked this in a probe:
   - The probe dumped every edge that the plain rule excuses on the real `src/`. There are 18 reads,
     in 13 pairs. Eight are root reads of `picker::Shown` (4 pairs), `lsp::shows::View`,
     `ending::Shown`, `version::View` (2), `syntax_ask::Shown`, `watch_limit::Shown`, `music::Shown`
     and `fonts::Shown`. The last is `docs` reading `work::view::View.open` and `.counts`. Each type
     is a by-value struct of the child, with no borrow, no other component, and nothing that the
     model holds. `work::Base` is held but has no fields, and `lsp::shows::Shows` is computed, not
     held. These are the 13 lines that leave `graph_foreign_reads`. `graph_core_cross_edges` loses
     12, because `Docs → work::view::View` keeps its `uses`. No item comes.
   - Some views still count. `pointer::Shown` holds `Selection` and `Grab`, which `Gesture` holds:
     a copy of the state. `rekey::view::Shown` holds `KeyTarget`, a type outside the child.
     `nav::View<'a>` borrows. This matches the rule.
   - Fixture probes. A view `-> &T` where the model holds `BTreeMap<usize, T>` counts (`App → T` and
     `App → B`). A value `T { k: crate::core::c::K }` counts, `App → T` and `App → c::K`. The new
     tests cover the `Gesture` copy, the grandparent (`app → c::Lamp`), the sibling (`a → b::Shown`,
     `b → a::Size`) and the runtime.
   - What is left: N2 and N3. These are open doors with 0 items today.
2. **Fixed.** `forget` and `queries_of` are gone, so the value of a query keeps its type for each
   caller. `core::b::fn → core::a::Size` (a sibling reads a field of a fact of a query) counts in
   both keys, under test. No item comes.
3. **Fixed, with a regression (N1).** A call of a single name in `Reads::locals` gives no type, and
   the two tests (a closure, a parameter) pass. But `locals` is every name that the function binds
   anywhere, not the names in scope at the call.
4. **Fixed.** The test now uses `Box`, `Rc` and `Arc` (`r.boxed().n`, `r.shared()…`,
   `r.sent()…`). It also covers a method of a trait block (`Scroll.turn → Reader`), one name on two
   receivers (`again` gives `Self` on `Reader` and `Scroll` on `Page`), and two `cfg` free functions
   of one name (`twin`, no type).
5. **Partly fixed (N4).** `p.again().m()` now reads nothing, as `p.m()` does. This removes 3
   intra-group reads, `Ink.italic`, `Ink.underlined` and `Ink.crossed`
   (`base.bold().italic()`), and changes no key. `let q = p.again(); q.m()` still reads `P.m`.
   The removed `Executor.wake/printed/due/waits` reads of `runtime::terminal` come from finding 3.
   `begin` is a parameter of the fn-pointer type `Begin` that shadows `fn begin`. The graph does
   not type a call of a parameter, and no key changes.
6. **Fixed.** No changed line is over 100 columns, and the comment of `visit_expr_method_call`
   reads whole. The long lines of `tests/graph-baseline.toml` (104, 127 and on) are older list
   lines that this commit does not touch.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| N1 | `edges.rs` `body` (`locals: locals.0`); `returns.rs` `Reads::called` (`local`) | medium | "A drop from a hidden read is not allowed" (decision of the user for #254); `returns.rs` docs (only "a name that the function binds" gives none) | `Locals` collects every name bound anywhere in the function, also later and in other blocks, and `called` drops the type of any single-name call of such a name. The idiom `let x = x(..); x.field` hides the read: the probe `use crate::core::a::seen; fn f() { let seen = seen(1); seen.top }` gives no edge, but `seen(1).top` reads `Reader.top`. So does a closure parameter of that name later in the function (`let n = seen(1).top; let g = \|seen: usize\| seen;`). `src/` has 145 `let x = x(..)` lines, 30 in `core`, `runtime` and `text` (`core/app/lsp.rs:33` `let seen = seen(app)`, `core/app/info.rs:162` `let scope = scope(..)`). None hides a read today (the report diff shows no other change), but each future read on such a value is hidden. | Use the names in scope at the call. The `let` init runs before its pattern binds, so a closure or parameter is local only once it is bound in an open scope (`bound`, the scope stack, the parameters). Or bind closures in `visit_local` and check `self.bound` and the parameters in `called`. Add `let seen = seen(1); seen.top` (reads) and a later closure parameter (reads) to `a_call_of_a_local_name_has_no_type`. |
| N2 | `delegations.rs` `delegations` (`plain.contains(&e.to)`) | low | Decision of 2026-12-18 (free only through a view or a query); §11 ("the value that it gives") | The excuse goes by type, not by where the value came from. The direct parent's read on a plain `T` that a non-door method gives is free. Probe: `B::take(&mut self) -> T`, `self.b.take().x` gives only `App → B (reads)`, and `App → T` is hidden. The call still counts, so the pair to the child stays. 0 items today. | Name the limit in §11 and in the key comment. Or record in `Reads` that the receiver chain starts with a call of a door, and excuse only such reads. |
| N3 | `delegations.rs` `plain_values` (`part = reach(has, model)`) | low | §11 ("no type that the model holds"); the brief ("a copy of the model state still counts") | `part` is what the model of the view holds, not what the component's other models hold. Probe: component `b` has the models `B` (`view -> T`) and `B2 { t: T }`. `self.b.view().x` is free, though `T` is a copy of the state of `B2`. 10 components have more than one model (`nav`, `docs`, `tabs`, `chat_input`, `editor`, `find`, `library`, `pointer`, `transcript`, root). 0 items today, because no excused type belongs to them. | Take `part` as the union of `reach(has, m)` over the models of the component, or name the limit. |
| N4 | `returns.rs` `back_to_param`; `reads.rs` `visit_expr_method_call` | low | Rule of finding 5 (`p.again().m()` reads nothing, as `p.m()`) | Through a `let` the call still reads: probe `let q = r.again(); q.m()` gives `core::b::fn → core::a::Reader.m` across components, but `r.again().m()` gives none. | Let `back_to_param` follow a bound name to the chain that it was bound from (for example, keep the parameter root next to the node in `bound`), or name the limit in §11 and the module docs. |
| N5 | `.skills/tea-component/SKILL.md` §11 (new bullet: "A view that gives a borrow (`View<'_>`), a type of another module, or …") | low | Accuracy of the skill against `Facts::value` | "A type of another module" is wrong. `work::view::View` lives in another module than the model `Work` and is free. The rule is a type outside the child and `shared`, which the sentence before says. | Write "a type of another component" (outside the child and `shared`). |

## Notes, not findings

- The three intra-group reads that left the report (`Executor.*` and `Ink.*`) touch no key and
  follow the stated rules (see 5).
- `plain_values` builds `Returns` and `Types` again in `delegations`. This only costs time.
