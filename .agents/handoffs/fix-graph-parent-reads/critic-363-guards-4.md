---
status: "draft"
date: "2026-12-23"
scope: "commits 9d9d1cf5 and 1455c285 on refactor/pillars-guards (PR #435; #363 step 3: round 3 lows, part B group rule)"
reviewer: "critic with a new context (round 4)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 9d9d1cf5 and 1455c285, the group rule of a pillar in both layouts

This review checks the fixes of T-1 and T-2 of round 3 (9d9d1cf5) and the group rule of part B
(1455c285): a visible module of a group that defines a model is a child component, in `x/mod.rs`
and in `x.rs` + `x/`; a group may keep its own model in a re-exported private part; a visibility
names no neighbour. The rule is right and each part of it is pinned by a test: all five mutants
fail the governance suite. The visibility fix is right. Each rise in the baselines that I sampled is
a real item of a new component. But the change leaves one check behind: the MODEL-3 check of the
changers (`model_changers`, `core_update.rs`) does not see the model of the new component `composer`.
That model's `update` sits in a file of its parent, and `child` does not follow `#[path]`. So 36 doors
of `Composer` stay out of the count, while the commit says every number is a true value. **Verdict: REJECT** (F-1, F-2).

## Scope

Reviewed: `git show 9d9d1cf5` and `git show 1455c285`, each file; `tests/governance/pillars.rs`,
`pillars_tests.rs`, `core_update.rs` (`components`, `of_the_pillars`, `child`,
`only_update_changes_the_model`), `core_source.rs` (`neighbors`, `component_files`),
`core_source/paths.rs` (`module_of`, `included_by`); the sources of the new groups
(`agent/chat_input.rs` and its folder, `codenav/nav.rs`, `docs/library.rs`, `docs/tabs.rs`,
`docs/tabs/sessions.rs`); the diffs of `tests/app-graph.md` for each changed key; the round 3 review
(`.agents/handoffs/fix-graph-parent-reads/critic-363-guards-3.md`); the report
`/tmp/s4-impl-363-guards-b.md`.

Not reviewed: each of the 39 new items of `graph_core_cross_edges` one by one (I read the list; see
below); the blocked door-parents patch (not committed).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| F-1 | high | `tests/governance/core_update.rs:552-569` | `only_update_changes_the_model` takes as models of a component only the types with an `update` in its own files. `Composer::update` sits in `chat_input/composer_msg.rs`, a part of the parent, so the component `composer` has no model in the check. Its 2 fields and 16 `&mut self` functions in `composer.rs` with `pub(in crate::core::agent::chat_input)` are not counted. That visibility stayed inside the old home `chat_input`. It reaches outside the new component `composer`. `model_changers` stays 1 while the true value is 19 (37 with F-2). | MODEL-3, COMP-2 | |
| F-2 | medium | `tests/governance/core_update.rs:131-146` (`child`) | `child` takes a child's file and its folder, but not the sibling files that the child includes with `#[path]`. So `at.rs`, `chips.rs`, `chip_view.rs`, `slash.rs` and `draft.rs`, all modules of `composer` (`core_source::paths::module_of` and the graph both say so), count as parts of the group `chat_input`. Their 18 `pub(in crate::core::agent::chat_input)` `&mut self` doors of `Composer` stay inside the "home" of the group and are not counted. Before 1455c285 `composer` was no component, so this case did not arise. | MODEL-3 | |
| F-3 | medium | `tests/governance/pillars.rs:332-357` (`hidden_components`, `re_exported`) | The exemption for "the model of the group in a re-exported private part" has no bound. Any private module whose model the main file re-exports passes the guard: `mod music; pub use music::Music;` in a pillar hides a child component as a part. No test shows that a second re-exported model, or one next to a model of the main file, still fails. | COMP-1, PILLAR-4 | |
| F-4 | low | `src/core/agent/chat_input/composer.rs:5-6`, `tests/core-baseline.toml:28-32,87` | 4 of the 12 `component_neighbors` items depend on the path only, not on the parent. `super::AtKey`, `super::AtPick` and `super::Slash` are types of `composer` itself (`composer::at`, `composer::slash`) that `chat_input` re-exports. `super::Chip` is `shared::Chip` through a private `use` of the parent. Two `use` lines would fix all four, but the baseline counts them, and the comment and the `[numbers]` reason say that composer "names `AtKey`, `AtPick`, `Chip`, `Slash` of `chat_input`". | COMP-2 | |
| F-5 | low | `tests/governance/pillars.rs:36-37` | The doc comment of `children()` still says "each child of a group with a folder that has a `mod.rs` (`look` in `screen`)". The rule is now any child with children of its own, in either layout. | - | |
| F-6 | low | `tests/governance/core_update.rs:101` | The new doc line is 136 characters long. The comment around it wraps at 100. | - | |

### F-1: the model of `composer` is no model of its component in the changers check

Evidence: in a scratch copy, I added `Composer` to the models of the component `composer` and set
`model_changers = 999` to make the check list its items. It then counts 19:
`src/core/agent/chat_input/composer.rs: a field of Composer that is not private ×2, fn input_mut,
fn clear_chips, fn clear, fn recall_back, fn recall_forward, fn close_picks, fn drop_pick,
fn next_pick, fn set_context, fn drop_context, fn set_default, fn take_context, fn take_attach,
fn give_attach, fn take_message, fn take_question`. The pillar rule (`kids_of`) already counts a model
by "a type with an `update` in any file of the group". The changers check counts it only by its own
files, so the two checks disagree about one type.

Suggested fix: in `only_update_changes_the_model`, take as models of a component also the types that
its files define and that have an `update` in any file of its group, or of the core: the same rule
as `kids_of`. Raise `model_changers` to the true value as a gate, with its `[numbers]` reason. Or
move `Composer::update` (`composer_msg.rs`) and the composer code of `window.rs` into the component,
and the number does not rise.

### F-2: `child` does not follow `#[path]`

Evidence: I added the files that `composer.rs` includes with `#[path]` (but `_tests.rs`) to the
files of the child, on top of F-1. `model_changers` then lists 18 more: `at.rs` (4), `chip_view.rs`
(5), `chips.rs` (6) and `slash.rs` (3). The top-level components already follow `#[path]`
(`core_update.rs:61-90`), and so does `core_source::paths::module_of`. Only the children of a group do
not.

Suggested fix: in `child`, add each sibling file that the child's main file names in
`#[path = "…"]`, as the top-level loop does. Add a test on a small source, or extend
`the_children_of_a_pillar_are_components_of_their_own` with `composer` and `at.rs`.

### F-3: the re-export exemption is open

Suggested fix: allow the exemption for one private module per group, and only when the main file
defines no model of its own. Or allow it only for the model that the parent of the group holds.
Add a case to `a_private_module_with_a_model_fails_the_guard`: a second re-exported model fails.

### F-4: four neighbour items are path artifacts

Suggested fix: in `composer.rs`, write `use at::{AtKey, AtPick}; use slash::Slash; use
crate::core::shared::Chip;` (or `self::…`). Lower `component_neighbors` to 8, and say in the comment
and the reason that composer names its sibling `tools`, which its model holds.

### F-5, F-6

Suggested fix: change the doc comment of `children()` to the rule in either layout. Wrap line 101 of
`core_update.rs` at 100 characters.

## What holds

- **The rule and its tests.** Mutants in a scratch copy (each restored, `cmp` checked):
  - M1, drop "defines a model" in `kids_of`: 5 failures, among them
    `the_group_rule_is_the_same_in_both_layouts`.
  - M2, only `x/mod.rs` makes a group: 4 failures, among them
    `a_child_in_the_flat_layout_with_models_is_a_group` and `the_group_rule_is_the_same_in_both_layouts`.
  - M3, no re-export exemption: `a_private_module_with_a_model_fails_the_guard` and
    `a_pillar_declares_each_component_visibly` fail.
  - M4, a folder with no children is a group: 3 failures.
  - M5, a visibility names a neighbour: `a_visibility_names_no_neighbor` and
    `a_component_names_no_neighbor` fail.
- **The "defines a model" decision changes no `x/mod.rs` group.** The diff of the component tree
  in `tests/app-graph.md` only adds the eight new components. No component went away, so no key
  went down by the loss of one.
- **The visibility fix is right.** A `pub(in path)` bounds who sees an item and uses no item of the
  path. With M5 the neighbours are 31, not 12: 18 more lines in `composer.rs` and 1 in `peek.rs`, all
  `pub(in crate::core::agent::chat_input)` or `pub(in crate::core::docs::library)` visibilities, the
  form that the convention of the pillars asks for.
- **The rises are real.**
  - `component_neighbors` 12: `composer.rs` has 6 (`super::AtKey`, `AtPick`, `Chip`, `Slash`, and
    `super::tools::Tools` twice). `sessions.rs` has 6 (`use super::{Msg, News, Out, SessionMsg,
    Tabs}` and `super::whose::Msg`). The model tree is the inverse of the module tree here:
    `Sessions` holds `Tabs`, and `Composer` holds `Tools`. The layout hid this. But see F-4.
  - `graph_component_cycle_cut` +6: `Composer → composer_msg::{Msg, Out}`, `window::{Msg, Out}`,
    `EditMsg`, `EditOut`. The messages of composer live in its parent.
  - `graph_decisions_outside_owner` +5: `Composer::{open_message_chip, open_source, window}` sit in
    `chat_input/window.rs`, `ChatPane::label_image` reads `Composer.chips`, and
    `Library::peek_said` reads `Peek.on`.
  - `graph_root_fan_out` +3: the root names `AtKey` (`app/at_keys.rs`, `chat_inputs.rs`), `tools::…`
    and `whose`.
  - `tea_components_without_shape` +8: the eight new components; `tea_components_without_alone_test`
    +2: `chat_input` (`tools::Msg`) and `sessions` (`whose::…`).
  - `graph_core_cross_edges` +39: the new edges run between the groups, the new children and their
    grandparents. Examples: `CodeNav → nav::hover::Msg`, `Docs → tabs::Tabs` (now under `sessions`),
    and `ChatPane → Composer`.
  - `governance_exceptions` +1: the new `[numbers]` item.
- **T-1 and T-2.** T-2: the heading names `tests/governance`. T-1: the new assertions use
  `busy` (a look after the end of the backup of the busy read), and the new test
  `the_library_keeps_the_note_that_an_open_read` uses `read`. Both mutants fail the news tests (see Checks run).
- Both commit messages pass `.githooks/commit-msg`. The commits carry no AI attribution.
  `VERSION.md` (ADR 0041) asks for no version bump.

## Checks run

- `cargo test --test governance` on an archive of 1455c285: 525 passed.
- The mutants M1 to M5 above, each with the whole governance suite.
- Listing runs (`model_changers` and `component_neighbors` set to 999), with the F-1 and F-2 probes.
- T-1 mutants on `cargo test --lib docs::library::news`: 5 pass at the commit; `busy: Vec::new()` fails `the_library_takes_a_load_with_the_paths_that_wait`; `read: None` fails `the_library_keeps_the_note_that_an_open_read`. T-1 is fixed.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
