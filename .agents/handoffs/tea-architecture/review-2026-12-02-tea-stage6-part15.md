---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 15 (plan 6.3a, 6.3b): 29b76910, adcc8a2b"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 15 of the move to The Elm Architecture

The review covers 29b76910 (plan 6.3a) and adcc8a2b (plan 6.3b). In 29b76910, write mode of the
note pane keeps the rows of the editor text in the model: `fit_written` uses the key (path,
editor version, width). In adcc8a2b, a code fence is many blocks: `split::blocks` starts a block in
a fence after a blank line and after 32 lines, and `Parse` carries `Fence { lang, file, carry,
stamp }`. The render of pieces is correct. Wide probes found no difference between the pieces and
the whole document. The problems are cost and identity. The pieces of a fence do not use the
highlight cache, so a large fence now costs a full highlight on the UI thread at the first draw
after an open, and twice for each keystroke (D15-1). A fence is identified by a stamp of all its
lines, not by the state of the highlight, so an edit in a fence renders each later piece again
(D15-2).

## Scope

Reviewed: the diffs of 29b76910 and adcc8a2b (`fit.rs`, `highlight.rs`, `blocks.rs`, `code.rs`,
`kept.rs`, `split.rs`, `store.rs`, and the tests in `document_text.rs`, `kept_tests.rs` and
`split_tests.rs`). Also reviewed: the callers and readers on the path (`Document::update`,
`Writer::change_document`, `read::update`, `fit_document`, `keep_text_place`, `read_key`,
`read_geometry`, `Renderer::line`, `render_from`, `table_at`, `starts::add`, `BlockStore::render`,
`Kept::update`, `Msg::DocumentOpened`). The review checked them against plan step 6.3 and
`document-edits.md` revision 2 (DOC-9, DOC-10, DOC-15 to DOC-18, DOC-25, DOC-26), DOC-2, DOC-7
and BUDGET-1.

Not reviewed: the parts that the plan does later: the stop of the parse at the first same block
or at the screen plus the margin (6.3c), the lazy render (6.3d), the view of write mode from the
model, and the memory-limited cache (6.3e).

Each finding was reproduced with a probe in a copy of the repository: unit probes in `markdown`
and `core::editor`, and integration probes `tests/probe_63.rs`, `tests/probe_open.rs` and
`tests/probe_mode.rs`. The probes are not in the repository. The times are release builds on a
shared machine. Only differences of more than 30 % are reported.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| D15-1 | medium   | `src/text/markdown/code.rs:53`, `src/text/highlight.rs:220` | The pieces of a fence with a language are highlighted with no cache. The first draw after the open of a note with a large fence does the full highlight on the UI thread. A keystroke in the fence highlights each later piece twice, once for the model and once for the view. | DOC-9, BUDGET-1 | fixed |
| D15-2 | medium   | `src/text/markdown/code.rs:27`, `:57` | Two fences are equal by a stamp of all the lines before the piece, not by the state of the highlight. An edit in a fence that leaves the state the same still renders each later piece of the fence again. | DOC-15, DOC-16 | fixed |
| D15-3 | low      | `src/core/app/fit.rs:171`, `src/core/editor/geometry.rs:41` | Each keystroke in write mode copies every line, walks every block, and builds a new geometry from every row. This work grows with the size of the document, and no reader uses the write-mode geometry yet. | DOC-7, BUDGET-1 | skipped |
| D15-4 | low      | `src/text/markdown/split.rs:20`, `:26` | The rule "no cut between two table rows" tests only for a leading `\|`. A fence of lines that start with a bar but are not a table stays one block of any length. | DOC-10, DOC-15 | fixed |
| D15-5 | low      | `tests/document_text.rs:751`, `src/text/markdown/split_tests.rs:635` | The new tests check counts and lines only. The 6.3a test does not check that the model rows are the editor text at the write width, but it names DOC-10. The fence property test does not compare words. | DOC-2, DOC-10 | fixed |

### D15-1: the pieces of a fence bypass the highlight cache

Evidence: `Fence::go_on` calls `Carry::pieces`, which parses each piece again and does not read or
fill the `CACHE` of `highlight.rs`. Only `Fence::whole`, for a fence that opens and closes in one
render, uses the cache. Before adcc8a2b, the whole fence was one block, and the second render of
the same text found it in the cache. Probes with a note of 300 KB that is mostly one `rust` fence
(7,700 rows, 1,286 pieces):

- Unit probe: `render_text` of the whole note takes 1.32 s cold and 16 ms from the cache.
  `render_blocks` takes 1.20 s, and 1.15 s again: the pieces never hit the cache.
- Open (`probe_open`): the first `draw` after the document loads takes 23.6 ms on 29b76910 and
  1.125 s on adcc8a2b. Before, the runtime built `Kept` and filled the global cache, so the whole
  render of the read view hit it. Now the read view does the full highlight on the UI thread.
- Write mode (`probe_63`), a keystroke at the top of the fence, mean of 50: 1.14 s on c1585e9e,
  1.23 s on 29b76910, 2.73 s on adcc8a2b. `fit_written` (model) and the view (`BlockStore`) each
  highlight all 1,286 pieces. Before, the second highlight of the same text came from the cache.

6.3c bounds the parse of the model, and 6.4 takes the styles from the model, so later parts
reduce this cost. But these commits make it larger, and the open regression is on the UI thread.

Suggested fix: cache the highlight of a piece, shared by threads like `CACHE`. The key is the
syntax, the identity of the fence state at the start (see D15-2) and the hash of the lines. The
value is the rows and the `Carry` after them. Until 6.4, also let the read view render a fence
through the same pieces, or let the open fill the cache of the whole fence, so that the first draw
finds it.

### D15-2: the identity of a fence is its history, not the state of the highlight

Evidence: `Fence` is equal by `(lang, file, stamp)`, and `go_on` sets `stamp = stamp((self.stamp,
body))`. So two pieces are the same only when every line of the fence before them is the same.
DOC-16 defines the identity as the text and the parse state at the start of the block. syntect
5.3 derives `Eq` for `ParseState` and `ScopeStack`, so the code can compare the state itself.
Probe `probe_same_state_renders_rest_of_fence`: a `rust` fence of four pieces, with the edit `let
a = 1;` → `let ab = 1;` in the first piece. The `Carry` after the first piece is equal before and
after the edit (`Debug` text equal), yet `Kept::update` renders 4 blocks instead of 1. In a long
fence each keystroke makes all later pieces different. With 6.3c, every keystroke marks the whole
rest of the fence as not current. DOC-18 then never stops inside a fence, and a scroll after an
edit renders the tail again (DOC-25).

Suggested fix: compare `Fence` by `(lang, file, ParseState, ScopeStack)`. Hash it by `(lang,
file)` and a digest of the state, for example the scopes of the `ScopeStack` and the `Debug` text
of the `ParseState`, computed once per piece. Keep the digest complete: `BlockStore` uses the
`u64` stamp of `Parse` as the whole key, so a partial hash would merge two different states there.
The test `a_piece_of_a_fence_carries_the_fence_above_it` asserts the stamp behavior (`assert_ne!`
for each later piece). It must change with this fix to an edit that changes the state, such as an
open comment.

### D15-3: the keystroke work of write mode grows with the document

Evidence: `fit_written` copies every editor line into a new `Vec<(String, Mark)>`.
`Kept::update` runs `blocks()` over all lines and compares the prefix and the suffix of all
blocks. `Document::update` then builds a new `Geometry` from all blocks: `kept.text()` clones each
row string, and `rows`, `words`, `starts` and `code` are rebuilt. Unit probe
`probe_fit_written_cost`: a note of 300 KB (11,060 lines, 7,373 rows), one char typed per step,
mean of 200. The copy takes 0.32 ms, and `Document::update` takes 1.42 ms, while only one block
renders. In the integration probe, a keystroke in a prose note of 300 KB took 13.4 ms on c1585e9e
and 16.6 to 17.6 ms on 29b76910 and adcc8a2b. That run is noisy, but the direction agrees. No
reader uses the write-mode geometry yet: the view renders its own rows through `BlockStore`, so
each changed block also renders twice. The 6.3c stop bounds the render, but not the copy, the walk
of `blocks()` and the rebuild of the geometry.

Suggested fix: give `Kept::update` the lines by reference (the editor lines with no mark, with no
copy). Keep the geometry in parts per block, or build it only for the rows that a reader asks
for. Make the 6.3c walk start at the changed line, not at the first block.

### D15-4: a run of bar lines in a fence is never cut

Evidence: `blocks` does not cut where `row(i - 1) && row(i)`, and `row` is only "starts with
`|`". `table_at` draws a table only for a header row with a separator row after it, so a run of
bar lines without a separator is code that can be cut safely. Probe `probe_bar_lines_in_fence`: a
`sh` fence of 2,000 lines `| grep xN` gives one block of 2,001 lines. The 32-line bound, and the
stop of 6.3c at the screen plus the margin, do not apply to it. A real table must stay one block,
because its column widths come from all its rows.

Suggested fix: hold the cut only inside a table that `table_at` sees. Track in `blocks` whether
the run started with a header row and a separator row, and cut a bar run that is not a table like
other code lines.

### D15-5: weak spots of the new tests

- `write_mode_keeps_the_rows_in_the_model` fails without 29b76910: on c1585e9e a keystroke renders
  0 blocks. But it checks only render counts. It does not check that the model rows are the editor
  text at the write width, for example that the typed `x` is in the geometry, or that a resize in
  write mode renders again. A `fit_written` with a wrong width or a stale key passes it. The test
  and the doc comment of `fit_written` name DOC-10, which the commit does not implement. When
  `document-edits.md` becomes `implemented`, the traceability check will count DOC-10 as tested.
- `the_pieces_of_long_fences_render_as_the_whole` compares `lines`, `rows` and `code`, but not
  `words`. In write mode it compares only `lines` and `starts`. Its alphabet has no indented
  fence, no fence of four backticks, no fence with an unknown language, and no front matter. A
  wider probe passed with no difference (3,000 cases each: runs of 20 to 80 lines with no blank,
  these fence kinds, a fence in a quote or an item, tables, titles and tags; `render_blocks`,
  `render_live_blocks` with the cursor line, `Kept` after single-line edits, and `BlockStore`;
  lines, rows, words, starts and code). So this is a gap in coverage, not a defect.

Suggested fix: in the 6.3a test, assert that `document().geometry()` has the text of
`render_live` of the editor lines at the write width with no cursor line. Name only DOC-2 and
DOC-7. Add `words` and the write-mode `rows`, `words` and `code` to the fence property test, and
add the missing fence kinds to `fence_line`.

## Checked with no finding

- Render of pieces against the whole: indented fences, fences of four backticks, `~~~` (no fence
  in zendo, in both paths), a fence in a quote or an item (no fence, in both paths), a fence with
  an unknown language and with `rs file`, front matter that holds a fence line, tables in fences,
  a fence whose closing line comes right after 32 lines of code, with and without a language
  (probe `probe_close_after_32`: the closing line starts a block in the fence state), the
  title skip, `skip_blank`, the cursor line of write mode, the `starts` and `code` marks, and word
  counts.
- A fence with no colors has stamp 0. The languages are fixed for the process: `ENGINE` is a
  `OnceLock`, and a second `init` does nothing. So a fence with no colors cannot get colors later
  while its pieces stay equal. The `file` flag in `Eq` is redundant, because the stamp of the head
  holds it, but it does no harm.
- `Send`: `Kept` crosses threads in `Msg::DocumentOpened`. `Arc<Fence>` holds `ParseState` and
  `ScopeStack`, which are `Send + Sync`, and the crate builds.
- The switch of mode (`probe_mode`, `probe_63`): entering and leaving write mode render 0 blocks,
  because the read and the write width are equal. The read cursor after `Esc` is the same on
  c1585e9e and adcc8a2b.
- The rules of AGENTS.md: the files have at most 300 lines (`fit.rs` 265, `highlight.rs` 262,
  `split.rs` 175, `code.rs` 101), and `render_from` has 61 lines. The tests are in `*_tests.rs`
  and name requirement IDs.

## Checks run

On a copy at adcc8a2b, with no probe: `cargo clippy --all-targets -- -D warnings` passed.
`cargo test --test code_size --test traceability --test doc_limits --test user_data_writes --test
external_programs` passed. `cargo test --lib text::markdown` passed (42 tests). The probes: the
render probes `probe_pieces_render_as_whole`, `probe_kept_follows_edits` and
`probe_kept_follows_small_edits` pass (3,000 cases each). `probe_same_state_renders_rest_of_fence`
(D15-2) and `probe_bar_lines_in_fence` (D15-4) fail. The cost probes are measurements (D15-1,
D15-3) on c1585e9e, 29b76910 and adcc8a2b.

## Fix review

The fixes are in 475f3503. A critic with a new context, the author of the findings, reviewed
them on a copy at 475f3503. The probes of the review were run again on the new API, and the
cost probes were measured in release. A mutation of each fix showed whether its new test fails
without it.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D15-1 | 475f3503 | a critic with a new context that did not write the fix | accepted | Shared piece cache in `fence.rs`. On the 300 KB rust note, the first draw after the open takes 28.9 ms (it was 1.125 s), and a key at the top of the fence takes 14.6 ms (it was 2.73 s), 16.7 ms with a draw. `render_blocks` after `render_text` takes 18.6 ms, at another width 14.9 ms, and on another thread 22.8 ms with 0 lines parsed. With the cache read turned off, `the_pieces_of_a_fence_come_from_a_cache` fails. |
| D15-2 | 475f3503 | a critic with a new context that did not write the fix | accepted | `Fence` is equal by `(lang, file, carry)` and hashed from the `Debug` text of the state. The probe renders 1 block (it was 4). The hash costs about 1.1 µs per piece (354 bytes of `Debug` text), and it runs only on a cache miss: a highlight of 5 lines takes about 540 µs. Equal states render the same: the highlight goes on only from the state and the lines, and the derived `Debug` names each field. |
| D15-3 | - | a critic with a new context that did not write the fix | skipped, accepted | The skip to 6.3e is accepted, but the 6.3e entry of the plan names only the view ("no hash of each line, no walk of each block on a key"). Name D15-3 there for the model too: the copy of the lines in `fit_written`, the walk of `blocks()`, and the rebuild of the geometry in `Document::update`. A key in the 300 KB prose note takes 15.9 ms now (13.4 ms before 29b76910). |
| D15-4 | 475f3503 | a critic with a new context that did not write the fix | accepted | `Cuts` in `fence.rs`. The probe now cuts 2,000 bar lines each 32 lines. A new probe passed: a table header at lines 25 to 39 of a block, with 0 to 2 bar lines above it, at widths 20 and 40, pieces equal to the whole. With the old rule (`self.bar && bar`), `bar_lines_that_are_no_table_are_cut_in_a_fence` and `a_long_fence_is_a_block_each_32_lines` fail. |
| D15-5 | 475f3503 | a critic with a new context that did not write the fix | rejected (one point) | The fence property test now compares words, rows and code, and has the new fence kinds. The 6.3a test names DOC-2 and DOC-7 and compares the model rows with a new parse. It fails for a stale key and for a narrower model width (-1, -5), but passes for a wider one (+3, +10): no paragraph line is longer than the write width (57 chars). Fix: lines longer than the width, and compare the rows up to the screen height. With 2-row paragraphs, the 60 rows of the resize check reach past the limit of rows and the test fails without a mutation. |

Second review, of 3021bd74 (release, on a copy):

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D15-3 | - (plan entry 6.3e) | a critic with a new context that did not write the fix | skipped, accepted | The 6.3e entry now names D15-3 with the work of the model: the copy of the lines in `fit_written`, the walk of `blocks()` and `Change::of`, and the geometry of all rows, with the timings. The condition of the first review is met. |
| D15-5 | 3021bd74 | a critic with a new context that did not write the fix | rejected (one point) | `write_mode_keeps_the_rows_in_the_model` now fails for a stale key and for a model width of +1, +2, +3, +10, -3 and -5. It passes for -1 and -2, and -1 failed it before this commit. The 30 compared rows are paragraphs 0 to 9, which all have the same shape: a one-digit number and the same repeated words. So a cut one or two columns earlier falls in the same space. Fix, checked on the copy: vary the length per paragraph, `format!("paragraph {i}{} {}\n\n", "x".repeat(i % 7), "words enough to wrap ".repeat(6))`. The test then passes with no mutation and fails for -1, -2, +1, +3 and -5. |

With this, each finding of part 15 has an accepted fix or an accepted skip except D15-5, which
needs the one-line change of the test text above.

Checks of 475f3503 (release, on a copy):

- The render probes passed, 3,000 cases each, with the new fence kinds and runs of bar lines,
  table rows and separators:
  - `probe_pieces_render_as_whole`: each render twice, so that the second one reads the cache.
  - `probe_kept_follows_small_edits`: `Kept` and `BlockStore`, with words.
  - `probe_close_after_32` and `probe_table_at_cut`.
- Mutations: `Fence::eq` never equal for a fence with colors makes three tests fail:
  `an_edit_that_keeps_the_state_of_a_fence_renders_one_block`,
  `a_key_in_a_long_fence_renders_one_or_two_blocks` and
  `a_piece_of_a_fence_carries_the_fence_above_it`. A hash with no state fails only
  `a_piece_of_a_fence_carries_the_fence_above_it`; the property tests with a `BlockStore` do not
  catch it.
- `cargo clippy --all-targets -- -D warnings` passed, and so did `code_size`, `traceability`,
  `doc_limits` and `document_text` (36 tests).
- `cargo test --lib` passed five times in one process. One unrelated test failed twice:
  `setup::sync::tests::index_lock_shows_after_three_failures_and_then_clears`.
- `the_pieces_of_a_fence_come_from_a_cache` uses the cache of the process, which empties above
  100,000 lines. Under `cargo test`, another test could empty it between the two renders. It did
  not fail in five runs, and nextest runs each test in its own process.


D15-5, third round (c080e66f): the line that the critic proposed and tried on a copy (the first word of each paragraph has another length); a model width of -2, -1, +1 or +2 fails the test. D15-3 skipped to plan part 6.3e, accepted by the critic.
