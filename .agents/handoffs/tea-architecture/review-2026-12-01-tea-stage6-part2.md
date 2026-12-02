---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 6.1 (c) first step: 8b82474 (the geometry of the read view in the writer), e096c74 (the DOC-2 acceptance test in tests/layout.rs), and the theme test of 4f63a7a (src/text/markdown/mod_tests.rs)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 2 of the move to The Elm Architecture

The review covers the first step of stage 6.1 (c): `editor::Geometry { key, text, rows, words }`
in the `Writer`, the key from `read_rows`, `fit::geometry`, the message `editor::Msg::Geometry`
from `fit_screen`, and the callers of the core that moved from `fit::shown` to `fit::geometry`. It
also covers the DOC-2 acceptance test and the test that each theme gives the same rows. The kept
geometry is never stale, because `fit::geometry` renders the rows of now on each call and uses the
kept copy only when it is equal to them. For the same reason the copy changes no behavior, it
doubles the cost of each message on a large document, and no test fails when the key misses a part.

## Scope

Reviewed: 8b82474 (`src/core/editor/geometry.rs`, `src/core/editor/writer.rs`,
`src/core/editor.rs`, `src/core/editor/read.rs`, `src/core/ui/read_plan.rs`,
`src/core/app/fit.rs`, the callers in `cursor_map.rs`, `mouse.rs`, `read.rs`, `say.rs`,
`selection.rs`, `tasks.rs`), e096c74 (`tests/layout.rs`), and
`each_theme_has_the_rows_of_the_geometry` of 4f63a7a. The inputs of `read_rows` were read to check
that the key is complete: `note_head` (title, worktree name, date, tags, recap with `show_recap`,
review), `markdown::render`, `code::render`, `table.rs`, and the fields of `Theme`.

Not reviewed: the version changes of 4f63a7a (the review of part 1 covers them), and the handoff
text except the lines of stage 6.

## Findings

| ID    | Severity | Location                                       | Finding | Requirement | Outcome |
| ----- | -------- | ---------------------------------------------- | ------- | ----------- | ------- |
| D2-1  | medium   | `src/core/app/fit.rs:90`                       | `fit::geometry` renders through `read_plan` on each call and returns the kept copy only when it is equal to the rows of now, so the model geometry has no effect: with the kept copy ignored, all 1591 tests pass. | DOC-2 | fixed |
| D2-2  | medium   | `src/core/app/fit.rs:127`                      | `fit_screen` adds one full `read_plan` to each message (also `Tick`, write mode, and a hidden pane); on a cache hit `read_plan` is O(body) because `note_head` scans the body for tags two times, so the commit doubles the cost of a tick on a large document. | - | fixed |
| D2-3  | medium   | `src/core/ui/read_plan.rs:26`                  | No test pins the parts of the geometry key: a key without the head text, with the length of the body for the body, without the language, or with the theme passes the whole suite. | DOC-2, DOC-3 | skipped |
| D2-4  | medium   | `tests/layout.rs:196`                          | The DOC-2 acceptance test passes without the model geometry, and it fills the view cache with `fit::shown` before `j`, against its "empty cache" condition; the plan records it as the acceptance of DOC-2. | DOC-2 | fixed |
| D2-5  | low      | `tests/layout.rs:215`                          | `the_model_keeps_the_geometry_of_the_read_view` compares the kept copy with `fit::shown`, the value that it was copied from, and names DOC-3 but switches no theme. | DOC-3 | fixed |
| D2-6  | low      | `src/text/markdown/mod_tests.rs:147`           | The theme test covers markdown only, compares the text of the lines but not `rows` and `words`, and has no code file and no table wider than the width: a code file whose tab width follows the theme passes the suite. | DOC-3 | fixed |
| D2-7  | low      | `src/core/editor/writer.rs:83`                 | `Writer::geometry()` is public and returns the kept copy with no key check: inside an `update`, between an edit or a resize and `fit`, it is the geometry of the text before. | DOC-2 | fixed |
| D2-8  | low      | `src/core/app/fit.rs:102`                      | While the note pane does not show, the model keeps the geometry of the main area, a width that no read view has; each hide and show copies the rows again, and the rows of the read cursor belong to the other width. | - | fixed |
| D2-9  | low      | `src/core/editor/writer.rs:81`                 | The doc comment "The file of the text in the editor." now stands above `geometry()`, and `path()` lost its doc comment. | - | fixed |
| D2-10 | low      | `src/core/app/fit.rs:84`                       | Other rows of the core still come from `read_plan`, not from `fit::geometry`: the reader fit in `fit_screen` (`fit.rs:133`), `words()`, and `source_rows` (`src/core/app/files.rs:36`). | DOC-2 | fixed |

### D2-1: the kept geometry changes nothing

`fit::geometry` calls `shown(app)`, which renders the read view through `read_plan` (from the view
cache, or new), and compares the kept key with the key of that render. When they are equal the kept
copy is equal to the render; when they differ the render wins. The model geometry is therefore a
second copy of the view cache, and `update` still gets the rows from `core::ui`. Mutation: with
`Some(kept) if false && …` in `fit::geometry`, all 1591 tests pass. The plan says this in "Left for
(c)", but the commit message says that the core uses the geometry of the model.

Suggested fix: in the next step, compute the key from inputs that `update` has without a render
(the text or its version, the width of the column, the head rows), and return the kept geometry
when the key matches without a call of `read_plan`; render the geometry in the editor component
only when the key changed. Until then, describe the step as a copy of the view cache, not as DOC-2.

### D2-2: one more render of the read view for each message

Measured in the clone (debug build, a note of 310,890 bytes, 2,000 paragraphs, width 120, means of
50 calls): `Msg::Tick` takes 69.7 ms, and 35.6 ms with the geometry block of `fit_screen` removed;
the key `j` takes 135 ms, and 103 ms without it. On a cache hit `fit::shown` takes 34 ms; without
the two calls of `note.tags()` in `note_head` (`src/core/ui/read.rs:25` and `:29`) it takes 0.67 ms.
The second hash of the body in `read_rows` costs less than the noise of these measurements. So the
cost is the head, which `read_rows` builds before the cache lookup on each call, and the commit adds
one such call to each message, also in write mode and while the pane does not show. `read_seed`
(`src/core/app/selection.rs:198`) calls `fit::geometry` two times.

Suggested fix: send the geometry from `fit_screen` only in read mode and only when the inputs of the
key changed (see D2-1); keep the tags of a note with the note (or in the view cache under the stamp
of the body) so that the head is not O(body); stamp the body once in `read_rows` and use that stamp
in both keys.

### D2-3: the parts of the key are not tested

The key is complete today: the head text holds the title, the worktree name, the date, the tags,
the recap (and `show_recap`) and the review; the body, the language and the width are the other
inputs, and the theme only gives colors. But no test fails when a part is missing. Mutations of
`memo::stamp((&head_text, &note.body, &lang, width))`, each run with the whole suite:

- the head text replaced by its number of lines: 1591 passed (a toggle of `show_recap` with a
  recap of the same number of lines, or a review head, would keep stale rows);
- the body replaced by its length: 1591 passed (a task toggle `[ ]` to `[x]` is an edit of the
  same length);
- the language removed: 1591 passed;
- the theme added: 1591 passed (DOC-3 says that the theme does not change the geometry).

Suggested fix: add tests of the key: the same key after a change of the theme; a new key after a
toggle of `show_recap`, after a task toggle in read mode, and after a rename from `.md` to `.rs` of
the same text; and a test that `fit::geometry` returns the render of now when the kept key differs.

### D2-4: the DOC-2 acceptance test does not need the model

`update_moves_the_cursor_by_screen_rows` was written before 8b82474 and passed then, because
`update` already rendered the rows through `read_plan`. With `fit::geometry` ignoring the kept copy
and `fit_screen` sending no `Msg::Geometry`, only `the_model_keeps_the_geometry_of_the_read_view`
fails; the acceptance test passes. The test also calls `fit::shown(&a)` before `j`, which fills the
view cache, while its Given says "an empty cache". The plan (line 346) records "the acceptance tests
of DOC-1 and DOC-2" as done.

Suggested fix: a meaningful test fails while `update` gets the rows from the view. For example: a
test hook of `core::ui::memo` that clears the cache and counts the renders of `read-rows`; the test
takes the rows from the model (`writer.geometry()`), clears the cache, sends `j`, and asserts the
second row of the paragraph and zero renders of `read-rows` during the message. Or a unit test in
`src/core/editor_tests.rs`: the editor component, with no `App` and no `core::ui`, gets the text and
the width by messages and moves `j` by the wrapped rows. The test fails until (c) is complete; the
plan does not record DOC-2 as accepted before it passes.

### D2-5: the test of the kept geometry is circular

The assertion "the rows of the view" compares the kept copy with `fit::shown`, from which
`fit_screen` copied it, and the resize assertion only needs a new key. The comment names DOC-3, but
the test changes no theme, so a key with the theme passes it (D2-3).

Suggested fix: change the theme (`picker::Msg::Next`) and assert that the kept geometry is the same
`Rc` (`Rc::ptr_eq`) or has the same key; compare the rows with a fixed expected wrap at the width,
not with `fit::shown`.

### D2-6: the theme test does not cover code files and wide tables

`each_theme_has_the_rows_of_the_geometry` renders one markdown document at width 30 and compares the
text of the lines. Its table (`| a | b |`) is narrower than the width. A mutation that makes the
table border depend on the theme fails the test; a mutation of `code::spans` that expands a tab to
`TAB_WIDTH` spaces in one theme and to 1 space in the others passes the whole suite. The test does
not compare `rows` and `words`, the other parts of the geometry, and it does not cover the head
(`title_rows`, the recap).

Suggested fix: add `code::render` of a file with tabs and a line longer than the width, a table
wider than the width, and compare `rows` and `words` as well as the text. Better, render the
geometry without a `Theme` parameter, so that the type shows that the theme cannot change it.

### D2-7: the getter of the kept geometry can be stale

`Writer::geometry()` is `pub` and has no key check. `fit` refreshes it only at the end of an
`update`; between an edit (for example `click_task`) or `Msg::Resize` and `fit`, it holds the rows
of before. Today only the test reads it, but the next steps will read the model.

Suggested fix: make the getter visible only to `fit` (or `pub(in crate::core)`) with a doc comment
that the callers use `fit::geometry`, or let it take the key of now and return `None` on a
mismatch.

### D2-8: the geometry of a width that no view shows

`fit::shown` takes the main area while the note pane does not show (`fit.rs:102`), and `fit_screen`
now stores that geometry in the model. While a terminal or a question fills the screen, the kept
geometry is of the main width; when the pane comes back, the key changes again, and each change
copies `text`, `rows` and `words`. The read cursor stays in the rows of the note pane, so a mapping
of the cursor through the kept geometry while the pane hides (for example `say_in_read` or
`find_seed`, if a key reaches them then) uses rows of another width. The fallback existed before in
`fit::shown`; the commit makes it model state.

Suggested fix: keep the last geometry of the note pane while the pane does not show (send no
`Msg::Geometry` when `note_area()` is `None`), or state in the doc comment of `Geometry` which width
it has.

### D2-9: a doc comment moved to another function

In `writer.rs` the new functions were inserted between the comment "The file of the text in the
editor." and `path()`, so `geometry()` has two doc lines and `path()` has none.

Suggested fix: move the comment back above `path()`.

### D2-10: other rows of the core do not use the geometry

`fit_screen` fits the reader with `read_plan(app, area).shown.text`, `fit::words` takes the words
from `read_plan`, `text_width` takes the column from `read_plan`, and `files.rs:36` calls
`core::ui::source_rows`, which renders with `read_lines` at `column_width` (also for a code file).
These are the same rows today, but the next step has more than one place to replace.

Suggested fix: let the reader fit, `words` and `source_rows` read `fit::geometry`, so that one
function is the source of the rows of the core.

## Checks run

In a clone at b279e23 with its own target directory:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1591 passed, 3 skipped. `tests/code_size.rs` passes; the changed files are
  under 300 lines (`read_plan.rs` 79, `fit.rs` 168, `writer.rs` 190, `editor.rs` 249).
- Mutations, each with the whole suite: the kept copy ignored in `fit::geometry` (1591 passed); the
  kept copy ignored and no `Msg::Geometry` (1 failed: `the_model_keeps_the_geometry_of_the_read_view`;
  the DOC-2 acceptance test passed); the head text, the body, or the language out of the key, or
  the theme in the key (1591 passed each); the tab width of a code file by theme (1591 passed); the
  table border by theme (1 failed: `each_theme_has_the_rows_of_the_geometry`).
- Timing with a temporary test (debug build, 310,890 bytes): see D2-2.

## Fix review

8b82474 was reverted; the fixes are the next try of (c): 874b7f9 (c4) and 6ae47ce (c5). A critic
with a new context checked each finding against the code at dea3c48, with mutations in a clone (see
the review of part 3, `2026-12-01-tea-stage6-part3.md`).

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D2-1  | 874b7f9 | a critic with a new context | accepted | `fit_document` keeps the rows in `Writer::document`; with the model bypassed, `update_moves_the_cursor_by_screen_rows` fails. |
| D2-2  | 874b7f9 | a critic with a new context | accepted | No `read_plan` in `fit_screen`; the model changes only when the key changes, in read mode, for a visible pane; the tags are in the cache under the stamp of the body. Tick 2.1 ms, `j` 2.2 ms (310,897 bytes, debug). The hash of the body for the recap stays O(body): D3-2. |
| D2-3  | 6ae47ce | a critic with a new context | rejected | The width and the theme are pinned (mutations fail); the language is in the key through the path. The head text replaced by its number of rows and the body replaced by its length still pass the whole suite: D3-1. |
| D2-4  | 874b7f9 | a critic with a new context | accepted | The test counts the asks of `read-rows` and `read-geometry` during `j`; it fails while `update` takes its rows from the view. |
| D2-5  | 6ae47ce | a critic with a new context | accepted | The old test is gone; the new one changes the theme and checks `Rc::ptr_eq` (a key with the theme fails it). |
| D2-6  | 6ae47ce | a critic with a new context | accepted | Code with tabs, a wide table, `rows` and `words`; the tab width by theme fails the test. |
| D2-7  | 874b7f9 | a critic with a new context | accepted | `Writer::document` is `pub(crate)`; its two readers compare the key or read it right after the change. |
| D2-8  | 874b7f9 | a critic with a new context | accepted | `fit_document` runs only for `note_area()`; a hidden pane takes the rows of the main area from the cache and leaves the model alone. |
| D2-9  | 874b7f9 | a critic with a new context | accepted | The comment stands above `path()`. |
| D2-10 | 874b7f9, 6ae47ce | a critic with a new context | accepted | `core::app` calls no `read_plan`; `words`, `text_width` and the reader fit read the geometry; `source_rows` is gone; a find match at the column width fails `a_match_opens_at_its_row_in_a_narrow_pane`. |

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| D2-3 | Two parts of the key have no test: the head text at the same number of rows, and the body at the same length. | D3-1 of `2026-12-01-tea-stage6-part3.md` |
