# Critic review of 948f8b1a (#290 part 1: a view of the editor of plain data)

Verdict: **ACCEPT**. All findings are low; none blocks the commit.

## What was checked

- **Behavior.** Each field of `Screen` equals what the old reads gave, for the same pass:
  - `scroll`, `row`, `col`, `anchor` are the fields that the `Reader` getters returned (`reader.rs:37-55`).
  - `selection` is `Reader::selection()`.
  - `mode` is `Seen::mode()`.
  - `text_selected` is `seen.editor().selection().is_some()`, the old write arm of `keys_of`.
  - `dirty` is `seen.editor().dirty`.
  - `saved_at` is `Seen::saved_at()`.
  - `file` is `seen.path().is_some()`, which maps to the old `Some(_)`/`None` arms of `status_right`.

  The pass is unchanged at each call site. `back_button`, `read_plan`, `write` and `write_shown` use `fr.pass`/`pass` as before, and `code_hover` uses `Pass::Front` through `reader()`. In `draw_read`, the view is taken once and passed to `table_of`, `screen_rows` and `place_cursor`. `app` is `&App`, so nothing changes in between. The old shadowing of `view` by the rows is gone (`rows`).

  In read mode, `selection` and `anchor` come from the reader. In write mode, `NoteKeys::Write` takes `text_selected` from the text editor, as before. No snapshot changed.
- **Plain data.** `Screen` is `Copy` and holds no borrow, trait, function or text row. It is not a type that the model holds: it is assembled for the screen, and each field has a reader in the screen modules (`anchor` in `table_of` and `keys_of`; `selection` in `read_marks`). `Writer::view(&self, pass)` returns a value, as step 6 of the skill requires.
- **The rename `view → reader` hides no read.**
  - In `tests/app-graph.md`, each module that only renamed (`code_nav*`, `cursor_map`, `decor_ask`, `fit*`, `jumps`, `link_open`, `mouse`, `read`, `selection`, `tasks`, `version`, `note_tabs`, `say`, `code_comments`, `ui::code_hover`) keeps its cohesion count. Only `Writer.view`/`Seen.view` became `Writer.reader`/`Seen.reader`.
  - `tests/app-graph.dot` changes no edge outside the seven screen modules and the new `Screen` node.
  - The word diff of all renamed files has only `.view()` → `.reader()` and the line breaks that rustfmt moved.
- **Each drop of a key is a real removal:**
  - `graph_cross_edges` −1: `ui::status → text::editor::Editor` is gone, and status no longer touches the text editor.
  - `graph_core_cross_edges` −2, `tea_edges_past_the_parent` −2: `back_button` (Seen + Reader → Screen) and `status` (Seen + Reader → Screen). The other five modules swap Reader → Screen one for one.
  - `graph_foreign_reads` −2: the same −4, offset by +1 for status (Editor) and +1 for `read_marks → Screen (reads)`. Before, `read_marks` used `view.row()` and `view.selection()` on a typed `&Reader` parameter. The graph does not see method calls there (skill §11), so those reads were uncounted; they are now counted field reads. This is honest, and the key still goes down.
  - The reads of the view are still counted: the screen modules sit in the root, and the editor's parent is `docs`, so they are grandparent reads. They stay in the foreign reads and in the edges past the parent.
  - `tea_components_without_shape` −1: `core/editor (no view)` is gone, and the editor now has a view by step 6.
- **Formatting.** No changed file that `tests/unformatted-files.txt` lists (`code_nav.rs`, `cursor_map.rs`, `fit_model.rs`, …) was reformatted: those files have renames only. The files that got rustfmt layout (`ui/read.rs`, `ui/status.rs`, test files) are not in the list at `f65a4f7c` or at `948f8b1a`. Both format checks passed (`/tmp/s4-check-290a.log`).
- **Tests and limits.**
  - `screen_tests.rs` gives a `Writer` and messages and checks the view only (COMP-4). Its tests name COMP-1, VIEW-1, FLOAT-8 and ACTIVE-2.
  - The largest changed source file has 295 lines (`ui/status.rs`).
  - The log of this tree shows clippy, 4972 tests passed, the doc tests and the format checks.
  - The commit message has a Conventional header and Motivation/Modifications/Result, with no attribution line.
  - The version is unchanged, which is correct by ADR 0041.
  - Writing the tests first cannot be verified from a single commit.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|----------|----------|------|---------|---------------|---------|
| 1 | `src/core/ui/code_hover.rs:51` | Low | COMP-1 / VIEW-1 (consistency); skill §11 "the view gives what the screen draws" | One screen module still draws from the reader: `query::docs(app).writer().reader().scroll()`. The module doc of `screen.rs:3` says that the screen takes these values from the view, "not from the reader". | `query::docs(app).writer().view(Pass::Front).scroll` (the same pass as `reader()`). The count stays the same (Reader → Screen), and it matches the other screen modules. Or name `ui::code_hover` among the modules that still wait. | open |
| 2 | `src/core/editor/screen.rs:14-20` | Low | Documentation clarity | `row`, `col`, `anchor` and `selection` are documented as "the cursor" and "the selection". They are the read cursor (a row and a char of the shown text). Write mode has its own cursor in the source (`app/cursor_map.rs:1-2`). Someone who later draws write mode from `Screen.row` would draw the wrong place. | Say "the read cursor: a row and a char of the shown text", and "the selection of read mode". `text_selected` is the selection of write mode. | open |
| 3 | `src/core/editor/writer_active.rs:57`, `writer.rs:60`, `float.rs:18`, `pass_tests.rs:23` | Low | Naming | After the rename, the getter is `reader()` and `view(pass)` gives a `Screen`. But `view_mut()` still returns `&mut Reader`, the fields `Writer.view`/`Float.view` hold the `Reader`, and the assert message says "each editor has its view". A method `view` and a field `view` of different types on `Writer` invite confusion. They also tie the graph to how it tells a field from a method of one name. | Rename `view_mut` → `reader_mut`, the fields to `reader`, and the message to "its reader". This is a change inside the component, with no effect on any count. | open |
| 4 | `src/core/editor/screen_tests.rs:8-30` | Low | Code (duplication) | `writer_of` is a verbatim copy of `read_tests.rs:12-18`. | One `#[cfg(test)]` helper in the editor that both test files use. | open |
| 5 | `src/core/editor/screen_tests.rs:63` | Low | Tests (meaning) | The assertion "a read changes nothing" cannot fail: `view` takes `&self`. | Drop it, or keep it as documentation. | open |
| 6 | `src/core/editor/screen.rs:27` | Info | Skill step 4 (fact rule) | `saved_at: Option<DateTime<Local>>` is a chrono type that `Draft` also holds. The fact rule excludes "a type outside the child and `shared`", but it lists "a time" as a fact. No count depends on it here, because the readers are the grandparent and are counted anyway. | No change needed. If a later critic objects, the view could give the `%H:%M` text. | no change needed |
