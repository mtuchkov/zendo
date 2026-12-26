# Critic of the fixes of R1 part A (`ea0dce40..f4ef7276`, 3 commits)

Clone `/data0/tmp-s4/s6/crit-r1afix` at `f4ef7276`. Logs in `/data0/tmp-s4/s6/crit-r1afix-logs/`.

## Verdict

**Changes requested.** F1-F6 are fixed: each plant of critic A fails again, and the F6 mutation is
now caught. F7 needed no code change. But two new ways to bring in code past `outside_src` still
pass both checks, and rustdoc runs the doc tests of each (N1, N2). So the new text of ADR 0049
Limitations and of `c0-details.md` ("Each fails now"; the only form left is a macro of another
crate) is still untrue. The new `$x [`, `$x $y` and `$i!` rules also ban common, legitimate macro
patterns (N3). No real code uses them today.

The full check on `f4ef7276` is green:

- clippy: exit 0.
- nextest: 5654 passed, 14 skipped, exit 0.
- doc tests: exit 0.
- fmt 1.100.1 check: exit 0.
- `baseline-check.sh --base fd6a6e6b`: exit 0, with no number above the base.

All three messages pass `.githooks/commit-msg`. The author is the user. There is no attribution,
no version bump and no baseline change. There is no door, exception, `testing` hook or `cfg(test)`
re-export.

## Per finding of critic A

| id | result | evidence |
| -- | -- | -- |
| F1 | fixed | plant A (module `//!` text fence, blank line, item `///` rust fence) -> `answers.rs:3 an open fence`, `:6 a fence that is not text` |
| F2 | fixed | plant B -> `:32` leaves the item / not text / open fence |
| F3 | fixed | plant C -> `:35` metavariable before a bracket (doc_macros), `:36` a `#` that starts no attribute (hashes) |
| F4 | fixed | plant D (`#[rustfmt::skip]` + `# [doc = …]`) -> `:38` attribute with a space after its `#` |
| F5 | fixed for the planted forms | E `use core::include as inc` -> `:39`; F `$i!` + `f!(include)` -> `:41` (outside_src and doc_macros); G `#[path = "plant_g.txt"]` -> `:43`; G2 `#[path = "plant_g2_tests.rs"]` -> `plant_g2_tests.rs:1` (the doc check now reads `_tests.rs`). But see N1 and N2 |
| F6 | fixed | mutation `bound.contains(&name.to_string())` -> `!bound.is_empty()`: `a_metavariable_in_an_attribute_of_a_macro_is_found` FAILS (`mut-f6.log`) |
| F7 | no change needed | info only. The sentence for the squash message of 3.2 is in `r1fix-report.txt` |

The older plants also fail again: L (`:50`), M (`:52`), N2 (`:56`) and P (`:59`). So does
lib_brplant: base `lib.rs` with the forbid inside `br"\"; … "#![forbid(…)]"` makes
`the_core_uses_no_io` report all five lints. Log: `plants.log`.

## New findings

| id | location | severity | rule | what | fix |
| -- | -- | -- | -- | -- | -- |
| N1 | `clippy_files/outside_src.rs` `in_tokens`, `includes`, `paths` (f4ef7276) | Medium | CORE-1, ADR 0049 | A raw identifier gets past each identifier test, because proc_macro2 `Ident == "include"` is false for `r#include` (`fallback.rs:900`). Three plants pass both real-tree checks: `r#include!("../../../../plant_h1.rs");` (`answers.rs:61`), `use core::r#include as inc; inc!(…)` (`:62`) and `#[r#path = "plant_h4.txt"] pub mod h4;` (`:64`). Rustdoc runs the doc test of each (probe: `a::f_h1`, `b::f_h2`, `g::f_h4` FAILED). `r#include!` is valid Rust (cf. `r#try!`). | Compare identifiers without their `r#` (`syn::ext::IdentExt::unraw`, or strip the `r#` prefix of `to_string()`) for `include`, `use` and `path` in `outside_src`. Apply the same helper where `doc_macros` and `hashes` match a word. Add the three plants to `an_include_or_a_path_out_of_src_is_found`. `r#macro_rules!` is no bypass: rustc refuses it (`probe2.log`). |
| N2 | `outside_src.rs` `in_tokens`; `doc_macros.rs` `hash_writers` (f4ef7276, 90ac4571) | Medium | CORE-1, ADR 0049 | The call passes the `!` as a `tt`: `macro_rules! h { ($b:tt) => { include $b ("../../../../plant_h3.rs"); } } h!(!);` (`answers.rs:63`). It has no `include !`, no `include` in a `use` and no `$i!`. `hash_writers` takes `$b (` as harmless, since a paren group follows the metavariable. Both checks pass it, and rustdoc runs the included doc test (probe `c::f_h3` FAILED). | Treat an identifier `include` followed by a metavariable (`include $b`, `include $($b)*`) as `include!`. Real code has none: the field `include` is followed by `:`, `.`, `,` or `)`. Add the plant to the fixture. |
| N3 | `doc_macros.rs` `hash_writers`; `outside_src.rs` `ByMetavariable` | Low | Code (do not ban legitimate code) | Plain macros fail the doc check: `macro_rules! first { ($a:expr) => { $a[0] } }` (index, `:67`), `($a:expr, $o:tt, $b:expr) => { $a $o $b }` (operator, `:68` twice) and a callback `($cb:ident) => { $cb!(1) }` (`:69`, in both checks). Only a `tt` fragment, or a literal `#`, can carry the `#` of an attribute: an `expr`, `ident`, `ty` or `meta` fragment never can. No real code has these forms now, so this is no false positive today. | Narrow `hash_writers` to metavariables that the matcher binds as `tt`, or repetitions of them. For `$i!`, either keep the ban and name it as a deliberate restriction in ADR 0049 and in the message, or flag the call side: an `include` token in the arguments of a macro call. |
| N4 | ADR 0049 Limitations; `c0-details.md` (f4ef7276) | Medium (follows N1, N2) | Documentation | `c0-details` says "Each fails now. … Left: the checks read tokens, so they miss a doc or an `include!` that a macro of another crate writes". The ADR says that no file of base or the core pastes a file with `include!` and that no `#[path]` names a file that is not `.rs`. N1 and N2 are local forms that pass, so neither claim holds. | Correct both texts after N1 and N2 are fixed. Name the forms of this review in `c0-details`. |

These rules showed no false positive on real code: `hashes.rs` (a `#` in a string, a raw string, a
char literal or a comment is not flagged), `include` as a field (`find_rules.rs`), and the doc
check on the `_tests.rs` files. The full suite passes, and so do my legitimate probes
(`"# [x] #"`, `r##"# [doc = "x"] #"##`, `'#'`).

The stricter block-quote rule is justified. A list in a quote, or a quote in a list, hides the
line that ends a fence (Q1 and Q2 were probed by the fixer). No doc of base or the core has a block
quote, so the rule costs nothing now.

I checked the list continuation of F2 for under-finding: a marker with more than one space, a tab,
a lazy line, a nested list, and a paragraph after the list. Each case can only flag more than
rustdoc runs, never less.

## Evidence

- Full check: `clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`, `result` (all 0).
- Plants on the real tree, all at once (`plants.log`). The files were `crates/zendo-base/src/text/answers.rs`, the new files
  `plant_g.txt`, `plant_g2_tests.rs` and `plant_h4.txt`, and base `lib.rs`. Critic A's plants
  A-G2, L, M, N2, P and lib_brplant are all found. My plants h1-h4 are not found. The legitimate
  macros at `:67-69` are flagged.
- Rustdoc probe: a standalone crate, edition 2024, `cargo test --doc` (`probe.log`). The doc tests
  of `r#include!`, `use core::r#include as inc`, `include $b` with `h!(!)` and `#[r#path = "g.txt"]`
  all run (4 FAILED by `panic!`). `probe2.log`: `r#macro_rules!` does not compile.
- Mutation F6 (`mut-f6.log`): caught.
- Each plant and mutation was reverted with a copy of the original file, and the new files were
  deleted by literal path. `git status` is clean at `f4ef7276`. The target dir and the probe crate
  were deleted.
