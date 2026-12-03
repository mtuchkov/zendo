---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture, plan items W4.2 and W4.3: cfe1598a"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W4.2 and W4.3, the chat pane draws the window of the transcript

The review covers cfe1598a (plan items W4.2 and W4.3). Each item of the shown transcript now keeps
its rows, or only their count until a draw or the cursor needs them (`Part`, `Shown`). The chat
pane and `fit` copy only the rows of the screen. The cursor, the selection, `table`, `soft_stop`,
the copy, `to_last_text`, `step_at` and `Freeze` read the shared rows. The screens of the chat pane
are the same as at the parent in every flow that the review drove. The release numbers of the
commit message hold. One input makes the count of a message differ from its render: a message
that starts with front matter (W42-1). A debug build then panics, and a release build pads the
message with a blank row or cuts its last row. Three costs remain on the loop of the UI. A new
width counts and styles every item, about 390 ms on 5,000 items (W42-2). A streamed chunk into a
long message renders it twice (W42-3). Each event copies the list of all items (W42-4). Two parts
of the change have no test that fails without them (W42-5, W42-6).

## Scope

Reviewed: the diff of cfe1598a in `src/core/app/shown.rs`, `frozen.rs`, `transcript.rs`,
`chat_view.rs`, `fit.rs`, `steps.rs`, `src/core/ui/thread.rs`, `thread_rows.rs`, `chat.rs`,
`chat_plan.rs`, `src/text/markdown/split.rs`. Also reviewed: the new and changed tests
(`shown_tests.rs`, `frozen_tests.rs`, `thread_tests.rs`, `thread_probe_tests.rs`,
`split_tests.rs`, `tests/chat_flows.rs`, `tests/interactivity.rs`, `tests/terminal.rs`,
`tests/transcript_selection.rs`). The review checked them against VIEW-4, VIEW-6, BUDGET-1,
PANES-34, PANES-42, PANES-51 to PANES-58, INTER-2 and CLAUDE-29, and against `AGENTS.md`.

Not reviewed: W4.4 and W4.5 (the model, the replay), which the plan keeps for later. The first
draw that counts every message is recorded in the progress note as left for W4.5. It is not a
finding here; its numbers are in W42-2.

The probes ran in two clones, at cfe1598a and at its parent, and they are not in the repository.

Probes that found no defect:

- The screens at both commits (`tests/critic_w42_screens.rs`, the same file in both clones). The
  chat pane was driven through 10 questions with chips, 10 messages with shell blocks and tables,
  and a run of three tools. Then came three streamed chunks and a streamed shell block. In the
  transcript: 28 `k`, 3 page ups, `v` and 25 `J` across the items, and `y`. New text and a new
  tool came while the rows were frozen, then `esc`, `y` and `G`. The width went to 90, 150 and 120
  columns. Then a table selection with `y`, `o` twice on a step, and `a` on a selection across
  items. With the view scrolled to the top, three chunks and three running tools came, then a
  question, the end of the turn, and a 60 by 30 screen. For each step the probe compared the text
  and the style of each cell, the place of the cursor, the chips of the transcript, the clipboard
  and the chat input. Both commits gave the same output, except a timer of a running tool that
  showed `1 s` at the parent and `0 s` at the commit.
- `Shown::window`, `text`, `last_text`, the steps and the blocks of a window, against the flat
  rows. A property test ran with items of 0 to 4 rows, 0 to 2 rows after the items, and every
  window; it found no difference.
- `count_rows` against the render of the chat. Fences of `yaml`, `toml`, `json`, `sh` and `md`
  with long lines gave the same count at every width from 20 to 160. All `.md` files of the
  repository at widths 18 to 160 gave 4 differences in 139,568 checks, all from front matter
  (W42-1).
- The release probe `thread_probe_of_a_long_transcript` gives a chunk with its draw 0.69 ms, a key
  0.43 ms, a page up 0.38 ms, the first draw 535 ms and the replay 488 ms. These match the commit
  message.
- Mutations that the tests catch: no `after` rows in `last_text` (5 tests fail). `table` around
  the cursor in place of the anchor fails `a_selection_in_a_table_of_an_item_keeps_to_the_column`.
  No empty row after an item in `window` fails 9 tests. A count of agent messages at `w + 1`
  fails 35 tests. `soft_stop` with `before` not moved into the item fails
  `the_keys_of_the_transcript_stop_at_the_edge_of_a_cell`.
- Mutations that pass all tests but change nothing on the screen: the window that keeps every
  chip of its items (`transcript_chip_rects` filters them again), and `Local::inside` without its
  clamp (each reader uses `get`).

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| W42-1 | medium   | `src/text/markdown/split.rs:189`, `src/core/app/shown.rs:55` | `count_rows` wraps front matter without the YAML highlight, while the render wraps it by its pieces. A message that starts with front matter gets a count other than its rows: debug builds panic in `Part::rows`, and release builds pad or cut the message. | - | fixed (58203574) |
| W42-2 | medium   | `src/core/ui/thread_rows.rs:143`, `src/core/ui/thread.rs:61` | A new width of the chat pane counts every agent message and styles every other item again. That costs about 390 ms on 5,000 items, and a width that comes back costs it again. | BUDGET-1 | fixed (58203574) |
| W42-3 | low      | `src/core/ui/thread.rs:69` | Each streamed chunk counts the rows of the whole message, and the draw then renders it. On a message of 107 KB, a chunk with its draw takes 20 to 21 ms, against 16 ms at the parent. | BUDGET-1 | fixed (58203574) |
| W42-4 | low      | `src/core/ui/thread_rows.rs:83`, `src/core/app/frozen.rs:69` | The transcript always holds the `Shown` of the last fit, so `Rc::make_mut` copies the list of all items, and the sums, on every event of the agent. The comment says this happens only while a view is frozen. | BUDGET-1 | fixed (58203574) |
| W42-5 | low      | `src/core/app/transcript.rs:231` | No test fails when the guard `to != target` in `soft_stop` is removed. Without it, the selection keys stop the cursor at the first row of the next item. | CLAUDE-29, PANES-42 | fixed (58203574) |
| W42-6 | low      | `src/core/app/fit.rs:289`, `src/core/app/shown.rs:167` | No test fails when `fit` does not prepare the window, or when `prepare` drops its margin. The renders then move from `update` into the draw. | VIEW-4, BUDGET-1 | fixed (58203574) |
| W42-7 | low      | `src/core/app/shown_held.rs:57`, `src/core/app/shown_held.rs:74`, `src/core/ui/thread_rows.rs:157` | An item with more rows than the spare limit renders again on each fit and each draw. `trim` runs in `with_rows` before the draw reads its window, and it keeps only the rows that the same call made. So the rows of the window go first, and the draw renders them again. | BUDGET-1, VIEW-6 | fixed (2d7eff36) |
| W42-8 | low      | `src/core/app/shown_held.rs:36`, `src/core/ui/thread_tests.rs:192` | No test fails when `next_draw` is removed, so the clock of the draws never moves, every row counts as used, and the limit never drops a row. No test fails either when `trim` also drops the rows that the current call made. `a_width_that_comes_back_renders_only_its_window` asserts `held <= used + 300`, and `used` takes every row with the current draw number. | BUDGET-1 | fixed (2d7eff36) |
| W42-9 | low      | `src/core/app/chat_view.rs:178` | No test fails when `release_rows` lets the rows go in every state. The draw after an event of the agent then has no rows while the transcript has the keys: the cursor moves to another column and the hints of a shell block go. | PANES-51, TERM-1, BUDGET-1 | fixed (2d7eff36) |
| W42-10 | low      | `src/core/app/shown_held.rs:80` | No test fails when `Memory::trim` does not sort the rows by their last read. The loop then drops rows in the order of its list, so rows of the last reads go before older rows and render again. Since 2d7eff36 only this order keeps the rows of the last reads: the check `used != now` in the loop went. | BUDGET-1, VIEW-6 | fixed (617f14c8) |

### W42-1: the count of a message with front matter is not its count of rows

`count_rows` calls `render_logicals` with no code pieces. `render` takes the pieces of
`code_pieces`, and those include the YAML highlight of front matter (`code.rs:18`). A long line of
front matter wraps by its highlighted pieces: `note` and `:` are two pieces, and the wrap can fall
between them. Without the pieces, the line wraps by words. The two wraps can give different numbers
of rows.

Failure scenario, probe `critic_w42_front_matter_rows_are_the_rows_of_the_render` in
`thread_tests.rs`. The probe adds an agent message at width 84:

```text
---
¯\_(ツ)_/¯ 2026-11-18 - longerwordthatwraps ¯\_(ツ)_/¯ 2026-11-18 quoted `code` note: longerwordthatwraps a.b.c ¯\_(ツ)_/¯ 'single' longerwordthatwraps status: (a)
---
Text after.
```

The count is 6 and the render has 5 rows. In debug, `panel_lines(..).texts()` panics at
`shown.rs:55` ("the count of the rows of an item": 5 against 6). In release, the message gets a
blank row more than at the parent. Random front matter found differences in 291 of 20,000 cases
at widths 18 to 160, and in 180 of 20,000 at widths 80 to 160. `docs/zendo/interactivity.md`
counts 911 rows at width 10, but the render has 912, so the last row of the message is cut. Three
front matters of the repository differ at widths 18, 19 and 44.
`the_count_of_the_rows_is_the_count_of_the_render` cannot see this case. Its lines have no front
matter line longer than the pane.

Suggested fix: make the count wrap front matter as the render does. Give `count_rows` the pieces
of the front matter (they are cheap next to code), or make the YAML pieces wrap by words. A message
whose count still differs should fall back to its render, with no pad and no cut. Add long front
matter lines to `chat_line`, and add the probe above as a test.

### W42-2: a new width counts and styles every item

`Kept` is kept per width, and the spare limit (16,384 rows) is far below the rows of a long thread.
A new width starts a new `Kept`. `render_from(0)` then makes every item: `count_rows` for each
agent message, and a full render for each question, run of tools and question of the agent. A
width that comes back is not in the cache any more.

Failure scenario, probe `critic_probe_event_copies_the_list` in `thread_probe_tests.rs`, release,
5,000 items. Each `Msg::Resize` that changes the width of the chat pane (to 220, to 90, then back
to 220) costs 380 to 394 ms with its draw: 5,000 items made and 2,502 styled. The progress note
records the first draw as left for W4.5. A resize of the terminal, or any change of the layout that
moves the width of the pane, pays the same cost each time.

Suggested fix: count and style only the window and its margin, also for the items that are not
agent messages. Give the other items an estimate, or a lazy count as for agent messages. Or keep
the `Kept` of the last two widths of the active thread outside the spare limit. Record the width
change next to the first draw in W4.5.

### W42-3: a streamed chunk renders its message twice

`item_rows` makes a `Part::later` for each change of an agent message. It runs `count_rows` over
the whole message, and the draw renders it again with the colors of code. At the parent the
message rendered once per chunk.

Failure scenario, probe `critic_probe_stream_into_a_long_message` in `thread_probe_tests.rs`, in
both clones, release. The probe streams 10 chunks into a last message of 107 KB, with a draw after
each. A chunk with its draw takes 19.7 to 21.6 ms at the commit and 15.9 to 18.4 ms at the parent,
over three runs. Both are over the 8 ms of BUDGET-1. The commit adds about a quarter.

Suggested fix: when the item is in the window, or is the last item, make its rows at once and take
the count from them (`Part::made`). Use `count_rows` only for items that no draw shows.

### W42-4: each event copies the list of all items

`Freeze::view` calls `tr.show_rows(rows.clone())` on every fit, so the transcript always holds an
`Rc` of `parts` and `sums`. The next change of an item finds both shared, and `Rc::make_mut` copies
5,000 `Rc<Part>` and 5,001 sums. When the transcript drops the old list, it releases 5,000 `Rc`
again. The comment on `Kept::parts` says that this happens "only while a frozen view holds it".

Failure scenario, probe `critic_probe_event_copies_the_list` with a counter in `render_from`:
on 5,000 items one streamed chunk copies 5,000 parts. The time is small (the chunk with its draw is
0.74 ms), but the work grows with the thread on every event, which W4 set out to remove.

Suggested fix: keep the parts in chunks (a `Vec` of `Rc<[Rc<Part>]>` blocks of a fixed size), or
let the transcript hold a weak reference until it freezes. Correct the comment.

### W42-5: the selection keys across items have no test

`soft_stop` moves the cursor to `local.outside(to)` only when the stop changed the target. When the
guard is removed, every selection key maps the cursor through the rows of the item of the anchor.
A cursor past that item is clamped to its end, so it stops at the first row of the next item. All
1,822 tests pass with this mutation. `a_selection_crosses_the_items` uses `drag_to`, which does not
call `soft_stop`.

Failure scenario, probe `critic_w42_select_keys_cross_the_items` in `shown_tests.rs`: 10 items of
3 rows, the cursor on row 1, six `select_down`. At the commit the cursor reaches row 7. With the
mutation it stays on row 4.

Suggested fix: add the probe as a test of CLAUDE-29 and PANES-42. It should have a selection that
starts in an item, in a table and out of it, and that goes on by keys into the next items.

### W42-6: the preparation of the window in `update` has no test

`fit` renders the items of the screen and of one screen above and below it (`prepare`), so the
draw and a page up find them made. Two mutations pass all 1,822 tests. One drops the call in `fit`.
The other makes `prepare` render only the screen. The draw then renders the items itself, and a page
up renders a screen in the view.

Suggested fix: add a test that runs `update` with a fit on a long thread. It should assert that the
items of the screen and of the margin are made before the draw, and that a draw after a page up
makes no item.

### W42-7: an item over the spare limit renders on each cycle

`shown_held::trim` runs in `with_rows`, after `follow` and before the draw or `prepare` reads the window. It keeps only the rows whose `used` is the number of this call, and those are only the items that this call made. Each fit and each draw first trims down to half of the limit, the oldest rows first, and then renders what it reads. An item over 16,384 rows (or items in the window and its margin over that limit together) is dropped and rendered again each time.

Failure scenario, probe `critic_w4f_huge_item` (release, 160 by 48, a fenced message of 20,000 rows before a short last item): each key with its draw renders 3 items and takes 31.7 to 33.3 ms. The parent takes 0.3 to 0.4 ms and renders none. With 12,000 rows, the fix takes 0.4 ms. With `set_spare_rows(300)` and an item of 400 rows, ten cycles render 30 items.

Suggested fix: keep the rows that the last fit or draw read. Trim only rows with `used` before the previous call, or trim at the start of the fit and not between the fit and its draw. Do not drop the items of the current window. Add a test with a spare limit below the rows of one item in the window.

### W42-8: the clock of the row limit has no test

Mutations: (a) `next_draw` does nothing; (b) `Memory::trim` drops rows with `used == now` too. All 1,840 tests pass with each. With (a), `used` is the same for every row, so `keep` is all rows and the store grows without a limit, as before the fix of W41-4. The assertion `held <= used + 300` still holds, because `used` is then all rows.

Suggested fix: assert a bound that does not come from the clock, for example the rows of the window that the draw read plus the spare limit. Add a test that a draw keeps the rows of its window (see W42-7).

### W42-9: the guard of `release_rows` has no test

Mutation: `if true` in place of `if !self.freeze.holds() && !self.transcript.on()`. All 1,840 tests pass. Probe `critic_w4f_release_while_on`: the transcript has the keys, the cursor is at column 4 of a shell block, and the agent writes. With the mutation, the draw after the event has 0 rows. The cursor goes from x 127 to x 123, and the status line loses `f5 to shell` and `alt-f5 run` until the next key. Without the mutation, nothing changes.

Suggested fix: add a test with this flow. It should assert the rows, `block()`, the place of the cursor and the selection after the event, for a transcript with the keys and for frozen rows.

### W42-10: the order of the trim has no test

Found in the fix review of 2d7eff36. Mutation: `Memory::trim` without `live.sort_by_key(...)`. All 1,854 tests pass. The loop of `trim` drops rows while `rows > keep`, in the order of `live`. With the sort, the rows of the last reads come last, and `keep` holds them all. Without it, the order is the order of the list: the order of an earlier trim, then the new rows. An item of the window that was rendered early is then dropped before older rows of other items.

Probe `critic_fx_flows` (a limit of 300 rows, an item of 700 rows, 160 by 48), the items styled per cycle of a key and a draw, with the mutation and without it: after `g` in the transcript 1, 2, 0 and 1, 0, 0; the first keys in a session that comes back 2, 1 and 1, 0; the first key at a width that comes back 3 and 1. No flow renders on each cycle.

Suggested fix: make the loop skip the rows of the last reads (`rows > keep && !last(&h)`), so that the order only says which old rows go first. Or add a test with an item of the window that was rendered before the items that the limit drops: with a limit of 300 rows, `g` and then a key; the cycle of the key shall render no item.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W42-1 | 58203574: `count_rows` takes the YAML pieces of the front matter (`front_pieces` in `code.rs`); new tests `a_message_with_front_matter_has_the_rows_of_its_render` and the property `the_count_of_front_matter_is_the_count_of_the_render`. | a critic with a new context that did not write the fix | accepted | The probes of the review find no difference now: 0 in 139,997 checks of the `.md` and fenced files of the repository (4 before), 0 in 100,000 random front matters at widths 80 to 160, and 0 for fences and text that starts with a rule. Without `front_pieces` in the count both tests fail. A count that still differs is padded or cut with no fallback; the plan records that under W4.5. |
| W42-2 | 58203574: the spare threads and widths are limited by items (16,384), and a dropped item keeps its count, so a width that comes back finds its counts. | a critic with a new context that did not write the fix | accepted | Release, 5,000 items: a width that comes back takes 0.5 to 0.9 ms, against 262 to 268 ms at the parent in the same runs. A new width still takes 335 to 407 ms; the plan records that under W4.5. With no spare items, `a_width_that_comes_back_renders_only_its_window` and `two_apps_keep_their_own_rows` fail. |
| W42-3 | 58203574: the last item renders at once with `Part::made`, and its count comes from its rows; new test `a_streamed_chunk_renders_its_message_once`. | a critic with a new context that did not write the fix | accepted | Ten chunks into a message of 107 KB render it 10 times, once per chunk. In alternating release runs under load, a chunk with its draw takes 12.8 to 23.3 ms, against 32.4 to 33.4 ms at the parent. With `later` for the last item too, the test fails. |
| W42-4 | 58203574: `ChatView::release_rows` lets the rows of the transcript go on an event of the agent, and before each fit, while the rows are not frozen and the transcript has no keys; new test `an_event_of_the_agent_copies_no_list_of_items`. | a critic with a new context that did not write the fix | accepted | A chunk on 5,000 items copies no part of the list (0, from 5,000). Without the call in `step` the test fails. The screens equal the parent also after an event while the transcript has the keys, has a selection, is frozen, or has a selection with the focus in another pane. New: W42-9, the guard of the release has no test. |
| W42-5 | 58203574: `the_selection_keys_cross_the_items` in `shown_tests.rs` (CLAUDE-29, PANES-42), with plain rows and with a table. | a critic with a new context that did not write the fix | accepted | Without the guard `to != target` in `soft_stop` the test fails. |
| W42-6 | 58203574: `prepare_renders_the_screen_and_a_screen_around_it` and `update_renders_the_window_before_the_draw`. | a critic with a new context that did not write the fix | accepted | A `prepare` with no margin fails the first test, and a `fit` with no `prepare` fails the second. |
| W42-7 | 2d7eff36: `Memory::trim` keeps the rows of the current read and of the two reads before it over the limit (`LAST_READS`), and the oldest rows go first; a read that used no row does not move the clock. New test `an_item_over_the_limit_keeps_its_rows_in_the_window`. | a critic with a new context that did not write the fix | accepted | Probe `critic_w4f_huge_item` (release, 20,000 rows): a key with its draw styles 0 items and takes 0.3 ms, against 3 items and 29 ms at the parent. `critic_w4f_item_over_the_limit` (a limit of 300 rows, an item of 400 rows): ten cycles style 0 items, 30 at the parent. `critic_fx_flows`, an item over the limit in 24 flows (keys, draws, ticks, chunks, the transcript with the keys, page keys, a selection, a new width, a width back, another session): no cycle styles an item that did not change; the parent styles 1 to 8 per cycle. Two sessions read in turn, each with such an item, still style 1 to 3 items per key (2 to 4 at the parent). The screens equal the parent: 15, 26 and 51 screens, with the default limits and with small ones. With `LAST_READS` 0 the new test fails. Memory still has a bound, and it is larger: the limit and the rows of the items of the last three reads, one read at the parent. 135 widths and threads read in turn hold at most 16,083 rows with common items (16,029 at the parent), and 62,221 rows when each window has an item of 20,000 rows (20,608 at the parent). The rows of an old width go two reads later: see the checks. New: W42-10. |
| W42-8 | 2d7eff36: `a_width_that_comes_back_renders_only_its_window` asserts a bound that does not come from the clock (`held <= 300 + 150` after four draws at one width); `an_item_over_the_limit_keeps_its_rows_in_the_window` asserts that a cycle renders no item, and the rows held. The check `used != now` in the loop of `trim` went. | a critic with a new context that did not write the fix | accepted | The first test fails with no `next_draw`, with a clock that never sees a read, with `LAST_READS` 1,000, and with a trim that keeps all rows; the second fails with `LAST_READS` 0. The mutation "trim also drops the rows of the current read" has no place now: `keep` holds the rows of the last reads and the oldest rows go first, so the removed check was equal to the loop, given the sort. Three mutations pass all 1,854 tests. A clock that moves on each read changes nothing in the 24 flows of `critic_fx_flows`. `LAST_READS` 1 changes only the number of rows held, because the draw reads the margin of the window too (`chat.rs:47`), so each read uses the same items. A trim with no sort changes the renders: W42-10. |
| W42-9 | 2d7eff36: `an_event_of_the_agent_leaves_the_rows_of_a_transcript_with_the_keys` (PANES-51, TERM-1, BUDGET-1): the rows, the cursor, the selection and the block under the cursor after an event of the agent. | a critic with a new context that did not write the fix | accepted | With `if true` in `release_rows` the test fails. Probe `critic_w4f_release_while_on`: 161 rows, the block and the cursor at x 127, before and after the event. Each half of the guard alone still passes all tests; the review of 58203574 found that these change nothing that shows, and `chat_view.rs` did not change since. |
| W42-10 | 617f14c8 (tests only): `the_limit_drops_the_rows_used_longest_ago_first` in `shown_tests.rs` (BUDGET-1, VIEW-6): three items, the first rendered first and used by the last reads; the trim keeps its rows and drops the rows of the other two. | a critic with a new context that did not write the fix | accepted | Without the sort in `Memory::trim` the test fails, and no other test does. At 617f14c8: `cargo clippy --all-targets -- -D warnings` gives no warning, `cargo nextest run` passes 1,856 tests with 6 skipped, and `cargo test --doc` passes. |

## Checks run

At cfe1598a in a clone, with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,821 tests passed, 4 skipped.
- `cargo test --doc`: passed (no doc tests).
- `cargo test --release --lib thread_probe -- --ignored --nocapture`: the numbers above.
- 10 mutations, each with the full `cargo nextest run` (1,822 tests: the 1,821 of the commit and the screen probe). M1 (`soft_stop` guard), M3 (`inside`
  clamp), M6 (chips of the window), M9 (no margin) and M10 (no prepare in `fit`) pass all tests. M2,
  M4, M5, M7 and M8 fail 1 to 35 tests.
- Probes, at the commit only unless noted: `critic_w42_screens` (both commits, screens compared),
  `critic_probe_count_rows_on_repo_texts`, `critic_probe_front_matter_widths`,
  `critic_probe_fenced_yaml`, `critic_w42_front_matter_rows_are_the_rows_of_the_render` (fails),
  `critic_probe_event_copies_the_list`, `critic_probe_stream_into_a_long_message` (both commits),
  `critic_w42_select_keys_cross_the_items` (passes; fails under M1),
  `critic_window_is_a_slice_of_the_flat_rows`.

The fix review of 58203574 (W41 and W42), in a clone with its own target folder:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run`: 1,840 tests passed,
  4 skipped. `cargo test --doc`: passed.
- 18 mutations, each with the full `cargo nextest run`. The mutations of the tail, the log of stamps,
  the slots seen, a trim that never drops, no spare items, the count without front pieces, the last
  item rendered later, no release in `step`, the guard of `soft_stop`, `prepare` and `fit` fail the
  new tests. Three pass all tests and change the behavior: no `next_draw` and a trim of the rows
  used now (W42-8), and a release in every state (W42-9). Three more pass and change nothing that
  shows: one half of the guard of `release_rows` alone (each half holds while the rows are frozen),
  and a spare limit of items that starts to trim at any count but still trims to half of the limit.
- Screens of the parent and of the fix, compared cell by cell with styles: the probes of both
  reviews (26 and 51 screens, and the flows of `critic_w42_screens`), each with the default limits
  and with a limit of 40 spare rows and 20 spare items. All are equal, except the timer of a
  running tool that the review of W4.2 already saw.

The fix review of 2d7eff36 (W42-7 to W42-9), in clones with their own target folders (`/data0` had 146 to 172 GB free):

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run`: 1,854 tests passed,
  6 skipped. `cargo test --doc`: passed.
- 11 mutations of `shown_held.rs` and `chat_view.rs`, each with the full `cargo nextest run`. Six
  fail one test each: no `next_draw`, a clock that never sees a read, `LAST_READS` 0 and 1,000, a
  trim that keeps all rows, and a release in every state. Five pass: a clock that moves on each
  read, `LAST_READS` 1, each half of the guard of `release_rows` (no change that shows), and a trim
  with no sort (W42-10).
- `cargo test --release --lib thread_probe -- --ignored --nocapture`, three runs at each commit.
  "width back + fit + draw" takes 9.5 to 10.1 ms, against 0.44 to 0.47 ms at the parent, and styles
  0 items (1 at the parent). The time is the drop of about 19,000 rows of the old width. The parent
  drops them in the step of the new width (381 to 385 ms there, 370 to 373 ms at the fix). The fix
  drops them at the third read after the new width, once. Probe `critic_fx_width_back`: with a key
  at the new width before the width comes back, that key takes 12.4 ms; the width back then takes
  0.45 ms and the first key after it 0.36 ms, as at the parent. Later rounds of the same two widths
  take 0.3 to 0.45 ms per step at both commits.
- Probes, at both commits: `critic_w4f_huge_item`, `critic_w4f_item_over_the_limit`,
  `critic_w4f_release_while_on`, `critic_fx_flows` (24 flows, with 700 and 20,000 rows),
  `critic_fx_margin` (an item over the limit above the window), `critic_fx_memory` (27 widths by 5
  threads, two rounds, then single reads and a read of all rows of a thread), and the screens of
  `critic_screens_of_events`, `critic_screens` and `critic_w4f_screens`, the last two also with
  small limits: all equal to the parent.
