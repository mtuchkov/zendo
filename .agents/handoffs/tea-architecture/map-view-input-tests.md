# Map of the current TUI: draw, layout, mouse, keys, tests

Working note of the move to the core and the runtime (ADR 0028). Read on 2026-11-29, commit
50457bd. Not documentation.

All paths are relative to the root of the repository. `tui` means `src/tui/mod.rs`.

## 1. Draw path
- `App::draw` (`src/app/mod.rs:229-236`): calls `files.follow_current()` if `state.tree` is on. It then moves `self.frame` out with `mem::take`, so `app.frame` is a *default/empty* Frame during the whole draw (see the comment at `ui/read.rs:139`). Then it calls `ui::draw(f, self, last)`, which returns the new Frame.
- `ui::draw` → `draw_into` (`src/ui/mod.rs:69-140`), in this order:
  1. If a float is open: `draw_float` (`ui/float.rs:9`). It calls `draw_into` again for the screen behind, then dims it, then draws the float frame, `draw_float_top`, `draw_write`, help (`draw_help`), `draw_selection` and `draw_external_question`.
  2. `drop_old_review`, `cli.resize`, `fr.clear_buttons`, `rekey.follow`.
  3. `hold` → `draw_hold` (`ui/cli.rs:51`) and return. `cli.view` → `draw_cli` (`ui/cli.rs:38`) and return. Both end with `draw_selection`.
  4. Background block, then the root vertical layout `[top, gap, main, rule, status]` (`mod.rs:98-105`), then `fr.clear_places`, the rule, and `fr.view_height = main.height`.
  5. The mode decides what fills `main`:
     - Find: `draw_find` (`ui/find.rs:10`), its rect goes to `overlay`.
     - Theme: `draw_read` + `draw_themes` (`ui/overlays.rs:4`).
     - Read/Write/Help: `draw_panes` (`mod.rs:167`), then `draw_chip_view` (`ui/chip_view.rs:44`), then `draw_help` (`overlays.rs:67`) if Help.
  6. Inside `draw_panes`, each pane: Tree → `draw_tree` (`ui/tree.rs:5`, plus `tree_strip::draw_strip`); Note → `draw_left` (`ui/layout.rs:81`), which picks `draw_write` (`ui/write.rs:5`) or `draw_read` (`ui/read.rs:112`); Delta → `draw_delta` (`ui/delta_pane.rs:4`); Claude → `draw_panel` (`ui/chat.rs:4`). Edges between panes are drawn at `mod.rs:188-193`.
  7. `draw_panel` draws: the agent row or column, the terminal buttons, `draw_pane_terminal`, the head, `draw_transcript` (`ui/thread.rs:268`), `draw_new_rows`, `background::draw`, `draw_input`, `draw_at` / `draw_slash`.
  8. Then: `draw_top` (`layout.rs:94`, with `draw_top_right`), `draw_bottom` (`ui/status.rs:21`, status bar or file prompt), `draw_confirm`, `draw_questions` (music and external), `tips::draw_tips`, `rekey::draw_key_float`, and last `draw_selection` (`mod.rs:143`).

## 2. State that the draw changes
| file:line | call | what it changes or corrects |
|---|---|---|
| `app/mod.rs:232` | `files.follow_current()` (`app/files_tree.rs:182`) | `followed`; opens folders and selects the open doc |
| `ui/mod.rs:79` | `app.drop_old_review()` (`agent/work/review.rs:109`) | drops the review of another file |
| `ui/mod.rs:82` | `app.cli.resize(h-1,w)` (`session/mod.rs:186`) | `size`/`sizes`, and resizes the PTY children (side effect) |
| `ui/chat.rs:19` | `cli.resize_pane` (`session/mod.rs:193`) | the PTY size of the terminal in the chat pane |
| `ui/mod.rs:84` | `rekey.follow(focus,mode)` (`app/rekey.rs:96`) | clears `button` |
| `ui/mod.rs:170` | `keep_focus_in(&panes)` (`app/input.rs:10`) | `focus` moves to `panes[0]` if the focused pane is hidden |
| `ui/read.rs:130` | `reader.fit(text,h)` (`app/reader.rs:243`) | clamps `row`/`col`, scroll follows (`follow`) |
| `ui/write.rs:28` | `reader.follow(vrow,h,total)` (`reader.rs:250`) | `scroll`, `cursor_y`, consumes `keep_y` |
| `ui/tree.rs:64` | `files.fit_tree(rows,h)` (`files_tree.rs:207`) | clamps tree `sel`/`scroll` |
| `ui/delta_pane.rs:47` | `work.fit_delta(max)` (`app/work.rs:72`) | clamps `delta_scroll` |
| `ui/chat.rs:66` | `threads.view_rows(..)` → `Freeze::view` (`app/frozen.rs:42`) | stores the frozen rows; *sets the transcript rows, blocks and steps* (`show_rows/blocks/steps`); may move the cursor (`to_end`, `to_last_text`, `unselect`) |
| `ui/thread.rs:271` | `threads.fit(total,h,on)` (`app/threads.rs:129`) | `total` and `scroll` (keeps the view on growth, follows the cursor) |
| `ui/float.rs:10-24` | `take_float` / `fl.swap(app)` ×2 / `pointer.set_aside` / `bring_back` / `fl.rect = r` / `set_float` | swaps mode, back, focus, draft, current, pinned and reader view (`app/float.rs:55`); *stores the float rect in state* |
| `ui/float.rs:14,17` | `fl.swap_rows(fr)` | swaps `write_rows` between the float and the frame |
| `ui/mod.rs:147,153-160` | `pointer.take_copy_request`, `pointer.copy`, `send_to_chat` | clipboard and chat text; the text comes from the *rendered buffer* (`sel.text(f.buffer_mut())`) or from the transcript rows |
| `app/find_list.rs:163-172` | `RefCell` meta cache | filled while the find list is built (`find_list.rs:74`); I did not confirm that a draw reaches it |

I/O during the draw:
- `structure_missing` calls `.exists()` (`app/info.rs:146`, from `status.rs:172`).
- `complete_folder` calls `read_dir` (`status.rs:217`).
- `delta_base` → `git_head` spawns `git show` on every delta draw (`agent/work/mod.rs:106`).
- `top_branch` → `git_branch` reads `.git/HEAD` (`docs/notes.rs:182`).

## 3. Frame (`src/ui/frame.rs:10-62`)
**What fills each field**
- `visible`, `pane_rects`: `mod.rs:169,179`. `float.rs:26` clears `pane_rects`.
- `regions`: Note at `read.rs:121` and `write.rs:10`, Delta at `delta_pane.rs:35`, Panel at `chat.rs:63` and `cli.rs:40,79`. Cleared at `mod.rs:86,91` and `float.rs:25`.
- `tree_rows`, `tree_fold`: `tree.rs:6-7,68,161`.
- `view_buttons`: `tree_strip.rs:41,72`.
- `session_buttons`: `chat.rs:244,259,286` and `layout.rs:167`.
- `play_buttons`: `thread.rs:290`.
- `bg_buttons`, `bg_toggle`: `background.rs:103-111`.
- `new_terminal_button`: `chat.rs:279`.
- `read_text`, `read_rows`: `read.rs:126-127`. `write_rows`: `write.rs:35`.
- `view_height`: `mod.rs:109`. `text_width`: `read.rs:119`, `write.rs:9`.
- `word_limit`, `word_count`, `over_limit`: `read.rs:123-125`, `write.rs:21-26`.
- `input_width`: `chat.rs:26`. `input_rect`, `doc_line`: `chat.rs:42`. `chip_rects`: `chat.rs:121`. `chip_view_rect`: `chip_view.rs:68`. `transcript_chips`: `chat.rs:71`.
- `sound_button`, `music_button`: `layout.rs:168-169`. `upgrade_button`: `layout.rs:131`. `spec_button`: `read.rs:194`.
- `find_regex`: `find.rs:26`, `tree.rs:135`.
- `music_answers`, `external_answers`: `overlays.rs:199,192`. `font_button`, `font_items`: `overlays.rs:39-59`.
- `overlay`: `mod.rs:114,127`, `float.rs:41`. `tip_buttons`: `tips.rs:23`.
- `key_targets`: `status.rs:48`, `overlays.rs:105`. `float_buttons`: `rekey.rs:99`.

**Stale values.** The new frame starts from `last` (`mod.rs:70`), so a field keeps its old value until a draw writes it:
- `visible` and `pane_rects` stay as they were in Find and Theme modes.
- `tree_rows` and `view_buttons` are cleared only when the tree draws.
- `read_*`, `write_rows`, `text_width` and `word_*` are never cleared.

The initial frame is `Frame::sized(20,70,DEFAULT_WORDS)` (`app/new.rs:31`).

**Who reads it in `src/app`**
- Mouse (`app/mouse.rs`): almost every button and rect accessor; `pane_rects` ×6 (`:209,265,273-275,282`); `regions` (`:6`); `read_text` (`:220`); `text_width` (`:244`).
- `terminal_mouse.rs:11` reads `regions`.
- Clicks that read answer rects: `rekey.rs:114,136`, `tips.rs:69`, `music.rs:54`, `undo.rs:77`, `fonts.rs:77`.
- Keys:
  - `view_height` for page size: `read.rs:18`, `modes.rs:17`, `write.rs:68`, `transcript_keys.rs:8`, `chat_keys.rs:30-31`.
  - `input_width`: `chat_keys.rs:90,115`. `visible` (tab): `input.rs:24-28`.
  - `read_text` (cursor moves): `read.rs:7,13,25,93`. `write_rows` and `text_width` (vertical move): `write_rows.rs:84-86`, `write.rs:67`.
  - Selection: `selection.rs:13-60` (`read_text`/`read_rows` ×10). Others: `say.rs:122`, `tasks.rs:13,20,33`, `cursor_map.rs:58,67`.
  - `word_*`/`over_limit` (split): `info.rs:70-83`.

## 4. Layout
- Pane set and widths: `ui/layout.rs:5` (`pane_width`), `:22` (`panes`), `:59` (`hide_to_fit`), applied in `mod.rs:167-179`.
- Text column: `layout.rs:89` (`column`), `code_pane.rs:7` (`code_column`).
- Other places that compute sizes:
  - Root rows `mod.rs:98`.
  - Theme split `mod.rs:117`.
  - Chat inner, input, picks and background heights `chat.rs:9-41`, `background.rs:16`.
  - Delta `delta_pane.rs:10-13`.
  - Tree `tree.rs:10,21`.
  - Find list/preview `find.rs:11-34`.
  - Float `float.rs:62`.
  - Help `mod.rs:127`.
  - Tips `tips.rs:9-17`.
  - Questions `overlays.rs:204`.
- Sizes computed in more than one place:
  - The note minimum of 50 columns: `layout.rs:15,52` and `mouse.rs:275`.
  - Pane width limits: clamp 20 in `mouse.rs:266,296`; default 40 in `mouse.rs:265`.
  - `app/find.rs:178` calls `ui::source_rows` with `column_width()` (the raw config width, not `column()`'s clamped width).
  - `app/cursor_map.rs:67` calls `ui::read_lines` again with `frame.text_width`.
  - `view_height` is the main-area height, not the height of each pane's body.
  - Terminal sizes are pushed from the draw (`mod.rs:82`, `chat.rs:19`).
  - The float rect is stored in `writer.float().rect` and read by the mouse (`mouse.rs:37,197`).
  - `Reader.cursor_y`/`keep_y` are layout output kept in state (`reader.rs:250-262`).
- State the layout reads:
  - Pane widths: `state.widths` (dragged), `state.wide()`, `state.tree`.
  - Which panes show: `threads.shown()`, `work.delta_open()`, `files.current()`, `threads.pinned()`, `mode`, `focus` (the focused pane stays in `hide_to_fit`).
  - Columns: `state.column`/`width_default`, `state.code_column`.
  - Overlays and views: `cli.view`, `cli.pane`, `hold`, `writer.float()`.
  - Chat pane: composer input lines and at/slash hits, background list, session names (`chat.rs:215`).
  - Terminal size: `f.area()`.

## 5. Mouse
- Path: `on_mouse` (`app/undo.rs:25`) → `mouse_in` (`mouse.rs:11`) → `commit_edits`.
- Gates inside `mouse_in`, in order:
  1. `hold`.
  2. Chip view (wheel only).
  3. Tips and key float (click only).
  4. `click_off_panel` (`:191`).
  5. Float rect filter.
  6. `mouse_to_program` (`terminal_mouse.rs:17`).
  7. `mouse_cli` (`:64`).
- Click (`mouse.rs:99`):
  - Checked in order: music question, external question, font list, `font_button`, `click_key` (`key_targets`), `focus_pane_at` (`pane_rects`).
  - Then the music, regex, sound, spec and upgrade buttons; `click_panel_button` (session, new terminal, bg, play); `chip_rects`; `transcript_chips`; `doc_line`; `click_tree` (view_buttons, tree_fold, tree_rows).
  - Finally `region_at` (`frame.regions`) → `Selection::start` → `click_task`, `click_rows` (`transcript_mouse.rs:8`) or `place_reader` (`frame.read_text`).
  - Every target is a frame rect; none is recalculated. Exception: the transcript row under the pointer comes from `threads.view_start`, computed from `threads.scroll` (`threads.rs:166`).
- Drag:
  - Pane edge: `start_drag` (`mouse.rs:281`, over `pane_rects` windows) → `drag_to` (`:291`) writes `state.widths`; Up → `let_go` + `state.save`. The edge highlight reads `pointer.grabbed()` (`ui/mod.rs:189`).
  - Selection: `drag_selection` (`:83`) → `pointer.drag` + `drag_rows` (`transcript_mouse.rs:15`). Release: `end_selection` (`:90`), then the next draw copies (`ui/mod.rs:143`), then `take_pointer` (`tui:43`) sends it to the clipboard or chat.
- Wheel: `wheel` (`mouse.rs:226`) picks the target with `tree_rows`, then `region_at`. Over a terminal program it goes to the program as mouse bytes or as arrow keys (`terminal_mouse.rs:39-48`).
- Edge scroll: `edge_drag` (`transcript_mouse.rs:25`, from `pointer.at` and `sel.rect`), driven by the 100 ms pulse (`tui:117`) → `edge_scroll` → `transcript.move_rows`.
- Hover: none. `Moved` only skips `input_now` (`mouse.rs:20`).

## 6. Keys
- `src/keys`:
  - `Pane` enum (13 panes, `keys/mod.rs:30`). `ACTIONS`: 213 `(pane, group, name, help)` entries (`keys/actions.rs:12`).
  - `Keymap { by_key: (Pane,Key)→&str, keys: (Pane,&str)→Vec<Key>, legacy }` (`mod.rs:152`).
  - Three layers in `Keymap::new` (`mod.rs:163`): the default TOML (`resources/keymap-{linux,mac}.toml`, `mod.rs:117-128`), the user's keymap file (`setup/config/mod.rs:128-135`, path at `:121`), and `[keys.<pane>]` in the config.
  - Lookups: `action`, `local`, `first`, `key`, `hint`, `keys_of`.
  - `legacy.rs` handles ctrl-shift without the kitty protocol (`legacy` is set at `main.rs:265`). `free.rs` has the clash and suggestion rules.
- Path: `on_key` (`undo.rs:12`) → `background_quit_key` → `key_in` (`input.rs:80`):
  1. `key_comes`.
  2. `key_to_view` (`input.rs:51`). Its order: music question, tips, key float, external question, chip view, float, global new_note/music/find, Find mode passes on, hold, `cli.view`, pane terminal.
  3. Help closes on any key.
  4. `help` key, worktree confirm, file prompt.
  5. Find or Theme mode keys.
  6. At-picker, slash menu, tree filter.
  7. Then `key_pane()` (`input.rs:216`) picks the pane; `date_key` and `selection_key` run first.
  8. `keys.local(pane)`, else `global_key` (`input.rs:173`).
  9. `key_panel`, `key_transcript`, `key_delta`, `key_tree`, `key_write` or `key_read`.
- Actions are `&'static str` names, matched as string literals: 65 `Some("…")` matches in `src/app` (most in `modes.rs` 17, `chat_keys.rs` 11).
- `KeyCode::` literals in `src/app`: 62 in total.
  - Per file: chat_keys 8, write 7, chip_view 7, slash 5, date_keys 5, chips 4, at 4, tree_keys 3, questions 3, undo/tips/terminal_mouse/music/background 2 each, rekey/modes/input/fonts/find/files_ops 1 each.
  - Examples: `date_keys.rs:20-23` (`Up | Char('k')`), `undo.rs:68` (`Char('y'|'Y')`), `music.rs:46-47`, `tips.rs:61-62`, `at.rs:128-131`, `slash.rs:71-75`, `chip_view.rs:160-166`, Esc at `find.rs:125`, `modes.rs:65`, `tree_keys.rs:104`.
  - Outside `src/app`: `text/field.rs` 7, `session/keys.rs` 20.
- Status-bar hints: `status_keys` (`ui/status.rs:73`) picks the badge and action list from focus, mode and state. Labels come from `app.keys.first` (`:138`); the help key goes first (`:11`); hints that do not fit are cut (`:37-55`); each hint key also becomes a `key_targets` entry (`ui/rekey.rs:20`).
- Keys written as literal text in the UI: `status.rs:126` ("esc"), `:162` (mouse-selection keys), `:214` ("/ n"), `:222` ("esc cancel"), `delta_pane.rs:40` ("b compares…"), `overlays.rs:192,197` ("y", "n", "alt-m"), `find.rs:19-20`.

## 7. Cursor, caret, bell
- Text cursor: `f.set_cursor_position` is called during the draw at `chat.rs:100,125`, `read.rs:163`, `write.rs:72`, `thread.rs:293`, `field.rs:27`, `tree.rs:139`, `status.rs:223`, `cli.rs:43,77`.
- After the draw (`tui:73-81`):
  - `drawn_at(now)` (`app/count.rs:23`) records responsiveness and telemetry.
  - `cursor_shape` (`tui:167`) reads `key_pane()`, `mode` and `writer.float()`, calls `caret::look` (`caret.rs:14`), and writes DECSCUSR/OSC 12 only when the shape changed (static `SHAPE`).
  - `mem::take(attention.bells)` → `sound::ring` (`tui/sound.rs`).
  - `take_pointer` moves text to the clipboard or chat and flashes; if it did, the loop draws again.

## 8. Tests
**Helpers in `tests/common/mod.rs`**
- `repo` uses no App.
- `app` → `App::new(Config{..})`.
- `draw` → `TestBackend` + `app.draw` → rows as strings.
- `status_bar` works on the rows only.
- `key`, `ctrl`, `typ` → `app.on_key`.
- `until` (async) → `app.tick`, `app.link.events_mut`, `app.on_agent`.

**Helpers in `tests/common/rekey.rs`**
- `app_with` sets `a.rekey.config` and `a.music.asked`.
- `frame` → `a.draw`.
- `click` → `a.on_mouse` (Down and Up).
- `press` → `a.on_key`.
- `open_float` → `frame` + `click`.
- `tick_until` → `a.tick`.
- `find`, `screen`, `status_row`, `mods` work on buffers and keys only.

**Usage across `tests/*.rs`** (68 files, 54 use `mod common`):
- Helper calls, by number of files: `repo` 54, `app()` 49, `key()` 43, `draw()` 38, `typ` 29, `ctrl` 16, `until` 16, `click` 13.
- 46 files draw, 51 send keys, 21 send mouse events, 19 read `a.frame.*` (`read_text` 28 uses, `pane_rects` 9).
- App members touched directly, by files (approximate: a regex over `a.`/`app.`/`b.`, false positives like `a.md` removed):
  - 20 or more: focus 41, on_key 34, threads 30, open_panel 27, files 24, mode 21, tick 20, on_mouse 20, cli 20.
  - 10–19: frame 19, composer 17, open_file 16, switch_session 14, state 14, writer 13, thread 13, flash 13, reader 12, toggle_tree 11, theme 11, draw 11.
  - 5–9: on_agent 9, keys 9, pointer 8, on_paste 8, link 7, composer_mut 7, key 6, work 5, settle_quit 5, settle_find 5, cfg 5.
  - 3–4: save, quit, column_width, attention 4 each; telemetry, responsiveness, rekey, open_find, on_focus, music 3 each.
  - About 50 others are used in 1–2 files (e.g. drawn_at, input_at, key_pane, edge_scroll, mouse_to_chat, hold, bg, board, update, tab_run, opener).

**Unit tests**
- 26 `*_tests.rs` files under `src/app`, 3 under `src/ui` (`frame`, `mod`, `theme`).
- Almost all build a sub-state alone (`Reader::default()`, `Threads::default()`, `Pointer`, and so on; ADR 0008, "without an app").
- Only `chat_pane_tests.rs:48` uses `App::default()`; `files_state_tests.rs` may too (one match for an App constructor, not checked).
- `ui/mod_tests.rs` tests `hide_to_fit` on its own. No unit test calls `draw`.

## 9. Time during the draw
- Spinners (`SPIN`, `ui/mod.rs:65`):
  - `chat.rs:61` uses `writer.idle()`, i.e. the time since the last edit (`writer.rs:152`).
  - `steps.rs:17,20` uses `start.elapsed()`.
  - `thread.rs:113` uses `cli.since()` (`session/mod.rs:114`).
  - `thread.rs:51` uses `started.elapsed()` for tool durations.
- Other time reads:
  - Background times: `background.rs:59,85` (`started.elapsed()`).
  - Blink pulse: `pulse_bg` → `App::blink` (`attention.rs:85`) reads `attention.clock` or `Instant::now`, used at `cli.rs:173`, `chat.rs:233,283` and `layout.rs:156`.
  - Key float "no key" message: `ui/rekey.rs:83` (`kf.opened.elapsed() > 5s`).
  - Find dates: `find.rs:118` (`Local::now()`).
  - The status bar shows the flash (`status.rs:34`). The flash expires in `tick` after 4 s (`app/files.rs:123`), not in the draw.
- Redraw triggers (`tui:62-117`): after every input event, agent event, PTY print and find result; on the 250 ms tick; on the 100 ms pulse, only while something blinks or an edge drag is on.

Not determined: whether the `RefCell` find cache fills during a draw; whether `files_state_tests.rs` builds a whole `App`.