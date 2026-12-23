---
status: "draft"
date: "2026-12-23"
scope: "172fdefd on refactor/pillars-codenav, #363 step 2, the Code navigation pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the move of the Code navigation pillar (#363 step 2)

The review covers commit `172fdefd`. It moves the code group `codenav` into `src/core/codenav/mod.rs`
with its child components `lsp` (`pub mod`) and `nav` (`pub(in crate::core::codenav) mod`). It
moves `lsp_client` and `lsp_servers` into `src/runtime/codenav/`, adds two entries to
`project-structure.toml`, and fixes `core_update::ticket_parts`. The move is pure and complete. The
children stay components in every check. The graph report changes only in module paths, and no
baseline number changes. The `ticket_parts` fix is right, is tested, fails without the fix, and
does not weaken the check. Verdict: **ACCEPT**. All three findings are low.

## Scope

Reviewed:

- `git show -M 172fdefd`: 22 renames. 18 are at 100 %. The rest change only `use` lines
  (`life_tests`, `shows_tests`, `sync_tests`, `mod.rs`, `mod_tests.rs`, `lsp_servers.rs`,
  `lsp_servers_tests.rs`). The moved child files have no `super::` path that changes meaning (only
  `use super::{..}` of the tests and `super::super::tests`).
- `git range-diff 8b935d5b~1..8b935d5b 172fdefd~1..172fdefd`: the report of the implementer names
  `8b935d5b`. The rebase onto `6830e490` changed only the wrapping of the handoff text.
- A grep of the commit tree (`src`, `tests`, `docs`, `.skills`, `.github`, `.githooks`, `*.toml`,
  `*.md`, but `.agents`, `.boyscout` and the graph files) for `core::lsp`, `core::nav`,
  `core::{.. lsp/nav ..}`, `runtime::lsp_client`, `runtime::lsp_servers`, `src/core/{lsp,nav}`,
  `src/runtime/lsp_*`, `core/codenav.rs`, `codenav_tests.rs`. Nothing is left. `docs/book` is clean
  too. The only matches are the history records in `.agents` and `.boyscout`. No doc test and no
  `docs/` link names a moved file.
- The governance lists. `OWN`, `KNOWN`, `tests/lists-baseline.toml` and `tests/core-baseline.toml`
  name no moved path. `src/lsp/*` is a different module. `core_source` `component_files` and
  `names_a_neighbor` drop `codenav`. `pillars::children` covers it as a pillar group, so the
  group's files are still left out of the neighbor check as a parent. `nav` and `lsp` are
  components with the owner `nav`/`lsp` by `component_in_core`. A path `crate::core::codenav::lsp::X`
  still names the sibling `lsp`, and `crate::core::codenav::X` names the parent. `core_update`
  `components` gets the group and both children from `of_the_pillars`.
- `tests/app-graph.{md,dot}`: I mapped the old paths to the new ones (`core::lsp`→`core::codenav::lsp`,
  `core::nav`→`core::codenav::nav`, `runtime::lsp_*`→`runtime::codenav::lsp_*`), then sorted and
  diffed. `.dot` is identical. In `.md` only the order of items in the two `main` rows differs. The
  component tree keeps `lsp` and `nav` with the parent `codenav`. `app-graph-top.dot`,
  `graph-baseline.toml` and `core-baseline.toml` do not change. No snapshot changes.
- The visibilities. `pub mod lsp`: `runtime::{sink, services, codenav::lsp_servers}` and the
  integration tests (`tests/code_nav/*`, `tests/common/lsp.rs`, `tests/evidence/snapshots.rs`,
  `tests/lsp_end_all.rs`) name it, so it must be `pub`. `nav`: only the group names it (the two
  mentions in `app/code_hover.rs` and `app/code_occurrences.rs` are prose in backticks, not
  intra-doc links), so the convention `pub(in crate::core::codenav)` is the narrowest. Runtime
  `pub mod lsp_client`: `main.rs`, `tests/lsp_end_all.rs` and `tests/code_nav/lsp_client.rs`
  name it. `pub mod lsp_servers`: `tests/code_nav/language_servers.rs` names `Servers`. Both are
  the narrowest that works. The handoff records them for guard 1 (PILLAR-4, PILLAR-17), as for
  Media.
- `project-structure.toml`. The two entries match `pillars-structure.diff` word for word, in the
  diff's order (core/codenav, core/media, runtime/codenav, runtime/media), before `resources`. Both
  folders exist. Nothing else changed. The missing `AGENTS.md` is planned for step 4, as for Media
  (R-8 of the Media review).
- The `ticket_parts` fix and its new test (see Checks run). On the direction of the check: a type
  that the filter drops makes its variant show as having no ticket.
  `each_answer_of_the_runtime_has_a_ticket_or_a_reason` compares with `NAMED` by equality, so a
  dropped type fails loudly and does not pass in silence.
- The milestone table (Code navigation: `codenav`, `lsp`, `nav`; runtime: `lsp_client`,
  `lsp_servers`). The move follows it. The commit message: the header has 67 characters, the body
  has Motivation, Modifications and Result, there is no attribution, and it ends with `Refs #363`.
  The size of `codenav/mod.rs` is 309 physical lines; `code_size` counts lines of code without
  comments, and the governance suite passes.

Not reviewed: clippy, the full nextest suite, `cargo test --doc` and fmt. The caller runs them on
the same tree. I built only the `governance` test target.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `tests/governance/core_source.rs:810` | The doc comment of `neighbors` still lists `codenav` among the explicit parents, but the lists of `component_files` (`:852`) and `names_a_neighbor` (`:918`) dropped it. | - | |
| R-2 | low | `tests/governance/core_update.rs:968-973`, doc at `:943-948` | The filter `mine` also drops two candidates that resolved before: a type that a group gives on from a child (`pub use nav::X` in `codenav/mod.rs`), and any type under the path `core` itself (`component_of("core")` is `None`). The doc comment states neither limit. Today no such path exists, and a drop fails loudly (by equality with `NAMED`). | TICKET-1 | |
| R-3 | low | `tests/governance/core_update.rs:1147-1161` | The new test `a_path_into_a_pillar_names_a_type_of_its_group` uses synthetic types, but `component_of` reads the real `src/core` through `pillars::children()`. The test passes only while `codenav` is a pillar that declares `nav` and `lsp` as children. If the pillar is renamed or `nav` is made private, the test fails with "names a type in more than one module". That message points at `ticket_parts`, not at the layout. | - | |

### R-1: stale list in the doc of `neighbors`

Suggested fix: Remove `codenav` from the parenthesis, so that it reads "(`agent`, `docs`, `jobs`,
`leaving`, `look`, and the group of each pillar, `crate::pillars`)", the same as the two lists.

### R-2: what the component filter drops is not stated

Suggested fix: Apply the filter only when more than one candidate is under the path:
`if own.is_empty() { let mine: Vec<_> = under.iter().copied().filter(mine).collect(); if under.len() > 1 { mine } else { under } }`.
Then the one-candidate case (a re-export from a child, a path into `core`) resolves as before.
Or keep the code and add to the doc comment: "a type that a group gives on from a child component,
or a path into `core` itself, is not found".

### R-3: the unit test depends on the tree

Suggested fix: Add a line to the test comment that it needs `codenav` to be a pillar with the
children `nav` and `lsp` in `src/core`. Or let `component_of` take the map of children, so that the
test passes a synthetic map and `ticket_parts` passes `pillars::children()`.

## Checks run

In a scratch copy (`git archive 172fdefd`, `CARGO_TARGET_DIR` of its own, `CARGO_INCREMENTAL=0`):

- `cargo test --test governance`: 480 passed, 0 failed.
- The `ticket_parts` fix reverted (`under` with no filter), then
  `cargo test --test governance -- core_update`: 3 failed, all at `core_update.rs:978` ("names a type
  in more than one module"): `a_path_into_a_pillar_names_a_type_of_its_group` (the new test),
  `a_ticket_inside_the_type_of_a_field_counts` and
  `each_answer_of_the_runtime_has_a_ticket_or_a_reason`. So the new test fails without the fix.
  `a_path_that_two_modules_under_it_answer_fails` still panics with the fix (both modules are in
  `nav`), so the ambiguity check is not weakened.
- The graph mapping diff, the stale-path grep, and the range-diff described in Scope.
