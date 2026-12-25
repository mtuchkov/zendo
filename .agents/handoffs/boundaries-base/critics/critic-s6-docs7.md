# Critic review: S6 documents pillar, pass 7 (branch s6-docs7, 18eb7cb4..35847d5d)

The clone is `/data0/tmp-s4/s6/docs7`. It is clean at 35847d5d. The stopped critic's worktree
`crit-docs7/wt` had no planted mutation left (`git status --short` was empty), and it is now removed
(`git worktree list` shows only the clone). My logs are in `/data0/tmp-s4/s6/crit-docs7/logs2/`
(full check) and `/data0/tmp-s4/s6/crit-docs7/logs/` (per commit and mutations,
`mut-summary.txt`, `m*-core.log`, `m*-ws.log`).

## Verdict

**Accept.** The tip is green, no baseline number rose, and the snapshots and flow tests did not
change. The editing group is a real component, and 9 of 10 mutations are killed. There are no
blocking findings. The open items are 3 low and 5 info.

## Checks

| Check | Result |
|---|---|
| Full check of the tip (common.md) | pass. Log: `/data0/tmp-s4/s6/crit-docs7/logs2/full.log`. clippy=0. nextest=0: 5569 run, 5569 passed, 14 skipped (`nextest.log`). doc=0. fmt=0 (1.100.1) |
| `.githooks/baseline-check.sh --base 18eb7cb4` | pass: no number of the 5 baselines rose, and no named exception is new. Diff of the numbers: `graph_cross_edges` 1198→1196, `graph_core_cross_edges` 418→402, `graph_public_model_fields` 137→130, `graph_root_fan_out` 36→34, as claimed |
| Per commit (stopped critic's `percommit.sh`; I checked its logs) | all 12 commits: build=0 fmt=0 doc=0 gov=0. Gov = app_graph, code_size, core_source, core_update, pillars. I read the summaries of `c0ddaa57` and `35847d5d` (247/247) |
| Snapshots / flow tests | `git diff --stat 18eb7cb4..HEAD -- tests src crates/zendo-runtime crates/zendo-test-support` shows only `tests/app-graph.*` and `tests/graph-baseline.toml`. No `.frames` file and no flow test changed |
| Commit messages | all 12 pass `.githooks/commit-msg`. The author is the user. No message has AI words or a Co-Authored-By line. No version bump |
| Names of `docs/mod.rs` | 17 = 16 `pub use` + `Docs`, as claimed: Msg, News, Geometry, TreeView, conflicts_window, LogsMsg, Cmd, Out, SayStart, SAY_HERE, EditorPlain, WorkPlain, FindPlain, LibraryPlain, TreePlain, PlainMsg |
| Group declarations | `editing`, `navigation` and `storage` are all `pub(in crate::core::docs) mod`. The children of editing (editor, large, tabs, work) are `pub(in crate::core::docs)`, and its parts are bare `mod`, the same pattern as navigation and storage. `core::docs::editing` and its children are clusters in `tests/app-graph.dot`, so no group is hidden and no drop is false |

## The editing group (check 2)

- It is a real component: it has its own model (`Editing{writer, tabs, large, work}`, all fields
  private), `Msg` (one variant per child plus `Plain`), `Out` (the plain base outs of the children
  plus `TabAt`) and `update(msg, open, at)`. The docs group gives it the open document as a fact.
  It has an alone test, `editing_tests.rs` (5 tests, each names its requirements).
- In non-test code, the docs group names nothing below `editing`:
  - `cmd.rs` and `wrap.rs` use the base aliases (`editor_io as editor`, …).
  - `editing::Geometry` is a group-level re-export.
  - Only `views.rs` names `editing::editor::Writer` and `editing::{large, work}`, and only under
    `#[cfg(test)]`.
- The four `cfg(test)` accessors (`writer`, `work`, `large`, `large_shown`):
  - They are `&self` reads, so they are not doors in the COMP-11 sense: no `&mut`, and
    `core_update/doors.rs` finds none.
  - They are not re-exports, and they are not `testing` hooks: only `with_large_margin` uses the
    feature, and it already existed on `Docs`.
  - They forward the `Docs` accessors that existed at 18eb7cb4 (`writer`, `work`, `large`,
    `large_view`) with the same visibility, so nothing new is exposed.
  - Judged strictly, they let tests of the parent (and of the root) read the models of the
    editing children, against the spirit of COMP-4 (finding L1). This is debt carried over, not a
    new door.
- The behaviour is the same:
  - `large_msg` (Fit while left → Hide; Touched while not shown → nothing) is the old
    `Docs::large_msg` with `open` in place of `navigation.current()`.
  - `tab_shown` uses `open` where it read `library_view().current`.
  - The outs are translated after the update in the same order: the old code collected each
    child's `Vec` before it mapped it.
  - `ResumeLog` still goes to the storage between the outs before and after it.

## Base types (check 3)

- `editor_io::{Out, Key, CodeAsks}`, `work_io::Out`, `tabs_io::{Out, Went}`, `large_read::Out`,
  `delta_base::DeltaView` and `paint::Styles` are plain enums and structs. The only `impl` is the
  `Deref`/`IntoIterator` of `CodeAsks`, and none builds a message. The decisions stayed in the core:
  - `large::cancel` is a private free function in `editing/large.rs`.
  - `Visit::ended` is a private method in `editing/work.rs`, used by `EndVisit`/`Follow`.
  - `next_base` and `recap_lines` stay in work.

  Both moves are right. As `impl`s in base they would have been a decision in shared and a cycle.
- `Key` did not change behaviour:
  - `Msg::Key(Key::Char{..})` is handled in `edit()`, where `Msg::Type` was.
  - `Msg::Key(Key::Date(_))` falls through `edit()` to `shared()`, where `Msg::Date` was.
  - The root builds `Key::Char{c, prose, width, dates}` with the same values, and `date_keys`
    builds `Key::Date`.
  - Mutation M8 (a date key gives `Unused`) is killed by `editor::text_input::slashes_open_the_date_selector_in_write_mode`.
- `wrap::prose(path)` is `!code::is_code(path)`, and `is_none_or(prose)` equals the old
  `!is_some_and(is_code)`. It is a one-line alias whose stated aim is to remove two root→text edges
  so that the new editing constructors balance. It sits by `Wrap`, which owns the prose/code split
  of DOC-8, so it is defensible, but it decouples nothing (finding L2).

## Mutations (check 6): 10 planted, 9 killed

Each mutation ran on `-p zendo-core`, and on the workspace when core did not kill it. Each was
reverted with `git apply -R`, and the worktree was clean after the run.

| # | Mutation (moved decision) | Killed by |
|---|---|---|
| M1 | `large_msg`: Touched guard off (`if false`) | `docs::tests::a_change_on_the_disk_scans_no_large_document_that_the_note_pane_left` (not by the alone test) |
| M2 | `tabs_said`: no `TabsCancel` for a replaced ask | `docs::tests::the_tabs_ask_through_the_group`, `app::note_tabs::colors::tests::a_new_question_of_the_colors_cancels_the_old_one_first` |
| M3 | `editor_told`: `ResumeLog` dropped | `docs::tests::the_group_resumes_the_stored_history_in_its_editor` |
| M4 | `Visit::ended`: `edited` always false | `editing::work::tests::the_delta_and_the_visit_change_by_their_messages` |
| M5 | `large::cancel` gives no cancel | 6 core tests (registry, large, write_large) |
| M6 | `give_editing` passes `open = None` | 40 core tests |
| M7 | root `prose` for an editor with no file: `is_none_or` → `is_some_and` | **survives** core and workspace (5569 passed) — finding L3 |
| M8 | a date key gives `Unused` | survives core. Killed in the workspace by `editor::text_input::slashes_open_the_date_selector_in_write_mode` |
| M9 | `TabsOut::Changed` gives no `TabsChanged` | survives core. Killed in the workspace by 25 tests (`doc_tabs`, `snapshots::tab_colors`, `code_nav::history`, …) |
| M10 | `large_msg`: Fit-while-left guard off | `docs::tests::a_fit_closes_the_view_of_a_document_that_the_note_pane_left` |

## What is left (check 7)

- `LogsMsg`: the reason is right. I applied the stopped critic's experiment `mut/logs-exp.patch`
  (`docs::Msg::LogsLoaded(Box<Loglets>)` + `storage::Msg::logs_loaded`) and ran the graph numbers
  test (`logs2/logs-exp.log`). It gives `graph_cross_edges` 1196→**1198**, with
  `graph_core_cross_edges` 402→400 and `graph_root_fan_out` 34→33. One number rises, so it cannot
  land under S6. It is a trade that only the user can approve (info I4).
- `Geometry`: the reason is right. `scripts-docs7b/geometry-move.patch` moves the chunk column to
  base and with it the thread-local `MOVED: Cell<usize>` split counter that the geometry tests read:
  a model cell in base, or an edge to `text::counts`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| L1 | `docs/editing.rs` `writer()/work()/large()/large_shown()` (`#[cfg(test)]`), `docs/views.rs` | low | COMP-4 (spirit), S6 "no door" (letter: no) | Four new test-only read accessors into the children's models. They exist only so that tests of the docs group and the root (about 90 call sites: `mod_tests`, `app/write_large_tests`, `ui/thread*`, …) keep reading child models. They are not `&mut`, not re-exports and not `testing` hooks, and they give no wider access than the `Docs` accessors before them. Debt carried over, not a new door | Keep for S6. Later, move the tests that read child models into the alone tests of the child (or of `editing_tests.rs`), or make them assert facts of the group, then drop both levels of accessors |
| L2 | `zendo-base/src/core/shared/wrap.rs` `prose`; `app/write.rs`, `docs/say.rs` | low | ADR 0048 / edge hiding | `wrap::prose` is a one-line alias of `!text::code::is_code`, added to remove two root→text edges and balance the 2 edges that the editing constructors add. The root depends on the same decision as before; only the path changed | Acceptable where it is (by `Wrap`, DOC-8). Record in the plan that the `graph_cross_edges` net of pass 7 includes this alias, so that the drop is not read as decoupling |
| L3 | `app/write.rs:87,124` (`prose` for an editor with no file) | low | Tests (TDD, TEXT-15) | The expression was rewritten (`!is_some_and(is_code)` → `is_none_or(prose)`). It is correct, but no test covers a new note with no file (`start_new` sets `path = None`): M7 flips it to `false` and the whole workspace passes. A wrong rewrite here would have passed unnoticed | Add a test that types `//` (date) or a newline in a list in a new note before its first save, and asserts the prose behaviour (TEXT-15) |
| I1 | `docs/mod.rs:117-122` | info | comment placement | The comment "The facts of the editor in front that only the tests read…" now sits above `mod editing_feed;`. It belongs to `#[cfg(..)] mod editor_doc_queries;`: the sorted insert put `editing_feed` between them | Move `mod editing_feed;` above the comment |
| I2 | `.agents/handoffs/boundaries-base/architecture-boundaries-plan.md` (pass 7 line) | info | accuracy of the record | "the docs group names nothing below them" holds for `editing` only. The docs group still names `navigation::{find, library, tree}` (views in `navigation_facts.rs`), `navigation::find::FromCode` (`msgs/find.rs`), `storage::logs` (`msg.rs`) and the re-exports `navigation::tree::View` and `storage::conflicts::window`, all from pass 6 or before | Say "names nothing below `editing`", or list the names below navigation and storage that are left |
| I3 | `large_read.rs:4`, `tabs_io.rs:2`, `editor_*_queries.rs` headers | info | style | About 10 new doc-comment lines are 101–145 columns. rustfmt does not wrap comments, so fmt passes | Rewrap to 100 columns when the chain is squashed |
| I4 | `LogsMsg` | info | baseline trade | A pillar-level constructor costs +2 `graph_cross_edges` but gives −2 `graph_core_cross_edges` and −1 `graph_root_fan_out` (measured) | Put the trade to the user, or leave it as recorded |
| I5 | commit b336b127, `34cdbd09` | info | design note | b336b127 gates about 15 production-unused `pub` facts behind `cfg(any(test, feature = "testing"))`. This narrows the production interface; it is not a new hook. 34cdbd09 closes `Writing`'s fields with small setters (`turn_on`, `turn_off`, `place`, `warn`) whose decisions stay in `steps.rs`/`owner_save.rs`. Both are within the rules | None |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 34cdbd09 close fields of large write mode | accept (I5) |
| cd0f7aaa row map from base | accept |
| b336b127 test-only facts | accept (I5) |
| 94d0236d delta view as base data | accept |
| 9bffe3fe recap rows in work | accept |
| 586c4ce4 styles as one value | accept |
| f26da42c code asks as plain data | accept |
| 41ad7e05 `editor_io::Out` | accept |
| a83e8fec critic-6 I1 doc comment | accept |
| a3c32233 work/tabs/large outs in base | accept |
| c0ddaa57 editing group | accept (L1, L2, L3, I1) |
| 35847d5d plan record | accept (I2) |
