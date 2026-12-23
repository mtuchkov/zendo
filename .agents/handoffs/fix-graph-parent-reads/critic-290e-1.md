---
status: "draft"
date: "2026-12-22"
scope: "refactor/editor-draws, commits 26a0a725, 740a84b6, c106d398 (#290, end, part 1)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: #290 end, part 1 (26a0a725, 740a84b6, c106d398)

The review covers the three commits that make the root ask the editor of a pass for plain facts
(`writer_pass_facts.rs` relayed by `docs/editor_pass_queries.rs`), make `ui::write`, `decor_ask`
and `link_open::code_line` decide from facts (`writer_document_facts.rs`), and make the selection
and the row clicks of read mode answer from the rows of a key (`writer_read_facts.rs`). The
design change is real and keeps the behaviour. One medium gap remains: the docs relays of the
second and third commits have no test of the docs group alone.

Verdict: REJECT (R-1 only; the other findings are low).

## Scope

Reviewed: `git show` of 26a0a725, 740a84b6 and c106d398 (src, `tests/graph-baseline.toml`, the
graph reports), against AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, code limits, tests) and
`.skills/tea-component/SKILL.md` sections 4 and 11.

Not reviewed: part 2 (the editor view that draws) and 7042d459 (base branch).

What holds:

- Behaviour: each replaced chain gives the same value. `writes_in` = `seen.mode() == Write`;
  `float_in`/`float_rect_in`/`float_error_in`/`float_opened_in` = `seen.float()` maps;
  `path_in` = `seen.path()` (also for the old `seen.file()`, same draft field); `save_in` and
  `read_selects_in`/`text_selected_in` equal the fields of `Writer::view`; `highlight_asks_in`
  keeps the window of `near` (2 × height around the scroll); `code_line_run` keeps the filter on
  path, code and line text; the `read_*` answers use `self.document()`, which equals
  `seen(Front).document()` of the old `read_geometry`, and `self.reader()` as before.
  No snapshot file changes.
- BUDGET-1: no new allocation in the draw path. `text_in`, `float_error_in`, the path clone of
  `write_key` and the `Vec` of the asks allocated before too; `rows_of` clones an `Rc`.
- Relays give plain data: std values, slices, `&str`, `Option<&PathBuf>` (texts, paths and
  slices of std by section 4). Exceptions are disclosed: `Option<Rect>` (one new docs → `Writer`
  item, said in 26a0a725) and `Vec<Ask>` (R-8).
- Baseline drops: they come from removing `writer().seen(pass)…`, `writer().view(pass)…` and
  `fit::shown(..).text/rows/note` chains of the root, not from a form that hides a read
  (section 11). No local rebinding, macro or tuple trick hides an edge.
- CORE-1, MODEL-2/3: the new methods take `&self` and facts and do no IO; no model changes
  outside `update`.
- Code limits: the new files are 105 to 126 lines; clippy (with the function-length limits) is
  clean.
- Tests of the editor alone (`writer_pass_facts_tests`, `writer_document_facts_tests`,
  `writer_read_facts_tests`) give a model and messages and check answers; they name requirement
  IDs.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `src/core/docs/editor_queries.rs:78-127`, `src/core/docs/editor_pass_queries.rs:108-121` | The relays `highlight_asks_in`, `code_line_run` (740a84b6), the nine `read_*` relays of c106d398 and `version_in` (26a0a725) have no test of the docs group alone; the earlier relays of #420 and of 26a0a725 do. | COMP-4, AGENTS.md Tests (TDD) | |
| R-2 | low | `src/core/editor/writer_facts.rs:13-130`, `src/core/editor/writer_pass_facts.rs` | Two queries per fact: the front-only queries (`writing`, `float_open`, `float_opened`, `read_scroll`, `read_selects`, `edit_path`, `edit_text`, `edit_lines`, `edit_cursor`, `edit_selection`, `edit_version`) and the new `_in(pass)` ones give the same answer for `Pass::Front`, each in `Writer` and in `Docs`, with separate code that can drift apart. | COMP-2 (interface) | |
| R-3 | low | `src/core/editor/writer_pass_facts.rs:93`, `src/core/editor/writer_document_facts.rs:29` | `save_in` gives `(bool, Option<DateTime>, bool)` and `code_line_run` `(String, bool, usize, Vec<u64>)`: positional bools that a swap would not catch. | - | |
| R-4 | low | `src/core/editor/writer_document_facts.rs:21` | The window rule "a screen above and below" is now in two copies: here and `near` in `src/core/app/decor_ask.rs:18`. | - | |
| R-5 | low | `src/core/editor/writer_pass_facts_tests.rs:89-90,111` | The tests set `w.editor_mut().anchor` and `.col` directly; `Msg::Anchor` and `Msg::Cursor` exist. | COMP-4 | |
| R-6 | low | `src/core/editor/screen.rs:4-6` | The module doc still says `ui::code_hover` takes the scroll from its reader; 26a0a725 made it ask `read_scroll()`. | - | |
| R-7 | low | `src/core/app/fit.rs:210-222`, `src/core/editor/writer_read_facts.rs:12-23` | `fit::shown` and `fit::shown_key` repeat the area; `rows_of` and `kept_rows` (and `ui::read_geometry`) repeat the key filter. | - | |
| R-8 | low | `src/core/editor/writer_document_facts.rs:12` | `highlight_asks_in` gives `Vec<text::decor::Ask>`, whose `Arc<Chunks>` the model's kept rows share: no fact by section 4 (a type of neither the child nor `shared`). The root only forwards it into `Cmd::Highlight`, and the commit says that the cross edges rise by 2. | tea-component §4 | |
| R-9 | low | c106d398 message; `src/core/app/link_open.rs:145` | The motivation names "the search of a link" among the readers of `fit::shown`, but `link_open::reader_at` still reads `fit::shown` and the modifications do not list it. | - | |

### R-1: untested relays

Suggested fix: add to `editor_pass_queries_tests.rs` a check of `version_in`, `highlight_asks_in`
(a document with a code run gives one ask) and `code_line_run`, and add a test in
`editor_queries_tests.rs` that gives the docs group a document and a read selection and checks
`read_row_text`, `read_row_of_line`, `read_row_is_note`, `read_head_rows`,
`read_selection_rows`, `read_selection_text`, `read_selects_in_table`, `read_seed` and
`read_source_lines` for the key and for another key.

### R-2: two queries per fact

Suggested fix: write each front-only query as `self.x_in(Pass::Front)` (or retire it in part 2
and call the `_in` form), so that one code path answers.

### R-3: positional tuples

Suggested fix: give the answers small fact structs of the editor (`Save { dirty, saved_at,
file }`, `CodeRun { lang, every, line, hashes }`); section 4 allows a type of the child by value.

### R-4: the window in two places

Suggested fix: one function in `text::decor` (for example `window(row, height)`) that both use, or
let the root pass the range.

### R-5: fields set in a test

Suggested fix: `update(&mut w, Msg::Anchor((0, 0)), at)` and `Msg::Cursor { row, col }`.

### R-6: stale doc

Suggested fix: drop the sentence about `ui::code_hover`.

### R-7: repeated key and rows code

Suggested fix: build `shown` from `shown_key` plus one rows lookup; build `rows_of` on
`kept_rows` (`kept_rows(key).map_or_else(Rc::default, ..)` through the document's `Rc`).

### R-8: `Ask` is no fact

Suggested fix: no code change needed now; state in the pull request that the asks are a command
payload that the root forwards without a read, and why the rise of `graph_cross_edges` by 2 is the
price.

### R-9: commit message claims the link search

Suggested fix: move `reader_at` to the read facts in part 2, or say in the pull request that it
waits.

## Checks run

In an archive of c106d398 (`/data0/tmp-s4/critic-290e-1`, own target):

- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo nextest run --no-fail-fast`: 5222 run, 5221 passed, 16 skipped, 1 failed:
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, which needs a `.git` at the manifest
  folder; the archive has none (environment, not the change). The snapshot tests, the graph and
  baseline checks, `code_size` and the new unit tests pass.
- `cargo test --doc`: not run (no doc test changed).
