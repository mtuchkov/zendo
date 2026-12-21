# Critic review of 497155ea (#254, part 1: round 5)

Verdict: **ACCEPT**. F1, F2 and F3 of round 4 are fixed. Each of the seven new foreign reads is a
real read in `src/`. Every read that the commit adds to the graph of `src/` comes from a typed
closure parameter or an annotated `let`, and the one read that it removes was a false read. I
found four new low findings and no medium or high one. None of them changes a number today.

## What I checked

- **Commit.** `git show 497155ea`, plus `scopes.rs`, `reads.rs`, `bindings.rs` and `edges.rs` at
  that commit. `.githooks/commit-msg` accepts the message. The author is the user. There is no
  AI attribution and no `Co-Authored-By` line. The version stays `0.165.118`, as in round 4.
  `scopes.rs` has 128 lines, and its functions are short and flat.
- **Log** `/tmp/s4-check-254e.log`: 4922 tests passed and 15 were skipped. The doc tests, the
  format check and every baseline check passed. The log does not show a clippy run, so I ran
  `cargo clippy --test governance -- -D warnings` on a clean copy of 497155ea. It was clean.
  `cargo nextest run --test governance app_graph` on the copy: 70 passed.
- **Every read, before and after.** I made two copies, one of 7425d368 and one of 497155ea, and
  added the same `eprintln!` of each `(file, line, from, to.member)` to `Builder::body`. Then I
  diffed the reads of `src/` from the two full-graph runs:
  - 7425d368 has 14012 distinct reads and 497155ea has 14112. The commit adds 100 reads of
    `src/` and removes 1.
  - Each added read is a field read or a method call through a closure parameter under a type
    annotation (`|p: &PostState|`, `|t: &&Tabs|`, `|font: &'a Font<'a>|`, …) or through an
    annotated `let` (`let file: File = toml::from_str(…)?;` in `tea_demo/core/board/saved.rs:44`).
    I read each source line.
  - The removed read is `src/text/editor/save.rs:173`, `let old: &str = &self.history.logged;
    … old.len()`. Before this commit it was recorded as `text::shared::Shared.len`. `Shared` has
    a field `len` and no method `len`, and `old` is a `&str` after the deref coercion, so that
    read was false. It leaves no trace in the report, because `Shared.len` stays in the tables
    from other reads.
- **The seven new foreign reads** (all real, all typed closure parameters):

  | Edge | Source | Read |
  |---|---|---|
  | `board::tools_posts::fn → …::events::Post` | `board/tools_posts.rs:150` | `p.post.repo`, `p: &PostState` |
  | `core::app::note_tabs::fn → core::tabs::Tabs` | `core/app/note_tabs.rs:137` | `t.active()`, `t: &&Tabs`: a method of a model of another component (a grandchild of the root) |
  | `core::docs::large::owner::Large → text::windows::Windows` | `core/docs/large/owner.rs:165` | `scanned.windows.held()`, `.first_reads()` in `impl Large` |
  | `core::link_open::LinkAsk → text::link_ref::Found` | `core/link_open.rs:269` | `f.start`, `f.end` in `impl LinkAsk` |
  | `core::pointer::Gesture → text::select::Selection` | `core/pointer.rs:156` | `s.region` in `impl Gesture` |
  | `lsp::detect::fn → …::entry::Language` | `lsp/detect.rs:65` | `l.name`, `l: &&Language` |
  | `lsp::tokens::fn → …::values::Token` | `lsp/tokens.rs:57-58` | `t.kind`, `t.modifiers` |

  The message is right that the full graph gains 40 edges `reads` and loses none, and that the
  cohesion tables gain member names and lose none. I checked the second claim with a word diff
  of `app-graph.md`.
- **Mutations and probes** on the copy:

  | Change or code | Result |
  |---|---|
  | `annotated` without the arm that keeps a known value of the annotated type | all 70 tests pass, and the reads of `src/` do not change (see N2) |
  | `let c: &_ = &s; c.at(1) + c.region`, where `s` is bound by a variant to `Selection` | no read (see N1). At 7425d368 both reads show |
  | `fn f(b: &mut B) { let c: &mut _ = b; c.set() }` in `core::app` | no read. `let c = &mut *b; c.set()` reads `B` |
  | `let c: &Selection = &s; c.at(1)`, with `s` bound to `Selection` | `Selection.at` (right) |
  | `let (c, _): (&Far, u8) = (&s, 0); c.region`, with `s` bound to `Selection` | `Selection.region`: a false read (see N3) |

## Round-4 findings

| # | Outcome | Notes |
|---|---------|-------|
| F1 | fixed | `alias` passes a bare name under `Pat::Type` to `annotated`, which resolves the annotated type with `inner_path` and `resolve`, the same calls that the parameters use. It takes the annotated node and the rule of a model of another component (`typed` → `edges::foreign`). It keeps what the graph knows of the value only when that value has the same node. The probe of round 4 (`let c: &Far = s;` with `s: &Selection`) is the first case of `an_annotation_gives_the_name_its_type`, and a bound name is the second case. Because `alias` comes before `Patterns::bind`, the path through the `Pat::Type` arm of `Patterns::bind` that round 4 named is closed for bare names too. A pattern that is no bare name keeps the old behaviour (N3). |
| F2 | fixed | The Motivation of 497155ea corrects the Result of 7425d368 and names `src/runtime/exit.rs:44`. |
| F3 | fixed | `while let` is now named in the module doc of `bindings.rs`, in the module doc and the `alias` doc of `scopes.rs`, and in skill §11. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| N1 | `tests/governance/app_graph/scopes.rs` `annotated`, arm `(None, _)` | low | Baseline comments and the brief: no hidden read | An annotation whose type has no path, such as `_`, `&_` or `&mut _` (`inner_path` gives `None` for `Type::Infer`), hides the name, even when the graph knows the value. `let c: &_ = &s; c.region` and `let c: &mut _ = b; c.set()`, with `b` a model of another component, gave reads at 7425d368 and give none now. This commit makes this way to hide a read. `src/` has no annotation of a bare name with `_` today (grep), so no number changes. | When the annotated type is `_` under references (or `inner_path` is `None` because of `Type::Infer`), keep the value: `value.unwrap_or((None, false, None))`. Hide only for a type that names something the graph does not know (`&str`, `&dyn T`). Add the two probes as test cases. |
| N2 | `tests/governance/app_graph/bindings_tests.rs` `an_annotation_gives_the_name_its_type` | low | AGENTS.md Tests (test-driven: a test fails without the code) | No test covers the arm `(Some(n), Some(k)) if k.0 == Some(n) \|\| k.2 == Some(n) => k`. With the arm removed, all 70 `app_graph` tests pass, and the reads of `src/` do not change. Without the arm, `let d: &Docs = &app.docs; d.view()` or a same-type annotation of a bound name would turn into a parameter, and its method calls would no longer read. The third test case uses a field read, which reads in both states. | Add a case of a method call through a same-type annotation of a bound name, e.g. `let crate::core::a::Cmd::Read(s) = ask else { return 0 }; let c: &crate::text::Selection = &s; c.at(1)` → `text::Selection.at`. |
| N3 | `tests/governance/app_graph/bindings.rs` `Patterns::bind`, arm `syn::Pat::Type` | low | Baseline comments: no false read | Under an annotated pattern that is no bare name, the names still take the type of the value. With a deref coercion inside a tuple (a coercion site that passes the coercion on), `let (c, _): (&Far, u8) = (&s, 0); c.region` records `Selection.region`. That is a false read, and the real read of `Far` is hidden. The docs say only that the graph "does not see" such an annotation, which reads as hiding, not as a false read. The tuple annotations in `src/` (`background.rs:184`, `responsiveness/mod.rs:146`, …) bind method-call values, so no number changes. This is what is left of F1 for patterns that are no bare name. | In `Patterns::bind`, for `Pat::Type` whose pattern is no bare name, bind with `Value::Unknown` (hide) in place of `value`. Or say in the three docs that such a name keeps the type of the value. |
| N4 | `.skills/tea-component/SKILL.md` §11, the line "parameter, the name holds the annotated type, as a parameter does. Bind the value with a `let`, a `match`" | low | The skill must describe what the graph sees | (a) §11 lists the forms that hide a read, but it does not say that an annotation that names no type of the code (`&str`, `&dyn T`, `_`) hides the name. `scopes.rs` says this, but a critic who reads only the skill does not see it. (b) "as a parameter does" is not exact for a same-type annotation of a bound name, which keeps the bound state, where a method call reads. (c) The line has 107 characters, while the paragraph wraps at 100. | Add "an annotation that names no type of the code hides the name" (and N1's `_` once fixed), write "holds the annotated type, or keeps what the graph knows of a value of that type", and wrap the line. |

Observation, not a finding: the message does not mention the false read that the commit removes
at `src/text/editor/save.rs:173` (`old.len()` on `let old: &str = &self.history.logged;`). The
report and the numbers are unaffected, but the PR text of #254 may list it as a false read that
the annotation rule removes.
