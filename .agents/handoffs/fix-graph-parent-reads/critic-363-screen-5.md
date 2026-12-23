---
status: "draft"
date: "2026-12-23"
scope: "8117dbee on refactor/pillars-screen (PR #432), the fixes of D-1 to D-3 of critic-363-screen-4.md; last look at refactor/pillars-docs..8117dbee and the PR description"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the root names of the nested groups and the fixtures of MB and ME (#363 step 2, round 5)

This review checks commit `8117dbee`, which fixes D-1 to D-3 of round 4
(`critic-363-screen-4.md`). All three are fixed as round 4 suggested, and each mutant of round 4
that survived now fails a test: the exemption of the groups in `no_root_names` is gone (MC caught
at the new `group` case), the fixture root declares the private `mod version;` (MB caught at the
`file` case), and the private part `hid2` has its `update` in the group's `mod.rs` (ME caught).
The commit touches only `pillars.rs` and `pillars_tests.rs`, and only the expected hunks. The PR
description now names the root-name rule and the private-part guard over the whole group (D-4),
but the pushed head is `a1882ab4`, so `8117dbee` and its check are not yet behind the body.
Verdict: **ACCEPT**. Two low findings remain.

## Scope

Reviewed:

- `git show 8117dbee`: `no_root_names` (two parameters, no exemption), its call and the doc of
  `of_the_core`; the fixtures of `a_private_module_with_a_model_fails_the_guard` (`hid2.rs` and
  the `impl hid2::H2` in `mod.rs`) and `a_name_is_a_child_of_one_group_only` (root `look.rs`,
  `mod version;`, the case `group` with `p/look/mod.rs`).
- The reasoning of the new doc of `no_root_names`: a child named as a pillar fails
  `groups_in_place` first, since a child of the folder `d` matches `folders[name] == core/name`
  only when `d == core`, and `core` is no group. So dropping the exemption only takes away the
  hole of D-1; the real tree still passes.
- Last look at `refactor/pillars-docs..8117dbee` (9 commits, 136 files; the source moves are
  unchanged since round 1) against the findings of rounds 1 to 4, and the live PR body
  (`gh pr view 432`: head `a1882ab4`, draft).

Not reviewed: nextest of the whole suite and doc tests. I ran the governance filters, clippy of
the governance target, and rustfmt of `pillars.rs` and its test file.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| E-1 | low | PR #432 | The pushed head is `a1882ab4`; `8117dbee` and `b94cd75e` are local. The body names the new rules, but "Full check of the head" does not yet hold for the commit that holds them. | - | |
| E-2 | low | `tests/governance/pillars_tests.rs:373-375`, doc at `:337-340` | The asserts of `file` and `group` check only "child `version`" and "child `look`", which the message of `groups_in_place` also holds, so they do not pin the root-name rule as `root` does ("module of the root"). The doc of the test names only `app` and `version`, not a nested group. | - | |

### E-1: the pushed head

Suggested fix: push `8117dbee` and `b94cd75e` (and the round 5 report), run the full check of the
new head, and only then keep "Full check of the head" in the body.

### E-2: the asserts of the root-name cases

Suggested fix: assert `module of the root` in `file` and `group` too (or the whole message), and
add "or a nested group (`look`)" to the doc of the test. Today any error that names the child
passes; the mutants are caught only because no other check fails these fixtures.

## Status of the findings of rounds 1 to 4

| Finding | Round | Severity | Status | Evidence |
| ------- | ----- | -------- | ------ | -------- |
| R-1 | 1 | medium | fixed (round 2) | `only_declares` matches `ItemMod { content: None, .. }`; unchanged. |
| R-2 | 1 | medium | handled: guard now, layout-free rule in guard 1 (step 3) | `no_new_child_in_the_flat_layout_holds_models` with `KNOWN_FLAT` (8 entries, as the body lists); the handoff names guard 1. |
| R-3 | 1 | low | fixed (rounds 2, 3) | Unique group names, `groups_in_place`, `one_group_each`; `module_in` cannot loop. |
| R-4 | 1 | low | fixed (round 2) | One wording; unchanged. |
| N-1 | 2 | low | fixed (round 3) | M1, M2 caught (round 3). |
| N-2 | 2 | low | fixed (round 3), completed by C-2 | Models over `x.rs` and `x/`; M6 caught (round 4). |
| N-3 | 2 | low | fixed (round 3) | `plain` in the fixture; M4 caught. |
| N-4 | 2 | low | fixed | The body names the flat guard, the name rules, the inline-module exception and MODEL-3. |
| C-1 | 3 | low | fixed (rounds 4, 5) | Root modules (round 4) and now nested groups: MA caught at `:355`, the old exemption caught at `:365`. |
| C-2 | 3 | low | fixed (round 4) | Fixture `n` with its `update` in `p/f.rs`; M6 caught. |
| C-3 | 3 | low | fixed (round 4), test completed by D-3 | Models over the group's `mod.rs` and all private parts; MD caught. |
| D-1 | 4 | low | fixed | Exemption dropped; probe as case `group`; the exact parent `pillars.rs` (with the exemption) fails `a_name_is_a_child_of_one_group_only` at `:365`. |
| D-2 | 4 | low | fixed | Root `mod version;`; MB fails at `:357` (case `file`). |
| D-3 | 4 | low | fixed | `hid2` with `impl hid2::H2 { update }` in `mod.rs`; ME fails the assert at `:107`. |
| D-4 | 4 | low | fixed in the body; the push is open (E-1) | The body says "no child named like a module of the root that is no pillar, either" and "the models are collected over the group's `mod.rs` and all its private parts". |

## Checks run

All checks ran in `git archive 8117dbee` at `/data0/tmp-s4/critic-363s5`, with
`CARGO_TARGET_DIR` in that folder and `CARGO_INCREMENTAL=0`.

- `cargo test --test governance -- pillars core_update app_graph core_source code_size`: 231
  passed, 0 failed (`pillars.rs` 343 lines with docs; `code_size` passes).
- `cargo clippy --test governance -- -D warnings`: clean.
- `rustfmt +1.100.1 --check --edition 2024` of `pillars.rs` and `pillars_tests.rs`: clean.
- Mutants, each applied alone to `pillars.rs`; the file was restored after each run and checked
  with `diff -q`:

| Mutant | Result |
| ------ | ------ |
| MC exemption back (exact: `pillars.rs` of `8117dbee^` with the new tests) | caught: `a_name_is_a_child_of_one_group_only` (`:365`, case `group`) |
| MC' exemption as "kid has `dir/kid/mod.rs`" | caught: same test, `:365` |
| MB root names without `parts(&root)` | caught: same test, `:357` (case `file`) |
| ME models of the private parts without the group's `mod.rs` | caught: `a_private_module_with_a_model_fails_the_guard` (`:107`) |
| MA drop `no_root_names(core, &kids)?` | caught: `a_name_is_a_child_of_one_group_only` (`:355`) |
