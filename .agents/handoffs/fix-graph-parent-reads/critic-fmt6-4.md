# Critic: #210 end, round 4 (e6bf848b)

Read-only wrap-up review in `.worktrees/4`; no cargo run. Fresh context; I did not write the fix.

## Verdict

**Accept.** N1, N2 and N3 are fixed. No key changes. The commit touches only
`tests/governance/app_graph.rs` and `tests/governance/app_graph/nodes.rs`.

## Round 3 findings

| # | Fixed | Evidence |
|---|---|---|
| N1 | yes | `nodes.rs` `Index::item`, `syn::Item::Type`: the `own` filter now applies to `inner_path(&t.ty)` too, so `type W<Row> = Box<Row>;` (and `&'a Row`, `Row`) puts no `aliases` entry. `lookup_any` then stops at the `alias_types` check, and `resolve_all` gets `[Box]`, which resolves to nothing. The new `boxed` case of `a_type_alias_names_no_other_type` expects only `core::a::fn → core::c::C`. Without the fix, `aliases[W] = ["Row"]` resolves through `use crate::core::r::Row` and adds `→ core::r::Row`, so the case fails without the fix. Before the fix, the dropped `aliases` entry could only resolve the parameter name itself, so no correct edge is lost. |
| N2 | yes | `params` now chains `type_params()` and `const_params()`. In the `constant` case (`type Q<const N: usize> = [C; N];` beside `use crate::core::k::N;`), `Paths` gives `["N"]` from the array length. Without the fix, `resolve_all` resolves it to the free node of `core::k`, and `named` turns it into a `Uses` edge `core::a::fn → core::k::fn`, so the case fails without the fix. The new fixture module `core::k` (`pub const N: usize = 1;`) adds a free node that names only `usize`, so it adds no edge to the other `uses_with_aliases` cases. |
| N3 | yes | The doc of `uses_with_aliases` says `g::T` and `r::Row`, and it names the new constant `k::N`. |

No key changes: the generic aliases of `src/` are `OnClick<M>` (Box of `dyn`, no inner path),
`Effects<T>` and `View<'a, T, R, F, G>` (tuples), `Parse<'p, T>` (a reference to `dyn`) and
`Watched<T>` (inner path `Mutex`). None has an inner path that is one of its parameters, and no
alias of `src/` has a const parameter. So the commit removes no edge that the old code gave.
`Index::item` has 57 lines. The author is the user, and the commit has no AI attribution and no
Co-Authored-By line. The version bump rule was dropped by `787744bc`.

## New findings (for later, not fixed now)

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| N4 | `nodes.rs` `Index::item`, `syn::Item::Type` | Info | The name `types` holds first the iterator of the type parameters and then, shadowed, the filtered paths of the alias type. Two meanings of one name in eight lines make the code harder to read. | Name the first one `type_params` (or build `params` in one expression). | open |
| N5 | `tests/governance/app_graph.rs` comment of `a_type_alias_names_no_other_type` | Info | The comment says "a type parameter of an alias names no type of the code", but the test now covers a constant parameter too. | Write "a type or constant parameter of an alias names no item of the code". | open |
