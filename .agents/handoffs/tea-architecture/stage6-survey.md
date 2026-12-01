# Stage 6 survey: the document today (at 5cee9d9)

Notes for stage 6 (the document), from a read-only survey of the code.

## Where the geometry lives today

- Read rows: `ReadRows` (`src/core/ui/read_plan.rs`), built by `read_rows` from
  `app.docs.files.note().body` (not the editor), with the head (title, worktree, date, tags,
  recap, review) in front; memoed in `src/core/ui/memo.rs`. `fit::shown(app)` reaches it from the
  core through `layout(app)` → `read_plan`.
- Write rows: `WriteRows`/`write_shown` (`src/core/ui/write.rs`), memoed with the cursor line in
  the key (`render_live` shows the cursor line as source), so every move to another line renders
  the whole document again. `fit::written(app)` reaches it.
- Two sources of the text: read mode renders `Note.body`, write mode `Editor.lines`.
- No version of the text exists (`Editor.dirty`, `History`, `Draft.last_edit` only).
- The markdown parse has no blocks as data and no incremental path; the highlight (syntect) runs
  inside the render and is baked into the spans.

## Cursors

- `Reader` (`src/core/editor/reader.rs`): `Pos = (row, col)` is a screen row of `ReadRows.text`,
  head rows included; its `scroll` is also the scroll of write mode (in other rows).
- `read::Msg` carries `Rc<ReadRows>` (`MoveRows`, `MoveCol`, `MoveWord`, `SoftStop`).
- The write cursor is a source line and char (`Editor.row/col`).
- Conversions: `cursor_map.rs` (mode switch), `place_reader` (clicks), `tasks.rs`, `selection.rs`,
  `say.rs`, `place_when_open` (`Place::Row/Line/At`), `LastDoc` in the saved state (screen rows on
  disk).

## Latent problems found

- `steps.rs:39` gives a source line as `Place::Row` (a screen row), and ignores the head rows.
- `source_rows` uses the configured column width, not the column that the code file has.
- Three wrap paths: the rendered rows, the editor's `wrap_line` (write-mode wheel and the hard
  break of `Type{width}`), and `code::render`.

## Riskiest couplings

- Head rows inside the document geometry (they change with no edit).
- The cursor line inside the write geometry.
- The core calls `core::ui` (`layout`, `read_plan`, `write_plan`) from `update`.
- Saved places in screen rows (`LastDoc`).
- The highlight inside `Rendered` (find preview, recap and delta use it too).

## Tests most likely to break

Unit: `reader_tests.rs`, `read_tests.rs`, `cursor_map_tests.rs`, `write_rows_tests.rs`,
`markdown/mod_tests.rs`, `memo_tests.rs`, `text/code_tests.rs`. Integration: `layout.rs`,
`view.rs`, `write_keys.rs`, `table_selection.rs`, `ui_flows.rs`, `find.rs`, `float.rs`,
`interactivity.rs`, `text_input.rs`, `selection_keys.rs`.
