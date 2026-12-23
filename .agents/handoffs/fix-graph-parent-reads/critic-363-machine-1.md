---
status: "draft"
date: "2026-12-23"
scope: "01f0471b..26fc39c4 on refactor/pillars-machine (cfbae77e core, 26fc39c4 runtime), #363 step 2, the Machine setup pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the Machine setup pillar (#363 step 2)

This review covers the two commits that move `codex_trust`, `syntax_ask`, `version` and
`watch_limit` (with their tests) into `src/core/machine/`, and `perform_settings`, `syntax_watch`
and `uncovered` (with their tests) into `src/runtime/machine/`. The move is pure and complete:
the 8 core renames and 2 `uncovered` renames are 100 % similar, and the other runtime renames
change only `use` lines and `pub(super)` → `pub(in crate::runtime)`. No type name, snapshot or
baseline changes. Once the node names are mapped, the graph files are the same, apart from the
order inside two lines of `tests/app-graph.md`. No old path is left outside the old handoff
artifacts. The new tests are real. Verdict: **ACCEPT**. All four findings are low. They concern
the follow-up record of `syntax_load` (PILLAR-5), stale examples in governance doc comments, one
test comment, and duplicated `use` lines.

## Scope

Reviewed:

- `git log -p -M 01f0471b..26fc39c4`: every hunk of `src/`, `tests/`, `project-structure.toml`,
  the handoff, and the regenerated `tests/app-graph.*`.
- Paths: `git grep` at `26fc39c4` for `core::{codex_trust,syntax_ask,version,watch_limit}`,
  `runtime::{perform_settings,syntax_watch,uncovered}`, the old file paths and the quoted
  module names, over the code, `tests/`, `docs/`, `DEVELOPMENT.md` and `AGENTS.md`. The only hits
  are in old handoff artifacts (`278-move-trial.patch`, `adr44-honest.patch`,
  `counter-left-pairs.txt`, old critic reports), which record history. There are no doc tests in
  the moved files, and no governance list (`OWN`, `KNOWN`, baselines, `unformatted-files.txt`)
  names a moved file.
- Graph: `tests/app-graph.{md,dot,-top.dot}` of `01f0471b`, with `core::<m>` →
  `core::machine::<m>` and `runtime::<h>` → `runtime::machine::<h>` mapped, and both sides sorted.
  `.dot` and `-top.dot` are identical. `.md` differs only in the order of two items in a list
  (`runtime::machine::uncovered::fn` sorts before `runtime::syntax_load::fn` now). No file of
  `tests/*baseline*` or `tests/snapshots` changes.
- Visibilities: in `src/core/machine/mod.rs`, `version` and `watch_limit` are `pub` (the
  integration tests `tests/ui_panes/upgrade_button.rs` and `tests/tree_worktrees/watch_limit.rs`
  name them, and `setup::doctor::release` re-exports `INSTALL_LINE` with `pub use`).
  `codex_trust` and `syntax_ask` are `pub(crate)` (the runtime names them). Nothing narrower
  works. `src/runtime/machine/mod.rs` declares `perform_settings` and `syntax_watch` `pub(super)`
  and `uncovered` private. `uncovered`'s only caller is `perform_settings:144`
  (`super::uncovered::uncovered`). The handlers are `pub(in crate::runtime)`, the minimum for
  `perform`, `docs::perform_backup`, `sources` and `perform_tests`. (`uncovered::uncovered` stays
  `pub fn`, and `syntax_watch::{Stamp, stamp}` stay `pub(crate)`. Both are unchanged and bounded
  by their modules, so no finding.)
- `project-structure.toml`: both entries match `pillars-structure.diff` lines 26–28 and 54–56
  word for word. They sit in the diff's order: after `src/core/screen` / `src/runtime/screen`,
  before `src/core/media` / `src/runtime/media`.
- The `clippy::absolute_paths` fixes are plain `use` lines: `use crate::runtime::syntax_load;` in
  `perform_settings.rs` and `syntax_watch.rs`, and `use crate::runtime::syntax_load::Loader;` in
  `syntax_watch_tests.rs`.
- New tests, by reasoning about their mutants:
  - `the_machine_pillar_has_its_four_questions` fails if any of the four becomes a private `mod`
    (merged into a group) or is merged into another file, because the child set is then not the
    four.
  - `the_questions_of_the_machine_pillar_are_components_of_their_own` fails on a merge (the
    component has other files or is missing). It also fails if `machine/mod.rs` gets a model, as
    the group of Media does, because `of(&["machine"])` is then `Some([mod.rs])`.
  - In `app_graph.rs`, `core::machine::codex_trust` → `codex_trust` fails on a private
    `codex_trust`. The assert `core::machine` → `machine` holds either way; it only pins the
    fallback.
- The handoff record of `runtime::syntax_load` → `machine::syntax_watch`: see R-1.

Not reviewed: the PR description, which does not exist yet for this branch, and the rules of
`tests/governance/pillars.rs` that earlier rounds reviewed (Screen rounds 1 to 5 and the wrap-up).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `.agents/handoffs/fix-graph-parent-reads.md:224`; `docs/milestones/pillars-move.md:71-73` | The handoff states that the file layer's `syntax_load` "still names `machine::syntax_watch::{Stamp, stamp}`". It does not say that this now breaks PILLAR-5 ("The platform shall name no type of a pillar"), or which step removes it. The implementer report says "left it for the platform move or for guard 1 (PILLAR-5)", but that intent is not in the handoff. The milestone list "Today these modules of the platform name the types of a pillar" does not name `syntax_load`, and it was a clean platform module until this move. `the_graph_keeps_the_pillars` (PILLAR-5 count 0) would catch it later, so it cannot get lost entirely. | PILLAR-5 | |
| R-2 | low | `tests/governance/pillars.rs:129`, `:15` | Stale examples. The doc of `no_root_names` gives `version` as a module that the `mod.rs` of `core` declares (`app`, `ui`, `version`), but `version` is now a child of `machine`. The module doc names only Screen and input as a pillar with no group, and Machine setup is one too now. | - | |
| R-3 | low | `tests/governance/pillars_tests.rs:69` | The comment of `the_machine_pillar_has_its_four_questions` says "the Machine setup pillar has no group", but the test does not check it: a model in `machine/mod.rs` leaves its child set and `module_of` unchanged. Only the `core_update` test pins it. | - | |
| R-4 | low | `src/core/app/codex_hooks_tests.rs:8-9`; `tests/tree_worktrees/watch_limit.rs:17-18`; `tests/ui_panes/upgrade_button.rs:10-11` | The import script writes two `use` lines for one module, for example `use crate::core::machine::codex_trust;` and then `use crate::core::machine::codex_trust::{Answer, …};`, where the crate elsewhere uses one line with `{self, …}` (`use crate::setup::config::{self, UserConfig};`). Cosmetic. | - | |

### R-1: the record of `syntax_load` → `machine::syntax_watch`

Suggested fix: in the handoff line, say that this dependency is a PILLAR-5 gap that the move
created. Name the step that closes it: the platform move or guard 1. Name the likely remedy:
`stamp` reads the folder, so `Stamp`/`stamp` can move into `syntax_load` (file layer), and
`syntax_watch` then names them there. Optionally add `syntax_load` to the milestone list of
platform modules that name pillar types. This is a reference-only edit, but the milestone is at
about 995 words.

### R-2: stale examples in `pillars.rs`

Suggested fix: replace `version` in the doc of `no_root_names` with a module that is still at the
root (`app`, `ui`, `ending`). Write "(Screen and input, Machine setup, ADR 0048 rule 3)" in the
module doc.

### R-3: the comment of the Machine children test

Suggested fix: either drop "has no group" from the comment, or add
`assert!(!children().get("machine").unwrap().contains("machine"))`, which still cannot see a model.
Better, point to `the_questions_of_the_machine_pillar_are_components_of_their_own` for the
no-group half.

### R-4: duplicated `use` lines

Suggested fix: merge each pair into `use …::codex_trust::{self, Answer, …};` (likewise
`watch_limit::{self as core_watch_limit, GRACE}` and `version::{self, RELEASE_BUILD}`), or leave
them as they are. Rustfmt accepts both.

## Checks run

On an archive of `26fc39c4` in `/data0/tmp-s4/critic-363mc`, with
`CARGO_TARGET_DIR=/data0/tmp-s4/critic-363mc/target CARGO_INCREMENTAL=0`:

- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo nextest run --no-fail-fast`: 5320 run, 5319 passed, 16 skipped, 1 failed:
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`. Its cause is the archive:
  `is_zendo_repo` (`src/setup/doctor/version.rs:22`) needs `repo::is_repo(dir)`, and a
  `git archive` extract has no `.git`. The implementer's run in the worktree passed it. It has
  nothing to do with the change.
- `cargo test --doc`: exit 0.
- `cargo +1.100.1 fmt --all -- --check`: exit 0.
- File sizes: `core/machine/mod.rs` 8 lines, `runtime/machine/mod.rs` 5 lines, and the largest
  moved file is `perform_settings.rs` with 217.
