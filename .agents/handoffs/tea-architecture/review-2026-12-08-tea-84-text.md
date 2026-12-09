---
status: "completed"
date: "2026-12-08"
scope: "branch tea-architecture, final review part 8.4c: git diff 44ae58ee..3f9d860f in src/text, the decoration cache, the inks of the theme (W5) and W2"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: tea-architecture 8.4c, the text, the decoration and the inks

This review is part 8.4c of the final review of the branch before it becomes one commit on
`main`. It looks across the commits for defects that a review of single commits cannot see. The
decoration cache of documents keeps its colors through edits, undo, reload, resize and a theme
change, and the annotations follow their lines. The review found two medium defects: the chat
still highlights code in `update`, and the line that a key edits loses its colors on each key. It
also found three low defects: unreachable branches in the paint, highlight asks that no test
checks, and two acceptance tests that the specifications call "not written yet".

## Scope

Reviewed: `src/text/decor*.rs`, `src/text/ink.rs`, `src/text/markdown/{kept_code,kept_notes,
kept_live,change,code,split,fence,blocks}.rs`, `src/text/code.rs`, `src/core/ui/{ink,read,
read_window,write_window}.rs`, `src/core/app/{decor_ask,delta_ask,steps,files_open}.rs`,
`src/core/editor/{geometry_notes,writer_notes}.rs`, `src/core/transcript/{lay,laid_follow}.rs`,
`tests/decoration.rs`, `tests/annotations.rs`, the INTER-15 tests of `tests/interactivity.rs`, and
DOC-3, DOC-6, DOC-19 to DOC-24, VIEW-4 to VIEW-7, ASYNC-4, ACT-16 and INTER-15.

Not reviewed: the findings of the single-commit reviews of 2026-12-03 to 2026-12-08, which this
review does not repeat (for example W2R-3, the unbounded sum of the kept step outputs, and D26-16
to D26-21, the costs of the asks of a fence).

Probes, all outside the commit and removed after the review:

- `tests/probe_84c_chat.rs` (release): `markdown::inked` and `markdown::count_rows` of an agent
  message with a rust fence of 50 to 3,000 fresh lines.
- `tests/probe_84c_stream.rs` (release): a thread on a screen of 160 x 50; the agent streams a
  rust fence of 200 lines, one line for each `Event::Text`; the time of the event, of
  `Msg::Frame`, and of the draw after each line. The same with the fence language `none`.
- `tests/probe_84c_flash.rs`: a rust file of 300 lines in write mode; the italic cells of the
  cursor row and of the next row before a key, after the key before the answer of the highlight,
  and after the answer.
- 14 hand mutants of `decor_paint.rs`, `decor_fill.rs`, `decor.rs`, `kept_code.rs` and
  `decor_ask.rs`, run against the library tests and the integration tests `decoration`,
  `document_text`, `view`, `float`, `core_update`, `annotations` and `layout`; M13 and M14 also
  against the whole suite (2,692 tests).

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| B4C-1 | medium   | `src/core/transcript/lay.rs:103`, `src/text/markdown/split.rs:120`, `src/text/markdown/split.rs:193`, `src/core/transcript/laid_follow.rs:245` | The layout of an agent message highlights its fences in `update`; while the agent streams code, each event lays and highlights the whole message again: 4-27 ms per cycle, over 8 ms in 129 of 200 cycles. | ASYNC-4, BUDGET-1 | fixed (2a90aad5, 9b778114; fix review accepted) |
| B4C-2 | medium   | `src/text/decor.rs:189`, `src/text/decor.rs:224`, `src/text/decor_paint.rs:49` | The last kinds of a line are keyed by its text, so the line that a key edits has none: it shows plain on each key until the answer of the highlight. The `resize` branch that should color it is unreachable. | VIEW-7 | fixed (2a90aad5; fix review accepted) |
| B4C-3 | low      | `src/text/decor_paint.rs:42`, `src/text/decor_paint.rs:45`, `src/text/markdown/mod.rs:210` | The paint filters lines with a diff mark and checks the length of current kinds; no input reaches either branch, and the mutants that remove them survive. | - | fixed (2a90aad5; fix review accepted) |
| B4C-4 | low      | `src/core/app/decor_ask.rs:16`, `src/core/app/decor_ask.rs:17`, `src/core/app/decor_ask.rs:26` | No test checks the highlight asks for the float, for the preview of the find panel, or for the rows around the screen: each mutant that removes one passes the whole suite. | DOC-3, DOC-6 | fixed (2a90aad5; fix review accepted) |
| B4C-5 | low      | `docs/zendo/internals/document/document.md:84`, `docs/zendo/internals/async-io.md:88` | The specifications say that `the_highlight_moves_nothing` and `a_heavy_calculation_is_a_command` are unit tests that are "not written yet"; both are integration tests in `tests/decoration.rs`. | DOC-3, ASYNC-4 | fixed (a58c46be: the user approved the removal on 2026-12-08; the review of a58c46be found that every named test exists) |
| B4C-6 | low      | `src/text/decor_chat.rs`, `src/text/decor_last.rs` (the last kinds of chat code) | The last kinds of a line of chat code are keyed by the index of its item in its thread, so two threads can share them: a new streamed line can show the colors of a line of another thread until its answer comes. Found in the fix of B4C-1. | VIEW-7 | fixed (9b778114; fix review accepted) |
| B4C-10 | medium  | `src/text/markdown/split.rs:190`, `src/text/markdown/split.rs:216`, `src/text/markdown/code.rs:43`, `src/core/transcript/lay.rs:127` | An agent message whose first line is `---` is laid as front matter, and `front_pieces` highlights it as YAML in `update` on each lay: 45,150 lines parsed in the loop over 301 streamed events, median 28 ms, max 68 ms a cycle. | ASYNC-4, BUDGET-1 | fixed (9b778114; fix review accepted) |
| B4C-11 | medium  | `src/core/app/decor_ask.rs:31`, `src/core/app/decor_ask.rs:33`, `src/core/app/decor_ask.rs:35`, `src/core/ui/thread.rs:18` | The session view that waits draws the end of the thread, but the asks follow the window of the chat pane, or the thread of the last fit of the pane: after a scroll up of the chat, or with no fit of the pane, the code of the view stays plain while the view waits. | DOC-3, VIEW-7, HANDOFF-1 | fixed (9b778114; fix review accepted) |
| B4C-12 | low     | `src/text/decor_paint.rs:36`, `src/text/decor_last.rs:17` | A line that a paste puts above other lines gets the last kinds of its place, which are the kinds of the line that moved down: it shows wrong colors until the answer. An undo or a reload that adds lines takes the same lookup. | DOC-6, VIEW-7 | fixed (9b778114; fix review accepted) |
| B4C-13 | low     | `src/core/app/work.rs:67` | The lay of a recap renders it with `markdown::inked`, which highlights its fences in `update`: a recap with a fence of 200 lines parses 200 lines in the start step of the app. | ASYNC-4, VIEW-4 | fixed (9b778114; fix review accepted) |
| B4C-20 | low     | `src/core/app/shown.rs:105`, `src/core/app/shown.rs:211`, `src/core/app/shown_tests.rs:94` | The test of the fix of B4C-6 checks only `chat_doc`. No test checks that the asks and the paint of chat code pass the items of their thread: with `chat_doc(None, i)` in `shown.rs`, all threads share the keys again, and the library, `decoration` and `handoff` tests pass. | VIEW-7 | fixed (0fd72d01; fix review accepted) |
| B4C-21 | low     | `src/text/markdown/split.rs:188-191`, `src/text/markdown/code.rs:43-50` | The model of a note still lays its front matter with `front_pieces`, which highlights it as YAML in `update`: each key in the front matter parses all its lines on the loop. Release, a key with its frame and draw: 20 lines 1.54 ms, 60 lines 6.19 ms, 300 lines 16.0 ms. | ASYNC-4, BUDGET-1 | fixed (0fd72d01; fix review accepted) |
| B4C-30 | low     | `src/text/markdown/starts.rs:41-51`, `src/text/align.rs:126`, `src/text/markdown/wrap.rs:30`, `src/text/decor_paint.rs:66-69` | When a front matter line has a word longer than a row, the hard break can put a space at the start of the next row. The start of that row in the source skips the space, so the paint puts the kinds of the row one char to the left. | DOC-3, NOTE-2 | fixed (4d4227c2; fix review accepted) |

### B4C-1: the chat highlights code in `update`

`agent_inked` calls `markdown::inked`, which starts from `Parse::start` with `colors: true`. So
`render_from` calls `code_pieces`, and syntect runs on each fence of the message. The transcript
lays an item when it enters the window (`laid_follow.rs:245`), and again after each change of
its text. The lay runs in `update`, in `Msg::Frame` (`fit_shown`) or in the fit after input.
Plan item 6.4.3 lists "the transcript still highlights in `update`" as left, but no later plan
item carries it.

Probe, release:

| Agent message | `inked` (with colors) | `count_rows` (no colors) |
| ------------- | --------------------- | ------------------------ |
| 50 fresh lines of rust   | 20.7 ms  | 0.08 ms |
| 200 fresh lines          | 85.1 ms  | 0.29 ms |
| 1,000 fresh lines        | 433.5 ms | 1.26 ms |
| 3,000 fresh lines        | 887.9 ms | 3.89 ms |

Streamed, one line for each event, 200 lines: `update` of the event 0.01-0.97 ms, `Msg::Frame`
4.0-27.2 ms (the first event 27.2 ms, then 4-15 ms). 129 of 200 cycles took more than 8 ms. With
the fence language `none`, `Msg::Frame` took 0.04-0.45 ms and no cycle took more than 8 ms. The
static cache of the fence pieces (`fence.rs`) only saves the lines that came before. The test
`a_heavy_calculation_is_a_command` checks only a code file, so it does not see this.

Suggested fix: lay the agent messages with no colors of code (the light parse that `count_rows`
uses). Give the fences of the laid window a highlight ask, as `decor_ask` does for documents, and
paint the rows from `Decor` in the view. Add a test that a streamed fence highlights no line in
`update`.

### B4C-2: the edited line goes plain on each key

`Decor::last` and `line_key` key the last kinds by the language, the document and the text of the
line. A key changes the text of its line, so that line has no current kinds and no last kinds.
The other lines of the chunk keep their colors. `Lit::paint` has
`each.resize(chars.len(), Kind::Plain)` with the comment "the last kinds of an edited line cover
its chars as they are now". That branch is unreachable: last kinds under the same text always
have the same length. Mutant M7 (return none in place of the resize) passes all 1,906 tests of
the set.

Probe: write mode, cursor on the line `let v5 = 5; // the comment of line 5`, and the key `x`.

| Moment | Italic cells on the edited row | On the next row |
| ------ | ------------------------------ | --------------- |
| Before the key                    | 24 | 24 |
| After the key, before the answer  | 0  | 24 |
| After the answer                  | 24 | -  |

In the loop the frame after the key draws before the parse of the chunk ends. So the line that the
user types in loses its colors and gets them back on each key. The test
`a_key_in_code_keeps_the_kinds_of_its_chunk_until_the_new_ones_come` checks only the rows that the
key did not change.

Suggested fix: keep the last kinds also under the place of the line (the document and the line
number), and use them after the kinds under the text; then `resize` covers the edited chars as the
comment says. Another way: map the old line through the change of the model. Add a test that the
edited row keeps its italic cells before the answer.

### B4C-3: unreachable branches in the paint

Only `markdown::diff_lines` makes `Mark::Added` and `Mark::Removed`, and only a test calls it. So
the filter `src.1 == Mark::None` at `decor_paint.rs:42` never drops a line: mutant M2 (no filter)
passes. The check `*now && each.len() != chars.len()` at `decor_paint.rs:45` cannot be true,
because a chunk has kinds only for the lines of its hash: mutant M4 (no check) passes.

Suggested fix: remove `diff_lines` and the branches that read the marks, or keep them with a
test that reaches them. Make the length check a `debug_assert!`, or remove it.

### B4C-4: highlight asks that no test checks

`decor_ask::ask` asks for the float (`Pass::Screen`), for the preview of the find panel, and for
two screens around the scroll. Each mutant below passes:

- M13: no ask for the preview of the find panel. The whole suite passes (2,692 tests).
- M14: no ask for the float. The whole suite passes.
- M12: the ask covers only `scroll..scroll + h`, not two screens above and below. The set passes.

With M13 or M14 the user sees the code of the preview or of the float plain forever, and no test
fails.

Suggested fix: add a test for each: the code of the float and the code of the find preview get
their kinds after the answer of the frame's asks, and a page down after a settled frame shows
colored code before a new answer.

### B4C-5: the specifications name written tests as not written

`document.md` names `the_highlight_moves_nothing` a "unit test, not written yet", and
`async-io.md` does the same for `a_heavy_calculation_is_a_command`. Both exist as integration
tests in `tests/decoration.rs`. A reader of the specification believes that DOC-3 and ASYNC-4 have
no acceptance test.

Suggested fix: change the two entries to name the integration test in `tests/decoration.rs`, and
lower the traceability baseline if the check counts them.

### B4C-6: two threads share the last colors of chat code

Location: `src/text/decor_chat.rs`, `src/text/decor_last.rs`.

Severity: low (wrong colors on a new line for one answer). Requirement: VIEW-7. Found in the fix of
B4C-1.

Problem: the last kinds of a line of chat code are kept under the index of its item in the thread,
with no name of the thread. Two threads with an item at the same index share them.

Suggested fix: key the last kinds of chat code by the thread and the item.

### B4C-10: a message that starts with `---` highlights in `update`

Location: `src/text/markdown/split.rs:190` (the light parse keeps `front_pieces`),
`src/text/markdown/split.rs:216` (`count_rows`), `src/text/markdown/code.rs:43`,
`src/core/transcript/lay.rs:127` (`agent_laid`).

Severity: medium. Requirement: ASYNC-4, BUDGET-1.

Problem: `agent_laid` lays a message with `Parse::start(false)`, so a first line `---` opens the
front matter, which goes to the next `---` or to the end of the message. The light parse keeps the
YAML pieces of the front matter, and `highlight::pieces` caches them under the hash of all the
lines, so each streamed event parses the whole front matter again in `update`. Probe, release: a
message of `---` and then 300 lines of prose, one line for each event, event and `Msg::Frame`:
45,150 lines parsed on the loop, median 27.4-28.6 ms, max 51.6-68.0 ms, 258 of 301 cycles over
8 ms. The fence path of the fix has no such cost.

Suggested fix: lay the messages of the chat with no front matter (a first `---` is a rule), or
ask the highlight of the front matter through `Code` as for a fence, and wrap it with no pieces.
Add a streamed `---` case to `a_streamed_fence_highlights_no_line_in_the_loop`.

### B4C-11: the session view that waits keeps its code plain

Location: `src/core/app/decor_ask.rs:31` to `:37`, `src/core/ui/thread.rs:18`.

Severity: medium. Requirement: DOC-3, VIEW-7, HANDOFF-1.

Problem: the draw of the session view that waits paints `ChatView::tail` of the thread of
`info::key`. The asks read `ChatView::rows`, the rows of the thread of the last fit of the pane.
While the pane is open (`shown()`), also in the view that waits, they ask around
`start_rows` of the pane, not at the end. Probes (release, 40 streamed lines of rust, then three
frames with their answers): pane at the end, 335 italic cells on 20 rows of comments; pane
scrolled up by 400 rows before `ctrl-o`, 0 cells; pane never fitted, 0 cells. Before the fix the
tail was always colored, so this is a regression. Mutant MB (no ask in the `Base::Hold` branch)
fails no test of the library, `decoration` or `handoff`.

Suggested fix: test `Base::Hold` first, and ask from the rows that `panel_tail` draws, at their
end. Add a test with the pane scrolled up and one with no fit of the pane, so that MB fails.

### B4C-12: an inserted line takes the colors of the line that moved down

Location: `src/text/decor_paint.rs:36` (`lines_of`), `src/text/decor_last.rs:17` (`last_at`).

Severity: low (wrong colors until one answer). Requirement: DOC-6, VIEW-7.

Problem: a line with no kinds under its text gets the last kinds of its place. After a paste, an
undo or a reload adds lines above, the place holds the kinds of another line. Probe: write mode at
the start of `// a comment 0`, paste `let fresh_value_here = 2;\n`, `Msg::Frame`, draw before the
answer: the new code line has 14 italic cells (the kinds of the comment); after the answer 0.
Before the fix this line was plain.

Suggested fix: use the kinds of the place only for a line whose place the last edit changed in
its text (the cursor line), or map the old lines through the change. Add a test of a pasted line.

### B4C-13: the recap highlights its fences in `update`

Location: `src/core/app/work.rs:67` (`lay_recap`).

Severity: low (once for each recap text and width; the fence cache keeps the pieces). Requirement:
ASYNC-4, VIEW-4.

Problem: `lay_recap` runs in `update` and calls `markdown::inked`, which highlights the fences of
the recap. Probe: a recap with a fence of 200 lines of rust: the start of the app parsed 200 lines
on the loop thread (199 ms with the load of the syntaxes); a resize parsed none.

Suggested fix: lay the recap with `inked_light` and paint its code from `Decor` as the chat does.

### B4C-20: no test checks the thread of chat code in the view

Location: `src/core/app/shown.rs:105` (`Shown::asks`), `src/core/app/shown.rs:211` (the paint),
`src/core/app/shown_tests.rs:94`.

Severity: low (a test gap). Requirement: VIEW-7. Found in the fix review of 9b778114.

Problem: `the_code_of_a_message_is_of_its_thread_and_its_item` calls `chat_doc` with two lists of
items. It does not check that the asks and the paint of the view pass the items of their thread.
Mutant: `chat_doc(self.items, i)` to `chat_doc(None, i)` in both places, which is the key of
2a90aad5 again. The library, `decoration` and `handoff` tests pass (1,815 passed).

Suggested fix: a test with two threads: the first gets the answer of a fence; the item at the same
index of the second streams another line at the same place; the draw before its answer shows that
line plain.

### B4C-21: the front matter of a note highlights in `update`

Location: `src/text/markdown/split.rs:188-191` (`render_from` keeps `front_pieces` in the light
parse), `src/text/markdown/code.rs:43-50` (`front_pieces`).

Severity: low (a long front matter is rare). Requirement: ASYNC-4, BUDGET-1. Found in the fix
review of 9b778114. Plan item 6.4.3 lists it as left ("front matter keeps its highlight on the
loop"), but no later plan item carries it.

Problem: the model of a document lays its first block with the light parse, which keeps the YAML
pieces of the front matter, because a long line of it wraps by them. `highlight::pieces` caches
them under the hash of all the lines, so each key in the front matter parses the whole front
matter again in `update`. Probe (release, a temporary test in `tests/decoration.rs`, removed):
write mode, ten keys on the second line of the front matter, each key with `Msg::Frame` and a
draw: 20 lines, 20 lines parsed on the loop for each key, max 1.54 ms; 60 lines, 60, max 6.19 ms;
300 lines, 300, max 16.0 ms.

Suggested fix: wrap the front matter with no pieces, as `count_rows` does for the chat, and paint
its kinds from `Decor` as for a fence; or put the exception into the plan for the user.

### B4C-30: a hard break in the front matter moves the colors of a row

Location: `src/text/markdown/starts.rs:41-51` (`row_starts`), `src/text/align.rs:126`
(`joined_view`), `src/text/markdown/wrap.rs:30` (the hard break), `src/text/decor_paint.rs:66-69`.

Severity: low (a color one char off, on a rare line). Requirement: DOC-3, NOTE-2. Found in the fix
review of 0fd72d01; it is a regression of that commit.

Problem: since 0fd72d01 the view paints the kinds of the front matter on the rows of the model, by
the start of each row in the source. `wrap_with` hard-breaks a word that is longer than a row at
any char, so a row can start with the space after that word. `joined_view` drops the spaces at the
start of a row after the first, and `row_starts` gives the char after the space as the start of the
row. `Lit::paint` then takes the kinds from that char, while the row shows the space first: each
cell of the row gets the kind of the char after it. Probe (a temporary test, removed): a screen of
80 columns, the front matter line `k: "<146 x>" # tail comment words here`. The comment row shows
` # tail comment words here`, and the italic cells are the space and `# tail comment words her`;
the last `e` is plain. At 0fd72d01^ the same probe has the whole comment italic. Lines that wrap at
spaces only (44 break places, read mode and write mode) are painted correctly.

Suggested fix: give the rows of a front matter line their starts by the count of their chars, as
`Renderer::front_line` does for the whole render; or keep the spaces at the start of a row of the
front matter in `row_starts`. Add the probe as a test.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| B4C-6 | - | - | - | Found in the fix of B4C-1. |
| B4C-1 | 2a90aad5: agent messages are laid with no code colors; `Code` (`decor_chat.rs`) asks the highlight of the fences near the window in `decor_ask` and the view paints them from `Decor` | a critic with a new context that did not write the fix | rejected | The fence path meets the budget. Release, 200 streamed lines, event and `Msg::Frame`: median 0.21-0.22 ms, max 0.38 ms, none over 8 ms; with the draw median 0.82-0.87 ms, max 1.03-1.31 ms. A fresh message of 1,000 lines: event 0.02-0.03 ms, frame 1.35-2.09 ms, draw 0.67-0.94 ms, no line parsed on the loop, colored after 2 answers. A growing fence parses only its last chunk (`a_growing_message_parses_the_chunk_of_its_new_line`). Resize and theme keep the cached kinds; the `Lru` bounds hold the cache. Mutants: no chat asks (MA), no paint in `chat.rs` (MC) and a colored layout (ME) each fail `a_streamed_fence_highlights_no_line_in_the_loop`; no paint in `panel_tail` (MD) fails `the_tail_is_the_end_of_the_rows`. Rejected for the regression B4C-11: the session view that waits stays plain after a scroll up of the pane, and MB survives. B4C-10 is a remaining path of ASYNC-4 in the chat. |
| B4C-2 | 2a90aad5: the last kinds are also kept under the place of a line (`decor_last.rs`), used after the kinds under the text | a critic with a new context that did not write the fix | accepted | Mutant MF (no kinds of the place) fails `the_edited_line_keeps_its_colors_until_the_new_ones_come`. The `resize` branch now covers the edited line. A line that a paste puts above takes the kinds of the line that moved down until the answer: recorded as B4C-12. |
| B4C-3 | 2a90aad5: `Lit::paint` takes the text with no mark filter; the length check is a `debug_assert!` | a critic with a new context that did not write the fix | accepted | Both branches are gone. `diff_lines` stays, called only by its test in `mod_tests.rs`; the paint no longer reads marks. |
| B4C-4 | 2a90aad5: tests for the asks of a screen down, the find preview and the float | a critic with a new context that did not write the fix | accepted | Each mutant fails exactly its new test against the library, `decoration` and `handoff` (1,786 tests): M12 `a_screen_down_shows_colored_code_before_a_new_answer`, M13 `the_code_of_the_find_preview_gets_its_colors`, M14 `the_code_of_the_float_and_behind_it_gets_its_colors`. |
| B4C-6 | - | a critic with a new context that did not write the fix | confirmed | Probe: thread 1 streams a fence with `// the comment 0` at its first line; in thread 2 the item at the same index streams `let only_here_now = 5;` at the same place: 16 italic cells before the answer, 0 after. The key `chat_doc(i)` also changes when items come before the first one, so the text keys and the place keys of a thread then point at other messages. |
| B4C-10 | - | - | - | New in the fix review of 2a90aad5. |
| B4C-11 | - | - | - | New in the fix review of 2a90aad5. |
| B4C-12 | - | - | - | New in the fix review of 2a90aad5. |
| B4C-13 | - | - | - | New in the fix review of 2a90aad5. |
| B4C-11 | 9b778114: `decor_ask` tests `Base::Hold` first and asks for the end of `ChatView::tail` of the thread of `info::key`, the rows that the session view that waits draws | a critic with a new context that did not write the fix | accepted | MB (no ask in the `Base::Hold` branch) and the `decor_ask.rs` of 2a90aad5 each fail `the_session_view_that_waits_colors_its_code`, which scrolls the pane up by 400 rows. Probes (temporary tests, removed; the draw after one frame whose asks were filled): the pane never fitted, 0 italic cells with the code of 2a90aad5 and 490 now; the pane fitted on session 0 and the view that waits on session 1, 490; the control with the pane at the end, 490. The view that waits covers the whole screen, so the pane needs no asks then. |
| B4C-1 | 9b778114 (with B4C-10, B4C-11 and B4C-13) | a critic with a new context that did not write the fix | accepted | The regression B4C-11 is fixed, and no new path to a highlight in the chat comes. Release, event and `Msg::Frame` (with the draw), 3 runs: a fence of 200 streamed lines median 0.14 ms, max 0.29-0.54 ms (0.69 ms, max 1.00-1.69 ms); a front matter of three lines and then the same fence median 0.14-0.15 ms, max 0.31-0.45 ms (0.80 ms, max 1.13-1.61 ms). No line parsed on the loop, none over 8 ms. The paths from `src/core` and the view to syntect: the chat and the recap lay with `inked_light`, `agent_inked` and `render_chat` are for tests only, and `code::inked` has no caller outside `src/text`. The one path left in `update` is the front matter of a note (B4C-21). |
| B4C-6 | 9b778114: `chat_doc` takes the number of the list of the thread (`Items::number`) and the place of the item (`i - fronts`) | a critic with a new context that did not write the fix | accepted | `Threads::entry` gives each new list a new number, and an item that goes before the first one changes no place. The new test fails with the number left out and with `fronts` left out. The mutant `chat_doc(None, i)` in `shown.rs` passes all tests: recorded as B4C-20. |
| B4C-10 | 9b778114: `inked_light` and `count_rows` lay a chat message with no front matter: a first `---` is a rule | a critic with a new context that did not write the fix | accepted | The mutant with the front matter back in `inked_light` fails `a_streamed_message_with_a_rule_first_highlights_no_line_in_the_loop` and the two property tests of the count. Release, `---` and 300 streamed lines, event and `Msg::Frame` (with the draw), 3 runs: lines `keyN: "value N" # a note` median 0.30-0.32 ms, max 0.80-1.13 ms (0.79-0.85 ms, max 1.78-2.13 ms); prose lines that join into one paragraph median 0.91-0.93 ms, max 1.84-2.54 ms (1.46-1.54 ms, max 2.52-3.45 ms). No line parsed on the loop, none over 8 ms; the claim of the commit (median 0.46 ms, max 1.03 ms) is in this range. The plain front matter is the choice in the plan; the count and the lay of the chat agree (property tests), and `Code::of` pairs the fences as the lay does. |
| B4C-12 | 9b778114: the kinds of a place keep the text of their line; `last_at` gives them only when the new text is one edit of it (`one_edit`) | a critic with a new context that did not write the fix | accepted | `one_edit` always true fails `a_pasted_line_takes_no_colors_of_the_line_below`; always false fails `the_edited_line_keeps_its_colors_until_the_new_ones_come`. A typed line keeps its kinds; a line that moved down keeps the kinds of its text; a line that a paste, an undo or a reload puts at a place gets none, unless the two texts differ in one span (for example `}` and `    }`), for one answer. |
| B4C-13 | 9b778114: `lay_recap` lays with `inked_light`; the code of a recap shows plain | a critic with a new context that did not write the fix | accepted | The mutant with `inked` back fails `the_lay_of_a_recap_highlights_no_line`. The plain code of the recap is the choice in the plan; `read.rs` draws the laid rows with no other highlight, and a recap that starts with `---` lays a rule. |
| B4C-20 | - | - | - | New in the fix review of 9b778114. |
| B4C-21 | - | - | - | New in the fix review of 9b778114. |
| B4C-20 | 0fd72d01: the test `the_view_keeps_the_code_of_each_thread_apart` (`shown_tests.rs`) asks and paints the code of two threads through `Shown` | a critic with a new context that did not write the fix | accepted | `chat_doc(None, i)` in `Shown::asks` alone, and in the paint of `shown.rs` alone, each fail this test and no other test (library and `decoration`, 1,817 tests). The first mutant fails the check of the asks; the second fails the check that an edited line keeps the colors of its thread before its answer. |
| B4C-21 | 0fd72d01: the light parse wraps a front matter line by its words with no highlight; `code_runs` gives the body of the front matter as a `yaml` run, and `Lit` paints it, with an indent of 2 on the rows after the first | a critic with a new context that did not write the fix | accepted | No line is parsed on the loop. Release, write mode, 40 keys (`x` and backspace) on the second line of the front matter, each with `Msg::Frame` and the draw, 3 runs: 20 lines median 0.38 ms, max 0.51-0.54 ms; 60 lines median 0.68-0.70 ms, max 0.93-1.07 ms; 300 lines median 1.99-2.05 ms, max 2.77-3.21 ms; 0 lines parsed on the loop. The claim (0.75, 1.17, 3.45 ms) also counts the answer; both are far under 8 ms. Mutants, each restored, against the library and `decoration`: `front_pieces` back in the light parse fails the new test; no `yaml` run (4 tests) and no paint of front rows (4) fail it too; an indent of 0 on the later rows in `Lit::paint` and in `Renderer::front_line` fail the window tests (2 each). The closing `---` in the run (`1..front`) survives; it only colors that line. Probes (temporary tests, removed), each with the same text with and without the colors: 44 word-wrap places in read mode and in write mode; a front matter that a typed `---` opens, that a deleted `-` leaves open to the end of the text, then undo, redo, a resize to 60 columns, read mode and a reload from disk; a note whose whole text is front matter; CJK, emoji and a tab; the find preview. All are right. One regression: a hard break moves the colors of a row (B4C-30). Two things that are not of this commit: the first row of the cursor line in write mode shows no colors, also at 0fd72d01^; the doc comment of `front_pieces` still says that a long line wraps by its pieces. The look change is in the plan for the user. |
| B4C-30 | - | - | - | New in the fix review of 0fd72d01. |
| B4C-30 | 4d4227c2: `Renderer::front_line` records the char where each front matter row starts (`front_rows`), and `starts.rs` gives these counts as the row starts in read mode and in write mode, as for code rows | a critic with a new context that did not write the fix | accepted | Mutant: `cut_rows` with no front rows (the old path through `row_starts`) fails `a_hard_break_in_the_front_matter_keeps_the_colors_in_place`. Probe (a temporary test, removed), widths 10 to 119, read mode and the live block of write mode with the cursor on each front matter line, before and after an edit that changes the wrap: the finding probe; several spaces in a row; three hard breaks in one line; a hard break right before `#`; CJK and emoji, also at the cut; tabs; a line that wraps by words only; and a fence after the front matter. Each painted cell is the cell of the whole render, the row count is the same, and the text of each front matter row is the chars of the source from its start to the next start. Under the mutant the same probe gives 1,487 failures, also for a run of spaces that starts a row. Library and `decoration` tests: 1,826 passed, 7 skipped. |

## Checks run

- Library tests at 3f9d860f: `cargo nextest run --lib`: 1,749 passed, 7 skipped.
- Whole suite under M13 and under M14: 2,692 passed, 8 skipped, each.
- Mutants against the library and the 7 integration tests: M1 (no indent of a fence row) 3
  failures; M2 passes; M3 (a tab as one cell) 4 failures; M4 passes; M5 (no last kinds) 2
  failures; M6 (last kinds before current ones) 5 failures; M7 passes; M8 (no last kinds from a
  cached chunk) 1 failure, an unrelated test of the pty; M9 (no last kinds from a parse) 4
  failures; M10 (last kinds of no document) 1 failure; M11 (fences in the front matter) 2
  failures; M12, M13 and M14 pass.
- The worktree is back at a clean 3f9d860f, and its build folder is cleaned.
- Fix review of 2a90aad5: library, `decoration` and `handoff` tests (dev): 1,786 passed, 7
  skipped. Mutants M12, M13, M14, MA, MC, MD, ME and MF fail one test each; MB fails only an
  unrelated process test (`a_nohup_child_of_the_program_survives_the_end`). Timing probes ran in
  a release build of a probe file that is not committed.
- The worktree of the fix review is back at a clean 2a90aad5, and its build folder is cleaned.
- Fix review of 9b778114: library, `decoration` and `handoff` tests (dev): 1,815 passed, 7
  skipped. Hand mutants, each restored: the front matter back in `inked_light` (3 failures),
  `inked` back in `lay_recap` (1), `one_edit` always true (1) and always false (1), `chat_doc`
  with no number (1) and with no `fronts` (1), MB (1), the `decor_ask.rs` of 2a90aad5 (1),
  `chat_doc(None, i)` in `shown.rs` (none, B4C-20). Probes as temporary tests, removed: the
  session view that waits (never fitted, another session, control), release timings of streamed
  messages, and keys in a front matter (B4C-21). The worktree is back at a clean 9b778114, and its
  build folder is cleaned.
- Fix review of 0fd72d01: library, `decoration` and `handoff` tests (dev): 1,822 passed, 7
  skipped. Eight hand mutants of `shown.rs`, `split.rs`, `kept_code.rs`, `decor_paint.rs` and
  `markdown/mod.rs`, each restored, against the library and `decoration`: seven fail, the closing
  `---` in the `yaml` run passes. Probes as temporary tests, removed: release timings of keys in a
  front matter of 20, 60 and 300 lines; the wrap, the edits, undo, reload and resize of a front
  matter; the probe of B4C-30, also at 0fd72d01^. The worktree is back at a clean 0fd72d01, and
  its build folder is cleaned.
