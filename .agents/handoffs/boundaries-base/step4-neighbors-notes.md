# Step 4 of part 1: `component_neighbors` 8 -> 0. Stopped before the work was done

State: stopped when the coordinator asked. Nothing is committed. The uncommitted edits are saved in
`/data0/tmp-s4/base-neighbors-wip.patch` (116 lines, nothing staged). They are also still in the
files of `.worktrees/4` on `boundaries/base` (base 99866ad5).

## The eight items and their cause

The check is `neighbors()` in `tests/governance/core_source.rs`.

- `src/core/agent/chat_input/composer.rs`, 2 items: `super::tools::Tools` in the field `tools` (line 52)
  and in `pub fn tools()` (line 105). The cause: `tools` is a `pub mod` of the group `chat_input`, so
  it is a sibling of `composer`. But only the model of `Composer` holds `Tools`, and only the composer's
  window (`window::Msg::Tools`) gives it messages. Its true owner is the composer.
- `src/core/docs/tabs/sessions.rs`, 6 items: `use super::{Msg, News, Out, SessionMsg, Tabs}` (5 types
  of the parent group `tabs`) and `super::whose::Msg::Found` (a type of the sibling `whose`). The cause:
  the model tree is the reverse of the module tree. `Sessions` (a child of the group `tabs`) holds
  `BTreeMap<usize, Tabs>`, the model of its own parent group. `Docs` holds `Sessions`.

## Fix 1, composer -> tools (edited, builds, not fully checked)

The type goes to its true owner, the composer. `tools.rs` stays in its place as
`#[path = "tools.rs"] pub mod tools;` in `composer.rs`, as `at.rs`, `slash.rs` and `window.rs` do.
`pub mod tools;` is removed from `chat_input.rs`. The changes:

- `composer.rs`: `super::tools::Tools` becomes `tools::Tools` in 2 places, plus the new module line.
- `window.rs`: `use super::tools;`.
- `src/core/app/tools_keys.rs`, `src/core/agent/input_tests.rs`, `chat_input/facts_tests.rs`: the
  path is now `chat_input::composer::tools`.
- The module docs of `chat_input.rs` and `tools.rs` now say that the composer holds the tools.

`docs/zendo/chat-tools.md:59` names `chat_input/tools_tests.rs`. That file does not move, so the
document needs no change. The tree builds with `cargo build --all-targets`, with no error and no
warning. The governance run (`cargo nextest run --test governance`) was interrupted before its
result, so no key is measured yet. Expected: `component_neighbors` 8 -> 6. Watch the graph keys:
`graph_core_cross_edges`, `graph_root_fan_out`, `tea_components_without_shape`,
`tea_components_without_alone_test` and `graph_decisions_outside_owner`. `tools` stops being a
component, and `ChatPane -> Tools` (reads, `facts.rs:130,135`) becomes a read of its child
`composer`.

## Fix 2, the sessions of the tabs (planned, not started)

This uses pattern 1 of `docs/guides/elm-refactoring.md`: the common parent decides. ADR 0048 rule 3
backs it: `Sessions` is a router, not local state.

- Delete `src/core/docs/tabs/sessions.rs`. `Docs.tabs` becomes `BTreeMap<usize, tabs::Tabs>`.
- A new private part `src/core/docs/tabs_feed.rs`, declared `mod tabs_feed;` in `docs/mod.rs`,
  defines no struct, so `hidden_components` does not apply. It holds:
  - a private `fn route(tabs: &mut BTreeMap<usize, Tabs>, msg: tabs::Msg) -> Vec<(usize, tabs::Out)>`,
    the body of `Sessions::update`. It is not `pub`, so `model_changers` does not count it.
  - `pub(super) fn update(docs: &mut Docs, msg: tabs::Msg) -> Vec<Out>`, which calls `route`, then
    `tabs_said`. This is the pattern of `tree_feed::tree_update`. `Docs::update` uses it in the arm
    `Msg::Tabs(msg)` (mod.rs ~277).
- `views.rs`: `tabs(session)` becomes `self.tabs.get(&session)`, and `all_tabs` becomes
  `self.tabs.iter().map(|(s, t)| (*s, t))`.
- TDD: first move `tabs/sessions_tests.rs` to `docs/tabs_feed_tests.rs` and adapt it to call
  `route` on a map (it then fails to compile), and only then write `tabs_feed.rs`. Keep the IDs of the
  tests: TABS-3, -13, -14, -21, -22, TICKET-1.
- `Msg` and `News` stay in `tabs.rs`, because the root names them in many places. Change the doc
  comments that name `sessions::Sessions` (`tabs.rs:5`, `tabs.rs:34`).
- Reference-only doc edit (auto-approved): `docs/zendo/panes/tabs.md:78` names
  `src/core/docs/tabs/sessions_tests.rs`. It becomes `src/core/docs/tabs_feed_tests.rs`.
- The docs part still names `tabs::whose::Msg::Found`: the parent of the group names a grandchild.
  `component_neighbors` does not count this, because `docs` is not a component, but
  `tea_edges_past_the_parent` (information only) may. If a gated key rises, add a variant
  `SessionMsg::Found {..}` that `Tabs::update` maps to `whose::Msg::Found`, so that `docs` names
  only `tabs::` types.

## Then

- In `tests/core-baseline.toml`: remove the line `component_neighbors = 8` and its comment, so the
  key is strict at 0. Also remove the item `component_neighbors` of `[numbers]` (line 86). Lower
  `governance_exceptions` if it counts that item.
- Regenerate `tests/app-graph.md` and the dot files with `ZENDO_UPDATE_GRAPH=1`. Lower each graph
  key that went down. If one goes up, stop and report it.
- Run the full check, then `.githooks/baseline-check.sh --base refactor/pillars-guards`. That branch
  is at 99866ad5, the same as HEAD, so no key may rise at all.
- Commits: one for each fix, or one for both. Footer `Refs #177`, no version bump.

## Numbers measured

None yet. The governance run stopped before its summary.
