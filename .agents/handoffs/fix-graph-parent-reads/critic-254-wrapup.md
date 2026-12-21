# Wrap-up critic review of cb720838 (#254, part 1)

Verdict: **ACCEPT**. The fixes of N1, N2, N3 and N4 of round 5 are right. Each of the four findings
was valid. The message of cb720838 names the false read at `src/text/editor/save.rs:173`. The fixes
bring no regression in behaviour and no high finding. I saw one new cosmetic gap: a 136-character
doc line in `bindings.rs`.

## What I checked

- `git show cb720838`, plus `scopes.rs`, `bindings.rs` (`Patterns::bind`) and `reads.rs` (`bind`,
  `take`) at that commit.
- The end of `/tmp/s4-check-254f.log`: 4922 tests passed and 15 were skipped. The doc tests, the
  format check and every baseline check passed (`EXIT 0`).
- I ran no mutation. `/` (which holds `/tmp`) is 89% full with 8.3 GB free, and the code shows that
  each new test case fails without its fix (see below).

## Round-5 findings

| # | Finding valid | Fix | Notes |
|---|---------------|-----|-------|
| N1 | valid | right | Before the fix, `inner_path` gave `None` for `&_`, so `annotated` took the arm `(None, _)` and hid the name. Now the arm `(None, value) if inferred(ty)` keeps the known value. With no value it hides the name, as before. `inferred` looks through `&`, `&mut` and parentheses. Both probes of round 5 are now test cases: `&_` on a parameter (a field read gives `Selection.region`), and `&mut _` on a model of another component (`core::app::fn → core::b::B (reads)`). Without the arm, both cases give no read, so the test fails. An annotation that names no type of the code (`&str`) still takes `(None, _)` and hides the name. |
| N2 | valid | right | The new case `let c: &Selection = &s; c.at(1)`, with `s` bound by a variant, sends the value `(None, false, Some(Selection))` through the arm `k.2 == Some(n)`. Without the arm, `typed(Selection)` would make `c` a parameter of a type that is no model of another component, and a method call on such a parameter reads nothing. So the expected `text::Selection.at` catches the removal of the arm. |
| N3 | valid | right | `Patterns::bind` now binds a pattern that is no bare name under an annotation with `Value::Unknown`, so its names hide the outer names and hold no type. An inferred annotation still passes the value through. A bare name never reaches this arm: `Reads::bind` calls `alias` first, and `alias` handles `Pat::Type` over a bare name. A struct or tuple-struct pattern still reads its fields, because `tuple_struct` and `structure` take the type from the path of the pattern, not from the value. The probe of round 5 (`let (c, _): (&Far, u8) = (&s, 0); c.region`) is a test case with no read. Before the fix it recorded `Selection.region`. |
| N4 | valid | right | (a) §11 now says that an annotation that names no type of the code (`&str`, `&dyn T`) hides the name, and that `&_` keeps the value. (b) "or keeps what the graph knows of a value of that type" replaces the inexact "as a parameter does". (c) No line of the changed paragraph is longer than 100 characters. |

The body of cb720838 names the false read: "under `let old: &str = &self.history.logged;`,
`old.len()` was recorded as a read of `Shared.len`" at `src/text/editor/save.rs:173`. The author
is the user. The message has no `Co-Authored-By` line and names no AI tool.

## Regressions and high findings

None in behaviour. Two low notes, neither of which is a reason to reject:

- **Line length.** The N3 fix joined two lines of the module doc of
  `tests/governance/app_graph/bindings.rs`. Line 13 ("and a block that does more than give a
  value. A name that a `let` binds again …") now has 136 characters, while the doc wraps at 100.
  The format check does not catch it, because rustfmt does not wrap comments. Fix: wrap the line.
- **Docs and the inferred case.** The module doc of `bindings.rs` ("it binds no type") and skill
  §11 say that a name of a pattern that is no bare name under an annotation gets no type. Under an
  inferred annotation (`let (a, b): _ = …`), the new `inferred` arm of `Patterns::bind` keeps the
  types of the value. This is the right behaviour, and only the docs leave out the exception. You
  can add "except under `_`" when you next edit them.
