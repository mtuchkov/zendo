---
status: "completed"
date: "2026-12-07"
scope: "branch tea-architecture, plan item W2: 626de8e0 (parent 449af1d2)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W2, the text that a step read when its line is gone

The review covers 626de8e0. `KEEP` in `tool_events.rs` is now 1 MiB of whole lines plus the cut
end of the line before them (ACT-16). A click on the file of a step carries a `StepOutput` through
`Why::Step` and `Place::Step`. Past the end of the file, `place_when_open` flashes the INTER-15
message once, puts the reader on the last line, and sends `window::Msg::Show`, which takes a new
ticket and shows the output with the chat style. The behavior matches INTER-15, INTER-9 and
CLAUDE-49 to CLAUDE-51, the core reads no file, and the checks pass. The review found these
problems:

- The chip window costs 25-54 ms per frame with 1 MiB of output, in release (BUDGET-1).
- `chip.bottom` does not reach the end of an output of 65,536 lines or more.
- Nothing bounds the total of the kept outputs, and `a` on a step now puts up to 1 MiB into the
  question.
- The tests do not check the label of the window, the label of a step with no title (W2-3), or
  the cut with no room left.
- The label of the window says "· 1 line" for any output: it counts the lines of the title.
- The shortened paragraph "Open a step" reads as a fragment.

## Scope

Reviewed: the diff of 626de8e0 in `src/agent/tool_events.rs`, `src/agent/tool_events_tests.rs`,
`src/core/app/{cmd,files_open,files_state,mod,step,steps}.rs`,
`src/core/chat_input/{window,window_tests}.rs`, `tests/{interactivity,document_text,float,layout,
page_moves}.rs`, `docs/zendo/activity.md`, `docs/zendo/interactivity.md`, and the W2 entry of
`.agents/handoffs/tea-architecture-plan.md`. Also read: `src/core/ui/chip_view.rs`,
`src/core/chat_input/chip_view.rs`, `src/core/app/chip_keys.rs`, `src/core/app/overlays.rs`,
`src/core/transcript/lay_steps.rs`, `src/core/transcript_tools.rs`, `src/core/shared/items.rs`,
`src/core/transcript/frozen.rs`, `src/agent/mod.rs` (`ToolInfo::merge`), and the pinned
`claude-agent-acp` adapter (`dist/tool-calls/renderer.js`): `terminal_output.data` is the whole
output of the command, not a delta, so ACT-16 holds for commands too.

Not reviewed: the real runtime order of an open that another open replaces. In the driver the open
of the file of a step completes at once, so a probe could not put another open between the click
and `place_when_open`.

Probes, all outside the commit and removed after the review:

- `tests/probe_w2.rs`, release build: the time of a frame of 400x50 with the chip window open
  after `Show`, for 100 lines of 11 bytes, 90,000 lines of about 15 bytes, 13,000 lines of about
  84 bytes, and one line of 1,000,000 bytes (W2R-1); `chip.bottom` (`Scroll(isize::MAX / 2)`) on
  1,000 and 70,000 lines (W2R-2); a click on a step past the end in a narrow terminal of 70x30.
- `tests/probe_stale.rs`: a step place past the end of `b.md`, then an open of `c.md`.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| W2R-1 | medium   | `src/core/ui/chip_view.rs:51`, `src/core/ui/chip_view.rs:71`, `src/core/app/files_open.rs:130` | Each frame measures, clones and wraps every line of the chip window: with 1 MiB of step output a frame takes 25-54 ms in release. | BUDGET-1 | fixed (4d90ff49; fix review accepted) |
| W2R-2 | low      | `src/core/ui/chip_view.rs:73` | `v.scroll as u16` cuts a scroll of 65,536 lines or more: `chip.bottom` on 70,000 lines shows no end. | CLAUDE-50 | fixed (4d90ff49; fix review accepted) |
| W2R-3 | low      | `src/agent/tool_events.rs:9` | Each step keeps up to 1 MiB for the life of its thread, and nothing bounds the sum; no requirement states a bound or its absence. | ACT-16 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| W2R-4 | low      | `src/core/app/steps.rs:55` | `a` on a step puts the whole kept output, now up to 1 MiB, into the question as a chip; before, at most 200 lines. | INTER-10 | fixed (4d90ff49; fix review accepted) |
| W2R-5 | low      | `tests/interactivity.rs:131`, `src/core/app/steps.rs:85`, `src/agent/tool_events.rs:55` | The tests do not pin the label of the window, the label of a step with no title (W2-3), or a cut with no room left: mutants m1, m6 and m7 survive. | INTER-15, ACT-16 | fixed (4d90ff49; fix review accepted) |
| W2R-6 | low      | `docs/zendo/interactivity.md:28` | The paragraph "Open a step" reads "opens it under its line (INTER-2); for a command, the last three lines of its output (ACT-6)": the second clause has no verb. | - | fixed (4d90ff49; fix review accepted) |
| W2R-7 | low      | `src/core/app/files_open.rs:132` | The label is `text_label(title)`, which adds the line count of the title: the window of a step always says "· 1 line", whatever its output has. | INTER-15 | fixed (4d90ff49; fix review accepted) |
| W2R-8 | low      | `src/core/ui/chip_view.rs:95`, `src/core/ui/chip_view.rs:99` | The draw cuts each line to width × height chars, not cells: a line with combining marks or ZWJ emoji loses rows that fit in the window and showed before 4d90ff49. | CLAUDE-48, CLAUDE-50 | fixed (9b7647dc; fix review accepted) |
| W2R-9 | low      | `src/core/ui/chip_view.rs:88-95`, `src/core/chat_input/chip_view.rs:57`, `src/core/app/chip_keys.rs:39` | The scroll counts lines and the draw cuts each line to the window: the rest of a line that wraps to more rows than the window has is out of reach of every key, and a page jumps over lines when fewer than 10 lines fit. | CLAUDE-50 | fixed (9b7647dc; fix review accepted) |
| W2R-10 | low     | `src/core/app/files_open.rs:149`, `src/core/ui/chip_view.rs:52`, `src/core/ui/chip_view.rs:70` | The label holds the whole title: in a window as wide as the text column, a title of more than about 50 chars pushes the line count out of sight, and tabs and line breaks of a title glue its words. | INTER-15 | fixed (9b7647dc; fix review accepted) |
| W2R-11 | low     | `src/core/chat_input/chip_view.rs:29`, `src/core/ui/chip_view.rs:81` | No test pins the width of a window with lines of different widths or the row of an empty line: the mutants `min` for `max` in `widest` (m8) and no `.max(1)` in `wrapped_rows` (m6) survive the whole suite or the focused tests. | CLAUDE-49 | fixed (9b7647dc; fix review accepted) |
| W2R-12 | low     | `src/core/chat_input/chip_rows.rs:21-37` | A mark joins a char only with the chars of no width after it and the char after a ZWJ. That is not a grapheme: a row can start in a flag, in an emoji with a skin tone, or in an Indic cluster, and a skin tone counts 4 cells where ratatui draws 2. | CLAUDE-48 | fixed (05dc54bb; fix review accepted) |
| W2R-13 | low     | `src/core/chat_input/chip_rows.rs:100`, `src/core/chat_input/chip_rows.rs:111-116` | `up`, `page up`, a wheel step up and `end` count the rows of the line of the scroll from its first byte. At the bottom of one line of 1,000,000 bytes of Cyrillic words, each such key takes 6-8 ms in release, and the frame adds 1.0-1.4 ms. | BUDGET-1 | fixed (05dc54bb; fix review accepted) |
| W2R-14 | low     | `src/core/app/mouse.rs:28`, `src/core/app/chip_keys.rs:57`, `src/core/ui/chip_view.rs:114`, `src/core/chat_input/chip_rows.rs:49` | No test covers the wheel of the chip window, the width that the keys use against the width that the draw uses, a mark wider than the row, or control chars as no cell. 9 of 24 mutants survive the focused tests, among them the wheel up as down and a key width of one more cell. | CLAUDE-50, CLAUDE-48 | fixed (05dc54bb, 5e778a2a; fix review accepted) |
| W2R-15 | low     | `src/core/chat_input/chip_rows.rs:145`, `src/core/chat_input/chip_rows.rs:161` | A move up from the first row of a line wraps that whole line although no row of it is above, and the cache keeps one line: at the edge of two long lines each `up` wraps both. On 1,000,000 bytes that costs 2-3 ms (Cyrillic, CJK) and 18 ms for text with emoji and combining marks, 4-9 ms and 36 ms for two lines; the first `end` and the first move after a new width on such text cost 18 ms. | BUDGET-1 | fixed (2479eb96; fix review accepted) |
| W2R-16 | low     | `src/core/chat_input/chip_rows.rs:40` | A halfwidth katakana with a sound mark (`ｶﾞ`) counts 2 cells; ratatui draws it in 3 (`CellWidth` adds a cell for U+FF9E and U+FF9F), so a row of such text is wider than the window and its end is cut. | CLAUDE-48 | fixed (2479eb96; fix review accepted) |
| W2R-17 | low     | `tests/interactivity.rs:202` | Commit 05dc54bb has a failing test: `a_long_title_keeps_the_count_of_lines_in_sight` asks for three spaces before the close button, where the screen draws a border cell. 5e778a2a fixes the test. | - | fixed (5e778a2a; fix review accepted) |

### W2R-1: the cost of a frame with a large output

Location: `src/core/ui/chip_view.rs:51-53` (`chip_view_rect` takes the width of every line twice),
`src/core/ui/chip_view.rs:71-73` (`draw_chip_view` clones every line into a `Line`, and the
`Paragraph` wraps from the first line to the scroll). `place_when_open`
(`src/core/app/files_open.rs:130`) now sends up to 1 MiB to this window.

Severity: medium. Requirement: BUDGET-1 (8 ms for the `update` calls and the `view` of a cycle).

Problem: the probe measured, in release, a frame of 400x50 with the window open: 2.1 ms without the
window; 2.1 ms with 100 lines; 25.4 ms with 90,000 short lines; 7.6 ms with 13,000 lines of 84
bytes; 54.0 ms with one line of 1,000,000 bytes. The window stays open until `esc`, so each
frame pays it. The renderer is older than W2 and a large chip file pays the same, but W2 makes 1
MiB a normal input: the output of any step past the end of its file. The outputs of Claude Code
are often smaller (it cuts a Bash output at about 30,000 characters), so the worst case comes from
a long command output or an MCP tool.

Suggested fix: keep the text of the window as data that the view does not rebuild. Compute the
widest line and the wrapped row count once, in `Msg::Show` and `Msg::Opened`, and store them in
`ChipView`; draw only the lines from the scroll to the scroll plus the height of the window. A
test with a release-independent measure (for example, the count of lines that the draw touches)
can pin it.

### W2R-2: `chip.bottom` on a long output

Location: `src/core/ui/chip_view.rs:73`, with `scroll_view` in
`src/core/chat_input/chip_view.rs:57`.

Severity: low. Requirement: CLAUDE-50 (`chip.bottom` scrolls the text of the window).

Problem: `scroll_view` caps the scroll at the last line, a `usize`; the draw casts it to `u16`. On
1,000 lines `chip.bottom` shows the last line; on 70,000 lines it starts at the line of index
4,463 (69,999 - 65,536). ACT-16 makes such outputs reachable: 1 MiB holds up to about 500,000 short lines. The
scroll also counts lines, while the `Paragraph` scrolls rows, so with wrapped lines the bottom is
not the end either; that part is older than W2.

Suggested fix: with the window of lines of W2R-1, slice the lines at the scroll and pass no scroll
to the `Paragraph`; else clamp the scroll to `u16::MAX`.

### W2R-3: no bound on the sum of the kept outputs

Location: `src/agent/tool_events.rs:9`; the outputs live in the `ToolUse` of each step of each
thread (`src/agent/mod.rs:147`).

Severity: low. Requirement: ACT-16 (no requirement bounds the sum).

Problem: before W2 a step kept 200 lines; now it keeps up to 1 MiB. A long session with many
large Reads or command outputs keeps all of them until the thread goes: 500 steps of 100 KB are
50 MB. A frozen transcript also deep-clones a run of steps on its first change (`Rc::make_mut` in
`src/core/shared/items.rs:179`), so a run of large steps costs its size once per freeze. The
specs have no memory budget for threads, so this is no breach, but the user approved ACT-16 for
one step and may not see the sum.

Suggested fix: ask the user whether a thread needs a total bound (for example, drop the outputs of
the oldest steps above a sum); until then, add an open point to `activity.md`.

### W2R-4: `a` on a step sends the whole output

Location: `src/core/app/steps.rs:55` (`step_to_chat`).

Severity: low. Requirement: INTER-10 ("add the result of the step to the question as a chip").

Problem: the chip context takes every kept line. With ACT-16 that is up to 1 MiB, about 250,000
tokens, more than the context of a model, and it also goes into the text of the question. INTER-10
does not say how much of the result goes, so this is a change of behavior without a decision.

Suggested fix: decide with the user whether the chip of a step takes the whole kept output or an
end of it; record the decision in INTER-10 or as a detailed requirement.

### W2R-5: the label and the cut have no test

Location: `tests/interactivity.rs:131`, `src/core/app/steps.rs:85`, `src/agent/tool_events.rs:55`.

Severity: low. Requirement: INTER-15, ACT-16.

Problem: the test of the window checks `s.contains("Read docs/a.md")`, but the transcript row of
the step holds that text too, so an empty label passes (m6). No test has a step with no title,
whose window takes the name of its file (W2-3, m7). No test has whole lines that fill 1 MiB
exactly, where `last` must add no empty line (m1: the guard `start < line.len()` removed; the
result is one extra empty line and 1 MiB plus one byte).

Suggested fix: assert the label of `composer(a).view()` in the integration test, add a case with
an empty title, and add a unit case of `last` with whole lines of exactly `KEEP` bytes.

### W2R-6: the paragraph "Open a step"

Location: `docs/zendo/interactivity.md:28-31`.

Severity: low. Requirement: -.

Problem: W2-2 replaced the list "the input of the tool, its output, its diff, or its error" with
"(INTER-2)". INTER-2 holds the same list, so no meaning is lost, but the clause "for a command,
the last three lines of its output (ACT-6)" now follows a semicolon with no verb. The paragraph
also does not tell the new behavior past the end of the file.

Suggested fix: "a click on a step or `o` on it shows its result under its line (INTER-2), and for
a command the last three lines of its output (ACT-6)." If words remain, add "past the end of the
file, the chip window shows what the step read (INTER-15)."

### W2R-7: the label counts the lines of the title

Location: `src/core/app/files_open.rs:132`, `src/core/shared/chip_text.rs:11`.

Severity: low. Requirement: INTER-15, with W2-3.

Problem: `chips::text_label` is the label of a text chip: the first 15 chars of the text and the
count of its lines. Given the title of the step, it gives `Read docs/b.md · 1 line` for an output
of any length, and it cuts a longer title at 15 chars (`Read src/core/a… · 1 line`). The window
then names a line count that is false. `step_to_chat` builds the label of its chip the same way;
that is older than W2.

Suggested fix: build the label from the title and the count of the kept lines, for example
`format!("{CHAT_MARK} {} · {} lines", title, out.lines.len())`, cut to the width of the window;
or call `text_label` on the output and put the title in front. Pin it with the test of W2R-5.

### W2R-8: the cut of a line counts chars, not cells

Location: `src/core/ui/chip_view.rs:95` (`cut(l, width * height)`), `src/core/ui/chip_view.rs:99`.

Severity: low. Requirement: CLAUDE-48 (the window shows the text), CLAUDE-50.

Problem: a char with no width (a combining mark, a zero width joiner, a variation selector) takes
no cell, so the rows of the window hold more than width × height chars. A golden comparison with
cb2deed2 at a window as wide as the text column (30, 50 and 80 cells, terminal 120x30) shows the
first rows of a line of 1,200 `é` written as `e` and U+0301: 18 rows before, 9 rows now at 30
cells; 15 before, 8 now at 80 cells. A line of 150 family emoji (`👨‍👩‍👧`, 5 chars, 2 cells):
10 rows before, 5 now at 30 cells; 4 before, 2 now at 80 cells, where the whole line fits the
window and half of it is blank. Text of plain ASCII, CJK, plain emoji, tabs and empty lines draws
the same as before at the top of the window.

Suggested fix: cut at the char where the sum of the widths of the chars passes width × height
cells (`UnicodeWidthChar`, zero for the chars with no width); pin it with a line of combining
marks.

### W2R-9: text past the rows of the window

Location: `src/core/ui/chip_view.rs:88-95`, `src/core/chat_input/chip_view.rs:57`
(`scroll_view`), `src/core/app/chip_keys.rs:39` (`page = 10`).

Severity: low. Requirement: CLAUDE-50 (the actions scroll the text of the window).

Problem: the scroll now counts lines, and `shown_lines` cuts each line to the cells of the window.
A line that wraps to more rows than the window has shows its first rows only; no key reaches the
rest. For the output of one line of 1,000,000 bytes at 400x50, `end` shows the same first rows
as the top. Before 4d90ff49 the scroll counted rows up to the number of lines minus one, so a line
of a one-line text was cut the same way, and the last lines of a wrapped text could not show
(`end` on 30 lines with long ones showed lines 12 to 18 at 50 cells, never line 29); the fix makes every
line reachable, but no part of a long line past the window. A step past the end of its file can
hold such a line: a Read of a minified file, a JSON answer of a command. Also, `chip.page_down`
moves 10 lines: with wrapped lines the window shows fewer, and a page jumps over the lines between
(at 50 cells, lines 1 to 9 show, the page goes to line 11, line 10 never shows on the way).

Suggested fix: keep the scroll as a line and a row in it, and step the rows of a long line; or
break the lines into rows of the width of the window when the text comes, by cells, so that the
scroll reaches each row. Let a page move the rows of the window.

### W2R-10: the label of a long title

Location: `src/core/app/files_open.rs:149` (`step_label`), `src/core/ui/chip_view.rs:52` and `:70`.

Severity: low. Requirement: INTER-15, with W2-3 and W2R-7.

Problem: `step_label` puts the whole title in the label, and the window is at most as wide as the
text column. The probe with the title "Read docs/a.md " and 30 × "very long title " drew
`┌ ↩ Read docs/a.md very long title very long title very long tit [ esc close ] ┐`: the line
count, the point of W2R-7, does not show. A title such as `Read` and an absolute path of 50 chars
is enough at a column of 80. Before, `text_label` cut the title at 15 chars and the count always
showed. A title with a tab, a line break or an escape draws its words glued, `Read docs/a.mdwithtabs`,
as the transcript row does; `text_label` joined them with a space.

Suggested fix: cut the title so that the label, the count and the close button fit the width of
the window, with `…` where the cut is, and join the whitespace of the title with one space.

### W2R-11: the width of the window and empty lines have no test

Location: `src/core/chat_input/chip_view.rs:29`, `src/core/ui/chip_view.rs:81`.

Severity: low. Requirement: CLAUDE-49 (the width of the longest line).

Problem: `a_frame_cuts_a_long_line_to_the_window` checks `widest` with one line, where the widest
and the narrowest line are the same. The mutant `min()` for `max()` in `ChipView::new` survives the
whole suite (2,270 tests): the window then takes the width of its label. The mutant with no
`.max(1)` in `wrapped_rows`, so that an empty line counts no row, survives the tests of the chip
window, `interactivity`, `chat_flows` and `layout`; the window of a text with empty lines is then
too low for its text.

Suggested fix: a unit case of `ChipView::new` with lines of different widths, and a case of
`wrapped_rows` with empty lines.

### W2R-12: a mark is not a grapheme

Location: `src/core/chat_input/chip_rows.rs:21-37` (`marks`).

Severity: low. Requirement: CLAUDE-48 (the window shows the text).

Problem: ratatui draws extended grapheme clusters, each with `cell_width`. A probe compared the
rows with those clusters for 21 texts at widths 1 to 20. The rows break inside these clusters:

- a flag, at widths 3, 5, 7 and 13: each regional indicator is a mark of one cell, so the row ends
  with half a flag and the next row starts with the other half;
- an emoji with a skin tone (`👍🏽`): the modifier has a width of 2 and becomes a mark of its own.
  The marks count 4 cells for a cluster that ratatui draws in 2, so a line of such emoji fills half
  of each row. The row breaks before the modifier at widths 2, 3, 7 and 10;
- an Indic cluster with a spacing vowel sign or a conjunct (`कि`, `न्दी`), at widths 2 to 4.

Before 4d90ff49 the `Paragraph` wrapped by clusters and kept them whole. Also, a mark of a ZWJ and
a control char after it (`a`, U+200D, tab) counts no cell, but ratatui draws the `a`: those rows
are wider than the window, and the draw cuts their end. The transcript wraps per char with
`UnicodeWidthChar` (`src/text/markdown/wrap.rs`), so it splits the same clusters and counts a ZWJ
family as 6 cells. For every text of the probe, the window is the same as the transcript or
closer to the screen.

Suggested fix: build the marks from extended grapheme clusters. `unicode-segmentation` is already
in the build through ratatui; zendo would add it as a direct dependency. Give each cluster the
width that ratatui gives it: `UnicodeWidthStr::width`, and 0 for a cluster with a control char.
Or extend the join rule to pairs of regional indicators, emoji modifiers and spacing marks. Add
flags and emoji with a skin tone at odd widths to `a_row_holds_the_cells_of_the_window`.

### W2R-13: a move up in a long line counts the line from its start

Location: `src/core/chat_input/chip_rows.rs:111-116` (`rows_before`), `:100` (`ChipMove::Bottom`).

Severity: low. Requirement: BUDGET-1 (8 ms for the messages of one cycle and the view).

Problem: the rows of a line depend on where the line starts, so `rows_before` counts the rows of
the line of the scroll from byte 0 up to the scroll. `Bottom` counts the whole last line. The cost
of a key grows with the byte of the scroll. The ASCII fast path keeps ASCII text cheap; other text
goes through the marks. Release, 400x50, load 8-14, median of 15 at the bottom of one line of
1,000,000 bytes:

| Text | `up` | `page up` | Wheel step up | `end` |
| ---- | ---- | --------- | ------------- | ----- |
| Cyrillic words | 8.0 ms | 8.1 ms | 8.1 ms (max 10.3) | 7.6 ms |
| Cyrillic, no space | 5.8 ms | 5.8 ms | 6.1 ms | 5.8 ms |
| CJK, no space | 3.8 ms | 3.7 ms | 3.7 ms | 3.7 ms |
| ASCII | 0.8-1.0 ms | 0.8-1.0 ms | 0.8-0.9 ms | 0.8-1.0 ms |

With the frame, one key on Cyrillic text takes more than 8 ms. A wheel notch can send several
events in one cycle, and their costs add up. The output of a step can be such a line: a JSON
answer with non-English text, for example. `down`, `page down` and `home` cost 0.1-0.3 ms.

Suggested fix: keep the row starts of the line of the scroll for the width of the window. Compute
them once for each line and width, and drop them on a new width or text. Or keep a stack of the
row starts that the scroll passed on its way down. Let `end` use the same row starts.

### W2R-14: the wheel, the width of the keys, and wide marks have no test

Location: `src/core/app/mouse.rs:28`, `src/core/app/chip_keys.rs:57` and `:63`,
`src/core/ui/chip_view.rs:114`, `src/core/chat_input/chip_rows.rs:49` (`cells > 0`).

Severity: low. Requirement: CLAUDE-50 (the wheel scrolls the window), CLAUDE-48.

Problem: these mutants survive the tests of `chip_view` and `chip_rows` and the binary
`interactivity`:

- the wheel up scrolls down (m16): no test turns the wheel over the chip window;
- the keys use a width one cell wider (m15) or two cells wider (m21) than the draw: the rows of a
  key then differ from the rows that show, and no test sees it;
- no `cells > 0` guard (m5): a row that starts with a mark wider than the window then ends where
  it starts, and `rows_of` never ends. The mutant survives because no test has a mark wider than
  the row, such as CJK in a window of one cell;
- control chars as one cell (m4), a mark of a control char with its own width (m3), and DEL in
  the fast path (m26): the only control char of the tests is a tab that fits either way;
- the label: `<=` for `<` on the width of the count (m18), which makes a label one cell too
  wide when the count is exactly as wide as the room, and no gap before the close button (m20).

Suggested fix: an `interactivity` case that turns the wheel down and up over the window of a
long output. A case that checks the rows after `page down` against the rows of the screen at a
width where the words do not end at the edge. A unit case of CJK at width 1. A case of control
chars that do not fit as one cell. A DEL in the alphabet of the proptest. Label cases at the
edge of the count.

### W2R-15: a move up at the first row of a long line wraps it again

Location: `src/core/chat_input/chip_rows.rs:145` (`back`), `:161` (`starts_of`).

Severity: low. Requirement: BUDGET-1.

Problem: new in 05dc54bb. `back` asks `starts_of` for the line of the scroll also when the scroll
is at its first byte, where no row of that line is above; before the fix, `take_while` stopped
there at once. The cache keeps the row starts of one line, so a move down into a line and a
move up out of it wrap that line each time. Release, load 13-24, median of 15 on lines of
1,000,000 bytes, widths 76 and 196:

| Text | warm `up`, `page up` | first `end`, move after a new width, `up` at the first row of the line | `up` at the edge of two such lines |
| ---- | -------------------- | ---------------------------------------------------------------------- | ---------------------------------- |
| Cyrillic words | 0.00 ms | 2.6-2.9 ms | 5.3-5.7 ms |
| Cyrillic, no space | 0.00 ms | 2.7 ms | 5.3-9.1 ms |
| CJK | 0.00 ms | 2.0-2.1 ms | 4.0-4.2 ms |
| ASCII | 0.00 ms | 0.4 ms | 0.8 ms |
| Cyrillic, emoji with skin tone, combining marks | 0.00 ms | 18 ms | 36-37 ms |

The last row goes past 8 ms for one key: text with emoji or combining marks takes the path of
the clusters for each row.

Suggested fix: no `starts_of` for the line of the scroll when `at` is 0; keep the row starts of
more than one line (the line of the scroll and the line above); a fast path for runs of simple
chars inside the path of the clusters.

### W2R-16: halfwidth katakana with a sound mark

Location: `src/core/chat_input/chip_rows.rs:40` (`marks`).

Severity: low. Requirement: CLAUDE-48.

Problem: new in 05dc54bb. A unit probe compared each cluster of 17 texts with
`ratatui::buffer::CellWidth::cell_width`. All agree but `ｶﾞ`, `ﾊﾟ` and a lone `ﾞ`: zendo counts
2 (1), ratatui 3 (2). A line of five such clusters at width 10 gives a row that ratatui draws in
15 cells.

Suggested fix: take the cells of a cluster from `CellWidth::cell_width` (0 for a cluster with a
control char).

### W2R-17: a commit with a failing test

Location: `tests/interactivity.rs:202`.

Severity: low.

Problem: at 05dc54bb `cargo nextest run` fails `a_long_title_keeps_the_count_of_lines_in_sight`:
the test asks for `… · 1 line   [ esc close ]`, and the top line has a border cell there. The
check of AGENTS.md was not green for this commit. 5e778a2a changes the test to `… · 1 line ─ [
esc close ]`, and it passes.

Suggested fix: none left; run the whole check before each commit.

## Mutations

Each mutant ran with the tests of `tool_events`, `chat_input::window`, and the binaries
`interactivity`, `layout`, `document_text` and `chip_view`.

| Mutant | Change | Result |
| ------ | ------ | ------ |
| m1 | `last`: no guard `start < line.len()`, an empty cut line goes in | survives (W2R-5) |
| m2 | `last`: `room` without `saturating_sub(1)` | killed by `an_output_over_1_mb_keeps_its_last_1_mb` |
| m3 | `last`: `s <= KEEP + 1` → `s <= KEEP` | survives; equivalent: the cut line then goes in whole |
| m4 | `KEEP` = `1 << 19` | killed by `an_output_over_1_mb_keeps_its_last_1_mb` |
| m5 | `place_when_open`: no `filter(past)` | killed by `a_step_at_a_line_of_its_file_opens_no_window` |
| m6 | `place_when_open`: an empty label | survives (W2R-5) |
| m7 | `step_file_at`: no fallback to the file name for an empty title | survives (W2R-5) |
| m8 | `Msg::Show`: no `open_view()` | killed by `the_window_shows_a_text_that_is_no_chip` |
| m9 | `Msg::Show`: style 0 | killed by `the_window_shows_a_text_that_is_no_chip` |
| m10 | `Place::Step`: the LINK-10 message | killed by three tests of `interactivity` and `layout` |

4 of 10 mutants survive; one of them (m3) is equivalent.

## Answers to the defaults of the plan

- **W2-1** (1 MB is 1 MiB): accepted. The code reads "MB" as `1 << 20` elsewhere too: the telemetry
  file of TELEM-3 (`src/telemetry/log.rs:14`) and the open limit of `src/docs/disk.rs:205`. The cut
  keeps at most 1 MiB with its line breaks, starts at a char boundary, and handles one line over 1
  MiB; `str::lines` drops the `\r` of CRLF; an empty output gives no `StepOutput` and no window.
- **W2-2** (the paragraph names INTER-2): accepted in content, INTER-2 holds the dropped list; the
  wording needs a fix (W2R-6). By the count of `tests/doc_limits.rs`, `interactivity.md` has 997
  words and `activity.md` 982.
- **W2-3** (the label is the chat mark and the title, else the file name): accepted as a choice. It
  matches the label of `a` (`step_to_chat`) and the chat style 1 of CLAUDE-49; the probe showed
  `↩ Read docs/b.md · 1 line`. But the line count in it is the count of the title, not of the
  output (W2R-7), and the fallback has no test (W2R-5).

Other points of the brief, with no finding: the message is said once (the place is taken); the
file opens at its last line; the window opens at the open of the file only past the end and only
with an output; `esc` closes it and the file stays (CLAUDE-51); in a terminal of 70x30 the window
shows. `Show` takes a new ticket, so an answer of a chip file that was asked before is dropped
(TICKET-5). The core reads no file: the existence check is the `Cmd::Read` of the runtime.
`Place` is no longer `Copy`, but it is moved, not cloned: `TakePlace` takes it, and `place()`
returns a reference; the only clone of an output is in `step_file_at`, once per click on a file.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W2R-1 | 4d90ff49: `ChipView::new` measures the widths once; `chip_view_rect` counts the rows up to the room; the draw takes the lines from the scroll that fill the window, each cut to width × height chars | a critic with a new context that did not write the fix | accepted | Release, frame 400x50, load 11-23: no window 2.34 ms; 100 lines 2.32; 90,000 short lines 2.41 (2.33 at the end); 13,000 lines of 84 bytes 2.47; one line of 1,000,000 bytes 2.64; one line of 200,000 words 2.79; a key and a frame 2.5-3.0 ms. The one-time `Show` costs 1.2-3.8 ms, 12.3 ms for 500,000 lines of one byte (8.4 ms for the whole mouse-up cycle of the click at load 56). Mutants m1-m5 and m12 of the draw are killed by `chip_view_tests`. The cut by chars has a new defect (W2R-8). |
| W2R-2 | 4d90ff49: the draw slices the lines at the scroll and passes no scroll to the `Paragraph` | a critic with a new context that did not write the fix | accepted | `the_end_of_a_long_output_shows_in_the_window` (70,000 lines, `end`) passes; the probe shows `short line 89999` after `end` on 90,000 lines. The scroll and the draw both count lines now, so `end` also reaches the last line of a wrapped text, which cb2deed2 did not; the rest of a long line stays out of reach (W2R-9). |
| W2R-3 | - | - | - | Open for the user. |
| W2R-4 | 4d90ff49: `step_to_chat` puts the last `CHIP_LINES` = 200 lines into the chip | a critic with a new context that did not write the fix | accepted | The default of the plan (`tea-architecture-plan.md`, W2R-4), as before W2; the choice stays open for the user there. `a_step_with_a_long_output_gives_its_last_200_lines_to_the_question` kills `skip = 0` and `CHIP_LINES = 199`. The label of that chip still counts the lines of the title (older than W2, named in W2R-7). |
| W2R-5 | 4d90ff49: the tests assert the label, a step with no title, and whole lines of exactly 1 MiB | a critic with a new context that did not write the fix | accepted | The surviving mutants of the review are now killed: m1 by `whole_lines_of_exactly_1_mb_keep_no_part_of_the_line_before`, m6 by `a_step_past_the_end_shows_its_output_in_the_chip_window` and `the_window_of_a_step_names_its_file_or_its_title`, m7 by the latter. The step with no title comes as an item, since no event of the agent makes one. |
| W2R-6 | 4d90ff49: "shows its result under its line (INTER-2), and for a command the last three lines of its output (ACT-6)" | a critic with a new context that did not write the fix | accepted | The clause hangs on the verb "shows". `tests/doc_limits.rs` passes; by its count the file has 1,000 words (998 at cb2deed2), at the limit, so the sentence on INTER-15 did not fit. |
| W2R-7 | 4d90ff49: `step_label` builds the label from the chat mark, the whole title or the file name, and the count of the kept lines | a critic with a new context that did not write the fix | accepted | The count is that of the output: `↩ Read docs/a.md · 2 lines`, `↩ docs/a.md · 1 line`; the mutant `· 1 lines` is killed. A long title pushes the count out of the window (W2R-10). |
| W2R-8 | 9b7647dc: `chip_rows::marks` joins a char with the chars of no width after it and the char after a ZWJ, and gives control chars no cell; `row_end` wraps each line by these cells, after its last white space or in a long word; the draw takes the rows from `ChipView::shown`, with no cut by chars and no wrap of the `Paragraph` | a critic with a new context that did not write the fix | accepted | A probe compared the rows with the clusters that ratatui draws (`Span::styled_graphemes`, `cell_width`), for 21 texts at widths 1-20. The cells of the marks equal the drawn cells for CJK, VS16 and VS15 emoji, keycaps, ZWJ families, combining marks, Hangul jamo, Thai, Hebrew and Arabic with points, tabs, ESC and BEL, CR, NBSP and U+3000, and no row starts inside such a cluster. 1,200 `é` (e + U+0301) give 60 chars of 30 cells in each row at 30 cells, and 150 families give 15 in each row. A wide char that does not fit goes to the next row. `no ZWJ join` (m1) is killed by `a_row_holds_the_cells_of_the_window`. The transcript wraps per char with `UnicodeWidthChar` and counts a family as 6 cells, so the window is as close to the screen as the transcript or closer. Flags, emoji with a skin tone and Indic clusters still break (W2R-12). |
| W2R-9 | 9b7647dc: the scroll is the line and the first byte of the top row; `ChipMove::{Rows, Top, Bottom}` and `Msg::Scroll { by, width }`; the keys and the wheel take the width and the height of the window from the layout (`ui::chip_view_cells`), and a page is the height of the window | a critic with a new context that did not write the fix | accepted | My proptest, 4,000 cases of mixed lines (ASCII, spaces, tab, ESC, DEL, CR, U+0301, ZWJ, VS16, CJK, Cyrillic, emoji, regional indicators, skin tones, NBSP, U+3000, jamo), 0-8 lines, widths 1-19, heights 1-7. From the top, `Rows(1)` visits each row of `rows_at(0, 0, w)` in order. `Bottom` is the last one. `Rows(-1)` visits them back to the top in reverse. Pages of h rows show each row once, in order. After up to 30 rows at one width and a change to another width, down reaches the end of the text and up reaches (0, 0), with no panic. The byte stays a char boundary: it is set only from row starts, and `Show` and each other `self.view =` build a new view at (0, 0). Mutants m10-m14 and m27 (a page of height - 1) are killed. Release, 400x50, load 8-14: a frame with no window 0.68 ms; with the window open 0.80-1.39 ms for one line of 1,000,000 bytes (ASCII, Cyrillic, CJK), 90,000 short lines, 13,000 lines of 84 bytes, and 2,000 mixed short and long lines; `down`, `page down` and `home` 0.12-0.32 ms. The wheel moves one row: (89999, 0) to (89984, 0) after 15 steps up. Moves up near the end of a long line that is not ASCII take 4-8 ms (W2R-13), and the wheel has no test (W2R-14). |
| W2R-10 | 9b7647dc: `fit_label` folds each run of white space and control chars into one space and cuts a long title with `…` before ` · N lines`; `LABEL_GAP` leaves room for the corners, the close button and one cell | a critic with a new context that did not write the fix | accepted | A probe of `fit_label` with titles of CJK, ZWJ families, combining marks, ESC and BEL with CR LF, a title with ` · ` in it, and 80-char titles, at 0-69 cells. The label is never wider than its cells (1 at 0 cells). The count stays whenever it fits with the `…`. A wide char is never cut in half: the cut takes whole chars while their cells fit, for example `↩ Read 日本語のファ… · 3 lines` at 30. A family counts 6 cells in the cut, so such a title is cut earlier than it must be; this does no harm. After the ESC its `[31m` stays as text. `a_long_title_keeps_the_count_of_lines_in_sight` shows the count on the screen, and m17 and m19 are killed; the edge mutants m18 and m20 survive (W2R-14). |
| W2R-11 | 9b7647dc: `the_width_is_the_widest_line` (lines of 3, 10 and 5 cells) and `an_empty_line_is_a_row_of_the_window` | a critic with a new context that did not write the fix | accepted | The mutants of the review are killed: `min` for `max` in `widest` (m24) by `the_width_is_the_widest_line`, and an empty line with no row (m9) by `an_empty_line_is_a_row_of_the_window` and `a_line_wraps_at_its_words`. The tests name CLAUDE-49. |
| W2R-12 | 05dc54bb: `marks` gives the extended grapheme clusters (`unicode-segmentation` 1.13.3, a direct dependency), each with `UnicodeWidthStr::width`, 0 with a control char; a fast path for simple chars (Latin, Greek, Cyrillic, kana, CJK, Hangul syllables) | a critic with a new context that did not write the fix | accepted | A unit probe compared each cluster and each row with ratatui (`graphemes`, `CellWidth::cell_width`) for 17 texts at widths 1-20: flags, emoji with skin tones, a tag flag, keycaps, ZWJ families, Devanagari and Tamil conjuncts, `a` + ZWJ + tab or ESC, CJK, Hangul with a trailing jamo, an Arabic prepend, CR LF. No row starts or ends inside a cluster, and no row of more than one cluster is wider than the window but for its trailing white space, which is by design. Only halfwidth katakana with a sound mark differ (W2R-16). A proptest of 4,000 cases with a wider alphabet (soft hyphen, U+0483, U+0489, jamo, VS16, U+3099, U+FF9E, U+0600, CR, LF, ESC) finds no difference between the simple and the ASCII paths and the clusters. `a_row_holds_whole_clusters` passes; m13, m14, m15, m19 are killed; m16 (white space by the last char of a cluster) survives: it differs only for white space with a mark after it. |
| W2R-13 | 05dc54bb: `RowStarts` keeps the row starts of one line at one width; `back` walks up by them; `Bottom` uses them | a critic with a new context that did not write the fix | accepted | Release, load 13-24, at the bottom of one line of 1,000,000 bytes: `up`, `page up` and the wheel (the same `Rows(-1)`) take 0.00 ms for Cyrillic words, Cyrillic with no space, CJK and ASCII (before 8.0 / 5.8 / 3.8 / 0.9 ms); the first `end` 2.6-2.9 / 2.7 / 2.0 / 0.4 ms; the rows of a frame 0.00-0.05 ms. The cache follows the width (`a_move_up_does_not_wrap_its_line_again`; m11 killed) and the line (m12 killed by `a_page_moves_by_the_rows_that_show`); a new text is a new `ChipView` with an empty cache, and no code changes `lines` in place. A proptest of 512 cases with the cache: each row down, back up and by pages, at three widths, and up to the top after a change of width. Left: a move up at the first row of a long line wraps it again, and text with emoji or combining marks costs 18 ms for the first wrap (W2R-15). |
| W2R-14 | 05dc54bb + 5e778a2a: `the_wheel_and_the_keys_move_by_the_rows_on_the_screen`, `wide_marks_and_control_chars`, DEL in the proptest, `a_count_as_wide_as_the_room_is_cut_too`, the gap cell in `a_long_title_keeps_the_count_of_lines_in_sight` | a critic with a new context that did not write the fix | accepted | Killed with the two commits: a key width of + 1 (w15) and the wheel up as down (w16) by the wheel test, `<=` for the count (w18) by the new label test, no gap before the button (w20) by the long title test, DEL in the ASCII path (w26) by the proptest, control chars with their own width (m15) by `wide_marks_and_control_chars`. A mark wider than the row: `日本` at width 1 gives `日`, `本`. At 05dc54bb alone the long title test fails (W2R-17). |
| W2R-15 | 2479eb96: `back` does not wrap the line of the scroll at its first byte; `RowStarts` keeps the row starts of two lines (the line of the scroll and the line above); `mixed_row_end` takes a simple char before a simple char as a cluster of its own, with no work of the clusters; test `a_move_up_at_the_edge_of_two_lines_wraps_once` | a critic with a new context that did not write the fix | accepted | Release, lines of 1,000,000 bytes, widths 76 and 196, median of 15, 2479eb96 and 5e778a2a in turns at load 2-6. `up` at the first row of a long line under a short one: 0.000 ms (5e778a2a 0.6-18.2 ms). At the edge of two long lines the first `up` wraps the line above once: Cyrillic 2.7-2.8 ms, CJK 2.0-2.1, ASCII 0.4, emoji with skin tones and combining marks 12.1-12.4 (5e778a2a 5.1-5.6, 3.9-4.1, 1.2-1.4, 34.6-36.4); then each `up` and `down` there 0.001-0.014 ms (5e778a2a the same as the first). Warm `up` and `page up` 0.000 ms. First `end` and the first move after a new width: Cyrillic 2.6-2.9 ms, CJK 2.0-2.1, ASCII 0.4, emoji and marks 11.9-12.4 (5e778a2a 17.0-18.4). R1 (a wrap at the first byte) and R2 (one line kept) fail the new test; R3 (a simple char before a mark taken alone) fails the proptest; R5 (no fast path) survives, as it changes only the time. The first wrap of 1 MB of emoji and marks is still over 8 ms; the plan holds it as concern C33 for the user. |
| W2R-16 | 2479eb96: `cells` takes the cells of a cluster from `ratatui::buffer::CellWidth::cell_width`, 0 with a control char | a critic with a new context that did not write the fix | accepted | `a_row_holds_whole_clusters` asserts `ｶﾞｶﾞｶﾞ` and `ｶﾞｶﾞ` at width 10 and rows within the cells of ratatui for two mixed texts at widths 2-7; R4 (`UnicodeWidthStr::width` again) fails it. A critic probe draws each row of 5 texts (`ｶﾞ`, `ﾊﾟｶﾞﾞ`, a lone `ﾞ` after Latin, `ｶﾞ` with CJK, flags, emoji with skin tone and combining marks, a ZWJ family with `ｶﾞ`) at widths 2-13 into a ratatui `Buffer` with `set_stringn`: no row draws more cells than the width, but for a single cluster wider than the row; the rows hold the whole text. A white space that ends a row can be one cell past the width, as before, and the draw cuts it. |
| W2R-17 | New in the fix review of 05dc54bb. | a critic with a new context that did not write the fix | open | `cargo nextest run` at 05dc54bb; the test with the change of 5e778a2a. |
| W2R-17 | 5e778a2a: `a_long_title_keeps_the_count_of_lines_in_sight` asks for `… · 1 line ─ [ esc close ]`, the border cell that the screen draws between the label and the close button | a critic with a new context that did not write the fix | accepted | fix review of 5e778a2a, judged on b7802096: accepted. The test passes in the whole suite (2,675 passed, 8 skipped, worktree `critic-s0-g5`). `LABEL_GAP` with no cell between the label and the button (w20) fails it, so the new text still pins the gap. 05dc54bb itself stays a commit with a failing test; history cannot change, and the finding asks for no more fix. |

## Checks run

At 626de8e0, in a separate worktree, while other agents used the machine:

- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo nextest run`: 2,241 tests passed, 7 skipped.
- `cargo test --doc`: passed.
- `tests/doc_limits.rs`, `tests/code_size.rs` and `tests/traceability.rs` pass in that run; the
  largest touched source files have 294 lines (`files_state.rs`, `cmd.rs`); the new tests name
  their requirements.
- The probes named under Scope, in release for the timings (W2R-1, W2R-2).
- Ten manual mutants with the focused tests (Mutations).
- All probes and mutants were removed after the review; the worktree has no change.

At 4d90ff49 (the fix review), in a separate worktree, load average 11 to 86 from other agents:

- `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run`: 2,270 tests passed, 7
  skipped. `cargo test --doc`: passed. 1 min 40 s for the three at load 50-60.
- `tests/code_size.rs` passes; the touched files have at most 167 lines (`files_open.rs`), and the
  new functions are short. The new tests name INTER-10, INTER-15, CLAUDE-50, BUDGET-1 and ACT-16.
- A golden probe at 4d90ff49 and at cb2deed2: `Msg::Show` with 11 texts (short lines, wrapped
  words, a 500-char word, CJK, emoji, family emoji, combining marks, tabs, empty lines, 100 lines,
  mixed long and short lines), text columns of 30, 50 and 80 cells, terminal 120x30, after open,
  `down`, `page down`, `end`, `page up` and `home`. Same screens for the short lines, tabs, empty
  lines and 100 lines; the top of the window is the same for all texts but combining marks and
  family emoji (W2R-8); after a scroll, wrapped texts differ because the scroll counts lines now
  (W2R-2, W2R-9).
- A label probe through the click on the file of a step: a title with a tab, a line break and an
  escape, and a title of 500 chars (W2R-10).
- A release probe: the frame of 400x50 with the window open, a key and a frame, the frame after
  `end`, the time of `Show`, and the mouse-up cycle of the click (W2R-1).
- Mutants with the tests of `chip_view`, `window` and `tool_events` and the binaries `chip_view`,
  `interactivity`, `chat_flows` and `layout`: on the draw, `>=` to `>` in `wrapped_rows`, no row
  cap, `<=` in `shown_lines`, no cut, a cut of half, no `.max(1)` (survives, W2R-11), `+ 1` for
  `+ 2` in the height, the scroll ignored, no text column cap (survives; older than W2); on the
  model, `min` for `max` in `widest` (survives the whole suite, W2R-11), `· 1 lines`, all lines to
  the chip, `CHIP_LINES = 199`; and the three surviving mutants of the review (killed). 13 of 16
  killed.
- All probes and mutants were removed after the review; the worktree has no change.

At 9b7647dc (the fix review of W2R-8 to W2R-11), in a separate worktree, load average 7 to 77
from other agents:

- `cargo clippy --all-targets -- -D warnings`: clean, 31 s. `cargo nextest run`: 2,298 tests
  passed, 7 skipped, 81 s at load 20-36. `cargo test --doc`: passed.
- `tests/code_size.rs` passes. `chip_rows.rs` has 121 lines, its longest function 18 lines;
  `ui/chip_view.rs` has 119 lines. The new tests name CLAUDE-48, CLAUDE-49, CLAUDE-50, INTER-15 and
  BUDGET-1, and `tests/traceability.rs` passes.
- A unit probe: the rows of 21 texts against the clusters that ratatui draws, at widths 1-20
  (W2R-8, W2R-12). A proptest of 4,000 cases of mixed text: the ASCII fast path against the marks
  at each mark boundary, with no difference. A second proptest of 4,000 cases: each row reached
  down, up and by pages, and after a change of width (W2R-9).
- A probe of `fit_label` at 0-69 cells with wide chars, families, combining marks and control
  chars (W2R-10).
- A release probe at 400x50: frames with no window and with the window open for 8 outputs, each
  scroll key and the wheel, timed apart from the frame (W2R-9, W2R-13).
- 24 mutants with the tests of `chip_view` and `chip_rows` and the binary `interactivity`: no ZWJ
  join (killed), a control mark with its own width (m3, survives), control chars as one cell (m4,
  survives), no `cells > 0` guard (m5, survives), a break before the space that overflows, the
  ASCII end at a space, a look-ahead of one byte (killed by the proptest), no row for an empty
  line, `Rows(n)` moving n - 1, `Bottom` at the first row of the last line, `<=` and no `rev` in
  `rows_before` (killed), a page of 10 and of height - 1 (killed), a key width of + 1 (m15) and
  + 2 (m21) (survive), the wheel up as down (m16, survives), the label `used < room` (killed),
  `<=` for the count (m18, survives), no fold (killed), no gap before the button (m20, survives),
  no `take` in `wrapped_rows` (killed), `min` for `max` in `widest` (killed), DEL in the fast path
  (m26, survives). 15 of 24 killed (W2R-14).
- All probes and mutants were removed after the review; the worktree has no change.

At 05dc54bb and 5e778a2a (the fix review of W2R-12 to W2R-14), in the worktree `critic-s0-s71e`,
load average 8 to 69 from other agents:

- `cargo clippy --all-targets -- -D warnings`: clean, 2 min 4 s. `cargo nextest run
  --no-fail-fast` at 05dc54bb: 2,331 tests, 2,330 passed, 1 failed (W2R-17), 7 skipped, 43 s.
  With the test changes of 5e778a2a applied, the failed test and the new label test pass.
  `cargo test --doc`: passed.
- `tests/code_size.rs` passes: `chip_rows.rs` has 173 lines, its longest function 19 lines. The
  new tests name CLAUDE-48, CLAUDE-50, BUDGET-1 and INTER-15.
- W2R-14 as a whole: 05dc54bb brings the tests of the wheel, the width of the keys, a mark wider
  than the row, control chars and DEL; 5e778a2a brings the label at the edge of the count and the
  gap before the button. All mutants of the review that survived are killed now (row W2R-14).
- A unit probe of 17 texts against ratatui at widths 1-20 (W2R-12, W2R-16). A proptest of 4,000
  cases: the simple and ASCII paths against the clusters, with a wider alphabet. A proptest of 512
  cases of the scroll with the cache.
- A release probe of `end`, `up`, `page up`, `down`, a frame, a move after a new width, and moves
  at the first row of a long line and at the edge of two long lines, for five texts of 1,000,000
  bytes at widths 76 and 196 (W2R-13, W2R-15); 1 min 11 s for the build and the run.
- Mutants with the 366 focused tests (also the binaries `interactivity`, `new_note`,
  `document_text`, `core_messages`): m11-m17, m19 on the rows, w15, w16, w18, w20, w26 of W2R-14.
  12 of 13 killed; m16 survives (near equal).
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 2479eb96 (W2R-15, W2R-16), in the worktree `critic-s0-p68` (detached at 2479eb96),
while other agents used the machine:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  clean; 2,340 tests passed, 7 skipped; doc tests pass. 128 s, load 18-58.
- `chip_rows.rs` 209 lines; `mixed_row_end` 20 lines, `starts_of` 15.
- A release probe of the chip window on lines of 1,000,000 bytes (Cyrillic words, Cyrillic with
  no space, CJK, ASCII, Cyrillic with emoji with skin tone and combining marks), widths 76 and
  196, median of 15: first `end`, warm `up`, `page up`, `up` at the top of a long line, `up` at
  the edge of two long lines (first and again), `up` after a new width; at 2479eb96 and with the
  `chip_rows.rs` of 5e778a2a, load 2-6 (W2R-15).
- A unit probe that draws the rows into a ratatui `Buffer` (W2R-16).
- Mutants R1-R5 of `chip_rows.rs`, each with the 13 tests of `chip_rows`: R5 survives (time only).
- All probes were removed after the review; `cargo clean` of the review target.

Fix review of 5e778a2a for W2R-17 (worktree `critic-s0-g5`, detached at b7802096):

- `cargo nextest run --no-fail-fast -j 16`: 2,675 passed, 8 skipped. Mutant w20 (no gap cell in
  `LABEL_GAP`) on the tests that match `chip|title|label`: killed by
  `a_long_title_keeps_the_count_of_lines_in_sight`.
