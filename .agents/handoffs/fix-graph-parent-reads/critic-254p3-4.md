# Critic review of 387c08ba (#254, part 3, round 4: fixes of round 3)

Commit: `387c08ba` "fix(graph): take a view by its signature and name every held model". It fixes
L1 and L2 of `critic-254p3-3.md` on `3f2057ee`.

## Verdict

ACCEPT. L1 is fixed, and the new door frees exactly what the old door freed. L2 is fixed for the
case that the round-3 report named: a parameter type that a model of the child holds. One low
finding remains in the docs: the new clause says "holds", but the code also counts a parameter
type that only *reaches* a type that a sibling model holds. The gap makes the graph count more
than the docs say, so it hides no edge. No number and no item of the graph changes.

## Round-3 findings

| # | Outcome | Evidence |
|---|---------|----------|
| L1 | fixed | `door` is now `is_view(sig) \|\| queries.contains(&key)` (`delegations.rs:121-124`), and `parameters` takes no `views`. The two doors are the same. `views` is `methods(index, sources, &\|_, sig\| is_view(sig))`. It walks the same sources with the same `walk`, resolves each `impl` with the same `inner_path(..).and_then(\|p\| index.resolve(module, &p, None))`, and keys each method by that node and its name. So for each signature that `parameters` sees in an `impl` of a model, `is_view(sig)` implies that `(model, name)` is in `views`. The dropped conjunct was never false. Dropping it cannot free a method that "has the shape of a view but whose name is no view of the model". `is_view` needs the name `view` or `draw`, and such a method puts its own key into `views`. It cannot free a method of another type either. `parameters` reads only `impl` blocks that resolve to a model, and it keys each method by that model. Test methods are still filtered by `of_tests` before the door, so `Mode` still counts. `Show::view` (`Odd`) and `Count::view` (`Pin`) still fail `is_view`, and `queries` closes the name `view`, so both still count. The alias `Methods` now types `plain_values` (`doors`, return) and `doors` in `delegations` (lines 67-68, 177). No `BTreeSet<(usize, String)>` is left in the file. |
| L2 | fixed (one residue, N1 below) | `graph-baseline.toml` (comment of `graph_core_cross_edges`) and step 4 of `.skills/tea-component/SKILL.md` now free "a parameter that is a fact (below) and that no model of the child holds but an enum with no field". Step 4 also says "a part of a model of the child" for a parameter of a view that is no fact. The negative test adds the query `hq(&self, h: Held) -> usize` of `C`, where `Held` is held by `C2`, and asserts `core::a::A → core::c::Held (uses)`. The test pins the boundary. `queries` checks `hq` with the parts of `C` alone, so `hq` is a query. `parameters` uses `parts` of every model of `c`, so `Held` is no fact there and counts. If `parameters` used only the parts of `C`, `Held` would be freed and the test would fail. |

## Number check

- The diff of `tests/graph-baseline.toml` changes only comment lines: no line outside `#` changes.
  `tests/app-graph.md`, `tests/app-graph.dot`, `tests/app-graph-top.dot` and `Cargo.toml` are not
  in the commit.
- The code change is an exact equivalence (L1), so the set of delegation edges, and with it each
  item of the graph, stays the same. This agrees with the round-3 mutation result: the door
  without `views.contains` passes every `app_graph` test. I did not rebuild, because the proof
  does not depend on test data.
- `/tmp/s4-check-254p3d.log` was written 3 minutes after the commit. The worktree is at
  `387c08ba` with only untracked handoff files. The log is green: 4942 tests passed, including the
  90 `app_graph` tests and `the_numbers_of_the_graph_of_the_app_only_go_down`, the doc tests and
  the format check (`EXIT-CORE 0`).
- Commit: the header has 66 characters, and `.githooks/commit-msg` accepts the message (rc 0). The
  body has Motivation, Modifications and Result, with no AI attribution. The version does not
  change, as VERSION.md (ADR 0041) requires. No added line is longer than 100 characters.
  `delegations.rs` has 217 lines, and `parameters` has 49 lines.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| N1 | `tests/graph-baseline.toml:19-20` (comment of `graph_core_cross_edges`); `.skills/tea-component/SKILL.md:60-61` (step 4) | low | The comments of the keys describe what the check counts | The new clause frees a parameter "that no model of the child holds but an enum with no field, and what it holds". The fact "below" still says "reaches no model, no type that **the** model holds". The code (`Facts::value` with `part = parts(..)`) rejects a parameter type when anything it *reaches* is held by any model of the child. Take `pub struct Box2 { pub h: Held }` as the parameter of a query of `C`, with `Held` held by `C2`. No model holds `Box2`. Read with "the model" = `C`, the docs make `Box2` a fact, so the parameter and what it holds (`Held`) would be free. The graph counts both. The doc comment of `parameters` and the comment of the positive test already say "reaches … no type that a model of the component/child holds". Only the key comment and the skill say "holds". The graph counts more than the docs say, so the gap hides nothing. | In both places, write "a parameter that is a fact (below), where no type that it reaches is held by a model of the child, but an enum with no field". Or define the fact of a parameter with "a model of the child" in place of "the model". Optionally, add a `Box2`-style case to the negative test. |

## Method

I read the diff of `387c08ba`, and at that commit `delegations.rs`, `delegations_tests.rs`, `queries.rs`
(`methods`, `signature`, `queries`), `facts.rs` (`fact`, `path`, `value`), `is_view` in `tea.rs`,
the changed comment of `graph_core_cross_edges` and step 4 of the skill. I checked the commit
message with `.githooks/commit-msg`, checked the widths of the added lines and the version rule,
and compared the log of the full check with the time of the commit and the state of the worktree.
I made no copy and ran no build.
