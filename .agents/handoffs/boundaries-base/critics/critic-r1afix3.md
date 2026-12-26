# Critic of the fixes of R1 part A, round 3 (`58e1b769..061d7e6c`, 2 commits)

Clone: `/data0/tmp-s4/s6/crit-r1afix3` at `061d7e6c`, clean at the end. Logs:
`/data0/tmp-s4/s6/crit-r1afix3-logs/`. Plant files and runner: `/data0/tmp-s4/s6/crit-r1afix3-plants/`.

## Verdict

**Changes requested (one Medium gap and its text).** The rules on the structure of a rule fix N5,
N6, N7 and N9. Every earlier plant fails on the real tree, and the real code shows no false
positive. The `#` side holds against every form I tried. rustc 1.95 and 1.100.1 refuse an empty
`vis`, a `ty`, an `expr` or a `block` after a `tt` `#`, and they refuse the metavariable
expressions (`${ignore}`, `${concat}`) and `macro_rules!` attributes as unstable.

The `!` side still has one way through. Two narrow holes combine:

1. `$i $b` hides in a repetition: `$($i $b)? (args)` or `$($i $b);* (args)`.
2. A macro with a raw keyword name (`r#match`, `r#if`, …) skips the rule about `include` in the
   arguments of a call.

rustdoc runs the doc test of the included file. So the new texts of ADR 0049 and `c0-details.md`
again claim more than holds (N11).

The full check on `061d7e6c` is green:

- clippy `--all-targets -D warnings`: exit 0.
- nextest: 5655 passed, 14 skipped, exit 0.
- `cargo test --doc`: exit 0.
- fmt 1.100.1 `--check`: exit 0.
- `.githooks/baseline-check.sh --base fd6a6e6b`: exit 0, with no number above the base and no new
  named exception.

Both messages pass `.githooks/commit-msg`. The author is the user. There is no attribution line, no
version bump, and no change to a baseline, `Cargo.toml` or the graph. There is no door, exception,
`testing` hook or `cfg(test)` re-export.

## Per finding of the second fix review

| id | result | evidence |
| -- | -- | -- |
| N5 | fixed | P1 `answers.rs:70` found by `doc_macros` ("a `tt` followed by a bracket, …") |
| N6 | fixed | P2 `:72` found by "a `!` that starts a repetition" and `include` in the call, P3 `:73` found by "a `!` as the separator" and `include` in the call |
| N7 | fixed | P4 `:74` and P5 `:75` found by "a `macro_rules!` inside a rule" (both checks), and by ARGUMENTS and HASH |
| N8 | not fixed | the texts now state rules, not lists, which is the right form. But two rule statements do not hold (N10, N11) |
| N9 | fixed | `s7` `:78` (`struct $n $f`) and `add8` `:79` (`$a $o $b`, `expr`) are not flagged |

Earlier plants, all planted at once on `061d7e6c` (`plants.log`):

- Doc check: A `:3`/`:6`, B `:31`, C `:34`/`:35`, D `:37`, L `:49`, M `:51`, N2 `:55`, P `:58`,
  P1 `:70`, P4/P5 `:74`/`:75`, G2 `plant_g2_tests.rs:1`.
- `outside_src`: E `:38`, F `:40`/`:41`, G `:42`, h1 to h4 `:65-68`, P2 to P5 `:72-75`.
- `the_core_uses_no_io`: lib_brplant reports all five lints.
- Legitimate code is not flagged: `first` `:59`, `apply` `:60`, the strings and the char
  `:62-64`, `s7`, `add8`. `call_back` `:61` is flagged only by the deliberate `$i!` ban.

## New findings

| id | location | severity | rule | what | fix |
| -- | -- | -- | -- | -- | -- |
| N10 | `outside_src.rs` `shape` (ARGUMENTS) and `in_tokens` (IN_CALL, `KEYWORDS`), 1f0cc90a | Medium | CORE-1, ADR 0049 | Plants K1 and K2 pass all three real-tree checks, and rustdoc runs their included doc tests. K1: `macro_rules! r#match { ($($i:ident, $b:tt)?) => { $($i $b)? ("plant_k1.txt"); } }` with `pub mod k1 { r#match!(include, !); }` (`answers.rs:80-81`). K2: `r#if` with `$($i $b);*` (`:82-83`). (a) ARGUMENTS looks for `$i`, then a `tt`, then arguments. When `$i $b` stand together inside one repetition that arguments follow, `carrying(rep)` gives the end of the repetition and `tt(end)` finds no `tt`. `?` (or a separator) keeps it out of WRAP, and a paren group is no `bracket` for HASH. (b) The IN_CALL arm skips a call whose name is in `KEYWORDS` after `unraw`, so `r#match!(include, !)` is skipped: `r#match` is a macro name, not the keyword `match`. Each hole alone is closed (K4 `r#in` with plain `$i $b (…)` is found at `:86`, and K5 `k5!(include, !)` with the repetition form is found at `:89`). Together they write `include ! ("…")`. K3 (`$($i $b)? $g`, `:84`) is found only by HASH of `doc_macros`. | (b) Compare the raw text of the name with `KEYWORDS` (`word.to_string()`, not `unraw`): a raw identifier before `!` is always a macro call. (a) Also flag a repetition that holds a `tt` that can be `!` (ends with a `tt`, or holds `$i $b`) when a group, a `tt` or a repetition follows it. Simplest: in `shape`, flag a repetition that carries a `tt` when a group, a `tt` or a repetition follows it, as HASH does for brackets. Add K1, K2 and a raw-keyword call to `a_rule_that_can_get_or_write_include_is_found`. Either fix alone closes K1/K2. Both are cheap: no real code has either form. |
| N11 | ADR 0049 Limitations; `c0-details.md` (061d7e6c) | Medium (follows N10) | Documentation | The ADR says the checks deny "`include` in … the arguments of a macro call" and "a `!` that a metavariable can join to what the rule gets". `c0-details` says "`$i $b` with `$b:tt` before arguments" is denied. K1/K2 break all three statements. | Keep the texts as rules. After N10 is fixed, they hold as written. If only (b) is fixed, name in `c0-details` that `$i $b` inside a repetition is not read and that `include` cannot reach a rule. |

## Soundness probes of my own (rustc / rustdoc 1.95.0 and 1.100.1, edition 2024)

`probe-rustc.log` (compile-only) and `probe.log` (rustdoc `--test`):

- V1 `$h $v [doc = $t]`, empty `$v:vis` between a `tt` `#` and a bracket: refused ("expected one
  of `!` or `[`, found `vis` metavariable"). An empty `vis` is not transparent, so HASH needs no
  `vis` rule.
- kw / kw2 `$i $b $v (…)` and `$i $v $b (…)`, empty `vis`: refused ("expected one of `(`, `[`, or
  `{`").
- ty `$t $b (…)` with `$t:ty` = `include` (in item and expression position): refused. tyh `$h $t`
  with `$t:ty` = `[u8; 1]` after `#`: refused.
- blk / ex: a `block` or an `expr` as the arguments after `!`: refused. This confirms the fixer's
  claim.
- ig `${ignore($x)}` and cc `${concat(inc, lude)}!`: unstable on both. attr `macro_rules!`
  attribute rules: unstable on both.
- K1, K2, K3 compile, and rustdoc runs the included doc test of each on both toolchains (3 FAILED
  by `panic!`). The probe crate `lib.rs`:

```
macro_rules! r#match { ($($i:ident, $b:tt)?) => { $($i $b)? ("inc_k1.txt"); } }
pub mod k1 { r#match!(include, !); }
macro_rules! r#if { ($($i:ident, $b:tt);*) => { $($i $b);* ("inc_k2.txt"); } }
pub mod k2 { r#if!(include, !); }
macro_rules! r#while { ($($i:ident, $b:tt)? ; $g:tt) => { $($i $b)? $g; } }
pub mod k3 { r#while!(include, ! ; ("inc_k3.txt")); }
```

## Other checks

- `outside_src.rs` has 374 lines (303 before). It is a test file of `zendo-checks/tests`, and
  `code_size` reads only `src`. This is no finding.
- The removed `$i!` check, once file-wide, is now `BANG_AFTER` inside rules only. That is
  equivalent, since a `$` stands only in a macro.
- No real code of base or the core defines a macro with a raw keyword name or a nested
  `macro_rules!`, so the N10 fixes cost nothing.

## Evidence

- Full check: `clippy.log`, `nextest.log`, `doc.log`, `fmt.log`, `baseline.log`, `result` (all 0).
- Plants: `plants.log`, `plants.result` (exit 100 as expected, `git status` clean after the
  revert). Runner: `crit-r1afix3-plants/run-plants.sh`. It uses the second critic's
  `answers.rs.planted` with K1 to K5 appended at lines 80-89, plus `lib.rs.planted`, `plant_g.txt`,
  `plant_h4.txt`, `plant_g2_tests.rs` and `plant_k1..k5.txt`. It reverts from copies and deletes
  each plant file by literal path.
- The target dir `/data0/tmp-s4/s6/crit-r1afix3-target` and the probe dir
  `/data0/tmp-s4/s6/crit-r1afix3-probe` were deleted. No memory fault was seen.
