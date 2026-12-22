# Critic review of dc7d4ee6 (#310, round 2: findings 1 and 2 of round 1)

Reviewed: `git show dc7d4ee6` in `.worktrees/4` (5 files, +52/−54), against the round-1 report
`critic-310-1.md` and `AGENTS.md` (Tests, Code, Commits, No AI attribution). Log of the full check
of this tree: `/tmp/s4-check-310b.log` (HEAD `dc7d4ee6`; 5016 tests run, 5016 passed, 16 skipped;
doc tests ok; format-check with and without `--base 09638d0f`; `EXIT-CORE 0`). I built nothing.

## Verdict: ACCEPT

Both findings are fixed. The three tests moved byte for byte, still run, and still name their
requirements. Nothing used the dropped re-exports. The change of the graph report is honest. I
found no new defect, only one info note.

## Round-1 findings

| # | Round-1 finding | Outcome | Evidence |
|---|---|---|---|
| 1 | `shown.rs:2` module doc at 165 columns | fixed | The doc of `src/core/chat_input/shown.rs` is rewrapped. Every line is at most 100 columns, and the text is the same word for word. |
| 2 | Root re-exports `ChipView` and `context_lines`; the screen test builds a model of `chat_input` | fixed | See the checks below. |

## Checks

**The tests moved unchanged.** I took the set difference of the removed and added lines of the two
test files. Only the import line and the module doc differ: `use crate::core::app::{ChipMove,
ChipView}` was removed from the ui test, and `use super::{Composer, context_lines}` became
`use super::{ChipMove, ChipView, Composer, context_lines}`. The helper `view`, the three tests and
their requirement comments are the same text.

**They are declared and run.** `src/core/chat_input/chip_view.rs:105-107` declares
`#[cfg(test)] #[path = "chip_view_tests.rs"] mod tests;`. `super` is
`composer::chip_view`, which defines `ChipView` and `context_lines` and re-exports `ChipMove` at
line 103. The private field `widest` can be read because the tests are now a child of the module
that owns it. The log shows all three tests passing under their new path:

- `core::chat_input::composer::chip_view::tests::an_empty_line_is_a_row_of_the_window`
- `core::chat_input::composer::chip_view::tests::the_width_is_the_widest_line`
- `core::chat_input::composer::chip_view::tests::a_frame_takes_the_rows_that_fill_the_window`

The two label tests stay in `core::ui::chip_view::tests`: `a_long_label_keeps_its_count` and
`a_count_as_wide_as_the_room_is_cut_too`.

**They name requirements.** The tests keep their comments: BUDGET-1, CLAUDE-50 (W2R-1, W2R-2) and
CLAUDE-49 (W2R-11). The new module doc of the ui test names INTER-15 and CLAUDE-49, which its two
label tests verify. Traceability passed.

**No test was lost.** The total is 5016 tests, the same as round 1 (`/tmp/s4-check-310a.log`):
three left `ui` and three came to `chat_input`. No document, plan or test list names the old path
of the moved tests.

**Nothing used the dropped re-exports.** A whole-word search of `src` and `tests` finds no
`app::ChipView`, no `app::context_lines`, and no `ChipView` or `context_lines` in an
`app::{...}` import. The other uses are inside `chat_input` (`window.rs`, `chip_rows.rs` and its
tests). `Overlay::ChipView` and `Target::ChipView` are other items that share the name. `ChipMove`
is still re-exported (`src/core/app/mod.rs:141`) and used by `app/chip_keys.rs` and `app/mouse.rs`.
Clippy with `-D warnings` passed.

**`ChipMove` leaving the `core/root` line of the graph is honest.** That line belongs to the key
`tea_components_without_alone_test` (`tests/governance/app_graph/tea_alone.rs`, `foreign`). The key
lists the types of other components that the unit tests of a component name, and it reads only the
`*_tests.rs` sources, not production code or `pub use`. The removed ui test was the only unit test
of the root that named `ChipView` and `ChipMove`. No test of `src/core/app` or `src/core/ui` names
`ChipMove` now. The production uses of `ChipMove` in the root are still in the report:
`core::app::chip_keys::fn → …::ChipMove` (uses), `core::app::mouse::fn → …::ChipMove` (uses), and
the table rows of `core::app::chip_keys` and `core::app::mouse`. The `core/root` item stays in the
key for its other names, so the item count does not change. The round-1 remark "the graph does not
count tests" was too broad: this one key reads unit tests. That does not affect this commit.

**No key moved and no snapshot changed.** The commit changes no baseline file and no file of
`tests/snapshots/`. The app-graph governance test passed with the regenerated report.

**Commit.** The header `refactor(chat): move the chip window tests into the chat input` has 62
characters. `.skills/git-commit/scripts/commit-msg-lint.sh` exits 0 on the message. The message has
no `Co-Authored-By` line and names no tool. `Cargo.toml` has no version bump, which is correct:
since `787744bc` (`ci!: drop the version bump of each commit`) VERSION.md gives a version for each
release tag, not for each commit. Sizes: the changed files are far below 300 lines, and
`tests/code_size.rs` passed.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| 1 | commit message of `dc7d4ee6` | info | none | The body calls the screen test "the one user of the root re-exports of `ChipView` and `context_lines`". The test used only `ChipView`; `context_lines` had no user at all, as round 1 found. The code is right. Only the sentence is loose. | No change needed. |
