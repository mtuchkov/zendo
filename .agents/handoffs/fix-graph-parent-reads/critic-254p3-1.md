# Critic review of f76a598f (#254, part 3: parameter types of a child view)

Commit: `f76a598f` "fix(graph): count the parameter types of a child view as delegation".

## Verdict

REJECT. One medium hole in the scope of the excuse: a parameter type of a `#[cfg(test)]` method
excuses edges of production code, and no test guards that boundary.

## What holds

- **No number changes, no item leaves.** `the_numbers_of_the_graph_of_the_app_only_go_down` checks
  exact counts, and `delegations` only removes items. A count that stays the same could still hide
  a change of the kinds of an item (`(has, uses)` to `(has)`). To rule that out, I regenerated
  `tests/app-graph.md` and `tests/app-graph.dot` with `ZENDO_UPDATE_GRAPH=1` in an archive copy of
  `f76a598f`. Both are byte-identical to the committed files. So no item, kind or edge of the
  current graph changed. 82 of 82 `app_graph` tests passed in the copy. `/tmp/s4-check-254p3a.log`
  (clippy, 4934 tests, doc tests) is green.
- **Direct parent only.** `parent` checks `parents[owner(e.to)]` contains `owner(e.from)`.
  `Facts::value` limits each type in `taken` to the component of the model whose view takes it, or
  to `shared`. The global `taken` set therefore excuses a type of `c` only through a view or query
  of `c`, and only for the direct parent of `c`. `owner` and `component` agree outside `shared`.
- **Fact types only, and `reach` stays plain.** `parameters` keeps a parameter only when
  `facts.fact(ty, false)` holds. Each node that `reach` adds already passed `Facts::value`, which
  runs over the same `reach`. So no model, no part of a model (except a fieldless enum), no
  borrow, no trait and no foreign type gets in.
- **`shared` and the runtime.** A type of `shared` has no owner, so `delegates` returns false. The
  runtime is outside `core`. Neither is ever excused.
- **Reads are not widened.** `taken` applies only to the `has`/`uses` branch. A field read or a
  method call on a value of `Screen` still counts.
- **Tests.** The positive test fails without the change: the `uses` and `has` edges of `A` into
  `Screen`, `Row` and `Cell` would count. The tests name COMP-2, COMP-3 and COMP-7. They are pure
  and parallel-safe, and they live in `delegations_tests.rs` beside the code.
- **Size.** `delegations.rs` has 206 lines and `delegations_tests.rs` 131. `parameters` is 44
  lines. Clippy is clean.
- **Commit.** The header has 68 characters. The body has Motivation, Modifications and Result. No
  AI attribution. The version stays the same, as ADR 0041 / VERSION.md of this tree require.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | `tests/governance/app_graph/delegations.rs:110-114` (`parameters`) | medium | graph-baseline comments: no drop from a hidden edge; #304 (test methods are no part of the graph) | `parameters` takes the signature of every `fn` in a model's impl block whose name is a door. It does not skip `#[cfg(test)]` methods, which `edges.rs` skips with `of_tests`. It also does not check that this particular signature is the view or query. `methods` keys doors by `(type, name)` only. Probe in a copy: with `impl C { #[cfg(test)] pub fn draw(&self, m: Mode) -> Ui }`, the edge `core::a::A → core::c::Mode (uses)` in production code of the parent leaves `graph_core_cross_edges`. Without that test-only method, the edge counts. A same-named method in another impl block (a trait impl) also gives its fact parameters. | Skip `syn::ImplItem::Fn(f)` when `of_tests(&f.attrs)`. Keep only signatures that pass `is_view` or the query check, not a name match. Add a test for it. |
| 2 | `tests/governance/app_graph/delegations_tests.rs` | medium | AGENTS.md Tests (TDD: the test shows the boundary); brief: the excuse applies only to view/query parameters | The negative test covers a grandparent, a sibling, the runtime and parameters that are no fact. Nothing checks that a parameter of a method that is neither a view nor a query stays counted. If `parameters` collected the parameters of all methods (or of `#[cfg(test)]` views, finding 1), every test would still pass. My probe confirmed that today `pub fn put(&mut self, i: Input)` keeps `A → c::Input (uses)` counted, but no test fixes that. | Add cases to `a_parameter_type_of_a_view_counts_past_the_parent_and_when_it_is_no_plain_value`: a plain parameter of a `&mut self` method (`put(&mut self, i: Input)`) and of a `#[cfg(test)]` view. Both must still give a pair of `A`. |
| 3 | `.skills/tea-component/SKILL.md` step 4; `tests/graph-baseline.toml` comment of `graph_core_cross_edges` | low | Docs say what the code does | The excuse goes by type, not by use. The docs say "the parent names and builds them freely". The code and the test `Holds { s: Screen }` also excuse a struct of the parent that holds the type in a field, and a path call of an associated function of the type. Probe: `crate::core::c::Screen::of(1)` from `A` adds no pair. This matches the existing rule for `Msg` payloads, but the docs do not say it. | Say it in the docs: "names, holds and builds them freely; a call of an associated function of such a type by path is a use of the type". Or count a `has` edge from a model of the parent and a path call, if that is the intent. |
| 4 | `.skills/tea-component/SKILL.md:62` | low | Format of the document (lines wrap at 100) | The inserted text left a 113-character line ("them freely (`side::Screen`, #254). A query is …") that was not rewrapped. | Rewrap the paragraph to 100 columns. |

## Method

I read `delegations.rs`, `facts.rs`, `tea.rs` (`owner`, `parents`, `is_view`), `queries.rs`
(`methods`), `type_marks.rs` (`reach`), `edges.rs` (`uses` edges) and `failure.rs` (the exact
count) at `f76a598f`. I regenerated the graph report in an archive copy, ran three probe tests
there, and then removed the copy.
