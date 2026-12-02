---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 6.1 (c4) and (c5): 874b7f9 (the rows of the read view in the model) and 6ae47ce (a find match opens at its row at the width of the pane)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 3 of the move to The Elm Architecture

The review covers the second try of stage 6.1 (c): the `Document` of the writer with its
`Geometry`, the message `editor::Msg::Document` from `fit`, the key of `read_key`, the fallback
`read_geometry`, the tags in the view cache, the ask counter of the cache, and the open of a find
match at a row of the model. It also checks the findings D2-1 to D2-10 of part 2 against the code.
The model rows are correct: each reader compares the key, and a stale or missing model falls back
to the view cache. The key is complete, and only a change of the key renders blocks again. The
findings are gaps in the tests and one O(body) hash in the head.

## Scope

Reviewed: 874b7f9 (`src/core/app/fit.rs`, `src/core/editor.rs`, `src/core/editor/geometry.rs`,
`src/core/editor/writer.rs`, `src/core/editor/read.rs`, `src/core/ui/memo.rs`,
`src/core/ui/read.rs`, `src/core/ui/read_plan.rs`, `tests/layout.rs`) and 6ae47ce
(`src/core/app/files.rs`, `src/core/ui/read.rs`, `src/text/markdown/mod_tests.rs`,
`tests/layout.rs`). The inputs of the rows were read to check the key: `note_head` (title, worktree
name, date, tags, recap with `show_recap`, review), `Kept`, `markdown::plain`, `code::render`, and
the callers of `fit::shown`.

Not reviewed: 93ee738 (code files in the model) and dea3c48, which came after the scope; the
mutations of D3-1 and D3-3 were run again at dea3c48 with the same result.

## Findings

| ID   | Severity | Location                            | Finding | Requirement | Outcome |
| ---- | -------- | ----------------------------------- | ------- | ----------- | ------- |
| D3-1 | low      | `src/core/ui/read_plan.rs:73`       | Two parts of the key have no test: the head text replaced by its number of rows, and the body replaced by its length, each pass the whole suite. | DOC-2 | fixed |
| D3-2 | low      | `src/core/ui/read.rs:71`            | With a recap, each `note_head` hashes the whole body byte by byte (FNV) to tell whether the note changed since; `j` builds the head three times in `update` and once in the draw. | - | fixed |
| D3-3 | low      | `src/core/editor/geometry.rs:32`    | The reuse of the kept blocks in `Document::update` (DOC-7 in the model) has no test: a new `Kept` for each change passes the whole suite, and `Document::renders` has no caller. | DOC-7 | fixed |
| D3-4 | low      | `tests/layout.rs:245`               | `the_rows_of_the_model_follow_the_head_the_text_and_the_width` reads the rows through `fit::shown`, which falls back to the view cache: with the model bypassed it passes. | DOC-2 | fixed |

### D3-1: the head text and the body of the key

The key is `memo::stamp((&text, &note.path, &note.body, width))`. Mutations in a clone, each with
the whole suite: the width out of the key fails
`the_rows_of_the_model_follow_the_head_the_text_and_the_width`; the theme in the key fails the same
test (`Rc::ptr_eq`). But `text.len()` for `&text` passes (the test hides the recap, which changes the
number of head rows), and `note.body.len()` for `&note.body` passes (the test appends a line). A
head change at the same number of rows (the recap gets "writing a new one…", the review gets
"reading again…") or a task toggle `[ ]` to `[x]` in read mode would then keep stale rows in the
model, and `fit::shown` would return them, because the stale key matches. This is the open part of
D2-3.

Suggested fix: extend the test with a task toggle in read mode (an edit of the same length) and a
head change of the same number of rows, and assert the new row text after each.

### D3-2: the recap hashes the body in each head

`recap_lines` compares `r.of_hash` with `setup::state::hash(&note.body)`, an FNV-1a loop over each
byte. `read_key` builds the head, so each `fit::shown` and each `fit_document` hashes the body this
way. Measured in a clone (debug build, a note of 310,897 bytes, 2,000 paragraphs, width 220, means
of 30 messages, no draw): without a recap `Tick` takes 2.1 ms and `j` 2.2 ms; with a recap `Tick`
takes 3.5 ms and `j` 6.5 ms; one FNV hash of the body takes 1.38 ms. `j` builds the head three
times (`asked("tags")` grows by 3: `move_cursor`, `SoftStop`, `fit_document`). The other hashes of
the body cost little: a `j` with a draw stamps the body eight times with the fast hasher (the tags
and the key of each `read_key`, the tags and the key of `read_rows`), inside the 2.2 ms. The hash
was there before 874b7f9; D2-2 named the tags only.

Suggested fix: keep the freshness of the recap in the view cache under `memo::stamp(&note.body)`,
as the tags are, or compare the hash once when the text changes and keep the result with the note.

### D3-3: DOC-7 in the model has no test

`Document::update` keeps the `Kept` of the document before when the path is the same, so an edit
renders only the changed blocks. The tests of DOC-7 test `Kept` alone (`kept_tests.rs`). Mutation:
`map_or_else(|| Kept::new(true), |_| Kept::new(true))` at 6ae47ce (and `|_| fresh()` at dea3c48)
passes the whole suite. `Document::renders` says that a test counts the work of an edit, but no test
calls it.

Suggested fix: a unit test of `Document::update` in `src/core/editor/geometry_tests.rs`: two
changes of the same path that differ in one paragraph, and `renders()` grows by one; a change of the
path renders all blocks.

### D3-4: the test of the key does not tell the model from the view

The test compares `fit::shown` with `read_plan(...).shown.text`. When the model is not used (the
mutation `if true || shows_code(..)` in `fit_document`), `fit::shown` renders through the view
cache, and the test passes; only `update_moves_the_cursor_by_screen_rows` fails. So the test shows
that the rows are right, not that they are the rows of the model after each change, and a
`fit_document` that skips a kind of change would cost a render of the whole document in each
message with no failing test.

Suggested fix: in the same test, take `zendo::core::ui::asked("read-geometry")` before and after
`fit::shown` at each step and assert no ask, as the DOC-2 test does.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D3-1 | e28306c | a critic with a new context that did not write the fix | accepted | `read_plan_tests.rs` checks a checked task and a recap of the same length. Mutations, whole suite each: the head text as `text.len()` and the body as `note.body.len()` in the key each fail `each_change_of_the_text_or_the_head_gives_another_key` (1 failure besides `this_checkout_is_the_zendo_repo`). |
| D3-2 | e28306c | a critic with a new context that did not write the fix | accepted | The FNV hash of the body is in the view cache under `memo::stamp(&note.body)` (kind `note-hash`, weight 1). Measured as in D3-2 (debug, a note of 310,895 bytes, 2,000 paragraphs, width 240, means of 30 messages): with a recap, `Tick` 3.46 ms before and 2.39 ms after, `j` 6.30 ms before and 3.05 ms after; without a recap 2.07 ms and 2.09 ms both times. The result depends only on the body, so the cache gives the same result. |
| D3-3 | e28306c | a critic with a new context that did not write the fix | accepted | `geometry_tests.rs` calls `Document::update` and `renders()`. Mutations, whole suite each: a new `Kept` for each change (the old one dropped) and a `Kept` kept across paths (no `filter` on the path) each fail `the_document_keeps_its_blocks_across_changes`. |
| D3-4 | e28306c | a critic with a new context that did not write the fix | accepted | The test counts the asks of `read-rows` and `read-geometry` around `fit::shown`. Mutations, whole suite each: the model bypassed in `fit_document` fails it ("at the start: the rows come from the model"), with `update_moves_the_cursor_by_screen_rows` and `the_rows_of_a_code_file_are_in_the_model`; a `fit_document` that updates the model only for a new document (no key check) fails it alone ("after the recap hides: the rows come from the model"). |

## Checks run

In a clone of 6ae47ce with its own target directory, and in a clone of dea3c48 that shares it:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1597 of 1598 passed at 6ae47ce (`this_checkout_is_the_zendo_repo` fails
  because the clone is no git checkout); 1602 passed at dea3c48.
- Code rules: the changed files have at most 300 lines (`fit.rs` 170, `read_plan.rs` 99, `read.rs`
  253, `geometry.rs` 61, `writer.rs` 190, `editor.rs` 250, `memo.rs` 145, `files.rs` 284);
  `tests/code_size.rs` and clippy pass; the new tests are in `tests/` and `mod_tests.rs`, name
  their requirements (DOC-2, DOC-3, DOC-8, FIND-11), use folders of their own (`repo` removes the
  leftovers of an earlier run), and the ask counter is per thread.
- Mutations, each with the whole suite unless named:
  - the model bypassed in `fit_document`: 1 failed (`update_moves_the_cursor_by_screen_rows`);
  - the width out of the key: 1 failed; the theme in the key: 1 failed (both
    `the_rows_of_the_model_follow_the_head_the_text_and_the_width`);
  - the head text as its number of rows, the body as its length: all passed (D3-1);
  - the path out of the key: all passed (no defect: the rows do not depend on the path apart from
    the head, and a new path starts a new `Kept`);
  - a new `Kept` for each change: all passed (D3-3);
  - the tab width of a code file by theme: `each_theme_has_the_rows_of_the_geometry` failed;
  - the row of a find match at the column width (the code before 6ae47ce):
    `a_match_opens_at_its_row_in_a_narrow_pane` failed.
  - Two failures at dea3c48 (`the_chat_closes_the_theme_picker`,
    `many_open_lists_with_quotes_read_and_write_fast`) passed again alone under the same mutation.
- Correctness read: each reader of the model compares the key (`read_geometry`) or reads it right
  after the change (`fit_document`); an edit, a load or a resize in an `update` gives a new key, so
  `fit::shown` renders through the view cache until `fit` updates the model. Write mode, a float
  and a hidden pane send no change; a hidden pane takes the rows of the main area from the cache.
  The kinds `tags` (weight 1, in a generation) and `read-geometry` (a heavy entry only on a
  fallback; for code files in each message at 6ae47ce, which 93ee738 removes) leave room for the
  read rows and the delta among the four heavy entries.
- Timing with a temporary test: see D3-2.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
