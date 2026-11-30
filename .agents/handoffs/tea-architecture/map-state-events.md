# Map of the current TUI: state and event flow

Working note of the move to the core and the runtime (ADR 0028). Read on 2026-11-29, commit
50457bd. Paths are relative to `src/`. `tea_demo` is left out. Not documentation.

## 1. `App` (`app/mod.rs:154-225`, derives `SmartDefault`)

| field | type | holds | sub-fields (file) |
|---|---|---|---|
| cfg | `Config` (mod.rs:139) | start config | root, notes_dir, agent, agent_env, offline, notes_repo, user_config |
| files | `Files` (app/files_state.rs:14) | documents, open doc, tree, find, file prompts | store `Store`, notes `Vec<Note>`, current, extra, tree `docs::tree::Tree`, find `Find`, prompt `Option<FilePrompt>`, worktree `WorktreeUi`{confirm, recap_check}, structure_error/seen, disk fingerprint, disk_checked, peek `Peek`{on, last, repeated, note}, branch, syncer `Option<Syncer>`, followed, as_is |
| files.find | `Find` (app/find.rs:26) | find panel | query Field, items, sel, preview, seen, back `(Mode,Focus,Option<usize>)`, mode FindMode, regex, bad_regex, running, counts, mark, files, hits, seq, worker, wake `Arc<Notify>`, id_patterns, meta `RefCell<HashMap>` |
| mode / back | `Mode` | current screen mode; mode to return to after Help | |
| theme / theme_before | usize | theme index; index restored on cancel | |
| state | `setup::state::State` (setup/state.rs:12) | persisted `.zendo` state | theme, threads (session ids), focus_dim, show_recap, layout, widths, tree, tree_all, tree_view, session (active agent session 0..4), column, code_column, files (per-file recap/seen), recent, session_docs, names, history, drafts |
| update | `Update` (app/update.rs:6) | version check, not a TEA update | latest, rx `oneshot::Receiver`, now (upgrade on quit) |
| key_help | `KeyHelp` (app/key_help.rs:6) | help pane | pane, problems, file |
| reader | `Reader` (app/reader.rs:11) | read cursor/scroll | scroll, row, col, want, anchor, stop, cursor_y, keep_y |
| writer | `Writer` (app/writer.rs:54) | write mode | draft `Draft`{editor, path, last_edit, saved_at, asks_external}, float `Option<Float>`, say `Option<Say>`, meta_queue, titles, closed |
| writer.float | `Float` (app/float.rs:8) | new-note float | opened, rect, title, behind `Behind`{draft, mode, back, focus, current, as_is, pinned, view Reader, write_rows} |
| logs | `setup::logs::Logs` | undo loglets (`db.log.json`) | docs map |
| focus | `Focus` (mod.rs:121) | active panel: Tree/Note/Delta/Claude | |
| chat | `ChatPane` (app/chat_pane.rs:18) | one chat input per agent session | sessions `Vec<AgentSession{composer}>`, commands, saved, seen, changed |
| Composer | app/composer.rs:12 | chat input | input Editor, chips, attach, slash `Slash`, at `Option<AtPick>`, at_files, at_templates, context, default, about, pick, recall, view `Option<ChipView>`, last_click, doc_skip |
| opener | `fn(&Path)->io::Result<()>` | opens a file outside zendo | |
| threads | `Threads` (app/threads.rs:8) | chat threads | map `HashMap<String,Thread>`, transcript `Transcript`, pinned, scroll, total, freeze, details, shown, asked |
| Thread | app/thread.rs:47 | one thread | items `Vec<Item>`, busy, news, session, thinking, primed, files, opened, queue `Vec<Outgoing>`, turn, sent_to_cli, name_from, dropped |
| Transcript | app/transcript.rs:11 | transcript cursor | on, rows, row, col, want, anchor, press, free, stop, blocks, steps |
| keys | `keys::Keymap` (keys/mod.rs:152) | keymap | by_key, keys, legacy |
| link | `AgentLink` (app/link.rs:14) | agent connection | handle `Option<AgentHandle>`, events `Option<UnboundedReceiver<Event>>`, name, down, images, name_model, asked, image_names, api `ApiState`{Ready/Pending(rx)}, asker, api_failed |
| work | `Work` (app/work.rs:10) | delta, visit, recaps | delta_open, delta_base, delta_scroll, visit `Option<Visit>`, job `Option<RecapJob>`, queue, reviews `Reviews`{queue, armed, shown}, auto, last_input |
| tab_run | `TabRun` (app/tab.rs:12) | runs of `tab` | at, last, from_transcript |
| width_default | u16 | text column width | |
| flash | `Option<(String, Instant)>` | status message | |
| telemetry | `telemetry::Telemetry` (telemetry/mod.rs:71) | usage log | dir, pid, waiting, sent, writer (thread) |
| responsiveness | `Responsiveness` (responsiveness/mod.rs:55) | action timings | on, input, waiting, held, seen, ready |
| quit | bool | quit requested | |
| cli | `session::Sessions` (session/mod.rs:68) | Claude Code / shell PTYs | command, view (full-screen session), pane (terminal in chat pane), pressed, quit_asked, notify `Arc<Notify>`, shell, home, viewed, slots `Vec<Option<Cli>>`, pending, size, pane_size, sizes, born |
| hold | `Option<Hold>` (app/hold.rs:16) | `ctrl-o` waiting for end of turn | n, pressed, stopped |
| attention | `Attention` (app/attention.rs:9) | bell/blink | sound, config, focused, bells, blink, clock |
| bg | `Background` (app/background.rs:23) | background processes | list `Vec<Bg>`, scans `Option<Receiver>`, wanted `Arc<AtomicBool>`, quit_asked, quit_open, open |
| board | `BoardLink` (app/board.rs:12) | message board | journal, repo, offset, file, state `board::State`, polled, beat, turns, held_shown, choices, asked, shown, threads, seen |
| music | `music::Music` (music/mod.rs:99) | lofi | on, asked, ask_pending, asking, focused, config, control `Arc<Control>` |
| font_tip | `FontTip` (app/fonts.rs:7) | font list in theme picker | dirs, recipes, terminal, installed, missing, works, current, list |
| rekey | `rekey::Rekey` (app/rekey.rs:66) | key change in place | button, float `Option<KeyFloat>`, generation, config, api, asker, keymap_text |
| tips | `tips::Tips` (app/tips.rs:12) | tip menu | pending, open, off, tip, config |
| pointer | `Pointer` (app/pointer.rs:12) | mouse | sel, rows, at, grab, copy_pending, clip, to_chat, last_copy, last_scroll |
| frame | `ui::frame::Frame` (ui/frame.rs:10) | hit-test cache written by `ui::draw` | ~40 rect lists/options (pane_rects, regions, tree_rows, buttons, read_text, write_rows, view_height, overlay, key_targets…) |

## 2. Mode, focus, overlays

- `Mode` (app/modes.rs:6): Read (default), Write, Find, Theme, Help.
- `Focus` (mod.rs:121): Tree, Note, Delta, Claude. The panels are flags, not modes: `state.tree`,
  `threads.shown`, `work.delta_open`.
- `key_pane()` (app/input.rs:216) picks the pane that gets the keys. Order: Transcript, Chat,
  Delta, Tree, Write, Read.
- `ui` calls `keep_focus_in` (input.rs:10; ui/mod.rs:170) during the draw.
- Help: `open_help` (input.rs:209) sets `back = mode`; any key (input.rs:85) or a click off it
  (mouse.rs:194) restores `back`.
- Theme: `"theme"` in `read_action` (read.rs:39); `keep` or `cancel` in `key_theme` (modes.rs:51).
- Find: `open_find` (find.rs:77) saves `(mode, focus, cli.view)` in `find.back`; `close_find`
  (find.rs:110) restores them.
- Write: `start_write` (files.rs:9) and `finish_write` (files.rs:65).
- Overlays are flags. `key_to_view` (input.rs:51) checks them in this order: `music.asking`,
  `tips.open`, `rekey.float`, `writer.asks_external`, `composer.view` (chip window),
  `writer.float`, the globals new_note/music/find, `hold`, `cli.view` (full-screen session),
  `cli.pane` (terminal in the chat pane).
- After those, `key_in` checks `files.worktree.confirm`, `files.prompt`, `composer.at`,
  `composer.slash.open`, and the tree filter.
- The float swaps a whole `Behind` (draft, mode, focus, reader, …) with App: `open_float` /
  `close_float` (float.rs:73/88).
- `mouse_in` (mouse.rs:11) has its own precedence: hold, chip view, tips/rekey float,
  `click_off_panel` (mouse.rs:191), float rect, program mouse, cli view.

## 3. `Effect` and `Update`

- `Effect` (app/effect.rs:6): `Flash(String)`, `Deleted(String)`, `Moved{old,target,done}`,
  `MadeFile(PathBuf)`, `MadeFolder(PathBuf)`. Only `Files` methods return it (files_ops.rs,
  files_new.rs, files_disk.rs:24, tree_keys.rs). `App::apply` (files_apply.rs:7) applies it.
- `Update` (app/update.rs) only carries the GitHub version check.
- Outside `Files` there is no message type between sub-states: methods on `App` (about 60 files
  in `app/` and 7 in `agent/work/`) mutate any field directly; sub-states return plain values.
- Side effects run inline in handlers: 33 files in `app/` and `agent/work/` have 84 sites with
  `std::fs::`, `state.save`, `Command::new`, `link.send` or `cli.write`.

## 4. Entry points

- Key: `on_key` (app/undo.rs:12) → `background_quit_key` → `key_in` (input.rs:80) →
  `commit_edits`. In `key_in`: `key_comes`; `key_to_view` (overlays); Help close, `f1`, confirm,
  file prompt; `key_find` / `key_theme`; at / slash / tree filter, `date_key`, `selection_key`;
  `global_key`/`run_global` (input.rs:169); per pane `key_panel`, `key_transcript`, `key_delta`
  (modes.rs:16), `key_tree`, `key_write`, `key_read`.
- Paste: `on_paste` (undo.rs:20) → `paste_in` (chat.rs:241).
- Mouse: `on_mouse` (undo.rs:25) → `mouse_in` (mouse.rs:11) → `click`, `start_drag`/`drag_to`,
  `drag_selection`, `end_selection`, `wheel`.
- Focus: `on_focus` (app/attention.rs:125).
- Agent: `on_agent` (app/events.rs:5).
- Tick: `tick` (app/files.rs:87), 250 ms.
- Find worker: `poll_find` (find.rs:228) on `find.wake` and on each tick.
- Pulse: `edge_scroll` / `edge_drag` (transcript_mouse.rs:36/25), 100 ms while blinking or an
  edge drag.
- Timing: `input_at` (count.rs:17), `drawn_at` (count.rs:23).
- Quit: `settle_quit` (cli.rs:181) → `settle_background_quit` → prompt or `stop_all` → `quit_now`.
- Draw: `draw` (mod.rs:229): `files.follow_current`, then `ui::draw(f, &mut App, last Frame)`.
  The draw mutates App: `cli.resize`, `reader.fit`/`follow`, `pointer.copy`/`send_to_chat`,
  `keep_focus_in`.
- Also from `tui`: `pointer.take_to_chat`/`take_clip`/`copied`, `mouse_to_chat`, `flash`,
  `attention.bells` then `sound::ring`, `start_music`, `start_tips`, `link.events_mut`,
  `cli.notify`, `files.find().wake`.
- From `main.rs`: `App::new`, `files.set_syncer`, telemetry/responsiveness, `keys.legacy`,
  `key_help.problems`, `flash`, `update.watch`, `link.connect`/`set_name`, `BoardLink::open`;
  after the loop `save`, `end_visit`, `board_quit`, `end_telemetry`, `files.take_syncer`,
  `update.upgrade_now`.

## 5. `App::tick` (app/files.rs:87-126), in order

1. `poll_find`. 2. `music_tick` (music.rs:17). 3. `tips_tick` (tips.rs:49). 4. `hints_tick`
(key_hints.rs:26). 5. `peek_tick` (version.rs:187). 6. `update.poll()`. 7. `telemetry.tick(now)`
(flush every 15 s). 8. `background_tick` (background.rs:106): scanner thread, proc lists.
9. `check_disk` (files.rs:75): 1 s throttle, mtime of `project-structure.toml`, notes dir
fingerprint and open file mtime → `load_structure`, `scan_again`, `reload_after_agent`,
`mark_tree`. 10. `scan_tree` + `mark_tree` when the tree is stale (5 s). 11. `files.poll_tree()`
(tree threads) → `mark_tree` (reads and hashes every seen file). 12. `sync_visit`
(agent/work/mod.rs:52). 13. `track_recent` (find.rs:262). 14. `worktree_recap_tick`
(worktree.rs:69): worktree diff, `Cmd::Prompt`. 15. `api_tick` (agent/work/names.rs:105).
16. `recap_tick` (agent/work/recap.rs:89): reads the file, `Cmd::Prompt`. 17. `cli_tick`
(cli.rs:83): Claude Code messages into threads, ended slots. 18. `board_tick` (board.rs:72):
journal poll every 250 ms; beat, threads, leases every 1 s. 19. `hold_tick` (hold.rs:77).
20. `attention_tick` (attention.rs:114). 21. `doc_tick` (chip_view.rs:203). 22. `chat.due(now)`
(2 s pause) → `save_drafts`. 23. Write mode, dirty, idle over 1.5 s → `save()`. 24. Clears
`flash` after 4 s.

## 6. `on_agent` (app/events.rs:5)

`agent::Event` (agent/mod.rs:166): Ready, Session, UserText, Replay, Text, Thought, Tool,
Permission, Question, Blocked, TurnEnd, Error, Exited, Commands. Before the match: `thread.news`;
keys with `RECAP_PREFIX` → `on_recap_event` (events.rs:71); dropped threads → `on_dropped`; keys
with `IMAGE_PREFIX` → `on_image_event` (agent/work/image_names.rs:33). Tool Done and TurnEnd call
`reload_after_agent` (file reads). Permission auto-answers through `link.send(Cmd::Answer)`.
TurnEnd dispatches the next queued `Outgoing`. Exited resets every thread and disconnects.

## 7. Start sequence

1. `main` (main.rs:174): subcommands; `parse()` (repo root, old folders, args, `UserConfig`).
2. `open_app` (main.rs:228): `tokio::spawn(update_available)`; unless offline `doctor::preflight`
   (spawns the agent, waits for `Ready` up to 60/180 s, exits on failure); notes repo `prepare`
   and `Syncer` thread.
3. `App::new` (app/new.rs:5): `Store::new`; `Files::start` loads every note; `git_branch`;
   `State::load`; `UserConfig::load_from`, keymap; `Api::find` ×2; `highlight::init` (global);
   `Logs::load`; `link.start_api` (thread); `chat.load(drafts)`; `open_session_doc`;
   `load_structure`; `scan_tree` (threads) when the tree shows.
4. Back in `open_app`: `set_syncer`; telemetry (writer thread); `keys.legacy = !kitty()` (still
   false here: `terminal_on` has not run); `update.watch`; `link.connect`.
5. `main`: `BoardLink::open` (`git`); `ratatui::init`; `terminal_on`; `spawn_input` (thread).
6. `tui::run`: intervals 250 ms and 100 ms; `start_music` (thread and audio child process);
   `start_tips`; first draw.
7. Later: background scanner thread on the first tick; find worker on `open_find`; PTYs on
   `ctrl-o` and terminals; API asker threads.

## 8. Global state

- `tui/mod.rs:162` `static KITTY: AtomicBool`; `tui/mod.rs:163` `static SHAPE: Mutex<Option<Caret>>`.
- `app/` and `ui/` have no statics.
- `Arc` inside App: `bg.wanted`, `find.wake`, `cli.notify`, `music.control`.
- Reached from app and ui: `text/highlight.rs:37,39` `ENGINE`, `CACHE` (`OnceLock`);
  `text/markdown/mod.rs:68` `thread_local CACHE` (render cache in the draw); `keys/mod.rs:126,217`
  `KEYS`, `DEFAULTS`; `board/mod.rs:42`, `atomic.rs:47` counters.
