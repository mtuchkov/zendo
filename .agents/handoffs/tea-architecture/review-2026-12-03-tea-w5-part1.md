---
status: "completed"
date: "2026-12-03"
scope: "commit c4bd50c5 of the branch tea-architecture: step W5.1, the rows of the renderers with no theme (MODEL-7)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: commit c4bd50c5, W5.1, the rows of the renderers with no theme

The review covers the refactor that makes the renderers of markdown and of the chat transcript
give rows with no theme (`Hue`, `Ink`, `Row`) and keeps the functions with a theme as wrappers. It
was done because the commit must change no screen and the repository has no test that proves
equality with the parent. Result: a dump of about 162,000 renders and screens is the same at the
parent and at the commit, cell by cell with the styles; the review found no defect of a screen, one
gap of medium severity in the tests, and five findings of low severity.

## Scope

Reviewed: the commit `c4bd50c5` against its parent `2a3972f8`: `src/text/ink.rs`,
`src/core/ui/ink.rs`, `src/text/markdown/` (`mod.rs`, `inline.rs`, `table.rs`, `wrap.rs`,
`split.rs`, `starts.rs`, `store.rs`, `themed.rs`, `kept_render.rs`, `code.rs`), `src/text/code.rs`,
`src/core/ui/` (`thread.rs`, `thread_ink.rs`, `thread_chips.rs`, `steps.rs`, `questions.rs`), the
new tests, and `tests/ink_source.rs`.

Not reviewed: the two review files that the commit adds under `.agents/handoffs/`, and the plan
text. The time of a render was not measured (a debug build on a busy machine); only counts.

What the review did:

- Equality with the parent. A probe rendered, at both commits and with the functions that take a
  theme, for each theme of `THEMES`:
  - markdown at the widths 20, 37, 80, 120: 186 files (`AGENTS.md`, `docs/**/*.md`), two of them
    again with CRLF, and 400 generated texts (headings, nested lists, tasks, quotes, tables with
    wrapped cells and alignment, fences with a language, with none and with an unknown one, front
    matter, inline code, bold, italic, underline, links, tags, EARS words, CJK, emoji, tabs, long
    words, CRLF, diff marks); in read mode with and with no title, by blocks, in write mode with a
    raw line at up to five places, through `BlockStore`, as a code file, and `raw_rows`: 113,528
    renders. The spans with their styles, the cells of a `Paragraph`, and `rows`, `words`,
    `starts`, `code` are the same.
  - the items of a transcript at the widths 8, 20, 37, 80, 120 (`plain_rows`): 588 messages of the
    agent, 165 of the user with file chips and chat chips, 150 each of blocked, error and info,
    300 runs of tools (pending, running, done, failed, open and closed, with and with no time), 48
    questions with picks: 31,160 renders with the blocks, the steps and the chips. The same.
  - `Kept`: the blocks of each text as a note, with the title skipped and as code, with and with
    no limit of rows: 14,112 states (rows as text, words, starts, code, tags). The same.
    `count_rows` is the number of rows of the read render in all 2,352 cases.
  - whole screens: a chat of 160 items at three sizes, 60 frames each with page moves (720
    frames); seven documents (a mixed note, a code file, five files of `docs/`) at three sizes in
    read and write mode with page moves (2,352 frames). The same, after the digits of the date
    row of a file were masked: that row differs between two runs of one commit.
- The mapping, by reading and by the dump: each style of the old code is an `Ink` (the eleven
  slots, the mix of the stripe, bold, italic, underline, crossed out), a fill is the style of the
  `Line`, a piece with no ink is a raw span, an empty piece stays a span, `Row::on_page` gives what
  the theme with `panel: t.bg` gave (`Kind::style` reads no panel). Ranges in chars held for CJK
  and emoji.
- Cost, mutations and the test-only helpers: see the findings.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| W51X-1 | medium | `src/core/ui/thread_ink_tests.rs:101`, `src/text/markdown/themed_tests.rs:57`, `src/core/ui/thread_tests.rs:31` | No test holds the look of today: five wrong looks pass all 2,102 tests, one of them a clock at the wrong place. | MODEL-7 | fixed (a538d776) |
| W51X-2 | low | `src/text/ink.rs:189` | `Row::with_clock` loses the kind of a piece of code that ends at the place of the clock. | MODEL-7 | fixed (26dbe15d) |
| W51X-3 | low | `tests/ink_source.rs:9`, `tests/ink_source.rs:13`, `tests/ink_source.rs:30` | The source check does not see a theme in `kept_render.rs`, in a new function of a mixed file, or in a `Line` colored with `Stylize`. | MODEL-7 | fixed (a538d776) |
| W51X-4 | low | `src/core/ui/thread.rs:185`, `src/core/ui/mod_tests.rs:10` | The test of CLAUDE-24 checks `agent_lines`, a function of the tests on a path that the program no longer takes. | CLAUDE-24 | fixed (26dbe15d) |
| W51X-5 | low | `src/core/ui/thread_ink.rs:93` | A message of the agent that is made again with the same text, width and theme is rendered again, where the cache of `markdown::render` answered before. | BUDGET-1 | no change needed (a note for W5.3) |
| W51X-6 | low | `src/core/ui/thread_chips.rs:39` | A chip is found by the equality of its whole ink: still by its look, not by a kind of its range. | MODEL-7 | fixed (a538d776) |

### W51X-1: no test holds the look of today

The themed side of both property tests is the wrapper of the side with no theme
(`plain_rows` is `item_inked(..).themed(..)`, `render` is `inked(..).themed(..)`), and
`reference` in `thread_tests.rs` now builds the rows of a run of tools and of a question with the
same functions. So the tests prove that the mapping is applied, not that a row has the look that
it had. Mutations of the commit that pass `cargo nextest run` (2,102 tests):

- the hue of a heading of level 2 (`src/text/markdown/mod.rs:182`, `Acc` to `Acc2`);
- the hue of the mark of a list item (`src/text/markdown/mod.rs:193`, `Dim` to `Fg`);
- the hue of a question (`src/core/ui/questions.rs:17`, `Acc` to `Acc2`);
- the hue of the rows of a run of tools (`src/core/ui/steps.rs:107`, `Dim` to `Fg`);
- the place of the clock (`src/core/ui/steps.rs:109`, `Some(0)`): the time shows before the
  summary, `3 sread · `.

Mutations that a test catches: a shifted range of a kind or of an ink, the clock dropped (one
assertion: the count of the places), no chip found, the fill ignored, a wrong color of a slot, the
panel kept on the page, no stripe, the bar of a quote, the fill of code, the underline of a link,
the block of a user message, the hue of an error, the play button, the diff mark, a tag, inline
code. The parent had the same gaps for the hues; the place of the clock is new code. W5.2 and W5.3
move this code again, with only these tests as a guard.

Suggested fix: add expected values that do not come from the code under test. (1) Extend
`the_look_of_markdown_is_in_its_inks` with a heading of level 1 and of level 2, the mark of a list
item and of a task. (2) Add a test of the items with literal rows: a run of tools whose summary row
is the text `read · shell 2 · 3 s` in `Dim` with the time at its end, a question, its choices and
its hint with their inks. (3) Better, for W5.2 and W5.3: keep the dump of this review as a test with
a file of hashes for a fixed corpus, so a step that must change no screen fails when one changes.

### W51X-2: the clock and a kind

`with_clock` grows the ink range that ends at the place, and moves only the kinds that start at
or after it. A row of one code piece `let` (`Keyword`) with the clock at 3 and the time `ab` gives
the ink `(0, 5)` and the kind `(0, 3)`; `pieces` then finds no kind for `(0, 5)`, and the piece is
plain. No row has a clock and a kind today, so no screen shows it.

Suggested fix: put the time in as a piece of its own with the ink of the piece before it and no
kind, or state in `Row::clock` that a row with a clock has no kinds and assert it; add the case to
`the_time_goes_to_the_place_of_the_clock`.

### W51X-3: what the source check does not see

A `Theme` parameter in `wrap_rows` fails `the_files_of_the_layout_name_no_theme`, as it must.
Three changes pass both tests of `tests/ink_source.rs`:

- `&crate::core::ui::theme::THEMES[0]` in `Kept::render` (`src/text/markdown/kept_render.rs`), the
  borrow that this commit removed: the `kept*.rs` files, `change.rs` and `spare.rs` are not in
  `LAYOUT`.
- a new function with `t: &Theme` in `src/text/code.rs`: `LAYOUT_FNS` names the functions of the
  layout, so a new one is not checked until someone adds its name.
- a function in `src/text/markdown/mod.rs` that returns `Line::raw("x").red().bold()` with
  `ratatui::style::Stylize`: neither `Stylize` nor `Line` is in `COLORS`.

The types guard more than the check: a `Row` can hold no color. The check matters for a layout
that reads a theme to decide a wrap.

Suggested fix: add the `kept*.rs` files, `change.rs` and `spare.rs` to `LAYOUT`; for the mixed
files, name the styled functions and check every other function; add `Stylize` to `COLORS`, and
move the default `L = Line<'static>` of `Rendered` to `themed.rs` so that `Line` can be in `COLORS`
too.

### W51X-4: a test of CLAUDE-24 on test code

Six helpers with a theme are `#[cfg(test)]`: `panel_lines`, `user_lines`, `agent_lines` (as
before), and `agent_blocks`, `user_lines_chips`, `render_text` (new). None is dead: tests call
each. Five are thin wrappers of the path of the program. `agent_lines` is not: it renders through
`markdown::render` with a theme whose panel is the page, the path that the program left.
`user_and_agent_messages_look_different` asserts on it that inline code stands out from the panel;
with `Row::on_page` broken (the panel kept), that test still passes. Only the new property
`a_message_of_the_agent_is_markdown_on_the_page` and one unit test of `on_page` fail.

Suggested fix: in `mod_tests.rs`, take the rows of the agent from `agent_inked` with
`ink::lines` (or from `plain_rows`); keep the render with the changed theme as a local helper of
`thread_ink_tests.rs`, and remove `agent_lines` from `thread.rs`.

### W51X-5: the render of a message that comes again

Counted with a counter in `render_from`, a probe of this review, and the counters of
`thread_probe_tests.rs`, at 160 × 48:

| Event | Parent: renders | Commit: renders | Items made |
| ----- | --------------- | --------------- | ---------- |
| 100 streamed chunks, each with a draw (10 or 200 items) | 96 | 97 | 97 |
| a key with its draw; ten keys; ten page moves | 0 | 0 | 0 |
| a new width with its draw | 1 | 1 | 12 or 202 |
| another theme with its draw | 2 | 2 | 12 or 202 |
| the first theme back with its draw | 0 | 2 | 12 or 202 |
| 3,000 items: 400 pages up, then 400 down (commit only) | - | 102, then 33 | 0 |

The work of a streamed chunk and of a key did not grow: a chunk renders its one message at both
commits, and a key renders nothing. It grew where an item is made again with a text, a width and a
theme that the thread rendered before: a theme that comes back (the messages of the window), and
the rows that the limit of memory released (33 messages on the way back down; at the parent the
cache of 512 renders would have answered, which was not measured). The growth is at most the cost
of the first visit of the same rows. The old path also hashed the whole text and copied the
cached lines for each made item, which the new path does not.

Suggested fix: none in W5.1. W5.2 puts the rows into the model, and a theme then styles them with
no render. Record the numbers for the measurements of W5.5.

### W51X-6: a chip is found by its ink

`chip_places` takes a piece as a chip when its whole ink is one of the first two of `chip_inks`.
No color of a theme tells a chip now, but its look still does: the plan names the chip as a kind of
a range. A change of the ink of a chip in one place and not in the other breaks the places of the
chips; `the_chips_are_where_their_colors_are` reads the same `chip_inks` and does not see it.

Suggested fix: in W5.2, when the model holds the ranges, mark the pieces of a chip in
`message_pieces` (a kind or a list of ranges) and read the mark in `chip_places`. No change in
W5.1.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W51X-1 | `a538d776` | a critic with a new context that did not write the fix | accepted | `lay_look_tests.rs` catches each of the 5 mutations that passed before. All 25 mutations (the 23 of the review, plus a chip number off by one and a clock that does not cut a kind) fail at least one test. |
| W51X-2 | `26dbe15d` | a critic with a new context that did not write the fix | accepted | The time is a piece of its own and the kind is cut around it. `the_time_of_a_clock_keeps_the_kind_of_the_code_around_it` fails when the cut is removed. |
| W51X-3 | `a538d776` | a critic with a new context that did not write the fix | accepted | `tests/ink_source.rs` fails each of the 4 source mutations: a `Theme` parameter in `wrap_rows`, `THEMES[0]` in `kept_render.rs`, a new themed function in `code.rs`, and a `Stylize` line in `markdown/mod.rs`. The check reads names only; a call that reaches a theme with none of the named words in the layout file is still not seen. That is accepted. |
| W51X-4 | `26dbe15d` | a critic with a new context that did not write the fix | accepted | `agent_lines` is gone. `user_and_agent_messages_look_different` reads `lay::agent_inked` and fails with `on_page` broken. |
| W51X-5 | - | a critic with a new context that did not write the fix | accepted | No change. As the review suggested, the render count is left for the measurements of W5.5. |
| W51X-6 | `a538d776` | a critic with a new context that did not write the fix | accepted | `Ink.chip` holds the number of the chip, and `chip_places` reads it. Both mutations fail tests: no chip found, and a chip number off by one. Against the parent, 250 of 33,500 chip lists differ, in all 4 themes alike. All are user messages at width 8 (246), plus one each at 20, 37, 80 and 120. In each, the new list has every place of the old list and more. The texts are right where the old code gave a place the next chip's text, then dropped the places of the chips after it. That is the bug of a chip's last space that wraps to a row of its own, so this changes no cell. |

## Checks run

The fix review, at `a538d776` (its range from `c4bd50c5` also holds `151d60aa`, `26dbe15d` and
`d22a0ebc`):

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run`: 2,123 passed,
  6 skipped. `cargo test --doc`: 0 tests, ok.
- 25 mutations, each with `cargo nextest run`: every one fails at least one test. During m17, the
  unrelated test `session::output::tests::without_marks_a_free_quiet_terminal_ends_the_command`
  also failed one time.
- 4 source mutations, each with `cargo nextest run --test ink_source`: each one fails.
- The dump of the review, run again at `a538d776` and at `2a3972f8`. New cases: 117 user messages
  with chips that wrap at the edge (labels of 1 to 39 chars, alone, side by side, after words),
  also on the chat screens. These are the same as at the parent: the markdown renders, `Kept`,
  `count_rows`, the 720 chat frames (now drawn from the rows of the model), the 2,352 document
  frames, and the cells, blocks and steps of 33,500 item renders. The only difference is the 250
  chip lists of W51X-6. The probes are in `/tmp/w51-probes`.

The review of `c4bd50c5`:

At `c4bd50c5`, with no probe in the tree, with `CARGO_PROFILE_DEV_DEBUG=0` and
`CARGO_PROFILE_TEST_DEBUG=0`:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 2,102 passed, 6 skipped.
- `cargo test --doc`: 0 tests, ok.

Probes, left in the worktree `.worktrees/critic-s0-w51` (`src/core/ui/zz_dump_tests.rs`,
`tests/zz_dump_screens.rs`, a counter in `markdown/split.rs`, the scripts in
`.agents/probes-w51/`); the corpus is `/tmp/s0-w51-probes/corpus`:

- the dumps at `2a3972f8` and at `c4bd50c5`: 8 files of 164,232 lines, no line differs
  (`/tmp/s0-w51-old`, `/tmp/s0-w51-new`; the document screens with the masked date in
  `/tmp/s0-w51-old2`, `/tmp/s0-w51-new2`).
- 23 mutations, each with `cargo nextest run`: 18 fail at least one test, 5 pass (W51X-1).
- 4 mutations of the source, each with `cargo nextest run --test ink_source`: 1 fails, 3 pass
  (W51X-3).

Not a finding: the summary row of a run of tools counts the place of the clock in the chars of
the text with line ends, and `Row::whole` drops line ends; `kind_verb` gives no line end, so the
place is right. `inked_live`, `inked_blocks` and `code::inked` have no caller in the program yet
(`render_live` and `render_blocks` had none at the parent either).
