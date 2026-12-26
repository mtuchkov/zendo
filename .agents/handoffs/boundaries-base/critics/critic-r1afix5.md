# Critic of the fixes of R1 part A, round 6, wrap-up (`0b0adb49..fd56d0bb`, 1 commit)

Clone: `/data0/tmp-s4/s6/crit-r1afix5` at `fd56d0bb`, clean at the end. Logs:
`/data0/tmp-s4/s6/crit-r1afix5-logs/`. Plants and runner: `/data0/tmp-s4/s6/crit-r1afix5-plants/`.
Probe: `/data0/tmp-s4/s6/crit-r1afix5-probe/`.

## Verdict

**Approved.** N12 is fixed. `metavariable_end` now treats the separator as one rustc token. It
reads `*=` and `+=` as a separator, not as an op. When proc_macro2 splits a separator, it returns
no end, and `unreadable` denies that repetition in both `hash_writers` (doc side) and `shape`
(include side). So the check fails closed. I traced rustc's `parse_sep_and_kleene_op` against the new
code. Only `*=` and `+=` start with `*`, `+` or `?`, and no rustc token continues with one of them.
So every readable end that the check computes is the end that rustc computes. Every other case is
denied. I found no new medium or high gap. One low finding goes to the handoff.

Full check on `fd56d0bb` (`full.sh`, `result`):

- clippy `--all-targets -D warnings`: exit 0 (`clippy.log`).
- nextest: 5663 passed, 14 skipped, exit 0 (`nextest.log`).
- `cargo test --doc`: exit 0 (`doc.log`).
- fmt 1.100.1 `--check`: exit 0 (`fmt.log`).
- `.githooks/baseline-check.sh --base fd6a6e6b`: exit 0, no number above the base, no new named
  exception (`baseline.log`).

The message passes `.githooks/commit-msg`. The author is the user. There is no attribution line,
no version bump, and no change to `Cargo.toml` or the graph. There is no door, exception, `testing`
hook or `cfg(test)` re-export.

## N12

| check | result | evidence |
| -- | -- | -- |
| Z1-Z8 on the real tree | fixed | Z1 `answers.rs:90`, Z2 `:92`, Z3 `:94`, Z4 `:95`, Z6 `:97`, Z7 `:98`, Z8 `:99`: each is found as UNREADABLE by both `base_and_the_core_have_no_doc_test` and `base_and_the_core_take_no_code_from_outside_src`. |
| earlier plants | still found | Every finding of the fixer's run (`r1afix5-plants/plants.log`) is in mine, unchanged (`comm` of the two sets: only my new lines are added). `the_core_uses_no_io` fails on `lib_brplant`. The tree was clean after the revert. |
| multi-token separator, lifetime | denied | Fixtures `a_repetition_that_the_check_cannot_read_is_found` (doc side) and `..._is_denied` (include side) cover `=>`, `::`, `&&`, `..`, `*=`, `'a`. `rule_statements.rs` plants them under both sentences. |
| no false positive | holds | The full nextest run is green, so the real code of base and the core passes. Legal controls in the fixtures (`,`, `;`, `?`) and my controls `:107-109` are not found. |
| ADR 0049 / c0-details text | holds | The sentences that N12 broke ("a `!` … as the separator of a repetition or at its start", "a `#` or a `!` that a metavariable can join") hold again: a repetition is either read or denied. The new clause names the form that is denied. See L1 for the wording. |

My own separator forms (rows `answers.rs:100-109`, `plants.log`). rustdoc 1.100.1 runs the doc tests
of W1, W2, W5 and W8 when they are built on their own (`crit-r1afix5-probe/probe.log`: each panics,
so it ran):

- W1 `<-` (one rustc token, `LArrow`), `:100`: found by both checks.
- W2 `..=` (three proc_macro2 tokens), `:102`: found by both.
- W3 `!=` as the separator, include side, `:103`: found by both.
- W4 a block doc comment as the separator (proc_macro2 makes it `#[doc]`), `:104`: found by both.
  The doc check also reports it as "a block doc comment".
- W5 `'static` with the op `+`, `:105`: found by both.
- W8 `<<=`, `:106`: found by both.
- Controls that must pass: `$(- f($a))-*` (a `-` that proc_macro2 marks Joint before `*`), `$(+ $a)+ * 1`
  and `$(f($a))* * 1`, `:107-109`: not found.

## Findings

| id | location | severity | what | fix | goes to |
| -- | -- | -- | -- | -- | -- |
| L1 | ADR 0049 Limitations; `c0-details.md` macro bullet; quotes in `rule_statements.rs` | Low | The text says "a repetition whose separator is several tokens (`=>`, `::`, …)". rustc reads `=>`, `::`, `*=` as one token, so in rustc's terms the example contradicts the rule. The code comment states it correctly: proc_macro2 splits the token, and the check denies every repetition whose end it cannot read. That set also covers a doc comment used as the separator. | Say "a separator that the check reads as several tokens (…)" or "whose end the check cannot read". | handoff |

N13 (low, from round 5) is already in the handoff and was not checked here.

## Evidence

- Full check: `crit-r1afix5-logs/{clippy,nextest,doc,fmt,baseline}.log`, `result` (all 0).
- Plants: `crit-r1afix5-logs/plants.log`, `plants.result` (exit 100 as expected, `git status`
  clean). The runner is `crit-r1afix5-plants/run-plants.sh`: the fourth critic's set plus W1-W9 at
  `answers.rs:100-109`. It reverts from copies and deletes each plant file by its literal path.
- No memory fault was seen. I deleted the target dir `/data0/tmp-s4/s6/crit-r1afix5-target` at the
  end.
