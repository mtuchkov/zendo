# Critic review 2 of #278 step 1b (7f56ba03, ac40fe42)

Reviewed: `git show 7f56ba03 ac40fe42` on `refactor/large-module-move`, against the round-1 report
`critic-278-1.md`. Only read-only git was used in the worktree. To compare the moved code, the
`src/core/large*` files of 7f56ba03 were formatted in a throwaway folder in /tmp with rustfmt 1.9
(no cargo). Each formatted file was then diffed against the same file or its split parts at
ac40fe42. The folder was deleted afterwards. The full check log `/tmp/s4-check-278b.log` shows
clippy, 4939 of 4939 tests, the doc tests, and the format check with and without `--base f1ad49d9`
all passing.

## Verdict: ACCEPT

Every round-1 finding that needed code is fixed. Finding 2 is left to the PR body, as briefed. The
split moves code without changing it. `Large::edit` keeps every arm and every result. No snapshot,
no graph baseline and no behavior changed. The three new findings are low.

## Round-1 findings

| # | Outcome | Evidence |
| - | ------- | -------- |
| 1 | fixed | All 14 lines are gone from `tests/unformatted-files.txt`. The log has `format-check: the list has no line that the list of f1ad49d9 does not have`. Formatted with rustfmt 1.9, 13 files of 7f56ba03 are identical to ac40fe42 apart from the moved parts and the `mod` lines. `large_tests.rs` differs only by the two new helpers. Moved code, compared line by line: `asks.rs` (`scan`, `spot`, `cancel_reads`, `ask`, `want`, `place`, `reach`) is the same as the old tail of `owner.rs`. `owner_save.rs` (`Told`, `save`, `saved`, `in_no_file`, `retries`, `save_due`) is the same as the old tail of `editing.rs`. `routes.rs` (`answer`, `answered`, `answer_of`) is the same, except that `answer` becomes `pub(super)`, which a sibling module needs. `write/save.rs` (`start_save`, `saved`, `scanned`, `rebase`, `drop_edits`) is the same; `pub(in crate::core::large)` is the old `pub(super)` seen from `write.rs`, and the child reads the private fields of `Writing` without any field being widened. `writes`, `saving` and `drops` moved to `queries.rs` without change. **`Large::edit`:** `col` and the `NOT_YET` error come first, as before. Undo and Redo go to `history`, and Left, Right, Home and End go to `moved`, where the guarded Left and Right arms come before the plain ones and Home falls to `_ => (row, 0)`. All other edits go to `change`, which tries `in_line` first (Type, Newline, Backspace with `col > 0`, Delete with `at < len`) and then `joined` (Backspace with `row > 0`, Delete with `row + 1 < lines`). This keeps the old order for Backspace and for Delete. The ops are equal (`removed: vec![text.to_string()]` matches `text.clone()`). The no-op result is still the clamped `(row, col)`, and `held(row - 1)?` and `held(row + 1)?` still propagate through `?`. `lines()` is a `&self` query, so reading it later changes nothing. Files: largest 294 lines (`owner.rs`); clippy and `code_size` pass. The modules hold one topic each. |
| 2 | out of scope | Recorded in the PR body by the coordinator. The baselines are unchanged in both commits. |
| 3 | fixed | `the_autosave_waits_for_edits_that_no_save_asked_for` now changes the model only through `LargeDocs::update`. It answers the reads (`read_all`) and edits with `Step::Edit(Edit::Type(..))`. See new finding N1 for one assertion that became weaker. |
| 4 | fixed | `the_save_of_a_large_document_is_in_order_and_its_scan_and_reads_are_not` fails if `large_in_order` is wrong for any of the three. `a_command_of_a_large_document_names_the_task_of_its_part` fails if `docs::Cmd::task` names the wrong part or ticket. `a_save_that_did_not_write_is_told_as_words_and_a_stay_by_the_group` fails if `large_said` drops `Flash` or `Stays`. `a_place_that_a_later_scan_counted_is_told_by_the_group` asserts that `Out::Reached(50)` is present, so it fails if the mapping is gone. All four ran green in the log. |
| 5 | fixed | `get`, `shown` and `rows` are `#[cfg(test)] pub(crate)`. `shown_owner` and `Large::update` are `pub(super)`. `writing` is `pub(super)` in the build and `pub(crate)` under `cfg(test)`, for `write_large_tests` and `large_save_tests`. No production caller was lost: `clippy --all-targets -D warnings` builds the lib without `cfg(test)`, and every caller outside `core::large` sits in a `*_tests.rs` file behind `Docs::large()`, which is itself `#[cfg(test)]`. The pair of `writing` copies a one-line body, but Rust has no `cfg_attr` for visibility, so this is acceptable. |
| 6 | fixed | `viewing()` and `shows(&Path)` take `&self` and a fact and give a `bool`, with no copy. `large_shows` is `library.current().is_some_and(\|p\| large.shows(p))`, which is equal to the old `view_path() == current()`. `view_path` has no caller left. |
| 7 | left; reason partly sound | Deferring the question to the perf compare at the top of the stack fits for documents with short lines: `perf-tool` browses 10 MB and 50 MB markdown files. But the cost this finding names comes from long lines. Each row copies its text on each frame, up to a whole window (`BUDGET` = 10 MB) for a `Cut` or long `Held` row. No perf scenario has such lines, so the compare cannot decide this case. See N2. |
| 8 | fixed | The doc comment of `draw` names the invariant. `Msg::Close` has no production sender, and a leaving document is never the document of the view, because `view` opens a new number. |
| 9 | fixed | The comment in `range_read_tests.rs` now reads `docs::Cmd::Large`. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| N1 | `src/core/large/queries_tests.rs:139-140` (`the_autosave_waits_for_edits_that_no_save_asked_for`) | low | AGENTS.md Tests (a test fails without the behavior it names) | The last step types `y` while the save runs and asserts `!autosave_waits()`. `autosave_waits` is `changed_since_save() && !saving()`, so the assertion holds even if the edit is refused (an `Out::Flash` of `SAVING`). The old test asserted `writing.apply(..)` and so proved the edit landed. As written, "an edit typed while the save runs" is never shown to be an edit. | Assert that the step tells nothing: `assert!(write(&mut docs, Step::Edit(Edit::Type('y'))).is_empty(), "the edit lands")`. Do the same for `z`. |
| N2 | `src/core/large/owner.rs:243-245` (`rows`: `text.into_owned()`), `LargeDocs::draw`; round-1 finding 7 | low | perf (boyscout part III) | The reason for keeping the owned `Draw` (let the perf compare decide) does not cover the case at risk. The stack's perf scenarios use markdown with short lines. A file with long lines (minified JSON, base64 logs) copies up to a window of bytes per row on each frame, where before the rows were borrowed. | Either give `draw` the width of the column and cut `Row::Text` and `Row::Cut` there, or add a long-line document to the perf compare of the stack. At least record in the PR body that the compare does not measure this case. |
| N3 | `src/core/large_tests.rs:591-611` (`grown_read`) | low | test precision | The old inline code matched `answer: Ok(bytes)` and panicked on anything else. `grown_read` passes any `answer` through. This is harmless today because the helper `answer` always gives `Ok` for a read. | No change needed. |

Checked and holding: neither commit message names an AI tool or has a `Co-Authored-By` line. Both
headers are at most 72 characters (71 and 70), and both messages pass `.githooks/commit-msg`. No
version bump is needed: `VERSION.md` (ADR 0041) changes the version only at a release. No file
under `tests/snapshots` changed. The new edges in `tests/app-graph.dot` (`editing::fn` →
`write::Op` and `shared::large_doc::Edit`, from the free function `in_line`, and `Told` moving to
`owner_save`) change no baseline number.
