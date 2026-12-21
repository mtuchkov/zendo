# Critic review of #254 part 2: the values of the calls (commit 7bb04edf)

Reviewed: `git show 7bb04edf` on `fix/graph-pattern-reads` (new `returns.rs`, `returns_tests.rs`,
changes to `reads.rs`, `edges.rs`, `bindings.rs`, `queries.rs`, `tea_tests.rs`, the skill §11, the
key comments, and the regenerated reports). The full-check log `/tmp/s4-check-254p2a.log` was read
(clippy, 4928 tests, doc tests and format pass; baseline-check fails on the raised keys, as known).

## Verdict: REJECT

The code does what its documentation says. Every sampled new item is a real read with the right
return type, and no item leaves a key. The verdict is REJECT for one policy point (finding 1): about
19 new pairs in `graph_foreign_reads`, and the same pairs in `graph_core_cross_edges`, come from the
root reading the plain data that the view of its **direct** child returns. Step 4 of the skill and
pattern 4 of `docs/guides/elm-refactoring.md` make such reads free. The decision says a rise from a
false read is not allowed. So these items need a fix, or an explicit decision of the user recorded
before the baseline goes up. With that settled, the rest is ACCEPT, with the low findings fixed.

## How the review was done

- **Hidden reads.** I diffed the items of the four keys before and after. 12 lines go, and each
  one comes back as the same pair with `reads` added to its kinds (for example
  `core::find::Find → text::code_kinds::CodeKinds (has, reads, uses)`). No pair leaves a key. The
  new items: +63 `graph_cross_edges`, +332 `graph_core_cross_edges`, +400 `graph_foreign_reads`,
  +297 `tea_edges_past_the_parent`.
- **Sampled reads, all checked in `src/`. Each one is real and its return type is resolved right:**
  - `core::app::undo::fn → text::editor::Editor`: `app.docs.writer().editor().external_next()`
    (`src/core/app/undo.rs:70`). `Docs::writer -> &Writer`, and `Writer::editor -> &Editor`. Here
    `Editor` is the `crate::text::editor::Editor` that `writer.rs` imports. `Pass::editor` of another
    type is not confused with it.
  - `core::app::cli::fn → core::transcript::threads::Threads`: `app.agent.threads().get(..)`
    (`cli.rs:37`). The method is the inherent `Threads::get`.
  - `core::app::cli::fn → core::library::view::View`: `app.docs.library_view().absent` (`cli.rs:127`).
  - `core::app::branch::fn → core::editor::writer::pass::Seen`: `app.docs.writer().seen(pass).mode()`
    (`branch.rs:35`).
  - `core::ui::base_pick::fn → core::base_pick::BasePick`: `info::base_pick(app).window()`
    (`src/core/ui/base_pick.rs:67`). This is the value of a free function that is not a root query.
  - `runtime::perform_music::fn → music::Control`: `speaker.control().report(true)`
    (`perform_music.rs:15`).
  - `core::ui::layout::fn → core::music::Shown`: `query::music(app).view().lit` (`layout.rs:285`).
  - `core::docs::Docs → core::work::view::View`: `self.work.view().open` (`work_queries.rs:8`). The
    pair was already counted as `uses`, so the count does not change.
  - `tea_tests.rs`: `a.part().y` now reads `core::c::Part`. This is right.
- **Resolution edge cases (code read):**
  - Methods are keyed by (receiver node, name), so a name that several types define resolves for
    each receiver on its own.
  - `put` drops a name that two blocks give different types, also an inherent method against a
    trait method.
  - `inner_path` strips `&`, `Box`, `Rc` and `Arc`. `Option`, `Vec`, `Result`, `RefCell`, `Cow`,
    `dyn` and `impl Trait` resolve to no node.
  - `Self` resolves to the type of the block, also in a generic block. `Self::X` and type
    parameters are rejected.
  - `T::new(..)` and tuple constructors resolve to a type node, not to `Free`, so they give none.
  - A `use … as` rename is expanded. A rename in a re-export (`pub use a::f as g`) gives none,
    which is conservative.
  - A local closure that shadows a module function is not handled (finding 3).
- **Root queries.** The old `Queries`/`given` special case is gone. `called` now treats
  `core::app::query` like any free function, with the same result. `forget` touches only
  `methods`, so the value of a root query keeps its type. The existing test
  `a_read_through_a_query_of_the_root_counts` (call, field, `let`, `use … as`) passes.
- **Measured effect of the judgement call.** In a copy of the tree, two switches were added behind
  environment variables: (a) `forget` does nothing, and (b) views are not subtracted from the
  queries. With each switch, `tests/app-graph.md` came out byte-identical to the committed one.
  `returns_tests` failed as expected: (a) fails
  `the_call_of_a_view_or_a_query_of_a_child_and_a_fact_stay_free`, and (b) fails
  `a_read_on_the_value_of_the_view_of_a_child_counts`. So the switches worked, and both tests are
  mutation-sensitive. A dump showed that only `SidePanels::view` is both a view and a query in
  `src/`. So in this commit the "fact of a query is free, value of a view is not" rule changes no
  item. It is a rule for future code, and both of its halves deserve a look (findings 1 and 2).
- **Sizes.** `returns.rs` has 200 lines and `returns_tests.rs` 205. The longest new function
  (`called`) is about 15 lines, and the control flow is flat. `edges.rs` got shorter. The
  `tests/code_size.rs` limits apply only to `src/`.
- **Commit.** `.githooks/commit-msg` accepts the message. It has no AI attribution. No version
  change is right under `VERSION.md`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| 1 | `returns.rs` `queries_of` (views subtracted) and `Reads::returned`; skill §11 new bullet; `graph_core_cross_edges` comment ("A read on the value that a view gives counts") | high | Decision of 2026-12-18 ("a parent reads its direct child freely … through a view or a query"); skill step 4 ("calls its `update` and its view … adds to none of them"); `docs/guides/elm-refactoring.md` pattern 4 ("publishes it … as a value that its view function returns next to what it draws. Only the parent calls the query"); "a rise from a false read is not allowed" | The root's reads of the plain-data view values of its direct children now count as foreign reads and core cross edges. Examples: `core::ui::layout::fn → core::music::Shown` (`query::music(app).view().lit`); `core::ui::status::fn → core::pointer::Shown` and `core::ui::fn → core::pointer::Shown`; `→ core::picker::Shown` (4 sites); `→ core::version::View` (2); `→ core::rekey::view::Shown` (2); `→ core::nav::View` (2); `→ core::fonts::Shown`, `→ core::ending::Shown`, `→ core::syntax_ask::Shown`, `→ core::watch_limit::Shown`, `→ core::lsp::shows::View`. That is about 19 new pairs in each key. `pointer` already follows the remedy that the old §11 text gave: its view returns a `Copy` struct of plain data, not `Gesture` with getters. It still counts. Under the new §11 a view that the parent draws has no form that passes, which conflicts with step 4 and pattern 4. The query/view split also makes no difference today (measured: 0 items), so the "the value of a view is no door" half has no grounding in the numbers either. Reads of the view values of grandchildren (`library::view::View`, `find::view::View`, … in `tea_edges_past_the_parent`) are a different matter and are right. | Get the user's decision on this point before the raise. If the decision follows step 4 and pattern 4, excuse in `delegations` a read by the direct parent on the value of the child's view whose type is a value of the child: reuse `Facts::value`, so a copy of a type that the model holds (the `Gesture` case) still counts. Keep reads by others counted. Then lower the numbers, and change §11 and the key comments to match. |
| 2 | `edges.rs:476–478` (`builder.returns.forget(&queries)`), `returns.rs` `forget` | medium | Decision of 2026-12-18 (only the **parent** reads its direct child freely); "a drop from a hidden read … is not allowed"; `graph_core_cross_edges` comment ("a read of … a sibling … counts") | `forget` erases the type of every query's value for every caller. A sibling, a grandparent, the runtime or `setup` that reads a field of a fact struct that another component's query returns (`x.sized().n`) gets no edge to that type. The call of the query still counts for them, but the pair to the fact type stays hidden. Measured: 0 items today, so no drop now. It is an open door for future code, wider than the decision. | Keep the type in `Returns`. Excuse the read only where the caller's component is the direct parent of the query's model, in `delegations` like the call itself, or in `Reads::returned` when `owner(self.module)` is the parent. Add a test where a sibling reads a field of a fact struct of a query and counts. |
| 3 | `returns.rs` `Reads::called` | low | Docs of `returns.rs` ("the graph does not guess") | A call through a local name that shadows a module function gets the return type of that function: `let f = \|..\| ..; f(x).field` in a module that has `fn f`. One such site exists, with no read on the value today: `src/core/docs/loads.rs:211`, where `let write = \|docs, out\| …` shadows `fn write`. | In `called`, give none when the single-segment name is bound in `self.bound`, in a closure parameter, or in the scope names. Or name the limit in the module docs and in §11. |
| 4 | `returns_tests.rs` | low | AGENTS.md Tests (tests name what they verify and cover the stated behavior) | The docs claim behavior that no test checks: a return type through `Box`/`Rc`/`Arc`; a method of an `impl Trait for T` block that gives a type; one method name on two receiver types, each resolved for its own receiver; two free functions of one name (for example `cfg` variants) with different types giving none. | Add these cases to `the_value_of_a_method_call_has_the_type_that_the_method_gives` and `the_value_of_a_call_has_no_type_that_the_graph_cannot_resolve`. |
| 5 | `reads.rs` `visit_expr_method_call` with `returned` | low | Consistency of the rule "a call on `self` or on another parameter is the use of a type that the signature names" (`reads.rs` comment) | `p.m()` on a parameter that is no model reads nothing. `p.again().m()` or `p.clone().m()` (a method that gives `Self`) reads `P.m`, also across components, in `graph_foreign_reads`. The test fixes `r.again().top`, a field read, which matches `r.top`. The method case is not stated anywhere. | Name it in the comment and in §11, or give none for a method call whose receiver chain only goes back to the same parameter type (`Self`). |
| 6 | `.skills/tea-component/SKILL.md:210`; `returns_tests.rs:151` (comment of `a_read_on_the_value_of_the_view_of_a_child_counts`); `reads.rs:73` | low | Format of the files (wrap at 100) | Lines of 129, 134 and 103 characters. `reads.rs` also breaks the comment of `visit_expr_method_call` mid-sentence ("A call of" / "`update` …"). | Wrap them again at 100 columns. |

## Notes, not findings

- `AGENTS.md` (Commits) still says that each commit shall increase the version, but `VERSION.md`
  (ADR 0041) says it shall not. The commit follows `VERSION.md`. The stale line in `AGENTS.md` is
  outside this change.
- The view-or-query rule itself (for example, `Music::view -> Shown { lit: bool }` is not a query)
  comes from older code and was not reviewed here.
