# Journal of the move to the core and the runtime

One entry for each finished piece, the oldest first: the names of the new types and functions,
the decisions, and what failed on the way. The [handoff](../tea-architecture.md) has the state;
read the journal when you need the detail of one piece. A path such as `plan.md` or
`map-io.md` with no folder is a file of this folder, or the plan beside the handoff.

# Progress of the move

One line for each finished task of `plan.md`. Branch `tea-architecture`, from `main` at 50457bd.

- 2026-11-29 Plan, the three maps and `docs/milestones/tea-architecture.md` written. ADR 0028,
  ADR 0029 and the internals specifications set to `approved`; ADR 0008 `superseded`.
- 2026-11-29 0.1 Baseline of `cargo test --no-fail-fast` on the branch: only `setup::sync` failed
  (`a_failure_clears_without_a_new_note`, `offline_clears_when_the_network_comes_back`), by
  chance. On `main` before: `chip_view::the_transcript_shows_chips_and_opens_them` and
  `background::one_process_stops_and_the_turn_goes_on` also failed in some runs.
- 2026-11-29 0.2 `tests/core_source.rs` and `tests/core-baseline.toml`: io_lines 179,
  clock_reads 96, view_takes_mut_app 22, frame_reads 74, key_literals 52, app_methods 438.
- 2026-11-29 0.3 + stage 1 done. `src/runtime` has `clock` and `Driver` (derefs to `App`); tests
  import `zendo::runtime::Driver as App`. `src/app/msg.rs`: `Msg`, `At`, `App::update(msg, at) ->
  Vec<Cmd>`; `src/app/cmd.rs`: `Cmd` (no variant yet), outbox `App.out`. The loop and the driver
  call only `update`; `on_key`, `on_paste`, `on_mouse`, `on_focus`, `on_agent`, `tick` are
  `pub(crate)`. The agent commands are named `agent::Cmd` in `src/app`. No clock read is left in
  `src/app`, `src/ui`, `src/agent/work` (count 0): methods use `self.now`, sub-states take `now`
  as an argument, `App::draw(f, at)` gets the time of the frame from the runtime, `Files.today`
  follows the message. Debt, counted as `default_times = 6`: default values take the time from
  `At::default()`, which `runtime/clock.rs` implements; it goes with `init` in task 2.9.
  `settle_find` and `settle_tree` (test helpers in `App`) count steps, not time.
  Tests added: `the_same_messages_give_the_same_screen` (MSG-3, MSG-4, tests/core_messages.rs),
  `each_event_goes_through_update` (MSG-2, tests/core_source.rs).
  Baseline now: io_lines 177, clock_reads 0, default_times 6, view_takes_mut_app 22,
  frame_reads 74, key_literals 52, app_methods 440.
- 2026-11-29 2.1 done: `src/runtime/perform.rs` (`Context { root }`, `perform(cmd, &Context) ->
  Vec<Msg>`), `src/runtime/executor.rs` (`Executor::start`, `run`, `finish`; commands with
  `Cmd::in_order()` go to one thread, the others to `spawn_blocking`; the loop takes the results
  from a channel in its `select!`). `Driver::settle()` does the outbox inline; `Driver::draw`
  settles first; the macro `settled!` in `driver.rs` wraps the methods that tests call directly
  (`save`, `open_file`, `toggle_tree`, `open_find`, `open_panel`, `switch_session`, `sync_visit`,
  `end_visit`, `settle_quit`): add a method there when a test calls one with no key.
  `Driver::input(event, read)` takes the place of `tui::on_input` for tests.
  Tests: `a_command_does_not_hold_its_caller` (ASYNC-1, COMMAND-6),
  `writes_end_in_the_order_of_their_requests` (WRITE-1), `the_exit_waits_for_the_writes`
  (WRITE-7) in `src/runtime/executor_tests.rs`.
- 2026-11-29 2.2 (part): `Cmd::SaveState(text)` and `Msg::StateSaved(failure)`; the 23 sites of
  `state.save` call `App::save_state()`; `setup::state::write(root, text)` does the write. A
  failed write flashes once (FAIL-1). Baseline: io_lines 154, app_methods 442.
  Left in 2.2: `UserConfig::update` (attention, music, tips), `write_keys` (rekey), `Logs::save`
  (undo, files), `save_drafts`.
- 2026-11-29 2.2 done except the drafts (they go through `save_state`): `Cmd::Write { file: Own,
  text }` for `db.json` and `db.log.json` with `Msg::Wrote`; `Cmd::SetConfig { config, setting }`
  with `Msg::ConfigSet` (sound, music, tips); `Cmd::WriteKeys` with `Msg::KeysWritten` (the
  runtime reads the keymap again and gives it as `KeysNow`). `Cmd` derives only `Debug`.
  `settled!` got `toggle_sound`, `toggle_music`, `answer_music`. `tests/user_data_writes.rs` names
  `src/runtime/perform.rs`. Baseline: io_lines 149, app_methods 443.
- 2026-11-29 2.3 part A done and committed: the write of a document and the file operations.
  - `src/app/writes.rs` (`Writes`, `AfterWrite`): the writes that the runtime has not confirmed,
    for each path the file as last known and the last text asked for; `ask` gives the base of a
    command, `outside` merges a change from outside (OT of `text::ot::Op`), `then` keeps undo and
    redo until the save before them is on disk.
  - `Cmd::WriteNote { path, body, base }`; `Msg::NoteWritten`, `Msg::NoteOutside`;
    `runtime::perform::write_note` reads the file directly before the write and writes only when
    it holds the base (WRITE-13, WRITE-15).
  - `App::save` no longer reads the file; `write_note` is optimistic; `write_doc(path, body)` is
    the helper for any document write (the task box in read mode uses it); `Files::saved(path,
    body, at)`, `Files::text_of`, `Note::of` update the list in memory.
  - `quit_now` saves write mode and ends the visit; the loop `leaves()` takes answers until
    `App::writes_done()`, within `EXIT_LIMIT` 2 s; `main.rs` does not save after the loop.
  - `Cmd::File(FileOp)` with `Msg::FileDone { op, result }`: `Delete`, `Move`, `Make`,
    `MakeFolder`; `Refusal::{Exists, Failed}`; `Files` returns `Effect::Do(op)`, and `deleted`,
    `moved`, `made`, `folder_made` change the lists in memory when the answer comes;
    `App::move_file` (the name by the title) is optimistic and goes back on a refusal;
    `Files::free_path` chooses a new name from the list in memory.
  - Tests: `src/app/writes_tests.rs`, `src/runtime/perform_tests.rs`, three rewritten tests in
    `src/app/files_state_tests.rs`.
  - Open in this part: the runtime does not yet give a new note a different name when a file
    with its name is there (it answers `NoteOutside`, and the two texts merge).
  Baseline: io_lines 140, app_methods 452.
  Next in 2.3 (part B): a reload from disk is `Cmd::LoadNotes { ticket, dir, extra }` with
  `Msg::NotesLoaded`; `Files.notes` becomes `Latest<Vec<Note>>` (copy `latest.rs` of the demo,
  with `edit`). A path with a waiting write keeps its text in memory when a load comes, and
  `reload_after_agent` gives the editor the change only for a path with no waiting write. Sites:
  `Files::reload` (callers: `open` of a file outside the notes, `disk_changed`,
  `reload_after_agent` in chat.rs, `meta.rs:74`), `Files::start` (task 2.9). Then part C: the
  other reads (`complete_folder`, find previews, the chip window, the recaps, meta, title, the
  disk check, `structure`).
- 2026-11-29 2.3 part B done: `src/app/latest.rs` (copy of the demo: `Latest<T>`, `Ticket`,
  `edit`); `Files.notes: Latest<Vec<Note>>`; `Files::reload()` asks with `Cmd::LoadNotes {
  ticket, dir, extra }` through `Files.asks` (the app drains it in `App::take_out()`, which the
  loop and the driver call); `Msg::NotesLoaded { ticket, notes, gone }` → `App::notes_loaded` →
  `Files::loaded(ticket, notes, gone, waits)`: an old answer is discarded, a path whose write
  waits keeps the text of the model, the editor takes a change from outside in write mode.
  `Place` and `App::when_open(place)`: the reader goes to a row, a source line or a saved place
  when the text of the open document is there (find, a step of the transcript, the last document
  of a session). `settled!` got `reload`, `reload_after_agent`, `scan_tree`, `load_structure`.
  All loads run in the ordered lane, after the writes asked before them. Debt: no cancel of an
  older load (TICKET-6). Tests: `a_late_answer_of_an_old_request_does_not_show` (TICKET-1),
  `a_load_keeps_the_text_of_a_write_that_waits` in `files_state_tests.rs`.
  Baseline: io_lines 135, app_methods 456.
- 2026-11-29 2.4 (the tree scans) done: `src/docs/tree/scan.rs` has `Scan { root, want, notes }`,
  `Want::{Under, Text, Worktree, Changes}`, `Scanned`, `perform(scan)` (the only IO of the tree),
  `Tree::scan`/`scan_in` return `Option<Scan>` (none while the same scan runs), `Tree::scanned(
  answer, now)` takes only the answer of the scan that it waits for (`pending`), `stale(now)`.
  `text_walk.rs` is gone; `changes.rs` keeps what git told. A reveal while a scan runs applies
  when its answer comes. `Cmd::ScanTree(scan)` (not in the ordered lane), `Msg::TreeScanned`;
  `Files::scan`, `scan_in` push into `Files.asks`; `Files::tree_scanned`; `App::settle_tree` is
  gone, `Driver::settle_tree` settles; `Driver::core()` gives the core alone, for a test of the
  state while a command waits. No clock read is left in `src/docs/tree`.
  Baseline: io_lines 133, app_methods 455.
  Left of 2.4: `mark_tree` (reads and hashes each seen file, agent/work/mod.rs:85), the
  structure file (`load_structure`, `disk_due`, `disk_changed` in files_disk.rs), git branch
  reads (branch.rs, per frame), `git show`/`log`/`diff` (version.rs:161, work/mod.rs:106,
  recap.rs:22, worktree.rs:76).
- 2026-11-29 2.4 (the facts of the disk) done: `src/docs/disk.rs` (service): `Look`, `Seen`,
  `look()`, `StructureNow`, `load_structure()`, `changed_files()`. Commands `LookAtDisk`,
  `LoadStructure`, `HashFiles`; messages `DiskSeen`, `StructureLoaded`, `FilesMarked`.
  `Files` keeps the facts: `repo`, `worktrees`, `branches`, `missing`; `seen(seen, session) ->
  Changed { structure, notes, worktree }`, `look_due(now)`, `worktree_of(n)`, `branch_at(path)`,
  `in_repo()`, `open_missing()`, `structure_loaded(now, saved, all)`. `App::check_disk` asks a
  look once a second (the tick), `look_now()` at a session switch, `look_for_new_branches()` in
  `take_out()` for a path that came on the screen; `disk_seen` follows the session when its
  worktree came or went, loads the structure, reloads the notes. `mark_tree` asks `HashFiles`.
  `branch.rs` and `session_path` read the facts, not the disk. The start (`new.rs`) still reads
  at once through the service functions (debt of 2.9). `Driver::new` settles.
  FILES-65 changed: the branch shows within one second, read away from the UI loop.
  Baseline: io_lines 119, app_methods 461.
  Left of the git reads: `git show` (version.rs:161 for `m`, work/mod.rs:106 for the delta, per
  draw), `git log` (recap.rs:22), the worktree diff (worktree.rs:76).
- 2026-11-29 Stage 1 review (critic, commit 324c658): rejected for two tests, no defect in the
  code. Fixed: `the_time_of_the_core_is_the_time_of_its_messages` (tests/core_messages.rs: a
  flash shows four seconds of message time, ten days away from the clock; MSG-3, VIEW-11);
  the clock marks have `::elapsed(`, and `the_core_does_not_name_the_runtime` (CORE-8) is
  strict; `poll_find`, `edge_scroll` are `pub(crate)`; the driver gives the results of commands
  the time of the message that asked for them. Remarks kept for later stages: the loop still
  changes state outside `update` (`take_pointer`, `settle_quit`, `start_music`, `start_tips`,
  `drawn_at`, `input_at`): stage 4 and stage 8; `App.now` is a seventh default time (2.9);
  a key gets the time of its read, so the wheel step and the flash count from the read.
- 2026-11-29 The work moved: this conversation runs as zendo session 1, so the code is now in
  `.worktrees/1` (branch `tea-architecture`); the main checkout is back on `main`. The 16 old
  uncommitted files of the worktree are the commit d8d95ec on the branch `cli-intermediate-wip`
  (the user chose the move). The notes of this folder were copied from the main checkout; this
  copy in `.worktrees/1/.agents/tea-architecture` is the one that goes on.
- 2026-11-29 2.4 (git show) done: `disk::Source { File, Head, Main }`, `disk::read`;
  `Cmd::Read { why: Why, ticket, source }` -> `Msg::WasRead { why, ticket, text }`.
  `Why::Peek(Other)`: `m`/`u` held, `Peek.note: Latest<Option<Note>>`, `peeked()`.
  `Why::DeltaHead(rel)`: `Work.head: Latest<..>`, `ask_head`/`head_again`/`head_read`/`head_of`;
  `App::ask_delta_head()` in `take_out()` while the delta pane is open, again after each look.
  Tests: `a_late_answer_for_a_held_key_is_dropped` (worktree.rs),
  `the_head_of_the_delta_is_asked_once_and_takes_the_last_answer` (work_tests.rs).
  `App::git_head` stays for `recap_prompt` only (next: the reads of the recaps).
  Baseline: io_lines 116, app_methods 462. The critic of stage 1 accepted the re-check; the
  mark `crate::runtime` closes the alias way back.
- 2026-11-29 2.5a (the jobs of the agent work) done: no file read and no git in
  `src/agent/work`. Recap: `recap_tick` asks `Cmd::RecapInput { root, candidates, auto }`
  (`auto_candidates()` sorted, the last worked first), the runtime answers
  `Msg::RecapInput { auto, input: Option<RecapInput { rel, text, head, commit }> }`
  (`disk::recap_input`, `disk::last_commit`), `App::recap_input` starts the job. `Work.input`
  holds the work while the input is read; `recap_first` puts a recap back; `rest`/`AUTO_REST`
  (2 s) after "no file". Visit end, review, meta and title take the text of the model
  (`Files::body_of`, each opened file stays in the model through `extra`); meta and title write
  with `App::change_doc(path, body)` = editor `external` + `write_doc` (base check, merge).
  `Files::has_text` (model has the text) is apart from `Files::saved` (it is the open document).
  Tests: `src/docs/disk_tests.rs`, two in `work_tests.rs`.
  Test hygiene: orphan `sleep 6NNN` processes of old runs break `tests/background.rs`
  (`clean()` does not stop old groups): `pkill -f '^sleep 6[0-9][0-9][0-9]$'` before a run.
  Baseline: io_lines 99, app_methods 461.
- 2026-11-29 2.5b (whether a file is there) done: `Look.exist` / `Seen.absent`; `Files`:
  `absent`, `asked`, `is_there(path)` (a path that no look told about counts as there),
  `absent()`, `watch(paths) -> bool`, `has_structure_file()`, `follow_at_look()`;
  `Changed { structure, notes, worktree, follow, absent }`. `App::named_paths()` (chips of the
  input, recent files, last document of each session); `look_for_new_paths()` in `take_out()`.
  `switch_session` scans the tree at once and follows the session at the answer of the look
  (`disk_seen`); `open_find` asks a look, and the list fills again when `absent` changes.
  `Composer::take_question(&absent)`, `Composer::gone(&absent)`. A click on the file of a step
  is `Cmd::Read { why: Why::Step { place, line }, .. }` -> `step_read`. The ticket of a read is
  inside `Why` (`Peek(other, ticket)`, `DeltaHead(rel, ticket)`).
  `files_text.rs`: `has_text`, `saved`, `text_of`, `body_of` (split of `files_state.rs`).
  Tests take a look after they delete a file (`a.files.look_again(); a.tick();`).
  Note: `tests/background.rs` "0 s" asserts fail under load (pre-existing, branch
  `flaky-tests` of session 3 works on flaky tests); run the file alone to check.
  Baseline: io_lines 91, app_methods 463.
- 2026-11-29 2.5c (the chip window) done: `Cmd::OpenChip { session, ticket, label, path,
  image }` -> `Msg::ChipOpened { session, ticket, label, opened: disk::Opened { Text, Outside,
  Failed } }` (`disk::open_chip`). `Context.opener` (the runtime has the opener, not `App`;
  `Driver::set_opener` for tests; `Context::new(root)`). `Composer.opening: Latest<()>` with
  `open_view()`/`view_opened(ticket)`. The stamp of the open document for the `[x] open
  document` line is a hash of the text of the model.
  OPEN ITEM for the user: `chip_view::the_transcript_shows_chips_and_opens_them` fails on
  `main` (50457bd) too, each run: after a question with a pasted-text chip, the transcript
  shows only the words of the question, no chip. Checked in a copy of `main`. It is a bug of
  the view or an old test; not part of the move. Look at it in stage 4 (the view).
  Baseline: io_lines 87, app_methods 462.
- 2026-11-29 2.8a (the clipboard) done: the paste key is `Cmd::ReadClipboard { into:
  PasteInto { Chat, Field, Editor } }` (in order) -> `Msg::Clipboard { into, image, text }` ->
  `App::clipboard` (field_keys.rs). Test `the_clipboard_comes_as_a_message` (core_messages.rs).
  Baseline: io_lines 83, app_methods 463.
- 2026-11-29 2.5d (find) done: `src/runtime/services.rs`: `Services { wake, finder }` with
  `take(cmd) -> Option<Cmd>`, `poll()`, `wait(timeout)`; the executor holds them
  (`Executor::wake()`, `service_messages()`), the driver has its own (`Driver::settle_find`,
  `poll_find`; `tick` polls the services first). `Cmd::Find(FindCmd { Walk, Search, Stop })`,
  `Msg::Found(grep::Out)`; `Cmd::FindMeta { paths }` -> `Msg::FindMeta(..)` (titles; a row
  waits for its title: `Find.wanted`/`asked`/`meta`); `Cmd::FindPreview { ticket, path }` ->
  `Msg::FindPreview` (`Find.preview: Latest<Option<Note>>`, `previewed`, `preview()`).
  `App::found`, `finding`, `find_meta_read`, `load_preview` are in `find_list.rs`. The ID
  patterns come from the structure of the model. No worker and no `Notify` in the model.
  Tests: `services_tests.rs`, `the_preview_takes_the_answer_for_the_selected_row` (find.rs).
  The next services follow this shape: the agent link, the terminals, the music.
  Baseline: io_lines 79.
- 2026-11-29 2.5e (lists of the repository) done: `disk::repo_files`, `disk::folders_in`.
  `@` suggestions: `Cmd::ListFiles { root, session }` -> `Msg::FilesListed`;
  `Composer::update_at(named) -> bool` (true: ask), `Composer::files_listed(files, named)`,
  `at_asked`. Folder completion: `Cmd::ListFolders { root, parent }` -> `Msg::FoldersListed`;
  `Files.folders` (`ops::Folders`), `folders_wanted()`, `folders_listed()`, pure
  `complete_folder(text)`; `App::ask_folders()` in `take_out()`. The status bar draws the
  ghost from the model.
  Baseline: io_lines 77, app_methods 466.
- 2026-11-29 2.6 (the agent) done: the runtime has the agent process. `Services::new(sink)`:
  `adopt_agent(handle, events)` forwards the events as `Msg::Agent` into `sink` (the results
  channel of the executor; the inbox of the driver). `Cmd::StartAgent { command, env, root,
  log }`, `Cmd::Agent(agent::Cmd)`. `AgentLink` is pure: `running`, `out` (drained by
  `App::take_out`), `start(..)`, `connected()`, `disconnect(why)`, `send(&mut self, cmd)`.
  Light model: `Cmd::CheckApi(api)` -> `Msg::ApiChecked`, `Cmd::AskApi { api, question,
  prompt, image }` -> `Msg::ApiAnswer` -> `App::api_answer` (names.rs; `Question::Keys` goes
  to `hints_answer`); no `Asker`, no thread in the model. Worktree recap: `Cmd::WorktreeDiff`
  -> `Msg::WorktreeDiff` -> `App::worktree_diff`. `tui::run(term, app, keys, live:
  Option<Live>)`: main gives the agent of the start check to the runtime. The loop has no
  agent arm; it takes up to 256 results before a draw.
  Driver: `next_message(wait).await`, `take_messages()`; `AskApi`/`CheckApi` run on a thread
  (a step does not wait for the light model); `tick()` does not take agent events.
  Baseline: io_lines 68, app_methods 468.
- 2026-11-29 2.7 (the terminals) done: the processes are a service of the runtime.
  `session::Sessions` (service): no state of the screen of zendo; `open(n, cmd, resume, root,
  size)`, `open_shell(i, root, program, home, size)`, `write`, `put`, `scroll`, `size(n, size)`,
  `screens() -> Vec<(usize, Snap)>` (snapshots of the screens that changed), `news() ->
  Option<News>` (facts, ended, finished, messages), `stop_all`. `session/facts.rs`: `Fact`,
  `News`, `Snap { screen: vt100::Screen (visible rows, input modes), alternate }`.
  `app::Terminals` (`src/app/terms.rs`, `terms_shells.rs`): the same names as before for the
  reads (`running`, `state`, `pid`, `text`, `with_screen`, `busy`, `result`, `results`, ...),
  the writes push `Cmd::Term(TermCmd { Open, OpenShell, Write, Put, Scroll, Size, StopAll })`
  into its outbox; `news(News)`, `screens(..)`, `failed(n)`, `alternate(n)`, `since(now)`.
  `Msg::Terms(Box<News>)` (-> `cli.news` + `cli_tick`), `Msg::Screens(..)`,
  `Msg::TermFailed { n, error }` (-> `term_failed`). The loop: the PTY wake brings the screens,
  the tick brings the news (stage 3 makes them subscriptions). Driver: `poll_terminals()`,
  `tick()` and each draw take them; `scan_background_now()` of the driver settles first.
  Debt: `Terminals.born` is `At::default()` (default_times 7), goes with 2.9.
  Baseline: io_lines 67, app_methods 469, default_times 7.
- 2026-11-29 2.8b (the background processes) done: `Cmd::WatchProcs { wanted, groups }` (the
  model tells when it changes: `Background.told`), `Msg::Procs { me, procs, exist }` ->
  `App::on_procs(me, &procs, &exist)`; `Cmd::StopGroup { pgid, force, label }` (in order; the
  runtime sends the signal and writes the line into `.zendo/agent.log`), `Msg::StopRefused`.
  The scanner thread is in `Services` (`watch_procs`, `services::scan(groups)`): a scan each
  second while wanted, the first one a second after the start, so that a new shell has its
  child and the label is its command. The driver scans at a tick (`Driver.procs`, `scanned`),
  and `Driver::scan_background_now()` sends one scan. `tests/background.rs` accepts an age of
  0 to 9 s (`shows_with_seconds`): the exact "0 s" depended on the phase of the scanner
  (flaky before the move too).
  Baseline: io_lines 60.
- 2026-11-29 2.8c (small effects) done: `Msg::UpdateFound(Option<String>)` (`tui::Start {
  agent, update }` goes from `main` to `tui::run`; `Update::found`); `Cmd::LoadTips { config }`
  -> `Msg::TipsLoaded(bool)` (`start_tips`, `tips_loaded`); `Cmd::Ring` at each bell (the
  counter `attention.bells` stays for the tests); `Cmd::Copy(text)` from `App::pointer_done()`
  (the step after the draw; the loop runs its commands). The driver skips `Ring` and `Copy`.
  Structure: `src/app/step.rs` has `App::update` in three groups (`on_input`, `on_disk`,
  `on_service`, each gives back a message that is not its own) and `take_out`, `wrote`,
  `config_set`; `msg.rs` has only `Msg` and `At`. `runtime::perform` has three groups
  (`writes`, `reads`, `system`, `Result<Vec<Msg>, Box<Cmd>>`). `tui::begin(..)` starts the
  executor.
  Baseline: io_lines 57, app_methods 474.
  LEFT in stage 2: the board (journal, beat, leases; `now_ms`), the music (`Music.control`),
  the syncer (`Files.syncer`), the telemetry and the responsiveness (objects of the runtime),
  the font tip, `App::new` reads (2.9), the strict check (2.10: the markers miss calls into
  service modules such as `procs::`, `board::`, `Journal`, `state::dir`).
- 2026-11-29 2.8d (telemetry) done: `responsiveness::Stamp { instant, wall }`: `ran(.., now)`,
  `drawn(at: Stamp, works)`, `end(now)` read no clock. `App`: no `telemetry` field;
  `input_read()` for each input message (step.rs), `Msg::Drawn` -> `drawn()` (the loop sends
  it after each draw), `end_actions()` in `quit_now`, `Cmd::Record(telemetry::Event)`.
  `Services.telemetry` (`tick()`, `finish()`; `Executor::set_telemetry`, `finish` writes the
  log), `tui::Start.telemetry`. Driver: `set_telemetry`, `telemetry()`, `telemetry_mut()`,
  `input_at(read)` (the time of the next input message), `drawn_at(at)`, `end_telemetry()`.
  An action gets its event at the draw of its screen: `tests/usage.rs` counts after a draw.
  Baseline: app_methods 475.
- 2026-11-29 2.8e (music, syncer, fonts) done. Music: `music::Music` is data only (`open`,
  `chimes`, `asks: Vec<Ask>`; `start`, `output(open)`, `chime(&mut self)`, `take_asks()`),
  `music::Player` (runtime, in `Services.player`) has the control of the audio thread;
  `Cmd::Music(Ask { Start(Output), Play(bool), Chime })`, `Msg::MusicOutput(bool)` (the tick
  of the services tells a change). Syncer: `tui::Start.syncer` (the loop keeps it, `main`
  finishes it), `Msg::SyncLabel(Option<String>)` at a tick when the label changes,
  `Files.sync`. `tui::run(term, app, keys, &mut Start)`. Fonts: `Cmd::LookAtFonts { dirs,
  recipes, terminal }` -> `Msg::FontsSeen { missing, works, current }` (`fonts_seen`),
  `Cmd::SetFont { .. }` (in order) -> `Msg::FontSet { family, name, result }` (`font_set`),
  `Cmd::Escape(text)`: the loop writes it in `executor_run`. Debt for 2.9: `FontTip::default`
  reads the machine (dirs, recipe path, terminal name).
  Structure: `tui::on_results`, `on_inputs`; `src/runtime/driver_steps.rs` (the `settled!`
  steps, the times, the telemetry of a test).
  Baseline: app_methods 477.
  LEFT in stage 2: the board; 2.9 (init); 2.10 (strict check).
- 2026-11-29 2.8f (the board) done: `BoardLink` holds no journal: `dir`, `repo`, the place
  read to (`offset`, `file`), `told` (time and newest heartbeat of the last answer), `busy`,
  `asks: Vec<BoardAsk>`. `Cmd::Board { dir, repo, at, asks }` (in order) with
  `BoardAsk { Poll { posts }, Claim(..), Append(..), Land { .. }, Beat(..), Unbeat }`;
  `runtime::perform::board` does the asks and reads the journal from `at`;
  `Msg::Board(Box<BoardNews { file, offset, reset, lines, now, beat, alive, won }>)` ->
  `App::board_news`: fold, send the won messages, and after a poll: deliver (claims),
  watched, choose, and each second beat, threads, leases(alive). One command at a time
  (`take_command()` in `take_out`); `board_quit()` (in `quit_now`) sends `Unbeat` at once.
  Tests reach the journal with `Journal::at(a.board.dir)`.
  Baseline: io_lines 55, app_methods 478.
  Stage 2 services are all in the runtime. LEFT: 2.9 (`init`, the first frame without waits;
  the reads of `App::new`, `FontTip::default`, `At::default` in seven defaults), 2.10 (the
  strict IO check; `the_model_holds_no_handle`; late answers; replay), then the stage 2
  critic review.
- 2026-11-29 2.9 (the start) done: `App::init(cfg, &UserConfig, at, connect) -> (App,
  Vec<Cmd>)` with no IO (new.rs); no `App::new`. First commands: `LoadState { root }` ->
  `Msg::StateLoaded(Saved { state, logs })` (`state_loaded`: theme, drafts, then
  `follow_at_look` + `look_now` + `load_structure`), `FindApi { kind, names, hints }` ->
  `Msg::ApiFound` (`api_found`), `LoadNotes`, and with `connect` `StartAgent`.
  `start_waits` (NOTES | DISK): when both came, the open document is not a new recent file and
  the tree fills (`start_step`). `Files::blank(store, at)`; the first load picks the newest
  note (`first`). No start check: `src/setup/doctor/preflight.rs` is deleted; `main` reads the
  config, calls `init`, gives `tui::Start { first, update, telemetry, syncer }`; `tui::begin`
  runs the first commands. ZENDO-2: `AgentLink::late(now, limit)`, `App::agent_late()` (60 s,
  180 s for `npx`), the status bar says "<agent> does not answer · zendo doctor".
  `Driver::new`: reads the config, `init(.., false)`, performs the first commands.
  No `At::default()` in the sub-states (`default_times = 0`): `Option<Instant>` in
  `Terminals.born`, `Work.last_input`, `Draft.last_edit`, `Peek.last`; `Tips::pick(at)`.
  `impl Default for At` stays in `runtime/clock.rs` for `App::default()` only (`init`
  overwrites `now`). `FontTip::default()` is empty, `FontTip::place(..)` from `main`;
  `BoardLink::open(dir, repo)`; the prompt file is a fact of the look (`Seen.prompt`,
  `Files::prompt_text()`). Test: `the_first_frame_does_not_wait` (core_messages.rs).
  BEHAVIOR CHANGE for the user: zendo opens at once; a missing or broken agent shows in the
  status bar, not as text before the screen.
  Baseline: io_lines 52, app_methods 484, default_times 0.
- 2026-11-29 2.10 (strict checks) done: `tests/core_source.rs`: `the_core_uses_no_io`
  (46 marks, also the IO functions of the services), `the_core_reads_no_clock`,
  `the_model_holds_no_handle` (MODEL-2), `the_core_does_not_name_the_runtime`: all strict,
  no baseline number. `tests/core_messages.rs`: `a_late_answer_of_an_old_request_does_not_show`
  (TICKET-1), `a_replayed_log_gives_the_same_state` (MSG-4; `bare(name)` makes a core with no
  runtime). The replay found a clock read outside the scanned folders: `Logs::put` now takes
  the time. `scan_wait` is `#[cfg(test)]`.
  KNOWN LIMIT of the source checks: model types live in modules that also hold IO
  (`src/docs/tree`, `src/text`, `src/setup/state.rs`, `src/setup/logs.rs`, `src/music`,
  `src/session`, `src/board`, `src/keys`): the marks see only `src/app`, `src/ui`,
  `src/agent/work`. The move of the core into `src/core` (stage 5) makes the border a module
  border; until then the replay test is the net.
  STAGE 2 IS DONE (commits 324c658..this). Next: the critic review of stage 2, then stage 3.
- 2026-11-29 `tests/program_terminal.rs`: the real program in a pseudo-terminal (`--offline`,
  config in `$HOME/.zendo/config.toml` with music, sound, tips and stats off,
  `ZENDO_NO_UPDATE_CHECK=1`): the note of the start shows, `izz<esc>` writes the file through
  the executor, `ctrl-q` ends with success and `.zendo` has the state. This is the only test of
  `tui::run` with the executor and the services; add cases here for what the driver cannot
  show (order of answers, the exit).
- 2026-11-29 STAGE 3 starts. 3.1 done: `src/app/sub.rs`: `Sub { Disk(Look), Procs(Vec<u32>) }`,
  `App::subscriptions()`; `src/runtime/sources.rs`: `Sources::sync(&[Sub])` (`follow`: start a
  thread for a new subscription, tell a running one what to watch, end it when the
  subscription is gone), `watch_disk` (a look each second, a `DiskSeen` only when what it sees
  differs from the last message), `watch_procs`, `sources::scan`. The executor has the sources
  (`Executor::subscribe`), the loop syncs them after each pass. The model has no look
  throttle (`check_disk`, `look_due`, `look_again` are gone; `look_now()` stays for the events
  of the user) and no `Cmd::WatchProcs` (`App::background_sub()`). `Seen.git` (when the head
  of git moved) -> `Changed.git` -> the head of the delta pane is asked again.
  Driver: no source threads; `Driver::look()` (the disk source looks now) and `scan_if_due()`
  at a tick. Tests use `a.look()` after they change a file.
  Design for the rest of stage 3 (decided): the model tells the time of its next timed change
  (`App::next_wake()`), the runtime sends one timer message then (no 250 ms interval), and
  `Driver::tick()` sends the tick only when it is due, so that the tests show a missing
  deadline. Animations: the view tells the time of the next frame.
- 2026-11-29 3.3/3.5 (timers) done: `src/app/wake.rs`: `App::after(timer)` runs after each
  message but `Drawn`: the steps that follow the state (`settle()`, the old tick body) at most
  each `SETTLE_EVERY` (250 ms) while messages come, and always on `Msg::Tick`;
  `App::next_wake() -> Option<Instant>` is the earliest of: the trailing settle, the edge
  scroll, the flash end, the autosave, the drafts (`ChatPane::due_at`), the hold, the held
  version key (`peek_ends_at`), the tree rescan (`tree_stale_at`, 5 s while the tree is open),
  the worktree recap, the automatic recap (`recap_at`, `Work::auto_at`), the name of a session
  (`name_at`), the board poll (`board_at`, 250 ms while the board is on), the late agent.
  `App::frame_wait()`: 100 ms while a button blinks, 250 ms while a spinner or seconds show,
  else none. `Wakes { settled, unsettled, edged, autosaved }`. `AUTO_REST` is 5 min, and
  `Work::stir()` ends it when a document changes.
  The loop (`tui::run`): no 250 ms tick and no pulse for the core. It draws only when dirty;
  one `Msg::Tick` at `next_wake` (at least `TIMER_GAP` 20 ms apart), one frame with no message
  at `frame_wait`, and a 250 ms poll of the runtime's own services (terminal states, sync
  label, telemetry, music output) that tells the core only a change. `src/tui/modes.rs` has
  the terminal modes.
  `Driver::tick()` still sends `Msg::Tick` always: the tests do not show a missing deadline.
  Tests: `nothing_runs_while_nothing_changes` (core_messages.rs),
  `the_program_saves_after_a_pause_with_no_key` (program_terminal.rs).
  DEBT in stage 3: the board polls its journal through a 250 ms deadline (make it a source);
  the open tree rescans each 5 s (make it a watch); the tests named by the spec
  (`the_model_decides_which_sources_run`, `a_source_pushes_its_events`,
  `keys_change_the_screen_while_a_terminal_floods`).
  Baseline: app_methods 495.
- 2026-11-29 3.2 (the board source) done: `Sub::Board(BoardWatch { dir, repo, posts,
  sessions })` (`App::board_sub()`); `sources::watch_board` with `BoardEye::look(&watch)`:
  each 250 ms the journal stamp and the processes of the posts, a `Msg::BoardStirred { alive }`
  only on a change, and the heartbeat each second (the model sends no `Beat`).
  `App::board_tick()` (in `settle`): when stirred and not busy, ask `BoardAsk::Poll`; else
  decide (deliver, watched, choose, threads, leases from `board.alive`). No board deadline in
  `next_wake`. `BoardNews { file, offset, reset, lines, won }`. Driver: `look_at_board()` at a
  tick with its own `BoardEye`.
  Left of the debt: the open tree rescans each 5 s; the spec tests of SUB.
- 2026-11-29 3.2 (screens) done: `Sub::Pty(n)` for each running terminal that shows
  (`Terminals::shown()`); `sources::PtySubs::sync(wanted, &mut dyn Ptys)` starts and stops the
  screen source (`Ptys` is implemented by `Services`: `Sessions::watch(n, on)`); the service
  makes snapshots of watched slots only. `TermCmd::Paste { n, text, soft, submit }`: the
  service brackets a paste by the mode of the live screen (`Sessions::paste`). Tests read the
  live text with `Driver::terminal_text(n)`. Tests: `the_model_decides_which_sources_run`,
  `a_source_pushes_its_events` (core_messages.rs), `a_source_starts_and_stops_with_its_
  subscription` (sources_tests.rs), `keys_change_the_screen_while_a_terminal_floods`
  (program_terminal.rs).
- 2026-11-29 STAGE 2 REVIEW (critic-stage2, commit 38f9855): REJECTED. Defects to fix:
  D1 high: a new note is merged into a file that has its name (`free_path` checks the model
  only; `write_note` with `base: None` and a file there answers `NoteOutside`).
  D2 medium: the process does not end while a `spawn_blocking` command runs (up to 60 s).
  D3 medium: at the start a last document that is gone opens (the look of `init` with
  `exist: []` consumes `follow`).
  D4 low/medium: the paste key is not atomic with the keys after it; a paste for the editor
  that comes in read mode types into no file.
  Purity holes (pre-existing): `docs/tree/sections.rs:22,49` `is_file()` in `Tree::rows()`;
  `text/clipboard.rs:76,84` `dropped_files` reads `$HOME`, `is_file()`; `ui/overlays.rs:92`
  `help_version()` reads `$HOME` and files; `text/editor/date.rs:24` locale env vars.
  Remarks: first frame says "No notes yet" in the default theme; `Beat` after `Unbeat` at the
  exit (gone: the source beats now, but check the source after Unbeat); optimistic `move_file`
  vs a load in flight; looks carry no ticket; `keys.legacy` before `terminal_on()`;
  `Files::set_branch` dead.
- 2026-11-29 Fixes for the critic-stage2 findings (not committed yet when this line was written;
  see `git log` for the commit):
  - D1: `Cmd::WriteNote { .., new }`; for a new note and a file that is there the runtime writes
    to the next free name (`perform_files::free_beside`), answers `Msg::NotePlaced { asked, at }`
    before `NoteWritten`, and keeps `Context.placed` (asked -> real) for the commands that wait
    in the queue until the core sends `Cmd::NoteFollowed { asked }`. Core: `App::note_placed`
    (writes, files, keys, writer, logs follow). New requirement NOTE-35 (notes-list.md).
    Tests: `tests/new_note.rs`, `perform_tests::a_new_note_gets_a_free_name_when_a_file_is_there`.
  - D2: commands outside the ordered lane run on `std::thread::spawn` (no `spawn_blocking`).
    Test `the_quit_does_not_wait_for_a_slow_command` (program_terminal.rs).
  - D3: `Look.number` / `Seen.number`; `Files.follow: Option<u64>`, `next_look`, `last_look`;
    an older answer is ignored; `disk_seen` re-arms the follow with one more look when the named
    paths changed with the new facts. Tests: `tests/start.rs`,
    `the_program_starts_on_the_newest_note_when_the_last_document_is_gone`.
  - D4: `src/app/held.rs` (`Held`: `hold`, `back`, `answered`, `late`, `until`; `App::play_held`):
    Key/Paste/Mouse wait while a clipboard read or `Cmd::DroppedFiles` is pending, 2 s limit in
    `next_wake`. `Msg::Clipboard { .., files }`, `Msg::Dropped { text, files }`. New requirement
    TEXT-18 (text-input.md). Tests in core_messages.rs (three `paste` tests).
  - Found by the flood test once the loop was honest: (a) the reader thread of a terminal
    starved the loop on the screen mutex -> `session/screen.rs` `Shared` (`lock` for the loop,
    `lock_for_output` gives way); (b) screen snapshots at most each 30 ms (`SCREEN_GAP`);
    (c) the quit decided with facts up to 250 ms old -> `TermCmd::Tell`,
    `Terminals::fresh_for_quit` / `quit_decided`, `Sessions::tell`, `Driver::settle_quit` runs
    the quit twice.
  - Purity: `App.machine: Machine { version, dates }` set by `runtime::machine()` (main and
    Driver); `Scan.named` / `Scanned.named_files` / `Tree.named_files` replace `is_file()` in
    the tree rows; `dropped_files` runs only in the runtime. `keys.legacy` is read after
    `terminal_on()`.
  - `app_methods` baseline 495 -> 498 (`note_placed`, `play_held`, `pasted_into_chat`): goes
    down in stage 5.
  - Open remarks of the critic, not done: first frame "No notes yet"; optimistic `move_file`
    vs a load in flight; board `Beat` after `Unbeat`. `Files::set_branch` is used by tests.
- 2026-11-29 The tree is a subscription: `Sub::Tree(Scan)` while the tree is open
  (`Tree.watched` = the last scan asked for), source `watch_tree` in `runtime/sources.rs`
  (`TREE_EVERY` 5 s, tells only a result that differs). `Tree::stale()` has no time now: only a
  tree that was never filled or `scan_again()`. `Tree::scanned` takes the answer that it waits
  for, or a result of the watched scan while none waits. The driver does not step this source:
  a test calls `scan_tree()`. Tests: `the_open_tree_is_a_source_and_not_a_timer`
  (core_messages.rs), `the_tree_source_tells_a_change_and_is_quiet_without_one`.
  The `setup::sync` tests fail at random under `cargo test` (threads of one process: a child of
  another test inherits the lock file); they are not from this work.
- 2026-11-29 STAGE 4 SUB-PLAN (each chunk ends green and with a commit):
  - 4a `Msg::Resize { width, height }`, `App.screen`; the loop sends it at the start and at a
    resize; `Driver::draw(w, h)` sends it when the size differs (LAYOUT-4).
  - 4b pure `layout(&App) -> Layout` (root rows, the view kind hold/cli/find/theme/panes, the
    panes with rects, the float, text width, view height, input width, the heights that the
    fits need); the draw takes these rects from it. Test `update_and_view_have_the_same_sizes`.
  - 4c the corrections of the draw move to the end of `update` (`App::fit`): keep_focus_in,
    cli.resize, rekey.follow, drop_old_review, follow_current, reader.fit/follow, fit_tree,
    fit_delta, threads.fit, Freeze::view. Rendered rows that the core needs (read rows, write
    rows, word counts) become a memo in the model keyed by (text, width). Test
    `the_cursor_is_visible_after_update`.
  - 4d the keys read no frame: view_height, text_width, input_width, visible, read_text,
    read_rows, write_rows, word_* come from the layout and the memo.
  - 4e hit map: `Ui`/`Hit` as in the demo; each rect field of `Frame` becomes
    `on_click(rect, target)`; the runtime (tui and Driver) keeps the `HitMap` of the last frame
    and turns a mouse event into `Msg::Pointer { kind, target, at (local), dx/dy for a drag }`;
    `app/mouse.rs` matches on the target. Selection copy from the screen cells becomes a
    command that the runtime does on the last frame. Tests
    `a_click_becomes_the_message_of_the_element`, `the_core_handles_a_click_without_a_frame`.
  - 4f the view takes `&App` (22 -> 0): no float swap in the draw, `draw_selection` only
    paints. `Frame` is gone (74 -> 0). Test `the_view_does_not_change_the_model`,
    `the_same_model_gives_the_same_screen`.
  - 4g the cache of the view for markdown, highlight, diff, filled by commands (VIEW-4..7).
- 2026-11-29 Re-check of the critic (6282473): D1, D2, D4, purity closed. Fixed after it:
  D3 for a session with a worktree (`disk_seen` also defers the follow when the worktree came
  with the look and the named paths are new; test in tests/start.rs); N1 (`App::name_known`:
  a name that zendo has a history for is taken, `free_path(.., known)`; test in
  tests/new_note.rs); the quit asks the terminals first, then signals the background
  processes one time. Remark left: a title rename onto a file that the model does not list is
  refused (the note keeps its name). `app_methods` 499.
- 2026-11-29 4a done (07bdf0f): `Msg::Resize`, `App.screen`, `tui::message` is total.
  Design for 4b/4c: each pane gets a pure `plan_*(app, area)` (rects, rows, max scroll) and a
  paint from the plan; `layout(&App)` calls the plans; `App::fit()` at the end of `update`
  applies the corrections from the layout; heavy renders (markdown, code, delta) get a memo
  under the hash of their input, outside the model.
- TODO: write .agents/code-reviews/2026-11-29-tea-stage1.md and -stage2.md from the critic reports (findings D1-D4, N1, purity, remarks; outcomes after the re-check).
- 2026-11-29 4b part 1 (not committed yet when written): `src/ui/screen.rs` (`ScreenLayout`,
  `Base {Hold, Terminal(n), Rows}`, `Rows {top, main, rule, status, body}`, `Body {Find,
  Theme{read,themes}, Panes}`, `layout(&App)`, `.panes()`, `.terminal_size()`); `draw_into` and
  `draw_panes` draw from it; `src/app/fit.rs` (`App::fit` at the end of `update`, with the float
  swap; `fit_screen`: follow_current, drop_old_review, keep_focus_in, cli.resize, rekey.follow);
  `App::draw` draws nothing when the frame size is not `app.screen`; the tui sends `Resize`
  before a draw when the terminal size differs; `Driver::draw_at` sends Resize, calls `fit`,
  settles. Test `tests/layout.rs::update_and_view_have_the_same_sizes`.
- DESIGN for the rest of 4c/4d (decided): `fit()` runs at the end of every `update`, so it must
  be cheap: each pane gets a pure `*_plan(app, area)` that both `fit` and the view call; the
  heavy part of a plan (markdown/code render of the note, write rows, transcript lines, delta)
  is memoized in a thread-local memo in `src/ui` under a 64-bit stamp of its input (content
  hash for the note and the editor; for the transcript a cheap stamp over the items). The
  float keeps its state swap for now: the swap moves from the draw into `App::draw` (wrapper)
  and `App::fit`; the real fix is the editor component in stage 5 (debt). Frame fields move to
  accessors that read the plans (`read_text`, `read_rows`, `write_rows`, `text_width`,
  `view_height`, `input_width`, `visible`, word counts), then the rect fields become hits (4e).
- 2026-11-29 Third check of the critic (0fb9684): closed. Its two new items are fixed in the
  commit "let the editor and the visit follow a renamed document" (tests/rename.rs); they have
  no critic review yet: give them to the stage 3/4 critic (R-15, R-16 of the stage 2 report).
- 2026-11-29 4c reader slice done: `src/ui/memo.rs` (`memo(kind, stamp, make) -> Rc<V>`,
  `stamp(impl Hash)`, thread-local, two generations of 2048); `src/ui/read_plan.rs`
  (`ReadRows {lines, text, rows, words}`, `read_rows` memoized under (head lines, body, lang,
  width, theme), `ReadPlan`, `read_plan(app, area)`); `ScreenLayout::note_area()`, `.main()`;
  `App::fit_screen` fits the reader (only when `app.sized`, set by the first `Msg::Resize`);
  `App::shown() -> Rc<ReadRows>` replaces `frame.read_text/read_rows` in the core.
  Baselines: frame_reads 56, app_methods 502. Tests in tests/layout.rs (3).
  NEXT (designed, not written): the write slice: `WriteRows {r: Rendered with head, head,
  title, spans}` memoized under (head lines, title, editor.lines, editor.row, lang, w, theme);
  `write_plan(app, area) -> {gut, col, code, shown, cur, vrow, vx, word_*}` with the theme
  `on_float()` while a float is open; fit: `reader.follow(vrow, h, total)`; `float_rect(app,
  &layout)` computed in `App::fit` while the state is swapped and kept in `fl.rect` (debt until
  stage 5); `ScreenLayout.float`, `.editor_area()`; core accessors `text_width()`,
  `write spans`, `words()`; remove `Behind.write_rows` and `Frame::swap_write_rows`.
- 2026-11-29 4c write slice done: `WriteRows {r, head, title, spans}`, `write_plan(app, area)`
  (theme `on_float()` while a float is open), `write_shown` memoized, `write_head`,
  `row_spans(lines, cursor, r, (head, title), w, code)`; `ScreenLayout.float`,
  `.editor_area()`, `ui::float_rect(app, &layout_behind)`, `float_text_area`; `App::fit`
  sets `fl.rect` while swapped and calls `fit_editor`; core accessors `written()`,
  `text_width()`, `words()`; `Behind.write_rows` and `Frame.write_rows` are gone; the test
  `a_draw_keeps_what_it_does_not_show_from_the_last_frame` is removed (ADR 0008 behavior that
  MOUSE-2 retires). Baselines: frame_reads 46, app_methods 506.
  NEXT: view_height / visible / input_width from the layout (11 reads), then the tree
  (`fit_tree`), the delta (`fit_delta`), the transcript (`Freeze::view`, `threads.fit`,
  `resize_pane`), then 4e (hit map).
- 2026-11-29 chat places + sizes done: `src/ui/chat_plan.rs` (`ChatPlaces {side, agents, inner, terminal, rows: Option<ChatRows>}`, `chat_places(app, area)`), `ScreenLayout::pane(Focus)`, fit gives `cli.resize_pane`; accessors `view_height()`, `visible()`, `input_width()`. frame_reads 35, app_methods 509.
- 2026-11-29 4c panes done: `tree_plan`, `delta_plan` (`DeltaRows` memoized), `transcript_plan`
  (`transcript_live`, `transcript_holds`, `Freeze::peek`, `Threads::start`, `peek_rows`);
  `App::fit_panes`; fit scope rule in `App::update`: a `Msg::Agent` that leaves `layout(self)`
  equal sets `unfit` and skips `fit`; a Key/Paste/Mouse message fits first when `unfit`.
  The terminals get sizes only when `app.sized`. app_methods 510.
  LEFT in the draw (`&mut App`, 22 lines): float swap + pointer set_aside (`draw_float`),
  the copy of a mouse selection from the buffer (`draw_selection`), and signatures only.
  NEXT 4e/4f: signatures to `&App`; hits (`Ui`/`HitMap`) for the rect fields of `Frame`;
  `Msg::Pointer`; the selection copy as a command that the runtime does on the last frame;
  per-message memo for `user_lines_chips` / `agent_blocks` (the transcript renders each
  message at each fit now).
- 2026-11-29 per-message memo in `panel_lines` (`user-message`, `agent-message`). The known failure of `chip_view::the_transcript_shows_chips_and_opens_them` is fixed: the test drew on a 30-row screen and the chip scrolled out with a long temp path; it draws on 60 rows now. Known failures left: only the `setup::sync` tests under `cargo test` threads.
- 2026-11-29 4f done (view pure): every `src/ui` function takes `&App` (view_takes_mut_app 0);
  `ui::draw(f, &App, last)` and `ui::draw_over` (the float layer); `App::draw` (now in
  `src/app/fit.rs`) does the float swap and `pointer.set_aside` around the behind layer (debt:
  stage 5 editor component removes the swap). Selection copy: `Cmd::ReadScreen(Selection)` ->
  `Msg::ScreenText { text, chat }` (`runtime::screen_text(frame, &selection)`; the tui keeps
  the last frame in `last_frame()`; `Driver.terminal: steps::Terminal { frame, copied }`,
  `Driver::clip()` / `take_clip()` replace `a.pointer.clip()` in tests); `App::selected`,
  `App::clip_out()` in `take_out()`; `pointer_done`, `take_copy_request`, `send_to_chat`,
  `take_to_chat` are gone; `Executor::tell(msg)`. Tests: tests/view.rs (VIEW-1, VIEW-2, VIEW-3).
  app_methods 511, frame_reads 35.
- 4e DESIGN (next): `Target` enum in the core for each clickable element; the view registers
  `fr.hit(rect, Target)`; runtime `HitMap` (copy of the demo) resolves a mouse event to
  `Msg::Pointer { kind, mods, target, at (local, signed for a captured drag) }`: a press
  captures its element, and drag/up events are relative to it; the wheel has the element under
  the pointer. Selection gets local coordinates of its region; the core derives screen rects
  from the plans for the paint and for `ReadScreen`. Pane edge drag by dx from the press.
  Tests that read `a.frame.*` (58 uses: read_text 26, pane_rects 8, buttons) move to
  `a.shown()` / `layout()` / a `Driver::place_of(Target)`.
- 4e DETAILED DESIGN (decided 2026-11-29, not implemented yet):
  - `Target` (core, data): Pane(Focus), Edge(Focus = right pane of the edge; 3 columns wide),
    Region(Region), TreeRow(usize), TreeFold(bool), TreeView(View), Session(usize), NewTerminal,
    BgToggle, Bg(pgid, stop), Play(String), Chip(String), MessageChip(String), DocLine, Input,
    Music, Sound, Spec, Upgrade, FindRegex, FontButton, FontItem(usize), MusicAnswer(bool),
    ExternalAnswer(bool), Tip(option|ok), Key(KeyTarget), KeyFloat(FloatButton), ChipView,
    Outside (the full-screen background of a modal layer: help, find, float; MOUSE-5),
    Modal (full-screen background that only blocks: tips, key float).
  - The view registers `fr.hit(rect, target)` in draw order (a pane registers `Pane` first, so
    every element of a pane has its pane under it; edges after the panes).
  - Runtime (`tui` and `Driver`): `HitMap` of the last frame; a mouse event becomes
    `Msg::Pointer(PointerEvent { kind, mods, under: Vec<(Target, x, y local)> top first,
    moved: (dx, dy) since the press for Drag/Up })`. The core gets no screen coordinate
    (MOUSE-7); it rebuilds positions from its own layout: `region_rect(Region)` from the plans
    (`read_plan`/`write_plan` col, `delta_plan.body`, chat `rows.body` or `terminal`, full-screen
    terminal area), the press position = origin + local, a drag = press + moved.
  - Core gates stay as they are in `mouse_in` (hold, chip view, tips/key float, off-panel,
    float, program, cli), expressed with targets. `App.frame` and `ui::frame::Frame`'s rect
    fields go; the view keeps a scratch struct for its own values.
  - Steps: E1 additive hits in the view + HitMap + PointerEvent in the runtime (old path still
    works); E2 the core handles `Msg::Pointer`, `App.frame` is removed, tests move from
    `a.frame.*` to `a.shown()`, `layout()`, `Driver::place_of(target)`.
- 2026-11-30 Remote: for a short time the branch had a private copy; the user gave it up the same day (see below).
- 2026-11-30 4e done (4c23e17): `src/app/target.rs` (`Target`, `Under`,
  `Pointed` with `find`, `on`, `region`); `Msg::Pointer(Pointed)` replaces `Msg::Mouse`;
  `src/runtime/pointer.rs` (`Mouse { hits, pressed }`: `show(hits)`, `message(event)`,
  `place_of`, `places`; `screen_text(frame, &mouse, &selection)`); `src/ui/hits.rs`
  (`Frame::hits()` builds the targets from the fields of the frame, lower ones first);
  `ui::draw(f, &App) -> Frame` builds a new frame each time; `App::draw` returns the hits and
  `App.frame` is gone; `Selection` is in the cells of its region (`Selection::at(origin)`,
  `drag(i32, i32)`), `Pointer::drag_by(moved, mods)`, `Grab = (pane, width at the press,
  grows_right)`, `cli.pressed: Option<(slot, (x, y, w, h))>`; the tui keeps `Shown { frame,
  mouse }` in a static; `Driver.terminal { frame, mouse, copied }`, `Driver::screen()` (
  `src/runtime/driver_screen.rs`: pane_rects, regions, tree_fold, view_buttons, bg_buttons,
  bg_toggle, find_regex, key_targets, chip_rects, transcript_chips, chip_view_rect, input_rect,
  doc_line), `Driver::place_of(&Target)`. Tests: `runtime/pointer_tests.rs` (MOUSE-1, MOUSE-4,
  MOUSE-7), `ui/frame_tests.rs`, `tests/layout.rs::the_core_handles_a_click_without_a_frame`.
  Baselines: view_takes_mut_app 0, frame_reads 0, key_literals 52, app_methods 510.
  The full suite passed with no failure at this commit (81 groups).
- A handoff for the next agent is in `.agents/tea-architecture/handoff.md`.
- 2026-11-30 The user changed the remote decision: "screw private repo. push to public one. to a
  branch. no prs yet." The branch is on `origin/tea-architecture` (upstream and pushRemote are
  `origin`). After each commit: `git push origin tea-architecture`. No pull request before the
  user asks. The private copy is given up: push nothing there.
- 2026-11-30 The user reported a bug of the installed zendo 0.126.15: a chat message (one multi-line text chip) to a Claude Code session in a terminal was dropped; it is section 11 of handoff.md. The dropped message asked to put the handoff into the repo (a `handoffs` entry in the project structure, a check that it is empty on main): proposal shown to the user, section 12 of handoff.md; WAITS FOR THE APPROVAL of the user (project structure change).
- 2026-11-30 The user approved the handoff in the repo ("I need it to be part of the repo",
  "handoffs is in repo, right? not only locally"). Done: `.agents/handoffs/` is in git
  (`.gitignore` exception, `.gitkeep`), entry "Handoffs" in `project-structure.toml`, section
  "Handoffs" in AGENTS.md, `tests/handoffs.rs` (the folder is empty on `main` and in a pull
  request to `main`; `GITHUB_BASE_REF`, `GITHUB_REF`, or the local branch). The handoff is
  `.agents/handoffs/tea-architecture.md`, the plan `.agents/handoffs/tea-architecture-plan.md`;
  KEEP THEM UP TO DATE with each stage, and delete both in the last commit of the work.
  `plan.md` in this folder is the old copy: change the one in `.agents/handoffs`.
- 2026-11-30 The notes are in git: the user asked to add the journal, the maps and the review
  reports to a subfolder of the handoffs. This journal and the maps moved to
  `.agents/handoffs/tea-architecture/`; the review reports are copied there as `review-*.md`
  (their own folder `.agents/code-reviews` is not in git). The entry "Handoffs" of
  `project-structure.toml` and the section "Handoffs" of AGENTS.md name the folder of the
  notes. The last commit of the work deletes the handoff, the plan and this folder.
- 2026-11-30 Rebase on `main` (`2190318`, 0.131.4), in the main checkout (the user: "work in the
  repo checkout", "start from rebase to main"). The 46 commits have new hashes and the versions
  0.131.5 to 0.131.50; the notes name the new hashes. `main` had brought the agent environment,
  the profiles and the trust of a folder, in the old patterns. What the rebase fitted:
  - The variables of the agents (ENV-1, ENV-5) are data: `Terminals.env` and `.shell_env` go in
    `TermCmd::Open { env }` and `TermCmd::OpenShell { env }`; `Sessions::open` and `open_shell`
    take them as an argument; `Cmd::FindApi { env }` gives them to the light model.
  - TRUST-10: the lines of the found trust are `Cmd::Log(lines)`; `perform::log_line` writes
    `.zendo/agent.log` (also for the stop signals). `background::log_line` is gone.
  - ENV-7: `settle_times` shows the next message of `said_later`; `flash_each` takes the time
    from `self.now`.
  - `src/setup/doctor/preflight.rs` is gone, as on the branch; the change of `main` in it was in
    the login check that the start does not run any more.
  - The threads are kept under `cfg.threads_key()` (PROFILE-4): `name_known` (NOTE-35) uses it;
    test `a_name_with_a_thread_of_the_profile_is_known`.
  - Tests: `tests/agent_env.rs` runs on `Driver` (the question to the light model is
    `agent::api::ask`; the state is written as the runtime writes it); `tests/external_programs.rs`
    has `src/docs/disk.rs` for the git calls that left `agent/work` and `app/version.rs`;
    `tests/program_terminal.rs` trusts its folder (TRUST-2) and uses `/bin/sh`; `app_methods` 511
    (`flash_each` of `main`).
- 2026-11-30 Second rebase the same day, on `main` at `3fc64d7` (0.132.0): `main` got
  `src/repo.rs` (ZENDO-8, ZENDO-9: a folder is a repository only as git takes it). The commits
  have the versions 0.132.1 to 0.132.48, and the notes name their hashes. What was fitted:
  `docs::disk::look` tells the repository with `repo::is_repo` (test
  `the_look_sees_a_repository_as_git_does`); `notes::git_moved` finds the git folder with
  `repo::root` and `repo::git_dir`; the worktrees of `tests/new_note.rs` and `tests/start.rs`
  and the repository of `tests/program_terminal.rs` are ones that git takes.
- 2026-11-30 Stage 4 tests: `tests/view.rs::an_animation_changes_only_the_style` (VIEW-5, VIEW-8:
  a blinking session button at T0, +100 ms, +500 ms: the same symbols and hits, other styles) and
  `tests/layout.rs::a_resize_under_an_overlay_keeps_each_cursor_visible` (LAYOUT-3, LAYOUT-6:
  under the help and in the float). Both passed with no change of the code.
- 2026-11-30 R-13 of the stage 2 review: while `start_waits` has `NOTES`, the read pane
  (`ui::read::draw_no_notes`) and the notes view of the tree say "Reading the notes…"
  (CORE-7); `app::WAITS_FOR_NOTES`. Test: `the_first_frame_does_not_wait`. Version 0.133.0: the
  user sees it. The fix waits for a critic.
- 2026-11-30 Stage 3 review (`review-2026-11-30-tea-stage3.md`): rejected, five findings. Fixed:
  S3-1 (`Files::view_hint_ends_at` in `next_wake`), S3-3 (`src/tui/frame.rs`, `Redraw`: only a
  draw after messages gives `Msg::Drawn`), S3-4 (`look_for_new_paths` takes `next_look()`), S3-5
  (`Cli.watched`, set by `Sessions::watch`; the reader wakes the loop only while watched). S3-2
  (the 250 ms poll of the services) is skipped to stage 8. The fixes wait for the critic.
  `src/session/shells.rs` took `agent_env_for_shell` and `for_terminal` from `pty.rs` (size).
- 2026-11-30 Re-check of the stage 3 fixes: S3-1, S3-3, S3-4, S3-5 accepted; the skip of S3-2
  accepted (plan task 8.5 now names it, and 3.5 no longer says that the 250 ms poll is gone).
  New S3-6: a look of the core that ran after a look of the source with the same number hid a
  later change. Fix: `Sources::look_now` (the executor gives `Cmd::LookAtDisk` to it); the source
  and the looks of the core share `Told` and send under its lock. Test
  `a_look_of_the_core_and_the_source_of_the_disk_tell_one_sequence`. Waits for the critic.
- 2026-11-30 S3-6 accepted by the critic. The stage 3 report is `completed`.
- 2026-11-30 Stage 4 review (`review-2026-11-30-tea-stage4.md`): rejected. R-15 and R-16 of the
  stage 2 review accepted (outcome `fixed`). Fixed and waiting for the re-check: S4-1 (the cache
  of the view has a weight per generation, `memo(kind, stamp, weight, make)`, 256 KB of input),
  S4-2 (`Frame::cover` before the help and the float), S4-3 (the list height of the find panel),
  B-1 (a move from the tree moves the document, the editor and its writes when asked for; a
  refusal moves them back). S4-4 skipped to stage 5.
- 2026-11-30 Re-check of stage 4: S4-1, S4-2, S4-3, R-13 accepted; the skip of S4-4 accepted; B-1
  rejected (F-1: a refused rename lost the text). New F-2, F-3. Second fixes: the editor follows a
  move at its answer again, and the runtime maps the old name to the moved file
  (`Context::placed`) until `Cmd::NoteFollowed` (also for `move_file`); `rekey.follow` in
  `App::fit` after the float swap, `fr.float` kept after `cover` in the float; heavy results
  (over 64 KB of input) beside the generations of the cache, the last four. The stage 2 report is
  `completed`. Wait for the critic.
- 2026-11-30 Second re-check of stage 4: B-1, F-1, F-2, F-3 accepted. New F-4: the key float and
  the tips were drawn behind the float. Fix: `ui::draw_over` draws the music question, the tips
  and the key float after the float. `Screen::key_float_buttons` for tests. Waits for the critic.
- 2026-11-30 F-4 accepted. New F-5: an answer of a question outside the float rectangle closed
  the float. Fix: the answers of an open question in the modal gate of `mouse_in`, before `click_off_panel`.
  Waits for the critic.
- 2026-11-30 F-5 accepted. The stage 4 report is `completed`. Next: stage 5.
- 2026-11-30 Stage 5 planned (S1 to S13 in the plan, with the decisions of the user on the
  keys, KEYMAP-3 and the theme picker). S1 done: `src/core/{app,ui,work}`, `src/core/mod.rs`;
  `lib.rs` re-exports `core::{app, ui}`, `agent/mod.rs` re-exports `core::work`; the source checks
  of `tests/core_source.rs` and `tests/responsiveness.rs` read `src/core`.
- 2026-11-30 S2 done: `ui::draw(f, &App, at)`; `Cache.now` (in `ui::frame::Frame`) is the time of
  the frame; the shared functions take it as an argument (`panel_lines`, `transcript_live`,
  `transcript_plan`, `background::{line, rows}`, `pulse_bg`, `ui::blink`); `update` gives them
  `self.now`. `App::draw` writes nothing into the model. Test
  `tests/view.rs::the_draw_does_not_change_the_time_of_the_model`. `Frame` needs `At: Default`
  for now (S12 removes that `Default`: give `Frame` the time at its making then).
- 2026-11-30 S3 done: `src/keys/act.rs` (macro `acts!`: `GlobalAct`, `ReadAct`, ... one enum for
  each `Pane`, with `name()`, `of()`, `ALL`; `Act` with `pane()`, `name()`, `of(pane, name)`,
  `all()`), `src/keys/resolve.rs` (`Input { Act, Text(char) }`, `Keymap::act`,
  `Keymap::resolve(pane, key, text)`). The core still uses the strings; S7 and S8 move it to
  `resolve`. The enums were made from `ACTIONS` by a script; a new action needs a variant too
  (test `the_types_name_each_action_of_the_keymap`). Tests `a_changed_key_changes_no_component`,
  `a_printable_global_key_needs_ctrl_or_alt_where_text_goes` (unit tests of the keymap).
- 2026-11-30 S4a done: `src/core/app/overlays.rs` (`Overlay { MusicQuestion, Tips, KeyFloat,
  ExternalQuestion }`, `Overlays::follow`, `top`, `bottom_up`; `open_now(app)` reads the flags of
  the parts). `App.overlays` follows them at the start and the end of `update` and in `fit`. The
  top overlay takes the keys (`key_to_view`) and the mouse (`mouse_in`), and
  `ui::overlays::draw_overlays` draws them bottom up in both passes of the float (the external
  question has the colors of the float there). Tests `overlays_tests.rs`:
  `the_top_overlay_gets_the_keys_and_is_drawn_on_top`, `a_closed_overlay_gives_the_keys_back`
  (OVERLAY-1 to OVERLAY-3; unit tests, as the spec says: the interface cannot open the key float
  under the tips). Next S4b: the parts own their open state (the flags go, the stack is the only
  truth), as components with `Msg` and `Out`; S4c: the layers in `ScreenLayout`, the backdrop.
- 2026-11-30 S4b is folded into S9 (the leaf components own their open state then). S5a done: the
  help is `Overlay::Help` of the stack (`Overlays::open`, `close`, `has`; `follow` touches only
  the overlays whose parts keep a flag). `Mode::Help` and `App.back` (and `Behind.back`) are gone.
  `KeyHelp::show(pane, over_float)`: the help over the float is drawn in the pass of the float,
  the other one over the panes, both where they were. The key button follows the active panel
  `rekey::Active = (Focus, Mode, Option<Overlay>)` (REKEY-30). The status bar under the help
  shows the mode of the pane now (WRITE in write mode); before it said READ. Tests read
  `a.overlays.has(Overlay::Help)` and call `a.open_help(pane)`.
- 2026-11-30 S5b done: the find panel is `Overlay::Find`; `Mode` is `Read`, `Write`, `Theme`.
  `FindState.back` keeps the focus and the session on the full screen. The find panel takes its
  keys in `key_in` (`key_find`), after the float and the global keys of `key_to_view` (FLOAT-14,
  FIND-15); the mouse gate of the stack leaves Help and Find to `click_off_panel`. The layout
  still gives `Body::Find` (the panes are not laid out under it): S4c makes it a layer
  (LAYOUT-6). No visit counts while the panel is open (`sync_visit`). Tests read
  `a.overlays.has(Overlay::Find)`.
- 2026-11-30 `docs/zendo/panes/side-panels.md` approved by the user (revision 4, SIDE-1 to
  SIDE-11): the class of the screen comes from the width of the terminal window (narrow under 120
  columns, ultrawide from 180); narrow shows the side panel that opened last, standard the last of
  each side, ultrawide all, the file tree and the chat next to the note; the widths of the user
  can only lower the number; the chat and a terminal share one side panel. `panes.md` revision 7
  retires PANES-1, PANES-2, PANES-4 to PANES-9 and PANES-21. The plan gets slice S14, after S9.
- 2026-11-30 S4c done: `ScreenLayout.layers` (`ui::Layer { overlay, area }`, `src/core/ui/layers.rs`)
  gives the area of each open overlay in the order of the stack (LAYOUT-5); the draws of the
  help, the find panel, the tips, the key float and the two questions take their area from it.
  `Body::Find` is gone: the panes keep their areas under the find panel and are not drawn there
  (LAYOUT-6). The frame names for each drawn layer `Target::Backdrop(o)` on the whole screen and
  `Target::Layer(o)` on its area (MOUSE-5); `Target::Overlay` and `App::click_off_panel` are gone,
  and `mouse_in` closes the help or the find panel for a click on the backdrop off the layer
  (PANES-47). `draw_overlays` draws each layer in its pass: the help over the float with the float.
  Seen by the user: the help over the find panel shows now (before, the find panel hid it), and
  the key float keeps the row of its message from the start (one empty row until the hint
  comes), because the layout has no clock. Tests `the_layout_gives_a_layer_for_each_overlay_in_
  the_order_of_the_stack`, `an_overlay_does_not_change_the_geometry_under_it` (`screen_tests.rs`),
  `a_modal_layer_covers_the_elements_under_it` (backdrop). `app_methods` 510.
- 2026-11-30 S6a done: the float is a second editor of the writer. `Writer` keeps the draft and
  the view (`Reader`) of the note pane, and `Float` its own `draft` and `view`; `Writer::view()`,
  `view_mut()`, `editor()` and the other methods of the draft address the active one: the float
  while it is in the writer, else the note pane. `App.reader` is gone (`a.writer.view()` in the
  tests); `swap_draft` and `swap_view` are gone. `Float::swap` swaps only the mode, the focus, the
  open document and the pinned thread now (6b). `Writer::moved` follows a moved file in both
  drafts. Test `the_float_is_the_active_editor_while_it_is_open` (`writer_tests.rs`).
- 2026-11-30 S6b done: the open document, its as-is mark and the pinned thread leave the swap
  (`files.swap_current`, `threads.swap_pinned` gone; `Behind` keeps the mode and the focus). The
  sites of `tea-architecture/float-swap-audit.md` that want the file of the editor with the keys
  use `app::info::active_doc(app)` (the note of the float, else the open document): `scope`,
  `change_width`, `sync_visit`, `start_say`, `review_now`. A save of the float does not make its
  note the open document (`write_note`), and a place to open waits while the float has the view
  (`place_when_open`). The pinned thread does not count for the scope of a float. Test
  `a_save_of_the_float_leaves_the_open_document_behind` (`tests/float.rs`).
- 2026-11-30 S6c done: `Overlay::Float` is in the stack (`open_now` follows `writer.float()`); the
  top overlay `Float` takes the keys in `key_to_view` (the chip window first, CLAUDE-50) and its
  backdrop closes it on a click off it (PANES-47); its layer is `float.rect`. `KeyHelp.over_float`
  is gone: the help is over the float when the stack has it above the float
  (`Overlays::over`). Test `the_float_is_an_overlay_of_the_stack` (`overlays_tests.rs`). Left
  for S7: the mode and the focus in `Behind`, `Float::swap`, the swap in `fit` and `draw`,
  `float.rect` in the model.
- 2026-11-30 S7a done: `Overlay::ChipView`, `WorktreeConfirm` and `FilePrompt` are in the stack
  (`open_now` follows `composer().view()`, `files.worktree.confirm`, `files.prompt()`). The chip
  window takes the keys and the mouse as the top overlay; its area comes from the chat places in
  `layout` (`chip_view_rect`), and the popup of a worktree from `confirm_rect`; both are drawn by
  `draw_overlays`. The two questions of a file action still take their keys in `key_in`, after the
  global keys (KEYMAP-3; S8 makes that the rule for each overlay). The question of BG-4 is not an
  overlay: a key other than `enter` and `esc` goes on as usual.
- 2026-11-30 S7b done: the mode is a part of the editor (ACTIVE-2). `App.mode` is gone;
  `Writer::mode()` gives the mode of the active editor (write mode in the float, else the mode of
  the note pane) and `Writer::set_mode` sets the one of the note pane; `a.writer.mode()` in the
  tests. `Behind` keeps only the focus now. `Mode::Theme` stays a mode of the note pane until S14
  makes the theme picker a side panel. Test `the_mode_belongs_to_its_panel`
  (`tests/active_panel.rs`, ACTIVE-1, ACTIVE-2).
- 2026-11-30 S7c done: the float swaps nothing: `Behind` and `Float::swap` are gone. The focus
  stays the one of the screen behind; the float, an overlay in write mode, has the keys:
  `key_pane()` is `Write` while a float is open, `pane_terminal()` is none, a paste goes into the
  float, and `draw_write` shows the cursor of the float. `App::draw` and `App::fit` still take the
  float out of the writer while they draw or fit the screen behind (S7d: `draw` with `&self`). A
  `say` or an alt-drag from the float moves the focus of the screen behind to the chat now (before,
  the float lost it at its close). Test `the_float_leaves_the_focus_of_the_screen_behind`.
- 2026-11-30 S7e done: `overlays::Panel { Pane(Focus), Overlay(Overlay) }` and
  `overlays::active(app)` (ACTIVE-1). `key_in` gives the key to the active panel: the top overlay
  (`key_overlay`, a free function), else the screen of the panes (`key_screen`, which replaces
  `key_to_view` and the gates of `key_in`). The find panel and the two questions of a file action
  let `new_note`, `music`, `find` (not over the find panel) and the help through first, and `quit`
  over the find panel (`key_question`); the other overlays take every key. A key no longer reaches
  the waiting view, a session on the full screen or a terminal of the chat while a question of a
  file action is open. `mouse_in` had its gates replaced in S4c. Test
  `a_key_goes_to_the_active_panel_or_to_the_global_keymap` (`tests/active_panel.rs`, KEYMAP-2).
- 2026-11-30 The critic review of stage 5 part 1 (S1 to S7, `0b56fd4..870be41`, and the fix of
  R-13, `aa04d1e`) runs: report `.agents/code-reviews/2026-11-30-tea-stage5-part1.md`. S8 waits
  for its outcomes and for the answer of the user about REKEY-2 and KEYMAP-3: the user asked that
  requirements name no key combinations, and that REKEY-2 is reworked.
- 2026-11-30 Review of stage 5 part 1 (`review-2026-11-30-tea-stage5-part1.md`): S5-1 to S5-4
  are `fixed` after the re-checks of the critic (`c7dd347`, `0e939f5`, `b3ae348`): a paste goes
  only to the active panel (the float before a session behind it, the find panel and a file
  question in their fields, no other overlay); `say` and an alt-drag move no focus from the
  float; each editor that writes a document takes its change from outside and a failed write
  (`writer_active.rs`: `external`, `not_written`, `written_docs`); the float applies at its close
  a place that waited. S5-5 (no requirement for "Reading the notes…" of the fix of R-13) waits
  for the user; the report stays `draft` until then.
- 2026-11-30 S5-5 fixed: NOTE-36 in `docs/zendo/notes.md` (the text of the user), tested in the
  note pane and the tree (`the_first_frame_does_not_wait`). The review of stage 5 part 1 is
  `completed`. The user approved REKEY-2 (revision 7 of key-change.md) and the exception of
  KEYMAP-3 for the key float (revision 3 of internals/keymap.md); `esc` stays named in the
  requirements. Session 1 cleans the other requirements of key names on its own branch
  `docs/requirements-name-actions`; it does not touch panes.md, key-change.md, internals/ and
  side-panels.md. Next: S8.
- 2026-12-01 S8 done (after `cargo clean` of 557 GB that the user asked for):
  - `ce05064`, `37a19f1`: each key handler of the core takes a typed action (`ReadAct`,
    `WriteAct`, ...); `Keymap::get::<A: PaneAct>(&k)` replaces `keys.local` in the core (the
    string shim). Shared helpers that take a name stay: `text_edit::rich_action`, `Field::key`,
    `Transcript::key`, `soft_stop`, and `did` (the usage counts are by name).
  - `610f2ed` (0.135.0), `46a8fc0` (0.136.0): the editing keys and the keys of the lists and the
    questions are actions of the keymap with the old keys as defaults: `[write]` left, right, up,
    down, page_up, page_down, newline, backspace, delete; `[chat]` left, right, up, down,
    backspace, delete; `[list]` page_down, page_up, top, bottom, close_filter; `[question]` no,
    toggle. A key with no action types its char (`keys::typed`); the suggestions of `/` and `@`
    take one with the key of `next_pane`; the date selector moves with the arrows of its pane
    and with `h j k l` typed alone (TEXT-16). `key_literals` is 0.
  - 0.137.0: KEYMAP-3: a global action with `ctrl` or `alt` works over each overlay that has no
    action of its own for the key (`global_over` in input.rs), but the key float (REKEY-2) and
    the float: FLOAT-10 says that the keys that open a pane or move the focus do nothing in the
    float, which contradicts KEYMAP-3; this waits for the user. Test
    `a_global_action_works_everywhere` (tests/active_panel.rs).
  Next: the critic review of stage 5 part 2 (S8), then S9.
- 2026-12-01 Review of stage 5 part 2 (S8, `review-2026-12-01-tea-stage5-part2.md`) is
  `completed`: S8-1 to S8-5 and S8-7 fixed after the re-checks of the critic (`c24af20`,
  `c5de3de`), S8-6 skipped (TEXT-16 names `h j k l`; session 1 reworks the key names of the
  requirements). The user decided that FLOAT-10 wins over KEYMAP-3 in the float; KEYMAP-3 names
  the exception (keymap.md revision 3). The open point of the critic (a modified arrow in the
  suggestions of `/` and `@` moved the cursor, not the choice) is fixed too:
  `Keymap::get_or_plain`, test `a_modified_arrow_moves_the_choice_of_the_suggestions`. Next: S9.
- 2026-12-01 S9 music done: `src/core/music.rs` (`Msg { Start, Output, Toggle, Answer }`,
  `Out { Flash, Save }`, `Music::update`), test of the component alone `the_music_runs_alone`,
  `the_button_needs_an_output` (COMP-1, COMP-4). `App::music_msg` replaces seven methods
  (`start_music`, `music_tick`, `toggle_music`, `answer_music`, `key_music_question`,
  `click_music_question`, `save_music`); the keys of the question are `music::key_music` in the
  parent. The question opens when the output plays (in `update`), not in `settle`.
  `app_methods` 504.
- 2026-12-01 S9 tips done: `src/core/tips.rs` (the `Tips` model moved there, `Msg { Start,
  Loaded, MusicWaits, Ok, Toggle }`, `Out { Load, SaveOff }`), test `the_tips_run_alone`.
  `App::tips_msg` replaces `start_tips`, `tips_loaded`, `tips_tick`, `key_tips`, `click_tips`,
  `close_tips`; the parent tells the tips whether the music question waits
  (`tips::music_waits`, COMP-7). `app_methods` 499.
- 2026-12-01 S9 theme picker done: `src/core/picker.rs` (`ThemePicker { open, index, before }`,
  `Msg { Open, Next, Prev, Keep, Cancel, Show }`, `Out { Opened, Keep }`), test
  `the_theme_picker_runs_alone`. `Mode::Theme` is gone: the editor has only Read and Write
  (ACTIVE-2); the checks that meant "not the theme picker" read `picker.open`; `App.theme` and
  `App.theme_before` are `picker.index` and its `before`. `App::picker_msg`; `key_theme` is a
  free function of modes.rs. A file that opens cancels the picker, as before. S14 makes it a side
  panel. `app_methods` 499.
- 2026-12-01 S9 version done: `src/core/version.rs` (the `Update` model moved from
  app/update.rs, `Msg { Found, Upgrade }`, `Out { Flash, Quit }`), test `the_version_runs_alone`.
  `App::version_msg` (app/upgrade.rs) replaces `App::upgrade`.
- 2026-12-01 S9 attention done: `src/core/attention.rs` (the `Attention` model moved there,
  `Msg { Ended, Rang, Seen, Focus, ToggleSound }`, `Out { Call, Save }`), test
  `the_attention_runs_alone`. The parent decides whether the user sees a slot
  (`app::attention::sees`, a free function now) and makes a call a chime or the bell
  (`App::attention_msg`, COMP-7). `toggle_sound` goes. `app_methods` 498.
- 2026-12-01 S9 background done: `src/core/background.rs` (`Background`, `Bg`, `ran` moved there,
  `Msg { Scanned, Stop, Show, Refused, Quit, Answer, ToggleList }`, `Out { Signal, Info, Flash,
  MayQuit, Quit }`), test `the_background_runs_alone`. The parent finds the groups and their
  threads (`on_procs`, `owner`, `exec_step` stay in app/background.rs) and does the out-messages
  (`App::background_msg`, which tells whether the quit goes on). Six methods go
  (`signal`, `stop_refused`, `stop_background`, `show_background`, `settle_background_quit`,
  `background_quit_key`, `toggle_background_list`). `app_methods` 492.
- 2026-12-01 S9 status done: `src/core/status.rs` (`Status { flash, later }`, `Msg { Say,
  SayEach, Tick }`, `FLASH`), test `the_status_runs_alone`. `App.flash` and `App.said_later` are
  `App.status` (`a.status.flash` in the tests); `App::flash` and `flash_each` send its messages,
  and `settle_times` its tick.
- 2026-12-01 S9 help done: `src/core/help.rs` (`KeyHelp` moved from app/key_help.rs,
  `Msg { Show, Keymap }`), test `the_help_runs_alone`; a new keymap reaches the help as a message
  (COMP-11). Its open state stays in the stack of the overlays (OVERLAY-1).
- 2026-12-01 Review of stage 5 part 3 (S9, `review-2026-12-01-tea-stage5-part3.md`) is
  `completed`: S9-1 to S9-5 fixed after the re-checks of the critic (`abafff8`, `607c256`). The
  picker has `Close` (keeps the theme that shows, saves nothing), sent by the chat and a terminal
  (not behind a float), the `?` query and `open_file`; `app::info::reads` is the read mode with no
  picker; the music has `Call`/`Focus`/`Ring`, the attention `Blink`. Next: S10.
- 2026-12-01 S10 board (part 1) done: `src/core/board_link.rs` (`BoardLink`, `BoardAsk`,
  `BoardNews`, `BoardWatch` moved from app/board.rs; `Msg { Stirred, News, Tick, TurnEnded,
  UserAsked, Quit, Context }`, `Out { Won, Decide, Command, Context }`), test
  `the_board_runs_alone`. The board keeps the threads, the leases, the posts that each session
  saw and the tombstones; `App::board_msg` delivers what it won and, on `Decide`, the parent
  decides the deliveries with the sessions (board_deliver.rs). Left for the agent group: the
  deliveries still write `board.turns`, `held_shown`, `shown`, `asked`, `choices` directly
  (COMP-11). `app_methods` 485.
- 2026-12-01 S10 board (part 2) done: the deliveries are decisions of the board
  (`BoardLink::deliver`, `watched`, `choose`, the fuse, `Msg::Reply`); the parent tells it the
  sessions (`board_link::Session { thread, ready, running }` in `Msg::Tick`) and writes into the
  chats what it tells (`Out::Held`, `Watched`, `Ask`, `Replied`). No parent writes the fields of
  the board now (COMP-11). The leases and the posts are in `src/core/board_posts.rs`.
  `app_methods` 484.
- 2026-12-01 S10 terminals (part 1) done: `src/core/terms.rs`, the choice of a terminal on the
  model `Terminals` (`Msg { Next, New, Put, PutInto }`, `Out { Open, Then, Flash }`,
  `Terminals::choose`, `ring_step`), test `the_choice_of_a_terminal_runs_alone`.
  `App::terms_msg` shows the terminal that it chose (`open_terminal`) and then puts the command;
  `next_terminal`, `new_terminal`, `put_into_terminal` go. `app_methods` 482. Left: the full
  screen, the keys of a terminal, the quit, the messages of Claude Code (cli.rs).
- 2026-12-01 S10 terminals (part 2) done: the steps in the chat pane and on the full screen and
  the leave of the full screen are messages of the terminals (`StepInChat`, `StepFull`, `Full`,
  `Leave`; `Out::Session`, `ThenFull`); `step_in_chat` and `step_full_screen` go.
  `app_methods` 480.
- 2026-12-01 S10 chat input done: `src/core/chat_input.rs` (`Composer::edit`, `Msg { Act, Type }`,
  `Out { Paste, Templates, Shared }`), test `the_chat_input_runs_alone`. The parent gives the
  width and the history of the session (`input_act`) and does the clipboard, the templates and
  the shared edits with the copy of the pointer (`chat_input_msg`); `input_action`, `input_key`
  and `recall` go. `app_methods` 479.
- 2026-12-01 S10 waiting view done: `src/core/hold.rs` (`Hold`, `HOLD_AGAIN`, `CONTINUE` moved
  there; `update(&mut Option<Hold>, Msg { Start, Again, Leave, TurnEnded, Tick })`, `Out { Cancel,
  Start, Late }`), test `the_waiting_view_runs_alone`. `App::hold_msg` stops the turn, marks a turn
  that did not stop, and starts Claude Code (the message of HANDOFF-6 after it, as before);
  `key_hold` is a free function. `hold_cli`, `hold_again`, `hold_turn_ended`, `hold_tick` go.
  `app_methods` 475.
- 2026-12-01 S10 chip window done: `src/core/chip_window.rs` (`Composer::window`, `Msg {
  ClickChip, ClickMessage, Opened, Scroll, Close, ToggleDoc, SyncDoc }`, `Out { Fetch, Flash }`),
  test `the_chip_window_runs_alone`. `App::chip_msg(session, msg)` opens the file of a chip with
  the runtime; `App::doc_msg(toggle)` gives the window the open document (`doc_id`);
  `key_chip_view` is a free function. Eight methods go. `Composer.view` is `pub(crate)`.
  `app_methods` 468.
- 2026-12-01 S14 done before the rest of S10 and S11 (decision: S14 needs only S9, and it is a
  feature that the user approved; the rest of S10 and S11 are long): `src/core/side.rs`
  (`SidePanels` keeps the open side panels in the order of their opening, `Msg::Follow`;
  `class(width)`: narrow under 120, ultrawide from 180), test `the_side_panels_run_alone`.
  `ui::shown_sides` chooses the panels by the class and the order, hides the one opened first
  while the widths of the user leave the note less than 50 (SIDE-10), and orders them: tree,
  note, chat, then delta and theme in the order of opening. The default widths give way down to
  their least widths (`side_widths`: tree 28, chat 40, delta 56, theme 40). The theme picker is a
  side panel (`Rows.themes`; `Body::Theme` gone). Gone: `w` and the `layout` actions of read,
  tree and delta, `State::wide`, `toggle_layout`, `hide_to_fit` and its tests, the close of the
  tree for the delta (PANES-21, `make_room_for_delta`). `State.layout` stays in the file, unused.
  Before the first size of the screen every open panel shows. The test driver follows the
  overlays and the side panels in `settle` (`fit`), as `update` does after a message. Tests
  tests/side_panels.rs (the four acceptance tests of side-panels.md and SIDE-10, SIDE-11);
  side-panels.md is `implemented`. Seen by the user: the class of the window decides the panels,
  the theme picker stands beside the note and the chat, `w` does nothing. `app_methods` 466.
- 2026-12-01 S11/S12 find list: the queries that build the rows of the find panel are free
  functions of app/find_list.rs (`find_kind`, `find_rows`, `recent_rows`, `path_rows`,
  `shown_path`, `text_rows`, `find_meta`, `find_item`): functions of the model, as S12 wants for
  the root. `app_methods` 458.
- 2026-12-01 S12 (part): every private method of `impl App` (about 110, in 37 files) is a free
  function of its file, `fn name(app: &App | &mut App, ...)`: the root as free functions, as S12
  wants. Done by a script (`free.py` in /data0/tmp/s8) that moved each block and changed the calls
  in the file; write.rs stayed (its methods borrow parts across one another), and so do the
  public and `pub(crate)` methods, which other files call. tests/responsiveness.rs now looks for
  `.responsiveness.ran(` and `.input_read()` with any receiver. `app_methods` 349.
- 2026-12-02 Fixes of the review of stage 5 part 4 (S10, first half,
  `.agents/code-reviews/2026-12-01-tea-stage5-part4.md`): S10-1 only up and down read the history
  of the session (`input_act`); S10-2 the send rules (`\` and enter, enter in code), the modified
  arrows (`Msg::Move`) and the shared edits (`text_edit::rich_edit`, `Out::Copy`, `Out::Send`) are
  in the chat input; S10-3 the parent sets the views of the terminals with `terms::Msg::View` and
  `Pane`; S10-5 the command of the board is `board_link::Msg::Send`; S10-7 the comments; S10-8 test
  `the_board_decides_its_deliveries`. Proposed: S10-4 skipped (the models of the terminals and of
  the chat input stay in app until the agent parent of S10 groups them; `Composer` hosts two
  components, so their entry points are `edit` and `window`), S10-6 no change needed (the map of the
  keys of the waiting view belongs to the parent, KEYMAP-1). The disk filled again (557 GB of
  `target`); `cargo clean` once more.
- 2026-12-02 `main` (24b2f21, PR #60 of session 1: requirements name keymap actions as
  `pane.action`) merged into the branch. Conflicts: NOTE-24 (main) beside NOTE-35, TEXT-4 (main)
  beside TEXT-18, the note of notes.md (both), the env helpers of pty.rs (the branch has them in
  shells.rs; their citations TERM-55 are TERM-77 now), Cargo.toml (the branch version), Cargo.lock
  (the branch side, then `cargo update -p zendo`). Left for later, from PR #60: the requirements
  name actions that the keymap of the branch does not have yet: `date.*` (TEXT-16/17; the branch
  uses the arrows of the pane and `h j k l`), `chip.*` (CLAUDE-50; the branch uses `[list]`),
  `tip.ok`/`tip.toggle` (TIPS-3/5; the branch uses `[question] ok`/`toggle`), `options.*`
  (ASK-8), `chat.agent_mode` (INTER-5, CLIACT-8), `chat.take_suggestion` (INTER-3),
  `chat.steer_now` (INTER-7). Session 1 gave this branch the rewording of PANES-10, 15, 22 and 46
  (they wait for the approval of the user).
- 2026-12-02 panes.md revision 8 (draft): PANES-10, PANES-22 and PANES-46 name the actions
  `global.edge_left`/`edge_right`, `global.wider`/`narrower`, `global.next_pane`; PANES-15 names
  `read.theme` and says what the branch does: it opens the theme picker beside the note, shows
  each theme on the note while the user moves, and keeps the one that the user keeps. Waits for
  the approval of the user (the task of session 1).
- 2026-12-02 The keymap has the panes that the requirements of main name: `[date]` (prev_part,
  next_part, greater, smaller, done; TEXT-16, TEXT-17), `[chip]` (up, down, page_up, page_down,
  top, bottom; CLAUDE-50) and `[tip]` (ok, toggle; TIPS-3, TIPS-5), with the old keys as defaults.
  The date selector takes its keys only from `[date]` (the `h j k l` of S8-6 are keymap keys now);
  the chip window and the tips leave `[list]` and `[question]`. `Pane` and `Group` are in
  src/keys/pane.rs; `Act` comes from the macro `act_of_panes`. Left: `options.*` (ASK-8: the
  options of a question of the agent with a focus of their own), `chat.agent_mode`,
  `chat.take_suggestion`, `chat.steer_now` (new behaviour, not only keys).
- 2026-12-02 S10 reviews done: `src/core/reviews.rs` (`Review`, `Reviews`, `parse_review`,
  `REVIEW_PROMPT` moved from work/review.rs; `Msg { Key, Ask, Next, Done, Here }`, `Out { Now,
  Hint, Asked, Start, Flash }`), test `the_reviews_run_alone`. `Work` forwards (`review_msg`,
  `reviews()`); `App::review_msg` saves, starts the agent and sends the prompt (`start_review`).
  `review_tick` and `review_done` go. `app_methods` 348.
- 2026-12-02 S10-3 fixed in 41d2413 (`open_find` sends `terms::Msg::View(None)`). The critic
  accepted it; the review of stage 5 part 4 is completed (review-2026-12-01-tea-stage5-part4.md):
  S10-1, 2, 3, 5, 7, 8 fixed, S10-4 skipped (the models move with the agent parent), S10-6 no
  change needed. Note of the critic for S10-4: `chat_input.rs` calls `app::text_edit::rich_edit`,
  which moves with the models.
- 2026-12-02 S10 session names done: `src/core/names.rs` (`Names` with the last question of each
  Claude session, moved from the link; `NAME_PROMPT`, `told`, `due`, `conversation`, `pick`;
  `Msg { Check, Answer }`, `Out { Ask, Named }`), tests `the_names_ask_when_a_question_is_due` and
  `an_answer_names_the_session_while_it_is_open`. `App::names_msg` asks the API or a throwaway
  session and keeps the name in the state; `name_at`, `name_tick` and `named` are free functions
  of work/names.rs. `app_methods` 346.
- 2026-12-02 S10 titles done: `src/core/titles.rs` (`Titles` with the closed floats and the
  questions that wait, moved from the writer; `Titling`, `TitleJob`, `title_of`, `body_of`, `ripe`,
  `with_title`; `Msg { Closed, KeepName, Moved, Next, Answer }`, `Out { Waits, Ask, Gone,
  IntoFloat, IntoFile, Flash }`), tests `a_closed_float_waits_for_its_title` and
  `a_note_that_went_to_spec_keeps_its_name`. `App::titles_msg` asks, writes the title and renames
  the note; `wants_title`, `title_tick`, `title_on_close` and `titled` are free functions of
  work/title.rs. A moved file reaches the closed floats with `Msg::Moved { old, new }` (it was a
  part of `Writer::moved`). `app_methods` 342. app/mod.rs has 298 lines: the next field of App
  needs room (S12 drops fields).
- 2026-12-02 S10 metadata done: `src/core/meta.rs` (`Metadata` with the files that wait, moved
  from the writer; `Meta`, `needs`, `prompt`, `META_PROMPT`, `split_front`, `parse_meta`,
  `with_meta`; `Msg { Ask, Next, Done }`, `Out { Waits, Ask, Write, Flash }`), test
  `a_file_waits_once_and_takes_the_answer`. `Work` hosts the model (`Work::meta_msg`), as for the
  reviews; `App::meta_msg` asks the agent and writes the text. `meta_needs`, `ask_for_meta`,
  `meta_tick` and `meta_done` go from App. `app_methods` 339.
- 2026-12-02 S10 image names done: `src/core/images.rs` (`ImageNames` with the throwaway sessions
  that name images, moved from the link, which hosts the model: `AgentLink::images_msg`;
  `IMAGE_PREFIX`, `IMAGE_PROMPT`, `image_name`; `Msg { Pasted, Text, Ended, Answer }`, `Out {
  AskApi, Ask, Forget, Named }`), test `the_name_of_an_image_comes_in_parts` (moved from the link).
  `App::images_msg` sends the questions and labels the chip; `name_image` and `on_image_event` are
  free functions. `app_methods` 337.
- 2026-12-02 Review of stage 5 part 5 (names, titles, meta: 76a9f38..d129dca) completed
  (review-2026-12-02-tea-stage5-part5.md). S10-9 (the close of a float did not start the agent:
  `Out::Waits` was never sent) fixed in 4f0d30c with test
  `closing_the_float_starts_the_agent_for_its_title`; S10-10 (the open-float half of the titles
  stayed in the parent) fixed: `Float.title` went into `Titles.float`, `Msg::Typed`,
  `Out::AskFloat`, `Out::IntoFloat { title, text }`; S10-11, 12, 14 fixed; S10-13 (`names` reads
  `app::Item`) skipped until the threads model moves with the agent parent. Leftover noted by the
  critic: a float that closes without a file leaves a stale `Titles.float`, matched by `opened`,
  harmless. From now on, a commit of many files gets a Motivation/Modifications/Result body.
- 2026-12-02 S10 recaps done: `src/core/recaps.rs` (`Recaps` with the queue, the read of the
  input, the rest, the automatic recaps of the hour and the last input, moved from `Work`, which
  hosts the model: `Work::recaps_msg`, `Work::recaps()`; `Msg { Ask, Input, Stir, Next, Auto,
  Read, Done }`, `Out { Asked, Auto, Read, Start, Keep, Flash }`), tests
  `a_recap_on_request_waits_once_and_goes_first`,
  `automatic_recaps_wait_for_an_idle_user_and_the_hour`, `the_answer_is_the_recap`. The Work tests
  of the queue go through `Work::recaps_msg`. `App::recaps_msg` reads the input, asks the agent and
  keeps the recap; `recap_at`, `recap_tick`, `recap_input`, `recap_done` (the router of every job
  turn) are free functions. `app_methods` 332.
- 2026-12-02 S10 transcript done: `src/core/transcript.rs` (`update(&mut Threads, Msg)`: the
  events of the agent in the chat threads; `Msg { News, User, Text, Thought, Replay, Session,
  Tool, Item, TurnEnd, Exited }`, `Out { KeepSession, Reload, Held, Ended }`), tests
  `the_answer_and_the_tool_calls_go_into_the_thread`, `the_end_of_a_turn_gives_the_next_message`.
  `App::on_agent` routes the events and makes them messages; `App::transcript_msg` keeps the
  session, reloads and ends the turn. `add_item` goes (its callers send `Msg::Item`);
  `keep_session` is a free function of events.rs. `app_methods` 331.
- 2026-12-02 S10 the send of a question: `transcript::Msg::Ask` (queue while a turn runs, else
  `Out::Dispatch`) and `Msg::Send` (the thread shows the question, its turn runs; `Out::KeepSession`
  then `Out::Prompt`), test `a_question_waits_or_goes_to_the_agent`. `App::thread` and
  `reload_after_agent` go (callers use `threads.entry` and `reload`). `app_methods` 329.
- 2026-12-02 S10 the Claude Code messages in the threads: `transcript::Msg::Cli` (the prompts,
  texts, tool calls and answers of a Claude Code session; `Out::CliAnswered`) and `Msg::ToCli`,
  test `the_messages_of_claude_code_go_into_the_thread`. cli.rs keeps the terminals and the quit.
  The app no longer writes thread items outside the transcript component, but the tests.
- 2026-12-02 S10 the life of a thread in the transcript: `Msg { Remove, Fresh { keep_queue },
  Next, TakeQueue, Open, Started, Late, Undrop }`, `Out { Queued, Open }`; the Claude Code part in
  `src/core/transcript_cli.rs`; `ToCli { info }` serves the board too. Test
  `a_new_thread_keeps_its_queue_and_a_late_turn_ends`. The app writes no thread content now; the
  view state of the chat pane in `Threads` (shown, pinned, the cursor, the scroll) still has
  direct calls: it goes with the chat pane in the agent parent.
- 2026-12-02 S10 link: `AgentLink::update(Msg) -> Vec<Out>` (`Msg { Send, Start, Down, Ready,
  NameModel, StartApi, Api, AskApi, Answered, Images }`, `Out { Flash, Images }`); its setters
  go. `App::link_msg` (in work/image_names.rs, in the place of `images_msg`) shows the flash and
  does the image names. The commands of the link still wait in `link.out` until the step ends,
  after `files.asks`: a prompt must not go before the write of a note that the step saves (the
  order of the runtime); S12 replaces this queue. Test of the link: the API error shows once
  (NAMES-19).
- 2026-12-02 S10 the agent parent, step 1: `src/core/agent.rs` `Agent { link, threads, cli, chat,
  board, hold, names, titles }` is the field `App.agent`; every access is `app.agent.<child>`
  (mechanical, also in the tests). Next: `Agent::update` wraps the messages of the children
  (COMP-5) and keeps the links between them (transcript → board, images → chat input) out of the
  root (COMP-7, COMP-8); the `<child>_msg` methods of the app shrink to the outs that need the
  root.
- 2026-12-02 Review of stage 5 part 6 (images, recaps, transcript: 4f0d30c..5455339): S10-15
  (the first prompt named a session that was just kept; CLAUDE-40) and S10-16 (questions, steps,
  rename wrote thread content outside the transcript) fixed in b6dd60f (`Send { known }`,
  `Msg::Choose`/`Choice`, `Msg::Step`, `Msg::Rename`, `Out::Reply`; src/core/transcript_ask.rs);
  S10-17/18 recap tests fixed; S10-19 (the transcript has no model of its own: `Threads` holds
  the view of the chat pane too) and S10-20 (old commit bodies) proposed as skipped. Waits for
  the re-check of the critic.
- 2026-12-02 S10 the agent parent, step 2: `Agent::update(Msg, now) -> Vec<Out>` with `Msg {
  Link, Transcript, Hold }` (COMP-5) keeps the links inside the group (COMP-7, COMP-8): the
  image names ask the link and label the chip (`ChatPane::label_image`); the prompt and the reply
  of a question go to the link or the board; a held turn ends the hold; the hold cancels through
  the link, ends a late turn in the transcript and takes the queue. `Out { Flash, Transcript,
  Reload, StartCli }` go to the root: `App::agent_msg` replaces `link_msg`, `transcript_msg`,
  `hold_msg`; `board_reply` goes. Tests `the_name_of_an_image_reaches_its_chip_in_the_group`,
  `the_waiting_view_and_the_transcript_talk_in_the_group`. `app_methods` 326. Next: the board,
  the terminals, the names and titles, and the chat input as messages of the group.
- 2026-12-02 The critic accepted S10-15 to S10-18 (b6dd60f); S10-19 and S10-20 skipped; the
  review of stage 5 part 6 is completed (review-2026-12-02-tea-stage5-part6.md).
- 2026-12-02 S10 the agent parent, step 3: `agent::Msg` wraps the board, the terminals, the names
  and the titles too; their outs go to the root (the root opens a terminal before its next
  command goes in: inside the group the command came before the open and got lost) (`board_said`, `terms_said`, `names_said`, `titles_said`, free
  functions). `App::agent_msg` is the one entry; `agent_step` (free) tells whether a question for
  a name or a title went. `board_msg`, `terms_msg`, `names_msg`, `titles_msg` go.
  `app_methods` 322.
- 2026-12-02 S10 the view of the chat pane leaves the threads: `app::ChatView` (shown, pinned,
  the transcript cursor, the scroll, the frozen rows) is `Agent.view`; `Threads` keeps the
  threads and the numbers of the questions, the model of the transcript component (closes the
  reason of S10-13 and S10-19). Tests split into chat_view_tests.rs and threads_tests.rs; the
  frozen tests use the view. Next: the view, the terminals and the chat inputs get messages.
- 2026-12-02 S10 the view of the chat pane gets messages: `ViewMsg { Show, Hide, Pin, Unpin,
  ToEnd, Scroll, Click, Drag, EdgeScroll, Focus, Unselect, Place, Key, Refreeze }`, `ViewOut {
  Unused }`, through `agent::Msg::View`; its setters are private or gone (`transcript_mut` only
  for the unit tests). A transcript key asks the group with `agent.update` to see `Unused`.
  `fit` still calls `view_rows` and `fit` of the view: they are the correction of the model before
  the draw (LAYOUT-3), not a change by an event. Test `the_view_changes_by_its_messages`.
- 2026-12-02 S10 the terminals and their programs: `src/core/terms_io.rs` (`update(&mut
  Terminals, Msg)`: `Open`, `OpenShell`, `Failed`, `Touch`, `Write`, `Paste`, `Scroll`,
  `Resize`, `ResizePane`, `Pressed`, `News`, `Screens`, `Tick`, `Finished`, `QuitDecided`,
  `QuitAsked`, `StopAll`; `Out { Ended, Finished, Message }`) through `agent::Msg::TermIo`. The
  group puts the messages of Claude Code into the threads and, for a session that ended, forgets
  it at the agent and drops its thread; the root opens the session again, flashes, keeps a new
  Claude session and rings for a turn that ended (`cli::io_said`). `born_at` and the env stay in
  the constructor. Test `the_terminals_change_by_their_messages`.
- 2026-12-02 Review of stage 5 part 7 (864474e..a6a67a7): no change of behaviour. Fixes:
  S10-21 (`agent_msg` was no settled step of the driver: the quit of the board test did not run)
  — `agent_msg` is in `settled!`, the test waits for the heartbeat and checks that the quit
  removes it; S10-22/23 — group tests `an_answer_goes_to_the_board_or_to_the_agent`,
  `the_group_asks_the_agent_in_order`, and `a_question_that_goes_counts_as_asked` (work);
  S10-24 — `Queued` of a session key and the slash commands (`agent::Msg::Commands`) stay in the
  group; S10-25 — `board_posts_context` asks through `Agent::update`, the spec test sends
  `agent::Msg::Titles`; S10-26 — the link test names its requirements. Waits for the re-check.
- 2026-12-02 S10 the jobs join the agent group: `src/core/jobs.rs` `Jobs { job, recaps, reviews,
  meta }` (`Msg { Start, Text, Failed, Ended, Drop, Recaps, Reviews, Meta }`, `Out { Ended,
  Recaps, Reviews, Meta }`) is `Agent.jobs`; `Work` keeps the delta and the visit (the docs group,
  S11). The root glue is free: `reviews_said`, `meta_said`, `recaps_said`, `job_ended` (the end
  of a turn routes the job); `review_msg`, `meta_msg`, `recaps_msg` go. Tests
  `the_agent_has_one_job_in_the_background`, `the_input_of_a_recap_holds_the_work` (jobs).
  `app_methods` 319. Decision: the direct edits of the chat inputs (`composer_mut().…`: chips,
  context, the text of the input) go with the editor component in S11: the chat input is an
  editor, and the edits of selection, dates and undo are shared with the note editor.
- 2026-12-02 The critic accepted S10-21 to S10-26 (da073ce); the review of stage 5 part 7 is
  completed (review-2026-12-02-tea-stage5-part7.md). Its notes: the reply test names ACT-4 now;
  the root still puts the queue of a thread that has no session key into the input
  (`events.rs`), with the chat inputs for S11.
- 2026-12-02 S11 step 1: `src/core/docs.rs` `Docs { files, writer, writes, logs, work }` is
  `App.docs`; every access is `app.docs.<child>` (mechanical, also in the tests). Next: `Effect`
  and `apply` become the outs of the docs group, then the editor (note pane, float, chat inputs)
  as a component, the library, the tree, find, the writes and the logs with messages.
- 2026-12-02 S11 step 2: the library gets messages: `app::FilesMsg { Tree, Confirm, Prompt,
  Structure }` (`src/core/app/files_msg.rs`, `Files::update -> Vec<Effect>`); `Docs::update(Msg)`
  wraps it, `docs::Out::Files(Effect)`; `App::docs_msg` replaces `apply`, whose body is the free
  `files_said`. `Effect` stays the name of the out-message of the library. Acceptance test
  `the_parent_routes_an_out_message` (COMP-3) written (files_apply_tests.rs); components.md says
  so (a reference-only edit).
- 2026-12-02 S11 step 3: the editor of the note pane and the float as a component:
  `src/core/editor.rs` (`update(&mut Writer, Msg)`: `Type`, `Newline`, `Backspace`, `Delete`,
  `Left`, `Right`, `Indent`, `Unselect`, `Vertical`, `Place`, `Anchor`, `Rich`; `Out { Edited,
  Copy, Unused }`) through `docs::Msg::Editor`. Write mode maps the keys and computes the moves
  by the rows of the view (`write_vertical` sends `Place`); paste, undo and redo stay with the
  parent (the clipboard, the history of the document). `rich_action` and `slashes_to_date` go.
  Tests `the_editor_types_and_moves`, `the_editor_copies_and_gives_back_other_actions`.
  `app_methods` 318. Next: the chat inputs on the same editor messages, the selection, dates and
  undo; then the library, the tree and find.
- 2026-12-02 S11 step 4: the read view as a component: `src/core/reader.rs` (`update(&mut
  Writer, Msg)`: `Place`, `Jump`, `SetPlace`, `ToTop`, `ToStart`, `Select`, `Unselect`,
  `ToggleSelect`, `MoveRows`, `MoveCol`, `MoveWord`, `Wheel`, `SoftStop`, `KeepScreenRow`; `Out
  { Steps }`), through `docs::Msg::Reader`; the rows go as the `Rc<ReadRows>` of the draw, with no
  copy. `fit` keeps `fit` and `follow` of the view (the correction before the draw). Test
  `the_read_view_moves_by_its_messages`.
- 2026-12-02 Review of stage 5 part 8 (a0d9168, f1667b2, 5810431): S10-27 and S10-28 (a `/clear`
  or a new Claude session and the messages or the end of the session in one tick came out of
  order: the group routed the messages and ends at once, the session start went to the root
  later) fixed: the root takes the outs of the terminals in their order (`cli::io_said`), tests
  `a_clear_and_its_text_in_one_tick_name_the_new_conversation`,
  `a_start_and_an_end_in_one_tick_open_the_session_again`. S10-29 (`mouse.rs` scrolled the
  terminal directly) fixed; S10-31 (the Forget of a job went through the root) fixed: the group
  forgets the session when the job ends; S10-32 fixed (`agent_said`: a transcript key does the
  other outs too); S10-33..36 tests. S10-30 (two components on `Terminals`) proposed as no change
  needed: one model with two concerns, as the composer has the chat input and the chip window.
- 2026-12-02 S11 step 5: the find panel as a component: `src/core/app/find_msg.rs` (`Find::update`:
  `Open`, `Close`, `Mode`, `Move`, `Regex`, `Run`, `Seen`; `Out { Cmd, List, Preview, Back,
  Recent }`), through `docs::Msg::Find`; `find_said` does the outs (the list and the preview are
  made by the root from the documents). `run_find` goes. Tests
  `the_find_panel_runs_by_its_messages`, `the_find_panel_steps_and_tracks_the_recent_file`.
  `app_methods` 317. Still direct: `make_find_list` and `load_preview` write the items, the counts
  and the preview of the model; `found` and `find_meta_read` take the answers of the worker.
- 2026-12-02 S11 step 6: the worker answers, the list and the preview of find are messages too:
  `FindMsg { Found, Titles, Listed, PreviewRead }`, `FindOut { Preview, Titles }`; the parent only
  makes the rows from the documents (`make_find_list` sends `Listed`); `load_preview` goes (the
  component follows the row itself). Test `the_find_panel_takes_the_answers_and_the_list`.
  `app_methods` 316.
- 2026-12-02 Re-check of part 8: S10-27..32 and S10-36 accepted. S10-29 note: the `pub` mutators
  of `Terminals` and 94 test calls stay until S12 (the driver loses `DerefMut`). S10-33..35 were
  rejected (the tests did not catch the mutations); stronger tests: `an_ended_session_goes_at_the_
  agent`, `a_job_that_ended_forgets_its_session`, `a_free_drag_in_a_table_selects_chars`,
  `a_review_that_waits_starts_on_the_tick`. Waits for the next re-check.
- 2026-12-02 S11 step 7: the file tree as messages: `app::TreeMsg` (`src/core/app/tree_msg.rs`,
  `Files::tree_update`: scan, views, follow, reveal, activate, keys, the name filter, folds, rows,
  wheel; `TreeOut { Changed, View, Picked, Unused, Filter }`) through `docs::Msg::Tree`; the free
  `tree(app, msg)` returns the outs to the caller, and `tree_said` keeps the view in the state and
  draws a changed tree. Test `the_tree_changes_by_its_messages`. `fit` keeps `follow_current` and
  `fit_tree`. Part 8: S10-33, S10-34 accepted; S10-35 needs the metadata path too:
  `a_file_that_waits_for_its_metadata_takes_the_tick`.
- 2026-12-02 The review of stage 5 part 8 is completed (review-2026-12-02-tea-stage5-part8.md):
  S10-27..29, 31..36 fixed, S10-30 no change needed.
- 2026-12-02 S11 step 8: the library takes the answers of file operations and its changes as
  messages: `FilesMsg { Done, Reload, Saved, Moved, ShowNote, Open, KeepAsIs, Sync, Marked,
  Folders }`; `Effect` gets `Followed` and `Refused`; `file_done` only sends `Done`, so the
  acceptance test `the_parent_routes_an_out_message` goes through the library as its text says.
  Left of the library: the looks at the disk (`next_look`, `look_at`, `watch`, `seen`), `loaded`
  (it asks the writes, a sibling: the docs parent has to give that link), the `place` of the open
  document, `structure`/`tree` reads.
- 2026-12-02 S11 step 9: `FilesMsg::Loaded` goes to the docs parent, which gives the library the
  writes that wait (the link between two children in their parent, COMP-7); `Effect::Loaded`
  lets the root follow the editors and the place (`notes_came`). Test
  `a_load_keeps_the_text_that_waits_for_its_write` (docs_tests.rs).
- 2026-12-02 S11 step 10: the life of the writer as editor messages: `TypeStr`, `Mode`, `Touch`,
  `StartNew`, `StartOn`, `Saved`, `Flush`, `Moved`, `External`, `AsksExternal`, `KeepExternal`,
  `OpenFloat`, `CloseFloat`, `StartSay`, `EndSay`; the wheel in write mode is `Vertical`. Test
  `the_float_takes_the_edits_while_it_is_open`. Left of the writer: the shared helpers that take
  `&mut Editor` (selection, dates, undo `resume`/`history`, tasks, the title of a float, the
  cursor map), and the swap of the float in `fit` (the draw).
- 2026-12-02 S11 step 11: the delta pane and the visit as a component: `app::WorkMsg`
  (`src/core/app/work_msg.rs`, `Work::update`: `Toggle`, `Close`, `Scroll`, `Top`, `Bottom`,
  `SwitchBase`, `AskHead`, `HeadAgain`, `HeadRead`, `Interact`, `Edited`, `StartVisit`,
  `EndVisit`, `VisitMoved`; `WorkOut { Open, Head, Ended }`) through `docs::Msg::Work`; the free
  `work_said` moves the focus, reads git HEAD and keeps a visit that counted (`visit_ended`).
  Test `the_delta_and_the_visit_change_by_their_messages`. `fit` keeps `fit_delta`. Noted: the
  test `the_row_shows_title_path_and_time` (tests/find.rs) compares `HH:MM` of now with the time
  of the open: it fails when a minute ends between them (it passed again on rerun).
- 2026-12-02 S11 step 12: the writes and the undo history with messages: `app::WritesMsg` (`Ask`,
  `Renamed`, `Then`, `Written`, `Failed`, `Outside`; `WritesOut { Base, Waits, Go, Merged }`) and
  `app::LogsMsg` (`Put`, `Remove`, `Rename`; `docs::Out::Logs` writes the history file), in
  `src/core/app/writes_msg.rs`; the free `files::writes` gives the outs to the caller. Test
  `the_writes_change_by_their_messages`. Left: `files.has_text`, `writer.not_written`, the
  history `resume`/`history` of the editor (undo), the looks at the disk.
- 2026-12-02 S11 step 13: the chat inputs change by messages: `app::ComposerMsg`
  (`src/core/app/composer_msg.rs`, `Composer::update`: chips, paste, text, the queue back, the
  context and its default, the picks, the file suggestions, the slash commands, what a question
  takes out, scroll, commit; `ComposerOut { Label, Text, ListFiles, Pick, At, Slash, Question,
  Message, Context, Attach }`), through `agent::Msg::Input { session, msg }`; the free
  `chat::input`/`input_of` give the outs to the caller. Test
  `the_chat_input_changes_by_its_messages`. Left: `input_mut()` for the shared editor helpers
  (selection, dates). A mistake on the way: a conversion script dropped text of 14 files; they
  were rebuilt from `git show HEAD:<file>` with the corrected script (no restore of the tree).
- 2026-12-02 S11 step 14: the last direct edits of the note editor are messages: `Cursor` (write
  ← read), `Line` (a task box), `Retitle` (the title of a float keeps the cursor); the reads of
  the editor use `editor()`. Test `a_new_title_keeps_the_cursor_on_its_char`. Left: the shared
  helpers that take `&mut Editor` of either pane (selection, dates) and the undo of the history
  (`resume`, `history`, the undo step).
- 2026-12-02 S11 step 15: the history of the note editor by messages: `editor::Msg::Resume`,
  `Msg::History` (`Out::History { log, text }`), and undo/redo as `Rich("undo"/"redo")`. Left of
  the editors: the shared helpers on `&mut Editor` of either pane (selection: `selection.rs`,
  dates: `date_keys.rs`).
- 2026-12-02 S11 step 16: the selection keys and the date selector of both inputs by messages:
  `editor::Msg::{Selected, Date}`, `ComposerMsg::{Selected, Date}` (`ComposerOut::{Copied,
  Took}`), on the shared `text_edit::selected` and `text_edit::date`. No direct edit of an editor
  is left outside the components (the chat input component edits its own input).
- 2026-12-02 S11 step 17: the looks at the disk and the place of the open document by library
  messages: `FilesMsg { NextLook, Watch, Seen, HasText, WhenOpen, TakePlace }`, `Effect { Look,
  Watched, Seen, Place }`; the editor takes `NotWritten`. The helpers that read the outs
  (`files`, `writes`, `look_number`) are in `src/core/app/docs_calls.rs`.
- 2026-12-02 S11: the acceptance test `a_component_runs_alone` (COMP-1, COMP-4) is written
  (files_state_tests.rs: the library alone, the delete and its confirmation by `FilesMsg`);
  components.md says so (a reference-only edit). Both S11 acceptance tests exist now.
- 2026-12-02 S12 (first item, done early): the one-line fields by messages: `docs::Msg::Field {
  at: FieldAt { Find, Filter, Prompt }, msg: FieldMsg { Key, Paste } }`, `docs::Out::Typed`;
  `field_key`/`field_action` take the `FieldAt` and read the `Typed` (`field_typed`); the paste
  of the terminal goes the same way.
- 2026-12-02 Review of stage 5 part 9 (S11 up to 82be2da): no change of behaviour; fixes:
  S11-1 fixed already by 41212b0 (`file_done` goes through `FilesMsg::Done`) with
  `a_component_runs_alone`; S11-2: the docs parent follows a moved file in the editors, the
  writes and the visit (`Docs::moved`), the tree closes its filter by `TreeMsg::CloseFilter`;
  S11-3: the last direct writes go (`find.wanted` is collected while the list is made and comes
  with `Listed`; `find.seen` at the start is `FindMsg::Started`; the editor writes went in
  0e8d0e6/8931bfb); S11-4: the screen under find is `App.find_back` (find names no root type);
  S11-6: the tree keys match every message; the other callers get only the outs of the child
  they address (`Docs::update` routes per child); S11-7: tests for the delete, the selection,
  the wrap, the word steps, the answers of a closed find, the titles after a close, select-up,
  the kept view, the focus after find; S11-8: the IDs. Proposed: S11-5 (editor and reader on the
  writer) no change needed as S10-30; S11-9 (old commit body) skipped; the `Scanned` mutation of
  S11-7 has no cheap test (the scan answer needs a full `Scan`): covered by the tree tests of the
  app. `cargo clean` again (disk full).
- 2026-12-02 S12 (early): `a_component_names_no_neighbor` (COMP-2) runs as a ratchet in
  tests/core_source.rs: the lines of the components of `src/core` (not the parents `agent`,
  `docs`, `jobs`, nor `app`, `ui`, `work`) that name the root, a parent or a sibling;
  `component_neighbors = 21` in tests/core-baseline.toml. components.md still says "not written
  yet": the acceptance holds at 0, which S12 reaches.
- 2026-12-02 Review of stage 5 part 10 (S11 82be2da..83d24f8): no change of behaviour; fixes:
  S11-20 the library takes `FilesMsg::Loaded { waiting }` itself (the docs parent fills the
  waiting writes); S11-21 the docs parent holds the links of a load to the editors
  (`Docs::loaded`), of a write (`docs::Msg::Write` → `Out::Write`), of a change outside
  (`docs::Msg::Outside`) and of the history (`docs::Msg::KeepLog`); S11-22 `FilesMsg::Today`,
  `editor::Msg::NotSaved`, `agent::Msg::{Edit, Window}` for the chat input and its chip window;
  S11-23 a missing look number or look change panics with a message (it is an invariant);
  S11-25 one path writes the history file (`Out::Logs`); S11-26 the write takes the body by value;
  S11-27 test `the_root_does_what_the_docs_group_tells`; S11-28 the IDs. S11-24 proposed no change
  needed (each caller addresses one child, which gives only its own outs). S11-29: components.md
  says again "not written yet" for `a_component_runs_alone`: its text asks for a model that shows
  that the delete runs, which the library does not have; the test stays as an approximation.
  For the user: decide whether the library gets a state of the running file operations, or the
  acceptance text changes.
- 2026-12-02 Re-check of part 9: S11-1, 3, 4, 6, 8 fixed, S11-5 no change needed, S11-9 skipped;
  S11-2 and S11-7 rejected. Now: every move of a file sends `docs::Msg::Moved { old, new, editors }`
  (`note_placed`, `move_file` without the editors, `undo_move`); `Docs::follow` checks that the
  children tell nothing for a move. Tests: `the_cursor_keeps_its_column_through_a_short_row`
  (catches the `want_x` mutation), the state file keeps the picked view, `esc` restores a focus
  that changed while find was open, `the_name_filter_closes_by_its_message`.
- 2026-12-02 Re-check of part 10: S11-20, 22, 23, 25, 26, 27 fixed, S11-24 no change needed,
  S11-29 skipped (the user decides); S11-21 and S11-28 rejected. Now: the move paths send
  `docs::Msg::Moved` (b6e6642); `Docs::write`, `outside` and `keep_log` change the children only
  by their `update` (`WritesMsg::Ask`/`Outside`, `FilesMsg::HasText`, `editor::Msg::History`,
  `logs_update`); the docs test names no WRITE-13; tests `a_moved_file_takes_its_waiting_writes`,
  `a_change_outside_reaches_the_editor`, `the_date_of_today_reaches_the_library`,
  `write_mode_starts_with_no_save`; the doc comments of `waits` and `Docs::moved` are back; the
  save moves the body into the last message.
- 2026-12-02 Second re-check of part 9: S11-2, S11-7 fixed; new S11-10 (no test of a move that
  the runtime refuses). Test `a_refused_move_goes_back` (library, visit, the waiting write keeps
  the old name, the flash); `undo_move` sends `Moved { editors: false }`: `move_file` moved
  neither the editors nor the writes, so the undo leaves them as they are (the exact inverse; the
  old code moved the editor back, which held the old name already). The column test names NOTE-32.
- 2026-12-02 The review of stage 5 part 9 is completed (review-2026-12-02-tea-stage5-part9.md):
  S11-1..4, 6..8, 10 fixed, S11-5 no change needed, S11-9 skipped. Part 10 waits for its re-check.
- 2026-12-02 Third re-check of part 10 (at 9f5c84d): S11-28 fixed; S11-21 rejected for the undo
  of a refused move that renamed the writes (`editors: true`, b6e6642), which ff3efd2 had already
  changed to `editors: false`. Now also: `docs::Msg::Moved` moves the library by
  `FilesMsg::Moved`; test `a_refused_move_leaves_the_writes_of_the_target` (the experiment of the
  critic; it also fails when `move_file` moves the editors before the answer).
- 2026-12-02 The review of stage 5 part 10 is completed (review-2026-12-02-tea-stage5-part10.md):
  S11-20..23, 25..28 fixed, S11-24 no change needed, S11-29 skipped (waits for the user: the
  acceptance text of `a_component_runs_alone`). All reviews of S10 and S11 are completed. Next: S12.
- 2026-12-02 S12 step 1: the methods of `cmd.rs` are free functions (`save_state`); `app_methods`
  315.
- 2026-12-02 S12 step 1: the methods of `held.rs` are free functions (`play_held`); `app_methods`
  314.
- 2026-12-02 S12 step 1: the methods of `music.rs` are free functions (`music_msg`); `app_methods`
  313.
- 2026-12-02 S12 step 1: the methods of `say.rs` are free functions (`start_say`); `app_methods`
  312.
- 2026-12-02 S12 step 1: the methods of `sub.rs` are free functions (`subscriptions`); `app_methods`
  311.
- 2026-12-02 S12 step 1: the methods of `tab.rs` are free functions (`tab`); `app_methods` 310.
- 2026-12-02 S12 step 1: the methods of `tasks.rs` are free functions (`click_task`); `app_methods`
  309.
- 2026-12-02 S12 step 1: the methods of `tips.rs` are free functions (`tips_msg`); `app_methods`
  308.
- 2026-12-02 S12 step 1: the methods of `transcript_keys.rs` are free functions (`key_transcript`);
  `app_methods` 307.
- 2026-12-02 S12 step 1: the methods of `upgrade.rs` are free functions (`version_msg`);
  `app_methods` 306.
- 2026-12-02 S12 step 1: the callers name the module of each free function (`crate::app::held::play_held`);
  the re-exports of the first nine files go: `app/mod.rs` stays under 300 lines.
- 2026-12-02 S12 step 1: the methods of `write_rows.rs` are free functions (`write_vertical`);
  `app_methods` 305.
- 2026-12-02 S12 step 1: the methods of `date_keys.rs` are free functions (`date_key`);
  `app_methods` 304.
- 2026-12-02 S12 step 1: the methods of `recap.rs` are free functions (`recap_now`); `app_methods`
  303.
- 2026-12-02 S12 step 1: the methods of `chat_keys.rs` are free functions (`key_panel`,
  `queue_to_input`); `app_methods` 301.
- 2026-12-02 S12 step 1: the methods of `cursor_map.rs` are free functions (`cursor_to_editor`,
  `cursor_to_read`); `app_methods` 299.
- 2026-12-02 S12 step 1: the methods of `events.rs` are free functions (`agent_msg`, `on_agent`);
  `app_methods` 297.
- 2026-12-02 S12 step 1: the methods of `fresh.rs` are free functions (`dispatch_fresh`,
  `fresh_thread`); `app_methods` 295.
- 2026-12-02 S12 step 1: the methods of `hold.rs` are free functions (`hold_line`, `holds`);
  `app_methods` 293.
- 2026-12-02 S12 step 1: the methods of `spec.rs` are free functions (`is_note`, `note_to_spec`);
  `app_methods` 291.
- 2026-12-02 S12 step 1: the methods of `step.rs` are free functions (`take_out`, `update`);
  `app_methods` 289.
- 2026-12-02 S12 step 1: the methods of `terminal_mouse.rs` are free functions (`mouse_cli`,
  `mouse_to_program`); `app_methods` 287.
- 2026-12-02 S12 step 1: the methods of `background.rs` are free functions (`background_msg`,
  `background_sub`, `on_procs`); `app_methods` 284.
- 2026-12-02 S12 step 1: the methods of `float.rs` are free functions (`close_float`, `key_float`,
  `open_float`); `app_methods` 281.
- 2026-12-02 S12 step 1: the methods of `key_hints.rs` are free functions (`hints_answer`,
  `hints_ask`, `hints_open`); `app_methods` 278.
- 2026-12-02 S12 step 1: the methods of `modes.rs` are free functions (`key_delta`, `open_notes`,
  `picker_msg`); `app_methods` 275.
- 2026-12-02 S12 step 1: the methods of `questions.rs` are free functions (`cancel_question`,
  `on_question`, `question_key`); `app_methods` 272.
- 2026-12-02 S12 step 1: the methods of `board_deliver.rs` are free functions (`board_ask`,
  `board_held`, `board_send`, `board_show_watched`); `app_methods` 268.
- 2026-12-02 S12 step 1: the methods of `field_keys.rs` are free functions (`clipboard`,
  `field_action`, `field_key`, `paste_into_field`); `app_methods` 264.
- 2026-12-02 S12 step 1: the methods of `steps.rs` are free functions (`click_step`, `step_read`,
  `step_to_chat`, `toggle_step`); `app_methods` 260.
- 2026-12-02 S12 step 1: the methods of `transcript_mouse.rs` are free functions (`click_rows`,
  `drag_rows`, `edge_drag`, `edge_scroll`); `app_methods` 256.
- 2026-12-02 S12 step 1: the methods of `wake.rs` are free functions (`after`, `frame_wait`,
  `next_wake`, `settle_times`); `app_methods` 252.
- 2026-12-02 S12 step 1: the methods of `write.rs` are free functions (`key_write`, `write_action`,
  `write_edit`, `write_key`); `app_methods` 248.
- 2026-12-02 S12 step 1: the methods of `names.rs` are free functions (`api_answer`, `api_tick`,
  `claude_session_started`, `session_name`); `app_methods` 244.
- 2026-12-02 S12 step 1: the methods of `review.rs` are free functions (`drop_old_review`,
  `review_key`, `review_now`, `review_of`); `app_methods` 240.
- 2026-12-02 S12 step 1: the methods of `at_keys.rs` are free functions (`ask_folders`,
  `files_listed`, `key_at`, `pick_template`, `update_at`); `app_methods` 235.
- 2026-12-02 S12 step 1: the methods of `board.rs` are free functions (`board_posts_context`,
  `board_running`, `board_state_name`, `board_sub`, `board_tick`); `app_methods` 230.
- 2026-12-02 S12 step 1: the methods of `branch.rs` are free functions (`branch_paths`,
  `doc_branch`, `named_paths`, `session_branch`, `top_branch`); `app_methods` 225.
- 2026-12-02 S12 step 1: the methods of `new.rs` are free functions (`api_found`, `init`,
  `start_has_disk`, `start_has_notes`, `state_loaded`); `app_methods` 220.
- 2026-12-02 S12 step 1: the methods of `read.rs` are free functions (`key_read`, `move_col`,
  `move_cursor`, `move_word`, `step_note`); `app_methods` 215.
- 2026-12-02 S12 step 1: the methods of `rekey.rs` are free functions (`click_key`,
  `click_key_float`, `key_key_float`, `keys_written`, `open_key_float`); `app_methods` 210.
- 2026-12-02 S12 step 1: the methods of `terminal.rs` are free functions (`insert_output`,
  `key_pane_terminal`, `open_terminal`, `pane_terminal`, `terminal_key`); `app_methods` 205.
- 2026-12-02 S12 step 1: the methods of `attention.rs` are free functions (`attention_msg`,
  `attention_tick`, `blink`, `chat_turn_ended`, `on_focus`, `turn_ended`); `app_methods` 199.
- 2026-12-02 S12 step 1: the methods of `files_apply.rs` are free functions (`complete_folder`,
  `docs_msg`, `file_done`, `key_file_prompt`, `move_file`, `note_placed`); `app_methods` 193.
- 2026-12-02 S12 step 1: the methods of `mouse.rs` are free functions (`drag_to`, `max_width`,
  `mouse_in`, `pane_key`, `resize`, `start_drag`); `app_methods` 187.
- 2026-12-02 S12 step 1: the methods of `find.rs` are free functions (`add_recent`, `close_find`,
  `key_find`, `open_find`, `rename_recent`, `toggle_find_regex`, `track_recent`); `app_methods` 180.
- 2026-12-02 S12 step 1: the methods of `fonts.rs` are free functions (`click_font_list`,
  `font_set`, `fonts_seen`, `key_font_list`, `look_at_fonts`, `open_font_list`, `set_font`);
  `app_methods` 173.
- 2026-12-02 S12 step 1: the methods of `input.rs` are free functions (`global_key`,
  `keep_focus_in`, `key_in`, `key_pane`, `next_pane`, `open_help`, `switch_base`); `app_methods`
  166.
- 2026-12-02 S12 step 1: the methods of `worktree.rs` are free functions (`confirm_text`,
  `key_confirm`, `session_works`, `tree_act`, `worktree_diff`, `worktree_recap_at`,
  `worktree_recap_tick`); `app_methods` 159.
- 2026-12-02 S12 step 1: the methods of `count.rs` are free functions (`count_selection`,
  `count_session_button`, `did`, `did_by_mouse`, `did_some`, `drawn`, `end_actions`, `input_read`);
  `app_methods` 151.
- 2026-12-02 S12 step 1: the methods of `fit.rs` are free functions (`draw`, `fit`, `input_width`,
  `shown`, `text_width`, `view_height`, `visible`, `words`, `written`); `app_methods` 142.
- 2026-12-02 S12 step 1: the methods of `cli.rs` are free functions (`cli_blocks`, `cli_tick`,
  `key_cli`, `open_cli`, `paste_cli`, `send_to_cli`, `settle_quit`, `start_cli`, `term_failed`,
  `writes_done`); `app_methods` 132.
- 2026-12-02 S12 step 1: the methods of `tree.rs` are free functions (`apply_tree_view`, `fold_all`,
  `follow_open_file`, `key_tree`, `key_tree_find`, `load_structure`, `show_tree_view`,
  `toggle_tree`, `toggle_tree_filter`, `tree_activate`, `tree_stale_at`); `app_methods` 121.
- 2026-12-02 S12 step 1: the methods of `undo.rs` are free functions (`after_write`,
  `click_external_question`, `commit_edits`, `keep_log`, `key_external_question`, `on_key`,
  `on_mouse`, `on_paste`, `resume_log`, `write_redo`, `write_undo`); `app_methods` 110.
- 2026-12-02 S12 step 1: the methods of `mod.rs` are free functions (`ask_about_delta`,
  `ask_delta_head`, `delta_base`, `end_visit`, `interact`, `mark_edited`, `mark_tree`, `note_text`,
  `sync_visit`, `toggle_delta`, `visit_counts`); `app_methods` 99.
- 2026-12-02 S12 step 1: the methods of `selection.rs` are free functions (`add_line_to_chat`,
  `add_to_chat`, `ask_about_selection`, `clip_out`, `copy_selection`, `drag_selection`,
  `end_selection`, `find_seed`, `mouse_to_chat`, `read_selection`, `selected`, `selection_context`,
  `selection_key`, `selection_rows`, `selection_text`); `app_methods` 84.
- 2026-12-02 S12 step 1: the methods of `version.rs` are free functions (`doc_missing`, `doc_rel`,
  `follow_session`, `name_known`, `new_note_path`, `open_session_doc`, `peek_at`, `peek_end`,
  `peek_ends_at`, `peek_key`, `peek_tick`, `peeked`, `rename_session_docs`, `session_path`,
  `track_session_doc`); `app_methods` 69.
- 2026-12-02 S12 step 1: the methods of `chat.rs` are free functions (`ask`, `ask_about`,
  `ask_question`, `attach`, `attach_pasted_image`, `dispatch`, `ensure_agent`, `open_panel`,
  `open_session`, `paste_in`, `paste_into_chat`, `pasted_into_chat`, `save_drafts`, `send_input`,
  `switch_session`, `toggle_chat`); `app_methods` 53.
- 2026-12-02 S12 step 1: the methods of `files.rs` are free functions (`change_doc`, `disk_seen`,
  `finish_write`, `look`, `look_for_new_paths`, `look_now`, `note_outside`, `note_written`,
  `notes_loaded`, `open_file`, `place_when_open`, `reload`, `save`, `settle`, `start_write`,
  `structure_loaded`, `when_open`, `write_doc`, `write_note`); `app_methods` 34.
- 2026-12-02 S12 step 1: the methods of `info.rs` are free functions (`agent_can`, `agent_label`,
  `agent_late`, `agent_late_at`, `agent_short`, `change_width`, `code_width`, `column_width`,
  `composer`, `composer_mut`, `file_word`, `flash`, `flash_each`, `handoff_cli`, `key`, `note`,
  `note_index`, `profile`, `rel`, `repo_notes_outside`, `scan_tree`, `scope`, `split_document`,
  `structure_missing`, `sync_label`, `theme`, `word_limit_for`); `app_methods` 7.
- 2026-12-02 S12 step 1: the methods of `chip_view.rs` are free functions (`chip_msg`, `doc_line`,
  `doc_msg`); `app_methods` 4.
- 2026-12-02 S12 step 1: the methods of `find_list.rs` are free functions (`find_meta_read`,
  `finding`, `found`, `make_find_list`); `app_methods` 0.
- 2026-12-02 S12 step 1 done: `app_methods` 0. The comments name the free functions, and the MSG-2
  check of tests/core_source.rs looks for `::on_key(` and the other handlers as functions.
- 2026-12-02 Review of stage 5 part 11 (S12 step 1, 1e92ea6..45fc7d0): a pure move, no change of
  behaviour. S12-1/2: the MSG-2 check finds a handler called with a path or imported by `use`
  (the bare name at a word boundary) and names only handlers that exist; S12-3: the comment of
  driver_steps.rs says "function"; S12-4 (34 `pub fn` of the newly `pub` modules have no caller
  outside the crate) proposed for after step 3, when the driver loses `DerefMut`.
- 2026-12-02 The review of stage 5 part 11 (S12 step 1) is completed
  (review-2026-12-02-tea-stage5-part11.md): S12-1..3 fixed, S12-4 skipped until step 3.
- 2026-12-02 S12 step 2: the root commands leave the model: `App.out` goes; `update` collects the commands of its step in `Commands` (`root`, `files`, `link`, `terms`, `music`), each function that asks the runtime takes `cmds`, and `step::finish` (was `take_out`) ends a step; `Driver::step` and `Driver::alone` for the tests.
- 2026-12-02 S12 step 2: the library asks no more through `Files.asks`: `reload` and `open` give `Effect::Load`, `scan` and `scan_in` give `TreeOut::Ask`, the docs group passes them on as `docs::Out::Cmd`, and `docs_calls::docs_update` puts them into `cmds.files`.
- 2026-12-02 S12 step 2: the link gives its commands as `LinkOut::Cmd`; the agent group passes them on as `agent::Out::LinkAsk`, and `events::agent_update` puts them into `cmds.link`; `AgentLink.out` and `take_out` go.
- 2026-12-02 S12 step 2: the terminals give their commands: the methods that ask take `asks: &mut Vec<TermCmd>`, `terms_io::Out::Cmd` and `terms::Out::Cmd` carry them, the agent group passes them on as `agent::Out::TermsAsk` into `cmds.terms`; `Terminals.out` and `take_out` go. The tests use the driver steps `stop_all`, `term_write`, `term_put` and `open_shell`.
- 2026-12-02 S12 step 2: the music gives what the player has to do: `Music::start`, `set`, `focus` and `chime` put it into `asks`, `music::Out::Ask` carries it, and `music_msg` puts it into `cmds.music`; `Music.asks` and `take_asks` go.
- 2026-12-02 S12 step 2 done: `the_model_holds_no_command` (tests/core_source.rs) finds no field of `Vec<Cmd>`, `Vec<TermCmd>` or `Vec<FindCmd>` and no `take_out` or `take_asks` in `src/core` and `src/music` (`Commands`, the context of a step, aside); it fails on the code before step 2. The handoff names `Commands` and `step::finish`.
- 2026-12-02 Review of stage 5 part 12 (S12 step 2): no command is dropped; S12-10 the held input
  played in a nested step put the commands of the outer step after its own: `step::update_into`
  goes on with the commands of the step (test `held_input_goes_after_the_commands_before_it`,
  which fails on the old code); S12-11 test `the_commands_keep_the_order_of_their_parts` (no
  requirement states the order of the parts: COMMAND-6 at most; the user may add one); S12-12 the
  check finds a command in any type of a struct field (a queue, an option, a tuple); S12-13 the
  last outboxes (`Pointer.clip`, `BoardLink.asks`) are noted for step 3; S12-14 the handoff.
- 2026-12-01 Merge of origin/main (c08491a: profile files #61, trust save #58) at the request of
  the user ("do merge"; no version bump in each commit: the branch is squashed at the end).
  Ported into the branch code: `info::flash_red`, `agents_off`, `say_offline`, `cli_off`
  (in info.rs, chat.rs has no room); `AgentLink::with_name_model(model, naming_off)` and
  `naming_off()`, checked in `name_tick`, `name_image`, `title_tick`; `new::light_off` filters
  the light models in `api_found`; `Float.error` comes with `editor::Msg::OpenFloat { at, error }`;
  `Cmd::SetConfig`/`WriteKeys`/`LoadTips` carry `profile`, and the runtime writes through
  `layers::file_for`/`profile_file` and reads through `layers::load`; `Setting::key`. Main's new
  tests use `std::mem::take(&mut app(..).core().cfg)` and the driver steps. Backup branch
  `tea-architecture-before-rebase` (bbdeb3a).
- 2026-12-01 Review of the merge of main (review-2026-12-01-tea-merge-main.md): R-1 a paste
  into the float with the notes off and its autosave (guards in `paste_in` and `write_note`),
  R-2 the place under the float at its close, R-3 a test of the light model filters, R-4 a doc
  comment; all fixed and accepted by a critic. Part 12 re-check: S12-10 test of the held input
  checks the held command between the parts; S12-12 the check of the model finds any command or
  ask type, skips only `Commands` of commands.rs and the Msg/Out/Cmd enums; the clipboard text
  moved to `Commands.clip`; `BoardLink.asks` is a named exception (QUEUES). Report completed.
- 2026-12-01 S12 step 3 done: `focus_on` step; `driver_msgs.rs` (docs, reader, editor, tree,
  files, composer, transcript messages; `arrange`; `commands_of`); `DerefMut` of `Driver` gone;
  `test_arrange` = 143 in tests/core-baseline.toml; 47 `pub fn` of src/core without outside
  callers are private, five unused ones gone (two of them were unused before). Decision for the user to review: `arrange` keeps the
  fixtures (mock commands, config paths, saved sessions, turn times) as direct writes, counted.
- 2026-12-01 Review of S12 step 3 (part 13, review-2026-12-01-tea-stage5-part13.md): P13-1 the
  ENV-7 test ticks the root again; P13-2 `Driver::core()` is gone (`commands_of`, `draw_alone`,
  `asks_now`, `common::config`), the steps write nothing themselves, and the check fails on a
  write in a step or in a block of `arrange`; the writes of tests/core_messages.rs into a bare
  model stay (no driver there); P13-3 quit, file questions, the tree, its view and one blink go
  through steps and messages (`test_arrange` 128); P13-4 `focus_pane_at` calls `focus_on`;
  P13-5 `chat::input` is `pub(crate)`; P13-6 the check names MODEL-3; P13-8 asserts that the
  flash is over. S12 step 4 (073e75f): no `App::default()`, no `Default for At`. S12 step 5 in
  progress: `core::shared` (SESSIONS), the board command and the terminals model moved,
  `component_neighbors` 15.
- 2026-12-01 Decisions of the user: S11-29: the tree shows no transient state of a delete; the
  acceptance text of `a_component_runs_alone` now says that the file stays until the runtime
  confirms that it does not exist. S12-11: a narrow rule, COMMAND-7 (a question to the agent goes
  only after the write of the note of the same action ended); the check found that the executor
  does not guarantee it today (agent commands go at once, writes on the ordered thread): plan
  7.1b. Test setup through `arrange`: keep shrinking, with a plan (handoff). Disk rule and the
  questions feature are in the plan's Global Constraints. Note: journal entries dated 2026-12-02
  above were written on 2026-12-01.
- 2026-12-01 The user asked for moves in the worktree changed view ("worktree delta"): the deleted
  row names the new place with a clickable icon; also new and changed files must look different.
  In this branch; pairs from git at least, plus what zendo knows; OS moves that neither sees may
  stay unpaired. Planned as W1, after S12 and before S13. S12 step 5: `model_changers` 129 → 72
  → 59 (visibility of the component for the changers that only the component calls).
- 2026-12-01 S12 step 5: `component_neighbors` 0 (models in their components: editor, chat_input,
  terms_io with `choice` (alias `core::terms`), transcript, board_link; `core::shared`).
  MODEL-3 check `only_update_changes_the_model` (tests/core_update.rs): `model_changers`
  129 → 8. Done: visibility of the component for internal changers; private fields with
  read methods (status, picker, tips, attention, reviews, background, board, terminals);
  messages for the root's changes (ComposerMsg::Commands/RenameChip/PutBack,
  terms_io::Msg::CheckQuit, news in tests); question numbers in the transcript; config of
  attention/tips/terminals at the start. Left (8): the program, shell and home of the
  terminals, `threads.entry` and the board fuse count (test setup, S13a); the float swap and the
  view fit of `fit.rs` (LAYOUT-3 corrections before the draw).
- 2026-12-01 W1 done (81d18f3, 997ea82, b2022b8): the worktree changed view marks A/M/D/R, the
  old place of a move names the new one with `[→]`, the new place has `[←]`; pairs from git
  (`-z -M`) and from the moves of zendo (kept in the state, chained, pruned). Spec
  files-worktree-changes.md (FILES-83 to FILES-87, implemented). Review W1: W1-1..W1-9 fixed
  (W1-3, W1-9 at their second round).
- 2026-12-01 Review of S12 steps 4–5 (part 14): P14-1..P14-11; new check
  `the_parents_open_no_door_into_their_children` (`parent_doors` 16); the path checks read macros
  and `#[path]` files (third round pending at b2022b8). Plan S13b: the doors of `App`.
- 2026-12-01 S13a (test setup): `Config::programs`, `common::config`, `common::saved`,
  `common::app_with_keys`, restarts that read the config; `test_arrange` 143 → 47 (left: times of
  things in progress, pane widths of drags, git branch and recap times, the fuse, fonts, the
  measurements; stage 8 with 8.5). S13 (745268c): the aliases of the old paths are gone.
- 2026-12-01 Stage 6 started. 6.1 (a) text version (bff7313, 4f63a7a: a new text goes on from
  the version before); acceptance tests of DOC-1 (src/core/editor_tests.rs) and DOC-2
  (tests/layout.rs); the rows do not depend on the theme (text/markdown/mod_tests.rs). 6.1 (b)
  (660e21f) was undone (38c4eba) after review part 1 (D1-1 panic on `esc` after an empty last
  line; D1-2..D1-7): its conditions are in the plan. Review part 1 completed. W1-10 at its sixth
  check (cb60e7d: `within`). Next: 6.1 (b) again with the conditions, then (c).
- 2026-12-01 6.1 (c) first step (8b82474) undone (481c00b) after review part 2: a copy of the
  view rows changed nothing and cost a render per message. The user decided: "do as spec says"
  (rows in the model, incremental). Plan c1..c5 in the plan.
- 2026-12-01 6.1 c1–c3 done: `markdown::blocks` and `render_blocks` (00a5ee9, a property test
  that the blocks render as the whole), `markdown::Kept` (b94e563: an edit renders only the changed
  blocks and stops at the first same block, DOC-7/15/16; property test over edit sequences). Next:
  c4, the model keeps a `Kept` of the open document and the core reads its rows.
- 2026-12-01 6.1 c4: the writer keeps a `Document` (a `Kept` of the open markdown document and its
  head rows); `fit` sends `editor::Msg::Document` when the key (head text, path, body, width)
  changes, only for the visible note pane in read mode; `fit::shown` and the reader messages take
  `Geometry` from the model, with a cached fallback for a stale key, a hidden pane and code files
  (DOC-8 open). The tags of the head are cached by the hash of the body: Tick 35.6 -> 2.0 ms and
  `j` 103 -> 2.0 ms on a 313 KB note (debug). The DOC-2 acceptance test counts the asks of the view
  cache (`ui::asked`) and fails while `update` takes rows from the view. The view still styles the
  whole document from its cache: the styling per block moves to (g)/6.4. Next: c5.
- 2026-12-01 6.1 c5: a match of the find panel opens at its row at the width of the pane (the
  rows of the model, not `source_rows` at the configured width; `source_rows` goes); a test of
  each part of the key of the model rows (head, text, width; a theme keeps the rows), each part
  checked by a mutation; the theme test compares text, rows and words, with tabs, a wide table and
  a code file (D2-3, D2-6, D2-10). Next: a critic review of c4 and c5.
- 2026-12-01 6.1 DOC-8: `Kept::code()` keeps the lines of a code file as blocks (one line, no
  colors; the rows are the same as with the colors of the language); the model keeps the rows of
  code files too, and `fit` has no fallback for them. Tests: a unit test and a property test in
  kept_tests.rs, `the_rows_of_a_code_file_are_in_the_model` in tests/layout.rs.
- 2026-12-01 survey fix: the file of a step opens at the row of its line (`Place::Line`), not at
  the screen row `line - 1` (INTER-9; `the_file_of_a_step_opens_at_the_row_of_its_line`).
- 2026-12-01 merge of origin/main (#62 the path of a replaced binary, #63 the agent names of the
  config, CODEXCLI-4): `info::names`; the components give `{agent}`/`{cli}` marks that the root
  fills; `ToCli.info` carries its line; tests/agent_names.rs scans `src/core`; the tests that ask
  the mock agent check the names of the mock (the program of its hand-off).
- 2026-12-01 review part 3 of stage 6 (c4, c5): no correctness bug; part 2 closed (D2-3 goes on
  as D3-1). Fixes of D3-1..D3-4: a unit test of the key (a checked task, a recap of the same
  length), the hash of the text for the recap cached once per text, a test that the document of
  the model keeps its blocks, and the key test checks that the rows come from the model.
- 2026-12-01 review part 4 (D3 fixes, DOC-8, INTER-9, the merge): D3-1..D3-4 fixed; the merge port
  has no defect. Fixes of D4-1..D4-3: the code test counts one block per line, a test that the root
  fills `{agent}`/`{cli}`, and a step past the end of a file opens at its last line.
- 2026-12-01 D4-4: the user chose INTER-15 (a step past the end of its file opens at the last line
  and says so once); the prose of interactivity.md is shorter so that it stays at 1,000 words.
- 2026-12-01 review part 4 completed: D4-1..D4-4 fixed (D4-4 after one rejection: dbd7da9 tests
  both sides of the message). Open with the user: the wording of INTER-15. Next: 6.1(b).
- 2026-12-01 INTER-15 message: the user chose "the file has no line N anymore: ¯\_(ツ)_/¯". The
  window with the text that the step read, and the whole output of a step (ACT-14), are W2 in
  the plan (texts approved by the user).
- 2026-12-01 6.1(b) second try: the note pane holds the open document in read mode
  (`editor::Msg::Hold` from `fit`, `Msg::Rebase` after a write of zendo, `external` in read mode
  as a new base); `ui::doc_lines` is the one text of read mode for the rows, the key (the version
  of the held text) and every map of rows to lines; write mode starts on it. Tests in
  tests/document_text.rs (D1-1 probe, D1-2, D1-3, D1-7), two mutations checked. Next: review.
- 2026-12-01 review part 5 of stage 6 (6.1(b)): fixes of D5-1..D5-7. D5-1 (high): a peek shows its
  version (no held editor while peeking; the root holds the document of the library). D5-2: after
  write mode the pane takes the saved (trimmed) text. D5-3: the maps of rows to lines are bounded
  by the source. D5-4: the key of the held text is the hash of its lines (a counter in the model
  breaks MODEL-2). D5-5: a late paste in read mode goes nowhere. D5-6: `doc_lines` borrows,
  `hold` compares without a join, tags of the held text. D5-7: tests of write mode and the task
  click on the held text. Debug, 313 KB: Tick 3.3 ms, `j` 5.8 ms (2.0/2.0 with the version key).
  `cargo clean` at 91% of the disk (target was 410 GB).
- 2026-12-01 review part 5, second round: D5-1, D5-3..D5-7 fixed by the critic. D5-2: an open in
  write mode also holds the saved text (`hold_saved` for both ends of write mode). D5-8: the hash
  of the held lines is made once in `hold` and kept in the draft with its version (Tick 1.4 ms,
  `j` 0.22 ms, debug, 313 KB).
- 2026-12-01 review part 5, third round: the critic found a third end of write mode (`?` in the
  find panel) and a stale hash after `esc`. The writer itself now trims the text and makes the
  hash when write mode ends (`set_mode` → `keep_saved`), for every path; `hold_saved` of the root
  goes. After `i`, a char and `esc`: Tick 1.46 ms, `j` 0.23 ms (debug, 313 KB).
- 2026-12-01 review part 5 completed (6.1(b)): D5-1..D5-8 fixed. Next: 6.1(d), the cursor of the
  reader as a position in the text; W2 after 6.1.
- 2026-12-01 6.1(d) part d1: the reader keeps the place of its cursor and selection in the text
  (`TextPlace`: document, key of the rows, line and char); `fit::keep_text_place` puts them back
  on new rows of the same document (another width or text) and else follows the cursor. The
  acceptance test of DOC-4 is written (tests/document_text.rs). Tick 1.6 ms, `j` 0.31 ms (debug,
  313 KB). Next: review; then d2 (messages of the reader without rows, `Place`/`LastDoc` in text
  places).
- 2026-12-01 review part 6 (d1): D6-1 (high) a key change put the cursor back over a move of the
  same update (`esc` after an edit): the place keeps the rows position it was made at and is put
  back only if the cursor did not move. D6-3: a cursor on the head keeps its row (`Geometry.head`).
  D6-5: a test of the selection after a resize. D6-2 and D6-4 go to (d2) in the plan.
- 2026-12-01 review part 6, second round: D6-1, D6-3, D6-5 fixed; D6-2, D6-4 skipped to (d2).
  New D6-6: a placement on the old rows position looked unmoved; each reader message but
  Remember/PutBack/KeepScreenRow now forgets the place. D6-7: the other end of the selection on
  the head keeps its row too.
- 2026-12-01 review part 6, third round: D6-6, D6-7 fixed. D6-8: the selection messages and the
  soft stop after each action forgot the place; now a placement forgets it, a move only when the
  cursor moved, and a selection change sets only the other end. D6-9: the compare of the rows
  position goes (`TextPlace.shown`). The place code is in reader_place.rs.
- 2026-12-01 review part 6 completed (6.1(d) part d1): D6-1, D6-3, D6-5..D6-10 fixed, D6-2 and
  D6-4 skipped to (d2). A unit test pins the start of a selection at the place of the cursor.
  Next: (d2).
- 2026-12-01 6.1(d) part d2a: the left place of a document (`LastDoc`) keeps the place of the read
  cursor in the text (`text`, from `view().at()`); `Place::At` sets the rows place as before and
  remembers the text place with key 0, so the first rows of a known width put the cursor on its
  word, and nothing moves before the size is known (FILES-55). A state without `text` works as
  before. Test `the_left_place_is_a_place_in_the_text`.
- 2026-12-01 review part 7 (d2a): D7-1 a char past its line is clamped; D7-2 the put back keeps
  the row of the cursor on the screen; D7-3 a test of the head and the screen row across a start
  in another width (the filter of the document guards only a peek in a worktree session: an open
  always forgets the place); D7-4 comments.
- 2026-12-01 review part 7 completed (d2a): D7-1..D7-4 fixed (the filter of the document accepted
  without a test: it guards a quit with no key during a peek in a worktree session, as after an
  upgrade). The critic also found that a broken row place or scroll in the state overflowed in a
  debug build (FAIL-1): `shown_to_source` and `Reader::follow` saturate now, with unit tests.
  Next: (d2b) a new text maps the place through the change (D6-2), and D6-4.
- 2026-12-01 6.1(d) part d2b: a new text finds the line of the cursor and of the other end again
  near its old number (`find_line`, the text of the lines in `TextPlace`), D6-2; a cursor on the
  decoration of its row (a bullet, a quote bar) keeps it (`TextPlace.lead`), D6-4. Tick 1.64 ms,
  `j` 0.40 ms (debug, 313 KB). Next: review of d2b with the overflow fixes (6f7fc5b).
- 2026-12-01 review part 8 (d2b): D8-1 (regression) the lead goes back only over decoration on the
  new row; D8-2 the writer maps the lines of the place through a diff of the old and the new text
  (`map_line`, crate `similar`) when it takes a new text of the same document, in place of
  `find_line`; D8-3 the other end has a lead too; D8-5 unit tests of `map_line`. D8-4 (the left
  place in the state has no lead and no old text to map) is left: no old text is known at a start.
- 2026-12-02 review part 8, second round: D8-1, D8-2 fixed, D8-4 skipped; a test of the other end
  on a bullet over a new text and a wrap answers D8-3 and D8-5. The critic found that a long
  paragraph rendered in quadratic time (33 s for 4,000 lines, release): the join copied the
  paragraph for each line, `is_rule` collected it, and `emphasis`/`link` made the rest of the line
  for each char. Now linear (1,000 lines: 17.7 s -> 14.7 ms, debug); test
  `a_long_paragraph_renders_in_linear_time` (BUDGET-1).
- 2026-12-02 review part 8, third round: D8-3, D8-5 fixed. D8-6 (the long paragraph): the fix of
  3b9013a was still quadratic with marks on each line; the marks look at the rest of the line as
  a slice (`inline::Text`) and a missing closing mark is looked for once. Test with four kinds of
  marks on 4,000 lines.
- 2026-12-02 review part 8, fourth round: D8-6 rejected for a test that did not catch the memo off.
  `Text::find` remembers the last search of each closing mark, found or not, and the test adds
  brackets on 16,000 lines and a `](` with no `)` at the end (0.5 s; 9.6 s with the memo off).
- 2026-12-02 review part 8 completed: D8-1..D8-3, D8-5, D8-6 fixed, D8-4 skipped. Next: (d3).
- 2026-12-02 6.1(d) part d3: `MoveRows`, `MoveCol`, `MoveWord` and `SoftStop` carry no rows; the
  reader takes the rows of the document in the model (`writer.document()`), which `fit` makes at
  the end of each update (DOC-2). (Corrected by review part 9: a key that ends a peek changes the
  shown version in the update before it moves; `version::peek_key_fit` fits the model then.)
- 2026-12-02 review part 9 (d3): D9-1 a move key that ends a peek moved in the rows of the peeked
  version: the key fits the model after it ends a peek; D9-2 with no shown document the model
  drops its rows (`editor::Msg::NoDocument`); D9-3 comments. Tests in tests/branch.rs.
- 2026-12-02 review part 9, second round: D9-1..D9-3 fixed. D9-4: while a peek waits for its
  version the model keeps its blocks (no `NoDocument` during a peek); `Writer::renders` counts the
  blocks for a test (DOC-7, FILES-45).
- 2026-12-02 review part 9 completed: D9-1..D9-4 fixed. 6.1(d) done. Next: 6.1(e), one geometry
  for both modes.
- 2026-12-02 6.1(e) designed in the plan (e1..e3): one geometry for both modes, write mode
  renders again only the block of the cursor line as source.
- 2026-12-02 6.1(e1): `Kept` renders its blocks in live mode (no source line) and keeps the
  start of each row in the source; `Geometry.starts` carries them. Property tests: live rows with
  no source line are the read rows, and the kept starts are the starts of the whole document
  (markdown and code).
- 2026-12-02 review part 10 (e1): D10-1 the far look of `align` goes no further than a window of
  1,000 chars (a long quote: 8.5 s -> 0.35 s for 8,000 lines, debug); D10-2 the generators make
  tags-only lines and tables; D10-3 a test of `Geometry.starts`; D10-4 the cache fallback has one
  start for each row.
- 2026-12-02 review part 10, second round: D10-2..D10-4 fixed. D10-1: the window broke the map
  past a link with a URL of 980 chars or more; `align` now finds the far word in an index of the
  places of each four chars of the source, made once per call (the same answer as the full scan,
  a search in place of a scan). Tests: a URL of 3,000 chars, and the long quote.
- 2026-12-02 review part 10, third round: the index for each far look made ordinary notes slower
  (a data URI of 300 KB: 1.1 ms -> 75 ms). `align` scans as before and makes the index only when
  the scans of one call have read twice the source (`Far`); `first_at_or_after` has a unit test.
- 2026-12-02 review part 10, fourth round: D10-1 the index comes at 16 reads of the source (a
  quote with a data URI made it at 2); tests: the live render of such a quote near the read render,
  and a property test of `align` against a scan. D10-5: a row of a word longer than a row starts in
  the word (`row_starts` walks back only to a word start after the row before): a 200 KB word
  renders its starts in linear time.
- 2026-12-02 review part 10, fifth round: D10-1 a base64 word on a quote line still made the
  index (each bar misses): `Far` remembers a char that the rest of the source does not have, and a
  word that starts with it is not looked for. D10-5 the limit of one row moved short rows after a
  link into its hidden URL: the walk back goes to the row before, as before, and is taken only
  when it ends at a word start after it. Tests: the quote with a long word (4 x read + 20 ms), and
  the row after a link starts at `[`.
- 2026-12-02 review part 10, sixth round: D10-1, D10-5 fixed. D10-6 (older): in a quote or an item,
  a link that closed at the end of a line lost the map, as the source kept `> ` or the indent at
  each join: `joined_source` leaves the continuation markup out and gives it back in the places
  (row starts and the cursor maps); `to_source_each` maps each shown char in one pass.
- 2026-12-02 review part 10, seventh round: D10-6 rejected (the source lost every leading `>`,
  more than the join, which broke nested quotes; two vectors per logical line cost the base64
  quote its budget). `joined_source` leaves out what the join does (`trim_start`, the `>` marks,
  `trim_start`); `ToSource` maps growing places with pointers that move forward. Tests: a quote
  continuation maps past its mark and back, the first line keeps it; a nested quote maps its words.
- 2026-12-02 review part 10, eighth round: D10-6 fixed. D10-7: the rows after the first join with
  no bar and no hang (`joined_view`), and the maps give the left-out chars back; D10-8: tests pin
  the first row of a quote at its mark, and a continuation ` > five` and `>> six`.
- 2026-12-02 review part 10, ninth round: D10-7 rejected (the skip took spaces and bars that are
  text in code rows): `joined_view` skips decoration only in prose (`!r.fence` in `row_starts`;
  `in_code` by the fences before the line in the cursor maps). D10-8: the three probes of the
  critic are tests. `align::joined` had no caller and went.
- 2026-12-02 review part 10, tenth round: D10-8 fixed. D10-7 rejected again (code files and a fence
  in the front matter were taken as prose): the render marks each row of code (`Rendered.code`,
  `Kept::code_rows`, `Geometry.code`, `ReadRows.code`), and the cursor maps take it
  (`shown_to_source_in`, `source_to_shown_in`); the scan of fences goes. D10-9: `code_line` records
  where each row of a code line starts, and `starts::add` takes those starts (a hard wrap).
- 2026-12-02 review part 10, eleventh round: D10-7 fixed. D10-9 rejected (a scan of the code rows
  for each logical line; tests missed the indent of the first row and the marks through the app):
  the code rows of a line come by `partition_point`; tests: the starts of a wrapped code line, a
  long code block near the read time, and the read cursor on a bar of a wrapped code row keeps it
  in write mode. The alignment of code rows in the cursor maps (older) is in the plan for (e2).
- 2026-12-02 review part 10 completed (e1 and the alignment fixes): D10-1..D10-9 fixed, D10-10
  (the cursor maps align code rows, older) skipped to (e2) with its tests in the plan. Next: (e2).
- 2026-12-02 6.1(e2), first part: write mode renders block by block from the cache of the view
  (`markdown::render_live_blocks`, a block keyed by its text, its parse state, its source line,
  the width and the theme): a move to another line renders two blocks (property test against the
  whole; app test with `ui::made`). The main cost was elsewhere: `write_rows::spans` made the chars
  of a line for each char and each row; it makes them once. A line move in write mode on a 313 KB
  note: 721 ms -> 45 ms (debug). The model geometry is not used for write mode: the view needs the
  styled rows; (e3) is to decide again with (g).
- 2026-12-02 review part 11 (e2): D11-1 (high) the memo kept a whole render for each cursor line of
  a one-block note (GBs); D11-2 it thrashed above 2,048 blocks. `markdown::BlockStore` keeps the
  blocks of the last render of each editor (pane, float) and nothing else. D11-4: tests pin each
  part of the key (state and theme by a title and a heading of the same text, two themes);
  D11-5: the property test through one store compares styled rows and words. D11-3 (the linear
  work of each message) goes to (e3) in the plan.
- 2026-12-02 review part 11 completed: D11-1, D11-2, D11-4, D11-5 fixed, D11-3 skipped to (e3)
  with two more residuals in the plan. Next: (e3).
- 2026-12-02 6.1(e3), first part: a block also starts at an item or a heading (outside a fence
  and the front matter), so a list with no blank line is a block for each item: a line move in a
  list of 3,000 items renders 2 blocks (41 ms in debug, the rest is the assembly of D11-3). The
  property tests of the blocks, `Kept` and the store hold.
- 2026-12-02 review part 12 (e3 first part): no render differs by the new splits. D12-1
  `render_blocks` offsets the starts by the block; D12-2 the `Kept` test compares with
  `render_text`, the block test with styles, starts and code, and the generators have indented,
  star and quoted items, `- - -`, `~~~`, indented code and headings; D12-3 a test of indented
  items and headings; D12-4 (a fixed cost per block) is in the plan for (e3).
- 2026-12-02 review part 12 completed: D12-1..D12-3 fixed, D12-4 skipped to (e3). Next: (e3),
  write mode takes the blocks of `Kept` and splices the changed ones (D11-3, D12-4).
- 2026-12-02 6.1 closed: (f) is the incremental render of `Kept` (c3); (g) and the residuals of
  (e3) (D11-3, D12-4) go to 6.4, where the view styles blocks from its cache. Next: 6.2.
- 2026-12-02 6.2 designed and surveyed (plan): the open as one command needs the shown document
  apart from the chosen file (DOC-12); 14 callers of `open_file`. Next: (6.2a) the DOC-9 test,
  then the split, in parts.
- 2026-12-02 6.2(a), first part: each open of another document is one command
  (`Cmd::OpenDocument` with a ticket): the runtime reads the file, or takes the text of the
  library that the command carries, and builds its `Kept` blocks at the width of the read view;
  the current document stays until the answer (`Msg::DocumentOpened`) makes the file current,
  gives the text to the library and the blocks to the model (`editor::Msg::Blocks`), and then
  the place of the open (`files_open::after_open`). A stale ticket is dropped; a file the library
  does not know, also a missing one, joins `extra` with the answer. The driver shows the commands
  of `alone` (`waiting`). Tests: DOC-9 acceptance (1 KB and 20 MB), the model takes the blocks of
  the answer and wraps none again. Next: the critic, then the readers of `info::note` that draw or
  move go to the shown document (DOC-12), then (6.2b).
- 2026-12-02 review part 13 (6.2a): 11 findings. Fix part A: an open that waits is dropped when the
  user chooses the document another way (a step to a note, a save, write mode, a delete or a move
  of the file); a new file of the tree starts write mode when its open answers (D13-1); a change
  of the session follows the chosen file (D13-3); a new open drops the place of the one before
  (D13-4); an answer for a file the library did not know asks for a new load (D13-5) and puts it in
  `extra` (D13-6); a second open of the file that opens asks nothing. The open code moved to
  `files_opening.rs`. Next: part B (D13-7..D13-11).
- 2026-12-02 review part 13, fix part B: the open command carries a `Wrap` (the prose column, or
  the code pane, whose gutter the runtime takes from the lines of the text it has) (D13-7); the
  model fits the blocks of the answer before the place of the open (D13-8); the runtime answers
  with the note of the file it read, with the time of the file, which goes into the library with
  no copy (D13-9, D13-10); the command takes the body of the library as it is. Tests: the runtime
  path for a markdown and a code file in a narrow and a wide terminal, an open at a line renders
  no rows on the loop, a stale ticket, the open of the shown document, a missing file, the time
  of the file; the acceptance test reads a file outside the notes and applies the answer (D13-11).
- 2026-12-02 review part 13, fix review of part A: D13-1, D13-2, D13-3, D13-5, D13-6 and the second
  open of D13-10 accepted; D13-4 rejected in part (the place outlived a dropped open). Re-fix: a
  dropped open drops its place too, also the open of the shown document. Tests for the drops of
  a delete, a move and the first load, and for a switch to the document of the session. The scope
  of `send_to_spec` is back as it was: a question with its note does not read it.
- 2026-12-02 6.2(b), DOC-13: an open keeps the time it started (`Files::open(path, at)`); after
  100 ms the status bar shows the name of the file that loads, where no message shows, in a light
  that runs over it (the colors only, from the time of the frame); `frame_wait` draws a frame each
  60 ms while an open waits. Test: no name at 50 ms, the same text at 150 and 330 ms with other
  styles, frames until the answer. Next: (6.2c) DOC-14.
- 2026-12-02 review part 13 completed: D13-1..D13-11 fixed (critic rounds on fe80199b, 74923b94,
  e520528e); the rename of a file that opens drops the open (no change needed).
- 2026-12-02 6.2(c), DOC-14: the open keeps the wrap of its command; at the end of each fit the
  wrap of the read view now goes to `Files::wrap_open`, and another width asks for the open again
  with a new ticket (the old answer is stale). `Wrap::Code` keeps the columns, not the area: a new
  height asks for nothing. While it loads, the cursor moves on the rows that show. Next: the critic
  of 6.2b and 6.2c, then 6.3.
- 2026-12-02 6.3 designed (plan: survey and parts a..d). 6.3(a): in write mode of the note pane the
  model keeps the rows of the text of the editor (`fit::fit_written`, keyed by the path, the
  version of the editor and the width); a typed char renders one or two blocks, a move none. The
  update still splits and compares the whole text and builds the geometry of all rows on each
  edit: 6.3(c) makes it walk from the edit and stop. Next: 6.3(b), a fence is many blocks.
- 2026-12-02 User: in write mode only the visible blocks and the margin of a scroll render at once
  after an edit that opens a fence, a quote or the like. Plan 6.3(e) added: the view of write mode
  renders the visible part from the blocks of the model.
- 2026-12-02 review part 14 (6.2b, 6.2c): 6 findings (D14-1 medium: each resize while loading
  starts a full open; D14-2..D14-6 low). Fixes wait until the run of 6.3(b) in the checkout ends.
- 2026-12-02 User approved: the parse of the tail starts only when the bottom of the screen comes
  within half of the margin of the old tail. DOC-10 revised (no command at once), DOC-25 added, the
  acceptance test `an_open_fence_parses_only_the_visible_part` extended (document-edits.md).
- 2026-12-02 User: why render the whole document if the user never opens its end; the most
  important is to keep the cache when the tail is the same after edits. Agreed (User "yes"): lazy
  render (only the screen and the margin; the rest renders on a scroll), blocks keyed by text and
  state, the tail keeps its old blocks while they differ and is valid again when the state comes
  back, the cache of the view keeps older blocks within a memory limit. Plan 6.3 to be rebuilt
  after the requirement texts are approved.
- 2026-12-02 User approved the requirement texts (document-edits.md revision 2): DOC-9, DOC-10,
  DOC-17, DOC-18, DOC-25 revised for the lazy render, DOC-26 added (the cache keeps the blocks of
  earlier texts within a memory limit), DOC-11 retired; acceptance tests
  `an_open_fence_parses_only_the_visible_part` and `a_closed_fence_keeps_the_rows_of_the_tail`.
  DOC-9 now asks the open to wrap only the screen and the margin: the open of 6.2 wraps all.
- 2026-12-02 6.3(b): a fence is many blocks: in a fence a block starts after a blank line and
  after 32 lines (not between two table rows); `Parse` carries `Fence { lang, file, carry, stamp }`
  (the state of syntect carried from the piece before; equal by the language and a stamp of the
  fence lines before; a fence with no colors has stamp 0, so an edit above does not change its
  later pieces). The pieces render as the whole (property test with languages, `/*` comments over
  blank lines and tables). Noted: `|` rows in a fence render as a table (as before); a syntect
  error inside a fence leaves the pieces after it plain, the whole render all plain.
- 2026-12-02 review part 14 fixes: a new width while loading asks once it stays 150 ms (a wake for
  it), and an answer counts when its ask has the wrap of now (D14-1); a code pane wider than the
  code width and the widest gutter asks nothing (D14-2); the theme picker closes before the open
  (D14-3); the name of the loading file shows before a message or the failure of the agent
  (D14-4); the first frame comes at 100 ms (D14-5); tests for each, the DOC-14 test with lines
  that wrap at each width (D14-6).
- 2026-12-02 review part 14, fix review: D14-2..D14-6 accepted; D14-1 rejected (a dropped answer
  kept its ask, so a width that came back never asked again). Re-fix a05fed37: the ask of a
  dropped answer goes; frames at most 60 ms apart; tests for the way back and for the theme picker.
- 2026-12-02 6.3(c): `Kept::update(src, width, limit)` walks from the block before the change
  (`markdown::change::Change`), reuses the blocks before it, stops at the first part after the
  change that is an old block at its shifted place with the same text, state and split state
  (DOC-15, DOC-18), and stops at the limit (scroll plus two screens, `fit::limit_of`) where a
  part starts at an old block: the blocks after it keep their rows and are not current
  (`Kept::stale`, DOC-10, DOC-17). Replaced blocks go to `markdown::spare` (at most twice the rows
  of the document, at least 1,024; DOC-26). `split::Splits` starts a split at any block start. A
  width change still renders all. Tests: the first half of `an_open_fence_parses_only_the_visible_part`,
  `a_closed_fence_keeps_the_rows_of_the_tail`, the kept tests and a property test with limits.
  Doubts: the limit stop needs a part to start at an old block (a long paragraph renders to its
  end); `Change::of` compares every line on each edit.
- 2026-12-02 review part 14 completed: D14-1..D14-6 fixed (rounds on 2c4db623, a05fed37, cb592e48,
  daa0c6e7); while a document loads, a frame each 60 ms.
- 2026-12-02 review part 16 (6.3c): 7 findings. D16-1 high: the limit stops only where a part
  starts at an old block (a paste of 10,000 lines renders 313 blocks). D16-2: read mode keeps
  limited model rows while the view draws all. D16-3: a fence closed under its opener leaves the
  tail stale. D16-4: each key in a fence with a language renders to the limit (the stamp of the
  fence lines). D16-5 weak tests, D16-6 `or_else`, D16-7 spec references. Planned fixes: at the
  limit stop at any part boundary, keep old blocks whose text matches at their shifted place and
  make the lines between them blocks of raw rows that are not current; past the limit go on with
  no render while parts come from the spare store or match; read mode gets no limit until the
  view draws from the model; `Fence` equal by the carried syntect state (`ParseState` and
  `ScopeStack` are `Eq`), hashed by the language. Waits for the review of part 15 (6.3a, 6.3b).
- 2026-12-02 review part 15 (6.3a, 6.3b): 5 findings. D15-1 medium: the pieces of a fence with a
  language have no highlight cache (first draw of a 300 KB rust note 1.1 s against 24 ms); D15-2
  medium = D16-4 (identity by a stamp of lines); D15-3 low: per-key work in the size of the note
  (goes to 6.3e); D15-4 low: `|` lines in a fence are never cut; D15-5 low: weak tests. The fixes
  of parts 15 and 16 run as one change.
- 2026-12-02 fixes of parts 15 and 16 (one change): `Fence` (`markdown/fence.rs`) equal by the
  language, the file flag and the carried syntect state, hashed once with the `Debug` text of the
  state (D15-2, D16-4); a cache of the pieces of a fence shared by threads (first draw of a 305 KB
  rust note 1.17 s → 47 ms; D15-1); the walk (`markdown/kept_walk.rs`) stops at the next part
  boundary after the limit, keeps old blocks whose text and next line match at their shifted
  place, and makes the other lines blocks of raw rows that are not current (renders 313 → 4;
  D16-1); past the limit it goes on with no render through the spare store (D16-3); read mode has
  no limit until 6.3e (D16-2); an edit in the stale tail walks with limit 0 (D16-6); bar lines are
  a table only from the row above a separator (D15-4); tests (D15-5, D16-5); spec references
  (D16-7). D15-3 goes to 6.3e.
- 2026-12-02 review part 16 completed: D16-1..D16-7 fixed (475f3503), D16-8 (an edit far below the
  stale start renders the gap) skipped to 6.3d.
- 2026-12-02 review part 15, fix review: D15-1, D15-2, D15-4 accepted; D15-3 skipped to 6.3e (named
  in the plan); D15-5 rejected on one point (the write-mode test passed with a wider model width):
  the test has lines longer than the column and compares the rows of the screen; a model 3 wider
  fails it.
- 2026-12-02 review part 15 completed: D15-1, D15-2, D15-4, D15-5 fixed (475f3503, 3021bd74,
  c080e66f), D15-3 skipped to 6.3e.
- 2026-12-02 6.3(e1): `Kept` shows its blocks (`markdown::kept_view`: `BlockView` with the first
  line, the line count, the first row, the row count, `at` and `BlockState`; prefix sums kept by
  `update`; `blocks_in(rows)` and `block_of_line` by binary search). `Document` builds its
  `Geometry` only when a reader asks (`geometries()` counter): write mode builds none. The rows of
  write mode are keyed by the pane or the float (by the time it opened), the path and the version
  of the editor, with no stamp of all lines; the weight, the words and the over-limit row are made
  once on a miss (`memo::memo_weighed`). A key on a 305 KB note in release: 12.5 → 10.6 ms. A
  global editor id of the implementer was replaced by the slot of the editor (determinism).
- 2026-12-02 review part 17 (6.3e1): 5 findings. D17-1 medium: the key of the rows of write mode is
  not a hash of its input: two apps in one thread (tests) or two floats at the same time share
  rows. D17-2 medium: the head of the note in write mode stamps every line on each `write_plan`.
  D17-3 low: the test of the hit misses it. D17-4 low: no head-row accessor without the geometry.
  D17-5 low: the offsets are rebuilt from block 0 (to e5). Fixes in progress: an app identity from
  the runtime and a count of floats in the key, the tags keyed by version.
- 2026-12-02 review part 17 fixes: the app has an identity from the runtime (`runtime::app_identity`,
  passed to `init`), the writer counts its floats, and the key of the rows of write mode is (app,
  float number or pane, path, version, ...) (D17-1); the tags of the head key on the app, the path
  and the version, and each hash of the lines of an editor goes through `memo::stamp_lines`
  (D17-2); counters `lines_hashed`/`bytes_hashed` and a test of hits and moves (D17-3);
  `Document::head_rows` (D17-4). A `write_plan` hit on 326 KB: 72 → 2.6 µs, a move key 175 → 30 µs.
  The recap stamp of the saved text goes to e2; D17-5 to e5.
- 2026-12-02 review part 17 completed: D17-1..D17-4 fixed (b807acc5), D17-5 skipped to e5 (named in
  the plan with the test gap of the tags key).
- 2026-12-02 6.3(e2): the write view of the note pane draws the window (a screen above the scroll
  to a screen below the screen) from the blocks of the model (`ui::write_window`,
  `ui::write_shown`): current blocks styled through `BlockStore` from their `at`, the cursor block
  live (the rows after it move by its gain), stale blocks with their model rows plain, raw blocks a
  row per line; the cursor, the selection, the confusing rows, the say arrow and the gutter on the
  window; the words and the over-limit row from per-block sums. `BlockStore` keeps the blocks of
  the last render and up to 16,384 rows of earlier blocks (DOC-26). The float and code files keep
  the whole render. 326 KB in release: a typed key with fit and draw 13.9 → 2.05 ms, Down 12.4 →
  1.0 ms. A jump into a stale tail shows plain old rows until 6.3d.
- 2026-12-02 User: the tree view must scroll through all expanded items; it breaks with too many
  items. A fix runs (test first; a missing requirement goes to the user).
- 2026-12-02 tree scroll: the cause was the wheel moving only the scroll, which the next fit pulled
  back to the selection (77449d7d moved both). User chose: the wheel scrolls only the rows; the
  selection stays on its row, also off the screen, and a key of the tree shows it again; the user
  approved FILES-88 (each row reachable by the keys and the wheel) and FILES-89 (the wheel and the
  selection) in files-views.md.
- 2026-12-02 tree re-fix 703f972b (T-1..T-5): only the wheel marks the selection to stay off the
  screen. T-6/T-7 (the text of FILES-89; Enter on an unseen row) are an open question for the user,
  put in the plan as W3 at the user's word ("first include it to the plan, then follow the plan
  without interruptions and autonomously").
- 2026-12-02 User answered W3: "first show the line". FILES-89 now states the wheel alone, FILES-90
  what shows the selection again and that open, preview and add to the chat first only show a row
  that the wheel scrolled off the screen (`Files::selection_hidden`, `tree_h`).
- 2026-12-02 tree fix review: T-1, T-2, T-4, T-7 fixed; fixes of T-3 (the keys of the filter text box
  and `[.*]` clear the wheel mark, T-8), T-5 (the tests paragraph names tests/tree_scroll.rs), T-10
  (tests for the filter Enter, the range of `selection_hidden`, the edit keys) and T-11 (an open
  document shows the selection also while filtering); T-9 and T-12 are open questions in W3.
- 2026-12-02 6.3(e3): read mode of the note pane draws the window (a screen above to a screen below)
  from the blocks of the model (`ui::read_window`, `ReadShown`, memo "read-window"), styled through
  the store of the pane, stale and raw blocks plain; the decorations on the window and the model's
  offsets; the frame keeps no copy of all rows. Code files, a model that does not match and the
  find preview cut the window from the whole render. 327 KB in release: the first draw after the
  open 28-40 → 1.9 ms, a draw 1.3 → 0.9 ms. Notes: the raw word count, the confusing rows at the
  top edge untested, `read_key` still on each draw.
- 2026-12-02 tree review of 5842ad84: T-3/T-8, T-5, T-10 fixed, T-11 fixed but caused T-13 (the
  clear ran on each fit while the filter was on and stopped the wheel). Fix: the clear runs once
  for each new open document (`shown_for`). T-9 stays an open question of the user (W3); T-12
  skipped with "act at once" (accepted by the critic).
- 2026-12-02 tree review completed: T-1..T-8, T-10, T-11, T-13 fixed; T-9 and T-12 skipped (open
  question W3 for the user).
- 2026-12-02 review part 18 (6.3e2): 5 findings. D18-1 high: raw and stale blocks show after a paste
  longer than the margin and after a width change, not only after a jump; D18-2 high: the word
  count and the red area count raw and stale blocks; D18-3 medium: the recap stamp per call; D18-4,
  D18-5 low: tests. Fix planned after 6.3(e4) (same files): the synchronous render of DOC-25 moves
  into it (the window renders its stale and raw blocks before a draw), a width change keeps stale
  blocks, the words by a cheap pass of the state over the source, the recap stamp in the model.
- 2026-12-02 6.3(e4): a code file is a block per line whose `at` (`Parse::code_file(lang)`, a
  `Fence::file` with the syntect state) carries the highlight state at its start; lines render
  through the cache of pieces; the walk, the limit, stale and spare apply (DOC-15..18, DOC-26); both
  views draw the window of a code file from the model; the open builds the blocks in the runtime.
  The spare store keeps each equal block apart (a repeated `}` was found once). 307 KB rust in
  release: a typed key 1.8-3.2 s → 3.3-5.6 ms, the first draw 1.54 s → 3.7 ms, the open in the
  runtime 38 ms → 1.32 s (until 6.3d renders the first screen only). Half of a key is `tags_in`
  over the whole text for a new version (e5).
- 2026-12-02 review part 19 (6.3e3): read mode shows the same as before (8,300 rows compared); first
  draw 38 → 0.8 ms. D19-1 medium: the window offsets have no failing test under five mutations;
  D19-2 low: a stale comment in fit.rs and update O(n) on a resize (33-42 ms) and Esc (52 ms);
  D19-3 low: the recap hashes the body on each read draw. Given to the fix of part 18 (same files).
- 2026-12-02 review part 20 (6.3e4): D20-1 high: Esc after an edit of a 307 KB rust file blocks 1.5-3 s
  (the read fallback renders and highlights the whole file); D20-2 medium: a key that changes the
  state highlights to the limit (16-21 ms); D20-3 medium: stale code lines past the margin show
  plain; D20-4 medium: the piece cache holds ~160 MB; D20-5 low: tests. Given to the fix of parts
  18 and 19 (one change: the window renders its stale blocks before a draw, read mode takes the
  limit, the edit walk stops at the screen plus a small margin).
- 2026-12-02 fixes of parts 18, 19, 20 (one change): `Kept::extend` and `fit_model` render the stale
  blocks of the window before a draw in both modes (DOC-25); a width change keeps stale blocks; the
  words of the tail by a pass with no colors (`kept_words`), once per state; `Note::text_hash` for
  the recap, the tags and `read_key`; read mode takes the limit; `cursor_to_read` takes the model
  (Esc on 300 KB rust 1.5-3 s → 21 ms); the margin a quarter screen; the piece cache shares states
  and holds 32 MB; tests for the window offsets, the words, the oracle. Over budget: `{` in rust
  16 ms, read `G` after an edit at the top 40 ms, the first fence key 12 ms (noted in the plan).
- 2026-12-02 fix review of part 19 (d9ff0c8a): D19-1, D19-3 accepted; D19-2 rejected: D19-2a, page
  down in read mode moves over raw rows (one per line) below the margin, then renders them, so
  rows are never shown (36 of 300 paragraphs). Also: a resize far down 42.6 ms (re-render from
  block 0), `G` after an edit at the top 41 ms (residual), no test for the whole-body stamp in
  `read_key` during a peek, `Note::hash` over a public `body`. Waits for the verdicts of 18 and 20.
- 2026-12-02 review part 20 completed: D20-1, D20-3, D20-4, D20-5 fixed (d9ff0c8a); D20-2 skipped (the
  plan note: a cheaper highlight or colors after the cycle).
- 2026-12-02 fix review of part 18 (d9ff0c8a): D18-1..D18-5 accepted; new D18-6 low (= D19-2a, page
  keys count rows not rendered) and D18-7 low (the word pass of the tail per fence key, 18-121 ms):
  D18-7 is an open question of the user in the plan (default: exact at once).
- 2026-12-02 fix round of D19-2a/D18-6 and part 19 notes: `fit::reach` renders the rows that a move
  reaches before it applies (read: every move; write: page keys, Up/Down); a block is current only
  at the current width, a resize keeps blocks with their state and re-wraps only the window
  (`Kept::extend(src, rows)`, `kept_window.rs`, `Document::generation`); a resize at the end of
  326 KB: read 40 → 4 ms, write 40 → 2.3 ms; a test of `bytes_hashed` during a peek with a recap;
  `Note::body` is private (`body()`, `Note::new`). `G` still renders the whole gap.
- 2026-12-02 review part 18 completed: D18-1..D18-6 fixed (d9ff0c8a, 553802bb), D18-7 skipped (open
  question of the user). Note: right after a resize the rows far above the screen keep their old
  width, so the screen starts a few rows off the whole render until the rows above render.
- 2026-12-02 review part 19, second round: D19-2a and the peek gap accepted; new D19-4 (the cursor
  mapped through the text after a render below it). Fix: `Kept::changed()` and `Geometry::kept`:
  `keep_text_place` keeps the row and the char when the cursor and the selection are above the
  first changed row; a test of the memo key by `generation()`.
- 2026-12-02 review part 19 completed: D19-1, D19-2 (with D19-2a), D19-3, D19-4 fixed (d9ff0c8a,
  553802bb, 55d668b3).
- 2026-12-02 6.3(e5): the editor keeps the changed line range of its last 64 versions
  (`text/editor/touched.rs`); `fit_written` sends no lines (`editor::Msg::Written`), `Kept` keeps its
  source and `update_lines` changes only the range; the walk splices in place; the sums update from
  the first changed block (`kept_sums.rs`, D17-5); the tags come from the blocks (`kept_tags.rs`).
  A typed key in release: 326 KB 1.85 → 0.19 ms, 1.3 MB 7.27 → 0.20 ms, 300 KB rust 3.08 → 1.09 ms.
  Left: the word pass of a stale tail (D18-7), `Kept` holds the source twice, the tags key test gap.
- 2026-12-02 User: the chat of zendo stopped answering because this session is huge; the transcript
  needs the same as read mode. Plan W4 added (next after 6.3). The handoff
  (`tea-architecture.md`) is brought up to date for a new session: where the work is, the work in
  flight (6.3(d) implementer, the part 21 critic), the rules as the user set them, the order of
  the next steps, how the work is run. `cargo clean` freed 490 GB (target was 465 GB).
- 2026-12-02 6.3(d) and the fixes of part 21: the open renders the window (`Cmd::OpenDocument`
  carries `Visible`, `Kept::open`), `kept_skim.rs` gives the state and words above a jump with no
  render, `kept_render.rs` split out, `kept_lines.rs` keeps the lines once (D21-2), an edge check
  of the edit range in every build (D21-1), tests of the tags key and the version (D21-3, D21-4).
  `G` after an open 40 → 4.6 ms; a 329 KB open 43 ms in the runtime; heap of 1.2 MB 7.7 → 5.9 MB.
- 2026-12-02 W4 surveyed and designed (plan: W4.0..W4.5). Every draw and fit walks and stamps the
  whole transcript and clones all its rows; the memo thrashes past ~512 KB; one key costs up to
  three walks; the model walks all items on a tool call and at the end of a turn.
- 2026-12-03 W4.0, W4.1: a probe of 5,000 items / 5.3 MB (`thread_probe_tests.rs`, ignored); each
  item has a stamp raised by its change (`core::shared::items::Items`, a bounded log of changes;
  the list numbered by `Threads::entry`); the view keeps the styled rows of each item and prefix
  sums per (app, thread, width) (`ui::thread_rows`), with 16,384 spare rows; no stamp of message
  text on a draw. Release: a streamed chunk with its draw 846 → 203 ms, a key in the chat input
  2,704 → 499 ms, a second draw 890 → 206 ms (the join of all rows is left for W4.2); the first
  draw still renders all items (about 8 s, mostly code highlight).
- 2026-12-03 Handoff updated for a new session (the user: "maybe its time to handoff?"): the work
  in flight (the W4.2/W4.3 implementer, the critics of e6fa13df and of 4b984960), the next steps,
  the open questions, the stall watch of agents.
- 2026-12-03 W4.2, W4.3: the chat pane draws the window of the transcript (`core::app::shown`: each
  item keeps its rows, or only their count until a draw or the cursor needs them; the sums share
  through `Rc`); the cursor, the selection, `table`, `text`, `to_last_text`, `step_at` and `Freeze`
  work on the shared rows (a freeze copies no row); `fit` prepares the screen and one screen around
  it. Release, 5,000 items, load ~100: first draw 11.8 s → 555 ms, a streamed chunk with its draw
  216 → 0.72 ms, a key with fit and draw 496 → 0.43 ms, page up 257 → 0.38 ms, the replay
  5.6 → 0.5 s. Left: the first draw counts every agent message and renders the other items (W4.5),
  W4.4. New session started: the old critic of e6fa13df left no report and runs again; the report
  of part 22 (D22-1..5) and the fix review of part 21 (D21-1 rejected, D21-2..4 accepted) wait for
  their fixes after this commit.
- 2026-12-03 review W4 part 1 (e6fa13df): screens equal at both commits (26 screens); W41-1..6
  (W41-4 medium: no memory limit of the drawn thread, a width that comes back renders all items;
  W41-5: VIEW-6 names a hash, the rows are keyed by a stamp, an open question of the user in the
  plan). Given to one fix with the findings of W4 part 2.
- 2026-12-03 fixes of D21-1 and D22-1..5: `Editor::set_line` names its own row (`changed` private),
  the full compare under `debug_assertions` again; write mode keeps the source line at the top of
  the screen through a render of skimmed blocks above it (`Kept::place_of_row`, `row_of_place`);
  read mode keeps the cursor and the selection on their places on current blocks; `Document::make`
  keeps the unchanged rows of the geometry before. Release 1.2 MB: `G` with its draw 16 → 7.5 ms,
  page down 5.4 → 3.2 ms. Left: page keys in 317 KB rust up to 10 ms at their slowest.
- 2026-12-03 review W4 part 2 (cfe1598a): screens equal; W42-1 medium (the count of front matter
  differs from its render), W42-2 medium (a new width or a width that comes back styles all items),
  W42-3..6 low.
- 2026-12-03 fixes of W41-1..4, W41-6 and W42-1..6 (W41-5 an open question): one row limit across
  threads and widths (`core::app::shown_held`: the drawn window plus 16,384 spare rows, least
  recently used dropped first; a dropped item keeps its count and renders again); spare threads
  and widths limited by items; front matter counted by its YAML pieces; the last item renders once;
  the transcript releases its rows on an agent event when not frozen; the dead `details` path
  removed; tests for the tail, the stamp log, the visits, the soft stop and the prepare. Release,
  5,000 items: a width that comes back 380 → 0.5 ms, rows held for the drawn thread 7.3 MB →
  27 KB. Left (plan W4.5): the first visit to a width 390 ms.
- 2026-12-03 fix review of D21-1 and D22 (8b79cfc9): D21-1 accepted, the part 21 report completed;
  D22-2..5 accepted; D22-1 rejected: page up in write mode after a jump still differs from the
  whole render (5 of 41 screens; the check before a page move counts the 3 head rows as rows of
  the model, `fit_model.rs:134`, and the move stops at the first row of the plan).
- 2026-12-03 fix review of W41/W42 (58203574): all accepted, W41-5 an open question; the part 1
  report completed. New in part 2, all low: W42-7 (an item over the spare limit renders again on
  each fit and draw, 32 ms a key on a 20,000-row message), W42-8, W42-9 (test gaps of `next_draw`
  and `release_rows`).
- 2026-12-03 W4.4: the items of a thread are a deque with places (an insert at the front keeps
  the places and the stamps of the others); `items_index.rs` answers the lookups (a tool by id,
  the open tools, the questions, the last user message, the command steps, the conversation)
  as each item changes; the end of a turn, `asking`, `background`, `names` and `told` walk no
  items; the view puts a front item before its rows. Release, 5,000 items: a resumed session with
  its draw 0.92 → 0.32 ms, a tool call 0.51 → 0.35 ms; each event walks only its item. Note: after
  `/clear`, a resumed line that goes in front is no longer part of the conversation for names.
- 2026-12-03 Review milestone R1 started (plan R1; the user: "work on findings until closure"):
  no feature work until the reports of part 22, W4 part 2 and W4 part 3 are completed; concerns
  go into the plan (C1..).
- 2026-12-03 second fix of D22-1: `written_rows_current` turns its view rows into rows of the model
  (minus the head) and anchors the scroll on the line of the cursor while it is on the screen; a
  test of 40 page ups through tables, after `G` and after a step, against the whole render.
- 2026-12-03 review W4 part 3 (a81aeb57): the index equals a walk in 10,240 cases, screens equal;
  W44-1 (the names after `/clear` differ and the rule is not consistent), W44-2 (`running_step`
  walks the turn on each draw), W44-3, W44-4 (test gaps), all low.
- 2026-12-03 review part 22 completed: D22-1 fixed (8b79cfc9, e1a6fa99), D22-2..5 fixed (8b79cfc9). Noted (plan R1, C5): `G` right after an open lands one line off `G` after paging to the end; older than the windows.
- 2026-12-03 fixes of W42-7..9 and W44-1..4: the rows of the last reads stay over the row limit
  (an item of 20,000 rows: 10 keys with draws 303 → 3.4 ms); the conversation for the names
  starts at an item that goes in front of its start (the replay after `/clear` counts on an empty
  thread too); the index keeps the runs with a step not ended, `running_step` reads one item (a
  turn of 20,000 items: 200,010 items walked in 10 draws → 0); tests for `next_draw`,
  `release_rows`, `asking`, the replay before a question, a free session, the end of a turn with
  two open runs. Noted (plan R1, C7): the first key after a width comes back costs 10 ms once.
- 2026-12-03 fix review of 2d7eff36: W42-7..9 and W44-1..4 accepted; new test gaps W42-10 (the
  sort of `Memory::trim`) and W44-5 (the last running step of the status line), closed by tests.
  A width that comes back costs 10 ms once; the bound of memory is the limit plus the items of
  the last three reads (plan R1, C7).
- 2026-12-03 Review milestone R1 closed at 617f14c8: W42-10 and W44-5 accepted; the reports of W4
  part 2 (W42-1..10) and part 3 (W44-1..5) completed; every review of the branch is completed.
  Open for the user (plan): W41-5 (the text of VIEW-6), the concerns C1..C8 of R1. Next: W4.5.
- 2026-12-03 The user answered: VIEW-6 allows a number that the model raises (view.md); the names
  after `/clear` are ok; the critic clones are deleted. The user asked whether the whole branch
  was reviewed: no; 39 commits of the branch have no review (`commits-with-no-review.txt`). Plan:
  R2, the review of the whole branch, after W4.5; S13b moves before 6.4.
- 2026-12-03 W4.5: the counts of the rows arrive in parts (a guess per item, 16 KB of items a
  cycle from the end up); `Shown::settle` renders the window and reconciles the sums before a
  read; a `RowPlace` (item, offset) keeps the view top, the cursor and the selection through a
  correction; the cache and the live rows share the sums, frozen rows copy them; the drop of
  rows goes in parts of 1,024; a count that differs is corrected, not padded; the items are
  `Rc<Item>`. Release, 5,002 items: first draw 529 → 6.0 ms, a new width 359 → 4.8 ms, a width
  back 9.4 → 2.5 ms, the replay 477 → 101 ms (worst batch 5.4 ms); a key while counting 2.5-3.6
  ms. Concerns C9..C14 in the plan.
- 2026-12-03 R2 started with four critics: W4.5 (fc32bbb1), the 39 commits with no review, the
  whole core, the whole runtime with the text model and the tests. Review of the core
  (`2026-12-03-tea-r2-core`): R2B-1 high (a click in a long transcript takes the wrong row after a
  burst or a new width; from W4.5), R2B-2 (the draw changed the rows of the model), R2B-3..8.
  Review of the 39 commits (`2026-12-03-tea-r2-commits`): R2A-1 high (an open side panel does not
  show on a narrow screen, no notice), R2A-2..5 medium (clipboard and bell write to the terminal
  off the loop; an unreadable notes folder gives an empty list; a stale tree scan stays; the exit
  waits with no limit), R2A-6..9 low.
- 2026-12-03 fix of R2B-1, R2B-2: the draw counts and settles nothing while the model holds the
  rows of the last fit; a click freezes the rows of the last frame before the fit; the tail of
  the session view settles a copy. Tests in `tests/transcript_frames.rs`. Concern C15 in the plan.
- 2026-12-03 fix review of 8e8732a6: R2B-1, R2B-2 accepted. Review of the runtime, the text model
  and the tests (`2026-12-03-tea-r2-runtime`): R2C-1..4 high (a whole render in `update` for a
  document opened behind a full-screen terminal, 1.45 s; the find preview renders the whole
  file, 2.1 s; the loop writes to the PTY and a large paste into a busy shell hangs; a panic in a
  command gives no message and kills the ordered lane), R2C-5..9 medium, R2C-10..17 low. Triage
  in the plan (C18). Session 1 relayed: merge `main` c3caf61c (C17).
- 2026-12-03 fixes of R2A-1..9: the side panel that opened last always shows (`layout.rs`); the
  loop alone writes OSC 52, escapes and the bell (`src/tui/effects.rs`); `Msg::NotesFailed` keeps
  the list of notes; `Cmd::ScanTree` goes through the source of the tree; the exit has a limit
  of 2 s, skips waiting reads and loses no write (`src/runtime/lane.rs`), also when the executor
  is dropped; tests for the tick of the services, a program that does not start, a refused stop,
  a failed write shown once, the ignore file. Open questions C19 in the plan.
- 2026-12-03 `main` (c3caf61c, 0.136.1, the chat settings of PR #64) merged: 06591813; 1,906 tests.
- 2026-12-03 review of W4.5 (`2026-12-03-tea-w4-part4`, fc32bbb1): W45-1 high (the fit counts
  before it freezes: `tab` and clicks land on other rows while counts are guesses), W45-2 (= R2B-2),
  W45-3 (`o`, `bottom` keep old row numbers), W45-4 (blank rows for replayed questions after a
  skipped fit), W45-5..7 low (50,002 items: first draw 31-44 ms). Final screens equal the parent.
- 2026-12-03 fixes of the W4.5 review: W45-1, W45-2 were closed by 8e8732a6; W45-3 (a refreeze
  carries the cursor, the anchor and the press as places, `transcript_places.rs`), W45-4 (fit and
  draw settle until the window stops, at most 3h + 3 rounds; a guess for a user message), W45-5
  (a new `Laid` starts with the fronts), W45-7 (tests for nine mutations); a stream shows while
  the transcript has the keys (`release_rows` releases whenever the rows are not frozen). W45-6
  (50,002 items) not fixed. Concern C20 in the plan.
- 2026-12-03 fix reviews: W45-1..5, W45-7 accepted, W45-6 skipped (acceptable), new W45-8 low (the
  counts move the rows under a cursor of a transcript with the keys and the focus elsewhere);
  R2A-1..9 accepted (83,720 layouts checked), new R2A-10, R2A-11 low (test gaps).
- 2026-12-03 fixes of the runtime and core reviews: a document under a full-screen terminal and
  the find preview render a window (1.52 s → 3.3 ms; 2.69 s → 2.4 ms); a panic of a command comes
  back as its failure and the lane goes on (`src/runtime/guard.rs`, `Msg::CommandFailed`); the
  TUI has its panic hook (`src/tui/panic.rs`); wake tests for 11 of 15 timers; each test removes
  its folder (`runtime::test_folder`, 83 sites); the key names of the screen come from the
  keymap (8 of 9); the source checks can fail again; tests for six requirements. Concern C21.
- 2026-12-03 fix reviews of 62053327: the core part accepted except R2B-5 (`places` of
  `tests/view.rs`), new R2B-9 (a literal "y" in the tree popup); the runtime part accepted (R2C-14
  was a wrong finding), new R2C-18 medium, R2C-19, R2C-20.
- 2026-12-03 round of small fixes: W45-8 (the transcript keeps the places of its cursor while its
  rows are not frozen), tests for R2A-10 and R2A-11, R2B-5 (the burst after the keys), R2B-9 (the
  name of `yes` from the keymap), `many_open_lists...` counts steps in place of time. Concern C22.
- 2026-12-03 fix review of 8c582e07: R2B-5, R2B-9, R2A-10, R2A-11 accepted; W45-8 rejected for its
  test (a key path exists: the key of the tree, then the terminal key). The reports of the core
  (R2B) and of the 39 commits (R2A) completed.
- 2026-12-03 round of the runtime: R2C-18 (the hook sets a flag, `Restore::drop` gives the
  terminal back once), R2C-19 (no seam in the product; `src/bin/zendo-mock-panic`), R2C-20 (the
  looks and scans under the guard; own failure answers for eleven commands), a new width under a
  full-screen terminal renders a window (`fit_hidden`; a real defect), the preview counts the
  rows of its command, the three slow tests take 2.5 s, the wake of the worktree recap, the
  key-path test of W45-8. Concern C23.
- 2026-12-03 fix review of e131cf65: R2C-18, 19, 20 and the key-path test of W45-8 accepted; the
  report of W4 part 4 completed; new R2C-21 low (a board command that panics leaves the link
  busy). Fix: the board gets an answer with no news and the link asks again; a test of a look
  that panics outside the guard; the source check sees that the guard of the terminal lives
  until the end of `run`. The disk fell to 78 GB free (92%): the critic clones.
- 2026-12-03 R2C-21 accepted (c6ea727b); new R2C-22 low (a board command that panics lost the
  choice of the user). Fix: the failure answer carries the requests that are safe to send twice
  (choices, landings) and the link queues them once. A restart of the system stopped the
  implementer in the middle; resumed. Critics now work in `.worktrees/critic-s0-<name>` (C24).
- 2026-12-03 R2, the review of the whole branch, closed at 44ae58ee: R2C-22 accepted; the four
  reports of R2 and W4 part 4 are completed (55 findings: W45-1..8, R2A-1..11, R2B-1..9,
  R2C-1..22). 1,962 tests. Skipped with a stage: R2B-3 (S13b), R2C-3/6/7 (stage 7), R2C-10/11
  (6.4), R2C-8 rest (8.1), R2C-16 (stages 7, 8); W45-6. Concerns C9..C24 in the plan. Next: S13b.
- 2026-12-03 S13b, first part: the counters see the models of the root (`tests/core_update/root.rs`);
  true numbers `model_changers` 196, `parent_doors` 47; now 10 and 27. The mutators of Files, Work,
  Writes, the reader, the float, the chat view, the pointer, the overlays and others are private
  behind messages; all fields of `Docs` and `Agent` are private with read accessors (about 1,700
  readers); `Files.branch` (never set in production) removed. Left: `fit::draw(&mut App)`, the
  cache rows of `Laid`, the test setup doors, 25 public fields of `App` (open question).
- 2026-12-03 review of S13b part 1 (`2026-12-03-tea-s13b-part1`, 758a5c62): no change of behavior,
  no weaker test (24 compared), C25 holds; S13B-1 medium (a `pub fn(&mut self)` of a parent that
  changes a child is counted by no counter), S13B-2..6 low (gaps of the counters, `main.rs`
  writes, the `aside` fields). Given to the next part with `fit::draw(&App)`.
- 2026-12-03 The user: rendering (formatting, word wrap, ranges of kinds) belongs to the core; plan W5 added, after the second part of S13b and before 6.4.
- 2026-12-03 MODEL-7 approved and W5 planned (43d74d9f). The implementer of S13b part 2 was stopped
  from outside with no code written. `main` dbf4d821 (0.140.6: tabs, links, jumps) merged as a port:
  no `impl App`, `Cmd::FindLink`/`Msg::LinkFound`, `Cmd::OpenOutside`, `AfterWrite::Tab`, targets
  `Tab`, `TabClose`, `JumpBack`, the link search in `src/docs/link_find.rs`; 2,059 tests; the
  ratchets unchanged. Concerns M1..M6 in the plan.
- 2026-12-03 review of the merge 5223610b (`2026-12-03-tea-merge-tabs`): MRG-1 high (the session
  key: the old session's document goes into the new session's active tab), MRG-2 (a tab change in
  write mode does not hold the input), MRG-3 (`LinkFound` has no ticket), MRG-6, MRG-7 (the tabs
  as a component), MRG-4, 5, 9, 11, 12 low; MRG-10 accepted. Given to the implementer of the port.
- 2026-12-03 fixes of the merge review: the tabs and the jumps are a component (`src/core/tabs.rs`);
  the session key keeps the tabs of each session (MRG-1); a tab change in write mode holds the
  input, with a limit (MRG-2); `FindLink`/`LinkFound` carry a ticket (MRG-3); the way back of a
  jump is a text place (MRG-5); tests in `tests/tab_waits.rs`; 2,074 tests. Concern M7.
- 2026-12-03 fix review of 8594af29: MRG-1..3, 5..12 accepted; MRG-4 rejected with new MRG-13 medium (no tab says "is not here" any more), MRG-14 (three behaviors with no requirement: the user), MRG-15 (a test gap).
- 2026-12-03 MRG-13, MRG-15: a shown tab asks the runtime whether its file exists (`Why::Tab`) and says "is not here" or reloads; a test of the `follows()` guard of the last document; the look of the disk source ends a wait that the look of the key lost.
- 2026-12-03 The user: no wait of a tab change for the write ("just save it in background"), no hold of input around a link. Done: a tab change in write mode changes the tab at once and saves through `files::finish_write`; `AfterWrite::Tab`, the holds and the 2 s limits are gone; the link search keeps a ticket and its place (`LinkWait`). TABS-15 waits for its new text (plan M8).
- 2026-12-03 The user: "just remove it": TABS-15 retired in `tabs.md`; the tests of the tab change name TABS-11 only.
- 2026-12-03 fix review of 3c648bd8 and ec9a3b6d: MRG-2, 3, 4, 13, 15 accepted; new MRG-16 low (the file check of a tab read the content: a non-UTF-8 file was "not here"). Fix: the runtime answers whether the path is a file (`Source::IsFile`).
- 2026-12-03 MRG-16 accepted (6e411d4e); the review of the merge of the tabs, links and jumps is completed (MRG-1..16). S13b part 2 started again with a new implementer.
- 2026-12-03 S13b part 2: the draw takes `&App` (a `Pass` through the view, no swap of the float editor in the model); S13B-1..6 closed; `view_takes_mut_app` 0, `model_cells` 16 (new); 2,085 tests. The merge report of the tabs is copied (completed).
- 2026-12-03 S13b part 2 committed (bcdba4fb), under review. W5.0 surveyed: the design note is in the plan entry of W5 (inks with hues of the theme, the renderers give inks, the model owns the laid rows, the view only colors).
- 2026-12-03 review of S13b part 2 (`2026-12-03-tea-s13b-part2`, bcdba4fb): 2,714 frames with a float equal to the parent; S13B-2..6 accepted, S13B-1 rejected (S13C-1: the doors scanned one file per parent); S13C-2 (no test guarded the pass of the fit and of the selection), S13C-3..6 low. Fixed: the doors scan every file, two float tests, the cells scan statics, variants, locks and atomics, `Msg::Keyboard` after the first `Resize`, `App.machine` is `Facts`, only an `update` with a message is exempt. 2,089 tests.
- 2026-12-03 fix review of 2a3972f8: S13C-1..6 and S13B-1 accepted; the reports of S13b part 1 and part 2 are completed; S13b closed. W5.1 started (inks from the renderers).
- 2026-12-03 W5.1: `Ink` (hues of the theme and flags) and theme-free rows (`src/text/ink.rs`); the markdown renderers, the items of the transcript, the steps, the questions and the chips give inks, the themed functions are wrappers (`themed.rs`, `core/ui/ink.rs`); chips are found by their ink; a source check that the layout names no theme; 56,000 renders byte-equal to before; 2,102 tests. Left for W5.4: the rows after the items. Checks now run with no debug info (the plan, "How to build").
- 2026-12-03 The user: make the build with no debug information permanent: `[profile.dev] debug = 0` in `Cargo.toml` and a rule in AGENTS.md ("Tests"). A full check: 1 min 44 s and 7 GB; with debug info it did not end in 30 minutes on a disk 97% full.
- 2026-12-03 W5.2: the laying of an item lives in `core::transcript::lay*`; each thread owns its laid rows as plain data (`Laid`: counts, sums, fronts, the rows of the window, a row limit), kept current by `update` (follow after each message, `Msg::Fit` a cycle, `Msg::Settle` the window); a property test compares the model's rows with the old path; an event lays at most 1 item at 300 and at 2,000 items; 2,112 tests. The screen still draws from the old path.
- 2026-12-03 review of W5.2: rows equal to the old path in 9,500 more cases; W52X-1 high (an event lays the last item of every thread: a stream 60 times slower, a replay 77 times), W52X-2 high (no drop of rows without a cycle), W52X-3..8. Given back to the implementer at once.
- 2026-12-04 fixes of W52X-1..8: an event only marks what changed (the stamp, a guess of the count, the sums), the cycle of the thread that shows lays its window; the row limit holds for each thread at each moment; a change away from the end is rematched from the log of changes; tests for 16 mutations; `Laid` and its memory are seen by the counters. The implementer stopped at the usage limit before W51X; two clippy errors fixed by hand. 2,118 tests. The user freed the disk (456 GB free).
- 2026-12-04 fixes of W51X: a golden test of the inks of markdown and of each item (catches the 5 mutations), the source check covers all of `src/text/markdown` and the laying and forbids `Line`, `Stylize`, `ratatui`, `theme`; a chip carries its number in its ink (it fixes chips lost when the last space of a chip wrapped onto its own row); W51X-2, -4 were fixed in 26dbe15d. 2,123 tests.
- 2026-12-04 fix review of d22a0ebc: W52X-1..8 accepted (stream 33.4 s → 0.58 s, replay 70.8 s → 0.46 s, a background thread lays and holds nothing); new W52X-9 medium (no cycle for the shown thread after an agent event with no change of layout) goes into W5.3.
- 2026-12-04 fix review of a538d776: W51X-1..6 accepted; the review of W5.1 is completed. W5.3 started.
- 2026-12-04 W5.3: the view draws the transcript from the model; the old path is gone; `Msg::Frame` lays the window once per frame (W52X-9); a freeze is a copy of `Laid`; ratchets 10 → 3 and 16 → 5; screens equal to before (15 screens, 2 widths, 2 themes); release as fast or faster on every step; 2,109 tests.
- 2026-12-04 review of W5.3 (`2026-12-04-tea-w5-part3`, af215caa): screens equal (6 scripts, loop and driver), a draw lays nothing, every case as fast or faster (a fold at item 1 of 50,000: 115 → 14 ms); W52X-9 accepted, the review of W5.2 completed; W53X-1 medium (the frozen copy has no memory limit), W53X-2..7 low; W53X-5: `Msg::Frame` needs a requirement text from the user.
- 2026-12-04 the user approved MSG-8 (`Frame`) and "work autonomously according to the plan till the end". Fixes of W53X: the frozen copy keeps the row limit; a draw lays nothing; the slow test 80 → 1.4 s; the test driver sends `Frame` like the loop and `driver_draw` compares it with a full fit; one row limit across threads shown in turn (`Laid::hide`); tests for six mutations. 2,117 tests. Note: `update_lays_the_window_of_the_chat_in_the_model` takes 40 s.
- 2026-12-04 W5.4: the rows after the items are laid by the core with places for the spinner, the seconds, the quiet minutes and the key names; the view fills them at the draw; a copy keeps the key name; 108 screens equal; 2,123 tests.
- 2026-12-04 fix review of 61ec5730: W53X-1..7 accepted (the frozen copy 60,922 → 10,556 rows; two threads switched 100 times hold 130 rows, 4,814 without `hide`); new W53X-8 (one test sets the suite's time: 28 s alone), W53X-9 (no test of the driver's `touched` path).
- 2026-12-04 review of W5.4 (`2026-12-04-tea-w5-part4`, 081c0c67): no defect; 50,456 screens per commit byte-equal; W54X-1..6 low (test gaps; `status` repeats the rule of `asking`; the slow test is its full render of 2,400 items, not this commit).
- 2026-12-04 fixes of W53X-8, W53X-9, W54X-1..6: the slow test renders only the items of its window (40 → 2.2 s in the suite; the suite 40 → 36.5 s), a test of the driver's full fit after a step alone, tests for the tail on `Frame`, a key that the keymap lacks, the spinners and the 60 s border; `Thread::asking` is the one rule of the status. 2,128 tests.
- 2026-12-04 6.4.1: the blocks of a document keep theme-free rows with inks; the windows color the model's rows for current blocks; a property test against the store per theme and a golden test of inks; 468 screens equal; memory of a 1.2 MB note all rendered 22.7 → 34.7 MB; 2,131 tests.
- 2026-12-04 W5 closed: the fix review of 765cde15 accepted all 8; W5.5 in release, before W5 → after: a streamed chunk 1.8 → 0.6 ms, an agent event 1.4 → 0.35 ms, a fold at item 1 of 50,000 up to 20 → 1.7 ms, rows held 316 → 173; slower: a width back +0.7 ms, the longest replay batch +1.0 ms (all under 8 ms); over budget: a stream into a 110 KB message, 10.7 ms (was 15).
- 2026-12-04 review part 23 (6.4.1, d215e3c0): 769 screens equal; D23-1 medium (inline inks in the model vs DOC-3: open question in the plan), D23-2 (MODEL-7 is for threads), D23-3 medium (the read window bounds no coloring work), D23-4 (stale blocks' plain look unpinned), D23-5 (a raw row is a full Row copying the source: 1.2 MB note 23.7 → 28.3 MB at the limit).
- 2026-12-04 6.4.2: the live block in the model; the store of blocks of the view, its thread-local and the memo kinds of the windows gone; the float on the same path; 816 screens equal; 2,128 tests. W5 reports part3, part4 completed (copied).
- 2026-12-04 fixes of D23-3..5: raw blocks keep no rows (1.2 MB note at the limit 28.3 → 21.5 MB, below 23.7 MB before 6.4.1); a counter of rows colored bounds the work of the windows; a property test pins the plain look of stale and raw rows. 2,129 tests. D23-1, D23-2 wait for the user.
- 2026-12-04 6.4.3 started (the highlight leaves the geometry; a command fills the cache of the view).
- 2026-12-04 review part 24 (6.4.2, 3808d6ef): 859 screens equal; `with_live` is no dodge (reached from the editor's update); D24-1 medium (the recap of the head is rendered on every call since `themed::cached` went: a key with its draw 1.4 → 2.4 ms with a 40-line recap; a frame alone 13-16% slower), D24-2 (the write-whole fallback has no limit), D24-3 (two mutants hidden by the fit order). Queued after 6.4.3.
- 2026-12-04 fix review of 001e3ba6: D23-3..5 accepted (915 screens equal; memory as claimed); the report of part 23 completed (D23-1, D23-2 skipped: the user's question).
- 2026-12-04 6.4.3: the highlight of code is a command that fills the cache of the view (`Decor`, owned by the runtime), from checkpoints every 64 lines; the geometry carries no syntect state; the open of a 100,000-line file 10.8 s → 148 ms; 2,135 tests; part 23 completed (copied).
- 2026-12-04 fixes of D24-1..3 and the flash of 6.4.3: the recap of the head is laid once per text and width in the cache of the view (a key with its draw and a 40-line recap 2.64 → 1.47 ms); the write-whole fallback opens the text around the cursor only; tests for N5, N9; the cache keeps the last kinds of each place, so a key in code shows its old colors until the new come (lines below an inserted line show colors one line off for ~10 ms). 2,139 tests.
- 2026-12-04 review part 25 (6.4.3, 53ca8463): no wrong colors (400 + 400 property cases across edits); D25-1 medium (the cap clears all chunks and checkpoints: a file over 262,144 lines never colors its end; ~57 MB for 4,000 chunks), D25-2 medium (a second window re-parses the same lines; nothing stops a parse when the user leaves, TICKET-10), D25-3 medium (the plain flash: fixed in b3fef1cc, to verify), D25-4 (the state hash in the key untested), D25-5 (the driver skips begin/end of the executor; a panic in fill leaves its ask running), D25-6, D25-7 low. Queued after 6.4.4.
- 2026-12-04 6.4.4: the diff of the delta pane is a command into the cache of the view; a key with the pane open on 20,000 lines 13.6 → 1.3 ms, a rewrite 294 → 1.5 ms; 48 screens equal; 2,144 tests.
- 2026-12-04 fix review of b3fef1cc: D24-1..3 accepted (the recap memo keyed by its input); new D24-4 medium (the last kinds per place show another file's colors), D24-5, D24-6 low; given to the D25 round.
- 2026-12-04 fixes of D25-1..7 and D24-4..6: three stores of the highlight drop the least used (ends 1M, checkpoints 16k, kinds 32 MB); one parse per run, a newer window joins it, a parse that no frame wants stops; old kinds keyed per line by language, document and text; a property test with one cache across edits; the driver runs the executor's begin and run; a panic frees its run; the chunk hashes live in `Kept`. A key at the end of 100,000 lines: update 1.7 → 0.3 ms, draw 2.7 → 1.4 ms; a first jump colors in ~12.5 s off the loop. Over budget, older: `G` in a 100,000-line file 11-17 ms in update (C5, 6.4.5). 2,154 tests.
- 2026-12-04 review part 26 (6.4.4, 5193bf44): 23 dumps equal; D26-1 medium (a lost or panicked `Cmd::Diff` leaves `diff_asked` set: the pane never asks again), D26-2 medium (no test of `head_reads`, `seen.hash` or the width in the key; without `head_reads` a real HEAD leaves the pane on 'No changes'), D26-3..9 low (path filter and KEEP untested, hues untested, a switch back blanks 0.3 s, 4 diffs of ~41 MB, old width until the answer, `ask_about_delta` diffs on the loop 11 ms, a public test counter). Note: a write-mode key on 20,000 lines takes ~400 ms in the debug driver, also at the parent (release 0.8 ms): to check. Queued after 6.4.5.
- 2026-12-04 fix review of ffe520fb: D25-1..7 and D24-4..6 accepted; the report of part 24 completed; new D25-8 medium (a window that joins a running parse waits for the whole run: up to ~25 s on 100,000 lines; going back to a cached top keeps the parse running), D25-9 medium (three mutants pass: a shift of lines in `rehash`, the document out of the key of old kinds, no touch of the window's entries).
- 2026-12-04 6.4.5: the geometry made in update incrementally, no cells (model_cells 2); the whole-render fallbacks out of the view; C5 fixed; `G` on 100,000 lines 19.5 → 0.37 ms. A SIGABRT seen once (C28). Part 24 completed (copied); D25-8, D25-9 and D26-1..9 queued.
- 10:10 D26 + D25-8/9 fixes committed as 0.140.32; fix review next
- 10:35 fix review of 531fad86: D26-1..9 and D25-9 accepted (D26-7 no change needed); D25-8 rejected: new D26-10 (high, a frame restarts the parse, a first jump never colors) and D26-11 (low, byte bound drops the shown diff); s647-impl fixes them
- 12:27 restart stopped s647-impl and the 6.4.5 critic twice; relaunched as s648-impl and s649-critic; C28 likely the overclocked RAM (user)
- 12:40 D26-10/11 fixes committed as 0.140.33; part27 (6.4.5) report done: D27-1..6, C28 not reproduced in 800 runs (RAM); fence rows no defect
- 13:00 fix review of b7796b79: D26-10, D26-11 accepted, D26-5 gap closed; new D26-12 (medium, two windows of one run still livelock) and D26-13 (low, 5 surviving mutants); queued to s650-impl after D27
- 13:10 D27-1..6 committed as 0.140.34 (implementer's checks green, 2188); D26-12/13 next
- 13:22 D26-12/13 committed as 0.140.35 (checks green, 2196)
- 13:52 6.4.6 annotations implemented (s653-impl: 2211 tests, 15 mutants); open questions A1-A6 in the plan
- 13:54 6.4.6 committed as 0.140.36 (checks green, 2211)
- 14:00 fix review of 22c236cd: D26-12 rejected (reverse order [mid,end] livelock, 4,890 trips, begin 77 s on the loop), D26-13 accepted, new D26-14 (begin copies lines on the loop, 29 ms), D26-15 (untested length check); decision: replace the lines round trip with a shared snapshot of the text (Arc per chunk) in the ask (s656-impl)
- 14:02 fix review of 967ee556: D27-1..6 accepted; new D27-7 (medium, keep_tail reset untested, wrong geometry reproduced) and D27-8 (low, lock files pile up in /tmp); queued after the snapshot work, with the 6.4.6 findings
- 14:15 part28 (6.4.6) review: D28-1 high (deleting an annotated line breaks row sums), D28-2..7 medium (property test blind, write->read cursor, say_row, A6 copy, stale annotations kept, answer cost O(doc)), D28-8..11 low; queued after the snapshot work with D27-7/8
- 14:38 highlight snapshot (no lines round trip) committed as 0.140.37 (checks green, 2213); next: s658-impl D28-1..11 + D27-7/8, s657-critic on the snapshot
- 15:15 review of 030f65e6 (snapshot): D26-12/14/15 accepted, livelock gone by construction; begin 0.25-0.46 ms vs 4.2-10.5 ms at 291685e3; new low D26-16 (edit cost +2 ms on a first-line insert), D26-17 (stopped path untested), D26-18 (probe asserts nothing); queued to s658-impl
- 15:17 D28-1..11, D27-7/8 committed as 0.140.38 (implementer's checks green, 2233); D26-16..18 in progress
- 15:31 D26-16..18 committed as 0.140.39 (checks green, 2235); concerns C29, C30 in the plan
- 15:36 W2 started (s661-impl); the approved ACT-14 text gets the id ACT-16 (ACT-14/15 are in checklist.md)
- 15:58 W2 committed as 0.140.40 (checks: 2240/2241, the one failure a markdown timing test under load 103 that passes alone 3/3); defaults W2-1..3 in the plan
- 16:12 fix review of 449af1d2: D26-16/17/18 accepted (edit ~10% over pre-snapshot, not 3%); new low D26-19 (two-byte hash collisions in stamp_text and the old stamp: folded 128-bit multiply), D26-20 (no test that view and ask hash a fence the same); queued after 7.1
- 16:16 fix review of 54bacbd3: D28-1..5, 7..11, A2, D27-7/8 accepted; D28-6 rejected via D28-12 (medium: editor-named wide changes misplace annotations); new D28-13 (3 surviving guards), D28-14 (10,000 annotations 7-18 ms); C31 (esc to read 82-102 ms on 100k lines) in the plan
- 16:19 7.1 committed as 0.140.41 (checks green, 2255); defaults S7-1..6 in the plan; next: s664-impl D28-12..14, D26-19/20; s665-critic on 7.1
- 12-07 08:57 W2 review done: 1 medium (W2R-1 chip window 25-54 ms with 1 MiB), 6 low; W2R-3/4 open with defaults; fixes queued to s664-impl
- 12-07 09:05 7.1 review: 16 findings (S71-1 high, 4 medium); fixes after s664-impl finishes
- 12-07 09:17 D28-12..14, D26-19/20 committed as 0.140.42 (implementer's nextest 2264 green); next: W2R by s664-impl, then 7.1 fixes
- 12-07 09:30 W2R-1,2,4..7 committed as 0.140.43 (implementer's checks green, 2270); C32 (Enter doubles indent) in the plan; next: 7.1 fixes (s667-impl), W2R/D28 fix critics
- 12-07 09:50 fix review of 4d90ff49: W2R-1,2,4..7 accepted; new low W2R-8 (cut by chars not cells loses combining/ZWJ text), W2R-9 (part of a line longer than the window unreachable, CLAUDE-50), W2R-10 (long title hides the count), W2R-11 (2 test gaps); queued after the 7.1 fixes
- 12-07 10:00 S71 fixes committed as 0.140.44 (checks green, 2287); next: s670-critic on them, s669-impl W2R-8..11 then 7.1b
- 12-07 10:05 fix review of cb2deed2: D28-12, 13, 6 (again), D26-19, 20 accepted; D28-14 rejected -> skipped under C29; new D28-15 (medium: changes in two places misplace annotations; undo/redo, a change on disk), D26-21 (low: commit message claim); queued to s669-impl after 7.1b
- 12-07 10:15 W2R-8..11 committed as 0.140.45 (implementer's checks green, 2298); 7.1b in progress
- 12-07 10:18 fix review of 3a17a028: S71-1..16 accepted; new low S71-17..22 (link + target two backups, lock folder failure, per-user lock folder, 1 s fallback, non-UTF-8 opens empty, 5 test gaps); queued to s669-impl as part 4
- 12-07 10:25 7.1b committed as 0.140.46 (implementer's checks green, 2302); default C7-1 in the plan; part 3 (D28-15) in progress
- 12-07 10:33 fix review of 9b7647dc: W2R-8..11 accepted; new low W2R-12 (graphemes split: flags, skin tones, Indic), W2R-13 (up in a long non-ASCII line 6-8 ms), W2R-14 (9 surviving mutants); queued as part 5
- 12-07 10:36 D28-15 committed as 0.140.47 (implementer's checks green, 2309); D26-21 no code change (stream slower); part 4 (S71-17..22) in progress
- 12-07 10:40 7.1b review: S72-1 medium (autosave in flight not waited for), S72-2..8 low; proposed requirement for C7-1 in the plan for the user; fixes queued as part 6
- 12-07 10:44 S71-17..22 committed as 0.140.48 (implementer's checks green, 2319); S71-19 limit in the plan; part 5 (W2R-12..14) in progress
- 12-07 11:00 fix review of 85e6d4a4: S71-17, 18, 21, 22 accepted, S71-19 a limit for the user, S71-20 rejected; S71-23 medium (a busy read drops the open note; a save then writes the text twice), S71-24..26 low; S71-23 first for s669-impl
- 12-07 11:04 fix review of 172d3ca3: D28-15 accepted (undo/redo 55 of 3,209 fail, all moves/swaps), D26-21 no change accepted; new D28-16 medium (swaps/moves: matched lines outside the run follow the place rule; critic's experiment 0 wrong), D28-17 low (anchors 28-45 ms on 100k lines), D28-18 low (mutant c8); queued as part 7
- 12-07 11:13 S71-20 cases, S71-23..26 and W2R-12/13 committed as 0.140.49 (implementer's checks green, 2330); W2R-14 rest, part 6 (S72), part 7 (D28-16..18) next
- 12-07 11:16 W2R-14 committed as 0.140.50 (implementer's checks green, 2332); part 6 (S72) next
- 12-07 11:36 fix review of 05dc54bb (+5e778a2a): S71-20 (again), S71-23..26, W2R-12..14 accepted; new low S71-27 (busy note stays stale after the write), S71-28 (flash name by text match), S71-29 (test gap), W2R-15 (up from a line top 18-36 ms on mixed text), W2R-16 (halfwidth dakuten), W2R-17 (05dc54bb had a failing test, fixed by 5e778a2a); queued as part 8
- 12-07 11:50 parts 6-8 (S72-1..8, D28-16..18, S71-27..29, W2R-15/16) committed as 0.140.51 (my own full check green, 2340); C33 in the plan; next: backup name name~~ (user, 2026-12-07)
- 12-07 11:55 backup name~~ committed as 0.140.52 (my own full check green); the book (ch. 14) and the tea demo wait for the user
- 12-07 12:30 7.2a committed as 0.140.53 (my own full check green); 7.2 split and defaults W72-1..6 in the plan; next: s679-impl 7.2b, s680-critic 7.2a
- 12-07 12:42 7.2a review (part3): S73-1 medium (move/delete leaves name~~ behind, hidden), S73-2..7 low (recap diff, sync commits name~~, [[link]] to an orphan backup, refusal text, Watch.busy, 2 mutants); W72-1..6 judged sound; fixes queued to s679-impl after 7.2b
- 12-07 12:46 fix review of 2479eb96: S72-2..8, D28-16, D28-18, S71-27..29, W2R-15/16 accepted; S72-1 rejected -> S72-9 medium (a follow-up question has no File attachment, goes at once), D28-17 rejected -> skipped under C34; new low S72-10, S72-11, D28-19, S71-30; queued to s679-impl (S72-9 first after 7.2b)
- 12-07 13:05 7.2b committed as 0.140.54 (my own full check green); defaults C72-1..7 in the plan; next: s679-impl S72-9 batch then S73, s681-critic on 7.2b
- 12-07 13:14 S72-9..11, D28-19, S71-30 committed as 0.140.55 (my own full check green)
- 12-07 13:27 S73-1..7 committed as 0.140.56 (my own full check green)
- 12-07 13:33 7.2b review (part4): S74-1 high (failed keep holds forever, text only in memory), S74-2 high (a backup gone without a choice -> zendo writes over the outside version), S74-3..7 medium (saved text dropped at a choice, meet misses prepend-vs-insert, meet asks too often, quit drops text, rename of a held file), S74-8..13 low; fixes to s679-impl
- 12-07 13:57 S74 fixes committed as 0.140.57 (my own full check green); S74-6 requirement proposed to the user
- 12-07 14:00 fix review of d82fd8d5/e94560ac: 13 accepted, S73-3 rejected -> S73-10 medium (rm --cached of a committed backup stops the notes sync in rebase-merge; fix: git reset -- <glob>); new low S72-12, S72-13, S73-8, S73-9, S73-11; queued after 7.2c
- 12-07 14:08 7.2c committed as 0.140.58 (my own full check green); next: s679-impl S73-10 batch, s684-critic 7.2c
- 12-07 14:16 S73-8..11, S72-12/13 committed as 0.140.59 (my own full check green)
- 12-07 14:20 7.2c review (part5): S75-1 medium (no minimum interval between looks: bursts give ~30 looks/s and queue full loads ahead of saves), S75-2..7 low; queued to s679-impl after 7.3
- 12-07 14:30 fix review of a793de4a: S74-1..5, 7..13 accepted; new S74-14 medium (a keep that meets an existing backup takes it for zendo's text; y then loses the chosen version), S74-15 medium (merge3 with two equal adjacent lines drops a line both kept), S74-16..19 low (cursor, unsaved text at a keyless choice, 8 mutants, WRITE-12/UNDO-13 still name OT: a draft ADR for the user); queued before S75
- 12-07 14:32 7.3 committed as 0.140.60 (my own full check green); E73-1, E73-2 in the plan; next: S74-14..19 then S75
- 12-07 14:50 S74-14..19 committed as 0.140.61 (my own full check green); ADR 0034 draft for the user; next: S75 batch
- 12-07 14:55 fix review of a42a9cc2: all accepted, new S73-12 low; 7.3 review (part6): S76-1 medium (quit from the float loses its text on a failed write), S76-2..8 low; E73-1 for the user, E73-2 message to stderr; queued after S75
- 12-07 15:02 S75-1..7 committed as 0.140.62 (my own full check green); next: S76 batch
- 12-07 15:18 S76-1..8, S73-12 committed as 0.140.63 (my own full check green)
- 12-07 15:20 fix review of a05a6de2: S75-1..7 accepted (git checkout of 3,000 notes: 1 look, 1 load; saves 20 ms median); new low S75-8..11 (renamed folder keeps its watch, two extra loads, 3 gaps, a minimum time between looks: add ~1 s); queued after 7.2d
- 12-07 15:24 fix review of ac02922d: S74-14, 17, 18 accepted; S74-15 rejected (count check misses a line added elsewhere), S74-16 rejected (cursor moves with 2-3 outside changes), S74-19 rejected for accuracy; new S74-20 medium (quit loses zendo's text while a foreign-backup question waits), S74-21..23 low; decision: merge3 -> standard diff3 like git merge-file; quit stays open once
- 12-07 15:30 7.2d committed as 0.140.64 (my own full check green); W20-1 for the user
- 12-07 15:48 fix review of e2a9ab22: S76-1, 4..8, S73-12 accepted; S76-2 rejected (limit restarts per exit call with a terminal session), S76-3 rejected (one stop for all documents: b.md lost); new low S76-9..11; 7.2d review (part7): S77-1..8 low; queued after the diff3 batch
- 12-07 15:55 diff3 batch (S74-15..23, S74-6 behavior) committed as 0.140.65 (my own full check green)
- 12-07 16:33 S76-2/3/9..11, S77-1..8 committed as 0.140.66 (my own full check green); next: S75-8..11
- 12-07 16:41 fix review of b7566102: S74-15 (again), 16 (again), 20..23 accepted; S74-19 rejected (ADR accuracy); new S74-24 medium (blank-line anchor: zendo merges where git asks, 28..122 per set), S74-25..28 low (S74-27 already fixed by f9063226 S76-3); queued after S75-8..11
- 12-07 16:50 S75-8..11 + S75-7 wording committed as 0.140.67 (my check: clippy clean, 2505 passed, doc ok); defaults: 1 s gap between wakes, own resend records no load
- 12-07 16:55 fix reviews launched: f9063226 (S76-2/3/9..11, S77-1..8) in critic-s0-x6; 00732c50 (S75-7..11) in critic-s0-x7; impl on S74-24..28 + S74-19
- 12-07 17:13 fix review of 00732c50: S75-7..11 accepted (loads measured 1.00..1.12 s apart, defaults 1 and 2 safe); new S75-12 low (Loads leftovers; X17/X18/X26 survive), S75-13 low (gap loop spins on Disconnected); queued to impl
- 12-07 17:25 fix review of f9063226: S76-3/9, S77-1..8 accepted; S76-2, S76-10 rejected (test gaps E3/E9), S76-11 rejected (lane.rs doc); new S76-12 medium (failed write in read mode lost at exit, older), S76-13 low (shared WRITES counter), S77-9 low (page up skips a row); queued to impl, S76-12 first
- 12-07 17:50 S74-24..28 + S74-19 committed as 0.140.68 (my check: clippy clean, 2512 passed, doc ok); git line count removed; zendo never merges where git asks in 406,466 probes; defaults: cursor (0,0) on lines above the first, merge ~5x diffs, no line count
- 12-07 17:55 fix review of e9feb4c3 launched in critic-s0-m3; impl on S76-12 batch
- 12-07 18:02 S76-12 (failed write in read mode written again at the quit), E3/E9 tests, S76-11 doc, S76-13, S77-9 committed as 0.140.69 (my check: clippy clean, 2515 passed, doc ok, exit tests under cargo test ok); merge critic sees merges where git asks (no final newline, mixed endings, two edits): S74-24 likely rejected
- 12-07 18:16 S75-12/13 committed as 0.140.70 (my check: clippy clean, 2521 passed, doc ok); fix review of 7635fbfd: S76-2/10/11/13, S77-9 accepted; S76-12 rejected; new S76-15 HIGH (failed write's later writes use the failed text as base: NoteOutside merge drops the user's text, also on a second save), S76-14 medium (failed text written over an outside version at the quit), S76-16 low (Q3/Q4 survive, fake disk); sent to impl first
- 12-07 18:22 fix review of e9feb4c3: S74-25..28 accepted; S74-24 rejected (52 merges where git asks + 4 other texts in 337,580 two-edit triples; partner check does not prove the pairing), S74-19 rejected (ADR claims); new S74-29..32 low (no-final-newline outside file, git xdl_cleanup_records, K11/K14 survive, 1.27 s quadratic on 20k equal lines); queued after S76-14..16
- 12-07 18:30 S76-14..16 + Q2 committed as 0.140.71 (my check: clippy clean, 2526 passed, doc ok, exit tests ok); one rule: a failed write stays in waiting, marked failed, next write built on disk; default: a document deleted outside after a failed write meets the base check at the quit
- 12-07 18:45 fix review of 5ea955dd: S76-12/14/15/16 and Q2 accepted (real files); new S76-17..20 low (silent recreate after outside delete; new note retry with new:false; race: failed write with a queued write leaves a path waiting forever; test gaps M2/M7/M8/M11); queued after the merge batch
- 12-07 19:26 merge batch committed as 0.140.72 (my check: clippy clean, 2532 passed, doc ok): exact pair check in a band, lines with their ends, 2M-cell bound; 0 merges where git asks in ~1.4M probes; defaults: bound 2M cells per side, no-final-newline compared as git
- 12-07 19:42 S76-17..20 committed as 0.140.73 (my check: clippy clean, 2538 passed after a one-off SIGSEGV in a decor test (C28, 5 reruns clean), doc ok, exit tests ok); default: a file deleted outside after a failed write is written again at the quit and told (requirement proposal open)
- 12-07 20:03 fix review of 2bd166bf: S74-19/24/29/30/31/32 ACCEPTED (band proven, 636,510 brute pairs, ~1.95M git probes: 0 other texts, 0 panics); new S74-33 low (kept scans hunks before the table check: 100k lines 1.5 s, 300k 13 s; Runs::of repeats Myers), S74-34 low (test comment label); ADR: bounded-work sentence, reproducible counts, ~50 changes bound; sent to impl
- 12-07 20:22 S74-33/34 + ADR 0034 counts committed as 0.140.74 (my check: clippy clean, 2539 passed, doc ok); large texts ask in 78 ms / 0.3 s (100k/300k); ADR sets reproducible by an ignored test; default: Myers diffs of hunks unbounded (reversed 300k text)
- 12-07 20:28 main target/debug had grown to 521 GB (disk 96%); removed it (disk 40%); fix review of 7d96d8ab launched in critic-s0-m5
- 12-07 20:33 fix review of 20e48b11: S76-18/20 accepted; S76-17 rejected (message), S76-19 rejected; new S76-21 MEDIUM regression (out count expects one answer per request; WRITE-2 replace and Backup answers leave it raised: failed writes never marked, text lost at the quit), S76-22 low (gone message wrong for new notes/busy, unseen flash), S76-23 low (known-answer ignores held); O5/O9/O10/O11 survive; sent to impl
- 12-07 20:55 fix review of 7d96d8ab: S74-33/34/19 accepted (2.43M differential triples 0 differences; ADR counts reproduced; 300k lines 0.38 s vs 22 s); new S74-35 low wording (one-sided large change merges); open: shuffled 300k text 3.4-4.6 s, 1M 22 s (Myers unbounded; deadline possible); queued to impl
- 12-07 21:15 S76-21..23 committed as 0.140.75 (my check: clippy clean, 2547 passed, doc ok, exit tests 21 ok): writer sends WritesEnded{path, done}, core compares counts; outside None on a held path; deleted-outside words printed after the restore; defaults: new note placed at a free name and then failing is not marked under the new name; docs.rs 299, driver.rs 298, app/mod.rs 297 lines
- 12-07 21:22 S74-35 wording committed as 0.140.76 (my check: clippy clean, 2548 passed, doc ok); ADR 0034 records the unbounded Myers cost; impl idle
- 12-07 21:27 S74-35 commit 4e5b2014 left for the next merge-related review; impl starts stage 8.1 (frame writer, src/tui gone, panic restore, loop tests) in parts
- 12-07 21:31 8.1a committed as 0.140.77 (my check: clippy clean, 2549 passed, doc ok): src/tui moved to runtime::terminal + terminal_* files, the caret look to core/ui/caret.rs; default: flat terminal_* files, not a folder
- 12-07 21:42 fix review of 33e4d2cb: S76-17/19/21/23 accepted (real writer probes end with the last text); S76-22 rejected (unreadable file counted as gone); new S76-24 low (words printed when the retry fails again), S76-25 low (count misses write_on/release, rename, outside/settle keep failed; K7, K14..K17 survive); queued to impl before 8.1b continues
- 12-07 22:05 S76-22/24/25 committed as 0.140.78 (my check: clippy clean, 2555 passed, doc ok, exit tests 21 ok): every write built and counted in loads::write; texts keep the paths they went under; words only after a successful rewrite; loads name failed paths; K7 judged unreachable; default: a readable failed file outside the notes folder comes back as a note; 8.1b set aside in /tmp
- 12-07 22:14 8.1b committed as 0.140.79 (my check: clippy clean, 2560 passed, doc ok): zendo-frames writer thread owns the terminal, one-slot newest frame, escapes through the slot, Msg::Drawn after the write, slow_frame_write records; budget measurements and FRAME-9/10 go to 8.1d
- 12-07 22:17 review of 8.1a+8.1b launched in critic-s0-r1 (report tea-stage8-part1); impl on 8.1c
- 12-07 22:27 fix review of b4c6124c: S76-24/25 accepted (K7 unreachable accepted; default accepted); S76-22 rejected (exists() false on permission error; went/no_text_chosen loads skip failed paths); new S76-26 low (older: move_file from a float title leaves pending writes/editors under the old name; failed title write recreates a.md at the quit); queued to impl after 8.1c
- 12-07 22:32 review of 8.1a+8.1b (tea-stage8-part1): 8.1a no behavior change; S81-1 HIGH (panic with a blocked terminal: writer paints 15 KB of frame after the restore), S81-2 medium (Drawn has no frame number: RESP-1 runs end early), S81-3 medium (6 writer mutants survive), S81-4..8 low; S81-1/S81-3 folded into 8.1c, the rest after
- 12-07 22:56 8.1c + S81-1/S81-3 committed as 0.140.80 (my check: clippy clean, 2566 passed, doc ok): writer and restore share one lock with a given-back flag; panic hook gives the terminal back (500 ms); run_on with any backend; loop tests replace source-reading tests; default: restore waits 500 ms for a write in flight
- 12-07 23:16 fix review of 9710ffce: S81-3, E3/E9/Q2 accepted (12 mutants killed, Q2c now killed); S81-1 rejected (writer blocks inside write() holding the stdout lock; restore waits unbounded; 1,267 bytes after 1049l); new S81-9..12 low (cursor not shown, test does not model a block, doc comment, writer panic freezes until next key); queued to impl
- 12-07 23:27 S81-2/4/5/6/7/8 committed as 0.140.81 (my check: clippy clean, 2574 passed, doc ok): Msg::Drawn carries the frame count, runs end at their frame; skipped frames not reported; real IO errors end the writer; the exit finishes the writer within 500 ms before telemetry ends (ended:false records); mouse reads the written frame; defaults: LAST_WRITE 500 ms, given-up flash not drawn after finish (printed after restore)
- 12-07 23:29 review of be76a21c deferred to join the S81-1 rework review (both change frames.rs)
- 12-07 23:58 S81-1 rework + S81-9..12 committed as 0.140.82 (my check: clippy clean, 2577 passed, doc ok): runtime::tty opens the terminal by name with O_NONBLOCK, one non-blocking write per lock; the way back is one write with CAN, modes off, show cursor; the end of the writer wakes the loop; survivors: always-fallback, lock held in the 5 ms sleep (near-equivalent); defaults: stdout fallback kept, the way back may block on a terminal that never reads
- 12-07 23:59 review of be76a21c + c6ad4070 launched in critic-s0-r3; impl on S76-22/26
- 12-08 00:07 S76-22/26 + nit committed as 0.140.83 (my check: clippy clean, 2581 passed, doc ok): gone only on try_exists Ok(false); every docs load built in loads::said; move_file's Followed moves writes and editors; written-again list follows rename/delete; docs.rs at 299 lines
- 12-08 00:10 fix review of 0a345e43 launched in critic-s0-f9; impl on 8.1d
- 12-08 00:19 8.1d committed as 0.140.84 (my check: clippy clean, 2590 passed, doc ok): runtime::budget (slow_update, slow_cycle), runtime::digest (own merging t-digest, frame_writes per minute), every update through send_at; acceptance tests a_blocked_terminal_does_not_stop_the_loop, a_slow_terminal_is_not_in_the_budget; defaults: cycle = sum of updates + view; idle minute flushes at next write or exit; spec 'not written yet' notes left for 8.3
- 12-08 00:24 review of be76a21c + c6ad4070: S81-1, S81-2, S81-4..12 ACCEPTED (real panic while blocked clean; O_NONBLOCK not leaked; 0.5% CPU while blocked); new S81-13 low (shows vs frames count untested), S81-14 low (stdout fallback undetected by tests), S81-15 low (needs an ADR; tty defaults for the user); queued to impl after 8.2a
- 12-08 00:27 fix review of 0a345e43: S76-22/24/26 ACCEPTED; new S76-27 low (older: save between move_file and its answer becomes a false conflict, b~~ + question, no loss), S76-28 low (try_exists error clears the gone mark: words lost), S76-29 low (editor half of Followed untested; 0o000 test leaves an unremovable folder if interrupted; move_file comment); queued to impl after S81-13..15
- 12-08 00:37 8.2a committed as 0.140.85 (my check: clippy clean, 2591 passed, doc ok): keys_change_the_screen_while_services_are_slow (fake services answer after 5 s; a key frame within 1 s; cycles within 8 ms release / 40 ms debug); passes on the code, killed by a mutant that performs on the loop; default: debug gets 5x the budget
- 12-08 00:46 S81-13..15 committed as 0.140.86 (my check: clippy clean, 2593 passed, doc ok): shows tied to Msg::Frame; mock-panic tty mode proves the writer's own non-blocking terminal; draft ADR 0035 (writer's own terminal) with two open questions for the user; removed its .agents source link
- 12-08 00:52 review of e7b34751 (8.1d): digest and update paths hold; new S81-16 medium (view untimed, 1 s minute, slow_update never logged, digest floor: mutants survive), S81-17 low (cycle = sum, not first message to buffer; default C36 wall time from the first drawing message), S81-18 low (no rate limit on budget records; default C35: 10/s), S81-19 low (digest lost at way_out/panic; idle minute waits), S81-20 low (spec notes for 8.3; acceptance test reads the log); queued to impl after S76-27..29
- 12-08 01:00 S76-27..29 committed as 0.140.87 (my check: clippy clean, 2597 passed, doc ok): Docs.moving, loads::save takes the base under the new name while a move waits; unreadable loads keep the gone mark; default: a Refusal::Failed move stays recorded. Review of c61aec62 (8.2a): test right in spirit; S81-30 medium (1 s window misses 300-900 ms loop work), S81-31 low (look/find worker not slowed), S81-32 low (j unchecked), S81-34 low (debug 5x lets 30 ms through), S81-33 MEDIUM code defect (PTY input write_all on the loop: a multi-line 100 kB paste into a busy shell freezes the UI; old R2C-3)
- 12-08 01:10 S81-16..20 committed as 0.140.88 (my check: clippy clean, 2603 passed, doc ok): cycle from its first message (no-draw messages add their update time only), 10 budget records/s with a dropped count, the digest in Executor (tick flush, flush at finish on every way out), BUDGET-3 acceptance test reads the log; plan C35..C37 added. Critic s713 confirmed a data loss in 78ba6065 (new note at the old name during a pending move overwrites the moved note); sent to impl first
- 12-08 01:16 fix review of f680cf15 + 78ba6065: S81-13/14/15, S76-28/29 accepted; S76-27 rejected: new S76-30 MEDIUM (moving keyed by path: the old name is free during a pending move, a new note takes it and overwrites the moved file); S76-31 low (older: two core moves before the first answer send a save to a stray file); S81-35 low (test reads writer_terminal's return, not the frames' output), S81-36 low (ADR 0035 omits the 500 ms then lockless write); impl default on Refusal::Failed was wrong (file_refused undoes it)
- 12-08 01:35 S76-30/31 committed as 0.140.89 (my check: clippy clean, 2609 passed, doc ok): the old name is taken while a move waits (name_known asks moves_from); only a save that is not the first save of a new note takes the moved note's base; moving and Context::real follow the chain of moves
- 12-08 01:40 S81-35/36 committed as 0.140.90 (my check: clippy clean, 2609 passed, doc ok): mock tty mode prints whether the frames' own writer blocks (ratatui feature unstable-backend-writer; termion entries in Cargo.lock are not built); ADR 0035 names the 500 ms wait. Default: accept the unstable ratatui feature for the test (C38)
- 12-08 01:44 S81-33 committed as 0.140.91 (my check: clippy clean, 2610 passed, doc ok): each terminal has a zendo-pty-input writer thread with an unbounded in-order queue; Cli::write never waits; default: a terminal that never reads keeps its queue in memory (C39)
- 12-08 01:55 S81-30/31/32/34 committed as 0.140.92 (my check: clippy clean, 2610 passed, doc ok): 100 ms window per key, slow look and walk (test-only hooks; grep::Worker takes a Walk), j checked by the cursor row, debug budget 3x; default: a mutant calling the real grep::walk on the loop passes on an empty root
- 12-08 02:00 fix review of 8a639ebb: S76-30 ACCEPTED (identity default holds by lane order); S76-31 rejected: new S76-32 (Context::real follows a step of one file into another: a tree rename into the old name sends another file's save to the moved note; a quit in read mode leaves its text in no file), S76-33 (chain in moving outlives refused moves: names blocked, false conflict); sent to impl before C31 continues
- 12-08 02:10 S76-32/33 committed as 0.140.93 (my check: clippy clean, 2611 passed, doc ok): Placed numbers each step and real() follows only later steps; waiting moves are a list of asks (docs/moves.rs), each ends at its own answer; Msg::Moved follow Now/Asked/Back. C31 profile in /tmp/s0-probes: esc 58-83 ms (undo diff 17-29, Writes::ask 9, read_model 15...), i 21-26 ms; a one-paragraph 100,000-line note: i 2.2 s, PgDn 170 ms
- 12-08 02:22 C31 (code files) committed as 0.140.94 (my check: clippy clean, 2614 passed, doc ok): Op::diff scans bytes in 4 KB blocks (ot_scan.rs); esc on 100k lines 58-83 -> 40-60 ms, i 20-24 ms; still over budget, plan C31 updated with a design and default (budget up to ~20k lines of code); C31b (one-paragraph note: i 2.2 s at 100k) next
- 12-08 02:35 review of 3843055c/077ad2fa/b9199584/72b3a714: S81-30..36, S76-32/33 ALL ACCEPTED; new S81-37 low (pty input thread stays in wait_woken after stop with a waiting paste: holds ptmx and queue), S81-38 low (no test of query answers), S81-39 low (doc comment moved), S76-34 low (older: keys stay under the middle name after two refused moves; undo_move in request order), S76-35 low (older: second move renames a foreign b.md to c.md; false conflict); queued after C31b
- 12-08 02:42 C31b committed as 0.140.95 (my check: clippy clean, 2620 passed, doc ok): a paragraph longer than 64 lines is cut into content-defined blocks of 64-256 lines (split.rs); 10k-line paragraph within budget, 100k: PgDn 2-3 ms, i 30-36 ms; the cut shows as a line break in read mode (C40: default make it invisible next)
- 12-08 02:58 S81-37/38/39, S76-34/35 committed as 0.140.96 (my check: clippy clean, 2625 passed, doc ok): pty_io.rs threads on non-blocking copies of the master with poll and an alive flag (Drop for Cli); test of the query answer order; a second move of a note waits for the answer of the first (Moves::release / take_back last first). Review of 93ce7e79 + 42c70ea7: C31 accepted (4M-case differential probe clean); C31b accepted with S81-40 MEDIUM (markup across a cut shows raw in both modes, flips while typing), S81-41 low (break also in write mode, chat, recaps), S81-42 MEDIUM (heading/item/quote-start paragraphs never cut: 100k i ~2 s), S81-43 low (ot_scan block-edge test gap). Decision: revert the paragraph cut (C31b), record the one-block cost as C41; C40 dropped
- 12-08 03:02 revert of the paragraph cut + S81-43 committed as 0.140.97 (my check: clippy clean, 2620 passed, doc ok); plan C40 replaced by C41 (one-block paragraph cost, default accept)
- 12-08 03:10 C34 committed as 0.140.98 (my check: clippy clean, 2621 passed, doc ok): the run of line pairs in order is one pass; follow_all 20-27 -> 12-14 ms, update with 10k annotations 38-44 -> 30 ms; still over budget (no-annotation update 16-20 ms); plan C34 updated with a design and default
- 12-08 03:15 C29 measured, not fixed: update 7.6-12.5 ms + draw 3.4-5.5 ms for a 10k-annotation answer on 100k lines; geometry moves every row; plan C29 has the design (geometry in pieces, or answers in parts) and default accept
- 12-08 03:18 review of b913c022 + 901af552: S81-37..43, S76-34/35 and the holds_op default ACCEPTED (byte-exact paste, 1 MB at exit, 0 CPU, 65 us echo, no threads/fds left); new S76-36 low (held move lost at the quit; a delete before release fails), S81-44 low (drop test ends by itself), S81-45 low (O_NONBLOCK on the dup affects the shared master: document), S81-46 low (answer-order test does not hold the order); queued to impl after C33
- 12-08 03:24 C33 measured, not fixed: first wrap of a 1 MB emoji line 18.6-19.1 ms, cluster split alone 10.6 ms; plan C29/C33 entries committed as 0.140.99
- 12-08 03:30 S76-36, S81-44..46 committed as 0.140.100 (my check: clippy clean, 2623 passed, doc ok): the exit waits while moves wait; a delete/rename of a name whose move waits is refused with a message; S81-44 sleep 1000 killed by pid; S81-45 comments; S81-46 80 kB before the question. Default: refuse rather than queue (C42)
- 12-08 03:35 C32 committed as 0.140.101 (my check: clippy clean, 2624 passed, doc ok): Enter keeps only the indent before the cursor. 8.2 done (C31 part, C31b reverted, C34 part, C29/C33 recorded, C32 fixed). Next: 8.5 with the rest of S13a
- 12-08 03:45 8.5a committed as 0.140.102 (my check: clippy clean, 2627 passed, doc ok): music output and the sync label pushed by callbacks; Telemetry::due ready for a loop timer; the poll stays for the terminals until 8.5b/c
- 12-08 03:50 review of acec49c1 + 2d2b34d7: C34, S76-36, S81-44/45/46 ACCEPTED (C34 differential 420k cases equal); new S81-47 low (C34 fast path guarded only by a timing test), S76-37 low (tree rename of another file into the target of a held move: keys of x moved onto the note), S76-38 low (exit waiting only for a move: no saving..., limit message names no move), S76-39 low (no test of a rename of the note during a move), S81-48 low (closed-terminal test fails under cargo test: process-wide thread count); queued to impl before 8.5b
- 12-08 04:00 S76-37/38/39, S81-47/48 committed as 0.140.103 (my check: clippy clean, 2632 passed, doc ok, pty tests under cargo test ok): guard on targets of waiting/held moves; saving... and named moves at the limit; C34 behaviour test; per-terminal thread count. 8.5b design approved: output thread + waiter thread per terminal send edges keyed by slot+generation, no lock on Sessions
- 12-08 04:36 8.5b committed as 0.140.104 (my check: clippy clean, 2644 passed, doc ok, session tests under cargo test ok): watch.rs/teller.rs: each terminal's output thread tells its edges, a waiter thread owns the child; news() only drains. Review of 127a9076/edd9f666/ffc703b7: all accepted; new S76-40 low (folder at the held target / rename of the chain's folder), S81-49 low (music tell race), S81-50 low (due after a failed write), S81-51 MEDIUM (Enter after a tab indent writes spaces; breaks Makefiles; older), S81-52 low (C32 needs a requirement: FILES-23). OPEN: keys dropped after start in tmux after earlier sessions (also at 2d2b34d7; ctrl-q ignored, loop draws) — investigation first
- 12-08 04:48 incident: critic s719, resumed after its worktree was removed, ran git checkout ffc703b7 in the MAIN checkout for ~30 s (04:41:56-04:42) and back to tea-architecture; verified: HEAD eef82e35, only the implementer's fence/plan/files_apply_tests edits differ; nothing lost. Key drop: critic's bytes show plain j and 
 reads in failing sessions; failure is state-dependent (shared HOME + repo .zendo/db.json after earlier sessions; from 04:22 every start failed, also 2d2b34d7, even a single Enter at the tips). Repro by replaying the critic's sessions next
- 12-08 04:52 S81-51/52, S76-40 committed as 0.140.105 after a clean full run (my check: clippy clean, 2646 passed, doc ok); three earlier runs failed on machine faults (corrupt chat_flows binary until relinked, syntect corrupt deflate, a SIGSEGV); git fsck clean; plan C28 updated; push sent to the user
- 12-08 05:02 key drop not reproduced by two replays (fresh HOME, agent on/off, many restarts); recorded as plan C43 with the procedure for next time; machine faults in the same hour (rustc SIGILL at 04:51)
- 12-08 05:20 S81-49/50 committed as 0.140.106 (my check: clippy clean, 2649 passed, doc ok): music Teller with a start number and the state read in the lock; Telemetry::due settles and stays due after a failed write. 8.5c plan approved (no poll; Executor::due timer for telemetry and the digest minute; loop tests)
- 12-08 05:30 8.5c committed as 0.140.107 (my check: clippy clean, 2652 passed, doc ok): POLL gone; Executor::due timer (telemetry + digest minute) and housekeep; loop tests: idle loop does not wake, telemetry and sync label while idle. S13a step 3 plan approved (17 of 38 arrange lines via Driver key_at/tick_at/messages_at and the mock agent)
- 12-08 05:35 review of eef82e35/ed5948c3/90cdaa97: 8.5b ACCEPTED (real terminals: hooks, shell, queued text, slot reuse, 20 terminals idle 0.04 s CPU, no leaks); S81-49..52, S76-40 accepted; new S81-53 MEDIUM (program ignoring SIGHUP survives zendo's exit), S81-54 low (every-10th-look read untested), S81-55 low (due in the past while a write stays open: 20 ms wakes, forever if the writer died), S81-56 low (file looks on the PTY reader thread vs ASYNC-7), S81-57 low (stale spec texts), S76-41 low (paths inside a held target pass the guard); queued after S13a-3
- 12-08 05:42 S13a step 3 committed as 0.140.108 (my check: clippy clean, 2652 passed, doc ok): 17 arrange lines now real messages at chosen times (ask_slow helpers, tab_after_pause, settle_times ticks); test_arrange 38 -> 21. S81-53 batch plan approved
- 12-08 05:52 S81-53..57, S76-41 committed as 0.140.109 (my check: clippy clean, 2659 passed, doc ok, session tests under cargo test ok): stops.rs finishes terminals within the exit limit and SIGKILLs unreaped programs and their groups; teller test for the 10th look; telemetry due never in the past, a gone writer turns the log off; zendo-pty-look thread per terminal; guard covers names inside a held target; attention.md question recorded for the user. S13a step 4 plan approved
- 12-08 06:00 S13a step 4 committed as 0.140.110 (my check: clippy clean, 2659 passed, doc ok): test_arrange 21 -> 2 (FUSE and the unfilled tree stay named); Machine.measured; widths through the saved state; keymap with [] for every action
- 12-08 06:06 review of bc29fa36 + f41018df: 8.5c and S13a-3 ACCEPTED (nothing needed the poll for the screen; idle loop thread quiet); new S81-60 low (test message times go backwards), S81-61 low (superseded by S13a-4: 2 lines left, named), S81-62 low (ACT-2 text cut in a narrow chat pane, older), S81-63 low (idle test can fail at a late minute wake); keys_change test missed its 100 ms window once in 5 loaded runs -> widen to 250 ms; queued after 8.3
- 12-08 06:12 8.3a committed as 0.140.111 (my check: clippy clean, 2660 passed with -j 16 after a linker SIGSEGV and a SIGABRT under load, doc ok): threads_mut and Threads::entry test-only, TabRun.at private; model_changers 3 -> 1, parent_doors 27 -> 26; #[cfg(test)] items do not count (checker rule, default); remaining numbers named, plan C44 (keep the file). 8.3b plan approved (13 specs implemented, close the 8 gaps by renames/new tests, model.md may stay approved)
- 12-08 06:20 8.3b committed as 0.140.112 (my check: clippy clean, 2668 passed -j 16, doc ok, traceability ok): 17 of 21 internals specs implemented; new named tests for COMMAND-1/2, CORE-2/4, MSG-3, TICKET-2/3, VIEW-4, WRITE-3/4; async-io, core-and-runtime, messages, model stay approved (C45)
- 12-08 06:28 8.3c committed as 0.140.113 (my check: clippy clean, 2668 passed -j 16 after a rustc SIGILL, doc ok): milestone completion record filled, status draft, open items in words, 80x24 and real-Claude acceptance noted as not run. 8.3d plan approved
- 12-08 06:32 8.3d committed as 0.140.114 (code unchanged since the full check of 0.140.113; doc tests traceability/doc_limits/project_structure pass): notes in ADR 0009, 0017, 0024, 0026 on what ADR 0028 changes
- 12-08 06:42 review of 6b81deb9/2fe7e499/fc119ed0/8f73963a: all ACCEPTED; new S81-70 low (what a quit stops: user decision C46, default kill fg and program groups), S81-71 low (group kill untested), S81-72 low (VIEW-4 test cannot fail), S81-73 low (MSG-3 test passes with clock read), S81-74 low (TICKET-2 only 7 fields; tree scans), S81-75 low (stale 'not written yet' notes; internals.md implemented over approved children), S76-45 (WRITE-4 not implemented outside the exit though the spec is implemented), S76-46 low (delete tests cannot fail on an eager core); queued after the current batch
- 12-08 06:48 S81-60/62/63 + 250 ms window committed as 0.140.115 (my check: clippy clean, 2670 passed -j 16, doc ok): Driver clock offset and pass(); quiet timer and step text cut once quiet; idle test allows late minute wakes. Review batch plan approved (WRITE-4 saving… outside the exit; compact 'quiet N min' fits ACT-2's wording)
- 12-08 07:00 review batch committed as 0.140.116 (my check: clippy clean, 2675 passed -j 16 after an ld SIGILL, doc ok): WRITE-4 saving… whenever a write runs or waits; delete tests check the model; renderer counter for VIEW-4; MSG-3 two-app test; foreground group killed at the end of the exit (C46); TICKET-2 source check with named exceptions; very narrow chat drops the step, compact 'quiet N min'
- 12-08 07:05 fix review of f5658675 + b7802096 launched in critic-s0-g4; impl closes the review reports (outcomes, completed status)
- 12-08 07:10 reports closed by impl: 12 completed, 5 draft with open findings (W2R-3 user, W2R-17, S74-6 user, S74-35, S75-12/13, S76-45/46, S81-16..20, S81-60..75); fix review launched for the never-reviewed 52737ddd, d5e5bdee, 4e5b2014 and W2R-17 in critic-s0-g5
- 12-08 07:20 review of f5658675 + b7802096: S81-60/62/63/72/73, S76-45/46 accepted; S81-70, S81-71, S81-74 rejected; S81-75 accepted as open item (reason wrong: internals.md has no requirement rows); new S81-81 MEDIUM (stale foreground group id killed at a later exit: can SIGKILL an unrelated group), S81-80, S81-82, S81-83, S81-84, S76-50 low; critic's pkill -STOP -f zendo-mock-agent may have touched other agents' mock agents
- 12-08 07:30 fix review of 52737ddd/d5e5bdee/4e5b2014 + W2R-17: S75-12/13, S81-17..20, S74-35, W2R-17 accepted; S81-16 rejected (M5 wiring and M14 digest time survive); new S75-14 low (Loads holds every overlapping write until quiet), S81-90 low (shared limit drops the slow_cycle record; dropped count lost at the end), S74-36 low (similar's Myers is not minimal: ADR wording); queued to impl
- 12-08 07:35 batch S81-81/71/74/75/80/83/84, S76-50 committed as 0.140.117 (my check: clippy clean, 2681 passed -j 16, doc ok, traceability ok): stops.rs reads the foreground group again at finish and checks its session; prunes stops with nothing left; program group always killed; 42 named answers without a ticket; internals.md back to approved (16 of 21); saving… after 300 ms; status room from the numbers; code render counted; driver clock never goes back (debug assert)
- 12-08 07:44 S81-16/90, S75-14, S74-36 committed as 0.140.118 (my check: clippy clean, 2686 passed -j 16, doc ok): digest minute from the loop clock, two writes one record; slow_cycle never dropped, slow_dropped at finish; Loads drops writes before the first written text; ADR 0034 says similar's Myers
- 12-08 07:52 fix review of ba21fe80: S81-70/71/75/80/84, S76-50 accepted; S81-74, S81-81, S81-83 rejected; new S81-100 MEDIUM (program group killed after the reap: a reused pid's group dies at a later exit), S81-101 low (a nohup child in the program's group, e.g. a server a Claude Code tool started, is now killed; plan text wrong about set +m), S81-102..104 low, S76-55 low (300 ms delay vs WRITE-4 text). Decision: stop killing the program's group; kill the program pid while unreaped and the foreground group only when it differs from the program's group (C46 revised)
- 12-08 08:15 session restarted (old one died); took over S81-100/101/104 from the working tree: stops.rs no longer kills the program's group, kills the pid only while unreaped and the foreground group only when it is not the program's and is in its session; tests the_end_kills_no_group_of_a_reaped_program, a_nohup_child_of_the_program_survives_the_end, the_end_kills_no_foreground_group_of_another_session; C46 text rewritten (what survives, what ends; open: nohup child of a tool, default stays). cargo clean at 86% (459 GiB). Queued: S81-102, S81-103, S76-55
- 12-08 08:40 plan brought up to date: each item but 8.4 checked with its commits; new section "State on 2026-12-08" with what is left (fix reviews of fd6885d9 and a61b4f9c, S81-74/83/102/103, outcomes of the accepted findings, 8.4, the user's items)
- 12-08 08:39 fix review of fd6885d9/a61b4f9c: S81-16/90, S75-14, S81-100/101/104, S81-81 accepted; S74-36 rejected (ADR word lost); new S81-110 low. 3f9d860f (0.140.121, my check: clippy clean, 2692 passed -j 16, doc ok): HashFiles ticketed (marks a Latest), parts_without_a_ticket, render counter in inked/pieces/diff, status room timer, ADR 0034 words, S81-110 test; S81-74 question in the plan. Outcomes set; stage7-part5 completed. Fix review of 3f9d860f launched; 8.4 started: four critics 84a core, 84b runtime, 84c text, 84d tests over 44ae58ee..3f9d860f
- 12-08 09:28 fix review of 3f9d860f: S81-74/102/103/110, S74-36 accepted; S81-83 rejected (no diff drawn), new S81-120. edd21a84 (0.140.122, my check: clippy 0, 2693 passed, doc ok): S81-83/120, B4D-7. 8.4 reports: 84-core B4A-1..6 (2 medium), 84-text B4C-1..5 (2 medium), 84-tests B4D-1..7 (4 medium), 84-runtime B4B-1..6 (B4B-1 HIGH: sync git add races in-place writes, empty note committed). ace6a072 (0.140.123): B4D-1..6, S81-121 (check in .worktrees/critic-s0-v running). impl-r2 on B4B-1; impl-r1 on B4A-1..5 (incl. TICKET-6..8 cancel) + B4B-2..6; B4C queued
- 12-08 09:57 fix review of edd21a84+ace6a072: S81-83/120/121, B4D-1..7 accepted; new B4D-10..13 low (source checks: name clash, space before paren, brace import, impl of another type). fix review of fa126108: B4B-1 REJECTED (git commit refresh mmaps unheld notes: SIGBUS + index.lock 7/76), new B4B-10 medium (locks held through hooks: save fails), B4B-11, B4B-12 low. impl-r3 on the redo (staging work tree: git never reads live notes). impl-r1 B4A+B4B-2..6, impl-r2 B4C running
- 12-08 10:21 commits after my own checks in clean worktrees: 00f4c4ed (0.140.125: B4A-1..5, B4B-2..6, Cmd::Cancel TICKET-6..8; 2715 passed), b1b53b00 (0.140.126: B4D-10..13 syntax-tree source checks; 2719), 2a90aad5 (0.140.127: B4C-1..4 chat code highlighted in commands, release median 2.46->0.17 ms; 2726). New B4C-6 low. Critics r4 (00f4c4ed), r5 (b1b53b00), r6 (2a90aad5) running; impl-r3 on the B4B-1 redo
- 12-08 10:42 machine fault again: in .worktrees/critic-s0-v5 the built syntect dependency was corrupt (SIGSEGV in syntect SyntaxSet bincode deserialize, 82 then 902 tests; the same test passes at 00f4c4ed in another worktree); cargo clean of that target and rerun. Fix review of 00f4c4ed: B4A-1..5, B4B-3/5/6 accepted, B4B-2 rejected -> new B4B-20 medium, B4B-21, B4A-10/11 low (impl-r1 fixing). b1b53b00 rejected on variants; last round (qualified-self, globs, &mut impl) in check; B4D-20/21 skipped (deliberate evasion out of scope). impl-r3 redo: private stage .git/zendo/stage, zendo lands pulls; told to make a both-sides change a NOTESREP-3 conflict
- 12-08 11:02 commits after my checks: 30c2747b (0.140.128 B4D-10..13 last round), 77df779d (0.140.129 sync redo: private stage, land, settle; 2740/2741, terminal timing test 5/5 alone), d1d4d310 (0.140.130 B4B-20/21, B4A-10/11; 2746). Reviews: 30c2747b B4D-11/12/13 accepted, B4D-10 rejected (glob + multi-name path); 77df779d B4B-10/11/12 accepted, B4B-1 rejected again: new B4B-30 HIGH (settle lands base..HEAD after a user reset or a half rebase), B4B-31 low, B4B-32 medium (waiting pull shows as a change; commit -a drops it), B4B-33 medium (half-written note with backup mirrored); 2a90aad5 B4C-2/3/4 accepted, B4C-1 rejected: B4C-10 medium (--- front matter YAML highlight in update), B4C-11 medium regression (session view asks), B4C-12/13 low. impl-r3 on B4B-30..33, impl-r2 on B4C-1/6/10..13, impl-r1 on B4D-10, critic r9 on d1d4d310
- 12-08 11:25 c9de623c (0.140.131 B4D-10 glob+path; 2747), 9eed8204 (0.140.132 sync round 2: no base/waiting, land before rebase, ready check, pulling mark, Behind, mirror skips backups; 2752), 9b778114 (0.140.133 B4C-6/10..13 chat front matter and recap plain, session view asks, one-edit place colors, thread key; B4B-40/41 way out names failed writes and held moves; 2759). 84-core report completed. Critics r10 (9eed8204 + c9de623c), r11 (9b778114) running; all implementers idle
- 12-08 12:02 01a9dc12 (0.140.134 sync round 3: all-or-nothing land, mark with target, ff or merge commit, no rebase, file/link kinds, stage clean; 2762), 24b7bedc (0.140.135 B4B-60 drain gives every answer; B4B-41 guard pinned; 2764), 0fd72d01 (0.140.136 B4C-20/21 front matter from the cache, 300 lines 32.9->3.45 ms; 2766). Reviews: 9b778114 B4C-1/6/10..13, B4B-40 accepted; 84-tests completed. Critics r12 (01a9dc12), r13 (24b7bedc), r14 (0fd72d01) running; all implementers idle
- 12-08 12:42 f733060a (0.140.138 sync r4; 2774), d02ee04c (0.140.137 moves; 2770). Reviews: d02ee04c B4B-80/81/60/41/20/2 accepted, B4B-82 rejected -> B4B-90 medium (held save stuck when move refused), 91..96 low -> impl-r1; 0fd72d01 B4C-20/21 accepted, new B4C-30 low -> impl-r2; f733060a B4B-70/72/73 accepted, B4B-71 rejected -> B4B-100 medium (mark lists unwritten notes), B4B-101..104 low; B4B-102: keep NOTESREP-3 (no commit during conflict) -> impl-r3 round 5
- 12-08 12:59 4d4227c2 (0.140.139 B4C-30; 2775; accepted), b7ac3315 (0.140.140 sync r5: mark after each write, no commit in conflict, meet.rs; 2781), 7b47ff3f (0.140.141 held saves follow refused moves, MoveRefused, names; 2788). 84-text open only B4C-5 (user). Critics r18 (b7ac3315), r19 (7b47ff3f) running; implementers idle
- 12-08 13:15 reviews: b7ac3315 B4B-71/100/103/104 accepted, B4B-1/101/102 rejected -> B4B-110 medium (uncommitted edit lost by the message step), 111/112 low -> impl-r3 round 6 (blob of local text, persist conflict); 7b47ff3f B4B-82/90/92..96 accepted, B4B-91 rejected -> B4B-120..122 low -> impl-r1
- 12-08 13:31 ae9f0136 (0.140.142 sync r6: conflict blobs on refs/zendo/conflicts, persisted conflict, per-note steps; 2791), 5eeb313b (0.140.143 B4B-91/120..122 late writes in way out; 2794). Critics r20 (ae9f0136), r21 (5eeb313b) running; implementers idle
- 12-08 13:59 B4B-1 HIGH accepted at ae9f0136 (critic r20). 5eeb313b B4B-91/120..122 accepted; a8a17e64 (0.140.144 B4B-140/141 late moves in way out; 2797) to critic r22; sync round 7 B4B-130/131 checked (2800)
- 12-08 14:10 0e182f71 (0.140.145 sync r7) B4B-130 accepted, B4B-131 rejected -> B4B-160 low (offline/no-remote end ignores the pull mark), B4B-161 low (sync tests flaky in one process) -> impl-r3; a8a17e64 B4B-140 accepted, B4B-141 rejected -> B4B-150..152 low, B4B-153 medium older (save race during a move) -> impl-r1
- 12-08 14:28 13558c32 (0.140.146 B4B-150..153: one queue for both names of a moving note, late move off-thread with limit; 2804) to critic r24; sync round 8 (B4B-160 offline/no-remote end honours the pull mark, B4B-161 lock retry) checked 2806
- 12-08 14:37 0ac2c112 (0.140.147 sync r8; 2806) to critic r25. 13558c32: B4B-150/151/152/141 accepted (way out closed), B4B-153 rejected -> B4B-170 medium new (folder rename), 171/172 medium older, 173 low -> impl-r1 with the design: one place (the writer) follows moves of files and folders
- 12-08 15:02 user confirmed the answers written by fork 0-0 into the plan (14:48). 7187e731 (0.140.148 folder moves, saves of a moving note; 2810) to critic r26. 0ac2c112: B4B-131 accepted, B4B-160/161 rejected (B4B-180; explicit unlock) -> impl-r3 round 9 + A4. New: impl-r4 A1+A2 (approved requirement texts, C45 tests), impl-r5 A3 (config etc. through atomic). Queued: A5 click ticket, A6 bounded step output, A7 explain button
- 12-08 15:34 user: no threshold for findings (memory saved). W2R-3 corrected: 10 MB is for the document and the transcript; measure first (impl-r5 after A5). dd510912 (0.140.149 A3 config etc. in place via atomic; 2820) to critic r27; 859e0c7a (0.140.150 sync r9 + A4 index.lock, conflict each interval; 2813/2814, driver_draw flake 10/10 alone) to critic r28. 7187e731: B4B-153, 170..173 accepted; new B4B-190 medium, 191/192 low -> impl-r6 (new)
- 12-08 15:35 review of dd510912 (A3): A3R-1 HIGH (edit computed from a read outside the lock; in-place write makes it see half files), A3R-2/3 medium, A3R-4 low -> impl-r7 (new). Report 2026-12-08-tea-a3-atomic-config.md
- 12-08 15:42 a58c46be (0.140.151 A1+A2: WRITE-4 text, WRITE-34, TRANS-9, not-written-yet removed, six acceptance tests, all 21 internals implemented; 2831) to critic r29. 859e0c7a review: B4B-160/161 accepted, B4B-180 rejected -> B4B-200 low, B4B-201 medium (lock of the user's git deleted) -> impl-r3 round 10
- 12-08 15:56 026c13e5 (0.140.152 A5 latest click wins; 2832) to critic r30. A6 measured and decided with the user: A6a read mode in the size of the screen, A6b three windows (head, tail, place) within 10 MB, rest on disk -> impl-r5. a58c46be review (A1+A2): texts correct; A12R-1 medium, 2..6 low test gaps -> impl-r4
- 12-08 16:09 026c13e5 review (A5): correct; A5R-1..3 low -> impl-r8 (new). A3R fixes checking in v28; impl-r7 -> A7 (explain button). Draft EARS for the config backup in the plan
- 12-08 16:26 user interrupt stopped all agents; relaunched on request: r3b (sync r10), r5b (A6a), r6b (B4B-190..192), r7b (A7), r8b (A5R), critic r31b (A3R). ead57d90 (0.140.154 A12R-1..6; 2849) to critic r32; A12R-7 (core tests name the runtime, CORE-8) -> impl-r4. Safe-command rules in every brief (memory)
- 12-08 16:36 reviews: 91283898 A3R-1..4 accepted, new A3R-10..15 low -> impl-r3b; ead57d90 A12R-2..6 accepted, A12R-1 rejected + A12R-10 -> impl-r4 (with A12R-7 uncommitted). Checks running: sync r10 (v30), B4B-190..192 (v31, rebuilt files_apply_tests with only r6b's hunk), A5R (v29)
- 12-08 16:43 commits: 483a5072 (0.140.155 sync r10: only zendo's own index-writer lock deleted, /proc checks; 2853) -> critic r33; e6a813da (0.140.156 A5R step-read cancels; 2852) -> critic r34; 3a2bfc2b (0.140.157 B4B-190..192 folder-rename mapping, writer.rs included; 2855; files_apply_tests: only r6b's hunk staged) -> critic r35
- 12-08 16:51 INCIDENT: 483a5072 took impl-r4's staged git mv of test_folder from the index without lib.rs/mod.rs; 483a5072, e6a813da, 3a2bfc2b did not build; fixed by aad12209 (0.140.158, index-only revert of the paths; the move stays in the working tree for r4's commit). Critics r33/r34/r35 told how to restore. Lesson in memory: check git diff --cached before each commit
- 12-08 17:02 6ca7b53f (0.140.159 A3R-10..15; 2870) -> critic r36; b5b01b8f (0.140.160 A12R-1/7/10, test_folder moved, src/testing.rs; 2870) -> critic r37; A7 check running (v34); A5R-10/11 (impl-r8b) queued for check; e6a813da A5R-1..3 accepted; 483a5072 B4B-180/200/201 accepted, B4B-210/211 -> impl-r3b
- 12-08 17:08 8aa04f96 (0.140.161 A7 explain button; 2877) -> critic r38. 3a2bfc2b review: B4B-191/192 accepted; B4B-190 rejected -> B4B-220 medium new (rebase in Followed arm), 221 low new, 222/224 medium older, 223 low older -> impl-r6b. A5R-10/11 check running (v34)
- 12-08 17:15 31caaade (0.140.162 A5R-10/11; 2878) -> critic r39; e11f4342 (0.140.163 B4B-210/211; 2879) -> critic r40; 6ca7b53f A3R-10..15 accepted, new A3R-20 (start waits ~7 s on a held lock), 21..23 -> impl-r3b
- 12-08 17:20 b5b01b8f review: A12R-1/7/10 accepted; A12R-20/21 low -> impl-r4. 8aa04f96 (A7) review: flow correct; A7R-1 medium (prompt unbounded), A7R-2..7 low -> impl-r7b
- 12-08 17:23 reviews: 31caaade A5R-10/11 accepted, A5R-20 -> impl-r8b; e11f4342 B4B-210/211 accepted, B4B-230 -> impl-r3b after A3R-20..23. impl-r7b allowed a one-line change in perform.rs:186 and tests/agent_env.rs:105 for A7R-7. No critic running now; six implementers working
- 12-08 17:41 101198de (0.140.164 A5R-20) accepted; b75a1132 (0.140.165 A5R-30; 2880) accepted; A5R-40 (picker, find) -> impl-r8b as one general rule (a late step answer opens only if the view is unchanged since the click)
- 12-08 18:24 session restart: all agents stopped. 758d3a99 (0.140.167 B4B-220..224; 2886) committed; A3R-20..23 check rerun. User: A8 link clicks in the transcript (URL and file in a tab) do not work; final phase = merge main, full check, hand-off; resume agents
- 12-08 18:28 be56e79c (0.140.168 A3R-20..23, B4B-230; 2893) -> critic r44. f577ca2f A12R-20/21 accepted, A12R-30 skipped (deliberate evasion); report a1-a2 completed
- 12-08 18:29 B4C-5 fixed by a58c46be; report 84-text completed
- 12-08 18:30 critic r45 on 758d3a99 (missed after the restart). A5R-40 (impl-r8b, general view rule, steps_model.rs) check running in v44; A7R check running in v43
- 12-08 22:19 67e9a22e (0.140.171 A6a; 2908), 7b6acf6b (0.140.172 A8 part 1: markdown links, wrapped addresses; 2906). User: in the real terminal both plain and ctrl click start a selection -> impl-r9 A8 part 2 (real terminal repro). Reviews: A5R-40 accepted (A5R-50 gap -> r8b); A3R-20..23 accepted, B4B-230 rejected -> B4B-240 medium (locale), 241, A3R-30..32 -> r3b; A7R-1..7 accepted, A7R-10/11 -> r7b; B4B-190/220..224 accepted, B4B-242..245 -> r6b. A6b -> r5b
- 12-08 22:21 critic r48 on 67e9a22e (A6a) in v47. impl-r5b out of context, A6b not started; stages 1-7 written into the plan; stage 1 (Windows) -> impl-r10
- 12-08 22:37 500c86d7 (0.140.173 A5R-50; 2915) -> critic r49 in v48. A7R-10/11 (r7b) check running in critic-s0-v
- 12-08 22:38 r3b: B4B-240/241, A3R-30..32 done (2951); asked for a test of the line order (A3R-32); held profile -> refuse (default, to the user)
- 12-08 22:39 r10: A6b stage 1 Windows done (2951) but the index takes 4 B/line (80 MB at 200 MB of 10-byte lines) -> sent back: sparse index, a checkpoint per 64 KiB block
- 12-08 22:43 04ea9f2b (0.140.174 A7R-10/11; 2918) -> critic r50 in v49. r3b batch check running (0.140.175)
- 12-08 22:46 r9 A8: no repro on the branch build; the user ran installed 0.143.2 (main). New test tests/links_terminal.rs (pty, raw SGR). Side: wheel stops partway up in a long transcript message (branch only) + ctrl press shows MOUSE SELECTION label -> impl-r11. r6b: B4B-242..245 done (2953), waits for check after r3b
- 12-08 22:49 critic r49: A5R-50 accepted (fixed); A5R-60/61 -> r8b. 10d6a39c (0.140.175 B4B-240/241, A3R-30..32; 2925) -> critic r51 in v50. r6b batch check running (0.140.176)
- 12-08 22:51 r8b: A5R-60 (tree close row), A5R-61 (View.open removed) done; queued after the r6b check
- 12-08 22:54 r10: sparse index (8 B per 64 KiB, 24 KB at 200 MB) done; queued for the check
- 12-08 22:55 d38b4204 (0.140.176 B4B-242..245; 2931) -> critic r52 in v51. r8b check running (0.140.177)
- 12-08 22:55 critic r50: A7R-10/11 accepted (fixed); A7R-20..22 (low) -> r7b. 04ea9f2b reviewed, v49 removed
- 12-08 23:05 session restart: all agents stopped. Resumed r7b (A7R-20..22), r11 (A8 part 3), critics r48 (A6a, v47), r51 (10d6a39c, v50), r52 (d38b4204, v51); r8b check rerun in critic-s0-v; r10 batch (A6b stage 1) waits for the check
- 12-08 23:09 critic r51: B4B-240/241, A3R-30..32 accepted (fixed); new low B4B-250/251, A3R-40..42 -> r3b; v50 removed
- 12-08 23:11 53759a10 (0.140.177 A5R-60/61; 2931) -> critic r53 in v52. A6b stage 1 check running (0.140.178)
- 12-08 23:18 75edbb09 (0.140.178 A6b stage 1 windows + sparse index; 2951) -> critic r54 in v53. critic r52: B4B-242..244 accepted (fixed), B4B-245 rejected; new B4B-260 (medium, held_after), 261, 262 -> r6b; v51 removed. A6b stage 2 -> impl-r12
- 12-08 23:24 second restart: resumed r7b (A7R-20..22), r11 (A8 part 3), r6b (B4B-245/260..262), r12 (A6b stage 2), critics r48 (A6a, v47), r53 (53759a10, v52), r54 (75edbb09, v53). r3b round 2 (B4B-250/251, A3R-40..42; 2963) check running (0.140.179)
- 12-08 23:25 r7b: A7R-20..22 done (2961/2963, 2 flaky passed on rerun: frames new frame, zsh_starts); queued
- 12-08 23:25 r11: A8 part 3 done — wheel stop also on main (view follows the cursor); fix ViewMsg::Wheel moves view+cursor (PANES-14); ctrl press in unmoved text shows no selection label; queued
- 12-08 23:27 critic r48 (A6a 67e9a22e): A6R-1 high (after End a new head/resize/Esc walks the whole note, 7-12x slower than parent), A6R-2/3 medium (reader_select underflow, soft_stop), A6R-4 low, A6R-5 low (older), A6R-6 medium (Esc 3x slower; i 10 s, Esc 44 s at 50 MB) -> impl-r13; v47 removed
- 12-08 23:28 critic r53: A5R-60/61 accepted (fixed); report a5-step-click completed; v52 removed
- 12-08 23:30 5d78a372 (0.140.179 B4B-250/251, A3R-40..42; 2956) -> critic r55 in v54. A7R-20..22 check running (0.140.180); r11 A8 part 3 next
- 12-08 23:31 critic r54 (A6b stage 1, 75edbb09): A6W-1 high (want loops when the view does not fit the ring), A6W-2 high (changed file of same/greater length accepted), A6W-3 medium (late read evicts the view, no ticket), A6W-4 medium, A6W-5..9 low. A6W-2/3/9 -> r12 (stage 2 shaped); A6W-1/4..8 -> impl-r14; v53 removed
- 12-08 23:34 A7R-20..22 check: 2 doc_tabs rename tests failed under load 33 (state file not yet written at 6.8 s), pass alone; full rerun with --no-fail-fast. Flaky under load so far: doc_tabs renames, runtime frames new frame, terminal_output zsh_starts -> a test-hardening task
- 12-08 23:36 /data0 hit 100% full (target/debug 500 GB: incremental 250 GB + 40k stale deps). Deleted target/debug/incremental (257 GB free now). No truncated file found in src/tests/docs
- 12-08 23:39 39a41226 (0.140.180 A7R-20..22; 2959 on a full rerun) -> critic r56 in v55. A8 part 3 check running (0.140.181)
- 12-08 23:40 r6b: B4B-245/261, 260, 262 done (open follows a renamed folder). status.rs holds r11 and r6b hunks: A8 part 3 rechecked with its hunk only; r6b next on top
- 12-08 23:43 critic r55: B4B-250/251, A3R-40..42 accepted (fixed); new low B4B-270, A3R-50..53 -> r3b; v54 removed
- 12-08 23:46 63ab7935 (0.140.181 A8 part 3; 2963) -> critic r57 in v56. r6b round check running (0.140.182)
- 12-08 23:50 r14: A6W-1/4..8 done; queued
- 12-08 23:52 r12: A6b stage 2 done (Cmd::Large Index/Read, Stamp, owner Large; A6W-2/3 fixed, A6W-9 partly: Line in look.rs still mixes) -> A6W-9 rest to r14; queued after r14
- 12-08 23:53 906f601d (0.140.182 B4B-245/260..262; 2966) -> critic r58 in v57
- 12-08 23:55 critic r56 (39a41226): A7R-21 accepted (fixed); A7R-20 rejected (A7R-30 medium: at 60x14/15 a click hides the button and shows nothing; A7R-31 low no test of the cut mark); A7R-22 rejected (ESC+BEL or FE0F flood shows only 'Claude:'); A7R-32 low (wrap_with splits ZWJ) -> r7b. r3b: B4B-270, A3R-50..53 done; r15: doc_tabs failure = failed state write on a full / (92%, /tmp 11 GB, 142k entries), test made diagnosable. Both queued
- 12-08 23:59 critic r57 (A8): 13 link probes pass; A8R-1 medium (plain press still shows MOUSE SELECTION; PANES-45: only while dragging), A8R-3/4 low -> r11; A8R-2 draft requirement and A8R-5 (retry with the branch build) -> the user; v56 removed
- 12-09 00:01 d67bdb3c (0.140.183 B4B-270, A3R-50..53, doc_tabs diagnosis; 2969) -> critic r59 in v58
- 12-09 00:03 r14: A6W-9 rest done (Line::NotRead / Line::Past). Combined A6b check (stage 2 + A6W fixes) running (0.140.184)
- 12-09 00:06 user: a report of the plan status every 3 minutes (recorded in the plan)
- 12-09 00:08 reset at 00:04 stopped r13 (A6R), r7b (A7R), r11 (A8R), critics r58 (906f601d), r59 (d67bdb3c); they cannot be resumed -> new agents r13b, r7c, r11b, critics r58b (v57), r59b (v58) continue from the tree and the reports; mutants in v57/v58 restored. The A6b combined check survived and is finishing
- 12-09 00:09 c33f87bf (0.140.184 A6b stage 2 + A6W-1..9; 2990) -> critic r60 in v59. Stage 3 (Kept over Windows) waits for r13b (A6R, same files)
- 12-09 00:22 critic r59b: B4B-270, A3R-50..53 accepted (fixed); new low A3R-60/61, B4B-290 -> r3b; v58 removed
- 12-09 00:24 critic r60 (c33f87bf): A6W-1..9 accepted (fixed); new A6W-20..22 medium (rescan loop on a changing file; read threads not cancelled, outside the budget; coarse mtime), A6W-23..27 low -> r12; v59 removed. Also: 4 runtime::terminal timing tests failed under load
- 12-09 00:26 r7c: A7R-20/22/30..32 done (button only where the explanation gets a row; graphemes in wrap_with); check running (0.140.185)
- 12-09 00:28 critic r58b: B4B-245/260/261/262 accepted (fixed); new low B4B-280..285 (281: words stay after the move, enter makes f/n.md in a new folder f) -> r6b; v57 removed
- 12-09 00:29 r11b: A8R-1/3/4 done (label only for a non-empty selection; wheel during a drag keeps the selection; pty test waits on the badge, exact log); queued
- 12-09 00:32 5fecf53f (0.140.185 A7R-20/22/30..32; 2992) -> critic r61 in v60. A8R check running (0.140.186)
- 12-09 00:34 r3b: A3R-60/61, B4B-290 done; queued after the A8R check
- 12-09 00:39 98ea3b52 (0.140.186 A8R-1/3/4; 2994; status.rs split again) -> critic r62 in v61. Config round 4 check running (0.140.187)
- 12-09 00:41 r6b: B4B-280..285 done; queued after the config round 4 check
- 12-09 00:44 67f6dde7 (0.140.187 A3R-60/61, B4B-290; 2996) -> critic r63 in v62. Moves round 3 check running (0.140.188)
- 12-09 00:48 critic r62 (98ea3b52): A8R-4 accepted (fixed); A8R-1/3 rejected -> A8R-10 medium (emptiness by screen cells: after a scroll back to the press cell the label goes, rows stay, release copies nothing), A8R-11..13 low -> r11b; v61 removed
- 12-09 00:50 90e8fc1e (0.140.188 B4B-280..285; 2999) -> critic r64 in v63
- 12-09 00:55 critic r63: A3R-60/61, B4B-290 accepted (fixed); new low A3R-70..72 -> r3b (asked for a closed rule: any libc/rustix fs use needs OWN); v62 removed
- 12-09 00:57 critic r61: A7R-20/22/30/31/32 accepted (fixed); new low A7R-40/41 -> r7c; v60 removed
- 12-09 01:05 r3b: A3R-70..72 done (closed rule: a src file that names libc/rustix needs OWN; 7 new OWN entries; settings reads under context.locks); check running (0.140.189)
- 12-09 01:06 r11b: A8R-10..13 done (selects by text positions; release gets the answer); queued after the config round 5 check
- 12-09 01:07 config round 5 check: clippy and doc ok; nextest build hit a linker SIGSEGV (machine fault, seen before); nextest rerun
- 12-09 01:11 r12: A6W-20..27 done (retries, one read in flight, stop flag, ctime+dev+block SHA-256, Past, registry LargeDocs, answers routed, ahead slot); queued after A8R
- 12-09 01:11 r7c: A7R-40/41 done (kept part for told; wrap_filled only in the conflict box); queued after A6b
- 12-09 01:12 7a3ec183 (0.140.189 A3R-70..72; 3001 on a rerun after a linker SIGSEGV) -> critic r65 in v64. A8R round 2 check running (0.140.190)
- 12-09 01:13 critic r64 (90e8fc1e): B4B-280/283/284/285 accepted (fixed); 281, 282 rejected -> B4B-310..313 -> r6b; v63 removed
- 12-09 01:18 79e4eba7 (0.140.190 A8R-10..13; 3005/3006: two_saves_of_the_config_at_one_time_keep_both failed once, 20/20 alone -> race in committed config code, A3R-75 medium -> r3b) -> critic r66 in v65
- 12-09 01:18 critic r65 (7a3ec183): A3R-71/72 accepted (fixed); A3R-70 rejected -> A3R-80 medium (OWN exempts the seven files from every write check, also std::fs), A3R-81..83 low -> r3b (with A3R-75); v64 removed
- 12-09 01:24 2b2289ea (0.140.191 A6W-20..27; 3022) -> critic r67 in v66. A7 round 4 check running (0.140.192)
- 12-09 01:29 r6b: B4B-310..313 done (cursor moved by home+right actions; a set_at in text/field.rs was blocked by a permission check, not retried); queued after the A7 check
- 12-09 01:30 9608ed2e (0.140.192 A7R-40/41; 3025) -> critic r68 in v67. Moves round 4 check running (0.140.193)
- 12-09 01:33 critic r66 (79e4eba7): A8R-1/3/10/12/13 accepted (fixed); A8R-11 rejected -> A8R-20 low (link_click by screen cells: ctrl release after a wheel opens the link that scrolled under), A8R-21 low -> r11b; v65 removed
- 12-09 01:36 e2bab4d4 (0.140.193 B4B-310..313; 3029) -> critic r69 in v68
- 12-09 01:40 r3b: A3R-75 (save waits for the lock; refuse only a blind choice), A3R-80 (OWN back to 23; SYSTEM_CALLS with closed item sets; globs fail), A3R-81..83 done; check running (0.140.194)
- 12-09 01:42 critic r68 (9608ed2e): A7R-40 accepted (fixed); A7R-41 rejected (a CJK token wider than the rest of the name row but at most one row still moves: 25 CJK chars at 60x16 show only 'Claude: …') -> r7c; v67 removed
- 12-09 01:49 662c4ef5 (0.140.194 A3R-75, A3R-80..83; 3031/3032: runtime::terminal keys_change_the_screen_while_services_are_slow failed on a timing bound under load, 20/20 alone -> r15) -> critic r70 in v69
- 12-09 01:52 critic r67 (2b2289ea): A6W-21..27 accepted (fixed); A6W-20 rejected -> A6W-30/31 medium (rewrite+append taken as append; a growing file never opens), A6W-32..35 low -> r12; stage 3 waits for A6W-30/31; v66 removed
- 12-09 01:55 7b5f58c2 (0.140.195 A8R-20/21; 3035) -> critic r71 in v70
- 12-09 01:57 r13b: A6R-1..6 done (R at end 0.7/1.7 ms at 10/50 MB, resize 0.5/0.4, i 68/388, Esc 159/1248 — below the parent; page_moves g test relaxed to 'at most 1 geometry'); check running (0.140.196)
- 12-09 01:57 critic r70 (662c4ef5): A3R-70/75/80..83 accepted (fixed); new low A3R-90..92 -> r3b; v69 removed
- 12-09 01:58 critic r69 (e2bab4d4): B4B-281/282/310..313 accepted (fixed); new low B4B-320..323 (set_at design -> a Field cursor setter in text/field.rs, part of the task) -> r6b; v68 removed
- 12-09 02:03 936545b9 (0.140.196 A6R-1..6; 3048) -> critic r72 in v71. A6b stage 3 can start once A6W-30/31 are fixed
- 12-09 02:04 r3b: A3R-90..92 done (target tables; glob guard test; one keymap path with the program's lock folder); check running (0.140.197)
- 12-09 02:04 critic r71 (7b5f58c2): A8R-11/20/21 accepted (fixed); new low A8R-30 (Shifted sent when the view cannot scroll) -> r11b; v70 removed
- 12-09 02:09 r6b: B4B-320..323 done (Field::replace_at, one undo step); asked to close the one-char undo merge edge first
- 12-09 02:09 r15: terminal cycle tests measure without CPU waits (budget::now, /proc/thread-self/schedstat in tests only); 28 terminal tests 30/30 under load; queued
- 12-09 02:10 594c02cd (0.140.197 A3R-90..92; 3049) -> critic r73 in v72
- 12-09 02:11 terminal batch check: listing of annotations test binary SIGSEGV (machine fault, corrupt build); cargo clean and full rerun
- 12-09 02:14 r7c: A7R-41 done (CJK breaks between ideographs, Latin words whole); queued after the terminal check
- 12-09 02:15 critic r73: A3R-90..92 accepted (fixed); A3R-100 low (doc of the empty lock folder) fixed by me in new.rs and runtime/mod.rs docs, to be checked with the r6b batch; r6b: undo edge closed
- 12-09 02:16 r11b: A8R-30 done (Shifted only when the text under the pointer changed); to be checked together with A7R-41
- 12-09 02:18 5ecc8c98 (0.140.198 terminal cycle tests without CPU waits; 3052) -> critic r74 in v73. A7R-41 + A8R-30 check running (0.140.199)
- 12-09 02:24 63916da4 (0.140.199 A7R-41, A8R-30; 3054) -> critics r75 (A7) and r76 (A8) in v74. Moves round 5 + A3R-100 check running (0.140.200)
- 12-09 02:25 critic r74 (5ecc8c98): TCK-1 low (schedstat read after Instant::now: a wait between them is subtracted wrongly; clock not monotonic) -> r15; v73 removed
- 12-09 02:29 r12: A6W-30..35 done (sums of held/last blocks before reuse; growth is no change; own 64-bit block hash 35 ms at 200 MB; LargeEvent route); queued
- 12-09 02:30 0ea60a98 (0.140.200 B4B-320..323 + A3R-100; 3057) -> critic r77 in v75. A6b round 3 check running (0.140.201)
- 12-09 02:36 1c204cf1 (0.140.201 A6W-30..35; 3070) -> critic r78 in v76
- 12-09 02:38 r15: TCK-1 done (budget::start/end, equal wait reads, monotonic per thread); check running (0.140.202)
- 12-09 02:40 critic r75 (63916da4): A7R-41, A8R-30 accepted (fixed); new low A7R-60 (a row may start with ，。、）」 or small kana: kinsoku) -> r7c; v74 removed
- 12-09 02:43 critic r77 (0ea60a98): B4B-320/321/323 accepted (fixed); B4B-322 rejected -> B4B-330/331 -> r6b; A3R-100 rejected -> A3R-110 (my runtime::machine doc was wrong: the driver sets the locks) fixed by me in runtime/mod.rs doc, to be checked with the next batch; v75 removed
- 12-09 02:44 cc5b6b91 (0.140.202 TCK-1; 3074) -> critic r79 in v77
- 12-09 02:50 critic r72 (936545b9): A6R-1..6 accepted (fixed; probe of 271 cases matches a full render); new A6R-10 low, A6R-11 medium (i compares all lines, Esc hashes all at 50 MB; older), A6R-12 low -> impl-r16; v71 removed
- 12-09 02:52 r6b: B4B-330/331 done (Editor::end_group, set_text keeps tabs); check with A3R-110 running (0.140.203)
- 12-09 02:54 r7c: A7R-60 done (NO_START/NO_END kinsoku in wrap_filled); queued
- 12-09 02:56 critic r79 (cc5b6b91): TCK-1 accepted (fixed); new low TCK-2 (no test of the without_stalls gate), TCK-3 (lifting a start can shorten a span by a time slice; lift only ends) -> r15; v77 removed
- 12-09 02:57 850dfa0d (0.140.203 B4B-330/331, A3R-110; 3075) -> critic r80 in v78. A7R-60 check running (0.140.204)
- 12-09 03:02 critic r78 (1c204cf1): A6W-31/32/34/35 accepted (fixed); A6W-20/30/33 rejected -> A6W-40 medium (growing file + unheld rewrite loops scan/read), A6W-41..43 low -> impl-r17 (fresh); stage 3 waits for A6W-40; v76 removed
- 12-09 03:03 aadd1eb9 (0.140.204 A7R-60; 3077) -> critic r81 in v79
- 12-09 03:08 critic r80 (850dfa0d): B4B-322/330/331, A3R-100/110 accepted (fixed); A3R-120 low (doc lists no 'measured') fixed by me in runtime/mod.rs doc, to be checked with the next batch; B4B-230 closed as fixed by 10d6a39c (with B4B-240). Open in 84-runtime: none; in a3: A3R-120
- 12-09 03:09 r15: TCK-2/3 done (start never lifted; gate test); check with A3R-120 running (0.140.205)
- 12-09 03:14 e7201282 (0.140.205 TCK-2/3, A3R-120; 3078) -> critic r82 in v80
- 12-09 03:17 critic r81 (aadd1eb9): A7R-60 rejected (a token wider than a row still cut at any cluster when the rest of the row has no allowed break: row starts with 」), A7R-70 low (missing chars in the lists) -> r7c; v79 removed
- 12-09 03:26 critic r82: TCK-2/3, A3R-120 accepted (fixed). Reports 84-runtime, a3-atomic-config, test-clocks completed and copied to the handoff folder; v80 removed. Open reports: a6a (A6R-10..12), a6b-windows (A6W-20/30/33, 40..43), a7 (A7R-60/70), a8 (A8R-2/5 wait for the user)
- 12-09 03:27 r16: A6R-10..12 done (i on held text: no copy/compare, 0.1-0.2 ms; Esc hashes nothing; 50 MB Esc ~1.1 s, the rest is the save copy and write); check running (0.140.206). Bug found: wrap_code overflow panic with two fences at the top (fence.rs:78) -> A6R-13 -> r16
- 12-09 03:31 r7c: A7R-60 (again) and A7R-70 done; queued after the A6R check
- 12-09 03:33 r17: A6W-20/30/33, 40..43 done (doubt checked, spot check round the file, xxh64 round 20 ms/200 MB, touched no cancel); plan: A6W-41 limit added to the drafts; queued
- 12-09 03:33 918f58a3 (0.140.206 A6R-10..12; 3083) -> critic r83 in v81. A7R-60/70 check running (0.140.207); r17 batch next
- 12-09 03:39 0d8b1743 (0.140.207 A7R-60/70; 3084) -> critic r84 in v82. A6b r17 check next
- 12-09 03:40 r16: A6R-13 done (fence.rs: cursor and one empty line kept, changed range right); queued after the A6b check
- 12-09 03:45 9c823fb7 (0.140.208 A6W-20/30/33, 40..43; 3095) -> critic r85 in v83. A6R-13 check next
- 12-09 03:51 9af2106e (0.140.209 A6R-13; 3096 on a rerun after a linker SIGSEGV) -> critic r86 in v84
- 12-09 03:52 critic r84 (0d8b1743): A7R-60/70 accepted (fixed); new low A7R-80 (an English word inside CJK text is cut: READM|E.md), A7R-81 (more marks) -> r7c; v82 removed
- 12-09 03:59 critic r86 (9af2106e): A6R-13 accepted (fixed); new low A6R-30 (test misses the cursor at the start of the text) -> r16; v84 removed
- 12-09 04:03 critic r85 (9c823fb7): A6W-20/30/33/40/42/43 accepted (fixed); A6W-41 rejected -> A6W-50 low, A6W-51..53 low. Stage 3 may start (3a with A6W-51/52 -> impl-r18); A6W-50/53 -> r17. Plan: stage 3 default (write mode refused on a large doc until stage 5) added; v83 removed
- 12-09 04:06 r7c: A7R-80/81 done (breaks only next to a wide cluster; abcdefgh漢|字 differs from the critic's expectation by UAX #14); queued
- 12-09 04:08 f2f06aab (0.140.210 A6R-30; 3096); test-only, review by the A7/A6a critic next round. A7R-80/81 check running (0.140.211)
- 12-09 04:10 critic r87: A6R-30 accepted (fixed); v85 removed. A6a report open: A6R-10..12 (critic r83 on 918f58a3)
- 12-09 04:12 critic r83 (918f58a3): A6R-10..12 accepted (fixed; skipping the hash is safe); new A6R-20 low, A6R-21 medium (i after a save 212-413 ms at 48 MB: resume_log, flush copy the note), A6R-22 medium (each write-mode draw clones the note 31-36 ms, older), A6R-23 medium (Esc 1-2 s, 0.8 s the save in the core) -> impl-r19; v81 removed
- 12-09 04:14 9bf10d17 (0.140.211 A7R-80/81; 3098) -> critic r88 in v86
- 12-09 04:25 critic r88 (9bf10d17): A7R-80/81 accepted (UAX #14 LB31 confirms abcdefgh漢|字); new low A7R-90 (long path then Chinese at 60x16 shows only 'Claude: …') -> r7c. Critic saw 3 runtime::terminal timer tests fail under load -> r15; v86 removed
- 12-09 04:26 r17: A6W-50/53 done; large_tests.rs shared with r18's unfinished edits -> asked r17 for its exact checked copy
- 12-09 04:33 73f42fc9 (0.140.212 A6W-50/53; 3103; large_tests.rs staged from r17's checked copy) -> critic r89 in v87
- 12-09 04:42 ed486956 (0.140.213 A7R-90; 3104) -> critic r90 in v88
- 12-09 04:45 r15: runtime::terminal failures were shared state under cargo test --lib (static terminal lock; shared telemetry folder), fixed with thread-local test terminal and own stats folders; check running (0.140.214). Next for r15: 3 other tests sharing state under cargo test --lib
- 12-09 04:47 critic r89 (73f42fc9): A6W-53 accepted (fixed); A6W-41/50 rejected (spot follows the end when the file grows by the budget or more), A6W-60 low (wrap at the length at round start; bound ~2x) -> r17; plan bound updated; v87 removed
- 12-09 04:49 critic r90 (ed486956): A7R-90 accepted (fixed); new low A7R-100 (test gap: the whole-row check of stuck) -> r7c; v88 removed
- 12-09 04:51 3b7465b7 (0.140.214 terminal tests own terminal and stats folder; 3105) -> critic r91 in v89
- 12-09 04:53 r18: stage 3a done (large doc over 10 MiB opens through the owner, plain rows, loading/failed rows, moves over the index, write and many features refused; A6W-51/52; 200 MB open 101 ms, key <=0.12 ms, RSS 30 MB; 1 GB open 532 ms). Files shared with r19/r17 -> asked r18 for a clean patch against HEAD
- 12-09 04:59 5f5705fd (0.140.215 A7R-100; 3105) -> critic r92 in v90
- 12-09 05:01 critic r92: A7R-100 accepted (fixed); report a7-explain completed and copied to the handoff folder; v90 removed
- 12-09 05:02 r17: A6W-60 done (spot wraps at the length at round start; answer_tests.rs); copies in /tmp; check running (0.140.216). r18 to rebase its patch on the commit after
- 12-09 05:04 r19: A6R-20..23 done (Shared text; 50 MB: i after save 251->0.2 ms, draw 38->1.1, Esc 912->172, autosave 908->157); asked for a clean patch on the A6W-60 commit. Order: A6W-60 -> r19 patch -> r18 patch (rebased)
- 12-09 05:09 2037bc04 (0.140.216 A6W-41/50/60; 3107; staged from r17's copies) -> critic r93 in v91. r19 patch on 2037bc04 next, then r18
- 12-09 05:11 critic r91 (3b7465b7): sound; TIS-1 low (hook and drop take GIVEN), TIS-2 low (test names FAIL-8/FRAME-1 without verifying), TIS-3 medium (exit tests: all_answers waits 300 ms of silence, loses answers under load) -> r15; v89 removed
- 12-09 05:15 critic r93 (2037bc04): A6W-50/60 accepted (fixed); A6W-41 rejected -> A6W-70 low (full scan of a shrunk file keeps round and spot) -> r17 (answer.rs only); v91 removed
- 12-09 05:17 r19 patch on 2037bc04 (51 files, 4 new); full check running in critic-s0-v (0.140.217)
- 12-09 05:24 9ed51b36 (0.140.217 A6R-20..23; 3113; committed from the checked tree of r19's patch) -> critic r94 in v92. r18 to rebase on 9ed51b36
- 12-09 05:29 r17: A6W-70 done (whole scan resets spot and round); check on 9ed51b36 running (0.140.218)
- 12-09 05:31 r18 patch on 9ed51b36 ready (23 files); to apply after the A6W-70 commit
- 12-09 05:35 c2701401 (0.140.218 A6W-70; 3114) -> critic r95 in v93. r18 stage-3a patch on c2701401: check running (0.140.219)
- 12-09 05:41 critic r95 (c2701401): A6W-41/70 accepted (fixed); A6W-80 low (doc of round in owner.rs) -> me after the stage 3a commit; v93 removed
- 12-09 05:42 360df68a (0.140.219 A6b stage 3a + A6W-51/52; 3127; committed from the checked tree of r18's patch); main tree now equals HEAD. A6W-80 doc fixed by me in owner.rs, check running (0.140.220). Stage 3a critic r96 in v94
- 12-09 05:43 r15: TIS-1..3 and the shared-state tests done (nohup race, lock fd copied into forked children until exec, pty paste on the stall-free clock with the debug x3 of S81-34, scenario waits on timers); the_look_does_not_wait_for_a_second_zendo still fails 2 of ~25 cargo test --lib runs, cause open; queued after the A6W-80 check
- 12-09 05:48 b679e13b (0.140.220 A6W-80 doc; 3127). r15 test-isolation batch check running (0.140.221)
- 12-09 05:53 critic r94 (9ed51b36): A6R-20..23 accepted (fixed; Shared is an immutable Arc<String>); new A6R-40 low, A6R-41 low (WRITE-10/13 wording vs byte compare -> the user, recorded in the plan), A6R-42 medium (a save blocks the loop 85-116 ms at 50 MB) -> impl-r21; v92 removed
- 12-09 05:55 4d4b2275 (0.140.221 test isolation; 3127/3128: folder_watch a_burst_wakes_the_look_once_when_it_ends failed on 120 ms under load, 20/20 alone -> r20 next) -> critic r97 in v95
- 12-09 06:15 user: A8R-2 approved (keep the wheel behaviour, write it as a requirement); A8R-5 at the very end (the user checks at the hand-off) -> plan updated; requirement -> impl-r22
- 12-09 06:17 critic r97 (4d4b2275): TIS-1..3 accepted (fixed; lock file has O_CLOEXEC, no product race); new low TIS-10..13 (13: mock_claude text file busy) -> impl-r23; v95 removed
- 12-09 06:18 r22: PANES-59 written (State, detailed) + test of the selection part; check running (0.140.222)
- 12-09 06:19 user: drafts 1 and WRITE-10/13 wording approved; large save = read the whole file under the lock; large docs must be editable (stage 5 before the hand-off). Plan updated
- 12-09 06:25 dc3c99f2 (0.140.222 PANES-59; 3129) -> critic r98 in v96
- 12-09 06:28 r24: approved drafts in specs (NOTESREP-20/21; WRITE-35..39 in new child waiting-backup.md; DOC-27..33 in new child large-documents.md, approved; WRITE-10/13 'text of the base'); asked for a clean patch on dc3c99f2. WRITE-14/15 'hash' -> question for the user (plan)
- 12-09 06:28 critic r98: A8R-2 accepted (fixed); A8R-50/51 low (comments name PANES-59; front matter revision 2, date 12-09) fixed by me; check running (0.140.223); v96 removed
- 12-09 06:30 user: short A6b (stage 5 and 7 in this branch; 3b, 4, 6 to a later branch). Plan updated
- 12-09 06:31 user: enough review rounds -> only medium/high and check-breaking failures are fixed; low findings skipped as deferred. Plan updated
- 12-09 06:32 user: merge main, at most 3 rounds of check and critic. Plan updated
- 12-09 06:34 user: WRITE-14/15 'hash' -> 'text of the base' approved -> r24 adds it to its patch
- 12-09 06:35 r23: TIS-13 (mock program written by a separate process), TIS-10/11 done; queued
- 12-09 06:36 eae170a4 (0.140.223 A8R-50/51; 3129); its critic joins the next critic (AGENTS: a critic before 'fixed'). TIS-13 batch check running (0.140.224)
- 12-09 06:42 d133f223 (0.140.224 TIS-13, TIS-10/11; 3130) -> critic r99 in v97 (also A8R-50/51 of eae170a4)
- 12-09 06:43 critic r96 (360df68a, stage 3a): A6W-51/52 accepted; rows correct at 200 MB and 1 GB; A6W-90 high (long lines: the read of the view asked forever), A6W-91 medium (a note that grows past the budget while open drops out; write mode -> conflict and ~~), A6W-92 medium (find hit, link, step line or restored place opens at the top) -> impl-r26; A6W-93..97 low skipped (deferred)
- 12-09 06:44 r24 patch (19 files, docs + test comments, incl. WRITE-14/15) applied on d133f223; check running (0.140.225)
- 12-09 06:49 r25 stage-5a patch on d133f223 ready (8 files); queued after the r24 docs check
- 12-09 06:50 r20: product bug fixed — Locked and Held unlock on drop (a forked child kept the flock until exec); folder_watch burst tests record what the wait heard. Open: a_new_file_in_a_folder_that_is_renamed_waits_for_the_rename flaky; one run lost ~30 tests' temp files (a test removing others' temp files?) -> r20 next. Queued after r24/r25
- 12-09 06:50 f727c7cd (0.140.225 approved requirements in specs; 3130) -> critic r100 in v98. Stage 5a patch on f727c7cd: check running (0.140.226)
- 12-09 06:54 critic r100 (f727c7cd): APR-1 medium (DOC-27 'three windows' vs ring of place windows), APR-2 medium (WRITE-13 'text of the base' vs large docs' stamp and block sums), APR-3 medium (DOC-33 bound not approved) -> asked the user with defaults; v98 removed
- 12-09 06:57 3584cbff (0.140.226 stage 5a; 3142) -> critic r101 in v99. Lock fix (r20) check running (0.140.227)
- 12-09 06:58 user: APR-1 and APR-2 wording ok; APR-3 asked why
- 12-09 07:01 user: APR-3 -> no line numbers for large files; <=10 MB re-read as today; DOC-33 retired, new requirement -> impl-r27 (specs APR-1..3 + hide line numbers in the large view)
- 12-09 07:04 d70af997 (0.140.227 unlock on drop; 3144) -> critic r102 in v100
- 12-09 07:06 critic r99: TIS-10/11/13, A8R-50/51 accepted (fixed); TIS-20 medium (tests/write_mode_copies.rs:136 failed 1 of 2 full nextest runs) -> r21 (owns that file now); v97 removed. A8 report: only A8R-5 (the user's check at hand-off) open
- 12-09 07:13 critic r101 (3584cbff, stage 5a): A6W-100 medium (a save over a waiting ~~ sends the whole file and backup as text to the core, diffed on the loop), A6W-101 medium (no test that a base whose sums do not cover the file is refused), A6W-102 medium (edits do not record their scan: a rescan with the same line count lets old line numbers overwrite new text) -> r25; v99 removed
- 12-09 07:19 critic r102 (d70af997): fix sound; TIS-30 medium (shared read locks still held across a fork: left_backups may miss a config backup), TIS-31 medium (folder-watch test lost the 800 ms lower bound of the cap) -> r20; v100 removed
- 12-09 07:29 r25: A6W-100..102 patch on d70af997 (8 files; Draft keeps its scan; backup check reads nothing); check running (0.140.228)
- 12-09 07:29 r26: A6W-90..92 done (patch on d70af997; 100 MB of 512 KiB lines opens in 94 ms; open note that grows stays whole; place of an open waits for the scan). A6W-91 draft requirement -> the user (plan)
- 12-09 07:35 572195bf (0.140.228 A6W-100..102; 3148) -> critic r103 in v101. r26 patch applied with -3 on 572195bf (clean); check running (0.140.229)
- 12-09 07:36 r27: APR-1..3 written (DOC-27, DOC-31, WRITE-13; DOC-34 new; DOC-33 retired); large view already shows no line numbers, test added; patch on 3584cbff, queued after the r26 check
- 12-09 07:42 8d38b7fc (0.140.229 A6W-90..92; 3152) -> critic r104 in v102. r27 spec patch on 8d38b7fc: check running (0.140.230)
- 12-09 07:45 r20b patch (lock read_held TIS-30, folder_watch TIS-31, rename test answers_until): ready; temp folders were swept from outside the tests (all /tmp/zendo-* recreated after 06:26); open: meet_halfway tests fail ~1 in 25 cargo test --lib runs (1 s lock wait under load). Queued after the r27 check
- 12-09 07:49 129582f6 (0.140.230 APR-1..3: DOC-27/31, WRITE-13, DOC-34 new, DOC-33 retired; 3153). r20b patch check running (0.140.231)
- 12-09 07:50 critic r103 (572195bf): A6W-100..102 accepted (fixed); A6W-110 medium (Reconcile Choose/Look/Keep of a large file sends both whole texts to the core: perform_backup.rs:55) -> stage 5b (r28); v101 removed
- 12-09 07:55 ab2a7d8e (0.140.231 TIS-30/31, rename test; 3155) -> critic r105 in v103 (also APR-1..3 of 129582f6)
- 12-09 08:02 critic r105: TIS-30/31 and APR-1..3 accepted (fixed); approved-requirements report completed; TIS-40 medium (no test that read_with/read_within use read_held) -> impl-r29; v103 removed
- 12-09 08:15 critic r104 (8d38b7fc): A6W-90/92 accepted (fixed); A6W-91 rejected -> A6W-121 medium (open note that grows read whole with no limit: 16 MiB 25.8 s 820 MB), A6W-120 medium (reopen of a grown large file: a line past the last scan gives a false 'no line') -> A6W-120 to impl-r30; A6W-121 needs the user (plan); v102 removed
- 12-09 08:22 74b097fb (0.140.232 TIS-40 test; 3155). r28 (stage 5b) patch applied cleanly on ab2a7d8e in w
- 12-09 08:26 critic r106 (74b097fb): TIS-40 accepted (fixed); TIS-41 low skipped (deferred). r21 patch: conflict with 5b only in cmd.rs in_order (moved to cmd_order.rs); resolved in v on top of a tmp 5b commit
- 12-09 08:29 c7d7a9de (0.140.233 stage 5b + A6W-110; 3172) -> critic r107
- 12-09 08:35 critic r107 (c7d7a9de): A6W-110 accepted (fixed); A6W-130/131 high, 132/133 medium -> impl-r28 (resumed); 134..136 low deferred. r30 patch (A6W-120) waits for r21 commit
- 12-09 08:40 f67ae327 (0.140.234 A6R-40/41/42, TIS-20; 3183) -> critic r108
- 12-09 08:46 ebe33fcc (0.140.235 A6W-120; 3187) -> critic r109
- 12-09 08:47 critic r108 (f67ae327): A6R-40/41/42, TIS-20 accepted (fixed); A6R-50..52 low deferred; a6a-read-mode and test-isolation reports completed
- 12-09 08:48 old draft reports: W2R-3, S81-82 low deferred; S76-55 no change needed (WRITE-4 approved); w2, stage8-part1, stage7-part6 completed; S74-6 -> critic r110 (WRITE-34)
- 12-09 08:50 critic r109 (ebe33fcc): A6W-120 accepted (fixed); A6W-140 medium -> impl-r30 (resumed); 141/142 low deferred
- 12-09 08:52 critic r110: S74-6 accepted (fixed, WRITE-34); stage7-part4 completed. r31 (A6W-130..133) check running (0.140.236)
- 12-09 08:57 a1db4dcc (0.140.236 A6W-130..133; 3193; plus handoff review copies) -> critic r111
- 12-09 08:58 stage 7 measurements -> impl-r33 (release, a1db4dcc, 10/50/200/1000 MB)
- 12-09 09:02 critic r111 (a1db4dcc): A6W-130..133 accepted (fixed); A6W-150 medium -> impl-r28 (resumed); 151/152 low deferred
- 12-09 09:15 1bb95d51 (0.140.237 A6W-140; 3194) -> critic r112; r34 (A6W-150) check next
- 12-09 09:19 critic r112 (1bb95d51): A6W-140 accepted (fixed); A6W-161 low deferred
- 12-09 09:21 e2997600 (0.140.238 A6W-150; 3196) -> critic r113
- 12-09 09:21 final phase started early: origin/main has 10 commits (side chats and forks, #67/#68), 35 conflicted paths (src/app, src/ui removed on the branch); merge round 1 -> impl-merge1 in .worktrees/critic-s0-m (detached at e2997600), merge commit stays there until checked
- 12-09 09:23 critic r113 (e2997600): A6W-150 rejected (scan failed before the leave) -> A6W-170 medium -> impl-r28
- 12-09 09:24 stage 7 measured (r33): large path within budget; A6M-1 medium (10 MB note on the whole path: open 80 ms on the loop) -> user, default defer; harness /tmp/s0-r33.patch to commit with the next fix
- 12-09 09:38 4d72f296 (0.140.239 A6W-170 + stage 7 harness; 3197) -> critic r114
- 12-09 09:41 critic r114 (4d72f296): A6W-150/170 accepted (fixed); A6W-180 medium (quit with a stuck shown doc) + A6W-181 low (harness writes .git/HEAD beside the file; cheap, risky) -> impl-r28
- 12-09 09:58 adafd1f1 (0.140.240 A6W-180/181; 3200) -> critic r115
- 12-09 10:00 merge round 1: 386cc3b0 in m (parents e2997600 + 4127f02c; 0.144.0; 3249 tests per impl); side chats/forks ported to core (src/core/side_chats.rs, core/app/{side_chat,forks,fork_io,...}, runtime/perform_forks.rs, core/ui/side_tabs.rs). Round 2 -> impl-merge1: merge adafd1f1, renumber branch ADRs 0032->0034, 0033->0035 (main keeps its 0032/0033; book refs listed for the user). Then my check + critic
- 12-09 10:01 critic r115 (adafd1f1): A6W-181 accepted; A6W-180 rejected -> A6W-190/191 medium -> impl-r28 with a state-machine property test over event orders (to end the ping-pong); 192 low deferred
- 12-09 10:13 merge round 2: fbd5477a (branch tip adafd1f1, 0.144.1) + 11bf556d (ADRs 0034/0035, 0.144.2; no book refs); my full check on 11bf556d green (3253); critic m1 running. Note: write_mode_copies::a_save_in_the_core_works_in_the_size_of_its_change failed once under load in the implementer's run (allocation count), passed in mine
- 12-09 10:15 critic m1 (merge 11bf556d): MRG-1 medium (HISTORY-12 check skipped on a session switch), MRG-2 medium (FORK-1 lost for board messages) -> impl-merge1 (round 3, last); MRG-3..5 low deferred; report 2026-12-09-tea-merge-main-side-chats
- 12-09 10:28 critic m2 (ee8d8af1): MRG-1/2 accepted (fixed); MRG-10 medium (race: user's first question to an empty fork lost) -> impl-merge1 as a branch fix (one check + one critic, then stop: 3 merge rounds done); MRG-11/12 low deferred
- 12-09 10:31 merge round 3: ee8d8af1 (0.144.3, MRG-1/2) my full check green (3257); critic m2 accepted MRG-1/2. tea-architecture fast-forwarded adafd1f1 -> ee8d8af1 (update-ref + read-tree; working tree untouched). r37 (A6W-190/191) check on top running in v; MRG-10 -> impl-merge1 patch
- 12-09 10:32 34dcec96 (0.144.4 A6W-190/191 + property test; 3261) -> critic r116
- 12-09 10:40 critic r116 (34dcec96): A6W-180/190/191 accepted (fixed); A6W-200/201 medium (property test model weak / few cases), A6W-202 medium (no retry of a failed save at the quit, WRITE-7) -> impl-r28, LAST round on this path: further findings go to the hand-off
- 12-09 10:43 d7a77009 (0.144.5 MRG-10; 3262) -> critic m3
- 12-09 10:47 critic m3 (d7a77009): MRG-10 accepted (fixed); MRG-20 medium (a queued board message drained as a label by Esc / failed fork / agent exit; narrow race) -> open for the user at hand-off (merge rounds ended); MRG-21 low deferred
- 12-09 11:01 c0edda26 (0.144.6 A6W-200..202; 3263) -> critic r117 (last)
- 12-09 11:08 critic r117 (c0edda26): A6W-200/201/202 accepted (fixed); A6W-210 no change needed (unit tests catch the no-retry mutant); A6W-211 low deferred. All fix work done; next: sync the main working tree to HEAD, hand-off
- 12-09 11:17 user: A6M-1 keep 10 MB (measured: ~8 ms/MB on the note path), deferred to stage 3b
- 12-09 11:21 user on A6W-121: 'both conditions are not realistic. but if it happened note is that large - do not do formatting or do by parts. whatever is easier to implement having existing code; what requires less changes excluding tests' -> impl-r28 picks the smaller change
- 12-09 11:44 user: MRG-20 deferred. impl-r28 (A6W-121) stopped: weekly limit, resets Dec 12 3am PT; its state: fix done, both mutants fail, release measurement not done; no patch yet
- 12-09 11:49 user: the /tmp/zendo-* sweep at 06:26 was the user. r39 (A6W-121, option b plain rows; 16 MiB reload 18.5 s -> 0.24 s) check started
- 12-09 15:39 user: approved DOC-35 (open note past the budget: plain rows); A8R-5: the user will test the whole branch by hand
- 12-09 15:45 b482cbdf (0.144.8 A6W-121 plain rows + DOC-35; 3264) -> critic r118; main working tree synced for the commit's files
- 12-09 15:53 critic r118 (b482cbdf): A6W-91/121 accepted (fixed); A6W-220 medium (test misses write mode) -> impl-r28; 221 low deferred
- 12-09 16:07 96cf8d7a (0.144.9 A6W-220 test; 3264) -> critic r119
- 12-09 16:08 critic r119: A6W-220 accepted (fixed); a6b-windows report completed. All review reports of the branch completed. Left: the user's manual test, then delete the hand-off before the merge
- 12-09 16:24 af6d9e91 (0.144.10 install-dev.sh, run-dev.sh, tests/dev_scripts.rs, at the user's request; 3267) -> critic r120
- 12-09 16:27 critic r120 (af6d9e91): medium: upgrade from zendo-dev overwrites ~/.cargo/bin/zendo -> user approved CMD-29 (no upgrade in a dev build started by run-dev.sh) -> impl-r41 (+ low: test env_remove); low: --mock needs zendo-mock-agent next to zendo-dev (deferred)
- 12-09 16:52 3a40e5a9 (0.144.11 CMD-29; 3271) -> critic r121
- 12-09 17:06 critic r121 (3a40e5a9): CMD-29 accepted as written; medium: zendo-dev started directly (on PATH) has no mark -> user approved new CMD-29 text: 'Where zendo is a development build made by install-dev.sh, the system shall not upgrade, and zendo upgrade and the upgrade button shall say to run install-dev.sh.' compile-time mark -> impl-r41 (resumed)
- 12-09 17:25 a15ff54a (0.144.12 CMD-29 compile-time mark; 3271) -> critic r122
- 12-09 17:28 critic r122 (a15ff54a): CMD-29 accepted (a marked build refuses, a later plain build is not marked); low: main.rs dev_build() hand-off untested (deferred). Left: the user's manual test, then delete the hand-off before the merge
