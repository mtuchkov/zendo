# Critic review of a5345282 (#254, part 1: the names that a pattern binds)

Verdict: **REJECT**. The numbers are right. The scope handling does not do what its comments and
the commit say (findings 1 and 2), and the skill points to a form that hides reads (finding 3).
Each fix is small. A probe run showed that the fixes for 1 and 2 leave every item of every key
unchanged, so the baseline stays as committed.

## What I checked

- **Key items, parent against commit.** I diffed "Items of the keys" of `tests/app-graph.md` for
  `graph_cross_edges`, `graph_core_cross_edges`, `graph_foreign_reads`,
  `tea_edges_past_the_parent` and `graph_split_structs`. No item goes away. Items are only added,
  or gain the kind `reads`: +7, +8, +41, +1 and 0. No number drops, so the change hides no read.
- **New edges against `src/`.** I spot-checked about a dozen; each is a real read:
  - `cmd_order.rs`: `cmd @ docs::Cmd::Conflicts(_) => cmd.backup_in_order()`.
  - `task.rs`: `Cmd::Docs(cmd) => cmd.task()` and `Cmd::Large(command) => command.cancel_key()`.
  - `files_apply.rs`: the guard `docs::Out::Do(cmd) if cmd.with_root()`.
  - `files_open.rs`: `cmd.see_from(..)` after `if let (Cmd::Docs(cmd), Some(opening))`.
  - `jumps.rs`: `went.gone` and `went.to` after `let TabsOut::Went(went) = … else`. This is the +1
    of `tea_edges_past_the_parent`, a real read of a type past the parent.
  - `runtime/guard.rs`: `op.clone()`, `ask.key` and `command.failed(..)` on bound payloads.
  - `runtime/perform_backup.rs`: `let Found::Both(Versions { file, backup }) = found`.
- **Rule of the keys.** The keys free the has and uses edges into a child's `Msg`, `Cmd` and `Out`,
  not reads. The new reads of methods on a child's `Cmd` (app → `docs::Cmd`, docs →
  `library::msg::Cmd`) therefore count by the text of the keys. These methods are not on the model
  of the child, so the query rule does not free them.
- **Free cases.** `a_pattern_keeps_the_free_reads_free` covers three cases that stay free: a payload
  of a component's own `Msg`, a match on a child's enum variant, and a direct child's query through
  a bound name. It also checks that a read of a child's public field through a bound name counts.
- **Out struct patterns.** `src/core` has no struct `Out`, so no current item comes from a struct
  pattern on what a child sends up. A struct pattern reads each field that it binds, as `x.field`
  does. A pattern of an enum variant reads nothing of the enum, which matches the fact that
  `x.field` cannot reach a variant field.
- **Probes on a copy** (`/tmp/critic-254a`, now removed). I added six probe tests and ran
  `cargo nextest run --test governance app_graph`, then patched `reads.rs` in the copy (hid
  parameters, closure parameters and `for` patterns) and rewrote the report with
  `ZENDO_UPDATE_GRAPH=1`. The key items did not change. Only member names in the cohesion tables
  changed: the copy dropped stale ones such as `BlockView.code/src/text`, `Outgoing.*`,
  `Context.locks` and `Out.stdout`, and gained `Layer.area` and `Change.kind`.
- **Log** `/tmp/s4-check-254.log`: clippy passed, 4918 tests passed, doc tests, format and
  baseline checks passed, exit 0.
- **Size.** `bindings.rs` has 296 lines and `reads.rs` 223. Every function is under 70 lines, and
  the control flow is flat: `match` dispatch and iterators. No AI attribution in the commit. The
  header is under 72 characters. The version is unchanged, which `VERSION.md` (ADR 0041) requires.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | `tests/governance/app_graph/reads.rs` `take`, `chain` | medium | The decision of 2026-12-18: no rise for another reason. The comment "a name that the graph cannot type hides the name of an outer scope" | An untyped pattern name hides only a name in `bound`, not a parameter: `chain` falls back to `params`, and `visit_expr_method_call` falls back to `foreign`. The probe `fn f(s: Selection, o: Option<usize>) { if let Some(s) = o { s.region } }` gives the false read `Selection.region`. The fallback existed before for `let`, but this commit adds the `if let` and `match` scopes and claims they hide outer names. No key item depends on it today (probe), but a future change can raise a count with no real read. | In `take`, also remove each bound name from `params` and `foreign`, and have `scoped` save and restore them, or keep a set of hidden names that `chain` checks before `params`. Add a case to `a_bound_name_holds_its_type_only_in_its_scope`. |
| 2 | `reads.rs` (no `visit_expr_closure` or `visit_expr_for_loop`) | medium | Same as 1 | A closure parameter or a `for` pattern does not hide an outer bound name. More names are bound now (`let … else`, typed `let` patterns), so this gap is wider than before. Probes `let Cmd::Read(s) = ask else {..}; for s in v { s.len(); }` and `v.iter().map(\|s\| s.len())` both give the false read `Selection.len`. No key item today (probe). | Add `visit_expr_closure` (scoped: bind each input pattern with `Value::Unknown`, then visit the body) and `visit_expr_for_loop` (visit the iterator outside the scope, then a scoped bind of the pattern with `Unknown` and the body). This also gives struct patterns in closure parameters their reads. Add both forms to the scope test. |
| 3 | `.skills/tea-component/SKILL.md` §11, first blind-spot bullet | medium | The skill must describe what the graph sees. A critic rejects a lower count from code that hides an edge | The bullet still says "Give the value to a function with a typed parameter, and read it there". A method call on a parameter is no read unless its type is a model of another component. A method call on a pattern-bound name is a read. Probe: `fn f(s: Selection) { s.at(1) }` gives no read, and the same call after `let Cmd::Read(s) = ask else …` reads `Selection.at`. Following the advice for `Cmd::Docs(cmd) => cmd.task()` (moving the call into `fn t(c: &docs::Cmd)`) would lower `graph_foreign_reads` and `graph_core_cross_edges` with no change of design. | Recommend a `let` (or `match`, `if let`) with a pattern of a known variant or struct, which the graph now sees in full. Or state that a typed parameter makes only field reads visible. Optionally name the parameter case as a blind spot of its own. |
| 4 | Commit message, "Result:" | low | Commits: the message says what the change does | "A read through a name that a pattern binds counts as the same read through a typed parameter does" is true for field reads, not for method calls (see 3). The doc comment of `Reads::named` states the real rule correctly. | Reword, for example: "counts as the same read through a field chain does". Amend before the push. |
| 5 | `tests/graph-baseline.toml` line 45 | low | Format of the file (the other comment lines wrap at 100) | The new sentence makes one comment line 160 characters long. | Re-wrap the paragraph of `graph_foreign_reads` at 100 columns. |
| 6 | `tests/graph-baseline.toml` (comment of `graph_foreign_reads`) and the skill | low | The comment of a key says what the code counts | "a struct pattern reads each field that it binds" can be read as syn's `Pat::Struct`, which also matches enum struct variants. The code reads only for a struct, never for a variant (`Patterns::shape` gives no owner for `Kind::Enum`). | Write "a pattern of a struct reads each field that it binds, as `x.field` does; a pattern of a variant reads nothing of its enum". |
| 7 | `.skills/tea-component/SKILL.md` §11 compared with `bindings.rs` module doc | low | The skill lists what hides an edge | The module doc names more blind spots than the skill: the type that `let x: T` annotates, the value of an `if`, and a block that does more than give a value. The skill names only closure, `for`, parameter patterns and `use Enum::*`. | Add the three forms to the skill bullet, or point it at the module doc. |
| 8 | `bindings.rs` `Shapes::of` / `fields_of` and `edges.rs` `Builder::fields` | low | Code: no duplicate logic | Both compute the node of each struct field type with `inner_path` and `resolve`. `Shapes` also covers enum variants. Two tables of the same fact can drift. | Build `Builder::fields` from `Shapes` (its entries with an empty variant name), or note why both are kept. |
| 9 | `bindings_tests.rs` | low | Tests: each new form has a test that fails without it | No test covers `@` subpatterns (used by the real edges in `cmd_order.rs` and `files_apply.rs`), or-patterns with agreeing or differing types, `..` placement in a tuple from a known tuple (`positions` with a known `len`), or a match guard that uses an arm's name. I probed `@` and `(x, .., y)`, and both work. | Add short cases for `@`, an or-pattern and a guard, and one for `(x, .., y)`. |
