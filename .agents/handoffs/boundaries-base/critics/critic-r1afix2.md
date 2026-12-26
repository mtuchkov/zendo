# Critic of the fixes of R1 part A, round 2 (`f4ef7276..58e1b769`, 2 commits)

Clone: `/data0/tmp-s4/s6/crit-r1afix2` at `58e1b769`, clean at the end. Logs:
`/data0/tmp-s4/s6/crit-r1afix2-logs/`. Plant files: `/data0/tmp-s4/s6/crit-r1afix2-plants/`.
Rustdoc probe sources: `/data0/tmp-s4/s6/crit-r1afix2-probe/`.

## Verdict

**Changes requested.** N1 to N4 are fixed for the forms that the earlier review named. Every earlier
plant fails again, from critic A, from the first fix review and h1 to h4. N3's legitimate macros
now pass the doc check. The expr claim holds: rustc 1.95 and 1.100.1 both refuse `$h $e` with
`$h:tt` = `#` and `$e:expr` ("expected one of `!` or `[`, found `expr` metavariable").

But the narrowing from "any metavariable" to "a bound `tt`" opens new ways past both checks
(N5, N6, N7). Rustdoc runs all five of my new plants, and the real-tree checks find none of them.
So the ADR 0049 Limitations and `c0-details.md` again claim more than holds (N8).

The full check on `58e1b769` is green:

- clippy `--all-targets -D warnings`: exit 0.
- nextest: 5654 passed, 14 skipped, exit 0.
- `cargo test --doc`: exit 0.
- fmt 1.100.1 `--check`: exit 0.
- `.githooks/baseline-check.sh --base fd6a6e6b`: exit 0, with no number above the base and no new
  named exception.

Both messages pass `.githooks/commit-msg`. The author is the user. There is no attribution line, no
version bump and no change to a baseline or to `Cargo.toml`. There is no door, exception,
`testing` hook or `cfg(test)` re-export.

## Per finding of the first fix review

| id | result | evidence |
| -- | -- | -- |
| N1 | fixed | h1 `r#include!` -> `answers.rs:65 include!`; h2 `use core::r#include as inc` -> `:66`; h4 `#[r#path = "plant_h4.txt"]` -> `:68` |
| N2 | fixed for the named form | h3 `include $b` + `h!(!)` -> `:67`, "`include` in a `macro_rules!`". But see N6, N7 |
| N3 | fixed | `$a[0]` (`:59`), `$a $o $b` with `expr` (`:60`), `"# [x] #"`, `r##"# [doc = "x"] #"##` and `'#'` (`:62-64`) are not flagged by the doc check. `$cb!(1)` (`:61`) is flagged only by `outside_src`, as the ADR says it should be |
| N4 | not fixed | the corrected texts are true for the named forms, but N5 to N7 make the general claims untrue (N8) |

The earlier plants all fail again on the real tree, planted at once (`plants.log`):

- Doc check: A `:3`/`:6`, B `:31`, C `:34`/`:35`, D `:37`, L `:49`, M `:51`, N2 `:55`, P `:58`,
  G2 `plant_g2_tests.rs:1`.
- `outside_src`: E `:38`, F `:40`, G `:42`, h1 to h4 `:65-68`.
- `the_core_uses_no_io`: lib_brplant reports all five lints.

The narrowing does not reopen h1 to h4 or the round-1 plants.

## New findings

| id | location | severity | rule | what | fix |
| -- | -- | -- | -- | -- | -- |
| N5 | `doc_macros.rs` `hash_writers` and `macro_tokens.rs` `carrying` (e385008d) | Medium | CORE-1, ADR 0049 | A `tt` `#` followed by a repetition whose bracket is literal, with a non-`tt` metavariable: `macro_rules! p1 { ($h:tt $x:tt $($t:literal)*) => { $h $([doc = $t])* pub fn f_p1() {} } }` called as `p1!(#[x] "```\n…\n```");`. The call's `#[x]` is an attribute at once (it passes `hashes`) and names no `doc`. `carrying(end, tt)` is false because `$t` is a `literal`, and `bracket(end)` is false because the token is `$`. Plant `answers.rs:70` is not found, and rustdoc runs it (`f_p1` FAILED). **Regression:** round 1 flagged any metavariable or repetition after `$h`. | After a `tt` `$h`, also flag a repetition whose first token is a bracket group, a `!` or a `tt`-carrying metavariable. The simpler fix: flag any repetition after a `tt`. Add the plant to `a_metavariable_that_writes_the_hash_of_an_attribute_is_found`. |
| N6 | `outside_src.rs` `in_tokens` / `named_by_tt` (e385008d) | Medium | CORE-1, ADR 0049 | Two more ways to write `include !` with no `include` in the macro body. (a) A repetition that starts with `!`: `macro_rules! p2 { ($i:ident $($a:literal)*) => { $i $(! ($a))* ; } }` with `p2!(include "../x.rs");` (plant `:72`). (b) The separator `!`: `macro_rules! p3 { ($($i:tt)*) => { $($i)!* ; } }` with `p3!(include ("../x.rs"));` (plant `:73`). Neither call has `include !`. Neither is found, and rustdoc runs the doc test of each included file (`m2::f_inc2`, `m3::f_inc3` FAILED). | (a) Treat `$i` (ident, tt or path) followed by a repetition whose first token is `!` as `ByMetavariable`. (b) Treat a repetition with the separator `!` (`$(…)!*`, `+`, `?`) that holds an `ident`, `tt` or `path` as `ByMetavariable`. Add both plants to `an_include_or_a_path_out_of_src_is_found`. |
| N7 | `macro_tokens.rs` `is_macro_rules` and `fragments`; used by `outside_src` and `doc_macros` (e385008d) | Medium | CORE-1, ADR 0049 | A macro that a rule defines, `macro_rules! $n { … }`, is not read as a macro: `is_macro_rules` wants an identifier name. Its metavariables are not bound by the outer matcher, so `carrying` takes them for no fragment. (a) `outer4!(inner4); inner4!(include, !);` with inner rule `($i:ident, $b:tt) => { $i $b ("../x.rs"); }` (plant `:74`, `m4::f_inc4` FAILED). (b) `outer5!(inner5); inner5!(#[x] "```…```");` with inner rule `($h:tt $x:tt $t:literal) => { $h [doc = $t] … }` (plant `:75-77`, `f_p5` FAILED). Neither is found. (b) is a **regression**: round 1 flagged `$h [` for any metavariable. | Read `macro_rules! $name {…}` as a macro, so that `is_macro_rules` takes a `$`-name. Or count a metavariable that the rule's matcher does not bind as every fragment, which is the safe default. Add both plants. Real code defines no macro inside a rule, so neither fix costs anything. |
| N8 | ADR 0049 Limitations; `c0-details.md` (58e1b769) | Medium (follows N5 to N7) | Documentation | The ADR says that no file pastes a file with `include!` "or in any place of a `macro_rules!`", and that no rule "calls a macro by a metavariable (`$i!` …, or `$i $b` with `$b:tt`)". `c0-details` says "only a `tt` carries a `#` or the bracket after it", and that the only limit left is a macro of another crate. P1 to P5 are local forms that pass, so these claims do not hold. | Correct both texts after N5 to N7 are fixed, and name these forms in `c0-details`. |
| N9 | `outside_src.rs` `named_by_tt` (e385008d) | Low | Code (do not ban legitimate code) | The `$i $b` ban also hits common macros that call nothing: `($n:ident $f:tt) => { pub struct $n $f }` (`:78`) and `($a:ident $o:tt $b:expr) => { $a $o $b }` (`:79`), as in `x += 1`. The ADR names the ban as deliberate, and no real code uses these forms, so this is no defect today. | Optional. Flag `$i $b` only when a delimited group, a `tt` or a repetition follows `$b`, since a macro call needs its arguments group after the `!`. Otherwise keep the ban as named. |

## Other checks

- The `r#` handling covers `include`, `use`, `path`, `macro_rules`, `meta` and the metavariable
  names. `r#macro_rules!` is refused by rustc (earlier `probe2.log`).
- New rules show no false positive on real code. The full suite passes, including
  `base_and_the_core_take_no_code_from_outside_src` and `base_and_the_core_have_no_doc_test` over
  the `_tests.rs` files and the `include` field of `find_rules.rs`.
  `include` anywhere in a `macro_rules!` and `$i!` of any fragment are deliberate bans, named in
  ADR 0049. No real code has either.
- The stricter block-quote rule is still justified, as in the first fix review. Q1 is still found
  (`:51`, M).
- No code of base or the core defines a macro inside a rule (`grep 'macro_rules! \$'`: none).

## Evidence

- Full check: `clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`, `result` (all 0).
- Plants (`plants.log`, `plants.result`): `answers.rs.planted` and `lib.rs.planted` in
  `crit-r1afix2-plants/` (base `answers.rs` with plant A at line 3; the critic-A, legitimate, h1 to
  h4 and new `new_append.txt` lines), plus `plant_g.txt`, `plant_h4.txt` and `plant_g2_tests.rs` in
  `text/`. They were run with `run-plants.sh`, which reverted from copies and deleted the plant
  files by literal path. `git status` is clean at `58e1b769`.
- Rustdoc probe (`probe.log`, rustc 1.95, and `probe-1100.log`, 1.100.1): standalone crate, edition
  2024. P1 to P5 all run (5 FAILED by `panic!`). `probe-b.log` and `probe-b-1100.log`: an `expr`
  after a `tt` `#` does not compile, which confirms the fixer's claim.
- The target dir `/data0/tmp-s4/s6/crit-r1afix2-target` and the probe target were deleted. No memory
  fault was seen.
