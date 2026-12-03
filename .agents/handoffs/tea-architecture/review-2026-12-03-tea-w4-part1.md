---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture, plan W4.0 and W4.1 (rows per item of the transcript): e6fa13df"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W4.0 and W4.1, the rows of each item of the transcript

The review covers e6fa13df (plan W4.0 and W4.1). The commit adds a probe of a transcript of 5,000
items and 5.3 MB, a stamp for each item that each change raises (`core::shared::items::Items`, with
a bounded log of changes), and a cache of the view that keeps the styled rows of each item and the
prefix sums for each app, thread and width (`ui::thread_rows`). The screens are the same as at the
parent in every probe. No stamp was found that a change does not raise, and no key of the cache
collides. The cost numbers of the commit message hold. Three parts of the change have no test that
fails without them (W41-1 to W41-3). The cache has no limit for the thread that it draws, and it
drops a long thread whole as soon as another width or thread is drawn (W41-4). The key of the cache
is a stamp of the model, which VIEW-6 does not allow as it is written (W41-5). The details of the
steps are a key of the cache, but nothing sets them (W41-6).

## Scope

Reviewed: the diff of e6fa13df in `core/shared/items.rs`, `core/transcript.rs`,
`core/transcript/thread.rs`, `core/transcript/threads.rs`, `core/transcript_ask.rs`,
`core/transcript_cli.rs`, `core/ui/thread.rs`, `core/ui/thread_rows.rs`, `core/ui/thread_chips.rs`,
`core/ui/steps.rs`, `core/ui/chat_plan.rs`, `core/ui/cli.rs`, the tests `items_tests.rs`,
`thread_tests.rs`, `thread_probe_tests.rs` and `tests/cli_messages.rs`, and the plan and progress
notes. They were checked against VIEW-4, VIEW-6, BUDGET-1, DOC-26 (which plan W4.1 names as the
model of the limit), PANES-51 to PANES-58 and HANDOFF-1, and against the rules of `AGENTS.md`.

Not reviewed: W4.2 to W4.5 (the window, the selection, the model walks, the replay), which the plan
leaves for later. The frozen rows of the transcript (`Freeze`) did not change.

Each finding was reproduced with a probe or a mutation in a copy of the repository, at e6fa13df and
at its parent. The probes are not in the repository.

Probes that found no defect:

- Screens. `critic_screens` draws 26 screens of 160 by 48 (and 100 by 40 after a resize) at both
  commits and compares the cell buffers with their styles. The script: 30 items with chips, tool
  runs with a failed step, fences and tables; three streamed chunks; a tool call that runs, the
  same 2.6 s later, then done; a fold of a step and of a whole run; text after tools; a question of
  the agent and `Down` in it; a blocked command and an error; the end of a turn with `cancelled`;
  a resize and back; the next theme and back; a resumed session with a replay of agent and user
  text; a second app in the same thread of the process, drawn in turns with the first, with chunks
  in between; a second thread of the first app (session 1), drawn in turns with thread 0. All 26
  screens are the same at both commits.
- Stamps. Every write to an item goes through `Items` (`Deref` gives only `&[Item]`, and `Item`
  has no inner mutability). `Msg::Text`, `replay`, `tool_call`, `turn_end`, `toggle_step`,
  `asking_mut`, `Thread::push` and `cli_message` keep the behavior of the parent: each `*_if`
  matches the arm that the parent took. An insert logs its index, and the log gives the least
  index, which is at or before the first item that moved. `Threads::rename` keeps the number of
  the list, and `Fresh` and `Remove` give a new one. `Threads` and `Agent` are never replaced.
- Keys. The app identity comes from a process counter, also in tests. The number of the list
  tells two threads of one key apart. The theme is hashed whole. The time of a run that runs is
  compared at the resolution that it shows. The other inputs of `item_rows` (`label_of`,
  `markdown::render`, `shell::blocks`, `questions::lines`) depend only on the item, the width and
  the theme.
- Mutations that the tests catch: the theme, the width, the app or the list number out of the key
  or the reset; a slot that keeps its rows whatever time it shows; clocks that never fire; a stamp
  that a change does not raise; `change_each` without stamps; an insert that logs the end; a log
  that gives only its last change; `trim` that never trims; `asking_mut` that takes an answered
  question.
- Equivalent mutants: `panel_tail` that takes `n` rows of the items in place of
  `n - after.len()`, and `tail` with `<` in place of `<=` in its search, give the same rows.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| W41-1 | low      | `src/core/ui/thread_rows.rs:138` | No test covers `ThreadRows::tail` and `panel_tail`, the rows of the hold screen: a tail one row short passes all tests. | HANDOFF-1 | fixed (58203574) |
| W41-2 | low      | `src/core/shared/items.rs:113` | No test fails when the check of a stamp older than the log is removed, and without it an early item that changed keeps its old rows. | VIEW-6 | fixed (58203574) |
| W41-3 | low      | `src/core/ui/thread_rows.rs:86` | No test fails when the cache does not keep the stamp that it saw, so that each draw walks all items again from the first change. | BUDGET-1 | fixed (58203574) |
| W41-4 | medium   | `src/core/ui/thread_rows.rs:15`, `src/core/ui/thread_rows.rs:179` | The cache has no limit for the thread of the last draw, and it drops a thread longer than 16,384 rows whole when another width or thread is drawn, so a width that comes back renders all items again. | BUDGET-1, DOC-26 (plan W4.1) | fixed (58203574) |
| W41-5 | low      | `src/core/ui/thread_rows.rs:167` | The rows of an item are kept under a stamp that the model raises, not under the hash of the input, which VIEW-6 requires as it is written; the tests name VIEW-6 for it. | VIEW-6 | skipped (an open question of the user, plan W4) |
| W41-6 | low      | `src/core/app/chat_view.rs:105` | Nothing sets the details of the steps, so their part of the key and of the reset is dead code that no test can reach. | INTER-2 | fixed (58203574) |

### W41-1: the tail of the rows has no test

`draw_hold` used to cut the last rows from `panel_lines`. Now it takes `panel_tail`, which builds
them from the sums (`ThreadRows::tail`). Mutation: `rows.skip(first - self.sums[from] + 1)`, one row
short. All 1,813 tests pass. The screens of the session view while the chat answers then lose the
last row of the items and the status line moves up.

Failure scenario, probe `critic_tail_is_the_end_of_the_rows`: `long_app(40)` with a busy thread
(so that a status line follows the items), width 70. For n in 0, 1, 2, 3, 5, 13, 48, 200, all rows
and all rows + 9, `panel_tail(n)` must equal the last n rows of `panel_lines`. It passes at
e6fa13df and fails with the mutation.

Suggested fix: add the probe to `thread_tests.rs` with HANDOFF-1 in its name or comment.

### W41-2: the check of a stamp older than the log has no test

`changed_since` gives `Some(0)` when the stamp that the cache saw is older than the log
(`seen < self.dropped`). Mutation: the check is removed. All tests pass:
`a_stamp_older_than_the_log_gets_all_items` changes only item 0, so the least index in the log is
0 anyway. Without the check, a cache that last saw the thread more than 1,024 changes ago (another
width, or a thread that the agent works in while another one shows) misses an early change.

Failure scenario, probe `critic_a_stamp_older_than_the_log_renders_an_early_change`: `long_app(40)`
drawn at width 90; the step 1 of the run at item 1 opens; 1,100 `Info` items follow. The rows of
the cache must equal the rows of a fresh cache (a new app identity). It passes at e6fa13df. With
the mutation the opened step does not show.

Suggested fix: in `a_stamp_older_than_the_log_gets_all_items`, change an item other than the last,
then push more than `CHANGES` items, and assert `Some` of that index or lower. Add the view probe
to `thread_tests.rs`.

### W41-3: the walk of all items on each draw has no test

`follow` keeps `seen = items.last_change()`, so the next draw starts at the first change after it.
Mutation: the line is removed. All tests pass. Then each draw drains all slots from the first change
of the thread into a map and builds the sums again. That is a walk of all items, which plan W4 rules
out ("nothing per event, per key or per draw walks all items"). The counters of the tests count only
the items that render and the bytes that are hashed. The slots keep their stamps, so neither number
changes.

Suggested fix: count the slots that `render_from` visits (as `items_made` counts the renders), and
assert in `a_streamed_chunk_renders_only_its_item` that a chunk and a draw with no change visit at
most one slot.

### W41-4: no limit for the thread of the draw, and a long thread leaves whole

`trim` limits only the threads that the last call did not use, to `SPARE_ROWS` = 16,384 rows, and
it removes whole threads. The thread of the last call has no limit. Plan W4.1 asks for "the cache
keeps the items of the thread within a limit of memory (DOC-26 style)". DOC-26 asks that "a
structure that comes back finds its blocks with no render".

Measured in release (probe `critic_cost_probe`, 5,000 items, 5.3 MB, the load average of the
machine 57 to 98):

- The cache keeps 108,715 rows of the drawn thread. A rough count of the lines, the spans and their
  text gives 69 MB. Until W4.2, each `panel_lines` call (the fit and the draw, two in each cycle)
  clones all of them again.
- One width of the transcript is already more than the limit. Calls of `transcript_live` at widths
  150, 150, 151, 150, 151 cost 866, 163, 930, 941 and 943 ms at e6fa13df, against 898, 869, 813,
  815 and 2,262 ms at the parent. A width that comes back renders all 5,000 items again, as at the
  parent. The chat pane changes its width when the screen gets narrow, when other side panes open
  or close, and when the user drags its edge (`side_widths`, SIDE-8, SIDE-10).

Suggested fix: give the cache one limit, in bytes or in rows, over the slots of all threads with
the drawn thread included. When it is over the limit, drop the slots that were used longest ago
item by item, not whole threads, so that W4.2 can render only the window. Make the limit large
enough for one long transcript at two widths. Otherwise record the limit and these numbers as an
open question in the plan (DOC-26 has the same open question for the blocks).

### W41-5: a stamp of the model as the key of the cache

VIEW-6: "The cache shall keep each result under the hash of its input." The rows of an item are
kept under (app identity, thread key, width, list number, hash of the theme, details, stamp of the
item, shown time). The stamp is a version that the model raises, not a hash of the item. Plan W4.1
chose that design, and the document view already keys by the version of the editor. But no
requirement or decision record allows it. `thread_tests.rs` and `items_tests.rs` name VIEW-6 for a
behavior that VIEW-6 does not state.

Suggested fix: the defect is in the requirement. Propose to the user an amendment of VIEW-6 (a
version that each change of the input raises may stand for the hash) or a decision record for
versioned caches. Until the user decides, list it as an open question of W4 in the plan.

### W41-6: the details of the steps are dead code

`ChatView::details` is a field with a getter and no setter anywhere in `src`. The commit makes it
part of `Of`, of the reset of `Kept` and of `tool_lines`. Mutation: the details out of the reset.
All tests pass. The property test reads the same constant `false` in its reference. The path was
dead at the parent too. The commit adds cache code for it that no test can reach.

Suggested fix: remove `details` from `Of` and `Kept` until an action sets it. Or add the action
together with a property-test operation that toggles it and compares with the reference.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W41-1 | 58203574: `the_tail_is_the_end_of_the_rows` in `thread_tests.rs` (HANDOFF-1); `panel_tail` now cuts the window of the end of `panel_lines`. | a critic with a new context that did not write the fix | accepted | A tail one row short at either end fails this test and no other. The screens of the parent and of the fix are equal. |
| W41-2 | 58203574: `a_stamp_older_than_the_log_gets_all_items` changes item 1 before more changes than the log keeps; new `a_stamp_older_than_the_log_renders_an_early_change`. | a critic with a new context that did not write the fix | accepted | Without the check `seen < self.dropped` both tests fail. |
| W41-3 | 58203574: a counter of the slots that `render_from` visits; `a_streamed_chunk_renders_only_its_item` asserts 0 slots for a draw with no change and 1 for a chunk. | a critic with a new context that did not write the fix | accepted | Without `self.seen = items.last_change()` the test fails. |
| W41-4 | 58203574: `core::app::shown_held`, one limit of rows over all threads and widths, the drawn thread included: 16,384 spare rows, the rows used longest ago go first. A `Part` whose rows go keeps its count and renders them again. The spare threads and widths are limited by items (`SPARE_ITEMS`). | a critic with a new context that did not write the fix | accepted | Release, 5,000 items: all items together hold 16,082 rows. A width that comes back takes 0.5 to 0.9 ms, against 262 to 268 ms at the parent in the same runs. A trim that never drops fails `a_width_that_comes_back_renders_only_its_window`. Screens with a limit of 40 rows (51 and 26 screens) equal the parent: the cursor, a selection and frozen rows across trims, copies, steps and resizes. The commit message numbers (7.3 MB, then 27 KB) are two states of the fix, not the parent and the fix. The 27 KB holds only after another width took the spare rows. The bound is about 16,384 rows (7.3 MB) in all, plus a copy of each item for its next render; the plan records that copy under W4.5. New: W42-7 and W42-8 in part 2. |
| W41-5 | None. | a critic with a new context that did not write the fix | - | Open question of the user, no change. The plan keeps it as an open question of W4. |
| W41-6 | 58203574: `details` removed from `ChatView`, `Of`, `Kept` and `tool_lines`. | a critic with a new context that did not write the fix | accepted | No part of `src` reads or sets the details any more. The screens of the steps (open, close, failed) equal the parent. |

## Checks run

On a clean copy of e6fa13df:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,813 tests run, all pass, 4 skipped. This includes `code_size`,
  `traceability`, `doc_limits` and `user_data_writes`.
- `cargo test --doc`: no failure.
- Sizes: `items.rs` 131 lines, `thread_rows.rs` 219, `thread.rs` 239, `thread_chips.rs` 93,
  `transcript.rs` 299 (one line under the limit). The tests are in `*_tests.rs`, and the new tests
  name their requirements. The version goes from 0.139.292 to 0.139.293. The commit message passes
  `.githooks/commit-msg` and names no tool.

With the probes added to the copies:

- `critic_screens` at both commits: 26 equal screens (see "Probes that found no defect").
- `critic_tail_is_the_end_of_the_rows` and
  `critic_a_stamp_older_than_the_log_renders_an_early_change` pass at e6fa13df. The first fails
  with the mutation of W41-1, the second with the mutation of W41-2.
- The cost probe in release at both commits, 160 by 48, the same transcript as
  `thread_probe_tests.rs`. The machine was loaded, so the numbers vary by about 10 %:

| Action | e6fa13df~1, ms | e6fa13df, ms | Commit message, ms |
| ------ | -------------- | ------------ | ------------------ |
| First draw | 7,952 | 7,612 | about 8 s |
| Second draw | 887 | 196 | 890 → 206 |
| Streamed chunk and draw, three times | 906 to 944 | 196 to 203 | 846 → 203 |
| Key in the chat input and draw, first | 2,860 | 480 | 2,704 → 499 |
| Key in the chat input and draw, next two | 1,808 to 1,836 | 245 to 247 | - |

  The claims hold. Every action is still far over the 8 ms of BUDGET-1, which W4.2 to W4.5 address.
  `thread_probe_of_a_long_transcript` runs as its comment says. It reports 1 item rendered for a
  chunk and 0 for a key.
- Mutations, each with the whole `cargo nextest run`: see "Probes that found no defect" and W41-1
  to W41-3, W41-6.
