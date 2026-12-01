---
status: "draft"
date: "2026-11-30"
branch: "tea-architecture"
level: "the stages and the tasks of the work that the handoff of the branch describes"
---

# The core and the runtime for all of zendo: Implementation Plan

A task with `[x]` is done; the [handoff](tea-architecture.md) has the state and what differs from
the task as it was planned.

**Goal:** The whole TUI of zendo keeps the rules of `docs/zendo/internals` (ADR 0028, ADR 0029):
a core that does no IO, a runtime that does all of it, and `src/tea_demo` as the example of each
pattern.

**Architecture:** The move is in place, one mechanism at a time (decision of the user,
2026-11-29): messages and time, commands, subscriptions, layout with a pure view and a hit map,
components with overlays and the keymap, the document, the file writes, the frame writer. After
each stage the whole test suite passes, and a ratchet test holds the number of old patterns that
are left: it can only go down.

**Tech Stack:** Rust, ratatui 0.30, tokio, `notify` 8.2 (already a dependency of the demo), `syn`
for the source checks.

**Spec:** `docs/zendo/internals/internals.md` and its children (approved 2026-11-29), the zendo
book, `docs/milestones/tea-architecture.md`. Maps of the code before the move:
`map-state-events.md`, `map-io.md`, `map-view-input-tests.md` in the folder `tea-architecture` beside this file.

## Global Constraints

- Branch `tea-architecture`; small commits, each with a patch version; one squashed commit on
  `main` at the end (decision of the user: one commit), with a version above `main` at that
  time: the plan named `0.128.0`, and `main` passed it.
- `main` stays as it is until that commit. The branch is pushed to `origin`; no pull request
  before the user asks.
- AGENTS.md: file ≤ 300 lines, function ≤ 70 lines, tests in `*_tests.rs`, tests name requirement
  IDs, TDD, user data written only through `zendo::atomic` or the writer of stage 7.
- After each task: `cargo clippy --all-targets -- -D warnings`, `cargo test --lib`, and the
  integration tests that the task touches. After each stage: `cargo test --no-fail-fast`; the
  only failures allowed are those of `main` at 50457bd (`chip_view::the_transcript_shows_chips_
  and_opens_them`; `background` and `setup::sync` fail by chance).
- The demo is not used by zendo, and zendo not by the demo (TEA-1): patterns are copied.
- What the user sees does not change, except where a requirement of the internals says so: the
  writes in place with a backup and the conflict dialog (ADR 0029), the open of a document as a
  command with the shimmer (DOC-12, DOC-13), a "loading" first frame (CORE-7).
- A stage ends with a review by a critic with a new context, and its findings get outcomes before
  the next stage starts.
- The journal `tea-architecture/progress.md` gets one entry for each finished task; the handoff
  beside this plan has the state for the next agent.

## Review Focus

1. Keys typed while a command runs (a save, a tree scan, an agent turn): no key is lost and their
   order holds. Test in stage 2: `keys_keep_their_order_while_a_write_runs`.
2. An answer that comes after the user moved on (a different document, session or query): it
   does not show. Test in stage 2: `a_late_answer_of_an_old_request_does_not_show` (TICKET-1).
3. Quit while writes wait, and quit with a conflict open: nothing is lost (WRITE-7). Test in
   stage 7: `the_exit_completes_the_waiting_writes`.
4. A resize while an overlay or the float is open: the layers keep their order and no cursor is
   outside its text (LAYOUT-3, LAYOUT-6). Test in stage 4:
   `a_resize_under_an_overlay_keeps_each_cursor_visible`.
5. A PTY that prints without end: keys still change the screen within the budget (ASYNC-7,
   BUDGET-1). Test in stage 3: `keys_change_the_screen_while_a_terminal_floods`.

## Decisions made in planning

- **The driver.** `zendo::runtime::Driver` holds the model and an inline executor: it gives a
  message to `update`, does the commands at once on the calling thread, and gives their results
  back until nothing is left. `tests/common::app()` returns it; it derefs to the model, so
  `app.focus` in a test still reads, and `on_key`, `on_mouse`, `tick`, `draw` are its methods. The
  52 integration test files keep their shape. The loop of the program uses the asynchronous
  executor with the same `perform` functions.
- **The outbox.** During the move, the model has `out: Vec<Cmd>`; a handler pushes a command, and
  `update` returns the drained list. Stage 5 removes it: each component then returns its commands.
- **Names.** New code goes to `src/runtime`. `src/app` and `src/ui` keep their names until stage
  5, which regroups them by component into `src/core`. `src/tui` goes in stage 8.
- **Handles leave the model** (MODEL-2, MODEL-5): the agent handle and its channel, the PTYs, the
  find worker, the music control, the telemetry writer, the syncer, the askers move to
  `runtime::Services`; the model keeps what is known about each.
- **A terminal** is a service: its reader thread parses the PTY (ASYNC-7) and gives the core a
  snapshot of the screen as a message, at most one for each cycle; the view draws the snapshot.
- **A selection** copies text from the model where the model has the rows (reader, transcript);
  for a terminal the snapshot gives the text.
- **Tests that name internals requirements**: each acceptance test that a specification names is
  written in the stage that delivers its requirement, so that stage 8 can set `implemented`.

---

## Stage 0: the net

- [x] 0.1 Record the baseline: `cargo test --no-fail-fast` on the branch; write the failing tests
  to `progress.md`.
- [x] 0.2 `tests/core_source.rs` with `tests/core-baseline.toml`: counts, for the files of
  `src/app`, `src/ui`, `src/agent/work`, of (a) files that name an IO path outside a closed list
  (the list of `tests/tea_demo_source.rs`), (b) clock reads (`Instant::now`, `Local::now`,
  `SystemTime::now`, `elapsed()`), (c) `&mut App` or `&mut` state in a function of `src/ui`,
  (d) reads of `.frame.` in `src/app`, (e) `KeyCode::` literals except `Esc`, (f) methods of
  `impl App`. Each count must be equal to its baseline, as in `tests/traceability.rs`.
- [x] 0.3 `src/runtime/mod.rs` with `Driver { app: App }`, `Deref`/`DerefMut` to `App`, and the
  methods `on_key`, `on_paste`, `on_mouse`, `on_focus`, `on_agent`, `tick`, `draw` that call the
  app. `tests/common` (`mod.rs`, `rekey.rs`) return and take `Driver`. All tests pass with no
  other change.

## Stage 1: messages and time (MSG-1 to MSG-6, CORE-2)

- [x] 1.1 `src/app/msg.rs`: `pub enum Msg { Key(KeyEvent), Paste(String), Mouse(MouseEvent),
  Focus(bool), Agent(agent::Event), Tick, FindReady, Pulse }` and `pub struct At { instant:
  Instant, local: DateTime<Local> }`. `App::update(&mut self, msg: Msg, at: At) -> Vec<Cmd>` sets
  `self.now = at` and calls the old handlers; `Cmd` is an empty enum in `src/app/cmd.rs` with the
  outbox. Test: `each_event_goes_through_update` (MSG-2).
- [x] 1.2 The loop (`src/tui/mod.rs`) and the driver call only `update`; the old entry points
  become private. The burst of keys of one cycle goes to `update` one by one, then one draw
  (ASYNC-2, ASYNC-8).
- [x] 1.3 Time is data: each clock read of count (b) becomes `self.now`. The view gets `now` as
  an argument. Count (b) goes to 0. Test: `the_same_messages_give_the_same_screen` for a scenario
  with no IO (MSG-4): two apps, the same messages and times, equal buffers.

## Stage 2: commands (COMMAND-1 to COMMAND-6, CORE-3, CORE-6, CORE-7, ASYNC-1 to ASYNC-6, TICKET)

One task for each class of IO in `map-io.md`. In each: the handler pushes a `Cmd`, the function
`runtime::perform::<class>` does the IO and returns messages, the model keeps the answer in a
`Latest<T>` field where a later request makes the answer old (copy of
`src/tea_demo/core/latest.rs`).

- [x] 2.1 `runtime::executor` (asynchronous, `spawn_blocking`, abort handles for tickets) and the
  inline executor of the driver; `runtime::Services`. Tests with a slow fake:
  `a_key_is_handled_while_a_command_runs` (ASYNC-1),
  `keys_keep_their_order_while_a_write_runs`.
- [x] 2.2 The saved state, the config, the keymap file, the undo logs, the drafts: the model
  marks a version, the runtime writes (the 20 sites of `state.save`, `UserConfig::update`,
  `write_keys`, `Logs::save`).
- [x] 2.3 Notes and files: load, open, reload, save, new, move, delete, templates, the disk check.
- [x] 2.4 The tree scans, the structure, git (branch, `show`, `log`, `diff`), the worktree diff.
- [x] 2.5 Find: the worker becomes a service; the query number becomes a ticket.
- [x] 2.6 The agent: `Cmd::Agent(agent::Cmd)`, the start of the agent, the API askers.
- [x] 2.7 The sessions: open, write, resize, stop; the messages of Claude Code.
- [x] 2.8 The clipboard, the opener, the bell, the music, the fonts, the tips, the telemetry, the
  background processes, the board.
- [x] 2.9 The start: `init(config) -> (App, Vec<Cmd>)`; the runtime reads the config, each other
  read is a command; the first frame shows before the notes come (CORE-6, CORE-7). Test:
  `the_first_frame_does_not_wait`.
- [x] 2.10 Count (a) is 0 and the model holds no handle (MODEL-2). Tests:
  `a_late_answer_of_an_old_request_does_not_show` (TICKET-1), `a_replayed_log_gives_the_same_
  state` (MSG-4), `the_core_uses_no_io` (CORE-1, the check of 0.2 made strict).

## Stage 3: subscriptions (SUB-1 to SUB-10, ASYNC-7, VIEW-8 to VIEW-11, KEYMAP-9)

- [x] 3.1 `subscriptions(&App) -> Vec<Sub>` and `runtime::sources` (copy of the demo: start,
  keep, stop in threads of their own, a failure is a message).
- [x] 3.2 Sources in place of each item of `App::tick`: agent events, terminal snapshots, find
  results, tree results, the watch of the notes folder and of the open file, the board journal,
  the process scanner, the syncer, the version check.
- [x] 3.3 Timers as commands (`Cmd::Wait`) with a message at their end: autosave, the flash, the
  drafts, the holds, the quit prompt, the recaps, the names.
- [x] 3.4 Animations: the model keeps the start time, the view tells the time of the next frame,
  the runtime draws with no message (VIEW-8 to VIEW-10).
- [x] 3.5 `tick` and the 100 ms interval are gone. Tests:
  `nothing_runs_while_nothing_changes` (SUB-3), `keys_change_the_screen_while_a_terminal_floods`.
  The 250 ms poll of the services (`POLL` in `src/tui/mod.rs`) is left: task 8.5 (S3-2 of the
  stage 3 review).

## Stage 4: layout, the pure view, the hit map (LAYOUT, MOUSE, VIEW-1 to VIEW-7, VIEW-12)

- [x] 4.1 `Msg::Resize`; `layout(&App) -> Layout` gives each rectangle that `src/ui` calculates
  today, with the layers of the overlays.
- [x] 4.2 Each correction of the draw (the 15 rows of `map-view-input-tests.md`, section 2) moves
  to the end of `update` (LAYOUT-3). The IO of the draw (section 2, last list) is gone since
  stage 2.
- [x] 4.3 `view(&App, &Layout, &Cache, now) -> Ui<Msg>` with `Ui` and `Hit` copied from the demo;
  each button and row gives its message. `Frame` and count (d) are gone; count (c) is 0.
- [ ] 4.4 The cache of the view for markdown, the highlight and the diff, filled by commands
  (VIEW-4 to VIEW-7, ASYNC-4).
- [x] 4.5 Tests: `the_view_changes_no_state` (VIEW-1), `a_click_gives_the_message_of_the_
  element_on_top` (MOUSE-1), `a_resize_under_an_overlay_keeps_each_cursor_visible`. The first two
  have the names of the specifications: `the_view_does_not_change_the_model` (`tests/view.rs`)
  and the MOUSE-1 test of `src/runtime/pointer_tests.rs`.

## Stage 5: components, panels, overlays, the keymap (COMP, ACTIVE, OVERLAY, KEYMAP)

- [ ] 5.1 The component tree in `src/core`, from the fields of `App` (`map-state-events.md`,
  section 1): files with the tree, the document (reader and writer), find, the chat input, the
  threads with the transcript, the sessions, the work (delta, recaps), attention, background, the
  board, music, tips, rekey, the theme with the fonts, help, the hold, the pointer, the status
  bar, the version. Each has its own model, `Msg`, `update -> (Vec<Cmd>, Vec<Out>)` and `view`;
  the links live in the parent (COMP-3, COMP-7, COMP-11). The outbox is gone.
- [ ] 5.2 One active panel, the mode inside its panel, the overlays as one stack (ACTIVE-1,
  ACTIVE-2, OVERLAY-1 to OVERLAY-5): the fixed orders of `key_to_view` and `mouse_in` are gone.
- [ ] 5.3 Actions are an enum for each panel; the keymap gives the action, the panel gives the
  message; no key literal and no action name as a string in the core (count (e) is 0; KEYMAP-1 to
  KEYMAP-11).
- [ ] 5.4 The source checks of `tests/tea_demo_source.rs` run for `src/core` too; count (f) is 0.

## Stage 6: the document (DOC-1 to DOC-24)

- [ ] 6.1 Text, version, blocks and wrapped lines in the model of the document; the cursor is a
  position in the text; the parse is incremental (DOC-1 to DOC-8, DOC-15, DOC-16).
- [ ] 6.2 The open is one command; the previous document stays; the shimmer (DOC-9, DOC-12 to
  DOC-14).
- [ ] 6.3 The tail after a change of the structure (DOC-10, DOC-11, DOC-17, DOC-18).
- [ ] 6.4 The decoration from the cache; annotations (DOC-3, DOC-6, DOC-19 to DOC-24).

## Stage 7: the file writes (WRITE-1 to WRITE-33, FAIL-2, FAIL-7, ADR 0029)

- [ ] 7.1 The writer of the runtime: a queue for each path, the write in place with the backup,
  the base hash, the lock (copy of `src/tea_demo/runtime/safe_file.rs`, `saver.rs`).
- [ ] 7.2 The watch and the reload; the conflict as an overlay; the merge (WRITE-12, WRITE-20 to
  WRITE-22); the recovery at the start (WRITE-23, WRITE-27, WRITE-28, WRITE-33).
- [ ] 7.3 The exit (WRITE-7). `tests/user_data_writes.rs` names the writer.

## Stage 8: the frame writer, the budget, the end (FRAME, BUDGET, FAIL-8)

- [ ] 8.1 The writer thread and the measurements (copy of `src/tea_demo/runtime/frames.rs`,
  `telemetry.rs`); `src/tui` is gone; the terminal goes back after a panic.
- [ ] 8.2 `keys_change_the_screen_while_services_are_slow` (BUDGET-1) with fakes that answer after
  5 s.
- [ ] 8.3 The specifications of the internals get the status `implemented`; `tests/traceability`
  passes with no new gap; `tests/core-baseline.toml` is gone; the milestone has its completion
  record; ADR 0009, 0017, 0024, 0026 get a note where ADR 0028 changes them.
- [ ] 8.5 The services push their news, and `POLL` goes (ASYNC-1, ASYNC-3; S3-2 of the stage 3
  review): the end of a program, the hook state and the messages of Claude Code, the busy state of
  a shell, the music output, the telemetry flush and the sync label.
- [ ] 8.4 A review of the whole branch by a critic with a new context, which checks 8.5 too; then
  one commit on `main`.
