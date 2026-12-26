# Critic of the fixes of R1 part A, round 4 (`061d7e6c..0b0adb49`, 1 commit)

Clone: `/data0/tmp-s4/s6/crit-r1afix4` at `0b0adb49`, clean at the end. Logs:
`/data0/tmp-s4/s6/crit-r1afix4-logs/`. Plant files and runner: `/data0/tmp-s4/s6/crit-r1afix4-plants/`.

## Verdict

**Changes requested (one Medium gap, round 5).** N10 and N11 are fixed as asked: K1 to K5 and every
earlier plant fail the real-tree checks, a raw keyword name is a call, and the real code shows no
false positive. But the structure rules recognise a repetition only when its separator is one token
(`metavariable_end` looks for `*`, `+` or `?` at `at+2` or `at+3`). A separator of several tokens
(`=>`, `::`, `&&`, `..`, a lifetime `'a`) hides the repetition from every rule that reads one: HASH,
REPETITION, SEPARATOR and STARTS. Three plants of a doc test pass all three real-tree checks, and
rustdoc 1.95.0 and 1.100.1 run them (N12). The texts of ADR 0049 Limitations and of `c0-details.md`
again claim more than holds (part of N12).

Full check on `0b0adb49`:

- clippy `--all-targets -D warnings`: exit 0 (`clippy2.log`, the run of the earlier start of this
  round on the same commit).
- nextest: 5661 passed, 14 skipped, exit 0 (`nextest3.log`).
- `cargo test --doc`: exit 0 (`doc3.log`).
- fmt 1.100.1 `--check`: exit 0 (`fmt3.log`).
- `.githooks/baseline-check.sh --base fd6a6e6b`: exit 0, no number above the base and no new named
  exception (`baseline3.log`). Over `fd6a6e6b..0b0adb49` only `parent_doors` changed, and it went
  down (24 to 1).

The message passes `.githooks/commit-msg`. The author is the user. There is no attribution line,
no version bump, and no change to `Cargo.toml` or the graph. There is no door, exception, `testing`
hook or `cfg(test)` re-export.

## Per finding of round 3

| id | result | evidence |
| -- | -- | -- |
| N10 | fixed | K1 `answers.rs:80`, K2 `:82` found by REPETITION, and their calls `:81`, `:83` by IN_CALL (`r#match`, `r#if` are calls now). K3 `:84` by REPETITION and HASH, K4 `:86` by ARGUMENTS, K5 `:88` by REPETITION, each call by IN_CALL. |
| N11 | fixed for its scope | The c0-details macro sentence names the repetition before arguments. `rule_statements.rs` has one test per rule sentence (3 doc sentences, the macro bullet, the outside-src bullet, the ADR sentence). The limit sentence ("a macro of another crate or a proc macro") has no plant, which is right. The texts are false again by N12. |

Earlier plants, all planted at once on `0b0adb49` (`plants.log`): A `:3`/`:6`, B `:31`, C
`:34`/`:35`, D `:37`, E `:38`, F `:40`/`:41`, G `:42`, L `:49`, M `:51`, N2 `:55`, P `:58`, h1 to h4
`:65-68`, P1 `:70`, P2 to P5 `:72-75`, K1 to K5 `:80-89`, G2 `plant_g2_tests.rs:1`. lib_brplant
fails `the_core_uses_no_io`. Legitimate code is not flagged: `:59`, `:60`, `:62-64`, `s7` `:78`,
`add8` `:79`. `call_back` `:61` is flagged only by the deliberate `$i!` ban.

## New findings

| id | location | severity | rule | what | fix | goes to |
| -- | -- | -- | -- | -- | -- | -- |
| N12 | `macro_tokens.rs:99-115` (`metavariable_end`), used by `repetition` and `carrying`; so `doc_macros.rs` `hash_writers` and `outside_src.rs` `shape` | Medium (a planted violation passes) | CORE-1, ADR 0049 | A repetition with a separator of several tokens is no repetition to the checks: `metavariable_end` finds the op only at `at+2` or `at+3`, and proc_macro2 splits `=>`, `::`, `&&`, `'a` into 2 tokens. So `carrying` and `repetition` return `None`, and HASH, REPETITION, SEPARATOR and STARTS do not see it. Plants (`answers.rs:90-99`), none found by any of the three real-tree checks: Z1 `macro_rules! z1 { ($h:tt $x:tt $($t:literal)=>*) => { $h $([doc = $t])=>* pub fn z1() {} } }` with `z1!(#[allow(unused)] "```\n…\n```")`; Z2 `$h $($d)::*` with the bracket `[doc = "…"]` passed as a `tt` (no `#` before it in the call, so no doc attribute in the text); Z3 `$($h)&&* [doc = $t]`; Z4 a lifetime separator `$h $([doc = $t])'a*`; Z6 `$($i $b)=>* (…)`; Z7 `$i $(! ($a))=>*` (a `!` that starts a repetition); Z8 `$h $(! [doc = $t])=>*`. rustdoc 1.95.0 and 1.100.1 run the doc tests of Z1, Z2 and Z4 (`probe.log`). On the `!` side, Z6 and Z7 still need `include` in a call, which IN_CALL finds, so no `include!` gets through. But the sentences "a `tt` … followed by … a repetition", "a `!` … as the separator of a repetition or at its start", "a repetition that holds a `tt`, before arguments" (c0-details) and "a `#` or a `!` that a metavariable can join to what the rule gets" (ADR 0049) do not hold. `rule_statements.rs` has no plant with such a separator. | Fail closed: in each rule, deny a `$( … )` whose repetition `metavariable_end` cannot read, as a form of its own ("a repetition that the check cannot read"). Or let `metavariable_end` take a separator of joint puncts that ends in an alone punct, or a lifetime, before the op. Then the existing rules apply. No real macro of base or the core uses a separator of several tokens (grep, 2 `macro_rules!` in all), so the deny costs nothing. Add Z1 to Z8 to the fixtures, and a plant of each separator form to `the_rules_of_a_macro_of_the_c0_details_are_denied`. | round 5 |
| N13 | `rule_statements.rs:21-24` (`passed`) | Low | Tests | A statement test passes when the checks find *any* form in a plant, not the form of its sentence. Plant `:102` `$h ! [x]` is found by HASH and by BANG_AFTER. Without the `!` arm of HASH (the `#!` of an inner attribute), the test still passes. So a test does not show that its own sentence holds. Other plants each hit one rule, as far as I traced them. | Have `passed` take the expected form per plant (or assert the form names), as the fixtures of `outside_src` do. | handoff |

## Soundness probes of my own (rustdoc 1.95.0 and 1.100.1, edition 2024)

`probe.log`, sources in `crit-r1afix4-plants/probe-lib.rs` and `probe-inc_z6.txt`:

- Z1 (`=>`), Z2 (`::`, the bracket from the call), Z4 (`'a`): each doc test runs (`panic!` in the
  test, reported FAILED), on both toolchains.
- Z6 and Z7: the included file's doc test runs. Their calls hold `include`, so IN_CALL finds them on
  the real tree. They only show that the rules on the structure miss the form.
- The `#` that starts no attribute in a call (`hashes`) and IN_CALL with the source text of the name
  hold against every form I tried: a keyword name cannot name a macro unless it is raw, and a raw
  name is now a call.

## Evidence

- Full check: `clippy2.log`, `nextest3.log`, `doc3.log`, `fmt3.log`, `baseline3.log`, `result3`
  (all 0).
- Plants: `plants.log`, `plants.result` (exit 100 as expected, `git status` clean after the
  revert). Runner: `crit-r1afix4-plants/run-plants.sh`. It uses the third critic's set with Z1 to
  Z8 appended at `answers.rs:90-99`. It reverts from copies and deletes each plant file by literal
  path.
- The target dir `/data0/tmp-s4/s6/crit-r1afix4-target` and the probe dir
  `/data0/tmp-s4/s6/crit-r1afix4-probe` were deleted. No memory fault was seen.
