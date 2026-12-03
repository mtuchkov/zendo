---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 6 part 20 (plan 6.3e4): 6b92f108"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 20 of the move to The Elm Architecture

The review covers 6b92f108 (plan 6.3e, part e4). A code file is now a block per line. The state
at the start of each line is a `Parse::code_file(lang)` whose fence (`Fence::file`) carries the
syntect state. A line renders through the shared cache of pieces, and the walk stops at the first
line with the same text and state. Both views draw the window of a code file from the model. The
open builds the blocks in the runtime, and the spare store keeps each of two equal blocks. The rows
and colors match the whole-file render on every file of the repository, also after edits. A typed
key that keeps the state costs 3 ms, and the first draw 4 ms, as the commit says. Four problems
remain. The return from write mode to read mode now blocks the loop for 1.5 s after any edit of a
300 KB rust file, and for 3.0 s after an edit that changes the state; at the parent it took 40 ms
(D20-1). A key that changes the state re-highlights up to the limit, 16 to 21 ms (D20-2). After
such a key, the rows past the margin show without colors (D20-3). The shared cache of pieces holds
about 1.7 KB for each line of code, up to 100,000 lines (D20-4). Two rules of the change have no
test that fails when they break (D20-5).

## Scope

Reviewed: the diff of 6b92f108 (`fence.rs`, `split.rs`, `markdown/code.rs`, `text/code.rs`,
`kept.rs`, `kept_walk.rs`, `spare.rs`, `store.rs`, `read_plan.rs`, `read_window.rs`,
`write_shown.rs`, `write_window.rs`, `geometry.rs`, `perform_files.rs`, and the tests in
`kept_code_tests.rs`, `kept_tests.rs`, `read_window_tests.rs`, `write_window_tests.rs`,
`tests/document_text.rs`). Also reviewed where e4 depends on them: `highlight.rs` (`Carry`,
`start`, `file_pieces`), `files_open.rs`, `fit.rs` (`fit_document`, `fit_written`), `files.rs`
(`finish_write`), `executor.rs` and `cmd.rs` (the thread of the open), `find.rs` (the preview),
`code_pane.rs` (the gutter). These were checked against DOC-8, DOC-9, DOC-10, DOC-12 to DOC-17,
DOC-25, DOC-26 and BUDGET-1.

Not reviewed: parts e2 and e3 (reviews 18 and 19), except where e4 changes them. D18-1 (raw and
stale blocks after a paste or a resize) and D18-2 (words of raw and stale blocks) also apply to
code files now; they are not counted again. The open of a code file now parses the whole file in
the runtime (1.26 to 1.41 s for 307 KB, measured), and DOC-14 asks for the open again at each width
change during it, with no cancel. The plan accepts this until 6.3d (DOC-9), so it is not a finding.
The find preview of a code file still renders the whole file through `read_lines` (`find.rs:149`),
as before e4.

Each finding was reproduced with a probe in a copy of the repository. The probes are not in the
repository.

Probes that found no defect:

- Every file of the repository (694 `.rs`, the `.md` files read as code in the language `md`, and
  the `.html`, `.toml`, `.sh` and `.yml` files), as `Kept::code(lang)` at width 80, styled from the
  state at each line, gives the rows and colors of `code::render` of the whole file. On 300 of them
  (`.rs`, `.md`, `.html`, `.sh`), `/*`, `"`, `r#"`, `"""`, `'''`, `<!--`, a fence and `<script>`
  were inserted at a line and removed again. Each step ran with a limit of 50 rows and then with
  none, and the rows matched the whole render after each step. Equal states give equal rows:
  `Carry` compares the whole `ParseState` and `ScopeStack`, and the kinds of a line depend only
  on them. A hit of the cache of pieces checks that the fence is equal. The lines are compared by
  a 64-bit stamp only, as in 6.3b.
- An empty file, a file of one line, a CRLF file with a tab and a comment over two lines, and a
  file of empty lines open, draw in both modes, take keys and return to read mode without a panic.
- The hash of the fence formats the state as text, but this costs only 17 ms over the 6,467
  states of a 307 KB file. The open costs the syntect parse itself: 1.56 s for the whole render,
  1.26 to 1.31 s for the blocks.
- A width change of a 307 KB file with no limit renders every line again in 40 ms. The pieces come
  from the cache, whose key has no width.
- Mutation: the spare store keeps one block for each hash, as before. Then
  `a_comment_opened_and_closed_renders_no_line_of_the_tail` fails.
- Typed keys that keep the state: 2.6 to 3.7 ms for the key and 1.1 to 1.4 ms for the draw, on
  307 KB rust at 160x50 in release. The first draw takes 4.2 ms. At the parent, each key took 1.40
  to 1.57 s.
- The open runs on a thread of its own (`in_order` is false), the current document stays until
  the answer comes (DOC-12), and the shimmer after 100 ms (DOC-13) is unchanged.
- Peek (`m`, `u`): the model keeps the same path, so `Document::update` keeps the code `Kept`.
- The spare store stays within its bound. Each put and take updates `rows` and `held`, `trim`
  drops by the order of the puts, and the order is cleaned against `held`. The new tests name
  their requirements and sit in `*_tests.rs` files. The changed files are within 300 lines.
  `cargo clippy --all-targets -- -D warnings` passes.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| D20-1 | high     | `src/core/app/files.rs:168`, `src/core/ui/read_plan.rs:120`, `src/core/ui/read_plan.rs:34`, `src/core/app/fit.rs:120` | `Esc` after an edit of a 307 KB rust file blocks the loop for 1.5 s, and for 3.0 s when the edit changed the state of the highlight; at the parent it took 40 ms. | BUDGET-1, DOC-10, DOC-8 | fixed |
| D20-2 | medium   | `src/text/markdown/kept_walk.rs:72`, `src/core/app/fit.rs:188` | A key that changes the state at the end of its line (`(`, `{`, `"`, `/*`) highlights every line up to the limit: 16 to 21 ms for a key at 50 rows. | BUDGET-1, DOC-10 | skipped |
| D20-3 | medium   | `src/core/ui/write_window.rs:114`, `src/core/ui/read_window.rs:115` | After such a key, the rows past the margin are stale. They show with no colors, and the line of the cursor among them takes the colors of the old state. Before e4 a code file always showed in the colors of its whole text. | DOC-8, DOC-17, DOC-25 | fixed |
| D20-4 | medium   | `src/text/markdown/fence.rs:13`, `src/text/markdown/fence.rs:111`, `src/text/markdown/code.rs:54` | The shared cache of pieces counts lines, but each line of code is one entry with two deep copies of the syntect state. After 91,000 lines of rust were opened and closed, about 160 MB stays held. | DOC-26 | fixed |
| D20-5 | low      | `src/text/markdown/fence.rs:88`, `src/core/ui/write_window.rs:161`, `src/core/ui/read_window_tests.rs:23` | No test fails when a code file loses the languages that are off in fences, or when a wrapped code row gets an indent. | DOC-8, NOTE-31 | fixed |

### D20-1: the return to read mode renders the whole code file on the loop

`finish_write` calls `cursor_to_read`, and that calls `fit::shown` and then `read_geometry`. The
model still holds the key of write mode, so `read_geometry` misses it. It then builds the memo
`read-geometry` from `read_rows`, which for a code file is `code::render` of the whole file. At the
parent this was cheap: write mode had just highlighted the same text whole, so the highlight cache
of `file_pieces` held it. Since e4, write mode highlights only lines, so the cache is cold, and the
whole file is parsed on the loop again. After that, `fit_document` fits the model with
`limit: None`. When the edit changed the state, the stale tail of the file is highlighted too.

Probe `probe_x_in_code_then_esc` / `probe_brace_in_code_then_esc` (`tests/probe_code.rs` of the
copy, release, 307 KB of the repository's rust as `src/x.rs`, 160x50). The probe opens the file,
presses `i`, types at the top of the file, presses `Esc` and draws:

| Typed | Commit | `Esc` | `read-rows` made | Model renders |
| ----- | ------ | ----- | ---------------- | ------------- |
| `x` | ab28def3 (parent) | 39 ms | 1 | 0 |
| `fn g() {` | ab28def3 (parent) | 42 ms | 1 | 0 |
| `x` | 6b92f108 | 1.49 s | 1 | 0 |
| `fn g() {` | 6b92f108 | 2.98 to 3.14 s | 1 | 6,443 |

A backtrace in the `read-rows` closure shows `finish_write` → `cursor_to_read` → `fit::shown` →
`read_geometry` → `read_rows`. The commit improves a key from 1.4 s to 3 ms, but it moves a stop
of 1.5 to 3 s to every return to read mode.

Suggested fix: do not fall back to `read_rows` on the loop when the model holds the same path and
text under the key of write mode. Fit the model to the read key before the cursor map, or let
`read_geometry` use the model whose text is the text of the editor. In `fit_document`, fit with the
limit of the screen and the margin (DOC-10, D19-2), not with `None`. Add a test: `Esc` after a key
and after `{` in a large rust file makes no `read-rows` and renders at most the screen and the
margin.

### D20-2: a key that changes the state renders up to the limit

When a typed key changes the state at the end of its line, no old block after it has the new
state. The walk then renders every line up to `limit_of` (the scroll plus two screens), and each
line is a new syntect parse. In the probe of D20-1 at 50 rows, `(` took 16.5 ms and `{` took
21.0 ms. The other keys took 2.6 to 3.7 ms. The kept probe `probe_open_brace_then_read_mode`
(release) inserts `fn g() {` near the top: the update with the limit takes 19 ms. In rust,
`(`, `[`, `{`, `"`, `'`, `/*` and `r#"` all change the state of the lines after them, so this cost
comes often while code is typed. The commit message reports only the keys that keep the state.

Suggested fix: this is within DOC-10, but the size of the margin is an open point of DOC-10.
Render synchronously to the bottom of the screen only, and render the margin after the cycle, when
the loop is idle (the open point allows that), or with the synchronous render of 6.3d. Add a
test with a key that changes the state, and check its cost against BUDGET-1.

### D20-3: stale code rows show with no colors

After a key that changes the state, the blocks past the limit are stale (DOC-17). The model keeps
their rows. The write window shows a stale block as `Part::Plain`, and the read window styles only
`Current` blocks. So when the screen moves past the margin before the next key, the code there has
no colors. The line of the cursor among those rows renders live from its stale `at`, so it gets
the colors of the state before the key. Probe `probe_comment_typed_then_scroll`
(`write_window_tests.rs` of the copy): a rust file of 1,600 lines at width 60. `/* ` is put at the
start of line 2, and the model is updated with a limit of 60 rows. Then the window at scroll 200
with the cursor on line 215 is compared with the whole render. The first different row is `    1`:
the window has the plain text color, and the whole render has the dim italic of a comment. D18-1
covers raw blocks after a paste or a resize. Here a single typed key is enough. Before e4 a code
file never showed this state, because both views rendered the whole file.

Suggested fix: the same synchronous render that is planned for D18-1 and DOC-25: before a draw,
render the stale and raw blocks of the window from the state at their start. Until then, keep the
old styled rows of a stale block, not plain text. Add the probe as a test.

### D20-4: the cache of pieces is bounded in lines, but a line of code costs a state

`Fence::piece` stores `(self.clone(), rows, next.clone())` for each call. For a code file each
call is one line, so each line of code keeps two deep copies of a `Carry`, a `ParseState` and a
`ScopeStack`, as well as its pieces. `CACHE_LINES` limits the cache to 100,000 lines. That limit
fit the pieces of up to 32 lines of a fence, where two states serve 32 lines. The cache is a
static, so it outlives the documents. Probe `probe_piece_cache_memory` (release, alone): 14
chunks of 6,500 lines of the repository's rust are opened with `Kept::code("rs")` and dropped.
The RSS grows by 32 MB after the first chunk, and by 162 MB after 91,000 lines. The `Kept` of
307 KB adds about 8.6 MB (the second `Kept` of the same file, with the cache warm), which is close
to the 10 MB that the plan reports. With the cache, the first open of the file costs 16 MB. Each
block also keeps its own `Arc` of the state at its end, so a line holds three copies of a state.

Suggested fix: weigh the entries of the cache by their size (the lines plus a cost for each
state), or keep the states behind an `Arc` in `Fence`, so that the cache, the blocks and the
next block share one copy. Record the limit of memory of this cache in the answer to the open
point of DOC-26.

### D20-5: two rules of e4 have no test that fails

The property tests use `rs`, `py` and an unknown language, and `rust` and `python` are on by
default for fences.

- Mutation: `Fence::file` calls `highlight::start(lang, false)`. All 96 tests of code, `Kept` and
  the windows pass. A probe that compares every file of the repository with the whole render
  fails: `.md`, `.html` and `.toml` files lose their colors.
- Mutation: `indent_of` ignores `code`. All 96 tests pass. No line of the strategies has a run of
  spaces at a wrap. Probe `probe_wrapped_code_row_with_spaces` (`let a = 1;` and 25 spaces and
  `// x` at width 12) fails at column 12: the cursor of the window and that of the whole render
  differ.

Suggested fix: add a language that is off for fences (`toml` or `html`) to `code_file()` and to
`file()` in `kept_code_tests.rs`, and a line with a run of spaces longer than the width.

## Fix review

Reviewed: d9ff0c8a, the fix of D20-1 to D20-5. It also fixes the findings of parts 18 and 19,
which this section does not judge. The review used a new copy of the repository. It reran the
probes of the first review at d9ff0c8a (release, 307 KB of the repository's rust at 160x50) and
ran the probe of D20-3 at 6b92f108 too, to show that the probe sees the defect. It checked each
new test with a mutation.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D20-1 | d9ff0c8a | a critic with a new context that did not write the fix | accepted | `cursor_to_read` takes `fit::read_model`, which fits the model to the read key with the limit of the screen and the margin. `Esc` after `x`: 18 ms (was 1.49 s); after `fn g() {`: 15 ms (was 2.98 s); after `/* `: 15 ms. Each made no `read-rows` and rendered no block in the model. With the old call (`fit::shown`) put back, `esc_after_an_edit_of_a_long_code_file_renders_the_window` fails. |
| D20-2 | d9ff0c8a | same | rejected as a fix; accept as a skip with the plan note | The margin is a quarter screen. At 50 rows, `{` at the top of the file takes 13.5 ms and `(` 9.8 ms (were 21.0 and 16.5 ms). Other keys take 2.6 to 3.9 ms, `/* ` included, because the lines in a comment parse fast. A key at the top still parses the screen and the margin, about 62 lines at 0.2 ms each, so it stays over the 8 ms of BUDGET-1 on a large screen. No margin removes that cost. Only a cheaper highlight, or colors rendered after the cycle, can do it. The plan now records this (`{` 16 ms, "a cheaper highlight or an asynchronous render of the colors"). The finding should stay open as `skipped`, tracked by that plan note, not be closed as `fixed`. |
| D20-3 | d9ff0c8a | same | accepted | The fit renders the stale blocks of the window before a draw, in both modes (`fit_window`, `fit_read_window`, `Kept::extend`). App probe: `/* ` typed at the top, then six `PageDown` in write mode and six in read mode. Every `fn`, `let` and `pub` on the screen has the comment color, and each `PageDown` takes 1.4 to 1.9 ms plus a 1.2 ms draw. At 6b92f108 the same probe finds 6 to 11 such rows on the screen without the comment color from the third `PageDown` on. With `fit_window` turned off, three markdown tests of `document_text.rs` fail. The code test `a_scroll_after_an_opened_comment_shows_the_colors_of_the_whole` checks a copy of the fit loop in the test, not `fit_window` itself. The app path for code is the same, and the app probe passes. |
| D20-4 | d9ff0c8a | same | accepted | The fences share their state through an `Arc`, and the cache weighs each entry at `STATE_BYTES` (1 KB) plus its pieces, up to 32 MB. With the same 91,000-line probe, the RSS levels off at +70 MB after 58,500 lines, where it rose to +162 MB before. The plateau includes memory that the allocator keeps after the cache starts again. `the_cache_of_pieces_stays_within_its_bytes` checks the limit by the estimate and the shared state. It does not check that 1 KB is near the real size of a state. That is acceptable for a limit by estimate. |
| D20-5 | d9ff0c8a | same | accepted | `toml` and a long run of spaces are in the strategies. Mutation `Fence::file` → `start(lang, false)`: three property tests fail (the read window, the write window, `the_lines_of_code_render_as_the_whole_file`). Mutation `indent_of` ignores `code`: `the_window_of_a_code_file_is_the_whole_file` fails. |

Regression checks, all without a failure:

- Every file of the repository read as code still renders as the whole file. This includes the
  `.md` files in the language `md` and the `.html`, `.toml`, `.sh` and `.yml` files, after the
  change of the state to `Arc<Carry>`.
- `cargo clippy --all-targets -- -D warnings` passes at d9ff0c8a, and so do `code_size`,
  `traceability`, `doc_limits`, `user_data_writes` and the fence tests.
- The open of the 307 KB file still takes 1.42 s in the runtime, as the plan accepts until 6.3d.
  An open of the same text with the cache of pieces warm takes 38 ms.

## Checks run

- `cargo clippy --all-targets -- -D warnings` at 6b92f108: passes.
- `cargo nextest run --cargo-profile release` on the tests of code, `Kept` and the windows: 106
  passed.
- Probes (in the copy only): `probe_real_files_render_as_whole`, `probe_real_files_edits`,
  `probe_cost_of_a_big_rust_file`, `probe_piece_cache_memory`,
  `probe_open_brace_then_read_mode`, `probe_x_in_code_then_esc`,
  `probe_brace_in_code_then_esc` (also run at ab28def3), `probe_small_code_files`,
  `probe_comment_typed_then_scroll`, `probe_wrapped_code_row_with_spaces`, and the three
  mutations above.


D20-2 skipped: a key at the top of a rust file still parses about one screen of lines (~0.2 ms each); the plan (6.3, after the fixes of parts 18-20) names a cheaper highlight or colors rendered after the cycle. Accepted by the critic.
