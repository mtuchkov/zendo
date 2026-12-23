---
status: "draft"
date: "2026-12-23"
scope: "888b10d8 on refactor/pillars-screen (PR #432), the fixes of N-1 to N-3 of critic-363-screen-2.md; last look at refactor/pillars-docs..888b10d8 and the PR description"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the names of the children of the groups and the flat-layout guard (#363 step 2, round 3)

This review checks commit `888b10d8`, which fixes N-1 to N-3 of round 2
(`critic-363-screen-2.md`). All three fixes do what round 2 suggested. Their tests catch each
mutant that drops a new check, and the per-module guard of round 2 is caught again. The known
list of the guard matches the tree: an independent scan finds exactly the 8 entries of
`KNOWN_FLAT`. With both name checks, `module_in` cannot loop: a group's name can be a child only
in the folder just above its own folder, and only once, so the chain of `module_in` climbs the
folder tree and ends. Verdict: **ACCEPT**. Three new low findings remain. The largest is C-1:
the name check compares the children with the groups, not with the root modules of `src/core`. A
probe shows that a pillar child named `app` passes, and the root component `app` then gets the
module path `["p", "app"]`.

## Scope

Reviewed:

- `git show 888b10d8`: `of_the_core`, `one_group_each`, `groups_in_place`, `groups`,
  `group_and_inner`, `models_under_a_flat_child`, `defines_a_model` and its new helpers
  (`module_files`, `trees`, `models_of`, `defined`), the module doc of `pillars.rs`, the two
  tests in `pillars_tests.rs`, `KNOWN_FLAT`, and the handoff line.
- The known list. A separate script (regex, not the `syn` code under test) lists each child in
  the `x.rs` + `x/` layout of `agent`, `codenav`, `docs`, `media`, `screen` and `screen/look`.
  It collects the models over all files of the child (`impl T { fn update }` and a free
  `update(&mut T, …)`), then the top structs and enums of each visible module. Result:
  `chat_input::{composer, tools}`, `nav::{comments, hover, occ}`, `library::peek`,
  `tabs::{sessions, whose}`. That is 8 entries, the same as `KNOWN_FLAT`. `window` and
  `editor::read` hold an `update` of a model that is defined elsewhere (`Composer`, and `Writer`
  in the private `editor::writer`). They define no model, so they are correctly not listed.
- `Composer` has its `update` in `composer_msg.rs` (method), in `window.rs` (free fn), and in
  `chat_input.rs` itself (free fn, line 62). See C-2.
- `module_in` termination. `groups_in_place` requires `folders[kid] == dir/kid` for each child
  that names a group. `one_group_each` gives each name one parent folder. `folders` gives each
  group name one folder. So each step of `module_in` goes from a group to the group of the
  parent folder, and the steps end at a pillar.
- The private parts of each group. A second scan collects the models over the group's `mod.rs`
  and its private parts. No private part defines a type that has an `update` in a sibling, so
  C-3 has no case today.
- Last look at `refactor/pillars-docs..888b10d8` (5 commits, 134 files). `7957a54a` and
  `324cc12a` are the commits that round 1 reviewed. `bc5476a8` is the commit that round 2
  reviewed. `08c427d3` adds the round 1 report. The version bump of each commit no longer
  applies (`787744bc ci!: drop the version bump of each commit` on the base).
- The PR description: `gh pr view 432` (head `08c427d3`, not yet pushed with `888b10d8`) and
  the draft `/tmp/pr-363-screen.md`.

Not reviewed: nextest of the whole suite and doc tests. I ran the governance filters, clippy of
the governance target, and rustfmt of the two changed test files.

## Status of the findings of rounds 1 and 2

| Finding | Round | Severity | Status | Evidence |
| ------- | ----- | -------- | ------ | -------- |
| R-1 | 1 | medium | fixed (round 2) | `only_declares` matches `ItemMod { content: None, .. }`. Unchanged in `888b10d8`. |
| R-2 | 1 | medium | fixed (round 2), made stronger in round 3 | Guard `no_new_child_in_the_flat_layout_holds_models` now collects models over the whole child: 8 entries, true. |
| R-3 | 1 | low | fixed (round 2), widened in round 3 | The `above` comparison is replaced by `groups_in_place`. The own name and the groups above are still caught (`the_names_of_the_groups_are_their_own` passes; mutant M7, the old ancestor-only rule, is caught). |
| R-4 | 1 | low | fixed (round 2) | Wording unchanged in `888b10d8`. |
| N-1 | 2 | low | fixed | `groups_in_place` and `one_group_each`. Mutants M1 and M2 are caught by `a_name_is_a_child_of_one_group_only`. See C-1 for the root modules, which the round 2 fix does not cover. |
| N-2 | 2 | low | fixed (stronger option) | `models_under_a_flat_child` takes `models_of` over `x.rs` and `x/`. It finds `chat_input::composer`. Module doc, handoff and `KNOWN_FLAT` name it. Mutants M3 and M5 are caught. See C-2 for M6. |
| N-3 | 2 | low | fixed | Fixture has `plain` (no model) and `m` with its `update` in the private `m_msg`. M4 (no model filter) now fails the fixture too, not only the real tree. |
| N-4 | 2 | low | fixed in the draft, not pushed | `/tmp/pr-363-screen.md` names the flat guard with `composer`, the name rules ("no child named like a group outside its parent folder, no name a child of two groups"), the inline-module exception and MODEL-3. The live PR body still has the old text; the push of the draft is pending. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| C-1 | low | `tests/governance/pillars.rs:94` (`of_the_core`) | The name check compares the children with the groups only, not with the root modules of `src/core` (`app`, `ui`, `shared`, `version`, `ending`, `leaving`, …). A pillar child named `app` passes. `module_in(app)` then gives `["p", "app"]` for the root component, and the child and the root component have one name. | COMP-1 | |
| C-2 | low | `tests/governance/pillars_tests.rs:227` (`a_model_under_a_flat_child_is_found`); `.agents/handoffs/fix-graph-parent-reads.md:222-223` | Mutant M6, the models of `x/` only, without `x.rs`, survives. The doc says "the `update` in any file of the child", but no fixture has an `update` in `x.rs`. In the tree `Composer` also has its `update` in `chat_input.rs`, but `composer_msg` covers it. The handoff line names `composer_msg` and `window` and leaves out `chat_input.rs`. | - | |
| C-3 | low | `tests/governance/pillars.rs:268-283` (`hidden_components`, `defines_a_model`) | `hidden_components` still tests one module at a time. A private part whose type has its `update` in a sibling part escapes `a_pillar_declares_each_component_visibly`. This is the gap that N-2 closed for the flat guard. No case today (scanned). | COMP-1 | |

### C-1: children named like a root module

Probe (appended to `pillars_tests.rs` in the archive, then removed): `p/mod.rs` =
`pub(super) mod app;\npub(super) mod version;`, with `p/app.rs`, `p/version.rs`, `app/mod.rs` and
`version.rs`. Result: `of_the_core` is `Ok`. `module_in(app)` is `["p", "app"]`.
`module_in(version)` is `["p", "version"]`. `component_in([app, x])` is `Some("app")`. No child
has a root name today (checked against `src/core/mod.rs`).

Suggested fix: in `of_the_core`, read the modules that `src/core/mod.rs` declares, take away the
pillars, and fail when a child of a group has one of those names. Add the probe as a case of
`a_name_is_a_child_of_one_group_only`. The fixture core then needs a `mod.rs`.

### C-2: the `update` in `x.rs`

Suggested fix: add `("p/f/n.rs", "pub struct N;\n")`, `pub(super) mod n;` and
`impl n::N { pub fn update(&mut self) {} }` in `p/f.rs` to the fixture, and expect `mod n`.
In the handoff line, write "whose `update` sits in `chat_input.rs`, `composer_msg` and
`window`", or "in other files of the child" as the module doc does.

### C-3: private parts with the `update` in a sibling

Suggested fix: in `hidden_components`, collect `models_of` over the group's `mod.rs` and the files
of all its private parts. Then report each private part that defines one of those types, as
`models_under_a_flat_child` now does. Add a fixture case with the `update` in a sibling part.

### Remark (no finding)

The `cross` case of `a_name_is_a_child_of_one_group_only` cannot fail on its own. Every pair of
pillars that name each other also has a child named like a pillar, so `groups_in_place` rejects
it the same way as the `pillar` case. Its assertion `contains("child `")` accepts that message.
The case documents the overflow of round 2. It is correct, but it adds no power.

## Checks run

All checks ran in `git archive 888b10d8` at `/data0/tmp-s4/critic-363s3`, with
`CARGO_TARGET_DIR` in that folder and `CARGO_INCREMENTAL=0`.

- `cargo test --test governance -- pillars core_update app_graph core_source code_size`: 231
  passed, 0 failed (`code_size` included: `pillars.rs` is 327 lines with its docs, inside the
  limit of lines of code).
- `cargo clippy --test governance -- -D warnings`: clean.
- `rustfmt +1.100.1 --check --edition 2024 tests/governance/pillars.rs` (with its `#[path]`
  test file): clean.
- Mutants, each applied alone to `pillars.rs`, filters `pillars core_update core_source
  app_graph`. The file was restored after each run and checked with `diff -q`:

| Mutant | Result |
| ------ | ------ |
| M1 drop `groups_in_place(&kids, &folders)?` | caught: `a_name_is_a_child_of_one_group_only`, `the_names_of_the_groups_are_their_own` |
| M2 drop `one_group_each(&kids)?` | caught: `a_name_is_a_child_of_one_group_only` |
| M3 guard back to `defines_a_model(&folder, m)` (per module) | caught: `a_model_under_a_flat_child_is_found`, `no_new_child_in_the_flat_layout_holds_models` |
| M4 guard without the model filter | caught: both guard tests (N-3 closed) |
| M5 models of `x.rs` only (no `sources(&folder, …)`) | caught: both guard tests |
| M6 models of `x/` only (no `x.rs`) | **survives** (C-2) |
| M7 name check only for the own group and groups above (`dir.starts_with(group)`) | caught: `a_name_is_a_child_of_one_group_only` |

- Probe C-1, described above.
- The independent scans of the flat children (8 entries, the same as `KNOWN_FLAT`) and of the
  private parts (none) are described in Scope.
