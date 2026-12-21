# Critic review of 3f2057ee (#254, part 3, round 3: fixes of round 2)

Commit: `3f2057ee` "fix(graph): free parameters by the list of the view or the query". It fixes
N1–N3 of `critic-254p3-2.md` on `5a98727b`.

## Verdict

ACCEPT. N1, N2 and N3 are fixed, and the two new test cases catch the old code. No number and no
item of the graph changes. Two low findings remain: a redundant check, and a word in the docs of
the key. Neither hides an edge.

## Round-2 findings

| # | Outcome | Evidence |
|---|---------|----------|
| N1 | fixed | `door` is now `(views.contains(&key) && is_view(sig)) \|\| queries.contains(&key)` (`delegations.rs:123-126`). A trait method `Count::view(&self, p: Pin) -> usize` fails `is_view` (`usize`), and its name is not in `queries`, because the real `view` closes it there. So `Pin` counts. I ran the new tests against the `delegations.rs` and `queries.rs` of `5a98727b` in a copy. The negative test fails on `Pin: []`. With `&& is_view(sig)` removed, it fails on `Odd`. |
| N2 | fixed | A name in `queries` is closed: each method of that model with that name passed `signature` with the parts of its own model (`queries.rs`, `others`/`closed`). So no second check runs with the parts of the whole component. `peek(&self, p: Peg) -> Held`, where `Held` is held by the second model `C2`, frees `Peg`. On the old code, the positive test fails with `(["core::a::A → core::c::Peg (uses)"], [])`. That also shows that `C2` is a model in the test tree, so the case covers the boundary. With `\|\| queries.contains(&key)` removed, the test fails on `rows`. `queries::signature` is private again. |
| N3 | fixed | `graph-baseline.toml` now says "A read through a method of the child that is a view or a query does not count either (pattern 1 and pattern 4 …)". It follows the sentence about parameters that count, so the negation reads right. The text after the colon still describes only a query. That wording is from before this change and is not wrong. |

## What holds

- **No number changes, no item changes.** In an archive copy of `3f2057ee`, I ran
  `the_numbers_of_the_graph_of_the_app_only_go_down` with `ZENDO_UPDATE_GRAPH=1`. The test rewrote
  `tests/app-graph.md`, `tests/app-graph.dot` and `tests/app-graph-top.dot` (new mtime), and they
  are byte-identical to the committed files. `tests/graph-baseline.toml` is unchanged, and the diff
  of the commit touches only comment lines in it. All 90 `app_graph` tests pass.
  `/tmp/s4-check-254p3c.log` is green: clippy, 4942 tests, doc tests, format.
- **No hidden edge.** The change only narrows what `parameters` frees (N1). The one place where it
  frees more is a real query whose own-model signature the component-wide check had rejected (N2).
  It adds no exception, raises no number and does not widen a list.
- **Size.** `delegations.rs` has 219 lines, and `parameters` has 50 lines.
- **Commit.** The header has 64 characters, and `.githooks/commit-msg` accepts the message
  (rc 0). The body has Motivation, Modifications and Result, and no AI attribution. The version
  does not change, as VERSION.md and AGENTS.md (ADR 0041) require.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| L1 | `tests/governance/app_graph/delegations.rs:98, 122-125` (`parameters`, `door`) | low | AGENTS.md Code: less complexity, fewer branches | `views.contains(&key)` is always true when `is_view(sig)` holds. `views` comes from `methods(.., is_view)` over the same impl blocks with the same `index.resolve(module, &p, None)`, and it keeps `#[cfg(test)]` methods too. So every view-shaped method of a model is already in `views`. Mutation in a copy: with `is_view(sig) \|\| queries.contains(&key)`, all `app_graph` delegation tests still pass. The `views` parameter and the "another method with the name of a view" wording add a condition that never decides anything. | Drop the `views` parameter of `parameters` and keep `is_view(sig) \|\| queries.contains(&key)`. In the doc, write "a method that is no view and whose name is no query". If you keep the alias `Methods`, use it for `doors` (line 179) and for the `doors` parameter of `plain_values` too, or drop it. |
| L2 | `tests/graph-baseline.toml:19-20, 27-28` (comment of `graph_core_cross_edges`); `.skills/tea-component/SKILL.md:60, 67` (step 4) | low | The comments of the keys describe what the check counts | The comment frees "a type that a view or a query of the child takes as a parameter that is a fact (below)". "Below" defines a fact as a type that reaches "no type that the model holds". But `parameters` uses the parts of every model of the child (`parts`), as its doc and the test comments say ("a model of the child"). I probed this in a copy with the query `hq(&self, h: Held) -> usize` of `C`, where `Held` is held by the sibling model `C2`. A read through `hq` adds nothing, so it is a query. But `A` that builds a `Held` for it gets `core::a::A → core::c::Held (uses)`. A reader of the key would expect `Held` to be free. This is a gap in the docs, and it counts more, so it hides nothing. It dates from `f76a598f`, not from this commit. | In the parameter clause of the comment and in step 4, say "a parameter that is a fact (below) and that no model of the child holds", or define the fact of a parameter with "a model of the child". Optionally, add `hq`/`Held` to the negative test to pin the boundary. |

## Method

I read the diff of `3f2057ee`, `delegations.rs`, `queries.rs` (`methods`, `signature`, `queries`)
and `delegations_tests.rs` at that commit, the comment of `graph_core_cross_edges`, and step 4 of
the skill. In an archive copy (`/tmp/critic-254p3d`, removed afterwards), I:

- ran the `app_graph` tests: 90 passed;
- ran the new tests against the door check of `5a98727b`: both fail, on `Peg` and on `Pin`;
- ran three mutations of the new door: without `is_view` it fails on `Odd`, without the query
  list it fails on `rows`, and without `views.contains` it passes (L1);
- ran one probe of a query parameter held by a sibling model (L2);
- regenerated the graph report and compared it with the committed files: identical.
