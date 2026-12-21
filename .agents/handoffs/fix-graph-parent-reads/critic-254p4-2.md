# Critic review, round 2: #254 part 4, fixes of findings 1 and 2 (be70009f)

## Verdict

**ACCEPT.** Both round-1 findings are fixed. Without the guard, each case of the guard fails. Without
the empty `visit_visibility`, the visibility test fails. Dropping `crate` from the guard changes no
result. The skipped visibility paths hide no edge. No key can change, and the full check of the tree
(`/tmp/s4-check-254p4c.log`: 4942 of 4942 tests passed, with the exact counts of
`tests/graph-baseline.toml`) agrees. I found no new defect.

## Round-1 findings

### Finding 1: the keyword test only exercised `self`. Fixed.

I traced each case through `Index::resolve_seen` and `Index::absolute` with the guard removed.
`with_atomic` gives `atomic` with `pub use update::update;`, and `Index::of` registers every module
of the sources, so `atomic::update::deep` and `deeper` are modules.

- `self` from `atomic::update` goes to `absolute([atomic, update])`. The clamp gives depth 1 and
  `lookup([atomic], "update")`, which finds `atomic::update::fn` through the `use`. The test fails.
- `super` from `atomic::update::deep` (`up = 1`) goes to `absolute([atomic, update])`. Same result,
  and the test fails.
- `super::super` from `atomic::update::deep::deeper` (`up = 2`, `path[up..]` is empty) goes to
  `absolute([atomic, update])`. Same result, and the test fails.
- `the_receiver_self_gives_no_edge`: `self.x` is an `ExprPath` `[self]`. `Locals` only collects
  `PatIdent`s, so the receiver is not a local and the path is kept. The `"self"` arm comes before
  the one-name rule, so the path reaches `absolute([atomic, update])` and resolves to
  `atomic::update::fn`. `Builder::add` only drops an edge whose two ends are the same node. The
  edge would go from `Held` (a struct node) to the free node, so it is recorded and the test fails.
  It is an end-to-end test of the real false edge that round 1 named.

**`crate` removed from the guard: right.** `["crate"]` (and `["zendo"]`) goes to `absolute(&[])`.
There `depth` is `0.min(0)` and `path.get(0)` is `None`, so the result is `None` with or without
the guard. Nothing else reaches the guard with `crate` as the last name:

- `crate` is valid only as the first segment.
- `expand` only puts `crate` in front.
- `tea_test_paths::in_program` builds `crate::…` with at least the module after it, or `[crate]`
  alone, which gives `None`.
- A macro `$crate` gives `[crate, …]`.

The guard was dead code for `crate`, and the test comment now says why `crate` has no case.

### Finding 2: `pub(in path)` could resolve to a same-named item of the parent. Fixed.

- **The override covers the whole visibility.** `syn::Visibility` is `Public`, `Restricted` or
  `Inherited`. `VisRestricted` holds only tokens and `path`. The empty override skips exactly that
  path and nothing else.
- **The path always names a module.** A `pub(in …)` path must name an ancestor module, so it can
  never name a node, and no real edge is lost.
- **Every route to the resolver is covered:**
  - The default `visit_*` functions (`visit_field`, `visit_item_fn`, `visit_impl_item_const`,
    `visit_item_struct`, …) call `visit_visibility` apart from the type, expression and signature
    of the item. Their other paths are still collected.
  - Every `Paths` user goes through the override: `edges.rs` (fields, free items, impl constants,
    bodies), `tea.rs`, `tea_alone.rs`, `tea_flat.rs`, and `tea_paths.rs` (`paths_of` runs
    `visit_item` on whole runtime items, and signatures).
  - The other resolver callers resolve paths that cannot be a visibility. `delegations.rs` has its
    own `Paths`, which only overrides `visit_type_path`, and a visibility is a plain `syn::Path`.
    `bindings.rs` resolves pattern paths, `scopes.rs` struct expression paths, `returns.rs` return
    types and call paths, `facts.rs` types, and `type_marks.rs`, `shapes.rs` and `queries.rs` type
    and impl names.
- **No key can change.**
  - Before `dd8c7ea8`, a path made only of modules resolved to nothing: `depth == len`, so
    `path.get(depth)` was `None`. Visibility paths gave no edge then, and they give none now.
  - Between the two commits, a visibility path gave an edge only where the parent of its last
    module holds an item of that name. None of the `pub(in …)` targets in `src/` has one:
    `text::editor`, `core`, `core::board_link`, `core::app::chat_view`, and also `core::editor`,
    which round 1 did not list. I checked `src/text/mod.rs`, `src/lib.rs`, `src/core/mod.rs` and
    `src/core/app/mod.rs`.
- **The test fails without the override.** Both routes in `a_visibility_path_gives_no_edge`, the
  impl constant and the `fn inner` in the body of the method `f`, would give the same edge
  `S → a::fn`. The constant goes through `implementation` with `visit_impl_item_const`. The inner
  function goes through `body` with `visit_block`, then `visit_item_fn`, then `visit_visibility`.
  Each route resolves `absolute([a, b])` to `lookup([a], "b")`, which finds `pub fn b`. The two
  routes are not tested one at a time, but one override covers both, so the test fails when the
  override is removed.

## Other checks

- **Commit message:** `.githooks/commit-msg` passes. The header has 59 characters. The body has
  Motivation, Modifications and Result. It has no `Co-Authored-By` line and no AI attribution.
- **Version:** `Cargo.toml` does not change. The branch's `AGENTS.md` (ADR 0041) changes the
  version only in a release commit.
- **Tests:** they name COMP-2 and #254. They use in-memory fixtures with no files and no shared
  state, so they can run in parallel. `nodes_tests.rs` has 157 lines.
- **Code size:** `edges.rs` gains one function of no lines (496 lines with comments).
  `tests/governance/code_size.rs` checks only `src/`. `nodes.rs` keeps its size.
- **The commit's claim "no number of the baseline changes":** verified twice. By the analysis above,
  no counted edge can appear or disappear. The baseline holds exact counts and is unchanged, and the
  graph tests passed in `/tmp/s4-check-254p4c.log`.
- **How I checked:** by tracing the code. I did not build a copy: the traces are short and
  deterministic, and the three new tests show PASS in the log of the full check.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| – | – | – | – | No new finding. | – |
