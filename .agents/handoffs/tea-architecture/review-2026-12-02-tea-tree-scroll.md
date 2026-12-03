---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, the scroll of the file tree: 77449d7d, bd2d75c3"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the scroll of the file tree

The review covers 77449d7d and bd2d75c3. They fix the report that the wheel could not reach every
row of a long expanded tree. 77449d7d made the wheel move the selection with the rows.
bd2d75c3 replaced that with the choice of the user (FILES-88, FILES-89): the wheel scrolls the
rows alone, and the selection stays on its row, also off the screen. `fit_tree` now goes to the
selection only when its index differs from the index at the last fit (`tree_fit`) or when
`key_tree` set `tree_follow`. The wheel now reaches every row, and the clamp at the end is
correct. The condition is too narrow, though. A change of the height (T-1), a FILES-58 reveal that
lands on the same index (T-2), and the keys of the name filter (T-3) leave the selection off the
screen. Before these commits each of them showed it. The new test does not fail when the
`tree_follow` line is removed (T-4).

## Scope

Reviewed: the diff of both commits (`src/core/app/files_tree.rs`, `src/core/app/files_state.rs`,
`src/core/app/tree_keys.rs`, `tests/tree_scroll.rs`, `docs/zendo/files/files-views.md`). Also
reviewed: every path that sets `Tree::sel` or `Tree::scroll` (`select_row`, `reveal`,
`reveal_current`, `follow_current`, `next_view`, `pick_view`, `first_selectable`, `expand_all`,
`collapse_all`, `activate`, `key_tree`, `move_in_tree`, `key_filter`, `filter_changed`,
`toggle_filter_regex`), the callers in `tree.rs` and `tree_msg.rs`, and where `fit` runs
(`step.rs`, `fit.rs`). These were checked against FILES-57, FILES-58, FILES-88, FILES-89,
PANES-14 and LAYOUT-3.

Not reviewed: a rescan that adds rows above the selection. The selection is an index, so after
such a scan it points at another row. That behavior predates these commits. A probe that waited
20 s for a scan of a new file did not see the scan, so no finding is claimed.

Each finding was reproduced with a probe in a copy of the repository at bd2d75c3 (terminal
140 x 30, 50 folders opened with `*`, 351 rows). The probes are not in the repository.

Probes that found no defect:

- The wheel past the end: `fit` runs after each message (`step.rs:52`), so the scroll is clamped
  to `rows - h` at once. After 3 x 351 wheel turns with no draw, the scroll is 327 (351 - 24), and
  one turn up moves the rows.
- A click on a row changes the index, so the fit follows. The clicked row is already on the
  screen. `v` goes through `key_tree`. `next_view`, `pick_view` and `collapse_all` set the scroll
  to 0 themselves.
- `Delete`, `F2` and `m` on an off-screen selection set `tree_follow` (the key passes through
  `key_tree` first) and open a question. So the row shows in the same step as the question.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| T-1 | medium | `src/core/app/files_tree.rs:237` | When the tree gets lower (terminal resize, a pane below), a selection that only keys moved leaves the screen and stays off it. | FILES-89, LAYOUT-3 | fixed |
| T-2 | medium | `src/core/app/files_tree.rs:182`, `src/docs/tree/fold.rs:13` | FILES-58 does not show the row of the open document when the reveal selects the same index as the last fit, for example when the tree is hidden and shown again after a wheel scroll. | FILES-58, FILES-89 | fixed |
| T-3 | medium | `src/core/app/tree_keys.rs:131`, `:132`, `:137`, `:147`, `:157` | The keys of the name filter do not set `tree_follow`, so after a wheel scroll a typed letter selects the first match without showing it, and `up` at the first match does nothing visible. | FILES-89 | fixed |
| T-4 | low | `tests/tree_scroll.rs:92` | The test shows the selection again with `down`, which moves the selection, so it passes when `self.tree_follow = true` is removed from `key_tree`. | FILES-89 | fixed |
| T-5 | low | `docs/zendo/files/files-views.md:1`, `:69`; `src/core/app/files_tree.rs:231` | The spec front matter and its list of tests do not record FILES-88 and FILES-89, and the doc comment of `fit_tree` still says that the selection stays in the view. | - | fixed |
| T-6 | low | `docs/zendo/files/files-views.md:66` | FILES-89 joins two triggers in one Event requirement, and "a key of the tree" does not say what else shows the selection again. | FILES-89 | fixed |
| T-7 | low | `src/core/app/tree_keys.rs:34`, `src/core/app/tree.rs:78` | After a wheel scroll, `enter`, `l` and `a` act on the selected row that does not show. | FILES-89 | fixed |

### T-1: a lower tree hides the selection

Before bd2d75c3, each fit kept the selection in the view. Now the fit follows only when the index
changed or `tree_follow` is set. A resize changes `h` and neither of them. FILES-89 lets the
selection leave the screen only through the wheel.

Probe `probe_resize_keeps_key_selection`: `home`, then `down` 20 times. Row 20 shows at height
30. The terminal then gets lower (height 14), and row 20 is no longer on the screen. No key of
the tree brings it back without moving the selection. The probe passes at 309f897e (before both
commits) and fails at bd2d75c3. The same happens when another pane takes rows from the tree.

Suggested fix: record that the wheel moved the view away, instead of recording the last index. For
example, `scroll_tree` sets a flag `tree_free`. A key, a change of the selection and a reveal
clear it. `fit_tree` follows the selection whenever `tree_free` is false. A resize then keeps a
selection that the user did not scroll away from. Add the probe as a test.

### T-2: FILES-58 selects the row of the open document but does not show it

`Tree::reveal` sets `sel` to the row of the document. When that is the index that the last fit
saw, `fit_tree` does not follow, and the scroll stays where the wheel put it.

Probe `probe_reopen_tree_shows_open_document`: `l` on `docs/f01/b/note-0.md` (row 13), 40 wheel
turns down, then the tree is hidden and shown (`toggle_tree` twice). FILES-58 selects row 13, but
row 13 is not on the screen. The user opens the tree and does not see the open document. The same
cause applies, by reading, to opening the same document again from the find panel. It also
applies to a click on a view letter (`pick_view` sets the scroll to 0, and `RevealCurrent` can
select the old index).

Suggested fix: a reveal shows the selection. Set the follow flag in `Files::reveal` and
`Files::reveal_current`, or better, keep the flag in `Tree` next to `sel` and `scroll`, so that
`Tree::reveal` sets it and the deferred reveal after a scan (`scan.rs:205`) sets it too.

### T-3: the keys of the name filter do not show the selection

`key_tree_find` and `key_filter` do not go through `key_tree`, so they never set `tree_follow`.
`filter_changed`, `toggle_filter_regex` and a typed letter set `sel = 0`. When `sel` was 0 before,
the index does not change, and the fit keeps the scroll of the wheel. `up` at the first match and
`down` at the last match also leave the index as it was.

Probes `probe_filter_typing_shows_first_match` and `probe_filter_up_shows_selection`: `` ` ``,
`note` (200 matches), 20 wheel turns down. Then `-` is typed: `sel` is 0, and row 0 is not on the
screen. In the second probe, `up` leaves row 0 off the screen.

Suggested fix: set the follow flag in `key_filter`, `filter_changed` and `toggle_filter_regex`
(or in the `TreeMsg::Filter`, `FilterChanged` and `FilterRegex` arms). With the flag of T-1, a
change of the selection clears it as well.

### T-4: the test does not cover `tree_follow`

`the_wheel_reaches_every_row_of_a_long_tree` checks that "a key shows the selection again" with
`down`. `down` changes the index, so `tree_fit != Some(sel)` makes the fit follow without the
flag. Mutation: `self.tree_follow = true;` removed from `key_tree`. Both tests of
`tests/tree_scroll.rs` still pass. `probe_home_on_top_row_after_wheel` (`home` on row 0 after a
wheel scroll) fails with the mutation and passes without it. Also,
`the_keys_reach_every_row_of_a_long_tree` passes at 309f897e. It documents FILES-88 but did not
fail before the fix. No test covers T-1, T-2 or T-3.

Suggested fix: after the wheel, press a key that leaves the index as it is (`home` on row 0, or
`end` on the last row), and check that the row shows. Add the probes of T-1 to T-3 as tests.

### T-5: the documents do not follow the change

`files-views.md` still has `revision: "5"`, and its note ends with the approval of 2026-12-01. No
revision records FILES-88 and FILES-89 from the approval of 2026-12-02. The paragraph "Tests that
verify detailed requirements" does not name `tests/tree_scroll.rs` (FILES-88, FILES-89). The doc
comment of `fit_tree` ("the selection stays in the `rows` rows, and in the view of `h` rows") no
longer holds after a wheel scroll.

Suggested fix: add revision 6 to the front matter note, with the source and date of FILES-88 and
FILES-89. Name `tests/tree_scroll.rs` in the list of tests. Correct the doc comment of
`fit_tree`.

### T-6: FILES-89 has two triggers and an open term

FILES-89 states the wheel and "when a key of the tree comes" in one Event requirement. It does not
say whether the keys of the name filter, a FILES-58 reveal or a size change show the selection
again. T-1 to T-3 come from that gap. The code reads "a key of the tree" as "an action of
`[tree]` that reaches `key_tree`".

Suggested fix: the defect is in the requirement. Ask the user to split it. FILES-89 keeps the
wheel. A new ID says what shows the selection again: a key of the tree or of its name filter, a
move of the selection by FILES-58, and a change of the height while the selection showed. The new
text needs the approval of the user.

### T-7: a key acts on a row that does not show

After a wheel scroll, `enter` opens the selected file, which is off the screen. Probe
`probe_enter_acts_on_unseen_row`: row 4 (`docs/f00/a/note-1.md`) is selected, 40 wheel turns
down, `enter`, and `note-1.md` opens. `l` and `a` (add to the chat) act the same way, with no
question. FILES-89 allows this: the selection stays on its row, and the key shows it in the same
step. The user may still expect the first key after a scroll to act on what the screen shows.

Suggested fix: no change in the code while FILES-89 stands. Confirm the behavior with the user.
If the user wants it, the first key after a wheel scroll only shows the selection, or `enter`
acts only on a row that shows.

## Checks run

At bd2d75c3 in the copy: `cargo clippy --all-targets -- -D warnings` passes, and `cargo nextest
run` passes (1,745 tests, 3 skipped). That includes `traceability`, `doc_limits`, `code_size`
and `tests/tree_scroll.rs`. `.githooks/commit-msg` accepts both messages. The version goes
0.139.275 to 0.139.276 to 0.139.277.

## Fix review

A second critic with a new context reviewed 703f972b (T-1 to T-5) and c1709a8a (the decision of
the user on T-6 and T-7: FILES-89 keeps the wheel alone, new FILES-90). `Files::wheeled` now holds
the selected row at the last wheel scroll. `fit_tree` follows the selection unless `wheeled` is
that row. `key_tree`, `key_filter`, `select_row`, `reveal`, `reveal_current`, `set_view`,
`next_view` and `pick_view` clear it. `selection_hidden` uses `tree_h`, the height at the last
fit, and `key_tree` and `key_filter` return early on open, preview and add to the chat.

The probes ran in a copy at c1709a8a (terminal 140 x 30, the tree of `tests/tree_scroll.rs`, 351
rows). Each new test was also run against the code of bd2d75c3 and against one mutation of the
fix at a time. The probes are not in the repository.

| ID | Verdict | Evidence |
| --- | ------- | -------- |
| T-1 | fixed | `a_lower_tree_keeps_the_selection_of_the_keys` fails at bd2d75c3 and passes now. |
| T-2 | fixed | `a_tree_shown_again_shows_the_open_document` fails at bd2d75c3 and when the clear in `reveal` and `reveal_current` is removed. |
| T-3 | partly fixed | The keys that reach `key_filter` show the selection: the probes of the first report pass. The `[textbox]` keys of the filter do not: T-8. |
| T-4 | fixed | `a_key_that_keeps_the_selection_shows_it_again` fails when the clear in `key_tree` is removed. Other gaps of the tests: T-10. |
| T-5 | partly fixed | Revision 6 and the doc comment of `fit_tree` are correct. The paragraph "Tests that verify detailed requirements" (`files-views.md:70`) still does not name `tests/tree_scroll.rs`. Only the front matter note names it. |
| T-6 | fixed, new text has open points | FILES-89 has one trigger, and FILES-90 says what shows the selection again. The text of FILES-90 has open points: T-9, T-11. |
| T-7 | fixed | `enter` (`enter_on_a_hidden_selection_shows_it_first`), `l` and `enter` in the filter (probes) only show a hidden row and act at the next press. A click on a shown row while the selection is hidden opens the clicked row at once (probe). That is correct, because the clicked row shows. The fold keys: T-12. |

Probes that found no defect:

- `home` on row 0 after the wheel (T-4 of the first report), a typed letter and `up` in the
  filter after the wheel (T-3 of the first report): the row shows.
- A resize after the wheel: the scroll of the wheel stays, clamped to the rows, as FILES-89
  states. The selection that the wheel left on the screen stays on it when the tree gets lower
  (probe at 14 rows).
- `tree_h` before the first fit is 0, and `wheeled` is `None`, so `selection_hidden` is false.
  The wheel needs a `TreeRow` under the pointer, so a fit has set `tree_h` before the first
  scroll. `fit` runs after each message, so `tree_h` and `scroll` are current at each key.
- The text view of the tree, the Notes view heads and a rescan, by reading: `next_view` and
  `pick_view` clear the mark; `move_in_tree` still skips the heads; a rescan that keeps the
  index keeps the scroll of the wheel, and a rescan that clamps the selection changes the index,
  so the fit follows. The deferred reveal after a scan (`scan.rs:205`) calls `Tree::reveal` and
  does not clear the mark. It follows `F2` or `m`, which clear it first, so no finding is claimed.

### New findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| T-8 | medium | `src/core/app/tree_keys.rs:166`, `:155`; `src/core/app/tree.rs:101`; `src/core/app/field_keys.rs:56` | The `[textbox]` keys of the name filter (`ctrl-w`, `ctrl-u`, `ctrl-x`, `ctrl-z`, `ctrl-y`, `ctrl-v`), a paste into the filter and a click on `[.*]` select the first match without showing it after a wheel scroll. | FILES-90 | fixed |
| T-9 | low | `docs/zendo/files/files-views.md:67` | FILES-90 holds two independently testable requirements under one ID, and writes a state as "When … and …". It does not say whether the list "(open, preview, add to the chat)" is complete. | FILES-90 | skipped |
| T-10 | low | `tests/tree_scroll.rs`; `src/core/app/tree_keys.rs:116`; `src/core/app/files_tree.rs:165`, `:187`, `:254` | No test fails when the early return of `key_filter`, the range check of `selection_hidden`, the clear in `select_row` or the clear in `fit_tree` is removed. | FILES-90 | fixed |
| T-11 | low | `src/core/app/files_tree.rs:220` | When a document opens while the name filter is on, the selection that the wheel scrolled away stays off the screen. FILES-90 says that an open document shows it. | FILES-90 | fixed |
| T-12 | low | `src/core/app/tree_keys.rs:59` | `-`, `+` and `h` act on a folder row that the wheel scrolled off the screen at the first press. | FILES-90 | skipped |

#### T-8: the text keys of the filter do not show the selection

`key_tree_find` gives the keys of `[textbox]` to `field_action`. When the text changes, it sends
`TreeMsg::FilterChanged`. `filter_changed` sets `sel = 0` and leaves `wheeled` as it is. When
`sel` was 0 at the wheel, the fit does not follow. A paste (`paste_into_field`) and a click on
`[.*]` (`TreeMsg::FilterRegex`, `toggle_filter_regex`) go the same way. This is the rest of T-3.

Probe `probe_filter_ctrl_w_shows_first_match`: `` ` ``, `no te`, one wheel notch (scroll 3), then
`ctrl-w`. The filter is `no `, `sel` is 0, the scroll stays 3, and row 0 is not on the screen.
The same probe passes when `filter_changed` clears the mark, by reading of the code.

Suggested fix: clear `wheeled` in `filter_changed` and `toggle_filter_regex`, and add the probe
as a test.

#### T-9: FILES-90 needs another review of its text

FILES-90 has two responses: the rows scroll to the selection, and a key that acts on the row only
shows it. They are tested apart, so each needs its own ID. "When the selection … is off the
screen …, and the user presses …" mixes a state and an event. The EARS form is "While …, when …,
the system shall …". The list "(open, preview, add to the chat)" can be read as examples, and
T-12 depends on that reading.

Suggested fix: ask the user to split FILES-90 into two requirements in the form "While the
selected row is off the screen after a scroll by the wheel, when …, the system shall …", with the
complete list of the keys that only show the row. The new text needs the approval of the user.

#### T-10: some parts of the fix have no test

Mutations at c1709a8a, each alone, with `tests/tree_scroll.rs` and
`the_tree_changes_through_the_files`:

- The early return of `key_filter` removed: no test fails. Probe `probe_filter_enter_hidden`
  (`enter` in the filter on a hidden match) fails.
- The range check of `selection_hidden` removed (hidden whenever `wheeled == Some(sel)`): no test
  fails. Then `enter` after a wheel turn that leaves the selection on the screen only shows it.
- The clear in `select_row` removed, or the clear in `fit_tree`: no test fails. The clear in
  `select_row` has no effect that a test can see, because a click selects a row that shows. The
  clear in `fit_tree` keeps an old mark from hiding a later selection of the same row.

Suggested fix: add a test for `enter` in the filter on a hidden match, and a test where `enter`
opens at once after a wheel turn that keeps the selection on the screen. Remove the clear in
`select_row`, or name a case for it.

#### T-11: an open document does not always show the selection

`follow_current` returns while the name filter is on, and `reveal_current` does nothing when the
open document has no row in the view. In both cases `wheeled` stays, and the hidden selection
stays hidden. Probe `probe_open_document_while_filter_on`: `` ` ``, `note`, the wheel scrolls row
0 away, `open_file("docs/f30/a/note-1.md")`. The document opens, `sel` stays 0, and row 0 is not
on the screen.

Suggested fix: decide with the user whether "opens a document" means "FILES-58 selects its row"
(change the text, T-9) or every open (clear `wheeled` in `follow_again`).

#### T-12: the fold keys act on a hidden row

`key_tree` returns early only for open, preview and add to the chat. `-` (fold), `+` (unfold)
and `h` (close the folder, or go to the parent) act on the selected row at the first press, also
when the wheel scrolled it away. Probe `probe_fold_on_hidden_row`: `home` on `docs`, the wheel
scrolls it away, `-`. `docs` closes, and the tree goes from 351 rows to 1. The user did not see
which folder the key closed. `delete`, `F2` and `m` ask first and show the row, so they are safe.

Suggested fix: ask the user whether fold, unfold and close the folder only show a hidden row
first, like open. If yes, add them to the `matches!` of `key_tree` and to FILES-90 (T-9).

### Checks run for the fix review

At c1709a8a in the copy: `cargo clippy --all-targets -- -D warnings` passes, and `cargo nextest
run` passes (1,750 tests, 3 skipped), with `traceability`, `doc_limits` and `code_size`. Against
the code of bd2d75c3, `enter_on_a_hidden_selection_shows_it_first`,
`a_filter_key_shows_the_selection`, `a_tree_shown_again_shows_the_open_document` and
`a_lower_tree_keeps_the_selection_of_the_keys` fail. `a_key_that_keeps_the_selection_shows_it_again`
passes there, because bd2d75c3 had `tree_follow`, and it fails when the clear in `key_tree` is
removed. `.githooks/commit-msg` accepts both messages. The version goes 0.139.277 to 0.139.278
(703f972b) and 0.139.279 (cb3b6241) to 0.139.280 (c1709a8a).

### Review of 5842ad84

A critic with a new context reviewed 5842ad84. In it, `filter_changed` and
`toggle_filter_regex` clear `wheeled`. `follow_current` clears it when the open document changed,
also while the filter is on. `files-views.md:76` names `tests/tree_scroll.rs`. The commit has
three new tests. The probes ran in a copy at 5842ad84. They are not in the repository.

| ID | Verdict | Evidence |
| --- | ------- | -------- |
| T-3, T-8 | fixed | The probe with `ctrl-w` now passes. `the_filter_shows_a_hidden_match_first` fails when the clear in `filter_changed` is removed. No test fails when the clear in `toggle_filter_regex` is removed. Only a click on `[.*]` needs that clear, because `alt-r` goes through `key_filter`. The clear is correct by reading. |
| T-5 | fixed | The tests paragraph names `tests/tree_scroll.rs` (FILES-88, FILES-89, FILES-90). |
| T-10 | fixed | `the_filter_shows_a_hidden_match_first` fails without the early return of `key_filter`. `enter_on_a_selection_still_on_the_screen_opens_it` fails without the range check of `selection_hidden`. The clears in `select_row` and `fit_tree` still have no test. The first has no effect that a test can see, and the second guards an old mark: accepted. |
| T-11 | fixed, with a regression | `an_open_document_shows_the_selection_while_filtering` fails without the clear in `follow_current`. The clear causes T-13. |
| T-9 | skipped is acceptable, as a decision of the user | The default "as it is" (W3) keeps two testable responses under one ID, against the rule of AGENTS.md on independently testable requirements. Only the user can choose to keep it. Record the outcome `skipped` only with the answer of the user, or with the reason "open question W3 for the user". |
| T-12 | skipped is acceptable | The default "act at once" matches the code and the list of FILES-90. Reason: "open question W3 for the user; default: fold, unfold and close the folder act at once". |

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| T-13 | medium | `src/core/app/files_tree.rs:221` | After a document opens while the name filter is on, the wheel no longer scrolls the matches: each fit undoes the scroll, until the filter closes. | FILES-88, FILES-89 | fixed |

#### T-13: the wheel stops in the filter after a document opens

`fit_screen` (`fit.rs:129`) calls `follow_current` at each fit while the tree shows. While the
filter is on, `follow_current` returns before `self.followed = self.current`, so
`followed != current` stays true until the filter closes. The new clear then runs at every fit,
also at the fit after a wheel message. `fit_tree` follows the selection, and the scroll of the
wheel is gone. The same happens when `follow_again` sets `followed = None` (a pane opens, the
session changes) while the filter is on.

Probe `probe_wheel_after_open_while_filtering`: `` ` ``, `note` (200 matches),
`open_file("docs/f49/b/note-1.md")`, `home`, then 10 wheel turns down. The scroll stays 0, and
the selection stays on the screen. A control probe without the open document passes. There the
wheel scrolls the selection away.

Suggested fix: end the mark once per opened document, not at each fit. For example, clear
`wheeled` in `follow_again`, which runs when a file opens, or keep the document that last cleared
the mark and clear only when the open document differs from it. Add the probe as a test.

Checks at 5842ad84: `cargo clippy --all-targets -- -D warnings` passes, and `cargo nextest run`
passes (1,753 tests, 3 skipped). `.githooks/commit-msg` accepts the message. The version goes
0.139.280 to 0.139.281.

### Review of e6ae85c4

A critic with a new context reviewed e6ae85c4. `follow_current` now clears `wheeled` once for
each new open document. A new field `shown_for` keeps the document that last cleared the mark.
The check ran in a copy at e6ae85c4.

| ID | Verdict | Evidence |
| --- | ------- | -------- |
| T-13 | fixed | `the_wheel_scrolls_after_an_open_while_filtering` is the probe of T-13. It fails with the old condition (`followed != current`) and passes now. `an_open_document_shows_the_selection_while_filtering` (T-11) still passes, so a new open document still shows the selection once. |

Checked by reading, no defect claimed:

- The tree hidden while a document opens: `follow_current` does not run then, and `toggle_tree`
  shows the row through `reveal_current`.
- A document closes (`current` becomes `None`): the mark ends once, and the wheel works after
  that.
- The same document opened again while the filter is on: `shown_for` equals `current`, so the
  mark stays. FILES-58 does not reveal the row while the filter is on either. No probe was run,
  so no finding is claimed.

Checks at e6ae85c4: `cargo clippy --all-targets -- -D warnings` passes, and `cargo nextest run`
passes (1,758 tests, 3 skipped). `.githooks/commit-msg` accepts the message. The version goes
0.139.282 to 0.139.283.

### Accepted outcomes

Every finding now has an outcome that this critic accepts:

- `fixed`: T-1, T-2, T-3, T-4, T-5, T-7, T-8, T-10, T-11 and T-13. T-6 is also `fixed`: its
  points about the new text of FILES-90 moved to T-9.
- `skipped`: T-9, with the reason "open question W3 for the user". T-12, with the reason "open
  question W3 for the user; default: fold, unfold and close the folder act at once".


T-9 and T-12 skipped: open question W3 for the user (the default for T-12: fold, unfold and close the folder act at once). Accepted by the critic.
