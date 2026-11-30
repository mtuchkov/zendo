# Map of the current TUI: the inventory of IO, the services, the clocks

Working note of the move to the core and the runtime (ADR 0028). Read on 2026-11-29, commit
50457bd. Not documentation.

IO inventory of the zendo TUI. Read-only exploration, nothing edited, `src/tea_demo` ignored. All paths below are relative to `the root of the repository/src`.

**Legend.** Thread: **UI** = synchronous on the UI thread (this is the `main` task: `#[tokio::main]` → `tui::run`); **BG** = a `std::thread`; **TK** = a tokio task. Return path: **R** = return value; **CH** = a channel that the UI polls; **N** = a `tokio::sync::Notify`; **AM** = shared `Arc<Mutex>` or atomics; **—** = fire and forget.

Sub-states already return `Effect` (`app/effect.rs`), but `Files` does its own fs IO before it returns the `Effect`.

## Part A. IO in `app`, `ui`, `tui` (plus `agent/work`, which is `impl App`)

**tui/mod.rs**
| line | IO | thread | back |
|---|---|---|---|
| 22-38 | `event::poll`/`read` of crossterm, stamped with `Instant::now` | BG | tokio unbounded mpsc → `select!` |
| 49 | `select::copy`: OSC 52 to stdout, plus a thread that runs pbcopy/wl-copy/xclip/xsel | UI + BG | — |
| 62-65 | tokio `interval` 250 ms → `tick`; `pulse` 100 ms → `edge_scroll` | TK timer | `select!` |
| 74, 89-90 | `Instant::now` (`drawn_at`; a 12 ms burst window) | UI | — |
| 76-77 | `sound::ring` | UI | — |
| 85-115 | `select!` over: keys; `link.events_mut().recv()` (agent); `cli.notify` (PTY output, redraw only); `find.wake` → `poll_find` | UI | CH / N |
| 137-163, 167-176 | escape codes to stdout; `static KITTY: AtomicBool`; `static SHAPE: Mutex` | UI | AM |

**tui/sound.rs:19-27**: reads env `SSH_*`, spawns `afplay`, and a BG thread waits for it; otherwise it writes the bell `\x07` to stdout. UI, —.

**app/new.rs (App::new)**: `Store::load_all` (7); `git_branch` (8); `State::load` (9); `UserConfig::load_from` (14); `Api::find` reads `PATH` (18-19); `highlight::init` reads the plugin dir (20); `Logs::load` (21); `start_api` starts a BG thread (43); `open_session_doc` (`exists`, 49); `load_structure` (51); `scan_tree` (54). All UI and R, except 43.

**app/files.rs**: 31 `read_to_string` of the open file before a save; 50 `notes::save` (atomic), then `keep_log` → `Logs::save`, then `reload` (reads the whole notes dir); 78-86 `check_disk`; 97 `telemetry.tick` (CH to the writer thread); 99-105 `scan_tree` when stale, `poll_tree` (CH); 117 `save_drafts` → `state.save`; 120 autosave → `save()`. All UI.

**app/files_state.rs**: 51 `load_all`; 158-168 `reload`: `load_all`, `exists`, `notes::load`. UI, R.

**app/files_disk.rs**: 26 `Structure::load` (reads the toml); 30 `doctor::structure_problem` (reads, `exists`); 43, 59 `metadata` mtime; 67 `exists`; 70-72 `read_dir` + `metadata` of the notes dir and the open doc. UI, R.

**app/files_tree.rs**:
- 26 `tree.scan`. Docs/Structure views: a sync `ignore` walk plus a `scan_notes` walk, on UI. Text/Worktree views: a BG walk, CH. WorktreeChanged: git on BG, CH.
- 68 `scan_in`: sync walk, UI.
- 80 `tree.poll`: CH `try_recv`.
- 39: sleep loop in `scan_wait`, tests only.

**app/files_new.rs**: 34 `exists`; 38 `create_dir_all` + `crate::atomic::write`; 51 `create_dir_all`; 69 reads the template. UI, R/`Effect`.

**app/files_ops.rs**: 64 `remove_file`; 91 `create_dir_all`; 103 `exists`; 114 `fs::rename`; 133 `read_dir` (`complete_folder`). UI, R.

**app/files_apply.rs** 42, 75 · **tree.rs** 7, 41, 59 · **input.rs** 18 · **mouse.rs** 51, 268 · **modes.rs** 62 · **read.rs** 54 · **fresh.rs** 20 · **info.rs** 160 · **find.rs** 278, 286 · **version.rs** 125: `state.save` writes `.zendo/db.json` and `.gitignore`, tmp+rename, not `atomic`. UI.

**app/tree.rs:49-52**: `settle_tree` sleep loop, tests only.

**app/info.rs**: 7, 146 `.git`/structure `exists`; 11 `worktree::of` (`exists`); 16 `scan_in`. UI.

**app/branch.rs:22-63**: `git_branch` walks the ancestors with `exists` and reads `.git` and `HEAD`. Runs on every frame via `ui/layout.rs:116` and `ui/float.rs:77`. UI.

**app/version.rs**: 59 `worktree::of` in `session_path`; 68 `Local::now` + `path_for` (an `exists` loop); 73, 104, 111 `exists`; 159 `notes::load`; 161 `git show main:<doc>` subprocess while `m` is held, sync; 164 `Local::now`. UI.

**app/chip_view.rs**: 34 `File::open`, read up to `MOST`; 40 `metadata`; 130 `exists`; 145 `(self.opener)` = `clipboard::open_outside` (spawns `open`/`xdg-open`, a BG thread waits); 185 `exists` + `stamp_of`, called each tick (`doc_tick`) and each draw (`ui/chat.rs:42`). UI.

**app/chat.rs**:
- 10 `create_dir_all`.
- 11 `agent::spawn`: TK plus the agent child process, then `link.connect`.
- 61, 132 `Cmd` sends.
- 142 `state::prompt` reads `.zendo/prompt.md`.
- 152 `exists`; 201 `read_to_string`.
- 230 `dropped_files`: env `HOME`, `is_file`.
- 286 `state.save`.

**app/chat_keys.rs**: 97 `paste_image`: osascript / wl-paste / xclip, sync, and writes a PNG to `data_dir/pastes`; 99 `paste()`: sync pbpaste etc.; 83, 146-150 `Local::now`; 152 `state.save`; 68 `Cmd::Cancel`. UI.

**app/write.rs:43**, **app/field_keys.rs:40**: `paste()` as a sync subprocess. UI.

**app/link.rs**: 65-68 `AgentHandle::send` (tokio unbounded); 134-135 BG `Api::usable` (`claude auth status`) → std mpsc, `poll_api`; 171-180 `Asker` (a BG thread per question, `claude -p`) → mpsc `try_iter`.

**app/update.rs:21-33**: tokio oneshot `try_recv` in `tick`. The sender is `tokio::spawn` at `main.rs:231` (`update_available`, network + cache file).

**app/background.rs**:
- 55-66 scanner: BG `procs::list()` every 1 s while `AtomicBool wanted` is set → mpsc.
- 106-114 `try_iter` in `tick`.
- 79 appends to `.zendo/agent.log`.
- 134 `procs::group_exists` (syscall or `/proc`).
- 147 `procs::stop` (`kill` of the group).
- 118 `scan_background_now`: sync.

**app/board.rs**:
- 43-54 `poll`: `metadata` stamp + `read_from` of the journal.
- 56-60 `append`: file lock + append.
- 93-95 `beat`: atomic write of the beat file; 117 `unbeat` removes it.
- 146 `proc_alive`: `kill(0)` + `/proc/<pid>/stat`.
- 163 `land`; 179 `last_beat` reads the beats dir.
- All UI, gated to 250 ms / 1 s.

**app/board_deliver.rs**: 27 `claim` → `transact` (lock, read the whole journal, append); 64 `state::prompt`; 80-81 PTY write. UI.

**app/cli.rs**:
- 40 `cli.open` → `Cli::spawn`: writes `hooks.json`/`mcp.json`, removes the state files, `openpty`, spawns the process, starts a BG reader. UI.
- 72, 78 PTY writes.
- 85 `cli.tick`: `try_wait`, reads `N.state`, writes pending input.
- 100 `cli.messages()`: incremental read of `.messages` and the transcript jsonl.
- 136 `exists`; 189 `stop_all` (`kill`+`wait`).

**app/terminal.rs**: 50 `open_shell` (env `SHELL`, PTY spawn); 43, 105 PTY writes. **app/terminal_mouse.rs** 36, 48 writes; 69 scroll (AM screen).

**app/attention.rs**: 129 `reload_after_agent` on focus; 139 `UserConfig::update` (atomic write). **app/music.rs**: 11 `music.start` (BG output thread, atomics); 64 `UserConfig::update`. **app/tips.rs**: 29 `SystemTime::now`; 43 `load_from`; 84 `update`.

**app/fonts.rs**: 28 env `HOME` and terminal vars; 44 `fonts::missing` (recursive `read_dir`); 47 reads the recipes; 49 `on_path` (env `PATH`); 197-203 the recipe runs commands (sync `Command`), writes an escape to stdout, `remember` (atomic write). UI.

**app/rekey.rs**: 202 `write_keys` (atomic write); 214 `load_from`. **app/key_hints.rs**: 21 `asker.ask` (BG); 28 answers `try_iter`.

**app/undo.rs:110** `logs.save` · **app/tasks.rs:23** `notes::save` · **app/steps.rs:47** `is_file` · **app/draft.rs:31** and **app/composer.rs:220** `exists` (`gone()` is called on each draw, `ui/chat.rs:109`).

**app/find.rs**: 95 `Worker::start` (BG) + `walk`; 104 `Structure::load`; 116, 199-200 `stop`/`search` (mpsc + `AtomicU64` seq); 230 `poll` `try_iter`; 257 `notes::load` (preview); 248-253 `settle_find`, tests only.

**app/find_list.rs**: 78 `notes::load` (preview, on each list build); 103 `exists`; 163-172 `find_meta`: `notes::load` or `is_text` (opens the file), cached in a `RefCell`. UI.

**app/at.rs:74-81**: `repo_files`, a sync walk of the repo at the first `@`; cached. UI.

**app/worktree.rs:76**: `worktree::diff`: sync `git diff` + reads the untracked files, in `tick`, at most every 10 min; 82 `Cmd::Prompt`. UI.

**app/events.rs**: 110 `state.save`; 162, 183, 193 `reload_after_agent`; 51, 79, 204 `Cmd::Answer`. **questions.rs** 90, 101 `Reply` · **hold.rs** 60 `Cancel` · **fresh.rs** 16 `Forget`. **date_keys.rs:36**: `Local::now` + env `LC_*`. **count.rs:38-41**: `telemetry.finish` blocks up to 1 s.

**agent/work (`impl App`)**:
- mod.rs: 71 read; 80 `state.save`; 92 `mark_tree` reads and hashes every tracked file; 106 `git show HEAD:rel` sync. The delta pane calls it on each draw (`ui/delta_pane.rs:22` → `delta_base`) when the base is git HEAD.
- recap.rs: 22 `git log -1 -p` sync; 77, 121 read; 168 save.
- review.rs: 82 read.
- meta.rs: 12, 40, 63 read; 71 atomic write; 74 `reload`.
- title.rs: 100, 204 read; 208 atomic write; 231 `exists`; 232 `fs::rename`.
- names.rs: 72 `ask_api`; 99, 140 save.
- image_names.rs: 21 `ask_api` (the image is read on BG).

**ui** (`draw` takes `&mut App`):
- mod.rs: 79 `drop_old_review` mutates the app; 82 `cli.resize` (PTY resize, on each frame).
- chat.rs: 19 `resize_pane`; 42 `doc_line` (`exists` + `metadata`); 109 `gone()`.
- cli.rs: 42, 75 `with_screen` locks the `Arc<Mutex<vt100::Parser>>` that the reader thread fills; `state()` reads `Arc<Mutex<Instant>>`.
- layout.rs:116, float.rs:77: git branch file reads.
- status.rs: 169 `sync_label` (AM of the Syncer); 172 `structure_missing` (`exists`); 217 `complete_folder` (`read_dir`).
- read.rs:217 `doc_missing` (`exists`); delta_pane.rs:22 git subprocess.
- overlays.rs:92 `help_version`: env `HOME`; it may also read files (`installed_commit`, `local_clone`), not traced.

## Part B. Service interfaces

**agent**
- `spawn(cmd, env, cwd, log) -> (AgentHandle, UnboundedReceiver<Event>)` (`mod.rs:209`). It `tokio::spawn`s `acp::run`, which starts the ACP child through `AcpAgent`, writes the debug log with `Local::now` (`acp.rs:43-47`), and runs `serve`.
- Commands: `AgentHandle::send(Cmd)` → tokio unbounded mpsc, non-blocking. `Cmd` = `Prompt`, `Open`, `Answer`, `Reply`, `Cancel`, `Forget`, `Model`.
- `serve` (`acp.rs:212-269`): `select!` over the commands and the connection end. Each turn runs in `cx.spawn` and emits `TurnEnd`/`Error`.
- Events: `Shared::emit` → an unbounded channel that the UI awaits in `select!` and drains with `try_recv`.
- Image attachments: `std::fs::read` inside the task (`mod.rs:74`).
- Which callbacks are answered: permission requests are kept as `Box<FnOnce>` in `Shared.answers`/`replies`, under a Mutex, and answered by `Cmd::Answer`/`Reply`.
- The startup handshake is `doctor::preflight` (in main, before the UI starts).
- `api::Asker::ask`: one BG thread per question, which runs `claude -p` (`api/cli.rs:49`) and reads the image; the answer comes back over a std mpsc that the UI polls.

**session**
- `Sessions::open` / `open_shell` → `Cli::spawn` (`pty.rs:68`, sync): `portable_pty` `openpty` + spawn.
- `read_loop` (`pty.rs:238`): a BG thread reads the PTY, feeds `Arc<Mutex<vt100::Parser>>`, writes the terminal's replies back, sets `Arc<Mutex<Instant>> last_output`, and calls `notify.notify_one()`.
- The UI learns of new output only through `Sessions.notify` (a redraw). The draw reads the screen through `with_screen`, which takes the lock.
- `write`, `resize`, `scroll`: sync. `tick()`: `try_wait`, reads the state file (`hooks::read`), writes pending text. `messages()`: incremental file reads (`messages.rs:84`, `transcript.rs`). `stop_all`/`Drop`: `kill`+`wait`.

**docs**
- Read: `Store::load_all`/`notes::load`, `Structure::load`, `git_branch`, `tree::scan*` (`ignore` walks), `tree::is_text`, `worktree::changes`/`diff` (git via `setup::sync::git`).
- Write: `notes::save` (`create_dir_all` + `crate::atomic::write`).
- `Tree`: `scan` either sync or starts a BG thread (`text_walk.rs:37`, `changes.rs:33`); `poll()` `try_recv`s both.
- `grep::Worker`: see Find below.
- Every use of `crate::atomic`:
  - TUI-reachable: `docs/notes.rs:118`; `app/files_new.rs:38`; `agent/work/meta.rs:71` and `title.rs:208`; `board/beats.rs:32` and `journal.rs:101`; `setup/config/mod.rs:202,214`; `keys_write.rs:48`; `setup/fonts/recipe.rs:116,138,147`.
  - Not TUI: `setup/sync/mod.rs:110`; `setup/doctor/*`; `setup/config/paths.rs:76`.
  - Without atomic (tmp+rename by hand): `State::save` and `Logs::save`.

**text**
- The editor, undo (`editor/history.rs`, `loglet`), field, markdown, select regions: no IO found. The editor takes `now` as a parameter, for example `softstop.rs:95`.
- Not pure:
  - `clipboard.rs`: `copy` (stdout + BG subprocess), `paste` (sync subprocess), `paste_image` (sync subprocess + file write), `dropped_files` (env + fs), `open_outside` (spawn).
  - `highlight.rs:53-57`: reads the plugin dir into a `OnceLock` (`init` at startup; otherwise lazily on first use).
  - `editor/date.rs:24`: reads env `LC_*`.
  - `markdown/mod.rs:68`: a `thread_local` cache.

**music**: `Music::start(Output::System)` → `output::start`: a BG thread named `zendo-music` (cpal on macOS, a player subprocess on Linux). State flows through the lock-free atomics of `Control` (`playing`, `chimes`, `status`). `set`, `focus` and `chime` are atomic stores, non-blocking.

**board**
- `Journal`: file `lock()`, append, `read_from(offset)`, `stamp()` (inode, len), `transact`, `compact`.
- Beats: one file per pid. `proc_alive`: `kill(0)` + `/proc`. `now_ms`: `SystemTime`.
- All sync, polled from `board_tick`. There is no thread in the TUI side.

**procs**: `list()` (`/proc` or libproc), `groups` (pure), `group_exists`, `stop` (`kill_process_group`). The UI calls it on the scanner thread and also sync (`stop`, `group_exists`).

**telemetry**: `Telemetry::for_process` → a writer BG thread (`log.rs:136`) with mpsc lines and mpsc done. `tick` calls `settle(now)` (recv_timeout(0)) and sends every 15 s; `finish` waits up to 1 s. **responsiveness** has no IO; it uses `Instant::now`/`Utc::now` (`mod.rs:41-42,102`).

**keys**: the keymap is pure; no IO found.

**setup** (the TUI uses it):
- `State::load`/`save`, `state::prompt`, `Logs`.
- `UserConfig::load_from`/`update`, `write_keys`.
- `Syncer`: a BG thread that runs git commit/pull/push every N s; `Arc<Mutex<State>>` is read by `sync_label`; `finish` at exit.
- `fonts`, `doctor::structure_problem`, `help_version`.

**mcp**: in the TUI, only `config_json` (written by `pty.rs:226`) and `acp_servers` (`agent/sessions.rs:17,37`). The server is a separate process.

**Find**
- `Worker::start(wake)` spawns one BG thread (`grep.rs:207`). `Job::Walk(roots)` → `Out::Files`. `Job::Search(seq, ask)` is debounced 100 ms (`recv_timeout`).
- `search` uses `thread::scope` with up to 8 threads; it stops when the shared `AtomicU64` seq changes.
- Each send → `wake.notify_one()` → `poll_find`.
- Numbering: `Find.seq` is bumped in `run_find` (193) and `close_find` (114). `take_find` keeps only `Hits` whose seq equals the current one (241); the worker drops older ones (`grep.rs:264`).

**git for the tree**
- `View::WorktreeChanged`: `changes.rs:31-34` runs `worktree::changes` (git `rev-parse`, `merge-base`, `diff --name-status`, `ls-files`) on a BG thread and returns `Result` over a std mpsc. `Tree::poll` (via `Files::poll_tree` in `tick`) takes it; it is dropped when the worktree differs.
- Other git calls: branch names come from `.git` file reads (no process). `git show`/`log`/`diff` run sync on UI: `version.rs:161`, `agent/work/mod.rs:106`, `recap.rs:22`, `worktree.rs:76`.

## Part C. Clocks in `app` and `ui`

| file:line | time | what depends on it |
|---|---|---|
| tui/mod.rs:62,64,89 | 250 ms tick, 100 ms pulse, 12 ms burst | the tick, blink and edge-drag frames, input batching |
| files.rs:120 / writer.rs:143,153 | idle 1500 ms | autosave in write mode |
| files.rs:123 / info.rs:136 | 4 s | flash expiry |
| chat_pane.rs:10,72-79 | `DRAFT_PAUSE` 2 s | saving the drafts |
| files_disk.rs:55-58 | 1 s | disk check |
| docs/tree/scan.rs:53 | 5 s | rescan of the tree |
| files_tree.rs:10,100,115 | `VIEW_HINT` 2.5 s | the hint of the view strip |
| files_tree.rs:47 | `Local::now` days | Today / This week / Older heads |
| version.rs:10-11,144,189 | 700 / 250 ms | `m`/`u` hold release |
| hold.rs:9,55,78 | `HOLD_AGAIN` 5 s | second `ctrl-o`; forced handoff |
| cli.rs:188 / background.rs:187,204 | `QUIT_AGAIN` 5 s | quit confirmation |
| background.rs:44,46,51,107,125,139 | `FORCE_AFTER` 5 s, `SLACK` 2 s, `SCAN_AFTER` 10 s | SIGKILL; owner of a process; scan wanted |
| tab.rs:8,35 | `TAB_PAUSE` 2 s | a new tab run |
| chip_view.rs:8,63 | 500 ms | double-click on a chip |
| pointer.rs:129 | 40 ms | scroll step 1 or 3 |
| reader.rs:187, transcript_keys.rs:14 / softstop | `QUICK` 400 ms, `REPEAT` 60 ms | soft stops of the cursor |
| board.rs:73,81 | 250 ms / 1 s | journal poll / beat, leases |
| attention.rs:41,86 / ui/theme.rs:198 | `PULSE` 2 s | blink shade (`attention.clock` override) |
| worktree.rs:7,72 | `RECAP_EVERY` 10 min | worktree recap |
| work.rs:156-157,167 / jobs.rs:14,16 | `IDLE` 45 s, 6 per hour | auto recap |
| work.rs:167 / review.rs:17 | `REVIEW_CHORD` 1.5 s | review chord |
| names.rs:12,52,161 / link.rs:126 | `STEP_TIME` 30 s | re-asking a session name |
| recap.rs:64,74-75 | `Local::now`, 7 days | which files get a recap |
| events.rs:8,134,158,176 / thread.rs:141 / chat.rs:125 | `Instant::now` | turn start, news, tool durations |
| ui/steps.rs:12-20 | `NO_NEWS` 60 s, spinner 300 ms | status line |
| ui/thread.rs:51,113 | `elapsed`; `cli.since()` | step time; spinner |
| ui/rekey.rs:11,83 / rekey.rs:129 | `NO_KEY` 5 s | "no key came?" hint |
| ui/background.rs:59,85 | `elapsed` | process age |
| ui/find.rs:118 | `Local::now` days | "when" label |
| find.rs:276, chat_keys.rs:83,146-150, writer.rs:124, float.rs:80, version.rs:68,164, date_keys.rs:36, agent/work (78-79, 99, 110, 167, 225) | `Local::now` | timestamps, file dates, `{{TODAY}}` |
| tips.rs:29 | `SystemTime` nanos | random tip |
| count.rs, telemetry (`EVERY` 15 s, `LAST_WRITE` 1 s) | `Instant` | action times, log writes |
| session/pty.rs:16,184-188 | `QUIET` 3 s / 1 s of `last_output` | Works/Idle state |

**Could not determine:**
- The full IO of `help_version`'s `installed_commit` and `local_clone`.
- Which IO the `agent_client_protocol` crate does inside.
- Whether the key double-click of rekey uses a timer: no timer found in `app`.
- `scan_background_now` has no non-test caller in `src`; benches were not searched.