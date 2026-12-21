# Critic review: #254 part 4, paths that end at a module (dd8c7ea8, 5a369d79)

## Verdict

**ACCEPT.** The change is narrow and right. The clamp `.min(path.len() - 1)` in `Index::absolute`
changes a lookup only when every segment of the path is a module. That path names nothing in
Rust's type or value position except the item of the same name in the parent module (value
namespace). The `self`/`super`/`crate` guard stops the one dangerous result of the clamp: the
receiver `self` would otherwise resolve to the item of the parent that has the name of the current
module. The report gains 50 edges and loses none. Each of the 15 counted items is a real call or
read in `src/`. Three low findings, none blocking.

## What I checked

- **The 15 counted items, each found in `src/`:**
  - `main → setup::doctor::{notes,setup}`: `src/main.rs:178,180`, through `pub use notes::notes` and
    `pub use setup::setup`.
  - `runtime::perform → agent::api::ask`: `perform.rs:286,406,418`.
  - `runtime::write_locked → atomic::lock`: `write_locked.rs:30`.
  - `atomic::update` from `setup::answers::Answers` (`answers.rs:93`), `setup::codex_trust`
    (`:70`), `setup::config::change` (`:14`), `setup::doctor::fix` (`:122`) and
    `setup::doctor::project` (`:145`).
  - `setup::config::UserConfig → atomic::in_place`: `config/mod.rs:259`, in `impl UserConfig`.
  - `setup::config::parts → core::shared::find_rules::problems`: `parts.rs:135`.
  - `setup::fonts::recipe → atomic::in_place`: `recipe.rs:126`.
  - `setup::sync::land → atomic::lock`: `land.rs:172,234`.
  - `setup::doctor::fix → docs::structure::check::Report`: `fix.rs:30-33`, `structure::check(..)`
    and then `r.parsed` and `r.issues`. It is one cross edge and the one new foreign read.
- **The 35 new edges that no key counts are real too:**
  - `ui::layout(..)`: `core::ui` declares `mod layout;` and also has `pub use screen::layout`.
    These calls give the `core::ui::screen::{fn, ScreenLayout}` edges from `core::app::*` and
    `core::ui::{chip_view,find}`.
  - `shared::renamed`: `pub mod renamed; pub use renamed::renamed`.
  - `ui::read_plan`.
  - `markdown::table_line`: `wrap.rs:31`.
  - `fonts::install`: `doctor/fonts.rs:30`.
  - The tea demo: `board::view`, `status_bar::view`, `conflict_dialog::view`, `tile::view`, and
    `core::view` with its `Ui` reads in `run_loop.rs`.
- **Removing the #304 branch changes no edge.** I checked that the new path gives the same result
  as the old branch. A `use` name alone whose full path is all modules now goes to
  `absolute(full)`, and the clamp gives `lookup(parent, last, true)` as before. The only additions
  are the `below` fallback, which finds only types, and a root parent. The dot diff has only `+`
  lines.
- **Namespace cases:**
  - `use crate::atomic;` followed by `atomic::x(..)` resolves as before.
  - Bare `atomic` resolves to `lookup([], "atomic")`, which finds nothing.
  - A foreign `use` with the name of the module gives `foreign`, so `below` is not tried.
  - Type positions cannot end at a module.
  - A const pattern resolves to the constant, which is correct.
  - Every macro path in `src/` that has `::` is a path of another crate.
  - Globs and re-exports in the parent follow Rust's value namespace.
- **`pub(in path)` visibility:** none of the current targets has a same-named item in its parent.
  The targets are `text::editor`, `core`, `core::board_link`, `core::app::chat_view` and
  `core::chat_input`. See finding 2.
- **Tests:**
  - These tests fail without the change: `a_call_of_a_function_named_as_a_module_names_the_function`,
    `a_function_of_the_parent_named_as_its_module_is_its_free_code`,
    `a_constant_or_a_unit_struct_named_as_a_module_is_the_item`, the `at::update` half of
    `a_use_of_the_function_or_its_parent_names_the_function` (and its `update` half once the #304
    branch is removed), and the `self` case of `a_keyword_alone_names_no_item`.
  - `a_path_into_the_module_names_its_items` guards against a clamp that cuts too much.
  - The tests name COMP-2, CORE-1 and #254.
- **Sizes:** `nodes.rs` goes from 491 to 487 lines, so it shrinks. `nodes_tests.rs` has 127 lines.
  The changed functions are short. `/tmp/s4-check-254p4b.log` shows that clippy passed, 4940 of
  4940 tests passed (with the 6 new ones), and the doc tests passed.
- **Commits:** the headers are Conventional Commits, the body has Motivation, Modifications and
  Result, and there is no AI attribution. There is no version bump, as the branch's `AGENTS.md`
  and `VERSION.md` (ADR 0041) say.
- **Docs:** skill §11 lists edges that the graph hides, and no line there or in
  `tests/graph-baseline.toml` names this blind spot. So nothing has to be removed, and a word is
  optional.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | `tests/governance/app_graph/nodes_tests.rs`, `a_keyword_alone_names_no_item` | low | AGENTS.md Tests (TDD); skill "a test fails on the old code or on the defect that it guards" | Only the `self` case exercises the guard. From `atomic::update`, `super` goes to `absolute([atomic])`, which is `lookup([], "atomic")` and finds nothing. `crate` and `super::super` go to `absolute([])`, which finds nothing. All three pass without the guard. | Call `super` from a deeper module, such as `atomic::update::deep`: there `super` resolves to `atomic::update::fn` without the guard. Optionally add an edge test that `self.x` in a method of a type in `atomic::update` gives no edge to `atomic::update::fn`. |
| 2 | `tests/governance/app_graph/edges.rs` `Paths` with `nodes.rs` `resolve_seen` | low | skill §11 (no false edge) | Latent only, with no instance today. `Paths` reaches visibility paths through `visit_impl_item_const` and through items nested in a block. The guard covers `pub(crate)`, `pub(self)` and `pub(super)`. A `pub(in crate::a::b)` now resolves to an item `b` of `a` where one exists, and that edge would be false. | Skip visibility in `Paths` with an empty `visit_visibility`, or extend the guard to visibility paths. Or record the limitation in the handoff. |
| 3 | PR description / issue #254 | low | AGENTS.md Commits (requirement changes and true counts) | The issue comment predicted 16 cross edges (1261 → 1273 at the old base). The change gives 14 cross edges and 1 foreign read. | State in the PR that the base has moved since that comment, and list the 15 items with their source lines, as this review does, so the rise can be checked. |
