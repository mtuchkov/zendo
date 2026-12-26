# Critic of R1 part A (`fd6a6e6b..ea0dce40`, plan rev 4 parts 1.1-1.5, 3.1-3.2)

Clone `/data0/tmp-s4/s6/crit-r1a` at `ea0dce40`. Logs in `/data0/tmp-s4/s6/crit-r1a-logs/`.

## Verdict

**Changes requested.** Parts 3.1 and 3.2 are correct. Part 1.1 is correct. Parts 1.2-1.5 close the
five forms of the C6 critic (each re-plant fails), but:

- 1.2 (D-RA1) adds a new bypass that the base check caught (F1, High).
- Six more forms still give a doc test, or code from outside the checked files, that passes the
  checks. A rustdoc probe confirms each one runs (F2-F5).

ADR 0049 Limitations and `c0-details.md` now say that these limits are closed. That stays untrue
until F1-F5 are fixed.

The full check is green on `ea0dce40`: clippy 0, nextest 5651 passed (14 skipped), doc 0, fmt 0,
`baseline-check.sh --base fd6a6e6b` 0. All seven messages pass `.githooks/commit-msg`. No
attribution, no version bump, no baseline rise. No door, exception, `testing` hook or `cfg(test)`
re-export.

## Findings

| id | location | severity | rule | what | fix |
| -- | -- | -- | -- | -- | -- |
| F1 | `clippy_files/doc_tests.rs` `doc_blocks` / `code_lines` (292b54d7, D-RA1) | High | CORE-1, ADR 0049 | The block now joins across blank lines, so the `//!` doc of the module and the `///` doc of its first item become one block. They are two docs in rustdoc. Plant: `//! ```text`, `//! x`, blank line, `/// ```` and `/// let _ = std::fs::read_to_string("A");` before the first item of `text/answers.rs`. The check sees the item's fence as the close of the module's text fence and finds nothing. Rustdoc runs the item's open rust fence (probe `a.rs - a::fa` FAILED). **Regression:** the check of `fd6a6e6b` finds this plant (`answers.rs:6: a fence that is not text`, `plant-oldcheck.log`). | Never join a `//!` line and a `///` line in one block: split the block where the kind of doc comment changes. Add the plant to `a_doc_block_joins_across_the_attributes_of_its_item`. |
| F2 | `doc_tests.rs` `in_block` / `unmarked` (570d008d, D-RA2) | Medium | CORE-1 | A fence on a continuation line of a list item (no mark on its own line) gets `Within::Block`. So a line outside the item "closes" it in the check, but in rustdoc it opens a new rust fence. Plant: `/// - item`, `///   ```text`, `/// ```` and `/// let _ = …("B");` with no closing fence. Rustdoc runs it (probe `fb` FAILED), and the check finds nothing. D-RA2 says this form is closed. | Remember the text column of the last list-mark line. A fence line indented to at least that column opens with `Within::List(column)`, so `keeps` finds the line that leaves the item. Add the plant to `a_fence_in_a_block_quote_or_a_list_item_is_found`. |
| F3 | `doc_macros.rs` `attribute_at` / `unbound_attributes` (68575726) | Medium | CORE-1 | The macro passes the `#` in as a `tt`: `macro_rules! m { ($h:tt $t:literal) => { $h [doc = $t] pub fn c() {} } }` with ``m!(# "```\n…\n```");``. The transcriber has no `#` token, and the call has no `#[`. Rustdoc runs it (probe `fc` FAILED), and neither check finds it. The same form passes a `#[path = $p]` past `outside_src`. | In a transcriber, a bracket group right after a metavariable (`$x [ … ]`, `$x ! [ … ]`) counts as an attribute: find it, unless it is `#[$x]` of a bound `#[$x:meta]`. Add the plant to the fixture. |
| F4 | `doc_tests.rs` `attributes` / `doc_attributes` (from C6; within the scope of 1.2 and 1.4) | Medium | CORE-1 | An attribute with whitespace after its `#` is no attribute to the check, which matches `#[` and `#![` as text. Plant: `#[rustfmt::skip]` then `# [doc = "```\n…\n```"] pub fn d() {}`. Rustdoc runs it (probe `fd` FAILED). `rustfmt::skip`, or a brace call such as `acts! { # [doc = …] }`, keeps it from `fmt --check`. It also passes `#[$x:meta]` macros such as `acts!` and `outside_src`. | Read attributes from tokens (`proc_macro2`: Punct `#`, an optional `!`, then a Bracket group), as `doc_macros` and `outside_src` do. Add `# [doc …]` and `# ! [doc …]` to `a_doc_attribute_is_found`. |
| F5 | `clippy_files/outside_src.rs` `in_tokens` and the file lists (14d314d7, D-RA4) | Medium | CORE-1, ADR 0049 | Three ways to bring in code that no source check reads all pass `base_and_the_core_take_no_code_from_outside_src` (planted in `text/answers.rs`; `plant1.log`: PASS): (a) `use core::include as inc; inc!("../../x.rs");`; (b) `macro_rules! f { ($i:ident) => { $i!("../../x.rs"); } } f!(include);`; (c) `#[path = "x.txt"] mod g;`, or `#[path = "x_tests.rs"] mod g;` with no `cfg(test)`, inside `src`. `core_source::sources` reads only `*.rs` files that do not end in `_tests.rs`, so the doc check never reads that file. Rustdoc runs the doc test of each (probe `fe`, `ff`, `g::fg` FAILED). | (a, b) Fail on every `include` identifier token, not only `include !`: real code has none. The fixture line `fn include() {}` then changes its expectation. (c) A `#[path]` names a `.rs` file inside `src`, and one that ends in `_tests.rs` only on an item with `#[cfg(test)]`. Or the doc check reads every file that a `#[path]` names. Add the plants. |
| F6 | `doc_macros.rs` test `a_metavariable_in_an_attribute_of_a_macro_is_found` | Low | Tests (strength) | One mutation survived: `passed_on` took any `$x` once the rule bound any `#[$y:meta]` (`!bound.is_empty()` in place of `bound.contains(name)`). No fixture rule binds one name as `#[$a:meta]` and writes `#[$b]` of another, plainly bound name. | Add `($(#[$d:meta])* $m:meta) => { $(#[$d])* #[$m] fn x() {} }` and expect only the line of `#[$m]`. |
| F7 | message of ea0dce40 | Info | - | The new rule drops two parents, not one: `editor::Document` (3 doors) and `find::Find` (0 doors). Each held only base `Kept`. No other parent changed (probe: 18 parents left, list in `parents.log`). Correct by the rule, but the message names only `Document`. | Optional: name `Find` in the message, or in the comment of `core-baseline.toml`. |

## Plan conformance

- 1.1: `code_only` opens a raw string after no identifier or after `b`/`c`. Tests `br"\"`, `cr"\"`,
  `br#"""#`. Re-planting `lib_brplant.rs` in base fails `the_core_uses_no_io` with all five lints.
- 1.2: plant L fails (`answers.rs:32`). But see F1.
- 1.3: plants M (`:35`) and N2 (`:40` twice: fence and open fence) fail. But see F2.
- 1.4: plant P fails (`:44`). `acts!` passes (full check). But see F3, F4 and F6.
- 1.5: the fixture plants fail. `include_str!`/`include_bytes!` stay. The ADR text is updated. But
  see F5.
- 3.1: checked myself. `disk`, `field`, `new`, `ops` have no `Msg`, no `fn update`, no view and no
  model of their own. They hold `impl Library` blocks, plus `struct Watch` (a plain record with
  `seen`, `again`, `take_again`, `busy`, and no `update`) and `type Folders`. `kids_of` takes a
  module as a child only when it defines a model. So they are no components, and this is not the
  S6 trap. The 20 dropped doors are `pub(super)` methods of `Library`. Their real reach was already
  `library`: a method's own `pub(super)` sets its reach, whatever the module's visibility. The
  `pub fn` methods in `disk.rs`/`ops.rs` all take `&self`, so no door is hidden. The drop 24 -> 4 is
  real. The door check and the #363 fixtures (`only_a_private_part_of_the_group_is_home`,
  `a_type_of_the_same_name_in_a_sibling_is_no_door`) are unchanged and pass.
- 3.2: `parent_models` adds `tea::owner(&b.module).is_some()`. That is the written rule: "a model of
  another component", with `owner` excluding base and `shared`. The fixture plants both sides. 4 ->
  1. `the_parents_open_no_door_into_their_children` and the R-1/R-2 fixtures pass.

## Mutations (all reverted with `git checkout HEAD -- <literal path>`; `mut.log`)

| # | file | mutation | caught by |
| -- | -- | -- | -- |
| 1 | `code_only.rs` | `"" \| "b" \| "c"` -> `"" \| "b"` | `a_byte_or_c_raw_string_is_a_raw_string` FAIL |
| 2 | `doc_tests.rs` | `Open::keeps` for `List` -> `true` | `a_fence_in_a_block_quote_or_a_list_item_is_found` FAIL |
| 3 | `doc_tests.rs` | `code_lines` ignores the attribute span | `a_doc_block_joins_across_the_attributes_of_its_item` FAIL |
| 4 | `doc_macros.rs` | `passed_on`: `bound.contains(name)` -> `!bound.is_empty()` | **survived** (F6) |
| 5 | `outside_src.rs` | `paths` no longer enters groups (`cfg_attr`) | `an_include_or_a_path_out_of_src_is_found` FAIL |
| 6 | `app_graph.rs` | `owner(&b.module)` -> `owner(&a.module)` | `the_parents_are_the_models_that_hold_a_child` and `the_parents_open_no_door_into_their_children` FAIL |

## Evidence

- Full check on `ea0dce40`: `clippy.log` (exit 0), `nextest.log` (5651 passed, 14 skipped, exit
  0), `doc.log` (exit 0), `fmt.log` (exit 0), `baseline.log` (exit 0, no number above the base).
- Rustdoc probe: a standalone crate (`edition 2024`, `doctest = false`), `cargo test --doc`. All
  seven forms of F1-F5 run as doc tests: `a::fa` (F1), `fb` (F2), `fc` (F3), `fd` (F4), `fe`, `ff`
  and `g::fg` (F5).
- Plants in the clone (`plant1.log`):
  - Caught: the critic plants `lib_brplant.rs`, L, M, N2 and P.
  - Passed both checks: A, B, C, D, E, F, G and G2.
  - With the `fd6a6e6b` version of `doc_tests.rs`, plant A is caught (`plant-oldcheck.log`).
- Parent lists before and after 3.2: `parents.log`, from a temporary test, reverted.
- Each plant and mutation reverted. `git status` is clean. The target dir and probe crate were
  deleted.
