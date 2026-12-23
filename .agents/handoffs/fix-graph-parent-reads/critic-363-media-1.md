---
status: "draft"
date: "2026-12-23"
scope: "refactor/tea-middle-way..refactor/pillars-media (494786e5, 069f2e75), #363 step 2, the Media pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the Media pillar (#363 step 2)

The review covers the two commits of `refactor/pillars-media`: the decision commit (folder `docs`,
decided open items) and the move of `sound`, `attention`, `music` into `src/core/media` and of
`music`, `perform_music` into `src/runtime/media`, with the new governance rule
`tests/governance/pillars.rs`. The move is pure and complete, and the graph report changes only in
names. The new rule has no test that fails without it. Verdict: **REJECT** until R-1 is fixed. The
other findings are low or doc-level.

## Scope

Reviewed: `git show -M` of both commits; every renamed file (21 renames, 100% or near, no
`super::` paths that change meaning); the path updates in `src`, `tests`, doc tests (`sink.rs`
`compile_fail,E0061` now names `media::music`), `tests/lists-baseline.toml`, `core_source.rs`
(`src/runtime/media/music`); a grep of the whole tree for `core::{sound,attention,music}`,
`runtime::{music,perform_music}`, `src/core/{sound,attention,music}`, `src/runtime/music`: none left
outside `.agents`, `docs/book`, `docs/reviews`, the graph files and a synthetic fixture in
`short_paths/rewrite_tests.rs`; `project-structure.toml` against
`pillars-structure.diff` (the two entries are word for word, in the diff's place, only for folders
that exist; nothing else of the structure changed); `pillars.rs` and its use in
`app_graph::component`, `tea::enum_of`, `core_source` (`owner`, `component_files`,
`names_a_neighbor`) and `core_update` (`components`, `of_the_pillars`, `only_update_changes_the_model`);
`tests/app-graph.md`, `app-graph.dot`, `app-graph-top.dot` before and after: after mapping
`media`→`sound`, `core::media::{attention,music}`→`core::{attention,music}`,
`runtime::media::`→`runtime::`, the only differences are the order of names in a cell (sorted
sets equal); the component tree still has `attention` and `music` with model, `Msg`, `Out`, now
under `media`; no number of `graph-baseline.toml` or `core-baseline.toml` changed (equality is
enforced by `app_graph/failure.rs`); the runtime visibility `pub(in crate::runtime) fn music`
(the narrowest that lets `services.rs` call it from `src/runtime/media/perform_music.rs`;
`pub(super) mod perform_music` equals the old private `mod` of `runtime`).

The deviation (`app::sound`, `app::attention` stay in the root) is consistent with PILLAR-1 (a
module of the core may live in `app`) and with the milestone's definition of a module (a `mod` of
`src/core/mod.rs`; `app::sound` is a part of `app`). `ui` has no Media-only view (only the
buttons in `layout.rs`/`frame.rs`, which serve the whole top line).

Not reviewed: no build or test run (the caller's full check runs in the worktree; the
implementer reports clippy, nextest 5282 passed, doc tests, fmt and baseline-check green).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `tests/governance/pillars.rs:65`, `:81`; `tests/governance/app_graph.rs:678` | The new rule has no test that fails without it: `each_child_of_a_pillar_has_a_name_of_its_own` passes trivially when `declared` returns nothing, and only the graph baseline (by equality) notices; `core_source` (`component_neighbors`, strict 0) and `core_update` (MODEL-3) would stop checking `attention` and `music` silently, the exact blind spot the implementer hit. | AGENTS.md Tests (TDD); COMP-2, MODEL-3 | |
| R-2 | medium | `docs/zendo/internals/pillars.md:46`; PILLAR-4 | The spec still says "the root holds the model of each pillar in a field" and PILLAR-4 speaks of "its model type", but the decided open item of 494786e5 (no group only for a pillar, ADR 0048 rule 3) makes the root hold several models for Screen and Machine. | PILLAR-4 | |
| R-3 | low | `tests/governance/pillars.rs:65` | The criterion "declared with a visibility" makes `pub(self) mod x;` (a child component) and `mod x;` (a part of the group) differ only for the checks, though rustc treats them alike; a later narrowing (guard 1, step 3) that writes `mod x;` merges a child into its group and drops it from `component_files` (the group is a parent), so COMP-2 stops checking it without a failure outside the graph. | COMP-2 | |
| R-4 | low | `docs/milestones/pillars-move.md:90` | The open item keeps "Default: yes" and adds "a part of `app` that takes the `App` stays in the root", which covers nearly every part of `app`; a reader cannot tell which parts still move. | - | |
| R-5 | low | `src/core/media/mod.rs` (whole module) | Children now sit under the group module, so Rust lets `attention` and `music` see the private items and private fields of `Sound`, which the sibling layout hid; only the path check of COMP-2 (`names_a_neighbor`, a path into the pillar names the group) stops a child from using them. | COMP-2, MODEL-3 | |
| R-6 | low | `.agents/handoffs/fix-graph-parent-reads/pillars-structure.diff:2` | The header dates the user's "drive #177 to full completion" 2026-12-23; the brief dates it 2026-12-22 (the session notes 2026-12-21). | - | |
| R-7 | low | `.agents/handoffs/fix-graph-parent-reads.md:186`, `:197` | The handoff still says "each group follows `src/core/sound.rs`" (moved) and "#363 steps 2–6: wait for the user's approval of `pillars-structure.diff`" (now applied pillar by pillar). | AGENTS.md Handoffs | |
| R-8 | low | `project-structure.toml:193` | The `about` of `src/core/media` names "the AGENTS.md of the folder", which does not exist until step 4 (PILLAR-8); the change of `project-structure.toml` rests on an auto-approval, not on a direct approval of this diff. | PILLAR-8; AGENTS.md Project structure | |

### R-1: a test of the rule

Suggested fix: extend `the_groups_are_the_module_the_top_module_and_the_core_component` with
`component(core::media)` = `media`, `component(core::media::music::model)` = `music`,
`component(core::media::attention)` = `attention`; add a unit test of `declared` on a parsed
`mod.rs` (`pub mod a; pub(super) mod b; pub(self) mod c; mod d; #[cfg(test)] mod tests;` gives
`{a, b, c}`); and assert in `core_update` and `core_source` that the components include
`attention` and `music` (or that `component_files` lists `src/core/media/music/model.rs` with owner
`music`). Check that each new assertion fails with `declared` returning an empty set.

### R-2: the spec term and PILLAR-4

Suggested fix: the defect is in the requirement text, so do not edit it without the user; add an
open point in the spec ("The root holds the model of each component of a pillar without a group:
see the milestone, ADR 0048 rule 3") and list it as a gate for the user's final review in the PR
body.

### R-3: visibility as the component criterion

Suggested fix: state the convention in the module doc of `pillars.rs` and in the handoff for step
3 (a child stays `pub(self) mod` or `pub(in crate::core::<pillar>) mod` when it narrows), or make
`each_child_of_a_pillar_has_a_name_of_its_own` also fail on a private `mod` whose file defines a
`Msg` and an `update`.

### R-4: the open item text

Suggested fix: write "Decided (…): a part of `app` that takes the `App` stays in the root; a part
or a view that takes only the model of the pillar moves with it", so the default that remains is
explicit.

### R-5: private items of the group visible to the children

Suggested fix: no code change needed now; note it in the charter of the pillar (step 4) or in the
module doc of `pillars.rs`, so the reviewers of later moves know that the path check is the only
guard.

### R-6: the date of the decision

Suggested fix: use the date the brief gives (2026-12-22) or the date of the user's message.

### R-7: stale handoff lines

Suggested fix: change the two lines to the current state (groups follow `src/core/media/mod.rs`;
steps 2 to 6 run, the diff is applied pillar by pillar).

### R-8: the charter named in `about`

Suggested fix: no change of the copied text (it is the shown diff); list the
`project-structure.toml` change and the missing charter as gates in the PR body, and keep step 4
in the same stack.

## Checks run

Read-only: `git log --stat -M`, `git show -M` of both commits, `git grep` of stale paths over the
tree at 069f2e75, a normalised compare of `tests/app-graph.md`, `app-graph.dot` and
`app-graph-top.dot` at the base and at 069f2e75 (only name order in cells differs). No cargo run.

## Follow-up

None yet.
