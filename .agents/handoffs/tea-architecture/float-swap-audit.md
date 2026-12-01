---
status: "draft"
date: "2026-11-30"
branch: "tea-architecture"
level: "the sites that read or write the mode, the focus, the open document and the pinned thread while a float is open (S6b)"
---

# The swap of the float: what reads it

After S6a, `Float::swap` still swaps `app.mode`, `app.focus`, the open document and its as-is
mark (`files.swap_current`) and the pinned thread (`threads.swap_pinned`). While a float is open
the app holds (Write, Note, None, None, None). An audit of 2026-11-30 (code at `178921e`) found
these sites on the paths that run while a float is open. Paths are under `src/core`.

## Writes that would change the screen behind without the swap

1. `app/files.rs:100` `write_note` -> `files.saved` (`app/files_text.rs:25-28`): sets `current`
   to the saved path and drops `as_is`. Callers in a float: `close_float`, `write_undo`,
   `write_redo`, `undone` (`undo.rs:41,65,91`), autosave (`wake.rs:79`), `title_into_float` ->
   `save` (`work/title.rs:193`).
2. `app/files.rs:101` `mark_edited` -> `sync_visit` (`work/mod.rs:55`) reads `files.current()`.
3. `app/say.rs:101-102,115` `start_say`: reads `files.current()` and `mode`, sets
   `focus = Claude`.
4. `app/chat.rs:19-23` `open_panel` (from `start_say`, alt-drag `mouse_to_chat`
   `selection.rs:133-136`): writes `mode` and `focus`.

## Reads in the keys of the float

5. `work/review.rs:56` `review_key`: `mode` picks the pane of the hint.
6. `work/review.rs:64,68` `review_now`: `files.current()`; `mode == Write && dirty` saves first.
7. `app/info.rs:180` `change_width`: `files.current_path()` is a code file.
8. `app/fit.rs:135` `text_width`: guarded by `float().is_none()`.

## Paste (`chat.rs:243-258` `paste_in`)

9. `field_now` -> `key_pane()` (`input.rs:219-233`), `pane_terminal()` (`terminal.rs:81`),
   `chat.rs:253` `focus == Claude`, `chat.rs:255` `mode == Write`.

## Mouse in the float (`mouse.rs`)

10. `mouse.rs:96,99` `mode == Theme` (font list); `mouse.rs:132` -> `tasks.rs:10` `mode == Write`
    (else `shown()`, `files.current()`, `note_text()`); `mouse.rs:135` `Region::Note if mode ==
    Read` (`place_reader`); `mouse.rs:219` wheel `mode == Write`; `count.rs:87` the pane of a
    selection; `selection.rs:123` alt-drag `read_context` (`selection.rs:62`, `files.current()`).

## Timers, settle, agent events

11. `wake.rs:62,77` autosave only in `mode == Write`.
12. `settle` -> `sync_visit`; `doc_tick` (`chip_view.rs:211`) -> `scope()` (`info.rs:137-143`:
    pinned, then `mode == Write && writer.path().is_none()`, then `files.current()`);
    `attention_tick` -> `sees` (`attention.rs:76`, mode Read or Write).
13. `files.rs:18,116,146` (`notes_loaded`, `change_doc`, `note_outside`): merge into the editor
    only in `mode == Write`; `files.rs:34` `place_when_open` -> `note()`.
14. `attention.rs:128` `on_focus`: `mode == Write` reloads after the agent.
15. `version.rs:91,100,103`, `files.rs:278-290` (`follow_session`, `open_session_doc`,
    `open_file`): read and write `current`, `mode`, `threads.unpin`.
16. `work/title.rs:194` -> `files.moved` (`files_ops.rs:109-115`): today a rename of the document
    behind during a float misses `Behind`.

## Fit and view

17. `fit.rs:47` `rekey.follow((focus, mode, ..))` must see (Note, Write) for a float (REKEY-30).
18. `ui/write.rs:62` `draw_write`: `!(threads.shown() && focus == Claude)` hides the cursor.
19. `ui/float.rs:67` `draw_float_top` -> `doc_branch` (`branch.rs:31-35`) matches `mode`.
20. Not affected: `ui/status.rs` (not drawn in the float pass), the overlays and the layers,
    `fit_editor`, `write_plan`, `track_recent` (guarded).

## The split that follows from it

- **The document of the active editor.** Sites 1, 2, 3, 5, 6, 7, 10 (tasks, alt-drag), 12, 13,
  15, 16 and 19 want "the file of the editor that has the keys": `writer.path()` in a float, else
  the open document. S6b gives them that and stops `files.saved` from changing the open document
  of the screen behind for a save of the float; then `current`, `as_is` and `pinned` leave the
  swap.
- **The mode and the focus** of the float are the mode and the focus of its panel: sites 3, 4, 9,
  10, 11, 14, 17 and 18. They leave the swap with S7, when `focus` becomes the active panel and
  the float is one; until then `Float::swap` keeps only the mode and the focus, and S6c makes the
  float an overlay of the stack.
