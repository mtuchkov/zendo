---
status: "draft"
date: "2026-12-23"
scope: "fe8e53c6 on refactor/pillars-screen (PR #432), the fixes of C-1 to C-3 of critic-363-screen-3.md; last look at refactor/pillars-docs..fe8e53c6 and the PR description"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the root names, the flat fixture and the private parts of the groups (#363 step 2, round 4)

This review checks commit `fe8e53c6`, which fixes C-1 to C-3 of round 3
(`critic-363-screen-3.md`). C-2 and C-3 are fixed as round 3 suggested: mutant M6 (models of
`x/` only) and mutant MD (the models of one module again in `hidden_components`) now fail a test.
C-1 is fixed for the case of the probe of round 3 (a child named `app` or `version`), and
dropping the new check fails `a_name_is_a_child_of_one_group_only`. The fix takes away every
group from the root names, not only the pillars. So a nested group named like a root module that
is no pillar still passes. Nothing else changed: the commit touches the three expected files and
only the expected hunks. Verdict: **ACCEPT**. Four new low findings remain; D-1 is a hole in the
C-1 fix itself and costs one line.

## Scope

Reviewed:

- `git show fe8e53c6`: `no_root_names` and its call in `of_the_core`; `hidden_components` (with
  `defines_a_model` removed); the fixtures of `a_private_module_with_a_model_fails_the_guard`,
  `a_model_under_a_flat_child_is_found` and `a_name_is_a_child_of_one_group_only`; the handoff
  line. `git show --stat`: 3 files (`pillars.rs`, `pillars_tests.rs`, the handoff), no other
  change.
- `src/core/mod.rs` at `fe8e53c6`: 14 root modules, all `pub mod`. No child of a group has a root
  name today (the real-tree tests pass with and without the exemption, mutant MC).
- Last look at `refactor/pillars-docs..fe8e53c6` (7 commits) against the findings of rounds 1 to
  3, and the live PR body (`gh pr view 432`, head `a9703f23`, draft).

Not reviewed: nextest of the whole suite and doc tests. I ran the governance filters, clippy of
the governance target and rustfmt of `pillars.rs` with its test file.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| D-1 | low | `tests/governance/pillars.rs:140` (`no_root_names`) | The exemption `!folders.contains_key(kid)` takes away every group, not only the pillars. A nested group named like a root module that is no pillar passes: probe, root `pub mod look;` + `look.rs`, and the group `p/look/mod.rs` gives `of_the_core` Ok and `module_in(look) == ["p", "look"]`, the clash of C-1. For a pillar the exemption has no effect: `groups_in_place` already rejects a child named like a pillar. Mutant MC (no exemption) survives. | COMP-1 | |
| D-2 | low | `tests/governance/pillars.rs:137`; `pillars_tests.rs` `a_name_is_a_child_of_one_group_only` | The fixture root `mod.rs` declares only `pub mod`, so `.chain(parts(&root))` is untested: mutant MB (root names without the private modules) survives. | - | |
| D-3 | low | `tests/governance/pillars.rs:299`; `pillars_tests.rs` `a_private_module_with_a_model_fails_the_guard` | No fixture has the `update` of a private part's type in the group's `mod.rs`, so mutant ME (models without the group's `mod.rs`) survives. The doc names the `mod.rs`. | - | |
| D-4 | low | PR #432 description | The live body (head `a9703f23`) names the round 2 name rules, but not the root-name rule of `fe8e53c6` or the private-part guard over the whole group. "Full check of the head" was written before `fe8e53c6`; the commit is not pushed yet. | - | |

### D-1: nested groups with a root name

Suggested fix: drop `&& !folders.contains_key(kid.as_str())`. `groups_in_place` runs first and
already rejects each child named like a pillar, so only the nested groups lose the exemption, and
the real tree passes (MC). Add the probe as a case of `a_name_is_a_child_of_one_group_only`. If
the exemption stays, then compare with the folder: exempt only where `folders[kid] == core/kid`.

### D-2: the private root modules

Suggested fix: declare one root module of the fixture without visibility (`mod version;`), so that
the `file` case fails without `parts(&root)`.

### D-3: the `update` in the group's `mod.rs`

Suggested fix: add to the fixture a private part with a type whose `update` sits in `mod.rs`
(`impl hid2::H2 { pub fn update(&mut self) {} }` in `mod.rs`), and expect it.

### D-4: the PR description

Suggested fix: add "no child named like a root module of `src/core` that is no pillar" to the
name rules, and say that the private-part guard takes the models of the whole group; push, and
run the full check of the new head before the body claims it.

### Remark (no finding)

The doc of `of_the_core` lists the name rules but not the new root-name rule; `no_root_names`
has its own doc, so this is no defect. The commit message names `ui` as a root module that is no
pillar; `ui` is in `NO_PILLAR` and so is caught (a child named `ui` or `shared` fails).

## Status of the findings of rounds 1 to 3

| Finding | Round | Severity | Status | Evidence |
| ------- | ----- | -------- | ------ | -------- |
| R-1 | 1 | medium | fixed (round 2) | `only_declares` matches `ItemMod { content: None, .. }`; unchanged. |
| R-2 | 1 | medium | handled: guard now, layout-free rule in guard 1 (step 3) | `no_new_child_in_the_flat_layout_holds_models` with `KNOWN_FLAT`, the models over the whole child (M5, M6 caught). The handoff says guard 1 makes the rule independent of the layout. |
| R-3 | 1 | low | fixed (rounds 2, 3) | Unique group names, `groups_in_place`, `one_group_each`; `module_in` cannot loop (round 3). |
| R-4 | 1 | low | fixed (round 2) | One wording, unchanged. |
| N-1 | 2 | low | fixed (round 3) | M1, M2 caught (round 3). |
| N-2 | 2 | low | fixed (round 3), completed by C-2 | Models over `x.rs` and `x/`; now also tested for `x.rs` (M6 caught). |
| N-3 | 2 | low | fixed (round 3) | `plain` in the fixture; M4 caught. |
| N-4 | 2 | low | fixed (pushed) | The live body names the flat guard with `composer`, the round 2 name rules, the inline-module exception and MODEL-3. The round 4 text is open: D-4. |
| C-1 | 3 | low | fixed for root modules that are no group; open for nested groups | MA (drop `no_root_names`) caught by `a_name_is_a_child_of_one_group_only`. Hole: D-1. |
| C-2 | 3 | low | fixed | Fixture `n` with its `update` in `p/f.rs`; M6 caught. The handoff names `chat_input.rs`, `composer_msg` and `window`. |
| C-3 | 3 | low | fixed | `hidden_components` takes the models over the group's `mod.rs` and all its private parts; fixture `sib` + `sib_msg`; MD caught. Gap in the test: D-3. |

## Checks run

All checks ran in `git archive fe8e53c6` at `/data0/tmp-s4/critic-363s4`, with
`CARGO_TARGET_DIR` in that folder and `CARGO_INCREMENTAL=0`.

- `cargo test --test governance -- pillars core_update app_graph core_source code_size`: 231
  passed, 0 failed (`pillars.rs` is 348 lines with its docs; `code_size` passes).
- `cargo clippy --test governance -- -D warnings`: clean.
- `rustfmt +1.100.1 --check --edition 2024 tests/governance/pillars.rs`: clean.
- Mutants, each applied alone to `pillars.rs`, filters `pillars core_update app_graph
  core_source`; the file was restored after each run and checked with `diff -q`:

| Mutant | Result |
| ------ | ------ |
| MA drop `no_root_names(core, &kids, &folders)?` | caught: `a_name_is_a_child_of_one_group_only` |
| MB root names without `parts(&root)` | **survives** (D-2) |
| MC no exemption `!folders.contains_key(kid)` | survives; the exemption is a hole, not a guard (D-1) |
| MD `hidden_components` with the models of one module again | caught: `a_private_module_with_a_model_fails_the_guard` |
| ME models of the private parts without the group's `mod.rs` | **survives** (D-3) |
| M6 flat guard with the models of `x/` only (round 3) | caught: `a_model_under_a_flat_child_is_found` |

- Probe D-1 (a test appended to `pillars_tests.rs` in the archive, then removed): root
  `pub mod look;\npub mod p;` with `look.rs`, `p/mod.rs` = `pub(super) mod look;`,
  `p/look/mod.rs` = `pub(super) mod fonts;`. Result: `of_the_core` is `Ok`,
  `module_in(look) == ["p", "look"]`.
