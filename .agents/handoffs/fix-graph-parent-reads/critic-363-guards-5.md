---
status: "draft"
date: "2026-12-23"
scope: "commit 69d426fd on refactor/pillars-guards (PR #435; #363 step 3, round 4 fixes), and a last look at 9d9d1cf5..69d426fd"
reviewer: "critic with a new context (round 5)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 69d426fd, the composer owns its messages, edits and window

This review checks the fixes of F-1 to F-6 of round 4 in 69d426fd. The composer moves change no
behaviour: the moved code is the same text, and only the `use` paths change. The narrowed
visibilities are real: rustc enforces them, and the changers check counts a widened mutator in
`composer.rs` and in `at.rs`. The F-3 rule is pinned by tests: both of its mutants fail. But the
re-export of a module, `pub use composer::window;`, hides from the graph every use of the window
messages: 9 edges are gone. The true `graph_core_cross_edges` is 639, not 630. So the key goes up
by 6 against 1455c285; it does not go down by 3. The F-2 rule is right, but no test pins it: with
`included` returning nothing, all 526 governance tests pass. **Verdict: REJECT** (G-1, G-2).

## Scope

Reviewed: `git show -M 69d426fd`, each file. I compared the moved code (`chat_input.rs` →
`composer_edit.rs`, the `use` lines of `composer_msg.rs` and `window.rs`, the rename of
`chat_input_tests.rs`) and every visibility change on `Composer`. I also read the callers of the
re-exports (`pane.rs`, `wrap.rs`, `lift.rs`, `app/*`), `tests/governance/core_update.rs` (`child`,
`included`, `of_the_pillars`, `only_update_changes_the_model`, `Changers`),
`tests/governance/pillars.rs` (`hidden_components`, `re_exported`) and its new test. Further: the
sections of `tests/app-graph.md` for each changed key, item by item and modulo the renamed paths;
`tests/app-graph.dot` for the window module; the round 4 review; the report
`/tmp/s4-impl-363-guards-b.md`; and the commit messages of `9d9d1cf5..69d426fd`.

Not reviewed: the 8 items of `component_neighbors` one by one (the count passes, and the imports
match the round 4 suggestion); the blocked door-parents patch (not committed).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| G-1 | high | `src/core/agent/chat_input.rs:21`, `tests/graph-baseline.toml:44` | `pub use composer::window;` re-exports a module. The graph does not follow it, so the 9 edges into `composer::window::{Msg, Out, fn}` are gone. Users that name `chat_input::window::…` are `pane.rs`, `wrap.rs` (`agent::Msg`), `chip_keys.rs`, `chip_keys/tools`, `files_open.rs` and `mouse_clicks.rs`. `graph_core_cross_edges` is 639 when they name `composer::window` directly, not 630. The commit and the report give a drop of 3 for "the edits and window are its own". | COMP-2, ADR 0048 | |
| G-2 | medium | `tests/governance/core_update.rs:157-168` (`included`), `:151` | The F-2 rule has no test. A mutant where `included` returns nothing (no warning) passes the whole governance suite: 526 pass. With that mutant the component `composer` has no model again. A door widened back to `pub(in …::chat_input)` in `composer.rs` or in `at.rs` then passes `only_update_changes_the_model`. | MODEL-3 | |
| G-3 | medium | `tests/governance/app_graph/nodes.rs` (`Index::of`, `rooted`); `src/core/app/mod.rs:143` | This defect is older than the change and outside it. The graph resolves a re-exported item, but not a path through a re-exported module. `pub use composer::chips;` of `app` gives the same blind spot as G-1. `at_keys.rs` and `chat_inputs.rs` call `chips::file_label`, `chips::OPEN`, `chips::paste_is_chip` and more, but `tests/app-graph.dot` has no edge from `core::app` into `composer::chips::fn` (2 edges in all, from other nodes). `a_path_through_a_use_name_or_a_re_export_names_the_declared_type` covers only an item. | COMP-2 | |
| G-4 | low | `/tmp/s4-impl-363-guards-b.md`, "Numbers after round 4"; commit body "Result" | The cause given for `graph_core_cross_edges` 633 → 630 is wrong (G-1). Of the 15 removed items, 4 are the lost `app::* → window::Msg` edges, not a real removal. The 12 added items show the true trend: the grandparent `agent` (`Agent`, `agent::Msg`, `lift::fn`) now names `composer_msg` and `composer_edit` directly. | - | |

### G-1: a module re-export hides the window from the graph

Evidence: in my archive copy, `tests/app-graph.dot` at 69d426fd has only 4 edges into
`core::agent::chat_input::composer::window::*`. They come from `Composer` and from the window's
own `fn`. At 1455c285 there were 13 edges into `chat_input::window::*`. The 9 that vanished are
`pane::fn → window::Out`, `ChatPane → window::{Msg, fn}`, `pane::Msg → window::Msg`,
`agent::Msg → window::Msg`, and the 4 `core::app::{chip_keys, chip_keys::tools, files_open,
mouse::clicks}::fn → window::Msg`. `window::Msg` occurs nowhere in `tests/app-graph.md` at 69d426fd,
but 10 times at 1455c285. As a probe, I changed the 7 `use` lines to name
`chat_input::composer::window` and ran the graph test with `ZENDO_UPDATE_GRAPH=1`. The result was
`graph_core_cross_edges is 630 in tests/graph-baseline.toml, and the code has 639`, with exactly
these 9 items back. The move of the window into the composer is honest, but the form of its
re-export hides it. The other re-exports (`EditMsg`, `EditOut`, `update`, `ComposerMsg`,
`ComposerOut`) re-export items, and the graph resolves them (`ChatPane →
composer_edit::fn`, `pane::Msg → composer_edit::EditMsg` appear).

Suggested fix: let the 7 users name `crate::core::agent::chat_input::composer::window`, or
re-export the items (`pub use composer::window::{Msg as WindowMsg, Out as WindowOut, update as
window_update}`). Then set `graph_core_cross_edges` to its true value 639, a gate above the base,
with its cause. Better still, fix G-3 so that no form of re-export can hide an edge.

### G-2: the F-2 rule is not pinned

Evidence: with the mutant `if !file.as_os_str().is_empty() { return Vec::new(); }` at the top of
`included`, `cargo test --test governance` passes 526 of 526. With the same mutant, I widened
`Composer::clear` (in `composer.rs`) or `Composer::pick_template` (in `at.rs`) back to
`pub(in crate::core::agent::chat_input)`: `only_update_changes_the_model` passes. Without the
mutant, each of these widenings fails the check with `the code has 2`, so the fix works on the
real code today. Only the guard against its loss is missing. Round 4 asked for that test.

Suggested fix: add a test of `child` on a small source, a group with a child `c.rs` that names
`#[path = "part.rs"]`, and check that the files of the child hold `part.rs` but not
`part_tests.rs`. Or assert in `a_parent_in_a_pillar_stays_out_of_the_components` that the
component `agent::chat_input::composer` has `at.rs`, `composer_msg.rs` and `window.rs` among its
files.

### G-3: the graph does not follow a re-exported module

Suggested fix: when a `use` path goes through a name that a `pub use a::m;` of another module
brings, and `m` is a module, resolve it to `a::m`. Add a test next to
`a_path_through_a_use_name_or_a_re_export_names_the_declared_type`. Fix it in a commit of its
own that names the defect. The numbers that rise with it are gates with their cause.

### G-4: the cause of the cross-edge number

Suggested fix: with G-1, write the true number and its cause in the commit or the report.

## F-1 to F-6 of round 4

| Finding | State | Evidence |
| ------- | ----- | -------- |
| F-1 | fixed | `Composer::update`, the edits and the window are modules of `composer`. Every `&mut self` mutator and the fields `view` and `tools` are `pub(in …::chat_input::composer)`, and rustc enforces it: the parent calls only `Composer::update`, `composer_edit::update` and `window::update`, through its private `composer_mut`. A widening probe in `composer.rs` fails the check with 2. But see G-1 for the form of the window re-export. |
| F-2 | not fixed | The code is right: `child` takes the `#[path]` files, recursively, without `_tests.rs`, and a widening probe in `at.rs` fails the check with 2. No test pins it (G-2). |
| F-3 | fixed | One re-exported model, and only with no model in the main file. Mutant "every re-exported model is exempt" and mutant "a model of the main file does not matter" each fail `a_second_re_exported_model_fails_the_guard`. |
| F-4 | fixed | `composer.rs` imports `at::{AtKey, AtPick}`, `slash::Slash`, `shared::Chip`; `component_neighbors` is 8, and the comment and the `[numbers]` reason name `tools`, `tabs` and `whose`. |
| F-5 | fixed | The doc of `children()` gives the rule in either layout. |
| F-6 | fixed | The doc of `of_the_pillars` wraps at 100. |

## What holds

- **No behaviour change.** The body of `EditMsg`, `EditOut`, `update` and `Composer::edit` in
  `composer_edit.rs` is the removed text of `chat_input.rs`, character for character. In
  `composer_msg.rs` and `window.rs` only the `use` paths change. `composer_edit_tests.rs` is a
  100 % rename: its `use super::{ChatAct, Composer, DateFormat, EditMsg, EditOut, Sent, update}`
  now resolves through the private imports of `composer_edit`, to the same items.
  `chat_input::{update, EditMsg, EditOut, ComposerMsg, ComposerOut, window}` name the same items
  as before.
- **The re-exports open no door.** Each re-exported function is an `update` of the composer with
  its own message. No mutator of `Composer` is visible outside `composer`; `pub(crate)` on the
  modules `composer_msg` and `composer_edit` widens only who can name their messages and `update`.
- **The numbers that I checked item by item, modulo the renamed paths:**
  - `graph_public_model_fields` −2: `Composer.view` and `Composer.tools`.
  - `graph_decisions_outside_owner` −3: `Composer::{open_message_chip, open_source, window}`, now
    in the composer.
  - `graph_component_cycle_cut` 20 → 14: the 6 pairs `composer → chat_input` are gone, and the
    cycle `chat_input`/`composer` with them.
  - `model_changers` 1 and `parent_doors` 3: unchanged and real (probes above).
  - `graph_core_cross_edges`: see G-1 and G-4.
- **Part B, 9d9d1cf5..69d426fd.** Both commit messages pass `.githooks/commit-msg`, and the
  commits carry no AI attribution. `chat_input.rs` is 22 lines and the governance suite is green
  at 69d426fd. Round 4 reviewed 1455c285; nothing in 69d426fd undoes its rule.

## Checks run

- `cargo test --test governance` on an archive of 69d426fd: 526 passed.
- Probes against the built binary: `Composer::clear` widened gave `model_changers` 2
  (`composer.rs: fn clear`); `Composer::pick_template` widened gave 2 (`at.rs: fn pick_template`).
- Mutant G-2a, without the call of `included`: with the `at.rs` probe the check passes; rustc
  warns `included` is never used. Mutant G-2b, `included` returns nothing: 526 of 526 pass, and the
  `composer.rs` probe passes as well.
- Mutant F-3a, every re-exported model exempt, and mutant F-3b, a model of the main file ignored:
  `a_second_re_exported_model_fails_the_guard` fails on each.
- Graph probe (G-1): the users name `composer::window`; `graph_core_cross_edges` is 639, with the
  9 items back. Every file was restored afterwards, and `diff -r` against a fresh archive of `src`
  and `tests` is empty.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
