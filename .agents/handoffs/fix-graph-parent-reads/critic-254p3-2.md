# Critic review of 5a98727b (#254, part 3, round 2: fixes of round 1)

Commit: `5a98727b` "fix(graph): free only the parameters of the view or query itself". It fixes the
findings of `critic-254p3-1.md` on `f76a598f`.

## Verdict

REJECT. One medium hole is left in finding 1. A trait method with the name of the view and the
signature of a query is no view and no query, yet its parameters are still freed. That is a hidden
edge, and it contradicts the new docs and the commit ("only the parameters of the view or the
query itself"). The same check also brought one low false edge (finding N2). One change fixes both.

## Round-1 findings

| # | Outcome | Evidence |
|---|---------|----------|
| 1 | partly fixed | `#[cfg(test)]` methods are skipped (`of_tests`). A same-named method that is neither view-shaped nor query-shaped (`Show::view(&self, o: Odd)`) no longer frees. But the check is `named && (is_view(sig) \|\| signature(&facts, sig))`, and it does not depend on which list gave the name. A trait method `view(&self, p: Pin) -> usize` passes `signature`. It is not a query, because the real `view` closes the name in `queries`. It is not a view, because `usize` is in `NO_VIEW`. Still, `Pin` is freed. See N1. |
| 2 | fixed | The negative test now covers `Input` (a `&mut self` method), `Mode` (a `#[cfg(test)]` view) and `Odd` (a trait method named `view`). Mutation in a copy: with both halves reverted, the test fails on `Odd`. With only the signature check reverted, it fails on `Odd`. With only the `of_tests` filter reverted, it fails on `Mode`. Each half is guarded. `Input` passes without the fix too, so it only guards the boundary, which is what round 1 asked. |
| 3 | fixed | Skill step 4 and the comment of `graph_core_cross_edges` now say that the parent names, holds and builds such a type, also by a path call of an associated function (`c::Screen::of(1)`). They also say that a parameter of a method of the unit tests, or of a method that is no view and no query, counts. |
| 4 | fixed | The paragraph of step 4 wraps at 100 columns. The only longer line in the file is line 3, the front matter, which this change did not touch. |

## What holds

- **No number changes, no item changes.** In an archive copy of `5a98727b`, I ran
  `the_numbers_of_the_graph_of_the_app_only_go_down` with `ZENDO_UPDATE_GRAPH=1`. The rewritten
  `tests/app-graph.md`, `tests/app-graph.dot` and `tests/app-graph-top.dot` are byte-identical to
  the committed files, and the files were rewritten (new mtime). All 92 `app_graph` tests pass,
  including my probes. `/tmp/s4-check-254p3b.log` is green: clippy, 4942 tests, doc tests, format.
- **`queries::signature` made public.** The module lives in the integration test crate
  `tests/governance`, so `pub` only widens module visibility inside that crate. No API is
  exposed. The function is pure. Safe.
- **Size and style.** `delegations.rs` has 214 lines, `parameters` has 49 lines. Clippy is clean.
- **Commit.** The header has 65 characters and `.githooks/commit-msg` accepts the message. The body
  has Motivation, Modifications and Result. No AI attribution. The version is not raised, which
  matches VERSION.md / ADR 0041 of this tree (a version per release tag).

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| N1 | `tests/governance/app_graph/delegations.rs:118-121` (`door` in `parameters`) | medium | graph-baseline comment of `graph_core_cross_edges` and skill step 4 ("a parameter type of a method that is no view and no query counts"); brief: no drop from a hidden edge | `doors` is the union of `views` and `queries`. The new check accepts any same-named method that passes `is_view` **or** `signature`, whichever list gave the name. Probe in a copy: `pub trait Peek { fn view(&self, p: Pin) -> usize; } impl Peek for C { fn view(&self, p: Pin) -> usize { 0 } }`, and `A` passes a `Pin` to `self.c.view(..)`. `graph_core_cross_edges` gets no `A → c::Pin (uses)`. With `-> ()` in place of `-> usize`, the pair counts. So the parameters of a method that is no view and no query still become delegation. This is the trait-impl case of round-1 finding 1. It does not affect the current tree. | Pass `views` and `queries` to `parameters` separately and keep a signature when `views.contains(&key) && is_view(sig)` or `queries.contains(&key)`. A name in `queries` is already closed: each method with that name is a query, so no second `signature` check is needed. Add `Pin` with the query-shaped trait method `view` to the negative test. |
| N2 | `tests/governance/app_graph/delegations.rs:104-120` (`signature(&facts, sig)` with `part = parts(..)`) | low | Docs say what the code frees (skill step 4: "the types that a view or a query of the child takes as a parameter that is a fact") | `parameters` calls `signature` with `part` set to all models of the component and what they hold. `queries` calls it with the parts of the one model (`reach(has, model)`). So a real query can fail the new check. Probe: component `c` gets a second model `C2 { h: Held }`, and `C` gets `pub fn peek(&self, p: Pin) -> Held`. A read through `peek` adds nothing (it is a query: confirmed, while a `&mut self` method of the same shape counts). But `A` that passes a `Pin` to `peek` now gets `A → c::Pin (uses)`, and with `-> u16` it gets nothing. Before `5a98727b`, `Pin` was freed. This is a false edge (it counts more, it hides nothing) and does not affect the current tree. | The fix of N1 (`queries.contains(&key)` with no second `signature` check) also fixes this. Otherwise, build the `Facts` of the check with `reach(types.has, model)` as `queries` does. A test case with a sibling model would fix the boundary. |
| N3 | `tests/graph-baseline.toml:21-22`, comment of `graph_core_cross_edges` | low | Docs readable (standard technical English) | The new sentence ends with "... no query counts." The next one starts with "Nor does a read through a method of the child that is a view or a query ...". "Nor" now follows an affirmative clause, so the reader has to go back to the first sentence ("does not count") to see that a read through a view or a query is a delegation. | Write "A read through a method of the child that is a view or a query does not count either (pattern 1 and pattern 4 ...)", or put the sentence about counted parameters after the description of the queries. |

## Method

I read `delegations.rs`, `queries.rs` (`methods`, `signature`, `queries`), `tea.rs` (`is_view`,
`a_frame`, `NO_VIEW`), `facts.rs` (`part`) and the tests at `5a98727b`, and the diff of the commit.
In an archive copy (`/tmp/critic-254p3c`, removed afterwards) I:

- ran the `app_graph` tests;
- ran three probe tests (N1, N2, and a check that `peek` is a query);
- ran three mutations of the fix (both halves, the name check alone, the `of_tests` filter alone);
- regenerated the graph report and compared it with the committed files.
