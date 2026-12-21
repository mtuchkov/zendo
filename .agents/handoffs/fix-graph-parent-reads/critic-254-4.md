# Critic review of 7425d368 (#254, part 1: round 4)

Verdict: **ACCEPT**. M1, L1, L2 and L3 are fixed, and a test covers each fix: a mutation that
undoes a fix makes `a_name_bound_to_a_known_name_keeps_its_type` fail. The full graph, the summary
and the numbers do not change, as the commit says. I found three new low findings and no medium
or high one. None of them changes a number today.

## What I checked

- **Commit.** `git show 7425d368`, plus `scopes.rs`, `reads.rs`, `bindings.rs` and `edges.rs` at
  that commit. `.githooks/commit-msg` accepts the message. It has no AI attribution and no
  `Co-Authored-By` line. The version stays `0.165.118`: VERSION.md does not allow a change
  outside a release commit. `scopes.rs` has 97 lines.
- **Log** `/tmp/s4-check-254d.log`: 4921 tests passed and 15 were skipped. The doc tests, the
  format check and every baseline check passed, with exit 0. The log does not show a clippy run,
  so I ran `cargo clippy --test governance -- -D warnings` on a clean copy of 7425d368. It was
  clean. `cargo nextest run --test governance app_graph` on the copy: 69 passed.
- **Full graph.** No test compares `tests/app-graph.dot`, so I checked the "no edge changes"
  claim by hand. On the copy I ran `ZENDO_UPDATE_GRAPH=1`: `app-graph.dot` and `app-graph.md` came
  out byte for byte equal to the committed files. Then I undid both changes of `scopes.rs` (the
  `Pat::Type` arm and the `foreign(n)` flag) and ran it again. The files were still equal. This
  commit therefore moves no edge, no member and no number.
- **Mutations** (each one alone, on `app_graph::bindings_tests`):

  | Mutation | Result |
  |---|---|
  | `ident` without the `Pat::Type` arm (M1 undone) | `a_name_bound_to_a_known_name_keeps_its_type` fails |
  | struct arm with `false` in place of `foreign(n)` (L1 undone) | fails |
  | `named` with a `bare` that keeps `*` (L3 undone) | fails on `let (s, _) = (*d, 0); s.region`. The full-graph test still passes, which confirms that no edge of `src/` depends on it |

- **Probes** on the copy (a model `core::b::B` with `set`, `whole`, `update`):

  | Code | Read |
  |---|---|
  | `fn f() { let c = B {}; c.set() }` in `core::app` and in `core::a` | yes (foreign, as a parameter of type `B`) |
  | the same in `core::b` and in `core::shared::x` | no (right: same component / `shared`) |
  | `let mut c = B {}; c.update(m)` | no (right: COMP-7) |
  | `let c: B = B {}; c.whole(); c.set()` | yes |
  | `let b: &mut B = b; b.held.x`; `if let c = b { c.set() }`; `{ let b: u8 = 1; } b.set()` | yes |
  | `let b: &mut B = make(); b.set()` | no (the documented N2 form) |
  | `fn f(s: &Selection) { let c: &Cmd = s; c.region }` | `Selection.region` (see F1) |

## Round-3 findings

| # | Outcome | Notes |
|---|---------|-------|
| M1 | fixed | `ident` looks through `syn::Pat::Type` to the `PatIdent`. `subpat` is still checked. Two new test cases cover it: the annotated `let` of a model of another component (a method call reads) and the annotated `let` of a plain parameter (a field read reads, a method call does not). The mutation shows that the test catches the gap. |
| L1 | fixed | The rule of a model of another component is now the free function `edges::foreign`, the same code that `Builder::foreign` calls. `alias` calls it with `self.module`, the same `body.module` that the parameters use. The test case `let mut b = B { ..*b }; b.set()` covers it, and the probes confirm the component and `shared` rules. |
| L2 | fixed | `bindings.rs`, `scopes.rs` and skill §11 now say "a `let`, an arm or an `if let`… also under a type annotation" (but see F3). The Motivation of the message names the arm read `keys::seq::fn → KeySeq` (`keys/seq.rs:93`), `Context.locks` (`driver.rs:85`) and the reads inside one module. |
| L3 | fixed | The message names the `*` that `bare` strips for patterns. A test case `let (s, _) = (*d, 0); s.region` of a bound `d` covers `named`, and the mutation confirms it. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| F1 | `tests/governance/app_graph/scopes.rs` `alias` / `ident` (`Pat::Type` arm) | low | Baseline comments and the decision of 2026-12-18: no false read and no hidden read | Under an annotation, the alias keeps the type of the value and ignores the annotated type, also when the two differ. With a deref coercion (`let t: &Target = outer;`, `outer` a parameter of a type with `Deref<Target = Target>`), `t.f` is recorded as a read of `Outer.f`. That is a false member and a false edge, and the real read of `Target` is hidden. The probe `fn f(s: &Selection) { let c: &Cmd = s; c.region }` gives `Selection.region`. Before this commit, such a parameter was hidden, so there was no read. For a bound name the same has been true since a5345282, through the `Pat::Type` arm of `Patterns::bind`. `src/` has five `Deref` impls (`Field`, `SharedLog`, `Shared`, `Opened`, `Driver`). The full graph shows that no code has the form now. | In `alias`, when the annotated type resolves to a node (`inner_path` + `resolve`) that differs from the known node, decline the alias, or take the annotated node. Add the probe above as a test case. |
| F2 | Commit message of 7425d368, Result | low | Commits: the message says what the change does | The Result says that the forms "occur in no code of `src/`". `src/runtime/exit.rs:44` `let shared: &Executor = executor;` is the M1 form: an annotated `let` of a parameter. It moves no edge only because nothing reads through `shared`. The conclusion (no change) is true, but the reason given is not. | At the squash or in the PR text of #254, write "occur in `src/` only where no read goes through the name (`exit.rs:44`)". |
| F3 | `bindings.rs` module doc, `scopes.rs` module doc and `alias` doc, skill §11 | low | The skill must describe what the graph sees | The docs list "a `let`, an arm or an `if let`". `visit_expr_let` also serves `while let`, so `while let c = b { … }` aliases too. The comment of the test in `bindings_tests.rs` names `while let`, but the docs do not. | Write "an `if let` or a `while let`" in the three places. |

Observation, not a finding: `tests/governance/app_graph/edges.rs` grows from 502 to 508 lines.
`tests/code_size.rs` checks only `src/`, and the file was over 300 lines before this part.
