# Critic review 3 of #278 step 1b (a1b37d9c)

Reviewed: `git show a1b37d9c` on `refactor/large-module-move`, against N1 and N2 of
`critic-278-2.md`. Only read-only git was used in the worktree; nothing was built. I read
`src/core/large/draw.rs`, `owner.rs` (`rows`, `rows_cut`), `steps.rs` (`write`), `editing.rs`
(`edit`, `moved`), `owner_save.rs` (`saved`), `text/windows/look.rs` and `edits.rs` (where line text
comes from), `ui/read_large.rs` (`draw`, `row_line`, `caret_line`, `cut`), and the source of
`unicode-width` 0.2.3. The log `/tmp/s4-check-278c.log` shows clippy, 4940 of 4940 tests (the two
named tests among them), the doc tests, and the format check with and without `--base f1ad49d9` all
passing. The commit message passes `.githooks/commit-msg`. Its header is 72 chars, at the limit. It
has no `Co-Authored-By` line and names no tool. No snapshot and no baseline changed.

## Verdict: ACCEPT

N1 and N2 are fixed. The screen stays the same in every case that real text can produce. It differs
only for lines made mostly of zero-width chars (more than three per column), which is a stated
design limit. All new findings are low. F1 is a defect in `caret_line` that was there before this
commit (it is on `main` since b87e748f). This commit did not cause it, but the "Defects that the
agent finds" rule applies to it.

## Round-2 findings

| # | Outcome | Evidence |
| - | ------- | -------- |
| N1 | fixed | `taken` checks that the outs of a step have no `Out::Flash`. `LargeDocs::write` reports every refused edit as `Err(why) => vec![Out::Flash(why.into())]` (`steps.rs:54`): `SAVING`, `NOT_YET`, `CONFLICT` and `CUT` all go there. `Ok` gives only the reads of `show`, so checking for no `Flash` is right, and `is_empty` would be wrong. Both `z` and `y` are checked, so a refused `y` during the save now fails the test. |
| N2 | fixed | Each row copies at most `4 × width` chars, cut at char boundaries (`chars` uses `char_indices`, so a multi-byte char is never split). For the caret line in write mode, `Draw::around` holds `span` chars before the caret and `span + 1` from it, and `caret` is the caret's index in `around`. The index is right in every case: if `col ≤ n`, `min(col, span)`; if `col > n`, `min(n, span)`, which is past the end of `around`, so `caret_line` draws `" "` there as before. `Large::rows` (the save snapshot in `owner_save.rs`) still copies whole lines, as it must. |

### Does the screen stay the same? (N2, case by case)

`cut` gives every char at least one column (a tab 4, any other control char 1, a wide char 2), except
zero-width marks. `caret_line` uses `wide`, which gives a tab 4, a mark 0, and any other control char
0 (see F1). The bounded copy gives the same screen as the whole line as long as the place where `cut`
stops, and the left edge after `caret_line` scrolls, both fall inside the copied part.

| Case | Same screen? | Why |
| ---- | ------------ | --- |
| ASCII, read mode, cursor row without focus | yes | `row_line` → `cut(text, width)` stops before char `width + 1`, well inside `4 × width`. |
| Wide chars (CJK, emoji) | yes | 2 columns per char, so `width` columns use at most `width / 2` chars. |
| Tabs | yes | A tab is 1 char and 4 columns. 4 chars per column is 16 times what a tab needs. |
| Zero-width marks, ZWJ, variation selectors | yes, up to 3 marks per column | A difference needs at least `3 × width` marks in the visible part (Zalgo text, a run of U+200B). See F3. |
| `Row::Cut`, `Row::Loading`, `Row::Failed` | yes | `Cut` is cut to `width - 1`; the others carry no line text. |
| Caret near the start (`col < span`) | yes | `around` starts at char 0, so `caret_line` sees the same prefix. |
| Caret in the middle | yes | The left-scroll loop is monotone: starting from `start` instead of 0 reaches the same `left`, since `left ≥ start` whenever the `width - 1` columns before the caret fit in `span` chars. `after` has `span` chars and is cut to at most `width` columns. |
| Caret past the end of the line | yes | `at = n` and `caret = min(n, span) = around.len()`, so the caret is `" "` after the last char, as before. The new test checks this case. |
| Left scroll of `caret_line` | yes, except for lines heavy in control chars | Because of F1, control chars other than tab count 0 in `wide`. A line of mostly control chars (binary content) can then put the original `left` before `start`. The screen of such lines is already wrong because of F1. |
| Cursor row is `Row::Cut` in write mode | yes | `around` is `""` and `caret` is the raw `col`. `read_large` uses `row_line` for a `Cut` row, as before. |
| Write mode, note pane without focus | yes | `writing` is `None`, so the row goes through `row_line` with the bounded text. Tint and caret logic are unchanged. |
| `width == 0` | yes, apart from zero-width marks | Both versions show nothing, or only the caret cell. |

**Does the test fail without the bound?** Yes. Copying the whole line makes `rows[0]` 100,000 chars,
which is not `first`. A whole `around` with the raw caret gives `(long, Some(100000))`, which is not
`(last, Some(40))`. Byte slicing instead of char slicing would panic on `é` or `日`. The test does not
cover a caret in the middle or near the start, but the analysis above covers both.

**Is the remaining full scan of the caret line acceptable?** Yes. `round` counts the chars of the line
(O(n)) and `nth` walks to the caret (O(col)). Since `col` is a char index, walking to it costs O(col)
no matter what. Also, getting any row's text already costs O(line): `windows.line` searches for the
line end and runs `String::from_utf8_lossy` over the whole line, and a place window that wraps the
ring returns `Cow::Owned`, a full copy. The commit removes the second copy per row per frame. It does
not remove that first pass. See F2.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | -------- | ------------- |
| F1 | `src/core/ui/read_large.rs:69-75` (`caret_line`, `wide`) against `:103-122` (`cut`); on `main` since b87e748f | low (visible defect, not caused by this commit) | AGENTS.md "Defects that the agent finds" | `unicode-width` 0.2.3 returns `None` for a control char, so `wide` counts any control char other than tab as 0 columns. `cut` counts it as 1 column (drawn as a space). `cut(&before, used)` therefore drops the last k chars before the caret, where k is the number of control chars in `before`. Example: line `"a\x1bb"` with the caret at the end draws `"a "` and the caret, and the `b` is gone. Lines with ANSI colors (`\x1b[31m`) or a bare `\r` (progress output in logs) are common in large log files. | Have `wide` agree with `cut`: `c if c.is_control() => 1`. Fix it in its own commit that names the defect, with a test in `ui` that draws a caret line containing `\x1b` and `\r`. This also restores the `left ≥ start` bound for control-heavy lines. |
| F2 | commit message, Result: "The work of a frame is in the size of the screen, not of the lines" | low | accuracy (perf claim) | The claim is about the work, but the commit bounds only the copy. Each row still costs O(line bytes) per frame in `windows.line` (end search, UTF-8 validation, an owned copy when a place window wraps). The caret line is fetched twice (`rows_cut` for the rows, then again for `around`) and counted in full by `round`. | Do not amend. In the PR body, state that the commit bounds the copy, and that the line lookup in `windows` stays O(line). Optionally, take the cursor row's text once and build both the row and `around` from it. |
| F3 | `src/core/large/draw.rs:132-135` (`CHARS_PER_COLUMN` doc) | low | doc precision | "Four for each column leave room for such marks" does not say what happens past that. A row with more than three zero-width marks per column shows fewer columns than before. A run of more than `3 × width` zero-width chars hides the visible text after it. | Add to the comment: "more than three marks for each column cut the row short." |
| F4 | `src/core/shared/large_draw.rs:7-10` (`Row::Text`, `Row::Cut` docs) | low | doc precision | The docs now say "as far as the screen can show it", but `Large::rows` (used for the save snapshot in `owner_save.rs`) fills `Row::Text` with the whole line. For the snapshot, the whole line is what matters. | Word it as: "the line, without its terminator; in a `Draw`, as far as the screen can show it." |
| F5 | `src/core/ui/read_large.rs:20-26` | low (nit) | readability | The width of the column is computed twice, once as `size.1` and once as `usize::from(col.width)`. | Compute `width` once and pass it to `large_draw`. |

Core rules: `draw.rs` does no IO. `Draw` stays plain data (`Vec<Row>`, `Option<usize>`, `String`).
`rows_cut` is `pub(super)` and takes a closure, so no model leaks out. No component reads another
component's model. The only new graph edges are `LargeDocs → draw::fn` and `LargeDocs → Row` inside
`core::large`/`shared`, and they lower no count, so tea-component step 11 does not apply. Size: `draw.rs`
has 78 lines, `owner.rs` 299 physical lines (under 300 lines of code), and every function is well
under 70 lines; clippy and `code_size` pass in the log. `Writing::col` and `moved` count in chars,
and `round` uses the same unit.
