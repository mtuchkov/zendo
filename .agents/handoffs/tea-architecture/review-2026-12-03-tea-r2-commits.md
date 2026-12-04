---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture at fc32bbb1: the 39 commits of .agents/handoffs/tea-architecture/commits-with-no-review.txt"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the 39 commits of the branch that no review covered

The review covers the 39 commits that the list `commits-with-no-review.txt` names: the 20
`refactor(runtime)` commits of stage 2, and the single `feat`, `fix`, `revert`, `refactor` and
`test` commits after them. Each commit was read, and its code was checked again at HEAD
(`fc32bbb1`), because much of it changed later: a defect counts only if HEAD still has it. The
result: nine findings, one high, four medium and four low; each one has a failing probe test or a
mutation that the suite does not notice. The review of the fix (`788a1f83`) accepted all nine and
added two low findings about tests, R2A-10 and R2A-11.

## Scope

Reviewed: the 39 commits (table "Commits" below), and at HEAD the runtime (`src/runtime/executor.rs`,
`perform.rs`, `perform_files.rs`, `services.rs`, `sources.rs`, `driver*.rs`, `src/tui/mod.rs`), the
side panels (`src/core/side.rs`, `src/core/ui/layout.rs`), and the code that the `feat`, `fix` and
`revert` commits touched.

Not reviewed in depth:

- `745268cd` (226 files): a rename of paths; checked by its statistics and by the suite only.
- `72c698a3`, `86cd235d`, `c1cba8bf`, `45c6b8d2`: read for removed assertions and changed behavior;
  no probe.
- The parts of the stage 2 commits that the stage 2 review (`review-2026-11-29-tea-stage2.md`)
  covered (`files*`, the quit path, `recap`, `title`) were read, and not probed again. The probes
  went to the parts that the stage 2 review names as not reviewed: the find service, the agent
  service, the terminals, the telemetry, the music, the fonts, the board, and the loop.
- The loop of `src/tui/mod.rs` has no unit test; its paths were judged by reading.
- macOS: the probes ran on Linux only.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| R2A-1 | high     | `src/core/ui/layout.rs:82` | On a narrow screen an open side panel does not show when the note at 50 columns and the panel at its least width do not fit: the chat under 90 columns (also in 80), the delta under 106, the file tree under 78. Nothing tells the user. | SIDE-2 | fixed (788a1f83) |
| R2A-2 | medium   | `src/runtime/perform.rs:131`, `src/text/clipboard.rs:25` | The copy to the clipboard writes its escape sequence to the terminal from the thread of the commands in order, while the loop draws the frame of the same step; the sequence lands inside sequences of the frame. The bell (`perform.rs:135`, `src/tui/sound.rs:33`) writes from a thread of its own in the same way. | - | fixed (788a1f83) |
| R2A-3 | medium   | `src/runtime/perform.rs:202` | A notes folder that cannot be read gives an empty list of documents, and nothing says why. Before the command, the list stayed. | FAIL-1 | fixed (788a1f83) |
| R2A-4 | medium   | `src/runtime/executor.rs:65`, `src/runtime/sources.rs:147`, `src/docs/tree/scan.rs:170` | A scan of the tree that the core asked for and the source of the tree are two sequences: the answer of an older scan comes after a newer fact of the source, the core takes it, and the source stays quiet. The tree shows the old files until the next change. | TICKET-1, SUB-3 | fixed (788a1f83) |
| R2A-5 | medium   | `src/runtime/executor.rs:113` | `Executor::finish` waits for the commands in order with no time limit. The lane also holds the read of the clipboard, the font recipe and the board; one command that hangs keeps zendo from its exit, with the terminal still in the modes of the TUI. | WRITE-7 | fixed (788a1f83) |
| R2A-6 | low      | `src/tui/mod.rs:96` | When the draw fails, `run` returns with `?` and never calls `executor.finish()`: the commands in order that wait (the state, a document) and the telemetry log are not written before the process ends. | WRITE-7, TELEM-9 | fixed (788a1f83) |
| R2A-7 | low      | `src/runtime/executor.rs:93` | No test notices that the loop stops the tick of the services: without `services.tick()` the telemetry log is written only at the exit, and the news of the music output never reach the core. The suite passes. | TELEM-8, LOFI-3 | fixed (788a1f83) |
| R2A-8 | low      | `src/runtime/services.rs:72`, `src/runtime/perform.rs:261`, `src/core/app/step.rs:186` | Three failure results have no test at all: `Msg::TermFailed` (a program that does not start), `Msg::StopRefused` (a group that zendo may not stop), and "a failed write of a file of zendo shows once". The suite passes with each of them removed or changed. | COMMAND-2, FAIL-1, BG-3 | fixed (788a1f83) |
| R2A-9 | low      | `src/runtime/perform.rs:185` | No test notices that the write of the state stops keeping `.zendo/.gitignore`: the suite passes without `state::ignore`. | - | fixed (788a1f83) |
| R2A-10 | low     | `src/runtime/services.rs:72` (at `788a1f83`) | Found in the fix review. The test of R2A-8 starts a shell that does not exist (`TermCmd::OpenShell`); the same failure of a Claude Code session (`TermCmd::Open`) still has no test: the suite passes with its send of `Msg::TermFailed` removed. | COMMAND-2 | fixed (8c582e07) |
| R2A-11 | low     | `src/core/ui/layout.rs:91` (at `788a1f83`) | Found in the fix review. No test holds the new condition "only with a width of the user" of the SIDE-10 loop: with `by_user(&shown)` removed, the eight tests of `tests/side_panels.rs` pass. The case that the fix names (the file tree and the delta at their default widths in 120 to 133 columns both show) is not tested. | SIDE-3, SIDE-10 | fixed (8c582e07) |

### R2A-1: a side panel that does not fit hides without a word

Brought by `d07c4836`. `shown_sides` removes the panel opened first while
`need + NOTE_MIN > width`, where `need` is the least width of a panel that has no width of the
user. SIDE-10 allows this loop only for "the widths that the user gave them"; with no width of the
user, SIDE-2 asks for the side panel that opened last. Before the commit, `hide_to_fit` kept the
pane in focus and hid the note. Now, in an 80-column terminal, `c` opens the chat, the layout gives
`[Note]`, the focus goes back to the note, and the next `c` closes a chat that never showed.

Probes (`tests/probe_r2a_side.rs`): `probe_the_chat_shows_in_80_columns`,
`probe_the_delta_shows_in_100_columns`, `probe_the_tree_shows_in_70_columns`; each fails with
"the open ... shows ...: [Note]".

Suggested fix: run the loop of SIDE-10 only over panels with a width of the user, and never below
one panel: the panel that opened last shows, and the note takes what is left, or gives its place
when nothing is left. The specification is silent about a window narrower than the note and one
panel; that rule needs a requirement, which the user approves. Add a test at 80 columns.

### R2A-2: the copy and the bell write to the terminal while the loop draws

Brought by `0f99a114`. Before it, the loop wrote the copy itself, after the draw. Now
`Cmd::Copy` is in the lane of the commands in order, and `text::clipboard::copy` writes
`ESC ] 52 ; c ; … BEL` to the standard output from that thread. The step that asks for the copy
also sets the flash "copied N characters", so the loop draws at the same moment. The backend
writes each sequence of a frame in several writes, and each write takes the lock alone. The loop
itself knows the rule: it writes `Cmd::Escape` "between two frames".

Probes: `probe_the_copy_is_done_on_the_thread_of_the_loop` (`src/runtime/executor_tests.rs`): the
copy and the bell run on two other threads. `probe_a_copy_from_another_thread_does_not_break_a_frame`
(`tests/probe_r2a_misc.rs`): a child process draws as the backend does while another thread writes
the copy sequence; 475 and 495 control sequences of the frame had the copy sequence inside them in
two runs.

Suggested fix: do `Cmd::Copy` and the terminal bell in `executor_run` of the loop, as `Cmd::Escape`
and `Cmd::ReadScreen` are done; only the system tool of the clipboard and the player of the sound
stay away from the loop.

### R2A-3: a notes folder that cannot be read empties the list

Brought by `8f3416f3`. `load_notes` uses `store.load_all().unwrap_or_default()`. The code before
it kept the list on an error (`if let Ok(n) = self.store.load_all()`). Now an error of `read_dir`
or of one entry gives `Msg::NotesLoaded` with no notes: the open document closes, the pane says
that there are no notes, and no message names the failure.

Probe: `probe_a_notes_folder_that_cannot_be_read_keeps_the_notes` (`tests/probe_r2a_misc.rs`):
"the notes are gone (0) and nothing says why".

Suggested fix: give the failure in the answer (`NotesLoaded` with a `Result`, or a message of its
own); the core keeps the list that it has and shows the failure once, until a load passes.

### R2A-4: an older scan of the tree overwrites a newer fact

`92dddbd0` brought `Cmd::ScanTree` on a thread of its own; the source of the tree came later
(`2dfe6229`) and compares only with what it told itself. `Tree::scanned` takes "a later result of
the same scan" in the order of arrival. The disk had the same defect, and `f5a143ca` closed it
with one sequence (`Told`, `look_now`); the tree was left.

Probe: `probe_a_scan_of_the_core_and_the_source_of_the_tree_tell_one_sequence`
(`src/runtime/executor_tests.rs`): a scan of the core reads the disk and takes two seconds, a file
comes, the source tells it; the facts in order are `[2, 1]` files, and the source is quiet after.

Suggested fix: as for the disk: `Executor::run` gives `Cmd::ScanTree` to the sources, which scan
and send under the lock of the last fact told, so that the source compares with the last fact that
the core got.

### R2A-5: the exit waits without a limit

Brought by `93b7032b`; `b21b143b`, `0f99a114`, `5057ecfb` and `9a7d7763` put the clipboard, the
copy, the font recipe and the board into the same lane. The loop gives the answers of the writes
`EXIT_LIMIT` (2 s), and then `finish` joins the thread with no limit. The comment of `EXIT_LIMIT`
and WRITE-7 name a time limit.

Probe: `probe_the_exit_has_a_time_limit`: with one command of 6 s in the lane, `finish` returned
after 6.0 s.

Suggested fix: let the worker tell that it is done through a channel, and wait for it with a
limit; after the limit, say which writes did not end, and leave. The reads that can block (the
clipboard, the font recipe) do not belong in the lane of the writes.

### R2A-6: an error of the draw skips the end of the executor

`93b7032b` brought `finish`, `a19050b6` moved the last write of the telemetry log into it
(before, `main` called `app.end_telemetry()` after each end of `run`). The `?` of the draw leaves
`run` before both.

Probe: `probe_an_executor_that_is_dropped_does_its_writes`: two writes wait, the executor is
dropped as on the error path, and neither answer is there; in the program the process ends next.

Suggested fix: call `executor.finish()` on each way out of `run` (a guard, or a `Drop` of
`Executor` that does what `finish` does, with the limit of R2A-5).

### R2A-7: the tick of the services has no test

`a19050b6` and `5057ecfb`. Mutation: `services.tick()` removed from `Executor::term_news`; the
suite passed (1872 of 1872). The driver of the tests calls `Services::term_news` directly and never
`tick`, so no test sends `Msg::MusicOutput` from the player or writes the log at its interval
through the runtime.

Suggested fix: a test of `Executor` that records an event and sees it in the log after the
interval, and one that sees `Msg::MusicOutput` after `Cmd::Music(Start(Test))`; let the driver
call the same tick as the loop.

### R2A-8: three failure results have no test

`4e8952b2` (`TermFailed`), `e0011f70` (`StopRefused`), `93b7032b` ("shows once"). Mutations: the
send of `TermFailed` removed; `stop_group` never answers `StopRefused`; `wrote` shows the failure
each time. The suite passed each time, and no test names these messages or the text "is not saved".

Suggested fix: one test for each: a terminal whose program does not exist (the model shows no
terminal, and the status bar says why); a group that `procs::may_stop` refuses; two failed writes
of the state in a row (one message), then a good one and a failed one (a message again).

### R2A-9: the ignore file of `.zendo` has no test on the write path

`93b7032b`. Mutation: `state::ignore(&dir)` removed from `write_own`; the suite passed.

Suggested fix: assert in a test of `perform` that a `Cmd::Write` leaves `.zendo/.gitignore` with
the names of the files of zendo, and keeps the other lines of the file.

### R2A-10: the failed start of a Claude Code session has no test

Suggested fix: in `a_program_that_does_not_start_says_so`, also send `TermCmd::Open` with a
program that does not exist, and expect `Msg::TermFailed` with its slot.

### R2A-11: the condition of the SIDE-10 loop has no test

Suggested fix: a test in `tests/side_panels.rs` at 125 columns: the file tree and the delta open
with no width of the user, both show and the note has what is left; then with a width of the
user that leaves the note under 50 columns, the one that opened first hides.

## Commits

| Commit | Subject | Result |
| ------ | ------- | ------ |
| `93b7032b` | refactor(runtime): add the executor and make the state save a command | reviewed; R2A-5, R2A-6, R2A-8, R2A-9 |
| `0c03228b` | refactor(runtime): make the config, keymap and undo log writes commands | reviewed; no finding |
| `57502e2a` | refactor(runtime): make document writes and file operations commands | reviewed; no finding |
| `8f3416f3` | refactor(runtime): load the documents from the disk as a command | reviewed; R2A-3 |
| `92dddbd0` | refactor(runtime): scan the file tree as a command | reviewed; R2A-4 |
| `c796cd19` | refactor(runtime): look at the disk as a command | reviewed; no finding |
| `54b470bc` | refactor(runtime): read other versions of a document as commands | reviewed; no finding |
| `e9d88b5a` | refactor(runtime): give the jobs of the agent their text as data | reviewed; no finding |
| `ec51a538` | refactor(runtime): tell from the disk look which files are gone | reviewed; no finding |
| `50f09876` | refactor(runtime): open the file of a chip as a command | reviewed; no finding |
| `b21b143b` | refactor(runtime): read the clipboard as a command | reviewed; no finding (its lane: R2A-5) |
| `171a52d5` | refactor(runtime): make the find worker a service of the runtime | reviewed; no finding |
| `86c113d6` | refactor(runtime): list the files and folders of the repo as commands | reviewed; no finding |
| `9f8c414b` | refactor(runtime): move the agent process into the runtime | reviewed; no finding |
| `4e8952b2` | refactor(runtime): move the terminal processes into the runtime | reviewed; R2A-8 |
| `e0011f70` | refactor(runtime): scan the process tree in the runtime | reviewed; R2A-8 |
| `0f99a114` | refactor(runtime): make the bell, the copy and the update check effects | reviewed; R2A-2 |
| `a19050b6` | refactor(runtime): write the telemetry log in the runtime | reviewed; R2A-6, R2A-7 |
| `5057ecfb` | refactor(runtime): move the music, the syncer and the fonts out | reviewed; R2A-7 |
| `9a7d7763` | refactor(runtime): put the journal of the board behind commands | reviewed; no finding |
| `dff3e5f8` | refactor(app)!: start from the config with no IO and no wait | reviewed; no finding |
| `ac5bf2b1` | test(app): make the checks of the core strict and replay a log | reviewed; no finding |
| `c30b565e` | fix(app): fit the code and the tests of main to the core and the runtime | reviewed; no finding |
| `1c444afc` | fix(runtime): tell a repository in the disk look as git does | reviewed; no finding |
| `68715a89` | test(ui): check an animation and a resize under an overlay | reviewed; no finding |
| `2cf8b232` | refactor(core): make the chip window a component | reviewed; no finding |
| `d07c4836` | feat(panes): show the side panels by the width of the window | reviewed; R2A-1 |
| `72c698a3` | refactor(app): build the rows of the find panel with free functions | reviewed (no probe); no finding |
| `34464622` | feat(keys): give the date selector, the chip window and the tips panes | reviewed; no finding |
| `d80be8a8` | refactor(core): make the reviews a component | reviewed; no finding |
| `86cd235d` | test(core): give the programs of the terminals with the config | reviewed (no probe); no finding |
| `c1cba8bf` | test(core): start the tests with their config and their messages | reviewed (no probe); no finding |
| `45c6b8d2` | test(core): leave the saved state of a test before its start | reviewed (no probe); no finding |
| `4310d0b2` | test(core): give the keymaps of the tests with their config | reviewed; no finding (the two removed assertions came back on `key_help.problems()`) |
| `745268cd` | refactor(core): name the core in each path | reviewed by statistics and suite; no finding |
| `481c00ba` | revert(core): give up the copy of the geometry in the model | reviewed; no finding (the geometry came back with a key check: `read_geometry`, `fit::shown`) |
| `b94e5633` | feat(text): keep the blocks of a document and render only the changed | reviewed; no finding |
| `b5669aad` | feat(core): say that the line of a step is no more, with a shrug | reviewed; no finding (two probes of INTER-15 in a file of 6,000 lines pass) |
| `09a0a52a` | test(core): pin the start of a selection at the text place | reviewed; no finding |

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| R2A-1 | `788a1f83` | a critic with a new context that did not write the fix | accepted | The three probes of the finding pass. A sweep of 83,720 layouts (each width from 40 to 200, each order of the four side panels, eight sets of widths of the user) found no layout against SIDE-1 to SIDE-11: the panel that opened last always shows, no more panels than the class, no panel hidden with no width of the user or while all fit, the note at 50 or more when several panels show with a width of the user, the areas fill the width with no gap. `main` has no side panels to compare with (`src/core/side.rs` is not there). Observed, within the text of SIDE-10: a width of the user equal to the least width (the tree at 28) hides a panel at 120 to 133 columns that shows with no width of the user. The test gap is R2A-11. |
| R2A-2 | `788a1f83` | a critic with a new context that did not write the fix | accepted | `run_to` writes the copy sequence, the escapes and the bell on the thread of the loop; the draw is done on the same thread and ends before the commands of its `Msg::Drawn` go out. No other file of `runtime`, `text`, `core`, `docs`, `session`, `music`, `agent`, `telemetry`, `procs` writes to the standard output or the standard error. `the_loop_writes_the_copy_and_the_bell_to_the_terminal_itself` and `only_the_loop_writes_to_the_terminal` pass. |
| R2A-3 | `788a1f83` | a critic with a new context that did not write the fix | accepted | The probe of the finding passes. A new probe passes: the list stays while the folder cannot be read, the folder that is readable again gives both notes, and a failure after a good load shows again. Mutations noticed: the failure shown each time; `load_failed` never cleared. |
| R2A-4 | `788a1f83` | a critic with a new context that did not write the fix | accepted | `Cmd::ScanTree` goes to `Sources::scan_now`; a new probe (20 rounds, 40 scans of the core each, the source at 3 ms, a file that comes and goes) always ends with the disk as it is. Mutations noticed: the scan not sent to the source; the fact of a scan of the core not stored. |
| R2A-5 | `788a1f83` | a critic with a new context that did not write the fix | accepted | New probes pass: a read that hangs 6 s does not hold the exit (under 3 s), the three writes behind it are done once, in their order, and the thread of the lane does none of them again; a write that runs past the limit is named, and `wait` does the rest once; a command that panics loses no write behind it. A write that hangs still holds the exit with no limit, now with a message on the screen: no write is given up. Mutations noticed: reads not skipped at the exit; the running write not named. |
| R2A-6 | `788a1f83` | a critic with a new context that did not write the fix | accepted | `impl Drop for Executor` does the writes that wait (probe passes); a drop after `finish`, after `wait` and after a taken lane ends at once, with no deadlock. Mutation noticed: the body of `drop` removed. On the error path the drop waits for a write that hangs with no message. |
| R2A-7 | `788a1f83` | a critic with a new context that did not write the fix | accepted | Mutation noticed: the tick removed from `Executor::term_news` fails `the_tick_of_the_loop_asks_the_services_for_their_news`. |
| R2A-8 | `788a1f83` | a critic with a new context that did not write the fix | accepted | Mutations noticed: `StopRefused` never sent; the failed write shown each time. `TermFailed` is tested for a shell only: R2A-10. |
| R2A-9 | `788a1f83` | a critic with a new context that did not write the fix | accepted | Mutation noticed: `state::ignore` removed fails `a_write_of_the_state_keeps_the_ignore_file_of_its_folder`. |
| R2A-10 | `8c582e07` | a critic with a new context that did not write the fix | accepted | `a_program_that_does_not_start_says_so` sends `TermCmd::Open` for slot 2 and expects `Msg::TermFailed`. Mutation M2 of the finding (the send for `TermCmd::Open` removed, `services.rs:72`): the test fails. |
| R2A-11 | `8c582e07` | a critic with a new context that did not write the fix | accepted | `side_panels_with_no_width_of_the_user_all_show` at 120, 125 and 133 columns. Mutation N1b (`by_user(&shown)` out of the loop, `layout.rs:91`): the test fails. In the same commit, `many_open_lists_with_quotes_read_and_write_fast` counts steps: at most 8,000,000; with the limit of the steps raised a hundred times the test takes 25,005,006 steps and fails, by reading, a limit twice as high gives up to 16,000,000 for the read and the write, also over the bound. The bound is tight enough for the defect that it names. |

## Checks run

All in a clone at `fc32bbb1`, `/data0/tmp/critic-s0-r2a/zendo`, with
`CARGO_TARGET_DIR=/data0/tmp/critic-s0-r2a/target`; nothing was built in the main checkout.

- `cargo nextest run --no-fail-fast` at `fc32bbb1`, with no change: 1872 passed, 6 skipped.
- Probes, `cargo nextest run -E 'test(/probe_/)'`: `tests/probe_r2a_side.rs` (3 fail, R2A-1);
  `tests/probe_r2a_misc.rs` (the notes folder fails, R2A-3; the copy fails, R2A-2; the two probes
  of INTER-15 pass: no defect); the probes at the end of `src/runtime/executor_tests.rs` (the
  thread of the copy, R2A-2; the time limit, R2A-5; the drop, R2A-6; the tree, R2A-4: all fail).
- Mutations, each with the whole suite (`/data0/tmp/critic-s0-r2a/mut/run.py`, results in
  `mut/out.txt`). The suite did not notice: `services.tick()` removed (R2A-7); the send of
  `TermFailed` removed, `StopRefused` never sent, the failed write shown each time (R2A-8);
  `state::ignore` removed (R2A-9). The suite noticed: `Cmd::Log` without its write
  (`the_found_trust_goes_to_the_log`), `BoardAsk::Unbeat` without its work
  (`a_post_survives_a_restart`), the font recipe not remembered
  (`the_font_list_sets_the_font_by_the_recipe`), `LoadTips` always true (7 tests).
- One test failed once under load with no relation to its mutation:
  `text::markdown::tests::a_quote_with_a_long_url_renders_its_starts_near_the_read_time` (a time
  limit); it passed in the other nine runs.
- `cargo clippy` and `cargo test --doc` were not run: the review changed no code.

Fix review, at `788a1f83` in the same clone (`06591813`, the merge of `main`, changes none of the files of the fix):

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1896 passed, 6 skipped. `cargo test --doc`: ok, 0 doc tests.
- Probes (`tests/probe_r2a_side.rs`, `tests/probe_r2a_misc.rs`, `tests/probe_r2b_sweep.rs`, and
  the `probe_b_` tests at the end of `src/runtime/executor_tests.rs` and `sources_tests.rs`): 12 of
  13 pass. The sweep fails on one kind only: the theme picker has half of the window under 80
  columns (`40.min(total / 2)`), which `d07c4836` made so and no requirement forbids.
- Mutations with the whole suite (`mut/run2.py`, results in `mut/out2.txt`): 12 of 14 noticed by
  the test of their fix. Not noticed: the send of `TermFailed` for `TermCmd::Open` (R2A-10), and
  the SIDE-10 loop without `by_user` (R2A-11; two runs of `tests/side_panels.rs` pass).
- Three tests failed once under load with no relation to the mutation of their run, and passed in
  the other runs: `a_quote_with_a_long_url_renders_its_starts_near_the_read_time`,
  `many_open_lists_with_quotes_read_and_write_fast` (time limits), and
  `worktree::a_session_opens_its_last_document_again`.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
