# Critic review 5 of #278 step 1b (4a8ae933, d1eff671)

Reviewed: `git show 4a8ae933 d1eff671` on `refactor/large-module-move`, against G1 to G3 of
`critic-278-4.md`. Only read-only git was used in the worktree; nothing was built. I read
`src/core/ui/read_large.rs` and `read_large_tests.rs`, `src/core/ui/paint.rs` (`tint`, `tint_keep`),
`src/core/large/draw.rs`, `src/core/large/editing.rs` (`moved`), and the source of
`ratatui-widgets` 0.3.2 (`reflow.rs` `LineTruncator`, `paragraph.rs` `render_line`) and
`ratatui-core` 0.1.2 (`Span::styled_graphemes`). The log `/tmp/s4-check-278e.log` shows 4943 of 4943
tests passing, with the three tests of `core::ui::read_large::tests`. Both messages pass
`.githooks/commit-msg` (headers of 60 and 59 chars). The author is the user. No message has a
`Co-Authored-By` line or names a tool. No snapshot, baseline or version changed. `read_large.rs` has
125 lines; each function is under 70 lines.

## Verdict: ACCEPT

G1, G2 and G3 are fixed as asked. The new test fails on the old code. The fix message names the
defect, its cause and its origin. N1 is a new defect on `main` that these commits did not cause, but
it hides the caret that G1 makes fit. Under "Defects that the agent finds" it needs its own commit in
this PR. N2 and N3 are edge cases of the caret cell that are on `main` too.

## Round-4 findings

| # | Outcome | Evidence |
| - | ------- | -------- |
| G1 | fixed | See "G1 in detail". |
| G2 | fixed | `read_large.rs:115-121`: one `fn columns(c: char) -> usize` with tab 4, control 1, else `unicode-width` or 0. `cut` (`:99`) and `caret_line` (`:67`) both count by it. `cut` draws the same as before: four spaces for a tab, a space for another control char, else the char. No behavior change. |
| G3 | fixed | `read_large_tests.rs:13`: the comment names only DOC-32. |

### G1 in detail

The caret's columns are now computed once: `caret = 1` for no char or a control char, else
`columns(c).max(1)`. That value is used in the scroll loop (`used + caret > width.max(1)`) and in
`rest`. `before` holds exactly `used` columns, and `cut(&before, used)` keeps all of it because both
count by `columns`. So the line holds `used + caret + cut(after, rest)` columns, and that is at most
`width` whenever `used + caret <= width`.

| Char under the caret | `caret` | Cell drawn | Line fits `width`? |
| -------------------- | ------- | ---------- | ------------------ |
| wide char (CJK, emoji) | 2 | the char | yes for `width >= 2`; for `width 1`, 2 columns in 1 (N3) |
| tab | 1 | a reverse space, one column; the text after it moves 3 columns left while the caret is on the tab (as round 4 said, not a finding) | yes |
| other control char | 1 | a reverse space | yes |
| zero-width mark, ZWJ, variation selector | 1 | the lone mark, which ratatui does not draw (N2) | yes, one column is left empty |
| past the end of the line | 1 | a reverse space | yes |

The line is wider than `width` only when the loop has scrolled to `left == col` and `caret > width`.
That happens for a wide char with `width <= 1`, and for any caret with `width == 0`, where the column
draws nothing. With `width 2` and a wide char the line fits: `shown("ab日", 2, 2) == "日"`.

**Does the new test fail on the old code?** Yes, both asserts. I traced them by hand.
`shown("abc日", 3, 4)`: the old loop stops at `used 3` (`3 + 1 > 4` is false), so it gives
`"abc日"`, which is 5 columns. The new code gives `"bc日"`. `shown("ab日", 2, 2)`: the old loop stops
at `used 1`, so it gives `"b日"`, 3 columns. The new code gives `"日"`.

**Does the commit message name the defect and its cause?** Yes. It names the symptom (5 columns in 4,
no caret), the cause (the scroll kept one column for the caret while a wide char fills two), and the
origin ("on main since b87e748f"). The fix is in a commit of its own.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| N1 | `src/core/ui/read_large.rs:38-39` (`tint` of the cursor row); on `main` (line 27 of `origin/main`) | medium (visible defect, not caused by these commits) | AGENTS.md "Defects that the agent finds"; DOC-32 | In write mode the caret row always goes through `tint(line, cursor_line(t), width)`. `tint` (`paint.rs:148-166`) sets `bg` on every span: `s.style.bg(bg)`. That overwrites the caret span's `bg(t.fg)`. The caret cell is then `fg t.bg` on `cursor_line(t)`, which is `t.bg` mixed with 16 % of `t.fg`. When the caret is past the end of the line, which is where it is while the user types at the end, or on a space, tab or control char, the cell is a space with the same background as the rest of the row, so no caret shows. On a letter, the cell shows the letter in the background color, with low contrast. No terminal cursor is set for a large document, so this span is the only caret. No test or snapshot checks the style of the caret cell. | In its own commit that names the defect: use `tint_keep` here, as `thread.rs:119` does ("a span with a background of its own ... keeps it"). Add a test that the caret cell of a tinted caret line keeps `bg(t.fg)`. Use a test that renders `draw` into a buffer, or a helper that returns the tinted line. |
| N2 | `src/core/ui/read_large.rs:79-82` (`at`) | low (on `main`) | DOC-32 | `moved` (`editing.rs`) moves the caret one char at a time, so the caret can sit on a combining mark (`e` + U+0301), a ZWJ or a variation selector. `at` is then the lone mark in its own span. `Span::styled_graphemes` makes it a grapheme of width 0, and `render_line` (`paragraph.rs:465`) skips it. No caret shows, and the column counted for it stays empty. | Draw a reverse space for a char that fills no column, as for a control char: `.filter(\|c\| !c.is_control() && columns(**c) > 0)` in `at`. The `caret` value already counts 1. Test: `shown("e\u{301}x", 1, 10) == "e x"`. |
| N3 | `src/core/ui/read_large.rs:69-72, 85` | low (on `main`; a column one cell wide) | DOC-32 | With `width 1` and a wide char under the caret, the line is `"日"`, 2 columns in 1. `LineTruncator` (`reflow.rs:297`) skips a grapheme wider than the line, so the row is empty and no caret shows. | When `caret > width`, draw a reverse space as the caret cell. Or accept this and say so in the doc comment of `caret_line`. |
| N4 | `src/core/ui/read_large.rs:67, 69-72, 79-81` | low (style) | none | `let wide = \|c: &char\| columns(*c);` is now only a wrapper. `chars.get(col).filter(\|c\| !c.is_control())` is written twice, once for `caret` and once for `at`. | Take the shown char once (`let shown = chars.get(col).filter(...)`), and derive `at` and `caret` from it. Call `columns` directly. This can go with the fix of N2. |

Core rules: these commits add no IO, no model field and no edge between components.
