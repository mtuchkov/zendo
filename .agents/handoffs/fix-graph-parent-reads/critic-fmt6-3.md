# Critic: #210 end, round 3 (6b21832b)

Read-only review in `.worktrees/4`; no cargo run. Fresh context; I did not write the fix.

## Verdict

**Changes needed (one Low).** F1 and F4 are fixed. F2 is fixed for `alias_types`, but the same
defect remains through `aliases` (N1). No key changes: the commit touches only
`tests/governance/app_graph.rs` and `tests/governance/app_graph/nodes.rs`, and no alias of `src/`
loses an edge.

## Round 2 findings

| # | Fixed | Evidence |
|---|---|---|
| F1 | yes | Nested case: `h::U = (e::T, f::F)` with `use h::U` gives B, C, D, F. `resolve_all` follows `e::T` from `seen` of the lookup of `crate::core::e::T` in `h`. Std generic case: `type V = Vec<C>` gives C. Here `aliases[V] = ["Vec"]` resolves to nothing, and `alias_types` gives C. The stop case: a local `type T = (u8, u16)` beside `use crate::core::g::*`, where `g` declares `struct T`, gives no edge. Without the stop, `lookup_any` would go on to the glob and find `g::T`, so the test checks the stop. |
| F1 dropped part | reasoned | The test drops `use crate::core::g::T;` beside `type T`. The two items put `T` into the type namespace of the same module, which is E0255. The test comment says so. A glob gives no conflict, because a local item shadows it, so the glob case covers the stop. |
| F2 | partly | `type_params()` filters the single-segment paths of the alias type. The parameter test: `use crate::core::r::Row; pub type W<Row> = Vec<Row>;` and `fn f() -> W<C>`. The test fails without the fix. `aliases[W] = ["Vec"]` resolves to nothing, so `resolve_all` resolves `alias_types[W] = [Vec, Row]` in `a`. `Row` then goes through the `use` to `r::Row`, which is an extra edge. With the fix it gives only C. The filter covers only the alias's own parameters. A lifetime is no `Path`, so `Paths` gives nothing for it and it is harmless. A multi-segment path (`T::Item`) is not dropped, and it finds no node. The fix is not complete; see N1. |
| F4 | yes | The `lookup_any` comment now says "an alias with no single path (a tuple, `dyn`, a fn pointer, an array)". That matches `inner_path == None`. The list gives examples; a slice also belongs to it. |

No key changes: I checked the generic aliases of `src/` with type parameters. These are
`OnClick<M>`, `Effects<T>`, `Parse<'p, T>`, `View<'a, T, R, F, G>` and `Watched<T>`. Their modules
have no top-level `use`, glob or declaration that gives `M`, `T`, `R`, `F` or `G`. So the filter
removes no edge that the old code gave, and the message "No key changes" is true. The header has
48 characters. The author is the user, and the commit has no AI attribution and no
Co-Authored-By line.

## New findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| N1 | `nodes.rs` `Index::item`, `syn::Item::Type`: `self.aliases.extend(inner_path(&t.ty)…)` | Low | The parameter leak of F2 remains through `aliases`. `inner_path` goes into `Box`/`Rc`/`Arc`, a reference and a paren. So `type W<Row> = Box<Row>;`, `type W<'a, Row> = &'a Row;` and `type W<Row> = Row;` give `aliases[W] = ["Row"]`. `lookup_any` then resolves `Row` in the alias module through `use crate::core::r::Row` and gives `r::Row`. This is worse than F2: `resolve`, `reads` and `has` get that node too, not only `resolve_all`. No alias of `src/` has this form now (`Watched<T>` gives `Mutex`, and `OnClick<M>` gives none), so no key changes. | Compute `params` before both inserts, and skip the `aliases` entry when `inner_path` gives a single segment in `params`. Add `type W<Row> = Box<Row>;` to `a_type_alias_names_no_other_type`, which expects only the edges of the use site. | open |
| N2 | same branch, `type_params()` | Info | A const parameter is not in `type_params()`. In `type A<const N: usize> = [u8; N];`, `Paths` gives `["N"]` from the array length, and a constant `N` that the module sees would give a false edge. No such alias exists in `src/`. | Use the idents of `t.generics.params` other than lifetimes (type and const params). This could be done with N1. | open |
| N3 | `tests/governance/app_graph.rs` doc of `uses_with_aliases` | Info | The comment says "G::T and R::Row". The modules are `g` and `r` (`core::g::T`, `core::r::Row`). | Write `g::T` and `r::Row`. | open |
