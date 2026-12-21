# Critic review 1 of #278 step 1b (de4f1edf, 9cfdfadd)

Reviewed: `git diff f1ad49d9..9cfdfadd` on `refactor/large-module-move`. Only read-only git was
used in the worktree. The 14 moved files were formatted once in a throwaway copy in /tmp to
measure what a format costs (no cargo); the copy is deleted.

## Verdict: REJECT

The code change is sound. Behavior is unchanged, the new queries are real queries, and the drops
of `graph_foreign_reads` and `tea_flat_messages` are honest. Two items still fail CI, and one of
them breaks the rule of #229: findings 1 and 2.

## What was checked and holds

- **Outs mapping.** `docs::backups::large_said` maps each `large::Out` 1:1. `Do` →
  `Out::Do(Cmd::Large)`. `docs_said` then pushes it to `cmds.files` (`with_root()` is false for
  Large), the same list as the old `Cmd::Large`. `Cancel` → `Out::large_cancel` →
  `Out::Cancel { task: Task::Large(doc, part) }`, which `docs_said` pushes as
  `SafeCmd::Cancel` to `cmds.files`, as before. `Flash` → `info::flash`, `Reached` →
  `files_open::unsay_no_line`, `Stays` → `{}`: all as in the old `write_large::told`. `Backup`
  still goes to the backups. `docs_calls::docs_update` moves `Out::Cancel` ahead of the other
  outs, but no caller of it sends `docs::Msg::Large`, so the order stays the same.
- **`cancel_key`.** Production code used it only in `app::Cmd::task`. `docs::Cmd::task` gives
  the same `(Task::Large(doc, part), ticket)` for Index, Read and Save. `app::Cmd::task`
  delegates `Cmd::Docs`, so `runtime::abort` keys stay the same. The test helpers (`ticket_of`,
  `doc_of`) replace it in the tests only.
- **Order and lane.** `large_in_order` is true for Save only, as before. `lane::change_of` gives
  "a command" for both the old and the new form. No runtime match (`executor`, `services`,
  `driver`, `exit`, `writer`) treats `Cmd::Docs(Large)` differently from the old `Cmd::Large`.
  `perform::docs_group` answers with the same `docs::News::Large`.
- **Queries.** `view_path`, `counted`, `autosave_waits` and `writes`/`saving` take `&self`
  and give std facts. `draw` gives an owned plain `Draw`. The `Docs` queries
  (`large_shows`, `large_lines`, `large_writes`, `large_autosave_waits`, `view_left`,
  `large_draw`) are equal to the old ones. `large_lines` before was `owners.get(view.doc())?.counted()`
  behind `large_view()`, and now it is the same through `shown_owner`.
- **`pub(super)`.** The methods of `LargeDocs`, `Large` and `place` that take `&mut` are visible
  only in `core::large`. No code outside the module calls them. `range_read_tests.rs` changes the
  model only through `LargeDocs::update` (`View`, `Show`, `Touched`).
- **Graph.** `graph_foreign_reads` −1 is `core::app::cmd::Cmd → core::docs::large::LargeCmd`,
  which is gone with the root variant. `tea_flat_messages` −1 is `core::docs::Msg::Large`, which
  now wraps the `Msg` of a child. Both drops come from the design. The +1 of
  `graph_core_cross_edges` is two real edges, `read::large::fn` and `write_large::fn` →
  `large::registry::Msg`. They are of the same kind as the many `core::app::*::fn →
  core::editor::Msg` edges, and they replace `cmd::Cmd → LargeCmd`. None of the alternatives is
  honest:
  - A docs flat message raises `tea_flat_messages`.
  - A root helper that builds the message for `write_large` is a hidden edge (skill step 11).
  - Moving the sends of the three keys of `write_large` (Write, Move, Quit) changes no module pair.

  So the design keeps the edge. The *number* is the problem (finding 2).
- **Size and names.** The full check log (`/tmp/s4-check-278a.log`) shows that clippy, 4935
  tests, the doc tests and the local format check passed, with `code_size` and traceability.
  The new tests name their requirements.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `tests/unformatted-files.txt` (+14 lines `src/core/large*.rs`) | high | ADR 0040; milestone `structural-refactor.md` ("A pull request that moves or splits such a file formats it and deletes its line"); skill tea-component step 10; CI job `format` | The moved files keep their lines under new paths. `cargo test` (`format_list.rs`) passes because the paths exist. CI runs `.githooks/format-check.sh --base <merge base>`, and `comm -13` of the list against `f1ad49d9` gives all 14 new paths, so the job fails: "A new, moved or renamed file gets formatted, not listed". The local full check ran the format check without `--base`, so it did not see this. Every earlier move (`c7e5a399`, `7e0ac003`, `239c0d8c`, `14b5bedf`, ...) deleted its lines. Measured in the /tmp copy (rustfmt 1.9, so only close to 1.100.1): after the format, `editing.rs` has 319 lines, `owner.rs` 435, `registry.rs` 359 and `write.rs` 368, all above the limit of 300. The handoff note "never `--fix` a listed file" exists for exactly this reason, but it does not allow listing a moved file. | Run `.githooks/format-check.sh --fix` on the 14 files. Then split `editing.rs`, `owner.rs`, `registry.rs` and `write.rs` by topic, with less nesting (AGENTS.md Code), and check functions against the limit of 70 lines. Run `format-check.sh --base origin/main` (or the merge base) before the push. If the split does not fit the step, ask the user for the exception. Do not keep the lines. |
| 2 | `tests/graph-baseline.toml` `graph_core_cross_edges = 904` (from 903) | high | #229 (no raised number without the approval of the user); skill step 10.1 ("A key that goes up is no option"); handoff "no raised number ... unless the user approved that number"; CI job `baselines` | The number goes up, and no approval is recorded. The decisions of 2026-12-18 cover ADR 0044 `graph_cross_edges` +3 and the part tickets #280/#287/#314/#316, not #278 or this key. Without `Exception approved: numbers.graph_core_cross_edges` in the PR body, `baseline-check.sh` fails in CI, apart from the known #254 keys. The edge is real and follows the pattern of the skill (see above), so the code needs no change for it. | Ask the user to approve +1 for `graph_core_cross_edges`, and give the reason: the root builds `docs::Msg::Large(large::Msg::…)` in `read_large` and `write_large`, the wrapping of step 8, which the move makes visible. Put the approval line in the PR body. Another option is a design reduction of one other core cross edge in the same PR. Do not hide the edge behind a root helper. |
| 3 | `src/core/large/queries_tests.rs:477-490` (`the_autosave_waits_for_edits_that_no_save_asked_for`) | low | COMP-4, MODEL-3 | The new test changes the model past `update`: `docs.owners.get_mut(..).writing.as_mut().apply(Op)`. `steps_tests.rs` has the same pattern, but a new test should not add to it. `Step::Edit(Edit::Type(..))` does the same edit through a message, as `docs_tests::saving_large` does. | Make the edits with `docs.update(Msg::Write { step: Step::Edit(Edit::Type('z')), height: 10 })` and do the same for the second edit. |
| 4 | `src/core/docs/cmd.rs:66` (`large_in_order`), `cmd.rs:86-94` (Large arms of `task`), `src/core/docs/backups.rs:49-54` (`Flash`/`Reached`/`Stays`/`Cancel` mapping) | low | AGENTS.md Tests (TDD; tests name requirements); COMP-4 | The decisions moved from the root to the group, and no unit test of the group covers them. The root and runtime tests cover them only end to end. `cmd_order_tests.rs` has a model for this test (`a_command_of_a_backup_is_in_order_and_...`). | Add a `cmd_order` test for WRITE-1 (a large Save is in order, a Read and an Index are not) and a test of `docs::Cmd::task` for TICKET-7. In `docs_tests`, add a test that a `Fit` after a scan that counted gives `Out::Reached`, and that a failed save gives `Out::Flash` and `Out::Stays`. |
| 5 | `src/core/large/registry.rs` `get`, `shown`, `rows`, `shown_owner`, `writing`; `src/core/large/answer.rs:14` `Large::update` | low | COMP-2, skill step 11 (no hidden reads) | These methods give parts of the model (`&Large`, `&View`, `&Writing`, borrowed rows) and are still `pub`. No parent code calls them now, but they stay open doors. `Large::update(&mut self, News)` is `pub` on an inner model, while the other mutators became `pub(super)`. | Make `shown_owner` and `writing` `pub(super)`. Make `get`, `shown` and `rows` `pub(super)` or `#[cfg(test)] pub(crate)` for the root and runtime tests that still read through `Docs::large()`. Make `Large::update` `pub(super)`. |
| 6 | `src/core/large/queries.rs:9` (`view_path`) and `src/core/docs/large_queries.rs:21-25` | low | skill step 4 (a query takes facts) | `large_shows` runs several times on each frame and on each key, through `large_writes`, `large_lines`, `large_draw` and `view_left`, and each run copies the `PathBuf` of the view. A query that takes the fact, `LargeDocs::shows(&self, path: &Path) -> bool`, states the question directly and copies nothing. | Replace `view_path` with `shows(&Path)` (`large_open` can use a `bool` query, `viewing()`), or keep `view_path` and have `large_shows` call it once. |
| 7 | `src/core/large/owner.rs:186-197` (`rows`), `src/core/shared/large_draw.rs` | low | perf (boyscout part III) | `Draw` is now owned, so each frame copies the text of each row of the view. Before, `Cow` borrowed the windows. A file with very long lines copies up to a window per row on each frame. The screen then cuts each row to the width of the column. | Give `large_draw` the width of the column (a fact) and cut `Row::Text`/`Row::Cut` to it in `draw`. Or keep it, and let the perf compare at the top of the stack decide. |
| 8 | `src/core/large/registry.rs:131` (`draw`) | low | behavior unchanged | `draw` gives `Draw::default()` where the old code gave `None` for a view with no owner. The screen would then draw an empty view in place of the note. This cannot happen in production: only tests send `Msg::Close(doc)`, and `view`/`hide` always pair the view with its owner. | No change needed. A comment at `draw` that names the invariant (the view always has its owner) would help. |
| 9 | `src/runtime/range_read_tests.rs:283` | low | comment accuracy | "`Cmd::Large` goes through the commands of the runtime": the root variant is gone. | Change it to "`docs::Cmd::Large`". |
