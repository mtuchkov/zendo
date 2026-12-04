---
status: "completed"
date: "2026-12-03"
scope: "the branch tea-architecture against main at fc32bbb1: the runtime, the text model and the tests, read as a whole"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: tea-architecture against main, the runtime, the text model and the tests

Each part of this work had a review of its own commits. This review reads the result as a whole:
`src/runtime`, `src/tui`, `src/session`, `src/text/markdown` (`kept*.rs`, `split.rs`, `code.rs`),
`src/text/editor` and the tests. The result: the paths of the model are fast and agree with a whole
render, but the UI loop can still stop for seconds in three places and for ever in one, a panic in
a command loses writes with no message, and the loop of the program has no test.

## Scope

Reviewed: `git diff main...fc32bbb1` for the paths above, with ADR 0028, ADR 0029, the internals
(COMMAND, ASYNC, SUB, TICKET, FRAME, BUDGET, DOC), `docs/zendo/failures.md` and sections 5 and 9
of the handoff. Each defect has a probe test in the clone `/data0/tmp/critic-s0-r2c/zendo`
(`git diff` there shows the probes), or the exact lines.

Not reviewed: `src/core` beyond the calls that reach the text model and the runtime; the book;
the tea demo beyond its overlap with the runtime; macOS.

Checked with no finding: the editor's `touched` log against `Kept::update_lines` (each change of
`Editor::lines` in `src/text/editor` records its lines; each replaced editor of a document uses
`Editor::after`); the baselines (each number is an exact count, so none is higher than the code
needs); the steady state of a note of 20,000 lines (a key 0.1 to 2 ms, a draw about 1 ms, the
`update` of the answer of an open 10 to 15 ms).

## Findings

| ID | Severity | Location | Finding | Requirement | Outcome |
| -- | -------- | -------- | ------- | ----------- | ------- |
| R2C-1 | high | `src/core/app/fit.rs:135`, `src/core/app/files_open.rs:88`, `src/core/ui/read_plan.rs:120` | A document that opens while the note pane does not show is rendered whole in `update`: 1.45 s on the UI loop for a code file of 5,000 lines. | ASYNC-4, BUDGET-1, DOC-9 | fixed (62053327) |
| R2C-2 | high | `src/core/ui/find.rs:149`, `src/core/ui/read_plan.rs:26` | The preview of the find panel renders the whole file in the draw; in code mode the draw took 2.1 s for 5,000 lines. | ASYNC-4, BUDGET-1 | fixed (62053327) |
| R2C-3 | high | `src/runtime/services.rs:80`, `src/session/pty.rs:163`, `src/session/mod.rs:173` | The UI loop writes to the PTY itself; a paste into a program that does not read its input stops zendo until the program reads. | ASYNC-1, ASYNC-3 | skipped to stage 7 by the plan (C18) |
| R2C-4 | high | `src/runtime/executor.rs:38`, `src/runtime/executor.rs:58`, `src/runtime/executor.rs:65` | A panic in a command sends no message; a panic in the ordered lane ends the lane, and each later write is dropped with no message. | COMMAND-2, FAIL-1, FAIL-2 | fixed (62053327) |
| R2C-5 | medium | `src/main.rs:178` | The TUI has no panic hook of its own: a panic of any thread leaves the alternate screen while the loop still draws, and no panic restores the mouse, paste and keyboard modes. | FAIL-8 | fixed (62053327) |
| R2C-6 | medium | `src/core/app/cmd.rs:242`, `src/runtime/executor.rs:113`, `src/text/clipboard.rs:55` | All ordered commands share one lane: a clipboard tool that gives no answer holds each later write, and the exit waits for the lane with no limit. | WRITE-7, FAIL-1 | skipped to stage 7 by the plan (C18) |
| R2C-7 | medium | `src/runtime/executor.rs:65`, `src/runtime/sources.rs:68` | Each other command gets a thread with no bound; 500 commands that wait for IO hold 500 threads. | ASYNC-3, FAIL-1 | skipped to stage 7 by the plan (C18) |
| R2C-8 | medium | `src/tui/mod.rs:65`, `src/runtime/driver.rs:93` | No test runs the loop of the program; the driver differs from it in nine behaviors that no test covers. | ASYNC-2, SUB-2 | fixed in part (62053327: the wakes of 11 of 15 timers); the test of `tui::run` skipped to 8.1 by the plan (C18) |
| R2C-9 | medium | `tests/common/mod.rs:25` | 54 test files name their folder by the process ID, so no run removes what an earlier run left: `/tmp` of this machine holds 126,366 `zendo-*` folders. | AGENTS.md, Tests | fixed (62053327) |
| R2C-10 | low | `src/core/ui/delta_pane.rs:39` | The diff of the delta pane runs in the view: 105 ms for a note of 20,000 lines that changed in most lines, again for each key in write mode. | ASYNC-4 | skipped to 6.4 by the plan (C18) |
| R2C-11 | low | `src/text/markdown/kept_skim.rs:113`, `src/runtime/perform_files.rs:70` | The open of a code file highlights each line: 1.45 s for 5,000 lines, 25 s for 100,000, and 47 MB for 1.3 MB of text. | DOC-9, DOC-26 | skipped to 6.4 by the plan (C18) |
| R2C-12 | low | `src/text/markdown/kept_window.rs:23` | After a resize, one `Kept::extend(rows)` leaves a block of `rows` not current; no property test starts from `open`. | DOC-25 | no change needed (old rows by design, D22-4; tests added in 62053327) |
| R2C-13 | low | `src/text/markdown/kept.rs:90` | A code file has no words in a whole render, but its blocks that are not current count the words of their source. | DOC-8, DOC-17 | fixed (62053327) |
| R2C-14 | low | `tests/background.rs:15`, `Cargo.toml:46` | The background tests share the processes of the machine and use `#[serial]`, which has no effect under nextest. | AGENTS.md, Tests | no change needed (the finding was wrong: `procs::list` reads only its own tree) |
| R2C-15 | low | `src/procs/procs_tests.rs:103`, `src/setup/sync/mod_tests.rs:129` | Two tests depend on how and when they run; both failed in one run of the whole suite. | AGENTS.md, Tests | fixed in part (62053327); the cause of `a_busy_lock_skips_the_interval_without_an_error` not found, skipped (plan C21) |
| R2C-16 | low | `src/tui/frame.rs:32`, `src/atomic.rs:26` | Approved requirements have code and tests only in the tea demo; some are in no stage of the plan. | FRAME-1, BUDGET-2, TICKET-6, WRITE-2 | skipped to stages 7 and 8 by the plan (C18) |
| R2C-17 | low | `src/runtime/perform.rs:117`, `src/core/app/wake.rs:9` | Dead arms, a second path for a look, and comments of code that is gone. | - | fixed (62053327) |
| R2C-18 | medium | `src/tui/panic.rs:35` (at `62053327`) | After a panic of the loop, `Restore::drop` gives the terminal back a second time, after the failure was printed: the cursor goes back above the failure, and the shell writes over it. | FAIL-8 | fixed (e131cf65) |
| R2C-19 | low | `src/tui/panic.rs:48`, `src/main.rs:182` (at `62053327`) | The product reads `ZENDO_TEST_PANIC` and panics: a seam of a test in the program of the user. | - | fixed (e131cf65) |
| R2C-20 | low | `src/runtime/sources.rs:77`, `src/runtime/sources.rs:85`, `src/runtime/guard.rs:55` (at `62053327`) | A look and a scan run on threads with no guard, and a command such as `LoadState` or `ListFiles` that panics gives only `CommandFailed`: the core still waits for its answer. | COMMAND-2 | fixed (e131cf65) |
| R2C-21 | low | `src/core/board_link.rs:105`, `src/runtime/guard.rs:89` (at `e131cf65`) | A command of the board that panics gives only `CommandFailed`: the link stays busy and sends no command for the rest of the run, and the asks of that command are lost. | COMMAND-2, FAIL-1 | fixed (c6ea727b) |
| R2C-22 | low | `src/core/board_link.rs:199`, `src/runtime/guard.rs` (`Asked::Board`, at `c6ea727b`) | When a command of the board panics, its requests are dropped: the choice of the user for a task (`Event::Choice`) is lost, and `asked` keeps the board from asking that task again in this run. | FAIL-1 | fixed (44ae58ee); the thread end stays dropped (plan C24) |

### R2C-1: an open under a hidden note pane renders the whole document

`document_opened` calls `fit::read_model`. With no note pane (a terminal on the full screen), it
takes `fit::shown`, and `read_geometry` finds no document of its key and calls `read_rows`: the
whole `markdown::render`, or `code::render` with the highlight of the whole file. The triggers
are a start of zendo, or a switch of the session, with a terminal on the full screen; each caller
of `fit::shown` has the same path. Probe:
`probe_an_open_under_a_full_screen_terminal_is_handled_within_the_budget` (`tests/find.rs`,
release): the command took 1.51 s away from the loop, and the `update` of its answer 1.45 s on it.

Suggested fix: `read_model` shall make the rows of the model for the size that the pane has when
it shows, and `read_geometry` shall never render a whole document in `update`: with no model of
the key it gives the rows that the open made.

### R2C-2: the preview of find renders the whole file in the view

`draw_preview` calls `read_lines`, which renders the whole previewed file under the memo of the
view. The markdown render costs 90 ms for 20,000 lines; in code mode and in all mode the file is
code, and `code::render` highlights each line. Probe:
`probe_the_preview_of_a_code_file_draws_within_the_budget` (release): the draw took 2.15 s.

Suggested fix: the command `FindPreview` shall give a `Kept` of the rows around the match, as
`OpenDocument` does, and the view shall style only that window.

### R2C-3: a write to a PTY stops the UI loop

`Executor::run` gives `Cmd::Term` to `Services::take` on the loop thread, and `Cli::write` calls
`write_all` on the master. Probe: `probe_a_paste_into_a_program_that_does_not_read_returns`
(`src/session/mod_tests.rs`): a paste of 480 KB into a shell that runs `sleep 15` did not return
in 3 s. The reader thread also takes the writer lock for its replies (`pty.rs:268`), so it stops
too. The behavior is older than the branch; ADR 0028 now says that the loop cannot wait for IO.

Suggested fix: each PTY gets a writer thread with a queue; the loop only sends to the queue.

### R2C-4: a panic in a command loses answers and writes

Probes (`src/runtime/executor_tests.rs`): `probe_a_panic_in_a_plain_command_gives_an_answer` (no
message comes, so the model waits for ever, for example for `DocumentOpened`) and
`probe_a_panic_in_an_ordered_command_keeps_the_lane` (the next write gets no answer:
`let _ = ordered.send(command)` hides that the lane is gone). Each later save of a note is lost
with no failure on the screen, and `writes_done` only costs the exit 2 s.

Suggested fix: run `perform` under `catch_unwind` in the lane and in the plain threads, and send a
failure message for the command; the lane goes on with the next command.

### R2C-5: the terminal after a panic

`ratatui::init` sets a hook that calls `restore()` for a panic of each thread
(`ratatui-0.30.2/src/init.rs:566`). A panic in a command, a source or a PTY reader thread
therefore leaves raw mode and the alternate screen while the loop keeps drawing. A panic of the
loop itself never reaches `terminal_off` (`src/tui/modes.rs:19`): mouse capture, bracketed paste,
focus events and the kitty flags stay on. Only the demo has the hook
(`src/tea_demo/runtime/mod.rs:86`), and only the demo has the test of FAIL-8
(`tests/tea_demo_terminal.rs`), so the traceability check counts FAIL-8 as tested.

Suggested fix: move the guard of the demo into `src/tui`, let the hook act only for the loop
thread, and run the test of FAIL-8 against `zendo` itself. Stage 8 of the plan names FAIL-8.

### R2C-6: one lane for the writes, the clipboard, the board and the fonts

`Cmd::in_order` puts `ReadClipboard`, `LoadNotes`, `Board`, `SetFont`, `LoadState` and `Copy` in
the lane of the writes. `clipboard::paste` and `paste_image` wait for `xclip` or `wl-paste` with
no limit. Probe: `probe_a_clipboard_read_that_hangs_does_not_hold_a_write_or_the_exit`: the write
got no answer in 2 s, and `Executor::finish` waited 4 s more. `leaves` (`src/tui/mod.rs:245`)
limits only the wait for the answers; then `finish` joins the lane with no limit, the screen does
not draw, and the answers of the last writes, also a failure, are not read.

Suggested fix: a lane for each path (WRITE-1), and the commands that only need their own order
(clipboard, board) on lanes of their own; a limit for the clipboard tools; `finish` with the limit
of WRITE-7.

### R2C-7: threads with no bound

Probe: `probe_the_threads_of_the_commands_have_a_bound`: 500 threads. `Sources::look_now` adds a
thread for each look, and each one waits for the lock `told` that an earlier look holds during its
IO (`sources.rs:130`). `std::thread::spawn` panics when the system refuses a thread, on the UI
loop.

Suggested fix: a pool with a fixed number of workers for the plain commands, and one look that
runs with the newest request kept.

### R2C-8: what the tests cannot see

`tui::run` takes `ratatui::DefaultTerminal`, so no test calls it; the demo loop has tests
(`src/tea_demo/runtime/run_loop_tests.rs`). The driver does each command inline and has no source
thread. Behaviors that only the program has, with no test:

1. `Msg::Tick` comes only at `next_wake`; `Driver::tick` sends it always. A test waits for the
   wake for 4 of the 15 timers of `wake.rs:71` (`tests/core_messages.rs:153`, `:306`, `:316`,
   `tests/tree_views.rs:154`). A timer that is not in the list passes each test and never fires.
2. The draw only after a change, the batches (`RESULTS_AT_ONCE`, 12 ms of input, `SCREEN_GAP`),
   and `TIMER_GAP` (ASYNC-2, ASYNC-8).
3. An answer that comes after later keys: the driver settles each command before the next key.
4. The order between the lane and the plain threads, such as `Read` or `OpenDocument` of a file
   whose `WriteNote` still waits.
5. The start and the stop of the source threads, and their intervals.
6. A look of the core: the program takes `Sources::look_now` with `told`; the driver takes
   `perform.rs:117`, which the program never reaches.
7. `Driver::draw_at` runs `fit` before the draw (`driver.rs:150`); the loop does not.
8. The exit: `leaves`, `EXIT_LIMIT`, `finish`.
9. R2C-3, R2C-4 and R2C-5.

Suggested fix: make `run` generic over the backend and the input, and write the scenario tests of
ASYNC-1, ASYNC-2 and SUB-2 against it with held answers; let `Driver::tick` send the tick only
when `next_wake` is due.

### R2C-9: the folders of the tests

`repo` joins `std::process::id()` to the name, so `remove_dir_all` at the start never finds the
folder of an earlier run, and a test that fails, or has no removal at its end
(`src/setup/config/keys_write_tests.rs:6`: 1,549 folders of one name), leaves it. Three helpers
exist: by process ID, and by the hash of the checkout (`src/runtime/perform_tests.rs:13`,
`src/tea_demo/runtime/test_folder.rs:12`).

Suggested fix: one helper for all tests, with the name from the checkout and the test, which a
later run can remove.

### R2C-10 to R2C-13: the text model

R2C-10: `delta_plan` builds both texts, hashes them and, on a miss, runs `delta::compute` in the
view (probe `probe_time_of_map_line_for_a_rewritten_text`). `map_line`
(`src/core/editor/reader_place.rs:78`) also diffs in `update`, in 4 ms for 20,000 lines.
Suggested fix: the diff becomes a command with a ticket.

R2C-11: `Kept::open` calls `skim_rest` for a code file. The plan records 1.3 s for 300 KB; probe
`probe_memory_of_a_code_file` adds the larger sizes and the memory. `Spare::trim` limits the rows
of the spare blocks only. Suggested fix: keep the state at each N-th line, and parse the lines
between when a window needs them.

R2C-12: the limit of `extend` is a row of the old width, and blocks that wrap to fewer rows move
other blocks into the window. Probe `probe_extend_after_a_resize_of_code` (both kinds of
document): a second call makes the rows current, and `FITS` hides it on the screen. The property
tests always start from a whole render and extend from row 0. Suggested fix: `extend` goes on
until `current_in(rows)` holds, and the property `probe_edits_after_an_open` joins the tests.

R2C-13: `Block::raw` counts words for a code file. The same property found it. The status bar
shows no words for a code file, so the user sees nothing. Suggested fix: no words in a block of a
code file.

### R2C-14 and R2C-15: tests that share state

R2C-14: `clean` stops each `sleep 6101` of the machine, so two runs in two worktrees stop the
processes of each other. `serial_test` has no `file_locks` feature. Suggested fix: `#[file_serial]`
and a mark in the command line that is of this checkout.

R2C-15: `the_kernel_knows_a_running_group` fails when the leader of the process group of the test
is gone, as in a run from a shell that ended. `a_busy_lock_skips_the_interval_without_an_error`
failed once under load and passes alone. Suggested fix: the first test starts a group of its own;
the second needs its cause found first.

### R2C-16 and R2C-17: requirements and leftovers

R2C-16: the plan has stage 7 (WRITE-5, WRITE-6, WRITE-8, FAIL-7; `src/atomic.rs` still writes a
temporary file) and stage 8 (FRAME, BUDGET-2, BUDGET-3, FAIL-8, the 250 ms poll). In no stage:
TICKET-6, TICKET-7, TICKET-8 and TICKET-10 (a command thread cannot be cancelled), SUB-6, WRITE-2,
and the limit and the draw of WRITE-7. The demo keeps second copies: `Latest`
(`src/tea_demo/core/latest.rs:15`), the executor, the loop, the frame writer. Suggested fix: add
the missing IDs to a stage, and share `Latest`.

R2C-17: `perform.rs:117` (`LookAtDisk`) and `perform.rs:162` are dead in the program;
`Driver::settle_tree` is `settle`; `Services::wait` is for tests only. Comments of code that is
gone: `wake.rs:9`, `src/core/app/files.rs:283`, the two lines at `perform.rs:160`. Suggested fix:
remove them.

### R2C-18 to R2C-20: found in the review of the fixes (`62053327`)

R2C-18: the hook calls `terminal_off` and the hook of ratatui; the panic then unwinds through
`main`, and `Restore::drop` sends the same sequences again. Probe:
`probe_the_cursor_stays_below_the_failure_of_a_panic` (`tests/program_terminal.rs`): the program
leaves the alternate screen 2 times, the second time after the failure; the failure is on row 3,
and the cursor ends on row 1. `the_terminal_goes_back_after_a_panic_of_the_loop` looks only at the
first leave. Suggested fix: the hook sets a flag, and `drop` then only prints the failures of the
other threads.

R2C-19: a user, or a parent program, that has the variable set gets a zendo that panics at each
start. Suggested fix: a test program in `src/bin` (where the mock programs are) that calls
`ratatui::init`, `Restore::arm` and `terminal_on` and then panics, on the loop thread or on another
thread; a source check that `main` arms `Restore` directly after `ratatui::init`. The product then
reads no variable.

R2C-20: `Executor::run` gives `LookAtDisk` and `ScanTree` to `Sources::look_now` and `scan_now`,
which spawn with no `guarded`; with the new hook, a panic there shows nothing until the exit. For
the kinds under `Asked::Nothing` whose answer the core waits for, the flash line is the only
effect. Suggested fix: guard the two threads with the answer of a failed look and scan, and give
each kind that has an answer its failed answer.

### R2C-21: found in the review of `e131cf65`

`BoardLink::take_command` sets `busy`, and only `fold`, at `Msg::Board`, clears it. The guard has
no answer for `Cmd::Board`, so after a panic of that command no poll, claim or append goes out
again. Probe: `probe_the_board_asks_again_after_a_command_with_no_answer`
(`src/core/board_link_tests.rs`). The other kinds with only `CommandFailed` wait for nothing: the
source of the disk answers a look within a second with the same number, `WorktreeDiff` is asked
again after 10 minutes, and `LoadTips` and `LookAtFonts` only leave a tip off; the flash line ends
by its timer. Suggested fix: for `Cmd::Board`, the guard answers with a `Msg::Board` of no lines at
the place `at` of the command, and the link asks again for what it sent.

### R2C-22: found in the review of `c6ea727b`

`Msg::Reply` takes the choice out of `choices` and appends `Event::Choice`; `choose` asks only for
a task that is not in `asked`. After a panic of the command with that append, the journal has no
choice, and the user gets no second question; the flash line says only that `Board` failed. A
`Land` and a `ThreadEnd` of the same command are lost too, with less effect: a claim is made again
at the next tick. Found by reading; it needs a defect in the command of the board first.
Suggested fix: the answer of the failed command names its choices, and the link takes their tasks
out of `asked`, so that the question comes again; no post is sent twice.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| R2C-1 | `62053327` | a critic with a new context that did not write the fix | accepted | Probe passes (1.45 s to under 100 ms). The mutation of `read_model` is killed by `an_open_under_a_full_screen_terminal_renders_a_window`. The new lines of `fit_screen` have no test: with them off, each test passes. |
| R2C-2 | `62053327` | a critic with a new context that did not write the fix | accepted | Probe passes. Probes of the preview pass: a match at the end and in the middle of 4,000 paragraphs, four resizes, a file that is no text. A file of one line of 2 MB shows its top, as before the fix. With the command changed to a whole render, each test passes: the test checks the view only. For a code file the command still highlights each line (R2C-11). |
| R2C-3 | - | a critic with a new context that did not write the fix | - | skipped to stage 7 by the plan (C18) |
| R2C-4 | `62053327` | a critic with a new context that did not write the fix | accepted | Both probes are tests now and pass. Mutations: the lane and the plain thread with no guard, and no message for a command with no answer, are each killed. `Context::placed` and `told` take a poisoned lock. Left open: R2C-20. |
| R2C-5 | `62053327` | a critic with a new context that did not write the fix | accepted | A panic of the loop turns the modes off and leaves the screen before the failure; a panic of another thread leaves the screen to the loop. Mutations: the hook for each thread, and the hook with no `terminal_off`, are each killed. New defects: R2C-18, R2C-19. |
| R2C-6 | - | a critic with a new context that did not write the fix | - | skipped to stage 7 by the plan (C18) |
| R2C-7 | - | a critic with a new context that did not write the fix | - | skipped to stage 7 by the plan (C18) |
| R2C-8 | `62053327` | a critic with a new context that did not write the fix | accepted | The part of the wakes only: `wake::timers` and `tests/wakes.rs`. Mutations: the timers `drafts` and `settle` taken out of the list are each killed. Four timers have no test (hold, worktree recap, recap, name). The rest: skipped to stage 8.1 by the plan (C18). |
| R2C-9 | `62053327` | a critic with a new context that did not write the fix | accepted | The names are stable, and a failed test removes its folder (the end of its thread). Two full nextest runs: the first left 16 folders of tests with threads or programs that still wrote, the second removed them and left none; the number cannot grow. Limits: two runs of one checkout at one time share the folders; a call from a thread with no name, or from a tokio worker, gives each test of the program the same folder; the helper is `pub` in the product crate. |
| R2C-10 | - | a critic with a new context that did not write the fix | - | skipped to stage 6.4 by the plan (C18) |
| R2C-11 | - | a critic with a new context that did not write the fix | - | skipped to stage 6.4 by the plan (C18) |
| R2C-12 | `62053327` | a critic with a new context that did not write the fix | accepted | No change of the code: `extend` now states that its rows are the rows before the call, and the callers ask again (`FITS`). `a_second_extend_after_a_resize_makes_its_rows_current` and `edits_after_an_open_keep_the_rest` are in the tests. |
| R2C-13 | `62053327` | a critic with a new context that did not write the fix | accepted | The mutation back to `count_words` is killed by two tests. |
| R2C-14 | `62053327` | a critic with a new context that did not write the fix | accepted | No change needed: `procs::list` reads only the tree under its own process, so `clean` stops no process of another test program or checkout. The finding was wrong. |
| R2C-15 | `62053327` | a critic with a new context that did not write the fix | accepted | `the_kernel_knows_a_running_group` starts a group of its own. `a_busy_lock_skips_the_interval_without_an_error` is not changed, and its cause is not known: it passed in two nextest runs; it stays open. |
| R2C-16 | - | a critic with a new context that did not write the fix | - | skipped to stages 7 and 8 by the plan (C18) |
| R2C-17 | `62053327` | a critic with a new context that did not write the fix | accepted | The dead arm, `settle_tree` and the three comments are gone; the arm of `LookAtDisk` stays for the driver, with a comment that says so. |
| R2C-18 | `e131cf65` | a critic with a new context that did not write the fix | accepted | The hook sets a flag, and `Restore::drop` then gives nothing back. The probe is in the test now: one leave, and the cursor below the failure. The mutation that lets `drop` give the terminal back again is killed. |
| R2C-19 | `e131cf65` | a critic with a new context that did not write the fix | accepted | The product reads no variable; the tests of FAIL-8 run `zendo-mock-panic`, which takes the terminal in the order of `main`. The source check is killed by a `main` that does not arm the guard. Limit: the check reads the three lines only, so a guard that `main` drops at once passes it. |
| R2C-20 | `e131cf65` | a critic with a new context that did not write the fix | accepted | The look and the scan run under `guard::caught`, and eleven kinds have an answer of their own; a failed scan with no answer is killed by `a_look_and_a_scan_that_panic_send_their_failure`. `look_now` with no guard passes each test: the test calls `caught` directly. A `LoadState` that panics starts zendo with the state of a first start, as a file that does not read does. Left open: R2C-21. |
| R2C-21 | `c6ea727b` | a critic with a new context that did not write the fix | accepted | A `Board` command that panics answers `Msg::Board` with no lines at the place of the command, and `CommandFailed`; `fold` clears `busy`, and the next command goes. `the_board_asks_again_after_a_command_that_panics` and `a_look_of_the_core_that_panics_tells_its_failure` pass; the source check now needs the named guard and one `drop(restore)` after `run`. The probe of the first review gives the link no answer at all, so it does not apply any more. Run: the three named tests only (77 GB free). Left open: R2C-22. |
| R2C-22 | `44ae58ee` | a critic with a new context that did not write the fix | accepted | The failed answer of a `Board` command gives back its choices and its landings in `BoardNews.again`, and `fold` queues them for the next command, one time. Both are safe twice: `State::apply` keeps the first choice of a task (`entry().or_insert`) and inserts a landing into a set; the journal only gets a second line. Nothing goes a third time: the test fails the retried command too, and the link then sends only its poll. With the queueing line of `fold` off the test fails. A `ThreadEnd` that is lost is accepted as skipped: written twice it could close the posts of a new thread, and it is lost only after a defect, with the flash line. Limit: a new choice that joins the retried command is dropped with it when that command fails too. Clippy has no warning, nextest 1962 passed, no doc test. |

## Checks run

In the clone, with `CARGO_TARGET_DIR=/data0/tmp/critic-s0-r2c/target`:

- `cargo test --test traceability -- --nocapture`: 5 passed; no gap; the internals are `approved`,
  so the check does not ask for their tests.
- `cargo test --no-fail-fast` (debug): all integration tests passed, apart from the probes and two
  source checks that the instrumentation of the clone breaks; of the library tests, the two of
  R2C-15 failed.
- The probes, each failing as described: `cargo test --lib probe_` (R2C-3, R2C-4, R2C-6, R2C-7)
  and `cargo test --release --test find probe_` (R2C-1, R2C-2). `probe_edits_after_an_open` fails
  on R2C-12 after the word check of R2C-13 is off for code. The times are of a release build on a
  loaded machine (load 24).
- A log of each whole render during the suite: 103 tests reach `read_rows_of`, most of them
  through the preview of find and through a model with no size.

Review of the fixes, in the clone at `62053327`:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`, two times: 1952 passed, 6 skipped, 63 s and 65 s.
- `cargo test --doc`: no doc test.
- The probes of the first review in a release build: R2C-1 and R2C-2 pass.
- 12 mutations of the fixes: 10 killed; alive are the lines of `fit_screen` (R2C-1) and a whole
  render in the command of the preview (R2C-2).
- The two new tests of `tests/find.rs` take 41 s and 45 s under nextest. Each types its query one
  letter at a time, and the driver does the command of the preview for each letter; each such
  command highlights 5,000 lines in a debug build. They can be cheap: give the query as one paste,
  and use a file of some hundred lines, which still tells a window from a whole render.

Review of `e131cf65`, in the clone:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo test --doc`: no doc test.
- `cargo nextest run --no-fail-fast`: 1959 of 1960 passed; the one failure is the probe of R2C-21.
- 7 mutations: 6 killed (the second leave, `fit_hidden`, a whole render in the command of the
  preview, `keep_places` off in `ChatView::view_rows`, `main` with no guard, a scan with no
  answer); alive: `look_now` with no guard.
- The tests of `tests/find.rs` that took 41 s and 45 s take 4 s and 5 s.

In the first review, not run: `cargo clippy`, `cargo nextest run` and `cargo test --doc` on the branch itself; the
review changed no file of the branch.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
