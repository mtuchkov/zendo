---
status: "draft"
date: "2026-12-23"
scope: "067d882e..124bf809 on refactor/pillars-docs (2e3c10ba core, 652540a6 runtime, 124bf809 docs), #363 step 2, the Documents pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the Documents pillar (#363 step 2)

This review covers the three commits that move the docs group into `src/core/docs/mod.rs`, with
its 12 children declared `pub mod`. The commits also move 13 runtime handlers into
`src/runtime/docs/` and fix the stale paths to the theme tests. The move is pure and complete.
After the module paths are normalized, every changed Rust file has the same tokens as before,
except the `pub mod` lines, the `moved_to` move and the tests that read sources. No snapshot
changes, and neither does any baseline number or type name. The one new graph edge has an honest
explanation, and so does `moves.rs`. Verdict: **ACCEPT**. All five findings are low, and none
needs a fix before the merge.

## Scope

Reviewed:

- `git diff -M --summary/--stat` of the range: every core child and its folder, the `#[path]`
  files (`tabs_{history,saved,sessions,whose}` and their tests go to `docs/tabs/`,
  `base_pick_{git,window}` go to `docs/base_pick/`), and the 13 runtime modules plus `find/`.
- A token comparison of each renamed or modified `.rs` file against its old blob. The script
  drops comments, `use` items, `#[path]`, whitespace and trailing commas, and maps
  `core::docs::` → `core::`, `runtime::docs::` → `runtime::`, `super::` chains → nothing and
  `pub(in crate::runtime)` → `pub(super)`. What remains:
  - the 12 `pub mod` lines;
  - `moved_to`, which leaves `mod.rs` and arrives in `moves.rs` with the same body (`core_shared::At`
    → `At`; `moves::follow` → `super::moves::follow`, because the parameter `follow` shadows the
    free function);
  - `group_files` and `docs.rs` → `docs/mod.rs` in the source-reading unit tests;
  - the paths in the governance fixtures, and the sorted `named` list of `core_update`.
  No logic changes.
- Module names: `tabs.rs` declares `pub mod history/saved/sessions/whose` without `#[path]`. In a
  non-`mod.rs` file they resolve to `docs/tabs/*.rs`, and the names stay the same. The same holds
  for `base_pick::{git, window}`.
- Visibility:
  - Every `pub(in crate::core::editor|large)` became `…::docs::…`, the same scope.
  - The runtime: `pub(super)` in `src/runtime/x.rs` became `pub(in crate::runtime)` in
    `src/runtime/docs/x.rs`. `pub(super) mod` in `runtime/docs/mod.rs` is the old private `mod`
    of `runtime/mod.rs` (visible in `crate::runtime`). The five `pub` modules and `pub(crate) find`
    are kept.
  - The 12 core children are `pub mod`, as they were in `core/mod.rs`. Code outside the pillar
    names each of them, in `core/app`, `core/ui`, `runtime` or `tests/`. So none fits
    `pub(in crate::core::docs)`, and the convention of `tests/governance/pillars.rs` ("or wider")
    holds.
- `moves.rs` and ADR 0048 rule 2. `moved_to` gives `Vec<Out>` from the state of `Docs` and stays
  a method of `Docs` in a private part of the group: the decision stays with its data.
  - Rust scope: `pub(super)` in `moves.rs` is `crate::core::docs` and below, which equals a private
    `fn` of `mod.rs`.
  - The door check exempts a `pub(super)` method of a private part (the Agent R-1 fix). The old
    private `fn` was no door either, so no door is hidden.
  - `moves.rs` already holds `follow`, `send_back` and the `impl Docs` of the moves, so the topic
    fits. No graph node changes.
- The graph:
  - I mapped the old `tests/app-graph.dot` to the new paths, sorted both files and compared them.
    The only difference is `"core::docs::msg::News" -> "core::docs::large::News" [uses]`, and
    `wrap.rs:5` names `super::large`, which used to be a private `use` re-import in `docs.rs`.
    The other nine children already had their `msg::News -> child::News [uses]` edge, so the new
    edge fixes a gap of the graph and adds no dependency.
  - `tests/app-graph.md`, sorted, differs only in the order of items in three rows.
    `app-graph-top.dot` and every `*-baseline.toml` are unchanged, except the renamed
    `rename_writes` key.
- `base_pick` and `link_open`: the pillar declares them, the root (`App`) holds their models, and
  the module doc of `mod.rs` says so. This matches the milestone row "Documents (13)".
- Stale paths: a grep of `src`, `tests`, `docs` (also `docs/book`), `.skills`, `.githooks`,
  `AGENTS.md` and `*.toml`, for the old paths in their `src/core/<child>`, `core::<child>::`,
  `src/runtime/<handler>`, `tabs_*`, `base_pick_*` and `docs.rs` forms. Only history remains: the
  `.agents` notes, the front matter of ADR 0045, and the note of ADR 0017 (R-3). Synthetic
  fixtures remain too (R-2). The doc tests of `perform_backup` use
  `zendo::core::docs::{self, conflicts, writes}`.
- `124bf809`: `src/core/shared/theme_tests.rs` holds the ATTN-3 tests (`pulse`, `mix`) and the
  TABS-6/7 and TABS-22/23 tests. No other `core/ui/theme` or `src/ui/theme` path is left. The
  change touches references only, but the cause given for `attention.md` is wrong (R-1).
- `project-structure.toml`: both entries match `pillars-structure.diff` word for word.
  `src/core/docs` comes before `src/core/agent`, and `src/runtime/docs` before
  `src/runtime/agent`.
- `no_getter_hands_the_root_a_note`: the old scope was `library.rs`, `library/`, `docs.rs`,
  `docs/` and `app/info.rs`, with tests filtered out. The new scope is `docs/library.rs`,
  `docs/library/`, `app/info.rs`, `docs/mod.rs` and the private parts. They are the same.

Not reviewed:

- clippy, the full nextest suite and the doc tests. For these I rely on the logs of the
  implementer, because the worktree is busy.
- The commit that follows on `.githooks/baseline-check.sh`.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `124bf809` (commit message) | The message says that the three documents became stale when f5bfca4a moved the theme tests. That holds for `panes/tabs.md` and `panes/tab-colors.md`. `attention.md` named `src/ui/theme_tests.rs`, and that path has not existed since b87e748f (the TEA rebuild). | AGENTS.md, Defects (the commit names the defect and its cause) | |
| R-2 | low | `tests/governance/short_paths/rewrite_tests.rs:82-103` | The synthetic fixtures still use `crate::core::library` and `crate::core::tree`. The fixtures of `core_update/cells.rs` and `wrappers.rs` moved to the new paths. The tests do not read the real tree, so the result is the same; only the consistency suffers. | - | |
| R-3 | low | `docs/architecture/decisions/0017-find-search-on-a-worker-thread.md:5` (front matter `note`) | "Since 2026-12-11 the worker lives in `src/runtime/find/`" now names a folder that does not exist. The Verification section of the same ADR was updated to `src/runtime/docs/find/`. | - | |
| R-4 | low | `src/core/docs/library_tests.rs` (`group_files`) | The helper takes a child to be a line that starts with `pub mod `. When step 3 narrows a child to `pub(in crate::core::docs) mod x;` or `pub(crate) mod x;`, the helper adds that child's file to the group's scope. The test then fails loudly, but for a wrong reason. | COMP-2 | |
| R-5 | low | `tests/lists-baseline.toml:88`, `652540a6` | On its own, `652540a6` fails `baseline-check`: it treats the renamed `rename_writes` key as a new exception. The follow-up commit handles this (it is outside this review). Until that commit lands, the pull request body should name it. | - | |

### R-1: cause in the commit message of 124bf809

Suggested fix: if the commit is not pushed yet, change the body: "…in f5bfca4a; `attention.md`
had named `src/ui/theme_tests.rs` since the TEA rebuild (b87e748f)". Otherwise, say it in the
PR body.

### R-2: synthetic fixtures with old paths

Suggested fix: optionally change the fixtures to `crate::core::docs::library` and
`crate::core::docs::tree`, with the same expected text. Or leave them as they are, since the
tests do not depend on the real tree.

### R-3: the dated note of ADR 0017

Suggested fix: add "(since #363: `src/runtime/docs/find/`)" to the note. This is a
reference-only edit. Or keep the note as history, as was done for ADR 0044.

### R-4: `group_files` reads only `pub mod`

Suggested fix: take the module name after `mod ` from any line that starts with `pub` and is not
`pub(self)`. For example, strip a leading `pub` and an optional `(...)`, then `mod `. That keeps
the helper right after the narrowing of guard 1.

### R-5: baseline-check gate

Suggested fix: no change in these commits. Make sure that the follow-up commit or the PR body
covers the key `rename_writes.src/runtime/docs/perform_files.rs`.

## Checks run

- On a `git archive 124bf809` copy in `/data0/tmp-s4/critic-363d`, with `CARGO_INCREMENTAL=0`:
  `cargo test --test governance --test project_structure` passed 485 + 1 tests and failed none.
  This covers `code_size`, `doc_limits`, `traceability`, `core_source`, `core_update` (doors),
  `pillars`, `app_graph` (numbers only go down), `wrappers` and `user_data_writes`. The copy is
  deleted.
- The token comparison of all changed `.rs` files (see Scope).
- A comparison of the mapped and sorted `app-graph.dot` and `app-graph.md`.
- A word-for-word comparison of `project-structure.toml` with `pillars-structure.diff`.
