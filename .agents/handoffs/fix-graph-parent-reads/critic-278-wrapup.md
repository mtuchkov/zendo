# Wrap-up critic review of #278 step 1b (28ffca25, 3b780760)

Scope: only the fixes of N1 to N4 of `critic-278-5.md`. I used read-only git in the worktree and
built nothing. No probe: the hand traces below and the log were enough. I read `read_large.rs` and
`read_large_tests.rs` at `3b780760`, `tint` and `tint_keep` in `paint.rs`, and `Line::styled` of
`ratatui-core` 0.1.2. The log `/tmp/s4-check-278f.log` ends with 4946 of 4946 tests passing
(16 skipped), the doc tests passing, and `EXIT-CORE 0`. All six tests of
`core::ui::read_large::tests` pass, the four new ones among them.

## Verdict: ACCEPT

## Findings of round 5

| # | Finding valid? | Fix right? | Evidence |
| - | -------------- | ---------- | -------- |
| N1 | valid | right | See "N1". |
| N2 | valid | right | See "`under`, case by case". |
| N3 | valid | right | See "`under`, case by case". |
| N4 | valid (style) | right | The closure `wide` is gone and `columns` is called directly. The char under the caret is now chosen once (`under`), and both `caret` and `at` come from it. |

### N1

`tint_keep` keeps a span's own background only when that span has a background that is not the
background of the line (`s.style.bg.is_some_and(|b| Some(b) != l.style.bg)`). Every other span gets
exactly what `tint` gives it.

- **Read-mode rows.** `row_line` makes `Line::raw`, `Span::raw`, `Span::styled(.., fg)` and
  `Line::styled(.., fg)`. `Line::styled` puts the style on the line, and its spans are raw. No span
  has a background, so for each of them `own` is false and the row is the same as with `tint`.
  This also holds for a write-mode cursor row that is not `Row::Text`.
- **Caret line.** The background of the line is `None`. The caret span has `bg(t.fg)`, so
  `tint_keep` keeps it. The spans before and after it have no background, so they get
  `cursor_line(t)`. The background filler that `tint` adds at the end of the line is not changed.
- **Test.** `the_caret_keeps_its_colours_on_the_cursor_line` checks `(" ", fg t.bg, bg t.fg)` for
  the caret past the end of the line. With `tint`, the old call, the background would be
  `cursor_line(t)`. That is `t.bg` mixed with part of `t.fg`, not `t.fg`, so the test fails on the
  old code.

### `under`, case by case

`under = chars.get(col)` keeps the char only if it is not a control char and
`columns(c)` is in `1..=width.max(1)`. `caret = under.map_or(1, columns)` and
`at = under` or `" "`.

| Char under the caret | `under` | Drawn cell | `caret` |
| -------------------- | ------- | ---------- | ------- |
| a letter | the letter | the letter | 1 |
| a wide char, `width >= 2` | the char | the char | 2 |
| a wide char, `width <= 1` | none | a reverse space | 1 |
| a zero-width mark (U+0301, ZWJ, VS) | none (`columns` 0) | a reverse space | 1 |
| a control char | none | a reverse space | 1 |
| a tab | none (control) | a reverse space | 1 (as before; the tab is not in `after`) |
| past the end | none | a reverse space | 1 |

**Width of the line.** The line holds `cut(before, used)`, the caret and `cut(after, rest)`, where
`rest = width - used - caret`. `before` has exactly `used` columns, and `cut` counts with the same
`columns` function, so it keeps all of `before`. There are two ways the loop can end:

- `used + caret <= width.max(1)`. Then the line fits in `width` for every `width >= 1`.
- `left == col`. Then `used == 0`, and `caret <= width.max(1)`: `under` lets only a char that fits
  through, and every other case gives 1.

So for `width >= 1` the line is never wider than `width`. With the old code, a wide char in a line
one column wide could make it wider. Only `width == 0` gives one column, and a column of width 0
draws nothing. That was so before these commits too.

**Do the new tests fail on the old code?** Yes, by hand trace:

- `shown("e\u{301}x", 1, 10)`: the old code took the mark as `at`, which gives `"e\u{301}x"`, not
  `"e x"`.
- `shown("日", 0, 1)`: the old code gave `caret = 2` and `at = "日"`, which gives `"日"`, not `" "`.

## Commit messages

- **28ffca25.** It names the symptom: the caret had the colour of the cursor line, and no caret
  showed past the end of the line or on a space. It names the cause: `tint` puts its background
  on each span. It names the origin: `b87e748f`.
- **3b780760.** It names both defects, N2 and N3, and their common cause: `caret_line` drew the
  char under the caret whatever its columns. It also names the origin. N2 and N3 are in one commit,
  and the N4 cleanup is in it too. This is acceptable: the two defects have one cause in one
  expression, and one change fixes both.

Both messages pass `.githooks/commit-msg`. No line is longer than 72 characters. The author is the
user. Neither message has a trailer, and neither names a tool.

## Regressions or high findings

None. One remark, not a finding: the doc comment of `caret_line` (`:69-70`) still says "with that
char in reverse". The inline comment at `:74-76` gives the exact rule, so the doc comment is
incomplete but not wrong.
