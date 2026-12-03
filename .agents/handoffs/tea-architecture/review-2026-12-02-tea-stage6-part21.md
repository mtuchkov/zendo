---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 21 (plan 6.3e5): d05a6196"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 21 of the move to The Elm Architecture

The review covers d05a6196 (plan 6.3e, part e5). The editor now records, for each of its last 64
versions, the lines that the version kept at the start and at the end of the text
(`text/editor/touched.rs`). `fit_written` sends `editor::Msg::Written` with no lines, and
`Document::written` gives `Kept::update_lines` only the range that the editor names. Without a
known range, `update_lines` compares all lines. `Kept` keeps its own copy of the source. The walk
replaces blocks in place, the sums go on from the first changed block (`kept_sums.rs`), and the
tags of the head come from the blocks (`kept_tags.rs`). Every path that changes the lines of the
pane editor names correct rows, the model follows each action, and the sums, the lookups and the
tags agree with a new model. A typed key in release now costs about 1 ms with its draw on 300 KB
and on 1.2 MB. Before, it cost 2.5 to 7.7 ms. Four low findings remain. In release, nothing checks
the range that the editor names (D21-1). The model keeps a second copy of the source (D21-2). Two
tests can no longer fail on the keys that they were written for (D21-3, D21-4).

## Scope

Reviewed: the diff of d05a6196. That is `touched.rs`, every writer of `Editor::lines`
(`edit.rs`, `select.rs`, `marks.rs`, `fence.rs`, `date.rs`, `wrap.rs`, `history.rs`), `Msg::Line`,
`retitle`, `Writer::external`, `hold`, `keep_saved`, `start_new`, `start_on`, `Float::new`,
`geometry.rs` (`update`, `written`, `changed`), `fit_model.rs`, `read.rs` (`note_head`),
`notes.rs` (`line_tags`), and in `text/markdown`: `change.rs`, `kept.rs`, `kept_walk.rs`,
`kept_sums.rs`, `kept_tags.rs`, `kept_window.rs`, `kept_words.rs` and `kept_view.rs`. The tests in
`version_tests.rs`, `kept_tests.rs`, `kept_window_tests.rs`, `write_window_tests.rs` and
`tests/document_text.rs` were reviewed too. They were checked against DOC-1, DOC-2, DOC-7, DOC-10,
DOC-17, DOC-25, DOC-26, VIEW-6 and BUDGET-1.

Not reviewed: the word pass of a stale tail (D18-7, an open question to the user) and the render
of one long pasted paragraph (plan 6.3d). Their costs show in the measurements below, and no
finding counts them.

Each finding was reproduced with a probe or a mutation in a copy of the repository. The probes are
not in the repository.

Probes that found no defect:

- The ranges of the editor. Each writer of `lines` in `text/editor` names the rows that it
  changed, in the coordinates of the new text. This covers typing, Enter, the closing fence of
  Enter (inserted before its `touch`), backspace and delete across a line end, the delete of a
  selection over many lines, the marks, the quote, the code fence around lines and away from them,
  the hard wrap, the date and the date keys. `Msg::Line` names its row. `set_text`, `clear_text`,
  undo, redo and `external` compare the lines (`touch_compared`). `touch(0..0)` after them adds a
  version with no change. Each replacement of the pane editor goes through `Editor::after`, which
  forgets the steps, so the first fit after it compares all lines. A float starts at version 0,
  but `fit_written` does not run while a float is open, so the model never mixes the versions of
  two editors. `touched_since` answers only when the step of `version + 1` is still kept. A model
  that is 64 versions behind, such as after a paste of more than 64 characters, compares all
  lines.
- `probe_the_model_follows_the_editor`: a property test in `version_tests.rs` of the copy. It ran
  400 cases with 4 seeds in debug, with the debug assertions on. Random actions of the editor run
  on lines with fences, tags, front matter rules, quotes and titles. After each group of actions,
  `update_lines` takes the range from `touched_since` with a random limit, a random resize and a
  random scroll. After each update, the probe checks five things against a new model and against
  `tags_in` of the whole text: the source of the blocks, the sums of lines, rows and words before
  each block, the totals, the tags, and the rows once all blocks render.
- `probe_the_model_follows_each_action` (`tests/` of the copy): the app in write mode on a 400
  paragraph note with front matter and tags. The probe types a tag, opens a fence above tag lines,
  types a tag in the fence, pastes 3,000 lines with tags, and cuts 2,500 lines. Then it types 100
  keys, undoes twice and redoes. It also merges an external change into write mode (UNDO-13), types
  a key after it, changes a line with `Msg::Line`, makes a retitle that adds front matter, and
  types a key after a resize. After each step the model has the version of the editor, its blocks
  hold the lines of the editor, and its sums, totals and tags are right. Its rows, all rendered,
  are the rows of a new model.
- The proptests `an_edit_with_a_limit_keeps_the_rest`, `the_kept_blocks_follow_each_edit`,
  `the_editor_knows_the_lines_that_changed` and `each_change_of_the_lines_makes_a_new_version`
  pass with 8 more seeds in release.
- Mutations. Iterating the blocks backward in `tags_from` fails both proptests of `kept_tests.rs`.
  A `Msg::Line` that names `0..0` fails `a_click_on_a_task_box_in_write_mode` in debug only, see
  D21-1.
- A difference that this commit did not cause: after the external change of the probe, a new
  `Kept` of the text has one row more than `render_live` (an empty last row). The same probe gives
  the same difference at d05a6196~1.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| D21-1 | low      | `src/text/markdown/kept.rs:161` | In release, nothing checks the range that the editor names; a wrong range leaves wrong rows in write mode until a full compare, and the only check is a debug assertion that compares all lines on each key. | DOC-1, DOC-2 || fixed (8b79cfc9) |
| D21-2 | low      | `src/text/markdown/kept.rs:107` | `Kept` keeps the source a second time beside the source of each block: 1.5 MB more live heap on a 1.2 MB note. | DOC-26 || fixed (4b984960) |
| D21-3 | low      | `tests/document_text.rs:139`, `src/core/ui/read.rs:33` | The two-app test no longer pins the key of the tags memo: write mode takes its tags from the model, so the test passes without the identity in the key. | VIEW-6 || fixed (4b984960) |
| D21-4 | low      | `src/core/ui/read.rs:29` | No test fails when the head takes the tags of the model without its version check. | DOC-2, BUDGET-1 || fixed (4b984960) |

### D21-1: a wrong range is not seen in release

`Kept::update_lines` trusts `since` from `Editor::touched_since`. The only check is the
`#[cfg(debug_assertions)]` block, which compares every line before and after the range. In
release, a writer of `lines` that names too few rows makes a model whose source is not the text
of the editor. Write mode then draws the old rows, and nothing makes them right while the version
of the model goes on. A read-mode update compares all lines and corrects them, and so does a
replacement of the editor. In debug builds, the same check compares all lines on each key. That
is the work in the size of the note that this commit removes, and `lines_read` does not count it.
So `a_key_reads_only_its_lines_and_the_window` cannot see it.

No writer names a wrong range today (see the probes above). The risk is the next writer. The
editor has public `lines` and a public `changed(rows)`, and any caller in `core` can name rows.

Mutation: `Msg::Line` calls `e.changed(0..0)`. In debug,
`a_click_on_a_task_box_in_write_mode` fails, but only through the assertion. In release it passes.
The probe `probe_a_changed_line_shows` changes a line with `Msg::Line` and draws. In release the
screen shows the old line (`paragraph 1 of the note #tag1`) in place of the new one.

Suggested fix: in `update_lines`, check the named range in O(1) in all builds. For example,
compare the counts and the two lines at the edges of the range (the last line before it and the
first line after it). Use `Change::of` when they differ. Keep the full check only in tests, behind
`cfg(test)`. Make `a_click_on_a_task_box_in_write_mode` check the drawn row, not only the text.

### D21-2: the model keeps the source twice

`Kept::src` is a full `Vec<(String, Mark)>`, and each `Block::src` already holds the lines of its
block. With the editor's `lines`, the source of a note is in memory three times. For each stale
line it is there four times, because a raw block keeps its text as its rows too. Probe
`probe_memory_of_the_model` (a counting global allocator, release, a 1.2 MB note of 35,203 lines,
width 116):

| Commit | Model with a limit of 150 rows | Model, all rendered | One copy of the source |
| ------ | ------------------------------ | ------------------- | ---------------------- |
| d05a6196~1 | 14.3 MB | 15.4 MB | 2.3 MB |
| d05a6196 | 15.8 MB | 16.9 MB | 2.3 MB |

The model is about 13 times the size of the text. The commit adds 1.5 MB on 1.2 MB. Before it,
each key copied the lines for a moment instead (the `src` of `fit_written`), so the peak is about
the same. The handoff names the double source as left work. No requirement limits the memory of
the model, though DOC-26 limits the cache of earlier blocks. This finding records the cost so
that a part of 6.3 or 6.4 owns it.

Suggested fix: let a block keep its line count (a range of `Kept::src`) in place of its own lines.
Copy the lines only when a block goes to the spare store, which needs them for its identity.
Alternatively, share the lines (`Rc<str>`) between `Kept::src`, the blocks and the raw rows.

### D21-3: the two-app test does not pin the tags key any more

Plan e5 adds a tag to each text of `two_apps_in_write_mode_draw_their_own_rows`, "so the key of the
tags of the head is pinned". In the same commit, `note_head` takes the tags of write mode from the
model whenever the model has the version of the editor. Each app has its own model, so the
fallback memo `("tags", stamp((app.identity, path, version)))` is not reached in this test.
Mutation: remove `app.identity` from that key. The test passes. With the fallback forced as well,
it fails ("the tags of its own text"). The fallback still serves write mode while the model is of
another version. For example, an external change can reach the pane while a float is open and
`fit_written` does not run. The handoff lists "the tags key test gap" as left.

Suggested fix: reach the fallback in a test with two apps. For example, draw the head of each app
after an edit and before the next fit, or with a float open over the pane after an external change
of its file. Or test the key of the fallback directly. Then the identity mutation fails a test.

### D21-4: the version check of the model tags has no test

`note_head` takes `doc.kept().tags()` when `d.version() == Some(editor.version())` and the path is
the note. The version check matters when the model still has the blocks of write mode and the
pane holds a newer text. For example, read mode after a change of the file computes the head in
`read_key` before `send_read` replaces the model. The head and the key of read mode would then
carry the tags of the old text.

[MUTATION RESULT]

Suggested fix: add a test where the model holds an older version of the same path. For example,
write a tag in write mode, press `esc`, change the file outside, and draw. The head must show the
tags of the new text. The test fails when the version check is removed.

## Measurements

Probe `probe_bench` in release, 120 by 50, the cursor near the top, mean of 60 typed keys, each
with its draw. The other columns are single runs.

| Note | Commit | Key + draw | Paste of 10,000 lines + draw | Next key | Undo of the paste + draw | Next key | External change (message) | Next key |
| ---- | ------ | ---------- | ---------------------------- | -------- | ------------------------ | -------- | ------------------------- | -------- |
| 302 KB prose | d05a6196~1 | 2.46 ms | 90 ms | 42.5 ms | 28.6 ms | 2.8 ms | 3.2 ms | 2.4 ms |
| 302 KB prose | d05a6196 | 1.01 ms | 98 ms | 45.7 ms | 28.9 ms | 1.6 ms | 3.5 ms | 0.95 ms |
| 1.2 MB prose | d05a6196~1 | 7.72 ms | 188 ms | 30.2 ms | 65.0 ms | 8.2 ms | 21.6 ms | 7.6 ms |
| 1.2 MB prose | d05a6196 | 1.03 ms | 181 ms | 21.7 ms | 52.6 ms | 3.8 ms | 9.4 ms | 1.05 ms |
| 298 KB rust | d05a6196~1 | 4.90 ms | 912 ms | 9.6 ms | 37.1 ms | 5.4 ms | 6.2 ms | 4.6 ms |
| 298 KB rust | d05a6196 | 1.06 ms | 909 ms | 1.13 ms | 40.8 ms | 1.0 ms | 3.7 ms | 0.95 ms |

The typed key now costs the same on 300 KB and on 1.2 MB, as the commit says. The handoff reports
0.19 to 0.20 ms for the key alone, which these numbers do not contradict. The first key after an
external change is as fast as any other key. The paste, its undo, and the key after a paste of one
long paragraph are still far over 8 ms. The commit neither causes nor changes that. The pasted
lines are one paragraph, so the next key renders it whole (plan 6.3d). The paste into the rust
file takes 0.9 s at both commits. No profile was made, and plan 6.3d or 6.4 should own it.

## Fix review

Reviewed: 4b984960, the fixes of D21-1 to D21-4, in the same commit as plan step 6.3(d). The review
used a new copy of the repository and its parent 4b984960~1. It checked each fix with a mutation
against the tests, and reran the probe of D21-2 with a counting global allocator in release.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D21-1 | 4b984960 | a critic with a new context that did not write the fix | rejected | `update_lines` now compares the old line before the named range and the old line after it with the new lines, in every build, and compares all lines when they differ (`kept.rs:197`). A range that ends next to a changed line is caught: `a_wrong_range_of_the_editor_compares_all_lines` fails when the edge check is removed. Three gaps remain. (1) A range at a wrong place whose edges are unchanged still passes in every build. Mutation: `Msg::Line` calls `e.changed(0..0)` (`editor.rs:239`). Then the old line before the range does not exist and the old line after it is line 0, which did not change. Probe `probe_a_changed_line_shows` (write mode on a note of 40 paragraphs, `Msg::Line` on line 6, draw) shows `paragraph 2 of the note` in place of the new line, and the model keeps the old line. (2) The full compare moved from `debug_assertions` to `cfg(test)` (`kept.rs:185`). `cfg(test)` is set only for the unit tests of the library, not for the integration tests in `tests/`, which drive the app. The integration tests therefore lost the check that found this mutation in part 21. With the mutation, all 1,801 tests now pass, where before `a_click_on_a_task_box_in_write_mode` failed in debug. (3) The screen check added to `a_click_on_a_task_box_in_write_mode` does not fail with the mutation either. The model there is two versions behind when it updates, and the range of the second version covers the task line, so the model is right by chance (the drawn model rows are `["intro", "", "☑ milk"]`). Suggested change: keep the edge check in release, and run the full compare under `debug_assertions` again, also in the integration tests. The tests of the cost count the lines that the model reads, not the time, and the check does not read through that counter. Make the test change one line and draw before any other version, as the probe does, so that it fails with the mutation. Better still, replace the public `changed(rows)` with an editor method that sets a line and names its own row, so that no caller can name a wrong range. |
| D21-2 | 4b984960 | same | accepted | A block in the document keeps only its line count (`Lines::At`). A block gets a copy (`Lines::Own`) before a change replaces the lines around it (`own_changed`), and when it goes to the store of earlier texts (`put_spare`). The blocks that a walk made share the source again (`share`). `check_views` asserts in the property tests that no block of the document keeps a copy. A mutation that gives no copy before the change (`own_changed` returns at once) fails 16 tests, among them `the_kept_blocks_follow_each_edit`, `an_edit_with_a_limit_keeps_the_rest` and `a_closed_fence_keeps_the_rows_of_the_tail`. The spare store compares its blocks by their own copy (`b.lines(&[], 0)`), which every spare block has. `probe_memory_of_the_model`, release, the 1.2 MB note at width 76: a model with a limit of 150 rows takes 7.9 MB at the parent and 6.1 MB now, and all rendered 22.0 MB and 20.1 MB. One copy of the source is 1.8 MB, so the saving is that copy, as the commit says. A raw block still keeps its source lines as its rows, which the finding named and the fix did not intend to change. |
| D21-3 | 4b984960 | same | accepted | `two_apps_have_the_tags_of_their_own_text_before_the_model_takes_it` reaches the fallback of the tags in `note_head`: it changes a line of the editor with no fit and builds the head as `fit_document` does, before the model takes the text. With `app.identity` removed from the key of the fallback (`read.rs:32`), the test fails and no other test fails. |
| D21-4 | 4b984960 | same | accepted | `the_head_has_the_tags_of_a_new_text_before_the_model_takes_it` holds a new text with other tags under the same path, then builds the head before the model takes it. With the version check removed from the filter of the model tags (`read.rs:30`), this test and the test of D21-3 fail. The section of D21-4 above still holds the placeholder `[MUTATION RESULT]` in place of the mutation result of the first review. |
| D21-1 | 8b79cfc9 | a critic with a new context that did not write the fix | accepted | The three gaps are closed. (1) `Editor::changed` is private (`text/editor/mod.rs:125`), and the only public way to set one line is `Editor::set_line(row, text)`, which names `row..row + 1` itself; `Msg::Line` uses it (`editor.rs:236`). No code outside `text/editor` names a range now. The chat input still writes `input.lines` of its own editor directly, which no model of a document reads. (2) The full compare of all lines is under `debug_assertions` again (`kept.rs:186`), so the integration tests have it; the edge check stays in every build. (3) Mutation: `set_line` names `0..0`. In debug, `a_line_set_from_outside_names_its_row`, the property test `the_editor_knows_the_lines_that_changed` (action 19 sets a line) and `a_line_set_in_write_mode_shows_at_the_next_draw` fail, and no other test of 1,830. In release, `a_line_set_in_write_mode_shows_at_the_next_draw` fails on its screen check (`document_text.rs:1334`), not on the assertion: the line is changed far from the cursor and drawn before any other version. |

## Checks run

On a clean copy of d05a6196:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,789 tests run, all pass, 3 skipped. This includes `code_size`,
  `traceability`, `doc_limits` and `user_data_writes`.
- Sizes: `kept.rs` 296 lines, `kept_sums.rs` 134, `kept_walk.rs` 157, `kept_tags.rs` 64,
  `touched.rs` 90, `geometry.rs` 201, `notes.rs` 245. The tests live in `*_tests.rs` or in
  `tests/`, and each names its requirements. The version goes from 0.139.289 to 0.139.290, a
  patch step as in the other commits of the branch.

With the probes added to the copy:

- `probe_the_model_follows_each_action` and `probe_the_model_follows_the_editor` (4 seeds) pass.
- `probe_a_changed_line_shows` passes, and fails in release with the mutation of D21-1.
- `probe_bench` in release at d05a6196 and at d05a6196~1: the table above.
- `probe_memory_of_the_model` in release at both commits: the table of D21-2.
- Mutations: see "Probes that found no defect", D21-1, D21-3 and D21-4.
