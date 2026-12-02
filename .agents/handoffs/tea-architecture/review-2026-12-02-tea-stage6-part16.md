---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 16 (plan 6.3c): 2683fd7c"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 16 of the move to The Elm Architecture

The review covers 2683fd7c. With it, `Kept::update(src, width, limit)` walks from the block before
the change, reuses the blocks before it, and stops at the first part after the change that is an
old block at its shifted place with the same text, state and split state. With a limit of rows it
also stops where a part after the change starts at an old block, and the blocks after that point
are not current (`Kept::stale`). Replaced blocks go to a spare store (`markdown::spare`), and the
model passes the scroll plus two screens as the limit. The walk is correct: with no limit it always
gives the blocks of a new parse, and a tail that it calls current is current. That holds over 4,500
random edit sequences with front matter, title skips, fences with languages, and width changes.
The spare store only returns a block that is equal in text, state and width, and its size stays
bounded. For a normal edit, a key costs less than before. The limit works only when the new split
meets an old block start after the change. A paste, an Enter in a long fence, and an update that
changes two distant places render to the end (D16-1). A fence that is closed under its opener
leaves the tail not current (D16-3). Read mode now keeps model rows that differ from the rows that
it draws (D16-2).

## Scope

Reviewed: the diff of 2683fd7c (`kept.rs`, `change.rs`, `spare.rs`, `split.rs`, `geometry.rs`,
`fit.rs`, `writer.rs`, `perform_files.rs`, the tests in `kept_tests.rs` and
`tests/document_text.rs`). Also reviewed, where 6.3c depends on them: `Parse`, `Fence` and its
equality (6.3b), `render_from`, `read_geometry`, `read_plan`, and the readers of `fit::shown`.
These were checked against DOC-10, DOC-15 to DOC-18 and DOC-26 of `document-edits.md` revision 2,
and BUDGET-1.

Not reviewed: 6.3a and 6.3b themselves (another review covers them), and the later parts 6.3d (a
scroll near the stale tail renders the next blocks, the open renders only the screen, DOC-25) and
6.3e (the view of write mode renders from the model). The findings below do not count their
absence. D16-2 shows a mismatch in read mode that the scroll render of 6.3d does not remove.

Each finding was reproduced with a probe test in a copy of the repository (`probe_*` in
`kept_tests.rs` and `tests/document_text.rs` of the copy). The probes are not in the repository.

Probes that found no defect:

- A property test with 3,000 cases of up to 12 edits on up to 150 lines. Its lines include front
  matter, `# Title`, fences with `rust` and `json`, comments, tables and lists. Widths change
  between edits, and the limit is random or none. After each update, `rows` has one entry per
  source line, and `starts` and `words` have one entry per row. With no stale tail, text, rows,
  words, starts and code rows are those of a new `Kept`. With a stale tail, the rows above it are.
- A second property test with 1,500 cases and dense fences without blank lines, which crosses the
  run of 32 lines.
- The spare store looks up a block by hash, then checks width, `at` and text for equality, so a
  hash collision cannot return another block. `trim` bounds the rows, and the compaction of
  `order` bounds the queue.
- The geometry of a stale tail is consistent: the old blocks lie after the change, so their
  source lines are the current lines at the shifted place. `rows` and `starts` cover every line
  and row, and nothing panics.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| D16-1  | high     | `src/text/markdown/kept.rs:177` | The limit stops the walk only where a part after the change starts at an old block, so a paste, an Enter in a long fence or paragraph, and an update with two distant changes render to the end of the change or of the misaligned run. | DOC-10, BUDGET-1 | fixed |
| D16-2  | medium   | `src/core/app/fit.rs:113` | Read mode now gets a stale tail too, but the read view still draws a whole new render. Cursor, selection, copy, task click and word count of read mode use model rows that differ from the drawn rows. | DOC-2, DOC-4, DOC-17 | fixed |
| D16-3  | medium   | `src/text/markdown/kept.rs:177` | A fence closed under its opener leaves the tail not current: the walk meets an old fenced block at the limit before it reaches the old stale start, whose blocks would match. | DOC-18, DOC-17 | fixed |
| D16-4  | medium   | `src/text/markdown/code.rs:27`, `src/text/markdown/kept.rs:167` | While a fence with a language is open, each key renders every piece up to the limit (42 blocks, 15 to 19 ms in release), because the identity of a piece holds a stamp of all fence lines before it. | DOC-15, DOC-16, BUDGET-1 | fixed |
| D16-5  | low      | `src/text/markdown/kept_tests.rs:254`, `:210`, `tests/document_text.rs:834`, `:853` | Weak tests: the spare test passes with `trim` removed, the property test does not compare rows, words and starts in the current part, and the acceptance tests have a loose bound and do not close the fence. | DOC-26, DOC-10, DOC-18 | fixed |
| D16-6  | low      | `src/text/markdown/kept.rs:110` | `above.or(self.resume(..))` always runs the walk, also when a stale block above the edit and beyond the limit makes its result unused. | - | fixed |
| D16-7  | low      | `docs/zendo/internals/document/document-edits.md:66`, `:76` | The specification still calls both acceptance tests "unit test, not written yet". They are integration tests in `tests/document_text.rs` now. | DOC-10, DOC-18 | fixed |
| D16-8  | low      | `src/text/markdown/kept.rs:150` (at 475f3503) | Found in the fix review. When the first stale block is above the limit, an edit walks from that block and renders every block between it and the limit, including rows above the screen: 1.1 s for 5,000 lines of an open `rust` fence. | DOC-10, DOC-17 | skipped |

### D16-1: the limit needs an old block start after the change

`walk` stops at the limit only in the arm `Some(_) if after && limit...`: an old block must start
at the shifted place of the part, and the part must lie after the changed lines. Every other part
renders, whatever the rows. Probes with limit 100, in release:

- An Enter at the fourth line of a `json` fence of 10,000 lines with no blank line. The fence
  splits every 32 lines from the block start, so the inserted line moves every later boundary by
  one, and no new part starts at an old block until the fence ends. Result: 313 blocks, 348 ms,
  no stale tail. Each later Enter costs the same.
- A paste of 10,000 lines of `rust` code in a fence near the top. The pasted lines are the change,
  and inside the change the walk never stops. Result: 313 blocks, 834 ms. A paste of 500 lines
  takes about 40 ms, five times the budget.
- One update with a fence opened near the top and a changed last line: 1,997 blocks, no stale
  tail. The change spans from the first to the last changed line. Examples: a reload of a file
  that another writer changed in two places, or an undo group.
- A fence opened above a paragraph of 3,000 lines: 95 blocks (2.9 ms with no language). The
  fenced parts of 32 lines do not meet the start of the old paragraph block.

Commit adcc8a2b renders the same in these cases, so this is not a regression. But the commit
intends to establish DOC-10, and the progress note names the paragraph case as a doubt.

Suggested fix: let the walk stop at the limit at any part start, also inside the change. Keep the
rest of the source as blocks that are not current. Old blocks that start at their shifted place
keep their rows. The source lines between those starts become blocks that are not rendered, each
with a row per source line (the not-rendered blocks that 6.3d describes for the open). Add a test
for each of the four cases above.

### D16-2: read mode keeps a stale tail that it does not draw

`fit_document` passes the limit in read mode too. The read view draws `read_rows`, a whole render
of the note, while `fit::shown` gives the model rows to `keep_text_place`, `cursor_map`, the
selection and its copy (`selection.rs:16`, `:198`), the task click (`tasks.rs:12`,
`mouse.rs:254`) and the word count (`fit::words`).

Probe `probe_read_mode_after_an_open_fence`: a note of 10,000 lines in write mode on 50 rows,
```` ``` ```` typed in the fifth row, then Esc and a tick. From row 95, the model rows are prose
(`"paragraph 46"`), and the drawn rows are code (`"  paragraph 46   …"`). The model has 88 code
rows, the view 9,995. With lines that wrap, prose and code wrap differently, so the row counts
differ too, and the cursor and the selection land on other rows than the drawn ones. A reload in
read mode that opens a fence above the screen gives the same result. 6.3d renders the stale
blocks near the screen on a scroll, but not the copy of the whole selection or the word count, and
the view keeps drawing its own rows.

In read mode the limit saves no work, because `read_rows` renders the whole note anyway.

Suggested fix: pass `limit: None` from `fit_document` until the read view draws from the model
(6.4). The first fit in read mode after write mode then renders the tail once. Add the probe as a
test.

### D16-3: a fence closed under its opener leaves the tail not current

Probe `probe_type_in_fence_then_close` (2,000 paragraphs, width 40, limit 100): the probe types
```` ```rust ```` before paragraph 4, then two lines of code, then ```` ``` ```` and a blank line.
Each step renders about 45 blocks, and the close renders one, because the spare store has the
prose blocks. After the close, `stale()` is `Some(101)`, and rows 101 to 104 are still code
(`"  paragraph 48"`) where a new parse gives prose. The rest of the tail is right but is marked
not current. `probe_close_fence_below` (open, then close two paragraphs lower) gives the same.

Cause: the close adds rows, so the old fenced blocks just above the old stale start move to rows at
or after the limit. The walk meets one of them (its state differs) with `w.rows >= l` and stops
with `Stop::Limit`. It never reaches the old stale start, whose prose blocks match the new state.
The acceptance test `a_closed_fence_keeps_the_rows_of_the_tail` deletes the opener instead. The
rows then move up, and the walk reaches the old stale start before the limit. So the test misses
the close of a fence, the case that the specification describes ("When the user closes the fence,
the parse meets a block whose text and state are the ones that it keeps, and stops: the tail is
current again").

Suggested fix: at the limit, if the old stale start is within the margin, go on to it (from the
spare store or by render) instead of stopping, so that `Stop::Same` makes the tail current. Add the
close under the opener to the acceptance test.

### D16-4: each key in an open fence renders to the limit

`Fence` compares `lang`, `file` and `stamp`, and `go_on` folds every body line into the stamp. A
key in a piece of an open fence with a language therefore changes the start state of every later
piece of that fence, and the walk can only stop at the limit. Probe `probe_bench_stale_keystroke`
(300 KB of prose, a `rust` fence opened at line 10, limit 100, release): opening the fence takes 45
blocks and 14 ms. Each later key in the fence takes 42 blocks and 15 to 19 ms. The usual way to
write a fence is to type the opener and then the code, so every key of that code goes over the 8
ms of BUDGET-1. Before this commit the same key rendered the whole tail, so the commit improves the
case but does not reach the budget. Typing prose costs 0.35 ms per key on the same note, against
1.12 ms at adcc8a2b, so `Change::of` per key is no problem.

Suggested fix: compare the carried state of the highlight (`ParseState` and `ScopeStack` of
syntect are `Eq`) in place of the stamp. The walk then stops at the next piece whose start state
did not change, usually the one after the edit, as DOC-15 expects. DOC-16 names "the parse state at
its start" as the identity, and the carried state is that state, so the requirement stays. The
stamp was a decision of 6.3b, so check the change with that part's author.

### D16-5: weak tests

- `the_spare_blocks_stay_within_a_limit` passes with the call of `self.spare.trim` removed (probe:
  the call commented out, the test passes). 300 edits and one resize put about 1,200 rows, within
  the bound of `max(2 × 600, 1,024)`. Make the store exceed the bound without `trim`, for example
  with resizes through several widths of a note of more than 1,024 rows.
- `an_edit_with_a_limit_keeps_the_rest` compares only the text and the code rows of the current
  part. With a limit and no stale tail it does not compare rows, words and starts with a new
  parse. A probe with these checks passes, so no defect hides behind this now. Compare `all(&k)`
  in full when `stale()` is none, and words and starts in the current part.
- `an_open_fence_parses_only_the_visible_part` allows 200 blocks. The screen and the margin are
  about 50 blocks of 2 rows, so four times the work passes the test. Bound it near the limit, for
  example 60.
- `a_closed_fence_keeps_the_rows_of_the_tail` deletes the opener and does not close the fence (see
  D16-3).

### D16-6: the walk of `resume` runs also when its result is not used

`Option::or` evaluates its argument. When a stale block lies above the first changed block and
beyond the limit, `first_block` returns the changed block, `above` is `Some`, and `resume` still
walks from the change with the end state of a stale block. Its result is then dropped. The blocks
that it renders lie in the not-current part, so the result is still right, but the work is lost.
In write mode this needs an edit at model rows beyond the limit. That happens when the model rows
of the stale tail and the rows of the write view differ.

Suggested fix: `above.or_else(|| self.resume(..))`, or a `match` that skips the walk.

### D16-7: the specification does not name the written tests

`document-edits.md` lists both acceptance tests as "unit test, not written yet". This commit
writes the first half of `an_open_fence_parses_only_the_visible_part` and all of
`a_closed_fence_keeps_the_rows_of_the_tail` as integration tests in `tests/document_text.rs`.

Suggested fix: change the references to "integration test in `tests/document_text.rs`", and say
that the second half of the first test comes with 6.3d (a reference-only edit).

### D16-8: an edit walks from a stale block far above the screen

Found in the fix review of 475f3503; 2683fd7c has the same code. `first_block` starts the walk at
the first stale block whenever that block is above the limit, and the limit counts from the top of
the document. In write mode the scroll renders nothing yet, so a user who moves far down past a
stale tail and types renders every block from the stale start to the screen. Those rows above the
screen are not needed (DOC-17). Probe `probe_bench_stale_keystroke` (300 KB, a `rust` fence opened
at line 10, then an edit at line 5,000 with the screen there): the first key takes 1.1 s in
release, and the next keys take 1.8 ms. 6.3d renders on a scroll, so the stale start follows the
screen in steps. A jump (`G`, a search hit, a go to line) followed by an edit still renders the
whole gap.

Suggested fix: take this into the design of 6.3d. A jump makes the blocks between the stale start
and the screen raw (as `keep_tail` does), or the walk starts at the block before the edit, with
the blocks above it kept as not current. The limit is then a window around the screen, not a
count from the top.

## Fix review

Reviewed: 475f3503, the fix of D16-1 to D16-7. D16-4 also has a review of its own in part 15.
The review used a new copy of the repository with the probes of the first review run again, a
property probe extended for the new code, two integration probes for the read cursor after Esc,
and a mutation of each fix against its new tests.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D16-1 | 475f3503 | a critic with a new context that did not write the fix | accepted | At the limit the walk stops at the next part. `keep_tail` keeps an old block whose text and following line match at its shifted place, and the other lines become raw blocks. Probes with limit 100: an Enter in a 10,000-line `json` fence renders 4 blocks (was 313) in 5.4 ms; a paste of 10,000 lines of `rust` renders 3 blocks (was 313) in 9.6 ms. The four new tests fail when the limit again needs an old block start after the change. Remaining case, not a defect of the fix: a pasted prose paragraph with no blank line is one block (DOC-7) and renders whole, 90 ms for 10,000 lines. |
| D16-2 | 475f3503 | same | accepted | `fit_document` passes no limit. The first fit in read mode after write mode renders the stale and raw tail, so the model rows equal the drawn rows. `read_mode_after_an_open_fence_keeps_the_rows_that_it_draws` fails when the limit comes back. Probes: after a resize in write mode (raw tail), 600 lines down, an edit and Esc, the read cursor is on the edited row; after a paste of 3,000 lines and Esc, the model rows equal the drawn rows. |
| D16-3 | 475f3503 | same | accepted | Past the limit, a part that comes from the spare store, or matches an old block, takes no render, so the walk reaches the old stale start. `probe_type_in_fence_then_close` now ends with no stale tail and equals a new parse (close: 1 render). `probe_close_far_below` gives the same. Both new tests fail when the spare store is not read past the limit. |
| D16-4 | 475f3503 | same | accepted | `Fence` is equal by language, flag and carried state (`Carry` derives `Eq`). Its hash comes from the `Debug` text of the state, which has no map, so equal states hash equally. A key in an open `rust` fence on 300 KB renders 1 block in 1.9 ms (was 42 blocks, 15 to 19 ms). Both fence tests fail when a fence with a state never equals another. The cache of pieces belongs to part 15. |
| D16-5 | 475f3503 | same | accepted | The spare test fails without `trim`, and the open-fence bound is 60. The property test compares words, starts and the rows of the lines of the current part, and compares in full when no tail is stale. It also runs two changes per update. |
| D16-6 | 475f3503 | same | accepted | `or_else` alone would leave the old lines of the edit in the blocks, so the walk is needed. Here the first stale block is beyond the limit and the edit is below it, so the walk starts at or past the limit. `Some(0)` therefore behaves like `limit`: the test passes with either. It does fail with the walk of 2683fd7c, which rendered the edited block. With the walk of D16-1 nothing renders, and the edited lines become raw blocks. `Some(0)` can stay as a statement of intent. |
| D16-7 | 475f3503 | same | accepted | The specification names both tests as integration tests in `tests/document_text.rs`, and says that the scroll part of the first comes later. |

Regression checks, all without a failure:

- A property probe of 4,000 cases. It runs up to 12 updates of one or two changes each on up to
  150 lines, with front matter, title, fences with `rust` and `json`, tables, random widths and
  random or no limits. After each update:
  - Each source line has a row. Each row has a start, a word count and a code mark. The source line
    of each start lies at or above its row.
  - With no stale tail: no raw block, and the result equals a new `Kept`.
  - With a stale tail: no raw block above the first stale row, and text, words, starts and code
    rows above it equal a new parse.
  - At the end, an update with a limit past the end makes the whole tail current and equal to a
    new parse, so raw blocks do not stay forever.
- Raw blocks never go to the spare store, never match as `same`, and never count as following
  another block, so a walk always renders them again.
- In read mode no raw block reaches `keep_text_place`, `cursor_map`, the selection, the word count
  or the task click: read mode passes no limit, and the `while` loop of `update` renders each stale
  block when no limit is given.
- The integration probes above. `esc_after_an_edit_keeps_the_place_of_write_mode` and the other
  DOC-4 tests pass.

New finding: D16-8 (low), above. It is not caused by the fix.

## Checks run

On a clean copy of 2683fd7c:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test code_size --test traceability --test user_data_writes`: pass. The new and
  changed files stay within 300 lines (`kept.rs` 275, `kept_tests.rs` 263, `split.rs` 211,
  `fit.rs` 274, `spare.rs` 81, `change.rs` 49). The longest new function, `walk`, has 43 lines.
  Tests live in `*_tests.rs` and name their requirements.
- `cargo test --lib -- markdown editor`: 123 pass. `cargo test --test document_text`: 35 pass.

In the copy with the probes (release): the two property probes pass. `probe_enter_in_a_long_fence`,
`probe_paste`, `probe_two_places`, `probe_open_fence_above_a_long_paragraph`,
`probe_type_in_fence_then_close`, `probe_close_fence_below` and
`probe_read_mode_after_an_open_fence` fail as described. `probe_bench_keystroke` measured 0.35 ms
per key against 1.12 ms at adcc8a2b, and `probe_bench_stale_keystroke` 15 to 19 ms per key in an
open fence.

On a clean copy of 475f3503 (fix review):

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,726 tests pass, 3 skipped. `kept.rs` has 238 lines, `kept_walk.rs` 123,
  `fence.rs` 142, `split.rs` 210 and `fit.rs` 275.
- Probes in release: all probes of the first review pass or show the fixed numbers above.
  `probe_bench_plain` measures 0.37 ms per key of prose on 300 KB. The mutations of each fix make
  its new tests fail, except the change of `Some(0)` to `limit` of D16-6, which behaves the same.


D16-8 skipped: it goes to plan part 6.3d, where the blocks between the first stale block and the screen become raw blocks (critic and author, 2026-12-02).
