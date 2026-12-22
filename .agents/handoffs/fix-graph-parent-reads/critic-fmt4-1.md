# Critic review 1 of the text batch of #210 (format burn-down)

Reviewed: `format/batch-runtime..format/batch-text` in `.worktrees/4`: 3b1643ba (splits of
`src/text/markdown`), 086e5258 (format of `src/text/markdown`, 49 files), 81d0a47f (format of
`src/text/editor` and `src/text/windows`, 29 files), d6cb643f (format of the root of `src/text`,
48 files). Read only; no build.

## Verdict

**Accept.** The format commits change layout only. The refactor in 3b1643ba keeps the behavior:
I read the old and the new code side by side for each part and found no difference. Every baseline
is unchanged. One low note about test strength follows. It does not block the batch.

## Checks run

1. **Tokens of the format commits.** My own tokenizer (/tmp/crit-fmt4/tok.py, cmp.py) handles
   comments, normal, byte, C and raw strings (`r#"…"#`), char and byte-char literals, lifetimes,
   and numbers (`x.0.get` is split correctly). For each of the 126 files I compared the token
   sequence before and after, with `,` `;` `{` `}` dropped and `use`/`mod x;` items left out of the
   sequence. Those items were compared as a token multiset. 125 files are equal. `decor.rs` differs
   only in the order of its `#[path] mod` declarations: each `#[path = "decor_X.rs"]` stays with its
   `mod X`, and each `#[cfg(test)]` stays with its `use`. `src/text` has no `macro_rules`, so the
   order of modules does not matter. The dropped punctuation was only ever added, never removed.
2. **`render_logicals` → `Pass` (logicals.rs).** Old: at the start of iteration `i`, `open.take()`
   resized `prose` to `r.out.len()`, and once more after the loop. Nothing changes `r.out` between
   the end of iteration `j` and the start of `j+1`. A skipped iteration only took the flag that the
   step before it left, and set none itself. So moving the resize to the end of each step that is
   not skipped writes the same value over the same range of rows:
   - **Empty lines and lines that add no row.** The resize covers zero rows, as before.
   - **A line that wraps into many rows.** All the rows that `r.line` pushed are covered.
   - **The last line.** It is covered by its own step, in place of the resize after the loop.
   - **A line cut at a limit.** `render_logicals` has no cut; the callers pass the slice. Since the
     two forms agree step by step, they agree for any slice.

   The flag values are the same:
   - **A table that is drawn.** It gives `false` both ways. `drawn` takes `r.fence` by value and
     changes nothing when it returns `false`. `&&` short-circuits, so `line` does not run after a
     drawn table.
   - **A table that is not drawn.** `table.is_none()` gives `false`, as `Some(false)` did.
   - **Any other line.** The flag is computed before `r.line` changes `r.fence`, as before.

   `rows.extend(repeat_n(len, n))` is the same as the old loop of pushes. `end` is the old tail word
   for word.
3. **`walk` / kept_tail.rs.**
   - `spare_until(target.unwrap_or(0))` is the old `target.is_some_and(|t| old.line < t)`.
   - `spare_until(usize::MAX)` is the old `while let`, because no line index reaches `usize::MAX`.
   - `skimmed` and `stop_at_limit` compute `change.old_line(w.line)` again. It is a pure function of
     `&Change` (change.rs:103), and `w.line` has not changed since `target` was computed.
   - `Walk.from` is set once and never assigned again.
   - The bodies of `stop_same`, `stop_at_limit`, `keep_tail` and `push_raw` match the old code token
     for token.
4. **`join`.** `continues`/`put_onto` evaluate the same predicate and the same edit. The old
   `out.last()` check followed by `out.last_mut()` is now `last_mut().filter(..)`.
5. **The other moves.** The Renderer methods and `gutter` move unchanged from mod.rs to renderer.rs:
   a token diff shows only `pub(super)` on `line` and `code_line` and the added braces and commas.
   Only `render_logicals` and its imports leave split.rs. The test helpers `table_rows` and
   `check_words` change no assertion, and `text` is the existing helper with the same body.
6. **CORE-1 and the limits.** logicals.rs, renderer.rs and kept_tail.rs do no IO: no
   fs/process/thread/net/time/mpsc, and they name no runtime module. Limits: check logs
   /tmp/s4-210t/check1..4.log show 5147 passed, code_size included.
7. **Baselines.** No baseline file changes in the range. Only tests/app-graph.md and .dot change.
   `graph_split_structs` stays at 61, and the report keeps `Kept` at LCOM4 2 with the same
   singleton `{id, named}`. The four new Kept methods join the large component. Reading
   `self.r`, `self.prose`, `self.table_words`, `self.starts` and `self.rows` in `Pass::end` is
   honest, not a way around the key. These are the real reads, and they make the graph see the
   true LCOM4 of 1: `end` shares `r`, `prose`, `table_words`, `starts` and `rows` with `step`,
   `drawn` and `line`. The destructuring hid reads and raised the count falsely. §11 forbids the
   opposite: a lower count from hidden edges.
8. **Commits.** All four pass `.githooks/commit-msg`. Their headers are Conventional and at most
   72 characters. The author is the user. There is no Co-Authored-By line and no AI attribution.
   No version bump, as the brief asks (ADR 0041).

## Coverage of the changed paths

- **walk / kept_tail.** These tests compare against an independent fresh render:
  `an_edit_with_a_limit_keeps_the_rest` and `edits_after_an_open_keep_the_rest` (proptests,
  `keep_tail` and `push_raw`), `the_kept_blocks_follow_each_edit` (`stop_same`, `spare_until`),
  `the_walk_keeps_the_blocks_after_the_limit_with_one_splice` (the fast `stop_at_limit` branch,
  BUDGET-1 with `blocks_taken`), `a_window_walks_only_its_own_blocks`,
  `a_long_paste_renders_up_to_the_limit`, `two_distant_changes_render_up_to_the_limit`
  (kept_tests.rs, kept_window_tests.rs), and `an_edit_in_the_stale_tail_renders_nothing` (skim).
- **join.** `hard_wrapped_paragraphs_and_items_are_rewrapped`, the quote tests of mod_tests.rs,
  and `the_lines_of_a_paragraph_join_and_wrap`.
- **render_logicals.** It is covered by all render tests. But the tests of the prose words per row
  compare one path through `render_logicals` with another: blocks against the whole document,
  live against read, kept against fresh, theme against theme. A change of the prose flag that both
  paths make alike would pass. See finding 1.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| 1 | src/text/markdown/logicals.rs `Pass::step` (tests of `Rendered.words`) | Low | No test pins the words of each row to known values for a mixed document. Every check of `words` compares two results of `render_logicals`, so a change of which rows count as prose would not fail a test. The equivalence of this refactor is shown above by reading, so the batch is not affected. | In a later change, not in this format batch (the brief keeps tests as they are): add a characterization test that asserts `render(..).words` for a document with a heading, a paragraph that wraps into several rows, blank lines, a fence, a rule, a table that fits, a table that does not fit, and front matter. Track it in the handoff or the PR, not as a new ticket. | no change needed (this batch) |
