---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 12 (plan 6.1 e3, first part): 72ed7ee9"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 12 of the move to The Elm Architecture

The review covers 72ed7ee9. With it, `markdown::blocks` starts a block also at a line that is an
item (`bullet`) or a heading (`heading`), outside a fence and the front matter, so a list with no
blank line is a block for each item, for `Kept` and for `BlockStore`. The review looked for a block
that renders alone differently from the whole document and found none: a split line never joins the
line before it in `join` (`starts_block` holds `bullet` and `heading`, and the quote branch joins
only a `>` line), a table cannot start, continue or end across an item or a heading (each table row
starts with `|`), and fences and the front matter are not split. A wider property test (30,000 cases
over two seeds) found no difference. The findings are in the tests and in the cost of the first
render of write mode.

## Scope

Reviewed: `src/text/markdown/split.rs` (`blocks`), its use in `kept.rs` and `store.rs`, the state
that the renderer keeps across logical lines (`mod.rs`, `blocks.rs`, `table.rs`, `code.rs`,
`starts.rs`), and the tests in `split_tests.rs` and `kept_tests.rs`, against DOC-7, DOC-15, DOC-16
and BUDGET-1.

Not reviewed: the handoff note, and the view code outside `markdown` (`ui/write.rs` was read only
to find the production path of `BlockStore`).

Cases checked against the renderer: tables (`table_at` looks ahead only over `|` rows; an item row
such as `- | a |` is no table row), `code_pieces` (fences and the front matter stay in one block),
`skip_blank` and `title_skipped` (carried in `Parse`), the tags-only line after the title, the
heading that is the title, nested and numbered items, `- [ ]` tasks, `*` and `+` items, an item and
a heading inside a quote (`> - x`, `> # h`: no split), an indented fence, a lazy continuation
line, `<!--` over several lines (no state in the renderer), a setext underline (`===` joins as
prose, `---` is a rule in a later block), hard breaks (`  ` and `\`), and `- - -` and `* * *`
(taken as items by `bullet` in the whole document as well, so the same render).

## Findings

| ID    | Severity | Location                                   | Finding | Requirement | Outcome |
| ----- | -------- | ------------------------------------------ | ------- | ----------- | ------- |
| D12-1 | low      | `src/text/markdown/split.rs:88`            | `render_blocks` puts the starts of each block in without the offset of the block, so it differs from `render_text` where a block after the first has a table; no test compares the starts of read mode. | DOC-16 | fixed |
| D12-2 | low      | `src/text/markdown/kept_tests.rs:11`       | The property test of `Kept` compares it with `render_blocks`, which uses the same split, and the read-mode block test (`split_tests.rs:39`) compares the text only; neither generator has indented items, tasks, `*` or `+` items, `- - -`, `> - x`, `\` breaks or marks. | DOC-7, DOC-16 | fixed |
| D12-3 | low      | `src/text/markdown/split.rs:15`            | The mutation `bullet(raw)` for `bullet(raw.trim_start())` (an indented item starts no block) survives all tests; a nested item can lose its own block with no test failing. | DOC-7, BUDGET-1 | fixed |
| D12-4 | low      | `src/text/markdown/store.rs:19`            | The first render and each new width of write mode render one block for each item: 3,000 items 15 to 25 ms, 300 KB 38 to 47 ms, a resize of 300 KB 44 to 54 ms (release), both above the budget before as well. | BUDGET-1 | skipped |

### D12-1: the starts of `render_blocks` keep the line numbers of the block

Evidence: the wider property test with `starts` in its checks fails at the first case, with the
lines `""`, `"| a | b |"`, `"|---|---|"` at width 13: `render_blocks` gives
`[None, None, Some((0, 0)), Some((1, 0)), None]` and `render_text` gives
`[None, None, Some((1, 0)), Some((2, 0)), None]`. The defect is older (00a5ee9e) and only tests use
`render_blocks`; `Kept::starts` and `render_live_blocks` add the offset and are right.

Suggested fix: map the starts with `+ range.start` as `render_live_blocks` does, and add `starts`
and `code` to `the_blocks_render_as_the_whole_document`.

### D12-2: the oracles of the block tests are weak

Evidence: `kept_tests.rs:11` `whole` calls `render_blocks`, so a split that is wrong for the whole
document (the mutation that also splits at a `>` line) is caught only by the tests in
`split_tests.rs`. `the_blocks_render_as_the_whole_document` compares `text(...)`, not the styled
lines, and not `code`. With a generator of 70 line kinds (the kinds above, `#nospace`, `   # h`,
`10. ten`, `1) x`, `-`, `<!--`, `-->`, `<div>`, `|:-|-:|`, `- #tag`) and random marks, the styled
lines, rows, words, code and starts of `render_blocks`, `render_live_blocks`, `Kept` (after runs of
inserts, deletes and replaces) and `BlockStore` (edits, moves, three widths) are equal to
`render_text` in 20,000 cases (seed `0xc0ffee`) and 10,000 cases (seed 7), except D12-1.

Suggested fix: compare `Kept` with `render_text(.., live = true)` for text, rows, words, starts and
code; compare styled lines in the read-mode block test; widen the generators with the kinds above
and with edits of one line, so that the suffix of `Kept` and the keys of the store are tested.

### D12-3: no test pins the split at an indented item

Evidence: mutants of the new condition, run against the tests of `markdown`, `geometry` and
`write`: without `i > start` (an empty first block), without `heading`, without `bullet`, with a
split at a `>` line, with a split at every line, and with a split at a lazy line are each killed;
`bullet(raw)` in place of `bullet(raw.trim_start())` survives (127 passed). Its render is still
right; only the work of a move in a nested list grows.

Suggested fix: add `"  - a sub item"` and `"   ## indented"` to `each_item_of_a_list_is_a_block`
with their own blocks.

### D12-4: more blocks make the first render of write mode slower

Evidence (release, `cargo test --release`, two runs each, 72ed7ee9 against b60a73ef):

| Case | b60a73ef | 72ed7ee9 |
| ---- | -------- | -------- |
| `Kept::update`, 300 KB list (3,783 lines), first | 39-41 ms | 30-32 ms |
| `Kept::update`, an edit of one item | 32 ms, 1 block | 0.6 ms, 1 block |
| `BlockStore`, line move, 3,000 items | 17-19 ms, 1 block | 2.5-4.7 ms, 2 blocks |
| `BlockStore`, first render, 3,000 items | 15 ms | 25 ms |
| `BlockStore`, first render, 300 KB list | 38-40 ms | 47 ms |
| `BlockStore`, new width, 300 KB list | 44 ms | 53-55 ms |
| `BlockStore`, line move, 300 KB list | 36-41 ms | 8-13 ms |

The edit and the move gain much; the first render and a resize pay a fixed cost for each block
(the `Renderer`, the map of `code_pieces`, the key and the `Rc` of the store). The line move of
300 KB stays above 8 ms because of the linear work of each message (D11-3, open in (e3)).

Suggested fix: in (e3), take the blocks of `raw = None` from `Kept` and render in write mode only
the block of the cursor line, as the plan says for D11-3; until then, skip `code_pieces` for a block
with no fence and no front matter. Record the numbers in the plan with D11-3.

## Fix review

| Finding | Fix      | Critic                                                 | Verdict  | Note |
| ------- | -------- | ------------------------------------------------------ | -------- | ---- |
| D12-1   | 00220b79 | a critic with a new context that did not write the fix | accepted | `render_blocks` adds `range.start` to the line of each start, as `render_live_blocks` does. The mutant that drops the offset fails `the_blocks_render_as_the_whole_document`, which now compares `starts`. |
| D12-2   | 00220b79 | a critic with a new context that did not write the fix | rejected in part | Fixed: `whole` of `kept_tests.rs` is `render_text`, and `k.starts()` is compared with `render_live`, so neither oracle splits; the block test compares styled lines, rows, words, starts and code; both generators have the new line kinds. Against the `Kept` test alone, the mutants that split at a `>` line, at every line, at the line after an item, inside a fence and inside the front matter each fail `the_kept_blocks_follow_each_edit` (and the block, write-mode and store tests). Not fixed: the code rows of `Kept`, which the suggested fix named. The mutant `Kept::code_rows` = all `false` (`kept.rs:119`) survives every test of the library. Change: add `prop_assert_eq!(k.code_rows(), live.code)` to `the_kept_blocks_follow_each_edit`. |
| D12-2   | cef205ee | a critic with a new context that did not write the fix | accepted | `the_kept_blocks_follow_each_edit` now compares `k.code_rows()` with `live.code` of `render_live` after each edit. The mutant `Kept::code_rows` = all `false` (`kept.rs:119`) now fails this test (`right: [false, true]`, "the marks of code") under `cargo test --lib`; no other test of the library fails, except `this_checkout_is_the_zendo_repo` (expected in a copy). |
| D12-3   | 00220b79 | a critic with a new context that did not write the fix | accepted | `each_item_of_a_list_is_a_block` has `"  - nested"` and `"  ## indented"` as blocks of their own. `bullet(raw)` and `heading(raw)` in place of the trimmed line now each fail this test. |
| D12-4   | 00220b79 (the plan only) | a critic with a new context that did not write the fix | accepted | Not fixed. Moved to step (e3) of `.agents/handoffs/tea-architecture-plan.md` ("From review part 12 (D12-4)"), with the numbers. The plan drops the suggested skip of `code_pieces`: the author measured no change. That matches the code, because `code_pieces` of a block with no fence and no front matter is one scan and an empty map. The critic did not measure again. Acceptable now: the cost is a fixed cost for each block on the first render and on a new width; the edit and the move gain more (D12-4 table); both cases were above BUDGET-1 before; and (e3) takes the blocks from `Kept`, where this cost belongs. |

## Checks run

- `cargo clippy --all-targets -- -D warnings` on a copy of 72ed7ee9: no warning.
- `cargo test --test code_size --test traceability --test doc_limits`: pass.
- The wider property tests (four tests, in a copy only): 20,000 cases, seed `0xc0ffee`; 10,000
  cases, seed 7: pass, except the `starts` of `render_blocks` (D12-1).
- Seven mutants of the new condition against `cargo test --lib -- markdown geometry write`: six
  killed, one survived (D12-3).
- A cost test in release on copies of b60a73ef and 72ed7ee9 (D12-4).
- Fix review, in a copy of 00220b79: `cargo clippy --all-targets -- -D warnings`: no warning;
  `cargo test --test code_size --test traceability`: pass; the property tests of `split` and
  `kept` with seed 7: pass. Eight mutants of `split.rs` against
  `cargo test --lib -- markdown geometry write`: each killed (see D12-1 to D12-3 in Fix review).
  One mutant of `kept.rs` against `cargo test --lib`: survived (D12-2). In that run,
  `this_checkout_is_the_zendo_repo` also failed (expected in a copy) and
  `a_busy_lock_skips_the_interval_without_an_error` failed once under load; it passed alone.
- Second fix review of D12-2, in a copy of cef205ee: the tests of `text::markdown::kept`: pass;
  the mutant `Kept::code_rows` = all `false` against `cargo test --lib`: killed by
  `the_kept_blocks_follow_each_edit`; `cargo clippy --all-targets -- -D warnings`: no warning.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D12-4   | A fixed cost for each block on the first render and on a new width of write mode; the edit and the move gain more, and both cases were above BUDGET-1 before. | Step (e3) of `.agents/handoffs/tea-architecture-plan.md`, "From review part 12 (D12-4)" |
