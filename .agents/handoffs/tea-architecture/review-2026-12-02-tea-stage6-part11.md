---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 11 (plan 6.1 e2, first part): 289e91ba, and its fix 6278dc2f"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 11 of the move to The Elm Architecture

The review covers 289e91ba. With it, write mode puts its rows together block by block
(`markdown::render_live_blocks`), each block from its parse state and with the cursor line as source
in its block; `ui::write::write_shown` keeps each block in the cache of the view under
`(part, at, raw, w, t)` with the weight 1; `write_rows::spans` makes the chars of each line once.
The blocks put together are the whole render: a property test with a wider generator (20,000
cases, styled lines, words, all themes and `on_float`) found no difference, and the `spans` change
gives the same output. The defects are in the cache: the weight 1 lets the memory grow by a whole
render for each cursor line of a note with one large block, the count limit of a generation makes
every block render again in each frame above about 2,048 blocks, and no test pins the key of the
cache. A 300 KB note still takes about 10 ms per message in a release build with every block in
the cache.

## Scope

Reviewed: `src/text/markdown/split.rs` (`render_live_blocks`, `render_block`, `Parse`),
`src/core/ui/write.rs` (`write_shown`), `src/core/ui/memo.rs` (`made`, and the bounds that the new
entries meet), `src/core/app/write_rows.rs` (`spans`), and the three new tests. Measured against
6e45826d in debug and release builds on notes of 60 KB to 300 KB.

Not reviewed: the head of write mode (`write_head`, `title_line`), which the commit does not change.

## Findings

| ID    | Severity | Location                            | Finding                                                                                                                                                                              | Requirement      | Outcome |
| ----- | -------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------- | ------- |
| D11-1 | high     | `src/core/ui/write.rs:129`          | The weight 1 per block keeps a whole render for each cursor line of a note with one large block: 3.2 GB after 1,500 line moves on a 100 KB list, growing; 6e45826d stops at 0.87 GB. | -                | fixed   |
| D11-2 | medium   | `src/core/ui/memo.rs:12`            | Above about 2,048 blocks the generations of the cache thrash: each message renders every block again and pushes every other result out of the cache.                                 | DOC-7, BUDGET-1  | fixed   |
| D11-3 | medium   | `src/core/ui/write.rs:120`          | With every block in the cache, a message still does work in the size of the document: about 10 ms in a release build on a 300 KB note, above the 8 ms of BUDGET-1.                   | BUDGET-1, DOC-7  | skipped |
| D11-4 | medium   | `tests/document_text.rs:557`        | No test pins the key of the block cache: without `raw`, `at`, `w` or `t` in the key, or without the cache, all tests pass; without `raw` the old cursor line stays as source.          | NOTE-31, DOC-7   | fixed   |
| D11-5 | low      | `src/text/markdown/split_tests.rs:48` | The property test compares the text, the rows, the starts and the code marks, not the styles and the words: write mode with no words passes all tests.                               | NOTE-31          | fixed   |

### D11-1: a whole render for each cursor line

A block is a range of lines between blank lines, so a list, a table, a log, a long code fence or an
unclosed fence with no blank line is one block. The key holds `raw`, the cursor line in the block,
so each line move in such a note makes a new entry with the render of the whole note, and the
weight 1 keeps it in the generation: a generation ends only after 2,048 entries, and the old one
holds 2,048 more. The heavy path of the cache (`HEAVY`, `HEAVY_KEPT`), which bounds the whole render
of `write-rows`, never applies to a block. Measured (release, 100 KB list of 2,000 lines, a line
move and a frame each step): RSS +0.55 GB after 250 moves, +1.08 GB after 500, +2.14 GB after
1,000, +3.20 GB after 1,500, about 2.1 MB per move; the bound is about 4,096 entries, about 8.7 GB
for this note and about 25 GB for a 300 KB one. At 6e45826d the same run stops at +0.87 GB (the
512 entries of `markdown::cached`).

Suggested fix: give a block the weight of its text in bytes, so that a large block takes the heavy
path, and keep the cursor variant out of the cache: render the block of the cursor line with
`raw` each time (one block for a message) and keep only the blocks with `raw = None`, which are
the blocks of read mode (e1). A test: many line moves in a one-block note keep the cache within its
weight (for example, a count of the entries of `write-block` that stays below a bound).

### D11-2: the cache thrashes above about 2,048 blocks

`memo` holds 2,048 entries in a generation (`GENERATION`) and drops the old generation when the new
one is full. `render_live_blocks` asks for every block in each message in the same order; when the
blocks of the note, with the other results of the frame, are more than a generation, the new
generation fills before the end and the old one, with the blocks not yet asked, goes. Measured
(release, 60-byte paragraphs, the blocks that one line move renders): 1,987 blocks: 1; 2,069: 40;
2,233: 187; 4,200: 4,200. A 300 KB note of 60-byte paragraphs (about 4,800 blocks) takes 60 ms per
line move in release and 473 ms in debug (6e45826d: 81 ms and 714 ms; the gain is the `spans`
fix). Each of those frames also pushes every other result of the cache out (the chat, the file
tree, the delta), so they render again too. The other kinds of the frame share the generation, so
in the app the cliff comes below 2,048 blocks. The weight in bytes of D11-1 alone moves the cliff
lower (256 KB of text in a generation).

Suggested fix: keep the blocks of write mode out of the shared generations: in a store of the
open document that keeps the blocks of the last render and replaces them with the blocks of the
new one (bounded by the document), or take the blocks with `raw = None` from `Kept` and render only
the block of the cursor line (see the route below). A test: a line move in a note of more than
2,048 blocks renders at most two blocks.

### D11-3: the work of a message is still in the size of the document

With every block in the cache, `write_shown` still clones every source line into `src`, splits the
document into blocks, hashes each block, clones every styled row of every block into the new
`Rendered`, and makes `RowSpan`s for every row with a `Vec` of `((line, char), char)` for each
char (24 bytes for each char of the note). Measured with timers in a copy (release, 300 KB note,
1,970 blocks of 150 bytes, a line move): the put-together 3.0 ms, `row_spans` 3.7 ms, the whole
message with its frame 10.3 ms (6e45826d: 88 ms); a typed char 10.2 ms (89.9 ms); debug: 65 ms
(1,136 ms). The author's figure (45 ms, debug, 313 KB) agrees. A resize renders every block, as it
must: 46 ms release, 320 ms debug (98 ms and 1,143 ms before). A paste of 400 paragraphs into the
same note: 42 ms release (106 ms before). BUDGET-1 gives the whole cycle 8 ms; the cost grows
linearly with the note: 1.6 ms at 60 KB, 4.6 ms at 120 KB, 10 ms at 300 KB.

Suggested fix: in (e3), keep the rows and the spans of each block with the block, and splice the
changed blocks into the rows of the document in place of a new copy of all rows; make the spans of
a row when a row needs them (the cursor row, the visible rows, a selection), not for the whole
note in each message.

### D11-4: no test pins the key of the block cache

Mutations of the closure in `write_shown` (`src/core/ui/write.rs:129`), each with the full
`cargo nextest run`: no cache (`Rc::new(render_block(..))`), a key without `raw`, without `at`,
without `t`, and without `w`: all pass (1,671 of 1,672, the one failure being
`this_checkout_is_the_zendo_repo` of the copy). `a_line_move_in_write_mode_renders_two_blocks`
asserts `made <= 4`, which holds with 0 when nothing is cached. The property test of `split.rs`
uses its own closure with no cache. Each of the key mutations is a visible defect: without `raw`,
a move to another line of the same block finds the block with the old cursor line as source;
without `at`, a heading with the text of the title, or a block after a deleted title, takes the
render of another parse state; without `t`, a change of the theme or the float (`on_float`) keeps
old colors; without `w`, a resize keeps the old wrap.

Suggested fix: move the closure into a named function of `ui::write` and test it: a property test
that renders many generated documents, widths, themes (with `on_float`) and cursor lines through
one shared cache and compares each result with `render_text`; an app test that moves the cursor
within one block and checks that only the new cursor line shows as source; and in
`a_line_move_in_write_mode_renders_two_blocks`, assert that a move renders at least one block and
that a frame with no change renders none.

### D11-5: the property test leaves out the styles and the words

`write_mode_by_blocks_is_write_mode_of_the_whole` compares `text(&parts)`, `rows`, `starts` and
`code`. A mutation that drops `out.words.extend(..)` in `render_live_blocks` passes every test,
while the word count and the over-limit mark of write mode (`write_plan`) read `r.words`. The
generator also has no line of spaces, no task, no wide char and no inline markup over two lines. A
run in a copy with those lines, `lines` (styled) and `words` compared, all four themes and
`on_float`, 20,000 cases, passed: no defect today.

Suggested fix: compare `&parts.lines` and `&parts.words` with the whole, and add those kinds of
lines to `line()`.

## Assessment of the route

The blocks put together equal the whole render: `Parse` carries all state that crosses a block
(the fence never does, as `blocks` does not split a fence or the front matter), the raw line maps
into its block, a blank cursor line belongs to the block before it and does not change the blocks,
a table and a fence with the cursor stay in one block, and the title is skipped by the state as in
the whole (`raw = None` on the title). A block with the same text and parse state at another place
renders the same, so a shared entry is correct; a block result holds no absolute place.

The route is sound as a step for the cost of a line move below the cliff of D11-2, but it is not a
step toward DOC-2: the geometry of write mode stays a result of the view cache, which by its own
contract is no state of the application, and the view makes it again for each message. DOC-7 holds
only below about 2,048 blocks (D11-2), and every message still does work in the size of the
document (D11-3). It also builds a second set of blocks beside `Kept`, with its own bounds. The
reason given, that the view needs styled rows, holds for read mode too, where (e1) showed that the
live rows with no source line are the rows of read mode. For (e3) this means: take the blocks with
`raw = None` from the geometry of the model (`Kept`), render only the block of the cursor line with
`raw`, splice its rows and spans in, and drop the `write-block` entries from the shared cache; that
removes D11-1 and D11-2 and is the place to fix D11-3.

## Fix review

| Finding | Fix      | Critic                                                     | Verdict  | Note |
| ------- | -------- | ---------------------------------------------------------- | -------- | ---- |
| D11-1   | 6278dc2f | a critic with a new context that did not write the fix     | accepted | `BlockStore` keeps only the blocks of the last render, so the blocks of write mode are bounded by the document as it shows. The probe of the finding (release, 100 KB list of 2,000 lines, a line move and a frame each step): RSS +17 MB after 250, 500, 1,000 and 1,500 moves, flat (289e91ba: +0.55, +1.08, +2.14, +3.21 GB). The store keeps the blocks of its last render after write mode ends or the float closes, until its next render: at most one document for each store, acceptable. |
| D11-2   | 6278dc2f | a critic with a new context that did not write the fix     | accepted | The blocks no longer share the generations of `memo`. Blocks rendered by one line move (release, 60-byte paragraphs): 1 at 1,987, 2,069, 2,233 and 4,200 blocks (289e91ba: 1, 23, 187, 4,201). A 300 KB note of 4,800 blocks: a line move 14 to 15 ms and a typed char 14 to 16 ms (289e91ba: 44 to 52 ms and 46 to 50 ms). No mix of stores: `fit::draw` takes the float out while it draws the screen behind, so the pane uses store 0 and the float store 1 in one frame; a typed char in the float renders 1 block, the pane behind 0, and a move in the pane after the float closes 1. A memo hit of `write-rows` leaves the store as it is; the key of the store holds every input of `render_block`, so an older store gives the right result. The cost: after a round trip that is a hit of `write-rows` (a resize 90 -> 70 -> 90, a theme preview and back), the next message renders every block again (1,001 of 1,001 in a probe, then 2), one full render as a resize costs; see Follow-up. |
| D11-3   | 6278dc2f (the plan only) | a critic with a new context that did not write the fix | accepted | Not fixed; moved to step (e3) of `.agents/handoffs/tea-architecture-plan.md` ("Open for (e3), from review part 11"), as the finding suggested. Acceptable now: the commit does not make the cost worse (release, 300 KB note of 1,970 blocks of 150 bytes: a line move 11 to 12 ms, a typed char 12 ms, a resize to a new width 38 ms; 289e91ba: 11 ms, 11 to 12 ms, 35 ms; 6e45826d: 88 ms for a move), it is the next step of the plan, and the fix belongs to the geometry of the model that (e3) builds. |
| D11-4   | 6278dc2f | a critic with a new context that did not write the fix     | accepted | Mutations of the key and of the store, each with the full `cargo nextest run`, all killed: no `raw` (`a_store_renders_only_the_blocks_that_change`, `a_line_move_in_write_mode_renders_two_blocks`), no `at` and no theme (`a_store_keys_its_blocks_by_state_and_theme`), no width and keep all blocks (`a_store_of_blocks_follows_edits_moves_widths_and_themes`), keep no block (`a_store_renders_only_the_blocks_that_change`, `a_line_move_in_write_mode_renders_two_blocks`). The app test now asserts at least one block for two moves and none for a tick. The generator of the store test has two themes and no `on_float`; the theme is hashed whole, so no mutation of the key is missed by it. |
| D11-5   | 6278dc2f | a critic with a new context that did not write the fix     | accepted | The store test compares the styled lines and the words with the whole, and `the_blocks_render_as_the_whole_document` the words. The mutation that drops `out.words.extend(..)` in `render_live_blocks` is now killed by `a_store_of_blocks_follows_edits_moves_widths_and_themes`. `line()` still has no line of spaces, no task, no wide char and no inline markup over two lines; the wider run of this review found no defect with them, so the gap is in the strength of the test only; see Follow-up. |

## Checks run

- In a copy of 289e91ba: `cargo clippy --all-targets -- -D warnings`: clean.
  `cargo nextest run --no-fail-fast`: 1,672 tests, 1,671 passed, 1 failed
  (`setup::doctor::tests::this_checkout_is_the_zendo_repo`, expected in a copy); `cargo test --doc`:
  ok.
- A property test with a wider generator (lines of spaces, tabs, tasks, `~~~`, indented fences,
  comments over lines, reference links, wide chars, emoji, inline markup over two lines), styled
  lines and words compared, all themes and `on_float`, 20,000 cases: passed.
- Mutations of `write_shown` and `render_live_blocks`, each with the full suite: see D11-4 and
  D11-5. Killed by `write_mode_by_blocks_is_write_mode_of_the_whole`: no carry of the parse state,
  starts with no offset, `raw` with no offset, rows with no offset.
- Timings: an ignored test in copies of 289e91ba and 6e45826d (a key and a frame on a 120x40 test
  terminal, median of 7), release and debug, notes of 60 KB to 300 KB; the memory of D11-1 from
  `VmRSS`; the counts of renders from `ui::made`.
- Fix review, in copies of 6278dc2f and 289e91ba: `cargo clippy --all-targets -- -D warnings`:
  clean; `cargo nextest run --no-fail-fast`: 1,675 tests, 1,674 passed, 1 failed
  (`this_checkout_is_the_zendo_repo`, expected in a copy); `cargo test --doc`: ok. Seven
  mutations, each with the full suite: see D11-4 and D11-5 in Fix review (one run of the no-width
  mutant also had a SIGSEGV of `agent_env_reaches_every_agent`, which passed three times alone and
  does not touch the store). Probes in release, one at a time with no other load: the memory, the
  blocks of a line move above 2,048 blocks, a line move, a typed char and a resize to a new width
  (120x40 test terminal, median of 7), a typed char in the float with the pane behind in write
  mode, and a resize round trip; the counts from `ui::write_blocks_made` and `ui::made`.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D11-3   | The linear work of each message (the copy of all source lines and all rows, the hash of every block, the spans of every row) goes away only when the rows and spans of each block are spliced in place, which is step (e3). (e3) shall also cover a note with no blank line: a 100 KB list is one block, and each line move renders it whole (13 to 20 ms in release, at 289e91ba too). | `.agents/handoffs/tea-architecture-plan.md`, step (e3), "Open for (e3), from review part 11" |
| D11-2, D11-5 (residuals, fixed) | After a round trip that is a hit of `write-rows` (a resize there and back, a theme preview and back), the next message renders every block again; the generator of the property tests lacks lines of spaces, tasks, wide chars and inline markup over two lines. Both go with the store when (e3) takes the blocks from `Kept`. | the same step (e3) |
