---
status: "draft"
date: "2026-12-22"
scope: "refactor/editor-draws, commits 8469f617 and f5bfca4a (#290, round 1 fixes and the draw of read mode)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: #290, 8469f617 and f5bfca4a

The review covers the fixes of the two earlier reviews of the editor facts (8469f617) and the
commit that gives the editor a draw of read mode (`Writer::draw`, relayed by `Docs::draw`, called
by `ui::read`), moves the pure painters into `core::shared`, moves the read window into the editor
and drops `Screen` and `Writer::view` (f5bfca4a). Each code finding of the earlier reviews is
fixed, and the draw of read mode keeps the behaviour. One medium gap remains: write mode is still
drawn by the root from the inner types of the editor, so `Closes #290` claims more than the branch
does.

Verdict: REJECT (R-1 only; the other findings are low).

## Scope

Reviewed: `git show 8469f617`, `git show f5bfca4a` (src, tests, `tests/graph-baseline.toml`,
`tests/app-graph.md`), against AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, code limits, tests,
Visual evidence), `.skills/tea-component/SKILL.md` sections 4, 6 and 11, and issue #290.

Not reviewed: the commits before 8469f617 (reviewed in critic-290e-1 and critic-290e-2), the text
of the pull request (none exists yet; the report-only findings go there).

What holds:

- Behaviour of the read draw: `Writer::draw` uses `self.document()`, which is what
  `seen(pass).document()` gave (`Seen::document` is pass-free), and `seen(pass).reader()`, the same
  reader that `Writer::view(pass)` copied; `screen_rows`, `mark_row`, `place_cursor` and `table_of`
  are the old code with `Screen` fields replaced by `Reader` getters. `selection_bg(t, false)` and
  `cursor_line`/`confusing` with `theme::mix` equal the old `delta::mix` for every theme colour (all
  themes are `hex` RGB constants; the mix factors are within 0..1). The head is made once
  (`note_head` + `read_key_of`) in place of three times; the key, the words
  (`over_limit_row(kept, head.len(), limit)`) and the window are the same values. The spec button
  takes the plain head rows while the model has the rows of the key; a row past the head could only
  differ when the date row wraps, where the button does not fit either. `held_lines`/`held_tags`/
  `held_hash` equal the old `held_editor` chains (`Editor::text()` is `lines.join("\n")`).
  `write_shown` takes `lines_in`, `cursor_in`, `path_in`, `float_in`: the same values.
- No snapshot file changes in either commit.
- BUDGET-1: no new allocation per row. The window walks the blocks of the window twice (once in
  `rows_in`, once for `line_rows`), with no allocation (`Kept::view` borrows). The draw allocates
  less than before (one head, the head text reused for the spec button). `confusing_lines` collects
  the review lines once per frame (empty without a review).
- `core::shared::{paint, gutter, read_rows, theme, ink}` hold no model and no state; each function
  draws or maps from its parameters only. `window_rows` (a screen above and below) is a drawing
  rule that the find preview shares.
- The draw parameters are `Rect`, `bool`, `u64`, `&[Line]`, `&Theme` (shared), `&Decor` (the
  root's view cache), `&[usize]` and `&[Mark]` (a std tuple): plain facts that no model of the
  editor holds.
- The baseline drops are real: in `src/core`, outside `docs` and `editor`, `.writer()` is now read
  only in `ui/write_shown.rs:93`. The removed items (`ui::read`, `ui::read_marks`, `ui::read_plan`
  into `Screen`, `Writer`, `Seen`; `write_shown` into `text::Editor`) go with their code; the other
  changed items are moves (`ui::theme`/`ui::ink`/`read_window` to `shared`/`editor`), with no
  hidden form of section 11.
- Editor-alone draw tests (`editor/view_tests.rs`) draw a `Writer` into a `TestBackend` and check
  cells: text, cursor-line background across the column, block cursor position, selection
  background, occurrence and confusing backgrounds, gutter digits and colours, the screen pass
  behind a float. The docs group has its draw and relay tests (`docs/editor_view_tests.rs`).
- Code limits: new files 58 to 213 lines; clippy clean.

## Earlier findings

| Finding | State |
| ------- | ----- |
| c1 R-1 | fixed: `the_group_gives_the_rows_of_read_mode_of_a_key` and three pass tests; each of the 29 relays is named in a `docs/*_tests.rs` |
| c1 R-2 | fixed: each front query is its `_in(Pass::Front)` form, in `Writer` and `Docs`; values checked equal |
| c1 R-3 | fixed: `shared::doc_facts::{Save, CodeRun}` |
| c1 R-4 | fixed: `text::decor::near` used by both |
| c1 R-5 | fixed: `Msg::Anchor`, `Msg::Cursor` |
| c1 R-6 | fixed: sentence dropped, `screen.rs` gone |
| c1 R-7 | fixed: `read_rows` on `kept_rows`; `fit::shown`, `read_geometry` gone |
| c1 R-8 | report only (PR text) |
| c1 R-9 | report only (PR text); `reader_at` asks by key |
| c2 R-1 | fixed: `editor_fit_queries_tests.rs`, `editor_map_queries_tests.rs` |
| c2 R-2 | fixed: `back_button` asks `read_row_of_line`; both items gone |
| c2 R-3 | report only (PR text) |
| c2 R-4 | fixed: six editor-alone tests for `kept`, `in_head`, lead, anchor, write mode after growth, a map that is no identity |
| c2 R-5 | fixed: `say_row`, `source_to_shown_in` private (see R-4 below for the new widening) |
| c2 R-6 | fixed |
| c2 R-7 | report only (PR text) |
| c2 R-8 | report only (PR text) |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `src/core/ui/write_shown.rs:92-104`, f5bfca4a message | `Closes #290` does not hold: the root still draws write mode from the inner types of the editor (`Writer::seen`, `Seen::written_document`, `Document::kept`/`live`, `Live`), so "root modules no longer read its inner types for the frame" is half done and two items past the parent into the editor stay. | COMP-1, COMP-2, #290 | |
| R-2 | low | `tests/common/mod.rs:353-370`, `tests/editor/document_text.rs:2034` | `read_view_is` no longer checks what the read view draws: it compares `writer().read_rows(key).text` with `model`, and five callers pass `kept(&a).text`, the same `Rc<Geometry>`, so they check only that the key matches; the window bound of `read_mode_draws_only_the_window` left the test. | DOC-10, BUDGET-1, AGENTS Tests | |
| R-3 | low | `src/core/editor/view_tests.rs` | The editor-alone draw tests do not cover the selection in a table (`table_of`, PANES-34), head rows above the body, a scroll past the first screen, or the empty pane for rows of another key (VIEW-7; only the docs test has it). | COMP-4 | |
| R-4 | low | `src/core/editor.rs:24`, `src/core/ui/window_ink_tests.rs:8`, `src/core/ui/write_window_tests.rs:13-14` | `view_window` is `pub(crate)` only so that root unit tests use the editor's window and its test helpers; the editor's interface widens for tests (the kind of c2 R-5). | COMP-2, COMP-4 | |
| R-5 | low | `src/core/ui/read_plan.rs:38` | `held_lines` keeps a `_pass` parameter that it does not use; its five callers pass a pass that changes nothing. | - | |
| R-6 | low | `src/core/shared/ink.rs:4` | `core::shared::ink` names `crate::docs::delta` (a top module of IO in `graph_core_to_io`) for `mix` and the four delta constants; the report says the moved painters avoid a shared to `docs::delta` edge, but `ink` keeps one. No count rises (a move). | CORE-1 (layering) | |

### R-1: write mode is still drawn by the root

Answer to the coordinator's question: `Closes #290` does not hold with write mode in the root. The
issue's first expected result is general ("the editor has a view that takes its model and draws
it; root modules no longer read its inner types for the frame"), and `write_shown` reads the
document of write mode, its `Kept` and its live block for the frame. The reasons in the report do
not stop the move:

- "Root modules would name an editor type (`WriteRows`/`RowSpan`/`Window`)": `RowSpan` is plain data
  (`row`, `indent`, `chars: Vec<((usize, usize), char)>`, `end`) with pure methods; as a fact type of
  `core::shared` (like `Save` and `CodeRun` in 8469f617) or of the editor by value, section 4 lets
  the root name it freely.
- "`Window.body` holds `ink::Row`s that the model holds, so the answer would be no fact": the body
  does not have to leave the editor. Only the draw (`ui/write.rs:116`, `WriteRows::row`) reads it;
  `update` (`write_rows::write_vertical`, `tasks`, `code_hover`, `code_nav`, `info`, `fit_model`,
  `fit`) reads only the spans, `total`, the cursor span and row/x, `line_row`, the words and the
  row over the limit: plain values.

Suggested fix: do for write mode what f5bfca4a did for read mode, in this pull request: move the
window of write mode (`ui/write_window.rs`, `write_shown`'s window part) into the editor; add
`Writer::draw_write` (relayed by `Docs`) that draws the body rows, the cursor and the selection of
write mode from the model with the head rows and the plain facts that the root lends; let `update`
ask key-based queries for the spans and the cursor place (`written_spans(key, ..)` giving
`Vec<RowSpan>` with `RowSpan` in `shared`, or narrower answers such as the cursor span's row and x).
Then `write_shown → Seen, Writer` go, and `Closes #290` holds. If the coordinator keeps write mode
for later instead, the last commit says `Refs #290`, and the rest goes to the handoff plan or the
PR (no new ticket in the epic); with one PR per leaf ticket, finishing it here is the cleaner path.

### R-2: the read view helper checks the model against itself

Suggested fix: let `read_view_is` draw the frame (the integration tests already draw with
`draw(&mut a, w, h)`) and compare the rows of the note column with `model[scroll..scroll + h]`, so
that it checks the draw again; keep the copy bound in `read_mode_draws_only_the_window` through the
existing `counts` hooks or say in its comment that `view_window_tests` holds it.

### R-3: draw branches without an editor-alone test

Suggested fix: add `view_tests` cases for a selection in a table (a box table, the cells of the
range get the selection background), a draw with head rows and a scroll (rows shift by the head and
the scroll), and a draw with another key (the column is empty).

### R-4: the editor's window widened for root tests

Suggested fix: move the read-window parts of `window_ink_tests.rs` and the helpers that
`write_window_tests.rs` borrows into the editor's tests (or a `#[cfg(test)]` re-export), and make
`view_window` private; with R-1 done, both windows live in the editor and the question goes away.

### R-5: unused parameter

Suggested fix: drop `_pass` from `ui::held_lines` and its callers.

### R-6: shared names docs::delta

Suggested fix: move `mix` (use `theme::mix`) and the four `ADD_*`/`DEL_*` constants that the
inks need into `core::shared` (`ink` or `theme`), and let `docs::delta` use them; or correct the
statement in the PR text.

## Checks run

On an archive of f5bfca4a in `/data0/tmp-s4/critic-290e-3` (own target, deleted after):

- `cargo clippy --all-targets -- -D warnings`: clean (exit 0).
- `cargo nextest run --no-fail-fast`: 5257 run, 5256 passed, 16 skipped, 1 failed: `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which needs a `.git` that an archive has no copy of (cause outside the change, as in the two earlier reviews). The snapshot tests, the graph and baseline checks, `code_size` and the new unit tests pass.
- `cargo test --doc`: not run (no doc test changed).
- By hand: no file under `tests/snapshots/` changes in either commit; `.writer()` in root code only
  at `ui/write_shown.rs:93`; each of the 29 docs relays named in a docs test.
