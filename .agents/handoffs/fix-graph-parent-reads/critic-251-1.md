# Critic review 1 of issue #251 (common std macros in the app graph)

Reviewed: commit `5375052e` on `fix/graph-macro-reads` in `.worktrees/4` (`macros.rs`,
`macros_tests.rs`, the `visit_macro` of `edges.rs` (Paths, Locals), `reads.rs`, `lcom.rs`,
`origins.rs`, `tea_root_scan.rs`, `tests/graph-baseline.toml`, `tests/app-graph.md`,
`.skills/tea-component/SKILL.md`, `queries.rs`), against the issue, the brief and the report of the
implementer. Read-only: no build, no test run.

## Verdict

**Accept**, with three low findings (F1 to F3). The parse of each form is right, every sampled
item is a real read or use inside a std macro, the five LCOM4 joins are real, and nothing is
counted twice.

## (1) Parsing of each form

- Format string (`inline_names`): `{name}`, `{name:?}`, `{name:>w$.p$}` give the name and the
  width/precision names; `{0}`, `{}`, `{:1$}`, `{:.*}` give none (`is_name` rejects digits, `*`
  and empty); `{{` is skipped and `}}` is never scanned, so text in `{{…}}` gives nothing;
  `{{{x}}}` gives `x` (correct). A fill letter (`{:a>w$}`, `{:_<w$}`) does not leak: the name
  is taken after the last non-word character before `$`. Traced by hand on the real strings
  `codex_hooks.rs:34` (`{{hooks=[{{type=…{command},timeout={TIMEOUT}}}]}}]`),
  `trust_save.rs:33/45` (`"{{ {} }}"`, `"[[{}]]{nl}{}"`), `work_review.rs:111` (`{:>4}`).
- A free name of the format string is an implicit capture, which Rust allows only for a name in
  scope (local, const, static): exactly the bare path `name`. A local is then filtered as outside
  (`Locals`); a field shorthand cannot appear in a format string. No false positive found.
- Named arguments: `name = expr` gives `expr` only, and a free name that a named argument gives is
  dropped (tested: `format!("{LIMIT}", LIMIT = width(n))`).
- `write!`/`writeln!` destination and `assert*!` condition/values: `lead` expressions are taken
  before the literal check, so `assert_eq!(s, "x {y}")` reads `"x {y}"` as a value, not a format
  (correct). `assert!` message arguments and inline names are counted.
- `matches!`: `ExprMatch` with one arm; `parse_multi_with_leading_vert` takes `A | B`; the guard
  sees the bindings (tested in Reads and in uses). Trailing tokens make `parse2` fail, which falls
  back to the token paths (tested).
- `dbg!` takes no format string (correct: a literal there is a value).

Sampled items (each checked in the source, each inside the macro that the report names):
`version.rs:239` (`matches!(app.keys.get…)`), `work.rs:59` (`format!` → `Editor`),
`rekey/view.rs:135` and `:143` (`format!` → `KeySeq.label`, `Pane.name`), `lay_questions.rs:32`
and `lay_steps.rs:115` (`vec![piece(..)]` → `text::ink::fn`), `delta_pane.rs:128` and `:156`,
`find.rs:142`, `find_query.rs:25`, `tree.rs:173`, `status.rs:200`, `docs/cmd.rs:61`
(`matches!(self, Cmd::Conflicts(cmd) if cmd.path()…)`), `rekey/hints.rs:69/71` (named arguments),
`work_review.rs:114` (`{REVIEW_PROMPT}`, a const of `core::reviews`), `perform.rs:90` and `:261`,
`perform_docs.rs:22`, `setup/doctor/fix.rs:22`, `write_window.rs:248`. 21 items, no false one.

## (2) The LCOM4 joins

- `Tree`: `scanning` (`changes.rs:126`) and `walking` (`scan.rs:203`) read `self.pending` only
  inside `matches!`; the other methods read it outside. Real.
- `trust_save::Record`: `inline` and `table` call `self.fields()` inside `format!`. Real.
- `doctor::Out`: `line`, `more`, `hint` call `self.paint` inside `format!`, `head` inside
  `println!`. Real.
- `codex_hooks::Hook`: `key` reads `self.label` only inside `format!`; `hash` reads it. Real.
- `decor_text::Chunks`: `fmt` (Debug) reads `self.hashes` only inside `write!`. Real.
- `Tips` 5 → 4: `update` has `vec![Out::Ask(Cmd::Load(self.config.clone()))]`. Real.

## (3) Double counting

`Paths::visit_macro` takes the expressions or the token paths, never both;
`visit::visit_macro` then visits only the macro path, as before. A nested macro is visited once,
by the recursion of the visitor. The other visitors (Reads, Method, Changes, Scan, Locals) had no
macro handling before, and no visitor handles `Expr::Macro` elsewhere (`bindings.rs` only checks
`diverges`). `tea_paths::collect` with `Count::Calls` gets a call both from `Paths` (now) and from
`macro_calls` (tokens), but `Found` is a map keyed by `(file, module → node)` with the minimum line,
so the item stays one. Lines now come from each expression (and from the literal for a free name)
in place of the first line of the macro: more exact, and the cause of the moved lines in
`app-graph.md`.

## (4) Tests, docs, limits, message

Tests cover every form (25 forms of reads, uses with `{LIMIT}`, `{:>LIMIT$}`, `{:>w$} {w}` with a
named `w`, locals, `matches!` bindings, LCOM, Changes, root routes) and the out-of-scope cases
(`mine!`, `other::vec!`, unparsable `vec!` and `matches!`). By reading: each in-scope test fails
without the hooks (no reads, no lowercase call in tokens, no LCOM join, no assignment seen, no
route in `matches!`); the out-of-scope test passes both ways, as it should. The `pub(super)`
helpers are fine. `macros.rs` 221 lines, functions under 70. The commit message names the defect
and its cause, has `Closes #251`, a 62-character header and no AI attribution.

## Findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| F1 | `tests/governance/app_graph/tea_root.rs:36` (module doc, "Known limits") | low | Still lists "nothing in a macro (`matches!`)" as a hidden route. Since this commit a route in `matches!` or another std macro is seen (`a_route_inside_a_macro_in_the_root_is_an_edge`); `SKILL.md` was updated to "a call inside a macro of the program", this doc was not. | Change it to "nothing in a macro of the program", as in `SKILL.md`. |
| F2 | `tests/governance/app_graph/macros_tests.rs` `a_name_inside_a_macro_of_std_is_the_name_outside_it` | low | The branches of `inline_names` that decide what is *not* a name have no test: the `{{…}}` escape, a positional `{0}`, a debug spec `{LIMIT:?}`, a numeric width `{:1$}`. A regression there (e.g. dropping the `{{` branch) would add false uses and no test would fail. | Add forms such as `format!("{{LIMIT}} {0} {:1$}", width(n), n)` → only `text::fn`, and `format!("{LIMIT:?} {}", width(n))` → both. |
| F3 | `macros.rs` module doc / report | info | Macros of other crates stay out (by design and as the issue asks), but `src` uses `bail!`, `anyhow!`, `ensure!` and `json!` about 330 times; `bail!`/`anyhow!`/`ensure!` take the format form. Reads in them remain hidden, so a read that moves into or out of them still moves the keys. | No change needed now; name the anyhow macros as the largest remaining blind spot in the PR body, or a later step adds them by the same `Form::Format`. |
