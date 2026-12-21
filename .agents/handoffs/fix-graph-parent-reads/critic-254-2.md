# Critic review of 5f73738b (#254, part 1: round 2)

Verdict: **REJECT**. Eight of the nine round-1 findings are fixed. Finding 4 is fixed as far as it
can be. The fix of finding 1 brings a new way to hide a read: a `let` that binds the name of a
parameter of the model of another component again now hides that parameter, and the skill does not
name this blind spot (new finding N1). The fix is small. No key item depends on it today.

## What I checked

- **Commit.** `git show 5f73738b`, and the code of `reads.rs`, `bindings.rs` and `shapes.rs` at
  that commit. Commit header and body follow the git-commit skill. No AI attribution. The version is
  unchanged (`0.165.118`); `VERSION.md` line 22 allows this for a change of tests only.
- **Log** `/tmp/s4-check-254b.log`: 4920 tests passed and 15 were skipped; doc tests, format check
  and all baseline checks passed; exit 0.
- **Report diff** `a5345282..5f73738b` of `tests/app-graph.md` and `tests/app-graph.dot`. No key
  number and no key item changes. The dot file loses two `reads` edges and gains three:
  - Lost: `setup::doctor::{off,upgrade}::fn → setup::doctor::Out`. Both were false. They came from
    the closures `|o| o.origin` (`off.rs:44`) and `|o| o.stdout` (`upgrade.rs:214`), whose `o`
    used to take the type of the parameter `o: &mut Out`.
  - Gained: `CodexTrust → Start` (`codex_trust.rs:312`, `|Start { n, prompt }|`),
    `Tree → Change` (`tree/changes.rs:90`, `|Change { rel, kind }|`) and
    `overlays::fn → Layer` (`overlays.rs:136`, `for &super::Layer { overlay, area: r } in`). All
    three are real reads through struct patterns in closures and `for` loops.
- **Member names of the cohesion tables** (not keys). Removed: `Outgoing.*`, `Ask.done`,
  `BlockView.*`, `Context.locks/copy_tools`, `Paths.repo_notes/root`, `Out.origin/problem/stdout`.
  Some were false reads through closure parameters. Others were true reads that the new hiding
  drops, because a `let` binds the name of a parameter again to a value that keeps its type:
  - `transcript.rs:214`: `let out = numbered(threads, out)`;
  - `read_window.rs:149`: `let v = &BlockView { ..*v }`;
  - `executor.rs:73`: `let context = Arc::new(context)`;
  - `setup.rs:48`: `let paths = &saved`.

  See N1 and N2.
- **Probes on a copy** (`/tmp/critic-254b`, now removed). I added two probe tests and ran
  `cargo nextest run --test governance probe_critic`:
  - `fn f(b: &mut core::b::B) { b.set() }` in `core::app` gives the foreign read `core::b::B`.
  - `let b = &mut *b; b.set()` and `let b = b; b.set()` give **no** read. At `a5345282`, `take`
    left `foreign` and `params` unchanged, so these forms counted.
  - A closure `|b| …` before `b.set()` hides `b` only inside the closure, and the read after it
    counts.
  - `let s = g(s); s.region` and `let s = Selection { ..s }; s.region` give no read.
  - `v.iter().map(|s| *s)` and then `s.region` reads.
  - A closure with a `match` on a known variant reads, and so does a closure parameter
    `|Cmd::Read(s)|`.
  - `else if let` after an `if let` that hides `s` gives the outer `s` back.
- **Size and form.** `reads.rs` has 252 lines and `shapes.rs` 71. Every function is under 70
  lines, and the new visitors are flat. The new baseline comment wraps at 100 columns. Longer lines
  in the baseline and the skill were there before.

## Round-1 findings

| # | Outcome | Notes |
|---|---------|-------|
| 1 | fixed, with a regression | `hide` now removes each name of a scope from `params` and `foreign`, and `scoped` saves and restores all three maps. The `if let`, `match`, `let … else`, `for` and closure cases are tested (`an_untyped_name_hides_an_outer_name_and_a_parameter`), and so is the outer name coming back after the scope. The same hiding also applies to a plain `let` in a block, which round 1 did not ask about. That creates N1. |
| 2 | fixed | `visit_expr_closure` and `visit_expr_for_loop` are scoped. The iterator of a `for` is visited outside the scope. Struct and tuple-struct patterns in closures and loops read their fields (test added). Two real reads come from this (see above). |
| 3 | fixed | The skill now advises a `let`, `match` or `if let` with a known pattern. It also says that a typed parameter makes only its field reads visible. |
| 4 | fixed (as far as possible) | `a5345282` keeps its wrong `Result:` line. The Motivation of `5f73738b` states the correction. The branch is not pushed (`git branch -r --contains a5345282` is empty), so an amend or squash before the push is still possible and would be cleaner. |
| 5 | fixed | The paragraph of `graph_foreign_reads` wraps at 100 columns. |
| 6 | fixed | The baseline comment, the skill and the module doc all say "a pattern of a struct … a pattern of a variant reads nothing of its enum". |
| 7 | fixed | The skill lists the blind spots of the module doc: `use Enum::*`, function-parameter patterns, `let x: T`, the value of a method call or of an `if`, and a block. |
| 8 | fixed | `shapes.rs` holds the one table, and `Builder::fields` comes from `Shapes::of_structs`. The old `kind == Struct` filter is gone. Structs and enums share one namespace, so in practice the table is the same, and the report confirms it (no unexplained change). |
| 9 | fixed | `subpatterns_or_patterns_rests_and_guards_type_their_names` covers `@`, agreeing and differing or-patterns, `(x, .., y)` and a guard. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| N1 | `tests/governance/app_graph/reads.rs` `hide` (called from `visit_local` through `bind` and `take`) | medium | Decision of 2026-12-18 and the baseline comments: no hidden read. Skill §11: a critic rejects a lower count from code that hides an edge, so the skill must name each such form | When a `let` binds the name of a parameter again, the parameter is now removed from `foreign` and `params`, also when the value is that parameter itself. `fn f(b: &mut B) { let b = &mut *b; b.set() }` (or `let b = b;`) gave a foreign read at `a5345282` and on `main`, and gives none now (probe). Someone can lower `graph_foreign_reads` or `graph_core_cross_edges` this way without a change of design. Neither the skill nor the module doc names this form. No key item depends on it today. | In `bind`, when the value is a bare parameter (a name, through `&`, `&mut`, `*` or parentheses), give the new name the entry of that parameter in `params` and `foreign` instead of hiding it. Add both forms to `an_untyped_name_hides_an_outer_name_and_a_parameter` as cases that still read. |
| N2 | `.skills/tea-component/SKILL.md` §11, first bullet; `bindings.rs` module doc | low | The skill must describe what the graph sees | Once a `let` binds a parameter name to a value of unknown type, the graph drops the reads of that name. This is right, but the docs do not say so. The listed blind spots name "the value of a method call or of an `if`", but not the value of a function call (`let out = numbered(threads, out)`) or of a struct expression (`let v = &BlockView { ..*v }`). The report already lost true member reads through these forms (`Outgoing.*`, `BlockView.*`, `Context.*`, `Paths.repo_notes/root`). | Add to the bullet and to the module doc: "a `let` that binds the name of a parameter again to a value that the graph does not know (the value of a function call, of a struct expression) hides the parameter". Optionally, type a struct expression `T { .. }` as `Node(T)` in `Patterns::value`. |
| N3 | Commit message of 5f73738b, "Modifications:" last item | low | Commits: the message says what the change does | It says that only "two false reads of `setup::doctor::Out` go, and three reads inside a component come". It does not mention that about 20 member names drop from the cohesion tables of `tests/app-graph.md`, and some of them are true reads (see N2). | Name the drop of the member names and its two causes: closure parameters (correct) and a `let` that binds a parameter name again (N1, N2). Amend before the push. |
