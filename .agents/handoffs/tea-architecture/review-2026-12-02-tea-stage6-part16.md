---
status: "draft"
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
| D16-1  | high     | `src/text/markdown/kept.rs:177` | The limit stops the walk only where a part after the change starts at an old block, so a paste, an Enter in a long fence or paragraph, and an update with two distant changes render to the end of the change or of the misaligned run. | DOC-10, BUDGET-1 | |
| D16-2  | medium   | `src/core/app/fit.rs:113` | Read mode now gets a stale tail too, but the read view still draws a whole new render. Cursor, selection, copy, task click and word count of read mode use model rows that differ from the drawn rows. | DOC-2, DOC-4, DOC-17 | |
| D16-3  | medium   | `src/text/markdown/kept.rs:177` | A fence closed under its opener leaves the tail not current: the walk meets an old fenced block at the limit before it reaches the old stale start, whose blocks would match. | DOC-18, DOC-17 | |
| D16-4  | medium   | `src/text/markdown/code.rs:27`, `src/text/markdown/kept.rs:167` | While a fence with a language is open, each key renders every piece up to the limit (42 blocks, 15 to 19 ms in release), because the identity of a piece holds a stamp of all fence lines before it. | DOC-15, DOC-16, BUDGET-1 | |
| D16-5  | low      | `src/text/markdown/kept_tests.rs:254`, `:210`, `tests/document_text.rs:834`, `:853` | Weak tests: the spare test passes with `trim` removed, the property test does not compare rows, words and starts in the current part, and the acceptance tests have a loose bound and do not close the fence. | DOC-26, DOC-10, DOC-18 | |
| D16-6  | low      | `src/text/markdown/kept.rs:110` | `above.or(self.resume(..))` always runs the walk, also when a stale block above the edit and beyond the limit makes its result unused. | - | |
| D16-7  | low      | `docs/zendo/internals/document/document-edits.md:66`, `:76` | The specification still calls both acceptance tests "unit test, not written yet". They are integration tests in `tests/document_text.rs` now. | DOC-10, DOC-18 | |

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

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |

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
