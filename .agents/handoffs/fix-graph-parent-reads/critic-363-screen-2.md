---
status: "draft"
date: "2026-12-23"
scope: "bc5476a8 on refactor/pillars-screen (PR #432), the fixes of R-1 to R-4 of critic-363-screen-1.md; skim of refactor/pillars-docs..bc5476a8"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the fixes of the group rules of the pillars (#363 step 2, round 2)

This review checks commit `bc5476a8`, which fixes R-1 to R-4 of round 1
(`critic-363-screen-1.md`) as the main session decided. The commit also changes
`core_update::of_the_pillars`, which nobody asked for: it drops a component whose files only
declare modules. All four fixes do what was decided, and their tests catch the mutants. The
MODEL-3 change cannot hide code that the check must see. The known list of the guard is true:
the tree gives exactly those 7 entries. Verdict: **ACCEPT**. Four new low findings remain. The
largest is N-1: the R-3 check covers only the names of the groups above a child, so a child
named like another pillar still gives a wrong module path, and two such children still overflow
the stack. A probe confirms it.

## Scope

Reviewed:

- `git show bc5476a8`: `pillars.rs` (`only_declares`, `of_the_core`, `groups`,
  `group_and_inner`, `models_under_a_flat_child`, the module doc), `pillars_tests.rs`,
  `core_update.rs` (`of_the_pillars`, the MODEL-3 test, two docs), `app_graph.rs`, `tea.rs`,
  `tea_tests.rs`, and the handoff line.
- The known list. I listed each child in the `x.rs` + `x/` layout of the groups `agent`,
  `codenav`, `docs`, `media`, `screen` and `screen/look`, with its visible modules, and grepped
  their subtrees for `fn update`. Models defined in the module:
  `codenav::nav` → `comments`, `hover`, `occ`; `agent::chat_input` → `tools`; `docs::library` →
  `peek`; `docs::tabs` → `sessions`, `whose`. That is 7 entries, the same as `KNOWN_FLAT`. The
  visible modules that have no model there are `chat_input::{composer, window}`,
  `transcript::{laid, lay}`, `editor::read`, `library::{disk, field, new, ops, prompt, view,
  worktree}` and `tabs::{history, saved}`. `window` and `editor::read` hold a free
  `update(&mut Composer | &mut Writer, …)`, but the type is defined in another module (N-2).
- The MODEL-3 change. A group's files are its `mod.rs` and every file of its folder that belongs
  to no child, so a private part with code keeps the group in the list. A visible child with
  the models is a component of its own, so dropping the group's `mod.rs` hides nothing. The
  check drops a component only when all its files hold nothing but `mod x;` and `use`. Such
  files define no model and change none, so `only_update_changes_the_model` loses nothing.
  `#[path]` parts outside the folder were never in a group's files, before or after this
  commit. Today the rule drops only `screen`.
- The wording (R-4): no "component with no model", "`mod.rs` alone" or "each pillar and its
  child" is left in `tests/governance`.
- A skim of `refactor/pillars-docs..bc5476a8`. Its other commits, `7957a54a` and `324cc12a`,
  are the same commits that round 1 reviewed. I also read `gh pr view 432`.

Not reviewed: clippy, nextest, and the full governance binary. I ran only the filters
`pillars core_update app_graph core_source`. The docs of `docs/zendo` did not change.

## Status of the findings of round 1

| Finding | Decision | Status | Evidence |
| ------- | -------- | ------ | -------- |
| R-1 | one-pattern fix plus the probe | fixed | `only_declares` matches `ItemMod { content: None, .. }`. The probe `core::r` is a case of `a_module_that_only_declares_modules_has_no_shape`. The old pattern (M1) fails it. |
| R-2 | guard, doc sentence, handoff line | fixed | `no_new_child_in_the_flat_layout_holds_models` with `KNOWN_FLAT` (7 entries, true). The module doc names the four children. The handoff says that guard 1 makes the rule independent of the layout. M2 and M8b are caught. See N-2 and N-3. |
| R-3 | unique group names; no child named like its group or a group above | fixed as decided | `of_the_core` returns an error that names both paths, and `children()` panics with it. M4b, M5 and M6 are caught. See N-1 for a case that the decision does not cover. |
| R-4 | one wording | fixed | "a pillar with no group is no component" in `pillars.rs`, `app_graph.rs`, `core_update.rs` and `tea_tests.rs`. `ticket_parts_in` and `component_of` say "each group". |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| N-1 | low | `tests/governance/pillars.rs:97` (`of_the_core`) | The name check compares a child only with its own group and the groups above it. A child of pillar `p` named `q`, where `q` is another pillar, passes: `module_in(q)` then gives `["p", "q"]`. If pillar `q` also has a child named `p`, `module_in` overflows the stack, the case that R-3 meant to end. Two groups can also declare children with the same name, and `module_in` then picks one of them. | - | |
| N-2 | low | `tests/governance/pillars.rs:154-172` (`models_under_a_flat_child`), `pillars_tests.rs` `KNOWN_FLAT` | The guard tests one module at a time (`defines_a_model(&folder, m)`). `agent::chat_input::composer` defines `Composer`, whose `update` sits in the private `composer_msg`, and `window` has a free `update(&mut Composer, …)`. So the main model of `chat_input` sits in a visible module that is not on the list. The list is true, but the claim "the children with models" in the doc and the handoff leaves out `composer`. Guard 1 will meet it. | COMP-1 | |
| N-3 | low | `tests/governance/pillars_tests.rs` `a_model_under_a_flat_child_is_found` | The fixture has no visible module without a model under the flat child. So dropping the model filter of the guard (M2) passes the fixture, and only the real-tree list catches it. | - | |
| N-4 | low | PR #432 description | The description does not tell what `bc5476a8` adds. The declaration rule now applies to MODEL-3 too and no longer counts inline modules, there is a guard for the flat layout, and there is a name check of the groups. "Full check of the head" was written before this commit. | - | |

### N-1: names of children against all groups

Probe in `pillars_tests.rs`, with the `fixture_core` and `write_all` helpers of the commit:

- `p/mod.rs` = `pub(super) mod q;`, `p/q.rs`, `q/mod.rs` = `pub(super) mod x;`, `q/x.rs`:
  `of_the_core` is `Ok`, and `module_in(&map, "q")` is `["p", "q"]`.
- Change `q/mod.rs` to `pub(super) mod p;` and add `q/p.rs`: `of_the_core` is `Ok`, and
  `module_in(&map, "p")` ends in `thread … has overflowed its stack`.

Suggested fix: in `of_the_core`, fail when a name is declared as a child of more than one group.
Also fail when a group's name is declared as a child anywhere except in the `mod.rs` of its
parent folder. The test can collect `(kid, dir.join(kid))` for every group and compare it with
the group folders. That replaces the `above` comparison, and `module_in` can then not loop. Add
both probe cases to `the_names_of_the_groups_are_their_own`. Today no name is declared twice
(checked), so no number changes.

### N-2: a model whose `update` lives in a sibling module

Suggested fix: the smallest fix is to add `agent::chat_input::composer` (model `Composer`,
`update` in `composer_msg` and `window`) to the handoff line and to the module doc of
`pillars.rs`, so that guard 1 knows it. For a stronger guard, `models_under_a_flat_child` can
collect `Models` over all files of the flat child (`x.rs` and `x/`), then report each visible
module that defines one of those types. That adds the entry
`src/core/agent/chat_input.rs: mod composer`.

### N-3: the fixture does not test the model filter

Suggested fix: add `("p/f.rs", "pub(super) mod k;\npub(super) mod plain;\nmod part;\n")` and
`("p/f/plain.rs", "pub struct P;\n")` to the fixture. The expected list stays `[… mod k]`, and
M2 then fails the fixture too.

### N-4: PR description

Suggested fix: add one item under "Governance rules the move needed". It should name the guard
of the flat layout and its known list, the name check of the groups, the inline-module exception
of `only_declares`, and the MODEL-3 drop of a component that only declares modules. Refresh
"Checks" for the new head.

## Checks run

All checks ran in `git archive bc5476a8` at `/data0/tmp-s4/critic-363s2`, with
`CARGO_TARGET_DIR` in that folder and `CARGO_INCREMENTAL=0`.

- `cargo test --test governance -- pillars core_update app_graph core_source`: 227 passed, 0
  failed.
- Mutants, each applied alone, with the file restored afterwards (checked with `diff`):

| Mutant | Result |
| ------ | ------ |
| M1 `only_declares` back to `syn::Item::Mod(_)` | caught: `a_module_that_only_declares_modules_has_no_shape` |
| M2 guard without the `defines_a_model` filter | caught: `no_new_child_in_the_flat_layout_holds_models` only (N-3) |
| M3 guard without `folder.is_dir()` | survives. It is equivalent: with no folder, the modules of `x.rs` have no files under `dir/x/`, so `defines_a_model` is false |
| M4b `map.insert` result ignored (no uniqueness) | caught: `the_names_of_the_groups_are_their_own` |
| M5 clash check without `above` | caught: `the_names_of_the_groups_are_their_own` |
| M6 clash check without the own name | caught: `the_names_of_the_groups_are_their_own` |
| M7 `of_the_pillars` keeps a component that only declares | caught: `the_children_of_a_group_in_a_pillar_are_components_of_their_own` |
| M8b one entry of `KNOWN_FLAT` changed | caught: `no_new_child_in_the_flat_layout_holds_models` (removing an entry fails to compile: the array has a fixed length) |

- The N-1 probes: cross-named children overflow the stack, and a child named like another
  pillar gives `module_in(q) = ["p", "q"]`.
