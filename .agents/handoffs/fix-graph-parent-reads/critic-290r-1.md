# Critic review, round 1: the rest of #290 (dd5f6657)

## Verdict

**CHANGES NEEDED (minor).** The design is honest and the drops are real. The behavior is unchanged
in each module I traced. The remaining findings are small: a few sites that the new facts fit but
that the commit left out, a "What stays" list that leaves them out, and a group test that does not
cover all of its relays. None of them is a hidden read, and none changes a key upward.

## (1) Are the docs queries real queries?

`src/core/docs/editor_queries.rs` holds 21 methods. Each one is a 1:1 relay to a `Writer` query in
`src/core/editor/writer_facts.rs` or `writer.rs`. By the letter of step 4 of
`.skills/tea-component/SKILL.md`, each is a query of the docs group. It is a method of the model of
the child, in the code of the child, and takes `&self` and facts (`String`, `Option<&Path>`,
`Instant`). It gives a value of std or of `shared` (`LastDoc` by value: no borrow, no trait, no
function, no model). No method gives a type of the editor (`Editor`, `Reader`, `Float`, `Say`,
`Mode`, `Seen`) or a borrow of one. In the 18 root modules that I read, the root names no editor
type at the replaced sites: attention, chat, code_hover, code_nav, code_occurrences, cursor_map,
events, files, float, fit, jumps, link_open, lsp, mouse, note_tabs, read, say, selection, tasks,
undo, version, wake, write and write_rows. The removed `Mode` imports confirm it.

The §11 hidden-read forms do not apply:

- No 1:1 wrapper sits in the root. The relay is in the child, the docs group, which holds the
  `Writer` as its own field.
- No getter read moved into a view.
- No value reaches the root through a call that the graph cannot type and that still gives a
  model.

The precedents are 1:1 relays of the same kind that were accepted earlier:
`large_queries.rs` (`large_open`, `large_saving`, `large_autosave_waits`) and `work_queries.rs`
(`delta_open`, `visit_counts`, `delta_diff`). The pattern-4 reading of
`docs/guides/elm-refactoring.md` holds too: the owner (the editor) computes the fact, and its
parent (docs) publishes it.

The one value close to the line is `edit_lines() -> &[String]`, a borrow of the line buffer of the
editor (finding 4). Step 4 allows a slice of std, and `cursor_map` needs it with no copy (BUDGET-1),
so it is allowed. It is still the whole text, which the guide's "Not" names ("a reference to the
whole model under another name").

## (2) Behavior

- `code_occurrences`: `Mode` has only `Read` and `Write` (`src/core/editor/kinds.rs:6`), so
  `matches!(mode, Read | Write)` was always true. In `cursor_name`, `path?` and `lines.get(row)?`
  swapped order. Both are free of side effects and both give `None` when either is missing.
- `read_place` matches each old site:
  - `jumps::here`: `Some(&at.doc) == open` with `Option<&PathBuf>` is the same test as
    `Some(at.doc.as_path()) == open`.
  - `note_tabs::sync_active_tab`: `LastDoc` has exactly the fields path, scroll, row, col and
    text (`src/core/shared/state.rs:116`). The old code overwrote the four place fields and kept
    the path, and `read_place(doc.path, ..)` gives the same value.
  - `version::track_session_doc`: `last.path == doc` holds in both branches before `*last = place`,
    and the filter `at.doc == p` is unchanged.
- `writing()`, `read_*` and `edit_*` go through `self.mode()`, `self.reader()` and
  `self.editor()`, which are `seen(Pass::Front)`, the same values as the old
  `writer().mode()/reader()/editor()`.
- In `write.rs`, `file()` and `path()` are the same draft path (`pass.rs:75-81`).
- `lsp`: `held_text()` reads the same `held()` editor as before.
- `events`: `say_key() == Some(key)` is the same as `say().is_some_and(|s| s.key == key)`.
- The other sites I traced (`float_failed`, `tasks`, `wake`, `say_in_editor`, `write_rows`) are the
  same reads.
- The commit changes no file under `tests/snapshots/`.

## (3) `cursor_map`

The reasons hold:

- It maps rows of `fit::shown`, which come from the key of the root (theme, head, width).
- Its source while no editor holds the note is `ui::doc_lines` (`read_cursor`).
- It also serves rows that the editor does not hold.

If it moved into the editor, each root caller would get a `uses` edge into `core::editor`. The
module doc states this.

## (4) Tests, limits, attribution, open reasons

- `writer_facts_tests.rs` tests the editor alone, and `editor_queries_tests.rs` tests the group
  alone (COMP-4). Both name requirements. The group test names only `docs` and `editor`, its
  child.
- The report says the read-place filter was broken on purpose once to see the test fail.
- No file grew past its limit because of the commit. The files above 300 lines were above it
  before, and `code_size` counts code lines.
- The commit has no AI attribution.
- The reasons that #290 stays open are true:
  - Expected 1 is open. The `ui` modules still read `Seen`/`Reader`/`Writer` for the frame.
  - The keys of Expected 2 already did not count the editor.
  - The DOC-1 test is in `files_apply_tests.rs:2163`, and `document.md:77` names it.
- The list of what stays is incomplete (finding 2).

## Findings

| # | Location | Severity | Problem | Suggested fix |
|---|---|---|---|---|
| 1 | `src/core/app/selection.rs:258-261` `add_line_to_chat` | Low | It still reads `app.docs.writer().editor()` for `selection()`, `row`, `selected_text()` and `lines[row]`. It uses no rows of the screen, and the new facts cover it exactly (`edit_selection`, `edit_cursor`, `edit_selected_text`, `edit_lines`). `selection` is in the list of 42, and the commit says it stays only "with the rows of the screen". | Use the facts, as in `say::say_in_editor`. |
| 2 | `src/core/app/work_title.rs:39-42,52-54,63,73,100-104,121-124`; `steps.rs:243`; `fit.rs:63` | Low | Update modules that are not screen modules and take no `Pass` still read through `writer()`. `work_title` reads `float().opened`, `editor().text()` and `path()`. `steps` and `fit::active` read `mode()`. The "What stays" lists of the commit body and of the report leave them out, so the stated reasons for `Refs #290` are incomplete. | Either add facts (`float_opened() -> Option<…>`, `edit_text() -> String`, and a mode fact or `writing()`) and move these sites to them, or name them in "What stays" with a reason. |
| 3 | `src/core/docs/editor_queries_tests.rs` | Low | The group test covers 12 of the 21 relays. It does not cover `say_key`, `edit_anchor`, `edit_selected_text`, `edit_want_x`, `edit_version`, `held_version`, `held_text`, `last_edit`, `idle`, `undoes_external` or `asks_external`. A crossed relay (for example `edit_anchor` → `edit_cursor`) would pass every test. | Add one test of the group that reaches each of the remaining relays after its messages: the say mark, a selection, a typed char, Touch. |
| 4 | `src/core/docs/editor_queries.rs:64` `edit_lines` | Info | It gives a borrow of the whole line buffer of the editor. This is allowed by step 4 (a slice of std) and needed by `cursor_map` (BUDGET-1). Other callers (`tasks`, `code_nav`, `code_hover`, `link_open`, `code_occurrences`) use only one line. | Optional: a fact `edit_line(row) -> Option<&str>` for the one-line callers, so that only `cursor_map` borrows the whole text. Or say so in the PR body. |
