---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture, plan item W4.5: fc32bbb1"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W4.5, the rows of the transcript are counted in parts

The review covers fc32bbb1 (plan item W4.5): each item starts with a guess of its rows, each
`with_rows` call counts 16 KB of items, `Shown::settle` reconciles the sums of a window, and a
`RowPlace` keeps a row through a correction. The release numbers of the commit hold, the steady
cost of a cycle does not grow with the transcript, and the screens are the screens of the parent
cell by cell once all counts arrived. While counts are guesses, row numbers that the model took
in one step are used after a count moved the sums: the cursor after `tab` and after a click, and
the cursor and the selection after `o` and `bottom`, land on other text (W45-1, W45-3). The draw
changes the sums that the model reads (W45-2). A draw after events that skipped the fit can show a
screen that is mostly blank (W45-4).

## Scope

Reviewed: the diff of fc32bbb1 in `src/core/app/shown.rs`, `shown_laid.rs`, `shown_part.rs`,
`shown_held.rs`, `chat_view.rs`, `frozen.rs`, `transcript.rs`, `transcript_keys.rs`, `fit.rs`,
`selection.rs`, `src/core/ui/thread_rows.rs`, `thread.rs`, `chat_plan.rs`,
`src/core/shared/items.rs`, and the new and changed tests, against BUDGET-1, VIEW-1, VIEW-4,
VIEW-6, PANES-46, PANES-51 to PANES-58, INTER-2, CLAUDE-29 and `AGENTS.md`. The concerns C9 to
C14 of the plan were checked.

Not reviewed: the text of a requirement for counts that arrive in parts (C14, a decision of the
user); a real terminal; a real agent.

The probes ran in clones at fc32bbb1 and at its parent, and they are not in the repository:
`/data0/tmp/critic-s0-w45/probe/src/core/ui/thread_critic_tests.rs` and `thread_dump_tests.rs`
(the same files in `parent`, less the tests of the count budget). Each failing probe below passes
at the parent.

Probes that found no defect:

- The final screens against the parent (`w45_dump_screens`, release and debug): a mixed thread of
  901 items (questions with chips and with context, runs with open and failed steps, info, error
  and blocked lines, markdown with nested lists, tables, fences, wide characters), at the terminal
  widths 100, 160, 220 and 300, 26 screens each: the end, page ups in the input and in the
  transcript, the top, page downs, a selection with its copied text, frozen rows with new output,
  `bottom`, a replay. All 104 screens and 4 texts are equal, text and style of each cell. The
  debug run met no count that differs from its render.
- `w45_a_stream_while_counting`: 40 streamed chunks with draws only: a view at the end shows the
  end of the whole render each time; a scrolled view keeps its rows.
- `w45_the_wheel_moves_three_rows_while_counting`: 200 wheel steps up, with the budget 0 and
  16 KB: each step shows the rows exactly three above, and the screen is a part of the whole
  render.
- `w45_screens_of_the_mixed_thread`: the screen after a resize and after replay batches with no
  fit, at three widths, is the end of the whole render.
- `w45_page_up_in_the_transcript_of_questions_with_context`: with the keys in the transcript, each
  screen is a part of the whole render.
- The count of the new rows (`↓ n new rows`) is the count of the whole render after a `tab` while
  counts were guesses (5 of 5).
- C10, an idle chat: the chat pane has no scroll bar and shows no row number; the counts change
  nothing on a screen that a fit settled. What stays wrong while the chat is idle is the screen of
  W45-4 and the offset of W45-1, which last as long as guesses do.
- C11: the user sees the new behavior when an item goes in front of a scrolled view (a resumed
  line): the text stays, where the parent moved it down by the rows of the item. W45-5 is its
  defect.

Measured in release (`w45_probe_sizes`, `w45_probe_memory`, `thread_probe`; the machine was loaded
by other builds, the lower of two runs is given):

| Step | 5,002 items | 50,002 items |
| ---- | ----------- | ------------ |
| First draw | 5.6 to 9.0 ms (parent 456 ms) | 31 to 44 ms |
| A new width, fit and draw | 5.0 to 6.6 ms (parent 432 ms) | 51 to 55 ms |
| A width back | 2.6 ms (parent 12.2 ms) | - |
| A key while counting, median | 2.9 ms, 178 cycles | 2.7 ms, 1,785 cycles |
| A key after the counts, median | 0.40 ms (parent 0.48 ms) | 0.46 ms |
| A draw alone after the counts | 0.34 ms | 0.38 ms |
| A streamed chunk with its draw | 0.60 ms | 0.62 ms |
| `tab` (the copy of the sums) | 0.54 ms | 1.27 ms |
| Replay of 5,000 in batches of 256 | 109 ms (parent 583 ms), worst batch 6.0 ms | - |

The claimed numbers hold. No step of a cycle grows with the transcript after the counts; the first
draw, a new width and `tab` grow (W45-6). The rows held stay at the limit through a page up to the
top of 5,002 items (16,706 rows at most). A copy of a selection of all 215,000 rows holds all of
them until the next trim, which then drops 187,000 rows in one cycle: `trim` drops at once what is
over its bound.

## Findings

| ID | Severity | Location | Finding | Requirement | Outcome |
| --- | --- | --- | --- | --- | --- |
| W45-1 | high | `src/core/app/fit.rs:289`, `src/core/app/frozen.rs:75` | The fit counts items before it freezes the rows, so a row number that the message set is of the sums before the count: `tab` puts the cursor 58 to 108 rows above the last row with text and the view jumps there, and 11 of 12 clicks put the cursor on another row than the one under the pointer. | CLAUDE-29, PANES-46 | fixed (8e8732a6) |
| W45-2 | medium | `src/core/ui/chat_plan.rs:104`, `src/core/ui/thread_rows.rs:208` | The draw changes the sums of the rows that the model holds and reads: the rows of the transcript of the model went from 21,286 to 21,343 across one draw. | VIEW-1 | fixed (8e8732a6) |
| W45-3 | medium | `src/core/app/frozen.rs:75`, `src/core/app/frozen.rs:84` | `o` and `bottom` freeze the rows again from the live sums and keep the row numbers of the old frozen rows: the cursor leaves the step, and the selection starts on another row. | PANES-56, PANES-54 | fixed (f5ed35e0) |
| W45-4 | medium | `src/core/ui/thread.rs:81`, `src/core/ui/chat_plan.rs:104` | A draw after events that skipped the fit shows 26 blank rows of 37 above the last messages, in a thread of replayed questions that carry their context; the screen stays so until the next message. | VIEW-4 | fixed (f5ed35e0) |
| W45-5 | low | `src/core/ui/thread_rows.rs:84`, `src/core/app/shown_laid.rs:16` | A new theme moves a scrolled view by the items that went in front of the thread: 3 resumed lines move it 3 items up. | PANES-58 | fixed (f5ed35e0) |
| W45-6 | low | `src/core/ui/thread_rows.rs:136` | The first draw and a new width make a part for each item: 31 to 55 ms on 50,002 items (C12). | BUDGET-1 | skipped (within the budget at 5,000 items; no simple change; plan C12) |
| W45-7 | low | `src/core/ui/thread_count_tests.rs`, `src/core/app/shown_tests.rs` | 10 of 28 mutations of the change pass all tests, among them the skip of the count after 64 new items, the three rounds of the settle of a fit, and the press kept through a correction. | BUDGET-1, VIEW-4 | fixed (f5ed35e0) |
| W45-8 | low | `src/core/app/frozen.rs:84`, `src/core/ui/chat_plan.rs:97` | While the transcript has the keys and the focus is on another pane, its rows are the live rows and the counts move them under the row numbers of the cursor and the selection: when the focus comes back, both are on other text (found in the fix review, at f5ed35e0). | PANES-51 | fixed (8c582e07, e131cf65) |

### W45-1: the fit counts before it freezes the rows

A key or a click sets the cursor of the transcript as a row number of the rows of the last fit
(`Transcript::focus` on the last row with text, `ChatView::click` on the row under the pointer).
The fit after the message then calls `transcript_live`, whose `with_rows` counts 16 KB of items and
moves the sums, and `Freeze::view` freezes the rows after that count: the row number is of the
sums before it.

- Probe `w45_tab_puts_the_cursor_on_the_last_row_with_text_while_counting` (600 items): after 0,
  1, 3 and 10 cycles the cursor is on row 21,285 of 21,343, 21,464 of 21,569, 21,881 of 21,989 and
  23,351 of 23,459, on a row of a list or a table; after 400 cycles (no guess) and at the parent
  it is on the last row with text. The view follows the cursor, so the screen jumps up. A
  selection from there and its copy miss the end of the thread (`w45_copy_all`: 55 rows fewer
  than at the parent).
- Probe `w45_click_lands_on_the_row_drawn_while_counting`: a view at the end of the thread after a
  new width, then 12 cycles of a tick, a draw and a click: 11 clicks put the cursor on another row
  than the row drawn under the pointer; the 6 control clicks with all counts hit. A drag starts
  from the same press.

Suggested fix: keep the cursor, the anchor and the press as places across the count of the fit:
`fit_panes` takes `place_of` of each before `transcript_live`, and puts them back with `row_of` on
the rows that a new freeze shows. The review tried this in its clone: both probes pass with it
(the change is not kept). Add the probes as tests.

### W45-2: the draw changes state that the model reads

`transcript_plan` runs in the draw. Its `transcript_live` counts a budget of items
(`Kept::count_some`), and its loop calls `Shown::settle`; both write the `Rc<RefCell<Laid>>` that
the `Transcript` of the model holds. `scroll`, `total`, `top`, the cursor, the anchor and the
press of the model are numbers of rows of these sums, so the draw changes what they mean. Probe
`w45_view1_a_draw_changes_the_rows_of_the_model`: `transcript().rows().len()` is 21,286 before a
draw and 21,343 after it, and 15 guesses fewer. The comments at `src/core/ui/chat.rs:41` ("the
draw ... changes nothing (LAYOUT-3, VIEW-1)") and at `Freeze::peek` no longer hold. The review
found no wrong screen and no wrong click that comes from the count in the draw alone: `fit` and
`start_rows` correct the scroll for it, and in `w45_the_row_under_a_click_is_the_row_drawn` the row
that the model gives a click is the row drawn, while each draw moves the length by 159 rows above a
scrolled view. By reading, `ChatView::under` uses `rows.len()` with the `scroll` of the last fit
and has no correction for rows that a draw counts below a scrolled view; the probes did not reach
that state.

Suggested fix: count and settle only in `update`: run the fit of the chat pane also after an
event of the agent (it costs the window), and let the draw only read. If the draw keeps the
count, the user decides whether VIEW-1 allows it, and `under` takes its first row from
`start_rows`, as the draw does.

### W45-3: `o` and `bottom` keep row numbers across two sets of sums

Frozen rows have sums of their own, which only the windows that the cursor visited correct; the
live sums get the counts of the budget. `Freeze::view` with a `Refreeze` takes `live.frozen()` and
keeps the row numbers of the cursor and the anchor. Probes, after a `tab` while 599 counts were
guesses: `w45_the_cursor_stays_on_the_step_after_o`: the cursor is on the line of a run
(`read · search · shell · 3 s`), and after `o` on a row of another message, with no open step on
the screen (the control, a `tab` after all counts, keeps it).
`w45_new_rows_and_bottom_after_a_tab_while_counting`: after `bottom` the row of the start of the
selection is another row.

Suggested fix: `Freeze::view` takes the places of the cursor, the anchor and the press in the old
frozen rows and puts them back with `row_of` in the new ones (the places hold across both, they
count items); `Refreeze::End` then moves only the cursor.

### W45-4: a screen of blank rows after events that skipped the fit

`guess_rows` guesses a message of the user from the bytes of its whole text; a replayed message
has its context before `Question: ` and shows only the question (`question_of`). With 12 KB of
context the guess is about 400 rows for an item of 1 row. The draw settles two rounds of a window
of three screens, each round a few items, and `Shown::window` then pads the items that it did not
reach. Probe `w45_first_screen_of_replayed_questions_with_context` (120 replayed messages, a
draw): 26 blank rows, then the last 5 messages; the whole render has 18 messages there. The next
key shows the right screen; with no message the screen stays (C10). After a new width with its fit
(`w45_screens_of_questions_with_context`) the screen has two blank rows more than the whole
render, for one cycle. By the size of the context (`w45_blank_rows_by_context_size`): 252 bytes give no
blank row, 504 bytes 6, 1 KB 18, and 2 KB or more 26. The mixed thread of the probe of the commit
shows no wrong screen.

Suggested fix: guess a message of the user from `question_of(s)`; and end the loop of the settle
by the state, not by a number of rounds: settle until the window does not move, with a bound of
items rendered, so that a read of the window meets no guess.

### W45-5: a new theme with items in front

A new theme (or another list) replaces the `Kept` and its `Laid`; the new `Laid` counts no fronts,
and a `RowPlace` of the old one names an item by its number less the fronts. `ChatView::top` keeps
its place across the change. Probe `w45_a_scrolled_view_keeps_its_rows_through_a_new_theme`: with
3 resumed lines in front, the view shows `Part 291` at its top before the theme and `Part 294`
after it; with no item in front it stays. By reading, `Shown::new_below` has the same error for
frozen rows.

Suggested fix: give the new `Laid` the fronts of the items (`Kept { fronts, .. }` has them), so
that a place means the same item in each `Laid` of a list.

### W45-6: one part per item at the first draw and a new width (C12)

`render_from` makes a `Part` with two boxed closures and an `Rc<Held>` for each item: 5.6 to 9 ms
on 5,002 items and 31 to 55 ms on 50,002. `Shown::frozen` copies the list at each `tab`, `o` and
`bottom`: 0.5 ms and 1.3 ms.

Suggested fix: make the parts in the same parts as the counts: the items of the budget from the
end, and one sum for the items before them from their bytes, split when the count reaches them.

### W45-7: reads with no test that fails without them

The review ran 28 mutations, each against 1,274 tests. 18 fail a test of the transcript. These 10
pass all of them (two of them failed only `many_open_lists_with_quotes_read_and_write_fast`, a
timing test of the config, on a loaded machine):

| Mutation | Location |
| -------- | -------- |
| A draw counts its budget also after more than 64 new items | `src/core/ui/thread_rows.rs:208` |
| A draw counts no item after any new item (a stream then counts nothing) | `src/core/ui/thread_rows.rs:208` |
| `SETTLES` is 1 | `src/core/app/chat_view.rs:9` |
| `Transcript::settle` does not keep the press | `src/core/app/transcript.rs:145` |
| A step over a counted item costs nothing of the budget (the walk of a draw has no bound) | `src/core/ui/thread_rows.rs:105` |
| `Laid::row_of` does not limit the offset to the count of the item | `src/core/app/shown_laid.rs:155` |
| The draw settles frozen rows too (`hold` not read) | `src/core/ui/chat_plan.rs:105` |
| An item that a read used since the choice loses its rows in `drop_rows` | `src/core/app/shown_held.rs:123` |
| `render_fronts` does not move `sure` | `src/core/ui/thread_rows.rs:127` |
| `render_from` does not lower `sure` to its first item | `src/core/ui/thread_rows.rs:140` |

Suggested fix: a test for each: a draw after a batch of more than 64 new items counts no item of
the budget, and a draw of a stream counts; a window whose guesses need three rounds; a press kept
through a correction; the walk over counted items is bounded per draw; a place whose offset is
past the count of its item; a draw that leaves frozen rows as they are; an item of the doomed
rows that a read used again; `sure` after an item in front and after a change in the middle.

### W45-8: the cursor and the selection while the focus is on another pane

`transcript_holds` is true only while the chat has the focus. With the keys in the transcript and
the focus on another pane, `Freeze::view` drops the frozen rows and shows the live ones, with the
row numbers that the cursor and the selection had in the frozen sums; each fit then counts items
and moves the rows again. Probe `w45f_the_cursor_keeps_its_text_while_the_focus_is_away` (a `tab`
while 599 counts are guesses, 8 page ups, a selection, the focus on the note for 60 cycles and
back): the cursor goes from `change renders only its block.` to `let value_4 = compute(491, 4`,
and the selected text changes with it. The probe passes at the parent of fc32bbb1; by reading,
fc32bbb1 has the defect too, so the fixes did not bring it. The probe sets the focus directly. By
reading, the model reaches the state where a function sets `app.focus` with no `Focus(false)` for
the view, and comes back from it with the cursor kept when the search closes with `back`
(`find.rs:172`); the test `a_stream_shows_while_the_transcript_has_the_keys` of f5ed35e0 drives
the same state.

Suggested fix: carry the places also when the rows change from frozen to live and back, and
across the count of a fit while the transcript has the keys with no freeze (`Transcript::places`
before `transcript_live`, `put` after `view_rows`); or keep the rows frozen while the transcript
has the keys, whatever pane has the focus, as PANES-51 says.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W45-1 | 8e8732a6, f5ed35e0 | a critic with a new context that did not write the fix | accepted | `before_fit` freezes the rows of the last frame before the fit counts. The probes of `tab` (0, 1, 3, 10, 400 cycles) and of the click (12 of 12, and 20 of 20 after streamed chunks with draws, at the end and scrolled) pass. Without the freeze a test fails. |
| W45-2 | 8e8732a6 | the same critic | accepted | A draw while the model holds the rows counts and settles nothing: the length stays 21,286 across a draw, and the guesses stay 599. A draw after an event of the agent still counts and settles, and the model then holds no rows. Counting takes twice the cycles (356 for 5,002 items). |
| W45-3 | f5ed35e0 | the same critic | accepted | `Freeze::view` carries the cursor, the anchor and the press as places (`show_same`). The probes of `o` and of `bottom` pass; with `show_same` as `show_rows` two tests fail. |
| W45-4 | f5ed35e0 | the same critic | accepted | The guess of a question is of `question_of`, and fit and draw settle until the window stays. No blank row with 252 bytes to 12 KB of context, after a first draw, a key, a new width and a `tab`. Cost: see "Checks run". |
| W45-5 | f5ed35e0 | the same critic | accepted | `Laid::after_fronts`: the view stays through a new theme with 3 items in front. |
| W45-6 | none | the same critic | accepted as skipped | Not fixed: 35 to 39 ms for the first draw and 56 ms for a new width on 50,002 items, 6.4 and 4.3 to 6.6 ms on 5,002. The reason given is not exact (the sums could hold a maker for the parts of a run of items), but no simple change exists: the slots, `sure`, the places and the sums each count one part per item. The outcome `skipped` is acceptable with a row in "Follow-up" (plan, C12). |
| W45-7 | f5ed35e0 | the same critic | accepted | The 10 mutations that passed now fail a test each (`settle` keeps the press, the 64-item skip, the rounds, the bounded walk, the offset, frozen rows in a draw, a doomed item, `sure`); the line of `render_from` that lowered `sure` is removed, and the invariant holds without it. 27 of 27 mutations fail a test, 13 of them of the fixes. |
| W45-8 | 8c582e07 | a critic with a new context that did not write the fix | rejected | The code is accepted: `ChatView` keeps the places while the transcript has the keys and its rows are not frozen, and with `keep_places` turned off the test `the_cursor_keeps_its_text_while_the_focus_is_away` fails. Rejected for the test only: it sets `app.focus`, and a key path to the state exists. With the keys in the transcript, the key of the file tree (`toggle_tree`, `tree.rs:13`) puts the focus on the tree and leaves the transcript on; `terminal` or `prev_session` then bring the focus back to the chat with the transcript still on, and `toggle_tree` a second time puts it on the note. To change: the test presses `toggle_tree` in place of `app.focus = Focus::Note`, and comes back by a key. The probe `the_cursor_keeps_its_text_after_the_key_of_the_tree` (`/data0/tmp/critic-s0-r2b/probe_r2b3.rs`: a burst of 1,200 items, `tab`, 8 page ups, a selection, the key of the tree, 60 ticks with a stream and draws) passes at `8c582e07` and fails with `keep_places` off. |
| W45-8 | e131cf65 | a critic with a new context that did not write the fix | accepted | The test `the_cursor_keeps_its_text_after_the_key_of_the_tree` reaches the state by keys: `tab`, the moves and the selection in the transcript, and the key of the file tree, after which the transcript is on and the tree has the focus. With `keep_places` off in `ChatView::view_rows` the test fails; with the code as it is, it passes. |

## Checks run

At fc32bbb1, in `/data0/tmp/critic-s0-w45/zendo`:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,872 passed, 6 skipped.
- `cargo test --doc`: 0 tests, ok.
- `cargo test --release --lib thread_probe -- --ignored --nocapture`, also at the parent: the
  numbers of the table above.
- The probes of the review, at fc32bbb1 and at the parent; the mutations of W45-7 with
  `cargo nextest run --lib` and the tests `chat_history`, `chip_view`, `core_update`, `chat_flows`,
  `interactivity`, `pane_click`, `pane_drag`, `table_selection`, `responsiveness`,
  `transcript_selection`, `page_moves`, `ui_flows` (1,274 tests).

At f5ed35e0 (the fix review), in the same clones:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run`: 1,921 passed, 6
  skipped. `cargo test --doc`: ok.
- The 14 probes of the first review pass; of the two new ones, the click after streamed chunks
  passes and the probe of W45-8 fails. The 104 screens and 4 texts of `w45_dump_screens` are equal to
  the parent of fc32bbb1.
- 27 mutations, 14 of the first run and 13 of the fixes, against 1,313 tests: each fails a test.
- The worst case of the settle (`w45f_probe_worst_settle`, release, load 40 to 100): threads of
  5,000 and 50,000 items whose guesses are far over their rows (messages of the agent with no
  row, links with a URL of 6 KB, questions with 8 KB of context). The longest settle of a draw is
  69 rounds in 0.17 ms, and 36 rounds in 0.80 ms with the render of its items; a fit with the keys
  in the transcript settles 8 rounds in 0.27 ms. No fit and no draw used the 114 rounds that
  `settles(37)` allows. The steps over 8 ms in that probe are the parts of W45-6 and the render
  of messages of 2,000 rows, not the settle.
- On the mixed thread (`w45_probe_sizes`): a key while counting 1.6 to 1.8 ms at the median, the
  slowest of 356 and 3,571 cycles 3.1 and 3.8 ms; the cycle of 11.6 ms that the implementer saw
  did not come again. A key after the counts 0.40 to 0.45 ms on 5,002 items, 0.56 to 0.64 ms on
  50,002. `thread_probe`: first draw 6.4 ms, a new width 4.3 ms, a width back 1.5 ms, the replay
  108 ms.
- Not a finding: `panel_tail` copies the list of the sums on each draw of the view that waits for
  the end of a turn while the model holds the rows (`thread.rs:45`); an event of the agent lets
  the rows go, so the copy is rare.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| W45-6 | No simple change makes the parts late; within the budget on 5,002 items | Plan `tea-architecture-plan.md`, concern C12 |
