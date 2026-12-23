---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-codenav..refactor/pillars-agent (c52766fb core, 04b6c2b1 runtime), #363 step 2, the Agent pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the Agent pillar (#363 step 2)

The review covers the two commits that move the agent group into `src/core/agent/mod.rs`, with 16
children declared `pub mod` and the new private part `said.rs`, and that move four runtime handlers
into `src/runtime/agent/`. The change also fixes `core_source` and `core_update` for `jobs`, which
is a parent and is now a child of the pillar. The move is pure and complete. No snapshot and no
baseline number changes, and the type names stay the same. The `said.rs` split follows the group's
existing form (`settle`, `lift`, `event`, `board`) and hides no door. The governance fix keeps the
semantics from before the move, is tested, and its tests fail without it. Verdict: **ACCEPT**. All
five findings are low: two are imprecisions of the door check that the move exposes, and none needs
a fix before merge.

## Scope

Reviewed:

- `git diff -M --stat/--summary` of the range: 104 core renames and 7 runtime renames; two new
  files (`src/core/agent/said.rs`, `src/runtime/agent/mod.rs`). I diffed the files that git did
  not detect as renames against their old blobs. `board_link.rs` changes only the
  `pub(in crate::core::board_link)` → `pub(in crate::core::agent::board_link)` paths and drops a
  `#[path]`. `transcript.rs` changes only `#[path]` → plain `mod ask; mod cli; mod life; mod tools;`
  (same module names). `jobs.rs` and `transcript_tests.rs` change only `use` lines. The five
  `#[path]` files (`transcript/{tools,life,cli,ask}.rs`, `board_link/posts.rs`) are 100 % renames
  with no `#[path]` of their own.
- Every `pub(` line in the diff of `src`: after the mapping `core::agent::x` → `core::x`, each
  added line equals the line it replaces. No visibility widened. Runtime: `pub(super)` in
  `src/runtime/x.rs` → `pub(in crate::runtime)` in `src/runtime/agent/x.rs`, the same scope.
- A grep of the tree at `refactor/pillars-agent` for `core::<moved module>` without `agent::`,
  `src/core/<moved module>`, the old `#[path]` file names and `runtime::{agent_gate, board_worker,
  perform_board, perform_forks}`. That covers `src`, `tests`, `docs`, `.skills`, `.githooks`,
  `AGENTS.md`, `*.toml`, doc comments and doc-test `use` lines. Only history remains (`.agents`
  patches and notes, ADR 0010) plus one comment example (R-4). `docs/book` is clean.
- Governance lists: `message_time.rs`, `ink_source.rs`, `wrappers.rs` (`through_link` matches
  `core, agent, link` with `windows(3)`, fixtures moved), `bindings_tests.rs` comment, and
  `lists-baseline.toml` (rename only). `user_data_writes` `OWN` and `external_programs` `KNOWN`
  name no moved path.
- `said.rs` against `parent_doors` (`tests/governance/core_update/doors.rs`), skill
  `.skills/tea-component/SKILL.md` §11 and ADR 0048 (see "said.rs" below).
- The fix of `core_source::component_files`/`names_a_neighbor` and
  `core_update::NOT_COMPONENTS`/`of_the_pillars`, with mutations (see Checks run).
- `tests/app-graph.dot`: I mapped the old paths to the new ones, sorted, and diffed. 24 lines
  differ, all from the new node `core::agent::said::fn`. Four `Agent → {hold::Out, jobs::Out,
  link::cmd::Cmd, link::Out}` edges moved to `said::fn`, and its cluster brace was added.
  `app-graph-top.dot` changes only weights (`agent → images/jobs/link/transcript/shared`). The
  component tree in `tests/app-graph.md` keeps `agent_log` and `background` under `leaving`.
- `project-structure.toml`: both entries match `pillars-structure.diff` word for word, in the
  diff's order (`src/core/agent` before `src/core/codenav`; `src/runtime/agent` before
  `src/runtime/codenav`). The missing charter `AGENTS.md` is step 4, as for Media and Code
  navigation.
- `background` and `agent_log` in `src/core/agent/`, with `leaving` (root) holding their models.
  This matches the decided open item of `docs/milestones/pillars-move.md`, and the `mod.rs` doc
  says so.
- Visibility of the 16 children. All were `pub mod` in `src/core/mod.rs` before, so `pub` keeps the
  pure move, as Media did. `images`, `meta`, `agent_log` and `chat_input` are named outside the
  pillar (`app`, `leaving`, `runtime::{perform, perform_docs, lane}`), so they need at least
  `pub(crate)`. That exposes the unused `pub` items as dead code, as the report says
  (`ImageNames::idle` is used only by `images_tests.rs`). The narrowing belongs to guard 1
  (PILLAR-4), and the handoff records it.

Not reviewed: the full nextest suite and clippy (the implementer's log; my build ran only the
governance tests below); `tests/app-graph.md` row by row beyond the component tree and the
spot checks.

### said.rs: an honest split

`parent_doors` counts, for a method in an `impl Agent`, every visibility but private
(`doors.rs:147`). For a free function it uses `Doors::open` (`doors.rs:176`): there a
`pub(super)` function in a module right under the parent's module (`home`) stays inside, and
`a_free_function_or_a_trait_of_a_parent_that_gives_a_child_is_a_door` tests that on purpose. A
`pub(super)` method and a `pub(super)` free function in `said.rs` have the same Rust scope
(`crate::core::agent` and below), so the free form opens no door that the method form would.
Only the check is stricter for methods (R-1). The group already routes this way:
`lift::transcript_said(g: &mut Agent, ..)`, `settle::settle`, `event::event` and `board::tick` are
`pub(super)` free functions on `&mut Agent`. The three routers moved verbatim (`self` →
`group`). Without the split, `mod.rs` holds 308 lines of code. No count went down, and no edge is
hidden: the graph sees `said::fn` with all its edges.

Keeping `image_said` in `mod.rs` hides no dependency either. The group already names
`images::IMAGE_PROMPT` from `mod.rs`, and moving the method would add the pair
`said::fn → images::fn` only because of the finer node. The pull request should say so (R-3).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `tests/governance/core_update/doors.rs:147` | A `pub(super)` method of `impl Agent` in a home module counts as a door, but a `pub(super)` free function there does not (`doors.rs:176`). The two have the same scope, and this asymmetry is what made `said.rs` take the free form. | COMP-11 | |
| R-2 | low | `tests/governance/core_update/doors.rs:52` | `home` is `folder == file.parent()`. After the move, the files of the 16 children sit in the parent's folder, so a `pub(super) fn x(a: &mut super::Agent)` in a child file is no door any more. Rust also lets children read the private fields of `Agent` now. `component_neighbors` still catches each such probe. | COMP-2, COMP-11 | |
| R-3 | low | `src/core/agent/mod.rs:241` | The routers are split three ways: `lift::transcript_said`, `said::{job,link,hold}_said`, and `Agent::image_said`, which stays in `mod.rs` only to keep `graph_core_cross_edges` from a node-granularity +1. The rationale is only in the implementer's report. | - | |
| R-4 | low | `tests/governance/app_graph/nodes.rs:190` | The comment example still names `crate::core::chat_input::composer`, a path that no longer exists. | - | |
| R-5 | low | `src/core/agent/transcript/threads.rs:2`, `src/core/app/work_title.rs:2`, `tests/governance/ink_source.rs:34` | The path rewrite left three comment lines at 102 to 104 columns; fmt does not wrap comments. The base has 536 such lines, so this breaks no check. | - | |

### R-1: door check stricter for methods than for free functions

Suggested fix: in `visit_impl_item_fn`, use `self.open(&function.vis)` for the parent's own
`impl` too, as the free-function branch does. Then a `pub(super)` method in a home module counts
the same as a free function, and either form of `said.rs` gives 3. If that is wanted, add the
case to `a_door_in_a_second_impl_of_a_parent_in_another_file_counts`. Not needed for this pull
request.

### R-2: the home exemption now covers the children of the pillar

Suggested fix: in `of_the_files`, compute `home` only for files that are no child of a pillar.
That means leaving out `pillars::children()` of the parent's pillar, with the child's file and
folder, so that only the group's private parts (`asks`, `said`, `settle`, ...) are home. Add a
probe test: a `pub(super)` free function on `&mut Agent` in `src/core/agent/<child>.rs` is a door.
Today `component_neighbors` covers this, because naming `Agent` from a child names the parent
(probed: +2 for `super::Agent`, and +1 plus a door for a glob `use super::super::*`). This is
defense in depth. It fits step 3 (guard 1) better than a pure move.

### R-3: say in the PR why `image_said` stays in `mod.rs`

Suggested fix: put two sentences in the pull request body. First, `said.rs` exists for the
300-line limit and uses the group's free-function form. Second, `image_said` stays a method in
`mod.rs` because its move would add the pair `said::fn → images::fn` (597 → 598) with no new
dependency. Optionally, say in the `said.rs` module doc that `image_said` and `transcript_said`
live elsewhere.

### R-4: stale example path in a comment

Suggested fix: change the example to `use crate::core::agent::chat_input::composer;`.

### R-5: comment lines over 100 columns after the path rewrite

Suggested fix: rewrap the three lines at 100 columns.

## Checks run

In an archive copy of `refactor/pillars-agent` (`/data0/tmp-s4/critic-363a`, deleted afterwards),
with `CARGO_INCREMENTAL=0`:

- `cargo nextest run --test governance` filtered to `a_parent_in_a_pillar*`,
  `core_source::a_component_names_no_neighbor`, `only_update_changes_the_model`,
  `the_parents_open_no_door_into_their_children` and `code_size::*`: 9 passed.
- Mutation: I removed the `!parents.contains(c)` filter in `core_source::component_files` and the
  `NOT_COMPONENTS` filter in `core_update::of_the_pillars`. Both new tests failed.
  `component_neighbors` went 0 → 42, and `model_changers` went 1 → 2. This confirms the report.
- Probes, run with the built governance binary on a mutated source copy:
  - A `pub(super)` method `probe_m(&mut self)` in `said.rs` made `parent_doors` 3 → 4, while
    `pub(super) fn probe_f(g: &mut Agent)` there counted 0 (R-1).
  - `pub(super) fn probe_door(a: &mut super::Agent)` in `titles.rs` gave `parent_doors` 3, so it
    was not counted, but `component_neighbors` went 0 → 2 (R-2).
  - The same function through `use super::super::*` in a nested module counted as a door
    (3 → 4) and as a neighbor (0 → 1).

The full chain (clippy, nextest, doc tests, fmt, baseline-check) was not rerun. The implementer's
logs `/tmp/s4-agent-check1b.log` and `/tmp/s4-agent-check2.log` report it green on the committed
trees.
