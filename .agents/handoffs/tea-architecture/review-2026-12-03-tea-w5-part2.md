---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture, plan item W5.2: 26dbe15d, and its fixes d22a0ebc"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W5.2, the laid rows of a thread in its model

The review covers 26dbe15d (plan item W5, step W5.2): the model of a chat thread owns its laid
rows (`Laid`), `update` builds them beside the old path, and the screen still draws from the old
path. The rows of the model are correct: in 9,500 generated cases beyond the 48 of the commit, no
row, place, count or sum differed from the old path or from the layout of the items. The cost is
not acceptable as it stands: the model lays the last item on every event, in every thread, so a
streamed message and a replay cost many times the parent (W52X-1), and a thread that gets no cycle
holds the rows of all its items with no limit (W52X-2).

## Scope

Reviewed: the diff of 26dbe15d in `src/core/transcript.rs`, `src/core/transcript/laid.rs`,
`laid_follow.rs`, `laid_memory.rs`, `lay.rs`, `lay_chips.rs`, `lay_steps.rs`, `lay_questions.rs`,
`thread.rs`, `threads.rs`, `src/core/shared/chip_text.rs`, `src/core/app/fit.rs`, the tests
`laid_tests.rs` and `src/core/ui/thread_model_tests.rs`, and `tests/ink_source.rs`, against
MODEL-7, MODEL-2, VIEW-1, VIEW-4, VIEW-6, BUDGET-1, ADR 0028 and `AGENTS.md`.

Not reviewed: the old path (`src/core/ui/thread_rows.rs`, `src/core/app/shown*.rs`), which the
commit does not change; a thread switch through the keys of the app (the model was probed with two
threads through the messages of the transcript); times in a release build (no release build was
allowed: all times below are of the unoptimized test profile, on a machine under load, and only
their ratios count).

## What was checked and held

- Rows (item 1 of the task). The property test of the commit was extended
  (`src/core/ui/thread_model_probe_tests.rs` in the worktree of the review): widths of 1 to 10, 11
  to 40, 300 and 1,000 columns, a width change between events, front matter, a message of 3 KB,
  chips at the wrap edge and a row of 18 chips, wide characters, an empty message, two shell
  blocks, a new thread in the place of the thread (`Fresh`), streams of chunks, events of another
  thread, both themes: 6,200 cases with the seeds 24301, 7, 99 and `0x5eed`, none failed. A second
  property test (`src/core/transcript/laid_probe_tests.rs`) runs random events over two threads
  with cycles, windows of any rows, widths of 1 to 2,000, front inserts, replays before a waiting
  question, folds, `Fresh`, and a limit of 0 to 40 rows, and checks after each message: the
  entries and stamps are those of the items, each held row is `item_inked` of its item at the
  width, each sure count is the count of the layout, the sums, the sure frontier, the count of the
  held rows, and that a `RowPlace` keeps its row of its item. 3,300 cases with the seeds 1, 2, 3
  and `0x5eed`, none failed. The theme does not reach the model: `lay*.rs` name no theme
  (`tests/ink_source.rs` lists the four moved files and passes).
- Rules of the core (item 3). `cargo test --test core_update --test core_source --test ink_source`
  pass. `Laid`, `Entry`, `Memory` and `Work` are plain data: no `Cell`, `RefCell`, thread-local or
  closure; a `Cell` field added to `Laid` as a probe fails `the_models_of_the_core_hold_no_cell`.
  `Thread.laid` is `pub(super)`, and `follow`, `fit`, `settle` are `pub(in crate::core::transcript)`:
  only `transcript::update` changes the state. `fit_laid` (`src/core/app/fit.rs:236`) reads the
  thread and the view and sends `Msg::Fit` and `Msg::Settle`; it changes nothing past a message.
  `lay*.rs` and `laid*.rs` read no clock, no file and no environment. `Rc<ItemInks>` is shared
  with no one in production code; only the tests read `rows_of`.
- Memory of the shown thread (item 4). The probe thread of 5,000 items at 160 x 48, 1,200 pages
  up: the old path holds at most 16,390 rows (5.7 MB), the model 16,299 rows (6.5 MB), so about
  12 MB together at the limit; both fall to half after the trims. The limit of the old path is one
  for all threads; the limit of the model is per thread (see W52X-2).
- Work of a cycle and of an event at the end of the thread, for 300, 5,000 and 50,000 items: a
  cycle visits 50 items, counts 37 and lays 13; a chunk, a new item, a front insert lay 1 and
  visit 1; the same for each length. With both paths, 20 keys with their fit and draw take 1.8
  times the old path alone (408 ms against 223 ms, while counts are left), for each length.

## Findings

| ID     | Severity | Location                                        | Finding | Requirement | Outcome |
| ------ | -------- | ----------------------------------------------- | ------- | ----------- | ------- |
| W52X-1 | high     | `src/core/transcript/laid_follow.rs:113`        | `follow` lays the last item in full on every event of every thread, shown or not: a message that grows to 100 KB in 1,000 chunks is laid 1,000 times (50 MB), and a replay of 5,000 messages lays 5,000 items where the old path styles 20. | BUDGET-1 | fixed (d22a0ebc) |
| W52X-2 | high     | `src/core/transcript/laid_memory.rs:108`        | A thread that gets events and no cycle never drops rows: the cycle number rises only in `fit`, so each row counts as used by the last cycles; 5,000 items hold 45,000 rows (24 MB) in one background thread, and a replay holds 224,500 rows. | MODEL-7 | fixed (d22a0ebc) |
| W52X-3 | medium   | `src/core/transcript/laid_follow.rs:103`        | An event that changes an item away from the end costs in the length of the thread: `follow_from` moves each entry after it through a new hash map and sums again; a fold at item 1 of 50,000 visits 50,000 entries (48 ms unoptimized). The commit message and the test say "whatever the length". | BUDGET-1 | fixed (d22a0ebc) |
| W52X-4 | medium   | `src/core/transcript/laid_tests.rs:1`           | Nine of 30 mutations of the model pass all tests of the commit: the uses of the limit after a front insert or a moved item, the stamp of a use, the count of the held rows after a changed item or a new width, the cycle number in `fit`, the width check of `Settle`. | - | fixed (d22a0ebc) |
| W52X-5 | low      | `src/core/transcript/laid_follow.rs:123`        | After all counts arrived, a change of an item in the middle sets the one sure frontier behind it, and the next cycles walk each item before it again, 256 a cycle: 98 cycles with `counts_left()` true for a fold at item 25,000. | BUDGET-1 | fixed (d22a0ebc) |
| W52X-6 | low      | `src/core/transcript/laid_follow.rs:172`        | The debug assert makes the branch "the count follows the layout" impossible to test: a debug build panics, and no test runs what a release build does when a count differs. | - | fixed (d22a0ebc) |
| W52X-7 | low      | `src/core/transcript/laid.rs:114`               | `rows_of` gives `&Rc<ItemInks>`: a reader can clone it and keep rows that the limit dropped, outside the count of `held`. | MODEL-7 | fixed (d22a0ebc) |
| W52X-8 | low      | `tests/core_update.rs:250`                      | The counter of changers does not see `Laid`: with `Laid::settle` made `pub`, `only_update_changes_the_model` still passes (the counter of cells does see it). | - | fixed (d22a0ebc) |
| W52X-9 | medium   | `src/core/app/step.rs:55`                       | Found in the review of the fix d22a0ebc: an event of the agent that changes no geometry skips the fit, so the thread that the pane shows gets no cycle, and the items of its window that the event changed or added hold no rows and a guessed count until the next tick or key. The old path lays them in the draw; a view that draws from the model (W5.3) would draw them without rows. | MODEL-7 | fixed (af215caa) |

### W52X-1: the last item is laid on every event

`entry(.., at_once = i + 1 == items.len())` runs in `Threads::follow` after every message of the
transcript. The old path lays an item once per draw, and an event of the agent that changes no
geometry skips the fit. Measured through `step::update` with both paths against the old path alone
(the model turned off by a test knob), chat pane 30 columns wide, unoptimized:

| Case | Old path alone | Both paths | Model |
| ---- | -------------- | ---------- | ----- |
| 1,000 chunks to 100 KB, a draw each chunk | 43.4 s | 75.1 s | laid 1,000 |
| the same, a draw each 10 chunks | 4.6 s | 41.6 s | laid 1,000 |
| the same, a draw each 100 chunks | 0.56 s | 33.4 s | laid 1,000 |
| replay of 5,000, a draw each 256 | 0.92 s, longest batch 50 ms | 70.8 s, longest batch 3.9 s | laid 5,000 |

One layout of the message of 100 KB takes 58 ms here; the W4 review measured a chunk with its draw
into 107 KB at 12.8 to 23.3 ms in release, so one more layout per event is already over the 8 ms
of BUDGET-1, and a burst of chunks in one cycle multiplies it. A thread that is not shown pays the
same: 300 chunks into a background thread laid its message 300 times.

Suggested fix: `follow` lays nothing. It gives the changed last item a guess (or keeps its old
count) and marks it, and the cycle (`fit`, then the `Settle` of the window) lays it, once per
cycle and only in the thread that the pane shows. The test `a streamed chunk lays its message`
then asserts one layout per cycle, not per event, and a new test replays 5,000 messages with no
cycle and asserts that none is laid.

### W52X-2: a thread with no cycle holds all rows

`trim` keeps the rows with `used + LAST_CYCLES >= tick`, and `tick` rises only in `fit`
(`laid_follow.rs:76`). Each item that `follow` lays is touched at the current `tick`, so in a
thread with no `Msg::Fit` every row is protected and `held` grows with the thread. `SPARE_ROWS`
bounds only the thread of the pane; the bound with N threads is the sum of the rows of all items
of N - 1 threads. Probe: 5,000 items into a thread with no cycle hold 45,000 rows in 5,000 items,
24 MB; the replay of W52X-1 holds 224,500 rows; the shown thread after 5,000 events with no cycle
needs 20 cycles to come down to 8,190 rows.

Suggested fix: with W52X-1 fixed, a thread with no cycle lays nothing, which removes the source.
Besides that, `trim` shall not treat rows that no cycle used as rows of the last cycles (a use by
`follow` gets no protection), and a test shall assert `held() <= SPARE_ROWS` plus the last item
for a thread that gets 5,000 events and no cycle.

### W52X-3: a change away from the end costs in the length of the thread

`follow_from(from)` drains each entry from the first changed item into a `HashMap`, puts it back,
and calls `resum(from)`. Counters: a tool result or a fold at the middle of 300, 5,000, 50,000
items visits 152, 2,500, 25,000 entries (0.2, 2.1, 23 ms unoptimized); a fold at item 1 visits
all. A new width visits all items once (24 ms at 50,000), which is expected. The test
`an_event_lays_a_bounded_number_of_items` changes only items near the end.

Suggested fix: the log of `Items` holds the place of each change. When the changes since `seen`
are changes in place (no insert between two items), replace only those entries and correct the
sums with `reconcile`; rematch by stamp only after an insert. Add a fold at the middle to the
bounded-work test, with `visited <= 4`.

### W52X-4: mutations that no test of the commit sees

Thirty mutations of `laid.rs`, `laid_follow.rs`, `laid_memory.rs` and `transcript.rs` were run
against `laid::tests`, `thread_model_tests` and the other tests of `ui::thread`. The asked ones
fail a test: a sum off by one (three places), `row_of` without `fronts`, the trim that drops the
window, `settle` that lays nothing or does not reconcile, the width that is not reset, no `follow`
after a message. These pass every test of the commit:

- `trim` does not compare the stamp of a use (`laid_memory.rs:107`);
- `touch` and `trim` ignore `fronts` (`laid_memory.rs:67`, `:106`);
- `moved` records no use for a moved item (`laid_memory.rs:86`);
- `fit` does not raise the cycle number (`laid_follow.rs:76`): the tests raise it by hand;
- `follow_from` does not call `gone` (`laid_follow.rs:126`): `held` then grows with each chunk;
- a new width keeps the old count of held rows (`laid_follow.rs:62`);
- `Settle` runs at another width than the pane (`transcript.rs:120`);
- `follow` does not compare `fronts` (`laid_follow.rs:49`): the stamp of the last change covers
  it, so the condition is redundant.

Suggested fix: add to `laid_tests.rs` a test of the limit through `Msg::Fit` and `Msg::Settle`
(not through `memory.tick`), with a front insert, a replay before a waiting question and streamed
chunks between the cycles, that asserts which items keep rows and that `held()` is the sum of the
rows of the held items. The check function of `laid_probe_tests.rs` in the worktree of the review
finds the two mutations of the count.

### W52X-5: the cycles after a fold walk the thread again

`sure` is one frontier. A new guess at item `i` sets it to `i + 1`, and `count_some` then walks
from `i` down to 0 at `STEP_BYTES` per sure item. Probe: after all counts, a fold at the middle of
5,000 items gives 10 cycles that visit 2,502 items; of 50,000 items, 98 cycles that visit 25,002;
they count 0 and lay 1. If W5.3 keeps a timer alive while `counts_left()`, each fold costs these
cycles and their draws.

Suggested fix: keep the lowest guessed item apart from single guesses above it (a small set of
guessed items above the frontier), or let `count_some` stop at the old frontier when it met only
sure items below the changed one.

### W52X-6: the count that differs from the layout

The old path had `a_count_that_differs_from_the_render_follows_the_render`. Here
`debug_assert!(!e.counted || rows.rows.len() == e.count)` panics in a test, so the release branch
(the count follows, `reconcile` moves the rows) has no test. The property probes found no item
whose count differs, at any width from 1 to 2,000.

Suggested fix: replace the assert with a counter in `Work` (`miscounted`), assert in the property
test that it stays 0, and port the old test: it sets a wrong count in an entry, settles, and
checks the sums.

### W52X-7: `rows_of` hands out the `Rc`

Suggested fix: return `Option<&ItemInks>`; the view of W5.3 copies the rows of its window and
keeps no handle, so that the limit of rows is the limit of memory.

### W52X-8: the counter of changers and `Laid`

The models of `only_update_changes_the_model` are the types of the parameters of `update`
(`Threads`); `Thread` and `Laid` are fields of fields. The visibility `pub(in
crate::core::transcript)` is right today, and nothing checks that it stays.

Suggested fix: let the counter take the types of the fields of a model, in the files of the
component, as models too; or state in the plan that W5.3 adds `Laid` and `Thread` to its list.

### W52X-9: the thread that shows gets no cycle after an event of the agent

Since d22a0ebc an event only marks what changed, and only a cycle (`fit_laid`) lays. But
`step::update` sets `app.unfit` and skips the whole fit after a message of the agent when the
layout did not change (`src/core/app/step.rs:55`). Probe `probe_a_shown_thread_with_no_cycle`
(thread of 300 items, chat pane 30 columns): after a key, the window holds no unlaid item; after a
chunk, 1 item of the window has no rows and a guessed count, and the last item is not laid; after
a tool call and its result, 2; after a chunk after them, 3. A tick lays them all (0 missing, 0
stale, 0 guesses), and so do pages up. No item held stale rows at any point. Today the screen
draws from the old path, which lays the item in the draw, so nothing shows. When W5.3 draws from
the model, the streamed message and a new tool run would show without rows (or with the rows of
another item) until the next tick, which comes 100 to 250 ms later.

Suggested fix: in W5.3, send `fit_laid` (only the `Msg::Fit` and the `Settle` of the window, not
the whole fit) after a message of the agent that changed the thread that the pane shows. A burst
of events in one cycle then still costs one layout. Add a test that sends a chunk through
`step::update` with no tick and asserts that the items of the window are laid.

## Fix review

The fixes are d22a0ebc. Each finding was checked again with the probes and mutations of the
review, adapted to the new API, and with the numbers taken at the parent of W5.2 (151d60aa), at
26dbe15d and at d22a0ebc. Same machine and unoptimized test profile; the times are under load, so
only differences of a factor count.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W52X-1 | d22a0ebc | a critic with a new context that did not write the fix | accepted | An event lays nothing; the cycle of the shown thread lays the last item and its window. Through `step::update`, 1,000 chunks to 100 KB with a draw each 100 chunks: 0.59 s at 151d60aa, 33.4 s at 26dbe15d, 0.58 s now. With a draw each chunk: 43.5 s, 75.1 s, 49.9 s. The model lays 0 items in the stream because the events skip the fit (see W52X-9). Replay of 5,000 with a draw each 256: 0.95 s (longest batch 51 ms), 70.8 s (3.9 s), 0.46 s (25 ms). In the model alone, a cycle each chunk lays 1,001 items; each 10 chunks, 101; each 100, 11. A background thread that gets 300 chunks lays 0. |
| W52X-2 | d22a0ebc | a critic with a new context that did not write the fix | accepted | A thread with no cycle holds no rows: 5,000 items in the background hold 0 rows (24 MB at 26dbe15d); a replay of 5,000 holds 0 rows until a cycle (224,500 at 26dbe15d). A scroll through 40,000 rows of the shown thread holds at most 16,379 rows (limit 16,384). The check after each message of the model probe (`held` is the sum of the held rows) passes 3,300 cases. |
| W52X-3 | d22a0ebc | a critic with a new context that did not write the fix | accepted | A change in place is found in the log of changes: a fold at item 1 of 50,000 visits 1 entry (50,000 at 26dbe15d); a tool result in the middle visits 1 (25,000). A new width still visits each item once (50,052 at 50,000 items, 27 ms), as expected. |
| W52X-4 | d22a0ebc | a critic with a new context that did not write the fix | accepted | 39 mutations (the 26 of the first round that still apply and 13 of the new code). 35 fail a test of the commit, 1 times out (`follow_changes` skipped: each event rematches from its change), 3 pass. Of the 3: an item past the end of the log counted as a change is equivalent (the length check then returns false anyway); `follow_from` that keeps the old ranges of guesses only costs visits; the log that is never too short matters only for one message that changes more than 1,024 items. No defect. |
| W52X-5 | d22a0ebc | a critic with a new context that did not write the fix | accepted | The guesses are ranges. After all counts, a fold at the middle of 5,000 or 50,000 items gives 1 cycle that visits 1 item (10 and 98 cycles at 26dbe15d). |
| W52X-6 | d22a0ebc | a critic with a new context that did not write the fix | accepted | `Work::miscounted` replaces the assert; `a_count_that_differs_from_the_layout_follows_the_layout` tests the release branch and fails when the count is not corrected or not counted. The property tests see `miscounted` = 0. |
| W52X-7 | d22a0ebc | a critic with a new context that did not write the fix | accepted | `rows_of` gives `Option<&ItemInks>`. |
| W52X-8 | d22a0ebc | a critic with a new context that did not write the fix | accepted | `INNER_MODELS` names `Laid` and `Memory`: with `Laid::settle` made `pub`, `only_update_changes_the_model` fails and names `fn settle`. |
| W52X-9 | - | - | - | New finding of the fix review; no fix yet. |
| W52X-9 | af215caa | a critic with a new context that did not write the fix | accepted | The runtime sends `Msg::Frame` before a draw after messages, and `step` lays the window of the thread that shows when the last event skipped the fit (`fit::fit_shown`). After a chunk, a tool call and its result with no tick and no key, the window is laid and equals a full render (`the_frame_after_an_event_lays_the_window_of_the_thread`); in six scripts drawn as the loop draws, no draw laid an item and each frame equals the parent and the test driver. Mutations that turn the frame message off in `step` (M11) or drop its settle (M9) fail tests; the same mutation in `src/tui/frame.rs` (M18) passes all tests (review `2026-12-04-tea-w5-part3`, W53X-4). Release: a streamed chunk with its draw 1.85 → 0.56 ms; a replay of 5,000, longest batch 5.4 → 4.8 ms. |

Other checks of the fix:

- Rows: the two property probes, adapted, pass again with 9,500 cases (6,200 against the old
  path, 3,300 of the model alone, which now also checks that each item that is not sure is in a
  range of guesses).
- Stale rows after a mark: a changed item loses its rows in the event (`change`); no probe found
  rows that differ from the layout of their item. The mutation that keeps the stale rows fails 4
  tests.
- A guess on screen: after a cycle, no item of the window is a guess or lacks rows. Between an
  event and the next cycle, see W52X-9.
- Keys with their fit and draw, while counts are left, 20 keys: 233 to 238 ms at 151d60aa, 404 to
  419 ms at 26dbe15d, 364 to 379 ms now, the same for 300, 5,000 and 50,000 items: the cycle
  counts and lays a budget of the guessed items, which ends when no count is left.
- Memory of the shown thread of 5,000 items after 800 pages up: old path 16,390 rows (5.7 MB),
  model 16,208 rows (6.5 MB), as before.
- `Settle` no longer checks the width of the pane. `fit_laid` sends `Msg::Fit` first, which sets
  that width, so a `Settle` lays at the width of the pane. No defect.

## Checks run

All in the worktree `.worktrees/critic-s0-w52` at 26dbe15d, with a target folder of its own.

- `cargo nextest run` on the clean commit: 2,112 passed, 6 skipped.
- `cargo clippy --all-targets -- -D warnings` on the clean commit: no warning.
- `cargo test --doc`: 0 tests, ok.
- `cargo test --test core_update --test core_source --test ink_source -- --nocapture`: 27 passed.
- `PROBE_CASES=2000 PROPTEST_SEED=<24301|7|99> cargo test --lib model_probe::probe_the_rows`: ok
  (6,200 cases with the default seed).
- `PROBE_CASES=1000 PROPTEST_SEED=<1|2|3> cargo test --lib laid::probe_tests::probe_the_model`: ok
  (3,300 cases with the default seed).
- `cargo test --lib laid::probe_tests -- --ignored --nocapture` and
  `cargo test --lib model_probe -- --ignored --nocapture`: the numbers of this report.
- Thirty mutations, each against
  `cargo test --lib -- laid:: model_tests model_probe::probe_the_rows thread::tests`.

At the fix, d22a0ebc, in the same worktree:

- `cargo nextest run` on the clean commit: 2,118 passed, 6 skipped.
- `cargo clippy --all-targets -- -D warnings` on the clean commit: no warning.
- `cargo test --doc`: 0 tests, ok.
- `cargo test --test core_update --test core_source --test ink_source`: 27 passed.
- The property probes with the same seeds and cases as above: ok.
- The cost probes, `probe_a_shown_thread_with_no_cycle` and `probe_the_cycles_after_a_fold`.
- 39 mutations with `/tmp/w52-probes/mutate2.py`, each against
  `cargo test --lib -- laid:: model_tests model_probe::probe_the_rows thread::tests items`.
- At 151d60aa: `probe_the_cost_at_the_parent` (`/tmp/w52-probes/parent_probe_tests.rs`), the old
  path alone.

The probes stay in the worktree: `src/core/transcript/laid_probe_tests.rs`,
`src/core/ui/thread_model_probe_tests.rs`, a test knob `LAID_OFF` in `src/core/transcript.rs`,
and two fields of `laid_memory.rs` made visible to the tests. Copies are in `/tmp/w52-probes/`.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
