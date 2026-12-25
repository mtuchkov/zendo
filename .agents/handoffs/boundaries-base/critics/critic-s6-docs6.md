# Critic review: S6 documents pillar, pass 6 (branch s6-docs6, 14b11806..18eb7cb4)

The clone is `/data0/tmp-s4/critic-s6-docs6/src`. It is clean at 18eb7cb4, and the target is deleted. The logs and
scripts are in `/data0/tmp-s4/critic-s6-docs6/{logs,scripts}`.

## Checks

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | pass: 5563 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 14b11806` | pass. Only `graph_cross_edges` 1199→1198 and `graph_platform_to_pillar` 118→117 move, as claimed |
| `.githooks/commit-msg` on all 7 messages | pass. The author is the user, and no message has AI attribution. No commit bumps the version (stack note, as before) |
| `git diff --stat 14b11806..HEAD -- tests/snapshots` | empty |
| Interface (`pub use` in `docs/mod.rs`, plus `Docs`) | 24 → 20. `LibraryOut`, `TreeOut`, `FieldAt` and `FieldMsg` left; the Plain types are re-exported from `navigation::plain` |
| `pillars.md` | `status: "draft"`, revision 6, date 2026-12-25. The `doc_limits` count (same rule, recounted by hand) is 986, down from 1,000. The text is design. The one removed sentence ("the docs group holds `base_pick` and `link_open`") is now covered by the groups paragraph |

## Behaviour against the base (check 1)

- **Library routing.** `navigation/library_feed.rs` is the old `docs/library_feed.rs` + `moves::library_said` + `loads::said`. Each arm maps to a navigation out that the docs group handles at the same place in the out order:
  - `Backups` → `storage::backups_seen`.
  - `Large` → `large::View`.
  - `Seen` + notes → `Touched` → `large::Touched`, then `ReloadSoon`.
  - `Loaded` → `loaded_into_editors`.
  - The blocks of an open → `Out::Blocks`, while the docs group holds the blocks.
  - `Followed`/`Moved`/`MovedOutside` → `followed`/`rebased`/`renamed`. These are verbatim the old storage + editors + visit steps, after the library out.

  The output order is unchanged. One change: the library now runs all its steps (for example `ReloadSoon`) before the docs group acts on any of its outs, and before it acted on them in turn. The effects in between touch other models (storage, large, editors), so they do not interact, with one exception (see I1).
- **Loads.** `Load` → `Docs::load`. It adds `storage.unsaved_paths()` when the docs group handles it, as before, and the cancel of the replaced load (`cancel_of(Notes)` = old `cancel(Task::Notes)`). `LoadAgain` (the storage `Reload`) uses `said`, not `library_told`, as the base did. `Msg::Library(Loaded)` → `Out::LoadNews` → `Docs::library_news`: `seen_failed`, waiting, held, then the news, as the old `Docs::update` arm did.
- **Save.** `Said::Base` → `navigation::SaveBase` → `SaveOn{known, waiting}`. This is the old `save_on`, verbatim.
- **Find, tree, base pick, link open.** `find.update` → `Out::Find` → `find_said`, unchanged. `tree_update` keeps `give_tree` before each tree message, and `notes_given` stays in the group. `base_taken`: flash, then the tree `SetBase`, then `BaseMoved` (work, in the docs group), then `RecapAgain`. The output order is the same, and the work and the library are independent. `link_msg` is unchanged. `Field` routing is unchanged.
- **Work diff asks and tab colours.** `work::Msg::ask_diff`/`ask_changes` and `tabs::Msg::follow` are verbatim moves of the root-facing constructors.
- **Tree facts (commit 7).** `base_of`, `own_moves`, `stale` and `recap` give the same values as the removed messages, and none of them depends on the open document or the notes. The old messages also ran `give_tree` as a side effect. `step::finish` still runs `tree::settle` → `give_tree` at the end of every step, so the view sees the same state (I2).
- **Exit words.** The new `query::writes_*`, `moves_waiting` and `texts_in_no_file` are one-line forwarders to existing `Docs` facts. The filters and the words stay in `exit_words.rs` as before, so no decision moved.

## Base types and COMP-2 (checks 2, 3, 5)

- `library_io::Out`, `tree_io::Out`, `find_io::Out` and `field_msg::{FieldAt, FieldMsg}` are plain enums with no `impl`. `Out::flash`, `field_of_library`, `field_of_find` and `field_of_tree` stayed in the pillar. No decision moved.
- `navigation/` names no sibling: no `editor`, `storage`, `large`, `tabs`, `work`, `Docs`, `core::app` or `core::ui`. The facts of the other groups come in `LibraryNews{waiting, held}` and `SaveBase{names}`. The requests go out as navigation `Out`s.
- The navigation facts take `&self` only. The `cfg(test)` facts (`writes_when_open`, `notes`, `today`, `structure_error`) are `pub(in crate::core::docs)`. There is no new `testing` hook, no `cfg(test)` re-export outside the pillar, and no public model field.
- F2: both `to_root` arms list every variant, with no wildcard.
- F1: `storage::Msg::written` → `Msg::Writes(News)` → `writes_msg`. This is the same function as the post-guard `Written Ok` arm of `Storage::news`, so the second WRITE-31 check is gone.
- F5: `built()` walks every non-`_tests.rs` file under `src/core` with `syn`, counting calls, struct literals and `vec!` bodies.

## Mutations (check 4): 21 runs, 21 killed

Each mutation ran on `-p zendo-core`. The 4 survivors ran again on the workspace. The tree was restored by `git show HEAD:file` after each run.

| # | Mutation | Killed by |
|---|---|---|
| N01 | the load does not ask the editors (`Out::Loaded` dropped) | `navigation::the_newest_load_keeps_a_waiting_text_and_asks_for_the_editors` |
| N02 | no `Blocks` on an open that shows | `docs::the_news_of_the_library_goes_to_it_and_the_blocks_to_the_editor` |
| N03 | `Seen` of notes gives no `Touched` | survives core. Killed in the workspace by `agent_edits::a_large_document_scans_again_when_the_watch_sees_a_change` |
| N04 | `Load.open` = None (A6W-91) | survives core. Killed in the workspace by 3 `perform_files` tests |
| N05 | the load does not add the failed files | 2 core tests |
| N06 | `SaveOn.waiting` = None | 6 core tests |
| N07 | a base taken gives no `BaseMoved` | 1 core test |
| N08 | a base taken gives no `RecapAgain` | 1 core test |
| N09 | `give_tree` never gives the notes | 5 core tests |
| N10 | a find paste is lost | 1 core test |
| N11 | a link file loses its line | 1 core test |
| N12 | the work diff ask swaps old and new | survives core. Killed in the workspace by `delta_pane` (2), `snapshots::delta`, `driver_screen` |
| N13 | tabs follow goes to the wrong session | 3 core tests |
| N14 | the `tree_stale` fact is always false | survives core. Killed in the workspace by `wakes::a_tree_that_was_never_filled_is_scanned_at_a_wake`, and 2 more |
| N15 | the recap base name is "master" | `tree::the_recap_asks_for_the_worktree_of_the_view_with_its_base` |
| N16 | `waiting` is dropped on a load | 2 core tests |
| N17 | the first find out is dropped | `docs::the_commands_and_the_news_of_the_find_panel_go_through_the_group` |
| F1a | `Said::Old`: no reload | the new test and 6 `files_apply` tests, **by assert** (`the documents load again: [WritesGo([])]`). No stack overflow |
| F1b | `Said::Old`: the writes do not take the news | the new test, `files_apply::the_write_of_a_merge_keeps_its_load` |
| F3 (M11) | the outside merge gives no `HasText` | `docs::the_merge_of_a_change_from_outside_reaches_the_library` |
| F5a/F5b | a new `Out::Write(..)` in `moves.rs` (a call), and one in `vec![..]` in `navigation_feed.rs` | `each_write_is_built_in_one_place` (each) |

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| I1 | `navigation/library_feed.rs` `said` (`Load.open`) | info | behaviour order | `open_note()` is now read when the navigation group builds the `Load`, not when the docs group handles it. In `[MovedOutside?, Loaded, Load]` the base ran `loaded_into_editors` (which can send `HasText` → `library.has_text` → `keep_note`) before it read `open_note`. The two differ only if that `HasText` adds a note for `current` that the library did not have. That does not happen after a load in practice, and no test can tell | None needed. Or state in the doc comment that `open` is the open note before the editors take the load |
| I2 | `app/tree.rs` `tree_stale`/`recap_ask`/`base_of`/`moves` | info | behaviour order | The old query messages ran `give_tree` (the open document and the notes) as a side effect. The facts do not. `step::finish` → `tree::settle` still runs `give_tree` each step, so the tree view is the same at the end of a step, and the facts do not depend on it | None |
| I3 | `docs/mod_tests.rs` `built()` | info | test scope | `syn` does not descend into macros other than `vec!`, and a bare `Write(..)` after `use Out::Write` would not match. These are minor blind spots | None needed |

The pass-5 F1–F5 are closed: F1 by assert, F2 by exhaustive matches, F3 by a test that kills M11, F4 at 986 words, F5 by a parse of every core file.

## Verdict per commit

| Commit | Verdict |
|---|---|
| 49487b76 navigation group | accept. Behaviour and output order are the same (I1 info), the base types are plain data, COMP-2 holds, 20 names, and 17 navigation mutations are killed |
| 74036463 F1 news straight to the writes | accept. The same function as the post-guard path. A broken reload fails by assert (F1a, F1b) |
| d9aae2ae F2 exhaustive `to_root` | accept |
| 35ee0ce0 F5 every core file | accept. F5a and F5b are killed (I3 info) |
| aaaa6ef9 F3 merge reaches the library | accept. M11 is killed |
| 167c48be pillars revision 6 | accept. Draft, design, 986 words |
| 18eb7cb4 tree facts | accept. The same values, the `give_tree` side effect is covered by `finish` (I2), and N14/N15 are killed |

Overall: no regression, all checks are green, all 21 mutations are killed, and there are 3 info items.
