---
status: "draft"
date: "2026-11-30"
branch: "tea-architecture"
level: "the state of unfinished work for the next agent: what is done, what is next, what to watch"
---

# Handoff: the move of zendo to the core and the runtime (TEA)

The branch `tea-architecture` was rebased on `main` (`3fc64d7`, version `0.132.0`) on 2026-11-30:
the commit hashes in the notes are the ones after the rebase. The last commit of stage 4 is
`4c23e17`; the commits after it add this handoff, its check, and the fit of the tests of `main`
to the core and the runtime. This file is a working note of the branch, not project
documentation: the last commit of the work deletes it (AGENTS.md, "Handoffs").

Read this file first. Then read the plan, [tea-architecture-plan.md](tea-architecture-plan.md).

## 1. The task

The user wants the whole TUI of zendo to keep the rules of `docs/zendo/internals` (ADR 0028,
ADR 0029). The zendo book (`docs/book`) is the architecture. `src/tea_demo` is the example of
each pattern.

The decisions of the user, in the user's words:

- "taking zendo book as architecture and tea-demo as an example i wan to do full zendo
  architecture change to TEA architecture"
- "should be done as one long task with milistones as needed. main must remain stable. but
  entire work is one long session. until done."
- Approach: rework in place, one mechanism at a time. "how - plan it first. it will be one giant
  commit". The end result is one squashed commit on `main`. The plan named version `0.128.0`;
  `main` is at `0.132.0` now, so the commit takes a version above `main` (VERSION.md).
- "work autonomously"
- 2026-11-30, about the remote: "push to public one. to a branch. no prs yet."
- 2026-11-30: "work in the repo checkout", and "start from rebase to main".
- 2026-11-30: the push of the rebased branch (`git push --force-with-lease=tea-architecture:e385989
  origin tea-architecture`; the push needs the user), the experiment with a real Claude Code for
  the bug of section 11, and the version of the last commit come "only after everything else is
  done".

ADR 0028, ADR 0029 and all specifications in `docs/zendo/internals` have the status `approved`.

## 2. Where the work is

| Item | Value |
| ---- | ----- |
| Checkout | the main checkout of the repository, on the branch `tea-architecture` (decision of the user, 2026-11-30) |
| Branch | `tea-architecture`, on top of `main` at `3fc64d7`, with `main` at `24b2f21` merged |
| Version | `0.139.2` in `Cargo.toml` |
| Working tree | clean |
| Remote | `origin` = `github.com/mtuchkov/zendo` (public). The branch tracks `origin/tea-architecture`. No pull request. |
| Before the rebase | the local tag `tea-architecture-before-rebase` (`e385989`), on the machine of the rebase only |

zendo runs each agent session with a session number. Session 0 is the session of the main
checkout; another session changes code only in `.worktrees/<number>`. The worktrees of the
other sessions hold other branches: do not touch them.

WHEN `main` moves, rebase the branch on it again, or merge `main` into it, before more work:
the code of `main` that came after the start of the move still has the old patterns. What the
rebase of 2026-11-30 had to fit is in the journal.

The notes of the work are in git beside this file:

- [tea-architecture-plan.md](tea-architecture-plan.md): the stages 0 to 8 and their tasks.
- [tea-architecture/progress.md](tea-architecture/progress.md): the journal, one entry for each
  finished piece, with the names of the new types and functions. Add an entry for each piece
  that you finish.
- [map-state-events.md](tea-architecture/map-state-events.md),
  [map-io.md](tea-architecture/map-io.md) and
  [map-view-input-tests.md](tea-architecture/map-view-input-tests.md): maps of the code before
  the move, at commit `50457bd`.
- [review-2026-11-29-tea-stage1.md](tea-architecture/review-2026-11-29-tea-stage1.md) and
  [review-2026-11-29-tea-stage2.md](tea-architecture/review-2026-11-29-tea-stage2.md): copies of
  the review reports. The folder of the reports, `.agents/code-reviews`, is not in git: on a
  new checkout copy the two files there without the prefix `review-`, go on in that folder, and
  copy a report back here when you change it.

## 3. Rules that bind you

Read `AGENTS.md` at the root of the repository. The rules that matter most here:

- **Push to the branch, no pull request.** After each commit run
  `git push origin tea-architecture`. Open no pull request before the user asks. Merge into
  `main` only after the user approves. A push of this branch starts no workflow: the workflows
  run for `main` only.
- **Zero AI attribution.** No commit message, document, comment or code names an AI agent, a
  model or an AI tool. No `Co-Authored-By` line. This project rule is stronger than any default
  of your tool.
- **Language.** Talk to the user in Russian. Write documents, code and commit messages in
  English: standard technical English, and EARS for requirements.
- **Answers.** Keep answers short and concrete. Ask one question when something is unclear.
  Explain ideas with their context, not code mechanics. After the user approves, finish without
  more questions.
- **Requirements.** You write requirement text yourself. A new requirement gets the next free ID
  in its specification (this work added NOTE-35 and TEXT-18). Only edits of the book
  (`docs/book`) need the permission and the review of the user.
- **Code.** A source file has at most 300 lines, a function at most 70. Unit tests are in
  `*_tests.rs` beside the code. Tests name the requirement IDs that they verify. Use test-driven
  development: first a test that fails.
- **Tests.** Each test runs in parallel with the others, keeps its files in a folder of its own,
  and starts with a step that removes what an earlier run left.
- **Commits.** Follow `.skills/git-commit/SKILL.md`. Check each message with
  `sh .githooks/commit-msg <file>`. Each commit raises the version in `Cargo.toml` (patch) and
  runs `cargo update --package zendo`. Commit only on the branch.
- **Project structure.** Do not change top-level folders, the folders of `docs/`, or
  `project-structure.toml` unless the user asks.
- **Reviews.** A stage ends with a review by a critic: an agent with a new context that did not
  write the code. Each finding gets an outcome in a report in `.agents/code-reviews/`. The
  outcome `fixed` needs a critic review of the fix.
- **Git safety.** Never use bare `git stash` or `git stash pop`. Do not run `git stash`,
  `git checkout -- <file>`, `git restore` or `git reset` in the main checkout.

## 4. How to verify

```sh
cargo clippy --all-targets -- -D warnings
cargo nextest run --no-fail-fast   # `cargo test --no-fail-fast` where nextest is not installed
cargo test --doc
```

- The full suite takes 10 to 15 minutes. Run it in the background and do not build while it
  runs: a build replaces the test binaries.
- Before a run of the `background` tests, remove processes that an old run left:
  `pkill -f '^sleep 6[0-9][0-9][0-9]$'`.
- The full suite passed with no failure after the rebase: 1,349 tests with nextest, on Linux.
- A folder is a repository only as git takes it (ZENDO-8, `src/repo.rs`): a test makes one with
  `make_repo` of `tests/common`, and a worktree of a test has a `.git` file that names a valid
  git folder, such as `gitdir: ../../.git`.
- Known tests that fail by chance, not from this work: the `setup::sync` tests under
  `cargo test` (the tests are threads of one process, and a child of another test inherits the
  lock file), and `session::output::tests::a_c_mark_without_d_ends_when_the_terminal_is_quiet`
  when the machine is loaded.
- `tests/core_source.rs` holds the source checks. Four are strict (no IO, no clock, no handle in
  the model, the core does not name the runtime). Four are ratchets with exact numbers in
  `tests/core-baseline.toml`. When you remove an old pattern, lower its number in the same
  commit.

  | Ratchet | Now | Goes to 0 in |
  | ------- | --- | ------------ |
  | `view_takes_mut_app` | 0 | done |
  | `frame_reads` | 0 | done |
  | `key_literals` | 52 | stage 5 |
  | `app_methods` | 511 | stage 5 |

- `tests/code_size.rs`, `tests/traceability.rs`, `tests/doc_limits.rs` and
  `tests/user_data_writes.rs` also run in `cargo test`.

## 5. The architecture as it is now

`src/core` is the core: `src/core/app`, `src/core/ui`, `src/core/work` (stage 5, S1). The
notes before S1 name the old paths `src/app`, `src/ui`, `src/agent/work`; the module paths
`crate::app`, `crate::ui` and `crate::agent::work` still work until S13. `src/runtime` and
`src/tui` are the runtime.

### The core

- `App::init(cfg, &UserConfig, at, connect) -> (App, Vec<Cmd>)` (`src/app/new.rs`): no IO.
- `App::update(msg, at) -> Vec<Cmd>` (`src/app/step.rs`): the one input. It sets `self.now`,
  dispatches through `on_input`, `on_disk`, `on_service`, runs `after(timer)`, runs `fit()`, and
  returns `step::finish(app, cmds)`.
- `App::subscriptions() -> Vec<Sub>` (`src/app/sub.rs`): `Disk(Look)`, `Procs(groups)`, `Pty(n)`,
  `Board(BoardWatch)`, `Tree(Scan)`.
- `App::next_wake()` and `App::frame_wait()` (`src/app/wake.rs`): the time of the next timed
  change, and the wait before the next frame of an animation. The core reads no clock.
- `App::draw(f, at) -> Vec<(Rect, Target)>` (`src/app/fit.rs`): the wrapper around the view.
- `Msg` (`src/app/msg.rs`), `Cmd` (`src/app/cmd.rs`): data only.
- The commands of a step live in `Commands` (`src/core/app/commands.rs`), not in the model (S12
  step 2): `update` makes it and passes `cmds: &mut Commands` to each function that asks the
  runtime; the children give their commands as outs (`docs::Out::Cmd`, `agent::Out::LinkAsk`
  and `TermsAsk`, `music::Out::Ask`). `step::finish` joins the parts in the order root, library,
  link, terminals, music, then the send of the board. `step::run` is a step outside a message;
  the driver has `step` (a function with the commands of a step, then settle) and `alone`.
  `the_model_holds_no_command` (tests/core_source.rs) checks it.

### Geometry and the view (stage 4)

- `ui::layout(&App) -> ScreenLayout` (`src/ui/screen.rs`): the root rows, what fills the screen
  (`Base::Hold`, `Base::Terminal(n)`, `Base::Rows`), the panes with their areas, the float.
  Helpers: `panes()`, `pane(Focus)`, `note_area()`, `editor_area()`, `main()`,
  `terminal_size()`.
- Each pane has a pure plan that `update` and the view both call:
  `read_plan` (`src/ui/read_plan.rs`), `write_plan` (`src/ui/write.rs`), `tree_plan`
  (`src/ui/tree.rs`), `delta_plan` (`src/ui/delta_pane.rs`), `chat_places` and `transcript_plan`
  (`src/ui/chat_plan.rs`).
- `App::fit()` (`src/app/fit.rs`) runs at the end of each `update` and corrects the model with
  the same layout and plans: the focus stays on a pane that shows, the terminals get their
  sizes, the reader and the editor keep their cursor in view, the tree, the delta and the
  transcript keep their selection and scroll.
  - No scroll and no terminal size is corrected before the first `Msg::Resize` (`app.sized`).
  - An event of the agent that leaves `layout(self)` equal skips `fit` and sets `unfit`. A key,
    a paste or a mouse message runs `fit` first when `unfit` is set. The transcript keeps a view
    away from its end by itself (`Threads::start`).
- `src/ui/memo.rs`: the cache of the view. `memo(kind, stamp, make) -> Rc<V>` keeps a result
  under the hash of its input in a thread-local store of two generations. The rows of the
  reader, the rows of write mode, the diff of the delta and each message of the transcript use
  it. It makes the double use (update and draw) cheap.
- Each function of `src/ui` takes `&App`. `ui::draw(f, &App) -> Frame` builds a new frame each
  time. `ui::draw_over` draws the float layer.
- Accessors of the core that replace reads of the old frame: `shown()`, `written()`,
  `text_width()`, `words()`, `view_height()`, `visible()`, `input_width()` (all in
  `src/app/fit.rs`).

### The mouse (stage 4)

- `src/app/target.rs`: `Target` names each element that the mouse can use. `Pointed` is a mouse
  event for the core: the kind, the modifiers, the elements under the pointer (`Under`: the
  target, the position inside it, its size), and for a drag or a release the way from the press.
- `src/ui/hits.rs`: `Frame::hits()` turns the places that the view recorded into targets, the
  lower ones first.
- `src/runtime/pointer.rs`: `Mouse` keeps the hits of the last frame and turns a terminal mouse
  event into `Msg::Pointer`. `screen_text` reads the text of a selection from the last frame.
- The core gets no coordinate of the screen. A `Selection` is in the cells of its region
  (`Selection::at(origin)` places it in a frame). A pane edge drag changes the width that the
  pane had at the press.
- The copy of a mouse selection: the release gives `Cmd::ReadScreen(Selection)`, the runtime
  answers `Msg::ScreenText`, and `App::clip_out()` gives `Cmd::Copy` at the end of `update`.

### The runtime

- `src/runtime/executor.rs`: a lane thread for the commands in order (`Cmd::in_order()`), a plain
  thread for each other command. Results come as `Msg` through an unbounded channel.
- `src/runtime/perform.rs` and `perform_files.rs`: the IO of each command. `Context` holds the
  root, the opener and the map of new notes that got a different file name.
- `src/runtime/services.rs`: the find worker, the agent process, the terminals, telemetry, the
  music player.
- `src/runtime/sources.rs`: one thread for each subscription; a source tells only a change.
- `src/tui/mod.rs`: the loop. It draws only when something changed, sends `Msg::Resize` before
  a draw when the size differs, keeps the last frame and its hits (`Shown`), sends `Msg::Drawn`
  after a draw, and sleeps until `next_wake()`.
- `src/runtime/driver.rs`, `driver_steps.rs`, `driver_screen.rs`: `Driver`, the runtime of the
  tests. It does commands inline and has no source threads. Helpers that tests use: `send`,
  `send_at`, `tick()`, `look()`, `draw`, `settle_quit()`, `terminal_text(n)`, `clip()`,
  `take_clip()`, `screen()` (the places of the last frame by kind), `place_of(&Target)`.

## 6. Status of the stages

| Stage | Content | Status |
| ----- | ------- | ------ |
| 0 | The net: source checks, baselines | done |
| 1 | Messages and time | done; critic accepted |
| 2 | Commands, all IO out of the core, `init`, services | done; critic rejected it, the fixes passed three re-checks |
| 3 | Subscriptions, deadlines, no tick | done; critic rejected it, each fix passed the re-check; the poll of the services goes in stage 8 (task 8.5) |
| 4 | Layout, pure view, hit map | mostly done (see 7.2); critic rejected it, each fix passed the re-checks; S4-4 waits for stage 5 |
| 5 | Components, overlays, keymap, `src/core` | in progress: S1 to S9 and S14 done (S4b folded into S9, 7d moved to 6.1); S10 half done (board, terminals, chat input, chip window, waiting view); S11, S12, S13 left; `app_methods` 349, `key_literals` 0 |
| 6 | The document (DOC-1 to DOC-24) | not started |
| 7 | File writes in place with a backup (ADR 0029) | not started |
| 8 | Frame writer, budget, the end | not started |

## 7. What to do next, in this order

### 7.1 The critic review of stages 3 and 4 (done)

Both reviews are `completed`: `tea-architecture/review-2026-11-30-tea-stage3.md` and
`review-2026-11-30-tea-stage4.md`. What the critics asked for before the reviews:

Spawn a critic with a new context. Give it the commit range and the places to look at, not your
conclusions. Ask it to work in a copy outside the repository and to prove each defect with an
experiment.

- Stage 3: `38f9855..bc90ac6` and `2dfe622`.
- Stage 4: `07bdf0f..4c23e17`, without the fix commits of the stage 2 review.
- Also give it commit `cc38b27`. It holds two fixes that have no critic review: the editor and
  the visit follow a renamed document (R-15 and R-16 of the stage 2 report).

Things that I am least sure of, to name in the request:

- `fit` is skipped for agent events. A late agent event that changes what a pane needs, without
  a change of the layout, is corrected only at the next other message.
- `Frame::hits()` builds the order of the elements from fields, not from the draw order. The
  core finds an element anywhere in the stack, so the order matters little, but a stale or a
  hidden element could still be named.
- With a float open, the buttons of the screen behind it that lie under the float are still
  named. The old code had the same gap.
- A drag of a selection uses the anchor of the press plus the way from the press. A resize or a
  scroll during the drag is not tested.
- The cache of the view is thread-local and has no test under two widths in turn.
- The float still swaps state: `App::fit` and `App::draw` swap the state of the float with the
  state of the screen behind it. `float.rect` is still kept in the model.

### 7.2 Finish stage 4

- **The cache as the specification wants it (VIEW-4 to VIEW-7, ASYNC-4).** Today the heavy
  renders run in `update` and in the view, with the cache. The specification says that the view
  calculates nothing heavy: a command calculates the result, and the view shows the old result
  or a placeholder until it comes. Tests to write: `the_view_calls_no_renderer`,
  `a_heavy_calculation_is_a_command`. This meets LAYOUT-3: `update` needs the rows to place the
  cursor. Decide it together with stage 6, where the document gets its own model of rows.
- **Layers (LAYOUT-5, LAYOUT-6, MOUSE-5).** `ScreenLayout` has the float but no stack of
  overlays. The help, the find panel, the questions, the tips and the key float calculate their
  areas in the draw. Stage 5 makes the overlays one stack; give the layout its layers then.
- **Remark of the stage 2 critic that is left:** a late `Beat` can follow `Unbeat` at the exit of
  the board (R-14). R-13 is fixed (the first frame says "Reading the notes…"), and its fix
  waits for a critic.

### 7.3 Stages 5 to 8

The plan has the tasks. Notes from the work so far:

- **Stage 5, as it stands (2026-12-02, b8cb34e).** S10 and S11 are done. The agent group
  (`src/core/agent.rs`) and the docs group (`src/core/docs.rs`) hold their children and wrap
  their messages; `App::agent_msg`/`agent_step`/`agent_said` and `App::docs_msg` with the helpers
  of `src/core/app/docs_calls.rs` (`files`, `writes`) and `chat::input`/`input_of`, `tree::tree`
  do the outs that need the root. The children with messages: link, transcript (+cli, +ask),
  hold, board, terms (+terms_io), names, titles, view (chat pane), chat inputs (`ComposerMsg`),
  jobs (recaps, reviews, meta), library (`FilesMsg`, out `Effect`), tree (`TreeMsg`), find
  (`FindMsg`), editor (write mode, the float, the history), reader (read view), work (delta,
  visit), writes, logs. `fit` keeps the direct correction calls before the draw (LAYOUT-3).
  Reviews: parts 4–12 and the merge of main (2026-12-01) completed. S12 steps 1 to 3 are done:
  the root is free functions (`app_methods` 0); the commands of a step live in `Commands`
  (src/core/app/commands.rs), also the clipboard text (`Commands.clip`), not in the model
  (`the_model_holds_no_command`; `BoardLink.asks` stays by design: the journal takes one
  command at a time); the driver has no `DerefMut`: the tests send messages
  (`src/runtime/driver_msgs.rs`), take steps, or write the world of a test with
  `Driver::arrange` (`test_arrange` in tests/core-baseline.toml counts them and only goes
  down). Next: step 4, `App::default()` and `impl Default for At`; step 5,
  `component_neighbors` 0 and `only_update_changes_the_model`. Then S13 (the aliases, the
  critic review of the stage).
  The keymap lacks `options.*` (ASK-8), `chat.agent_mode`, `chat.take_suggestion`,
  `chat.steer_now`.
- **Disk.** The `target` folder of the main checkout grows to about 550 GB in a day of this work
  (many test binaries, incremental builds); `cargo clean` when `/data0` is near full. The user
  allowed it.
- **Stage 5** is the largest. S4-4 of the stage 4 review: the time is a parameter of the view
  since S2 (`ui::draw(f, &App, at)`, `Cache.now`); the swap of the float goes in S6. The float is the first component to make: an editor component that
  exists two times (the note pane and the float) removes the state swap and `float.rect`. The
  outbox (`App.out`) goes when each component returns its commands. The gates of `mouse_in` and
  the fixed order of `key_to_view` become the overlay stack. `key_literals` (52) and
  `app_methods` (510) go to 0. `impl Default for At` in `src/runtime/clock.rs` goes when
  `App::default()` is gone.
- **Stage 6**: the document model replaces `ReadRows` and `WriteRows` as the owner of the rows.
- **Stage 7**: copy `src/tea_demo/runtime/safe_file.rs` and `saver.rs`. Today a document is
  written by `Cmd::WriteNote { path, body, base, new }` with a base text, not a hash; a change
  from outside comes back as `Msg::NoteOutside` and is merged.
- **Stage 8**: the loop still asks its services for news each 250 ms (S3-2 of the stage 3
  review): the end of a program, the hook state and messages of Claude Code, the busy state of a
  shell, the music output, the telemetry flush and the sync label have to come as pushed events,
  and `POLL` goes. Copy `src/tea_demo/runtime/frames.rs`. The loop then builds the frame in memory,
  and the size check before each draw in `src/tui/mod.rs` can go. Set the specifications to
  `implemented` only when their acceptance tests exist; `docs/milestones/tea-architecture.md`
  has the status `draft` and needs the user.

### 7.4 Acceptance tests of the specifications

The specifications of `docs/zendo/internals` name 64 acceptance tests. 16 exist. The 48 that do
not exist, by specification:

- `active-panel-and-overlays.md`: `the_mode_belongs_to_its_panel`,
  `the_top_overlay_gets_the_keys_and_is_drawn_on_top`, `a_closed_overlay_gives_the_keys_back`
- `async-io.md`: `a_key_is_handled_while_a_command_runs`, `a_burst_of_messages_gives_one_frame`,
  `a_blocking_call_does_not_hold_the_executor`, `a_heavy_calculation_is_a_command`
- `commands.md`: `a_decision_is_a_command`, `the_result_of_a_command_comes_back_as_a_message`
- `components.md`: `a_component_runs_alone`, `the_parent_routes_an_out_message`
- `core-and-runtime.md`: `a_key_gives_a_new_model_and_an_order`,
  `the_runtime_does_only_what_the_core_asks`
- `document/annotations.md`: `an_annotation_has_rows_in_the_geometry`,
  `a_reserved_annotation_moves_nothing`, `an_annotation_above_the_screen_moves_nothing`
- `document/document-edits.md`: `a_document_of_each_size_opens_through_one_command`,
  `an_open_fence_parses_only_the_visible_part`, `an_old_answer_of_a_parse_is_discarded`
- `document/document.md`: `an_edit_changes_the_text_and_its_version`,
  `update_moves_the_cursor_by_screen_rows`, `the_highlight_moves_nothing`,
  `the_cursor_stays_on_its_symbol_after_a_resize`
- `file-writes/file-writes.md`: `writes_to_one_path_run_one_at_a_time`,
  `a_failed_write_keeps_the_text_as_not_saved`, `a_write_keeps_the_identity_of_the_file`,
  `a_failed_write_restores_the_file`
- `file-writes/other-writers.md`: `a_write_over_a_changed_file_does_not_happen`,
  `a_change_from_outside_reloads_a_saved_document`
- `file-writes/write-conflicts.md`: `a_change_from_outside_merges_with_no_question`,
  `a_conflict_keeps_both_versions`, `no_write_while_a_backup_waits`
- `frame-and-budget.md`: `a_blocked_terminal_does_not_stop_the_loop`,
  `the_writer_writes_only_the_newest_frame`, `keys_change_the_screen_while_services_are_slow`,
  `a_slow_terminal_is_not_in_the_budget`, `a_slow_cycle_gets_a_record`
- `keymap.md`: `a_changed_key_changes_no_component`,
  `a_key_goes_to_the_active_panel_or_to_the_global_keymap`, `a_global_action_works_everywhere`,
  `a_printable_global_key_needs_ctrl_or_alt_where_text_goes`
- `messages.md`: `each_event_becomes_one_message`, `the_time_comes_in_the_message`
- `model.md`: `a_copy_of_the_model_gives_the_same_screen`, `only_update_changes_the_model`
- `tickets-and-cancellations.md`: `a_field_takes_only_the_latest_answer`,
  `an_answer_after_a_cancellation_is_discarded`
- `view.md`: `the_view_calls_no_renderer`

Some have a test with a different name that covers them: `core_messages.rs` has
`the_time_of_the_core_is_the_time_of_its_messages`, `the_same_messages_give_the_same_screen`,
`nothing_runs_while_nothing_changes`. `tests/traceability.rs` checks the exact names for a
specification with the status `implemented`, so write the named test or rename before stage 8.

## 8. The reviews

- Stage 1 (`tea-architecture/review-2026-11-29-tea-stage1.md`): completed.
- Stage 2 (`tea-architecture/review-2026-11-29-tea-stage2.md`): completed. R-14 is `skipped` (a
  late `Beat` after `Unbeat` at the exit of the board).
- Stage 3 (`tea-architecture/review-2026-11-30-tea-stage3.md`): completed. S3-2 (the 250 ms poll
  of the services) is `skipped` to plan task 8.5.
- Stage 4 (`tea-architecture/review-2026-11-30-tea-stage4.md`): completed. S4-4 (the draw writes
  the time and swaps the float) is `skipped` to stage 5.
- Stage 5 part 1, S1 to S7 (`review-2026-11-30-tea-stage5-part1.md`): completed.
- Stage 5 part 2, S8 (`review-2026-12-01-tea-stage5-part2.md`): completed; S8-6 skipped.
- Stage 5 part 3, S9 (`review-2026-12-01-tea-stage5-part3.md`): completed.
- Stage 5 part 4, half of S10 (`.agents/code-reviews/2026-12-01-tea-stage5-part4.md`): the fixes
  of 214cad4 wait for the re-check of the critic.
- The critic agents of a session belong to it and are gone with it. Spawn a new one for each
  stage, with the commit range and the places to look at, not your conclusions; let it work in a
  clone outside the repository and prove each defect with an experiment. Expect each re-check to
  find a defect near the fix: three of the four reviews needed two or more re-checks.

## 9. Lessons from the work

- **A test that changes the model with no message.** Many tests change a field of the model
  directly and then draw. `Driver::draw_at` therefore sends `Msg::Resize` when the size differs,
  calls `fit()`, and settles the commands before the draw.
- **A returned command list must not be dropped.** `core().update(..)` returns the commands. A
  test that ignores them loses a scan or a write that the model then waits for.
- **The model knows no terminal size before the first `Msg::Resize`.** Correcting scroll or
  terminal sizes for the default 80 by 24 broke the place where the user left a document and the
  output capture of a shell. Keep new corrections behind `app.sized`.
- **Facts of the disk are up to one second old.** The model learns of files through looks
  (`Msg::DiskSeen`) and loads. A test calls `a.look()` after it changes a file. A new note whose
  name a file has gets a free name from the runtime (`Msg::NotePlaced`).
- **Looks have numbers.** `Look.number` and `Seen.number` let the model ignore an older answer
  and follow a session only at the answer of the look that asked about its paths.
- **Input waits for the clipboard.** After the paste key, keys, pastes and mouse events are kept
  (`src/app/held.rs`) and play after the answer, or after two seconds.
- **The reader thread of a terminal gives way to the loop** on the lock of its screen
  (`src/session/screen.rs`); without it a flooding program starved the loop.
- **A file of 300 lines is close.** `mouse.rs`, `driver.rs`, `tui/mod.rs`, `chat.rs`,
  `perform.rs` and `thread.rs` are near the limit. Split by topic when you add code.
- **Clippy is strict.** It fails on a large enum variant, a large `Err`, `Some(x).filter(..)`,
  `&*x`, `chunks_exact` with a constant, and `drop` of a reference.
- **The machine can be loaded.** Builds and tests ran five times slower when other programs used
  the CPU. A slow test is not a regression by itself; time one test alone before you conclude.

## 10. Files to read first

1. `AGENTS.md`
2. `docs/zendo/internals/internals.md` and the child for the stage that you work on
3. `docs/architecture/decisions/0028-a-core-that-decides-and-a-runtime-that-does.md`
4. `tea-architecture-plan.md` beside this file, then the tail of `tea-architecture/progress.md`
5. `src/app/step.rs`, `src/app/fit.rs`, `src/app/msg.rs`, `src/app/cmd.rs`, `src/app/target.rs`
6. `src/ui/screen.rs`, `src/ui/memo.rs`, `src/ui/mod.rs`
7. `src/tui/mod.rs`, `src/runtime/driver.rs`, `src/runtime/pointer.rs`
8. `tests/core_source.rs`, `tests/core_messages.rs`, `tests/layout.rs`, `tests/view.rs`
9. `src/tea_demo` for the pattern of the stage that you work on

## 11. Open bug: a message from the chat did not reach a Claude Code session in a terminal

Reported by the user on 2026-11-30. Not investigated and not fixed.

**What the user saw.** The user sent a message from the chat input of zendo to an agent session
whose Claude Code runs in a terminal of zendo ("pty mode", not the native agent session). The
Claude Code session did not see the message. The message was dropped with no sign of a failure.

**The message.** It was one chip of the kind "Text from this chat": a quote of three lines, each
with `> ` at its start, in the marks `⟦` and `⟧`:

```text
⟦Text from this chat:
> I need it to be part of the repo. maybe create handoffs in the
>    project structure. add a check that in main it is always empty.⟧
```

**The build.** The installed zendo of the user: `zendo 0.126.15 (0e516e2, local)`. It is older
than this branch, so the bug is not from the move. The code path is nearly the same on the
branch, so the bug is most likely on the branch too.

**The code path.**

- `App::send_to_cli` (`src/app/cli.rs`): takes the message of the chat input, puts each chip at
  its place (a text chip as `⟦` its text `⟧`; CLAUDE-57, CLAUDE-59, CLAUDE-60), and calls
  `self.cli.paste(n, &text, true, true)`.
- `Terminals::paste` (`src/app/terms.rs`) gives `Cmd::Term(TermCmd::Paste { n, text, soft,
  submit })`; `Services` (`src/runtime/services.rs`) calls `Sessions::paste`
  (`src/session/mod.rs`), which writes to the PTY of the session.
- The chat then shows the question and the line "sent to Claude Code; it queues the message
  while it works", and adds the text to `Thread.sent_to_cli`. Nothing checks that Claude Code
  got it.
- The hook of Claude Code reports each prompt (`Message::Prompt`, `src/app/cli.rs`), and the
  entry leaves `sent_to_cli` when the prompt comes back (CLIMSG-4).

**Not known.** Whether Claude Code worked or waited at that time; whether the session was on the
full screen or in the chat pane; whether a message of plain text is dropped too; whether the
text reached the input of Claude Code and only the submit was lost.

**Ideas to check, none verified.**

- A message that is only a chip with new lines: `soft` makes each new line an `alt-enter`, and
  the submit `enter` can come before Claude Code took the paste.
- The first character `⟦`, or a line that starts with `>`, in the input of Claude Code.
- Claude Code in a state that takes no prompt (a permission question, a menu).

**What a fix needs.**

1. A test that fails first: `tests/cli_messages.rs` and `tests/handoff.rs` run a mock of Claude
   Code in a PTY; send a message of one multi-line text chip from the chat, and check that the
   session gets the prompt.
2. A sign for the user when a message does not arrive. Today the model says "sent" at once. An
   entry that stays in `sent_to_cli` with no prompt from the hook after a time limit is a
   message that did not arrive: the chat can say so and keep the text. No requirement covers
   this, so the fix adds one to `docs/zendo/cli-messages.md` (AGENTS.md, "Failure
   requirements").
