---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-docs..refactor/pillars-screen (7957a54a core, 324cc12a runtime), #363 step 2, the Screen and input pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the Screen and input pillar (#363 step 2)

This review covers the two commits that move the nine Screen and input modules into
`src/core/screen/`, the look group to `src/core/screen/look/mod.rs` with its children `fonts` and
`picker`, and the three runtime handlers into `src/runtime/screen/`. The range also adds two
governance rules: nested groups in `tests/governance/pillars.rs`, and declaration-only files in
`tests/governance/app_graph/tea.rs`. The move is pure and complete. Every renamed file is
unchanged except the `mod`/`use` lines, the `#[path]` of `look/mod_tests.rs` and the `pub(super)`
→ `pub(in crate::runtime)` items. The only other source changes are imports. No snapshot or
baseline changes, and no type name changes. Once the node names are mapped, the graph files are
the same, apart from the order inside two lines. Every mutant of the new rules is caught. Verdict:
**REJECT**, for R-1: the declaration-only rule takes an inline `mod x { … }` as a declaration,
so a component whose code sits in an inline module drops out of `tea_components_without_shape`
(a probe confirms it). The fix is one pattern. R-2 is a trap of the nested-group rule that the
next moves will likely spring.

## Scope

Reviewed:

- `git diff -M` of the range. 27 core and 5 runtime renames. Each renamed file is unchanged
  except `look/mod.rs` (the `mod` lines and `use fonts::FontTip; use picker::ThemePicker;`),
  `look/mod_tests.rs`, `copy_worker.rs`, `perform_fonts.rs` and the runtime `pointer.rs` and its
  tests (imports and `pub(in crate::runtime)`). A script lists every `+`/`-` line of the other
  files under `src/` and `tests/` (governance and graph files excluded) that is not a `use`/`mod`
  line or a path list. Only the `use` lists of `app/cmd.rs`, `app/msg.rs`, `runtime/perform*.rs`
  and the two `super::screen::copy_worker` paths of `runtime/services.rs` show up. All of them are
  paths.
- Stale paths: no `src/core/<moved>.rs`, `src/runtime/{copy_worker,perform_fonts,pointer}`,
  `crate::core::<moved>` or `zendo::core::<moved>` outside earlier critic reports. The front
  matter of `docs/zendo/panes/side-panels.md` keeps its historical note `src/core/side.rs`, as
  the report says. `docs/zendo/panes/selection.md` names the new test path.
- `tests/app-graph.{md,dot}`: I map the new names back (`core::screen::look::x` → `core::x`,
  `core::screen::` → `core::`, `runtime::screen::` → `runtime::`, the same for `src/` paths) and
  compare the sorted lines. The `.dot` is the same. In the `.md`, two lines differ only by the
  order of their items (the `core/root` row of `tea_edges_past_the_parent` and the
  `runtime::perform` row): the same sets.
- Visibilities. `src/core/screen/mod.rs`: `copies`, `pointer`, `rekey`, `status`, `tips` are
  `pub`, and integration tests name each one (`tests/code_nav/code_comments.rs`,
  `ui_panes/interactivity.rs`, `ui_panes/key_hints.rs`, `sessions_term/core_messages.rs`,
  `ui_panes/tips.rs`). `look` is `pub(crate)` (runtime `perform`, `terminal_effects`); `help`,
  `key_seq`, `side` are `pub(in crate::core)`. In `look/mod.rs`, `fonts` is `pub(crate)` (runtime
  `perform_fonts`) and `picker` is `pub(in crate::core::screen::look)`. In the runtime,
  `pub mod pointer` is needed because `tests/sessions_term/core_messages.rs` uses
  `zendo::runtime::screen::pointer::Mouse`; `copy_worker` and `perform_fonts` are `pub(super)`.
  Each one is the narrowest that compiles with these users.
- `project-structure.toml`: both entries match `pillars-structure.diff` word for word, at the
  places the diff gives (after `codenav`, before `media`).
- The governance rules: `pillars.rs` (`children`, `component_in`, `module_in`/`module_of`,
  `groups`, `group_and_inner`, `hidden_components`), `core_source.rs` (`component_files`,
  `names_a_neighbor`), `core_update.rs` (`of_the_pillars`, `child`), the users of `pillars::*`
  (`ticket_parts_in`, `doors::of_the_files`, `app_graph::component`, `tea::enum_of`), and
  `tea.rs` (`only_declares`, `shapes`, `without_shape`).
- Coverage of `fonts`, `picker`, `look` and the nine modules. Component tree: `fonts` and
  `picker` keep parent `look`, the other nine keep parent `root`, and there is no `screen` node.
  MODEL-3: `look` = `[screen, look]` with `look/mod.rs`, `fonts`/`picker` have their own files.
  COMP-2: `look` is a parent, `fonts`/`picker` are components with their files. The door check
  reads every file of `src/core`, so it does not depend on paths. `Look` is still not in its
  hand list, which the handoff leaves to guard 1. In the guard, each group's `mod.rs` is read.
  The only nested `mod.rs` in a pillar is `src/core/screen/look/mod.rs`, so no other child
  became a group by accident.

Not reviewed: the full nextest suite and clippy. The implementer's logs cover them, and this
review ran the governance binary only. The `ui` views and `app` parts that stay in the root
(the open item of the milestone holds them there).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `tests/governance/app_graph/tea.rs:148-151` | `only_declares` takes every `syn::Item::Mod` as a declaration, also an inline `mod x { … }` with a body. A file whose code sits only in inline modules is dropped, and its component leaves `tea_components_without_shape` with no trace. | COMP-1 | |
| R-2 | medium | `tests/governance/pillars.rs:110-117` (`group_and_inner`) | Whether a child of a pillar counts as a group depends on its file layout. `look/mod.rs` is a group, but `nav.rs` + `nav/` in `codenav`, with `pub mod comments; pub mod hover; pub mod occ;`, each with a model and an `update`, is one component (`nav`: models `Comments`, `Hover`, `Nav`, `Occ`). A pure rename `nav.rs` → `nav/mod.rs`, which the move lessons prescribe for groups, would split the component and change the graph and baselines. A `look.rs` + `look/` layout would quietly merge `fonts` and `picker` again. | COMP-1 | |
| R-3 | low | `tests/governance/pillars.rs:36-40, 78-85` | `children()` keys each group by its bare name. Two groups with the same name overwrite each other with no error. A child named like its own group, or like a group above it, makes `module_in` recurse without end (stack overflow), where the old `module_of` gave `[p, p]`. | - | |
| R-4 | low | `tests/governance/pillars.rs:11`; `tests/governance/app_graph.rs:699-700`; `tests/governance/core_update.rs:456-458, 1022`; `tests/governance/app_graph/tea.rs:146-147` | The words disagree. `pillars.rs`, `app_graph.rs` and `core_update.rs` call the pillar with no group "a component with no model" or "a component with its `mod.rs` alone", but `tea.rs` calls it "no component". The doc of `ticket_parts_in` still says "each pillar and its child components", where the map now holds each group. | - | |

### R-1: an inline module is no declaration

Probe: a fixture `("core::q", "mod inner { pub struct Q; impl Q { pub fn update(&mut self) {} } }\n")`
with `tree()` of `tea_tests.rs` gives `tea_components_without_shape` = `[]` on the branch. Before
the rule it gave `core/q (no model, no `Msg`, no view)`. `walk` goes into inline module bodies, so
these items are part of the shape.

Suggested fix: match `syn::Item::Mod(syn::ItemMod { content: None, .. }) | syn::Item::Use(_)` in
`only_declares`, and add the probe as a case of `a_module_that_only_declares_modules_has_no_shape`
(a file with an inline module still gives an item). I applied this fix in my copy: the probe
passes, and all 146 `app_graph`/`tea_tests` tests stay green, also
`the_numbers_of_the_graph_of_the_app_only_go_down`.

### R-2: the group rule depends on the layout

Suggested fix: make the rule independent of the layout. In `group_and_inner`, also take a child
whose `<kid>.rs` sits beside a `<kid>/` folder as a group, and read the declarations of
`<kid>.rs`. That splits `nav` (and maybe others) into components and changes numbers, so it needs
its own step. The minimum for this PR is a guard beside `hidden_components`: list each child of a
group in the `x.rs` + `x/` layout that declares a visible module that defines a model. Today that
list would hold `codenav/nav` (`comments`, `hover`, `occ`). Then record that as known in the
handoff or in an existing issue (no new exception), so the asymmetry cannot grow silently. Also
say in the module doc of `pillars.rs` that only the `mod.rs` layout makes a group.

### R-3: groups keyed by name

Suggested fix: assert while `of_the_core` builds the map that each group name is unique and that
no child has the name of a group above it, with a message that names both paths. Or key the
groups by their module path. Either way `module_in` cannot loop.

### R-4: wording

Suggested fix: say the same thing in all of them. For example: "a pillar with no group has no
code of its own: the module checks see it as a component with its `mod.rs` alone, and the TEA
keys of the graph skip it (`only_declares`)". Change the doc of `ticket_parts_in` to "each group
and its child components".

## Checks run

All checks ran in an archive of `refactor/pillars-screen` at `/data0/tmp-s4/critic-363s`, with
`CARGO_TARGET_DIR` set to that folder and `CARGO_INCREMENTAL=0`.

- `cargo test --test governance -- pillars core_source core_update app_graph`: 224 passed, 0
  failed.
- Mutants of the new rules. Each one is applied alone and the file is restored from the branch
  afterwards. All ten are caught:

| Mutant | Failing tests |
| ------ | ------------- |
| M1 `component_in` back to two levels | `a_child_of_a_group_in_a_pillar_is_its_component`, `the_children_of_a_group_in_a_pillar_are_checked`, `the_groups_are_the_module_…`, `the_numbers_of_the_graph_…` |
| M2 `group_and_inner` finds no inner groups | 6, among them the guard test, the MODEL-3 test and the real-tree test |
| M3 `module_in` not recursive | `a_group_in_a_pillar_has_children_of_its_own`, `a_child_of_a_group…`, COMP-2 test, numbers |
| M4 guard reads pillars only | `a_private_module_with_a_model_in_a_group_of_a_pillar_fails_the_guard` |
| M5 `of_the_pillars` keeps the group child | `the_children_of_a_group_in_a_pillar_are_components_of_their_own` |
| M6 `component_files` keeps a group as a component | `a_component_names_no_neighbor`, `the_children_of_a_group_in_a_pillar_are_checked` |
| M7 `look` not a parent in `names_a_neighbor` | `the_children_of_a_group_in_a_pillar_are_checked` |
| M8 `only_declares` always false | `a_module_that_only_declares_modules_has_no_shape`, `the_numbers_of_the_graph_…` |
| M9 `only_declares` also takes `const` | `a_module_that_only_declares_modules_has_no_shape` |
| M10 `names_a_neighbor` reads one name after the pillar | `a_component_names_no_neighbor`, `the_children_of_a_group_in_a_pillar_are_checked` |

- The R-1 probe on the branch fails (`inline: []`). With the suggested fix it passes, along with
  the 146 `app_graph` tests.
- The graph comparison and the stale-path greps are described under Scope.
