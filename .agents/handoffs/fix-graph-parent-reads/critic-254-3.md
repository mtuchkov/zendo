# Critic review of 7e2a0267 (#254, part 1: round 3)

Verdict: **REJECT**. N2 and N3 are fixed. N1 is fixed for every untyped form. Two forms of the
same kind are left: a `let` with a type annotation that binds a parameter name again to that same
parameter (M1, medium), and a struct expression of a model of another component (L1, low). Both
counted on `main` and count no more. M1 is the N1 form with an annotation added, so it can lower
`graph_foreign_reads` without any change of design, and the skill does not name it. The fix is a
few lines.

## What I checked

- **Commit.** `git show 7e2a0267`, plus `reads.rs`, `scopes.rs` and `bindings.rs` at that
  commit. `.githooks/commit-msg` accepts the message. It has no AI attribution. The version stays
  `0.165.118`, which is allowed for a change of tests only, as in round 2. `reads.rs` has 232 lines
  and `scopes.rs` has 88. Every function is under 70 lines.
- **Log** `/tmp/s4-check-254c.log`: 4921 tests passed and 15 were skipped. Doc tests, the format
  check and all baseline checks passed, with exit code 0. The log has no clippy lines, so I ran
  `cargo clippy --test governance -- -D warnings` on a clean copy of 7e2a0267. It was clean.
- **Dump of the real graph.** On a copy (`/tmp/critic-254c`, now removed), I dumped every `reads`
  edge with the place where it was first seen. Then I traced each of the 19 new `reads` lines of
  `tests/app-graph.dot` to its source:
  - 18 come from a local bound to a struct expression: `Hit` (`find/file.rs:19`), `Scanned` and
    through it `Scan` (`tree_git.rs:42`), `Sources` (`trust.rs:116`), `Args`, `Answer`, `Wake`,
    `Going`, `UserConfig`, `Parts`, `Reader`, `Rendered` (as `Inked`), `Renderer`, `md::Scan`,
    `Table` and `Rows`.
  - One comes from a `match` arm that binds a bare name: `match key { k if … => … k.first }`
    (`keys/seq.rs:93`).

  All 19 are real reads. The four that are foreign (`Hit`, `Scan`, `Scanned`, `Sources`) account
  for the rise `graph_foreign_reads` 349 → 353. `Context.locks` comes back through
  `let context = Context { .. }` (`driver.rs:85`), and `BlockView.*` through
  `let v = &BlockView { ..*v }`.
- **Probes on the copy**, with a model `core::b::B` (it has `update`) used from `core::app`:

  | Code in `fn f(b: &mut B)` | Read |
  |---|---|
  | `let b = &mut *b; b.set()`, `let b = b;`, `let c = (b);`, `let mut c = b;`, `let ref c = *b;` | yes |
  | `match b { c => c.set() }`, `if let c = b { c.set() }`, `{ let c = b; c.set() }` | yes |
  | `{ let b = n; } b.set()` (the outer `b` comes back) | yes |
  | `let c = &mut *b; c.n` | yes (`B.n`) |
  | `let b = x; b.set()` (`x` unknown) | no (right) |
  | `let b: &mut B = &mut *b; b.set()`, `let b: &mut B = b; b.n == 1`, `let c: &mut B = b; c.set()` | **no** |
  | `let b = B { ..*b }; b.set()`; `let c = B { n: 1 }; c.set()` (no parameter) | **no** |
  | `fn f(c: B) { c.set() }` (for comparison) | yes |

- **Main.** On `main` (`edges.rs`, `visit_local` at 4287776c), a `let` never removes a name from
  `params` or `foreign`. So every row marked **no** that rebinds `b` gave a read on `main`.

## Round-2 findings

| # | Outcome | Notes |
|---|---------|-------|
| N1 | fixed, incomplete | `Reads::alias` gives a name bound to a bare name, through `&`, `&mut`, `*` or parentheses, the `params`, `foreign` and `bound` entries of that name. `a_name_bound_to_a_known_name_keeps_its_type` tests the forms of the critic, and the probes above confirm them, also through `match` and `if let`. The parameter is still hidden when the pattern has a type annotation (M1). It also loses its `foreign` flag when the value is a struct expression of a model of another component (L1). |
| N2 | fixed | The skill (§11) and the module doc of `bindings.rs` now say that the value of a function call is not seen, and that a `let` which binds a parameter name again to such a value hides the parameter. A struct expression now types its name (`Patterns` suggestion taken, in `scopes.rs`). The docs speak of a `let` only (see L2). |
| N3 | fixed (as far as possible) | 5f73738b keeps its message. The Motivation of 7e2a0267 names the member names that left the cohesion tables and both causes. The branch is not pushed (`git branch -r --contains 5f73738b` is empty), so a squash before the push would still be cleaner. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| M1 | `tests/governance/app_graph/scopes.rs` `alias`, first `let … else` (only `syn::Pat::Ident`) | medium | Decision of 2026-12-18 and the baseline comments: no hidden read. Skill §11: each form that hides an edge must be named | When a `let` with a type annotation binds a parameter name again to that parameter, the parameter is hidden. `fn f(b: &mut B) { let b: &mut B = &mut *b; b.set() }` gives no read, and neither does `let b: &mut B = b; b.n` on a plain parameter (probe). Both read on `main`. `Pat::Type` misses `alias`, goes through `Patterns::bind`, and `named` gives a parameter no type, so `hide` drops it. The skill names "the type that `let x: T` annotates" as unseen. It says nothing about such a `let` hiding the parameter, because the annotation is not "such a value". This is N1 with an annotation added, and it lowers `graph_foreign_reads` and `graph_core_cross_edges` in the same way. | In `alias`, look through `syn::Pat::Type` to its `syn::Pat::Ident`: the value is still the name. Add `let b: &mut crate::core::b::B = &mut *b; b.set()` to the cases of `a_name_bound_to_a_known_name_keeps_its_type` that still read. |
| L1 | `scopes.rs` `alias`, arm `syn::Expr::Struct` (`(Some(n), false, None)`) | low | Same rules as M1. The new docs (scopes.rs, bindings.rs, skill §11, commit message) say "as a parameter of that type does" | A name bound to a struct expression never gets the `foreign` flag. If the struct is a model of another component, method calls through the name give no read, but through a parameter of that type they do. `fn f(b: &mut B) { let b = B { ..*b }; b.set() }` read on `main` and reads no more. Rare in practice, and no key item depends on it. | Set the flag as `Edges::foreign` does: `models.contains(&n)` and a component different from the one of `self.module`. Move that rule to a free function that both can call. Add a test case. Otherwise, narrow the docs to "a field read reads it" and name the gap. |
| L2 | Commit message of 7e2a0267 (Modifications, Result); `bindings.rs` module doc; skill §11 | low | Commits: the message says what the change does; the skill must describe what the graph sees | The alias rule is not limited to a `let`. `bind` also serves `match` arms, `if let` and `while let`, so an arm of a bare name now takes the type of the scrutinee. This gives the new edge `keys::seq::fn → KeySeq` (`keys/seq.rs:93`), which the message does not name. The Result also leaves out `Context.locks` coming back (`driver.rs:85`) and the new reads inside a module (`Args`, `Answer`, `Wake`, `Going`, `Parts`, `Reader`, `Table`, `Rows`, `Scan`). | In the docs, write "a `let`, an arm or an `if let` whose pattern is a bare name". Name the extra edges in the message when the commits are squashed, or in the PR text that explains the rise of #254. |
| L3 | `reads.rs` `bare` (now also strips `*`), used by `named` | low | Commits; Tests (each behavior has a test) | Stripping the deref changes `named` too, beyond `alias`. Patterns now see the type behind `*d` of a bound name or a field chain (`let x: T = *d;`, `match (*a, *b) { (x, y) => … }`, `match *app.f { y => … }`). The reads are true. No edge in this diff comes from it (all 19 are traced above). But the message mentions the deref only for `alias`, and no test covers it in `named`. | Mention it in the message. Add a case to a test of `bindings_tests.rs`, for example `let s: Selection = *d;` for a bound `d`. |

## Scope note

Typing a struct expression goes past "the names that patterns bind". It still corrects the
measure toward its true value, which is the goal of #254 ("a change can lower
`graph_foreign_reads` … without a change of the design"), and round 2 suggested it. The rise
349 → 353 needs a line in the PR text of #254, as the issue asks for each key that rises.
