---
status: "completed"
date: "2026-12-07"
scope: "branch tea-architecture, plan items 8.1a and 8.1b (the terminal loop in the runtime, the frame writer): f948436c, 6d242c37 (parent of f948436c: 4e5b2014)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 8.1a and 8.1b, the terminal loop in the runtime and the frame writer

The review covers f948436c, which moves `src/tui` to `runtime::terminal` and its `terminal_*`
files and the look of the cursor to `core::ui::caret`, and 6d242c37, which gives the terminal to
the thread `zendo-frames` (`src/runtime/frames.rs`). 8.1a is a move with no change of behavior.
8.1b works in the normal case. With a terminal that blocks (a relay pty in tmux that stops
reading), the loop keeps going: keys are handled, the note is saved, a quit saves and ends when
the terminal takes the bytes again, a resize during the block gives a correct screen, and a write
of 18 s gave one `slow_frame_write` record. An OSC 52 copy, the cursor shape and the restore
sequences arrived in order. The checks pass. The review found one high problem: after a panic of
the loop with a slow terminal, the writer paints the frame over the shell and over the text of the
panic. It also found a wrong end of the RESP-1 time, and tests that do not run what they name.

## Scope

Reviewed: the two commits; `src/runtime/frames.rs`, `terminal.rs`, `terminal_frame.rs`,
`terminal_effects.rs`, `terminal_modes.rs`, `terminal_panic.rs`, `src/telemetry/mod.rs`,
`src/main.rs`, the tests of the two commits, and `Responsiveness::drawn` against FRAME-1 to FRAME-8,
BUDGET-4, BUDGET-7, FAIL-8, RESP-1 and ATTN-12.

The review of e7b34751 (part 8.1d) covers `src/runtime/budget.rs`, `digest.rs`, the changes of
`executor.rs`, `terminal.rs` and `terminal_frame.rs`, and their tests, against BUDGET-1 to BUDGET-7,
FRAME-5 and FRAME-8 to FRAME-10, TELEM-6 and TELEM-7 (findings S81-16 to S81-20).

The review of c61aec62 (part 8.2a) covers the test `keys_change_the_screen_while_services_are_slow`
in `src/runtime/terminal_tests.rs` against BUDGET-1 and its acceptance test. It also checks which
services that the test does not slow run on the loop (findings S81-30 to S81-34).

The review of 93ce7e79 and 42c70ea7 (part 8.2b, plan concerns C31 and C31b) covers `Op::diff` with
`src/text/ot_scan.rs`, the cut of a long paragraph in `src/text/markdown/split.rs` and
`blocks::join`, and their tests, against BUDGET-1, UNDO-2, DOC-7, DOC-15 to DOC-18 and NOTE-1
(findings S81-40 to S81-43).

Not reviewed in the first review: BUDGET-2, BUDGET-3, BUDGET-5, BUDGET-6, FRAME-9 and FRAME-10 (part 8.1d), and the loop
tests of part 8.1c. S81-1 and S81-3 touch 8.1c; they are listed because 6d242c37 causes the defect.

## Findings

| ID    | Severity | Location                                                       | Finding                                                                                                                                                  | Requirement      | Outcome |
| ----- | -------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------- |
| S81-1 | high     | `src/runtime/frames.rs:140`, `src/runtime/terminal_panic.rs:26` | After a panic of the loop, the writer writes the frame after the panic hook gave the terminal back: over the shell screen and over the panic text.          | FAIL-8           | fixed (c6ad4070; fix review accepted) |
| S81-2 | medium   | `src/runtime/terminal_frame.rs:103`, `src/runtime/terminal.rs:121` | `Msg::Drawn` of frame N also ends the actions of inputs that came after N went to the terminal; their result is in a later frame.                         | RESP-1, FRAME-7  | fixed (be76a21c; fix review accepted) |
| S81-3 | medium   | `src/runtime/frames_tests.rs:108`, `tests/responsiveness.rs:138` | The tests name FRAME-4, the cursor and the skip of an old size, and the loop sends `Msg::Drawn`, but hand mutants of these survive all related tests.      | FRAME-4, FRAME-7 | fixed (9710ffce; fix review accepted) |
| S81-4 | low      | `src/runtime/frames.rs:105`, `src/runtime/frames.rs:173`        | A frame that is skipped for its old size is reported as written with its `tell` mark: RESP-1 ends at a frame that the terminal does not show.             | FRAME-7          | fixed (be76a21c; fix review accepted) |
| S81-5 | low      | `src/runtime/frames.rs:175`, `src/runtime/frames.rs:110`        | An error of the terminal no longer ends the loop: the writer drops each error, and `gone()` is true only after a panic.                                   | -                | fixed (be76a21c; fix review accepted) |
| S81-6 | low      | `src/runtime/terminal.rs:107`, `src/runtime/frames.rs:106`      | A slow write that ends after the loop left (the last frame, or a write blocked at the quit) gets no record.                                                | FRAME-8          | fixed (be76a21c; fix review accepted) |
| S81-7 | low      | `src/runtime/terminal_frame.rs:59`                             | The mouse map and the text of a selection come from the newest built frame, not from the frame on the terminal.                                           | MOUSE-1, MOUSE-2 | fixed (be76a21c; fix review accepted) |
| S81-8 | low      | `src/runtime/executor.rs:171`                                  | The doc comment of `set_telemetry` now sits on `measure`; `set_telemetry` has none.                                                                        | -                | fixed (be76a21c; fix review accepted) |
| S81-9 | low      | `src/runtime/frames.rs:144-146`, `src/runtime/terminal_modes.rs:19` | After a panic with a frame that waits, the writer forgets its terminal, and no part of the restore shows the cursor: the shell keeps a hidden cursor. With nothing waiting, the drop of the terminal writes `ESC[?25h` after `ESC[?1049l`. New in the fix review of 9710ffce. | FAIL-8 | fixed (c6ad4070; fix review accepted) |
| S81-10 | low     | `tests/program_terminal.rs:309-320`, `src/bin/zendo-mock-panic/main.rs:12` | `no_frame_comes_after_the_terminal_went_back` does not model a blocked terminal and lets bytes through after `ESC[?1049l`: the bell in flight comes after the panic text, and the test passes. New in the fix review of 9710ffce. | FAIL-8 | fixed (c6ad4070; fix review accepted) |
| S81-11 | low     | `src/runtime/terminal_panic.rs:28-36`                          | The doc comment of `Restore::arm` now sits on `given`, joined with the comment of `given`; `arm` has none (as S81-8). New in the fix review of 9710ffce.          | -                | fixed (c6ad4070; fix review accepted) |
| S81-12 | low     | `src/runtime/terminal_frame.rs:55`                             | A writer that stops ends the loop only at the next draw: with no input, zendo keeps a frozen screen and no message until the user presses a key. New in the fix review of 9710ffce. | FRAME-1, FAIL-8  | fixed (c6ad4070; fix review accepted) |
| S81-13 | low     | `src/runtime/terminal_frame.rs:77`, `src/runtime/terminal_frame_tests.rs` | No test ties the `shows` of a built frame to the count of `Msg::Frame`: a frame that names the count before it (`frames(app) - 1`) passes all tests, and each time of RESP-1 then waits for one more frame after messages. New in the fix review of be76a21c. | RESP-1, FRAME-7 | fixed (f680cf15; fix review accepted) |
| S81-14 | low     | `src/runtime/tty.rs:135-139`, `tests/program_terminal.rs:328` | No test checks that the writer writes through the terminal opened again: `writer_terminal` that always falls back to stdout passes all tests, also the panic test with a blocked terminal. New in the fix review of c6ad4070. | FAIL-8 | fixed (f680cf15; fix review accepted) |
| S81-15 | low     | `src/runtime/tty.rs:1-6`, `docs/architecture/decisions/` | The second open file of the terminal, its fallback to stdout, and a way back that waits for a terminal that does not read are an architecture decision with no decision record. New in the fix review of c6ad4070. | - | fixed (f680cf15; fix review accepted) |
| S81-16 | medium  | `src/runtime/terminal_frame.rs:104-106,171`, `src/runtime/executor.rs:179-181`, `src/runtime/terminal_tests.rs:193-220` | Hand mutants of the loop wiring survive all related tests: a `view` that is not timed, a "minute" of one second, a `slow_update` that never reaches the log, and a digest of wrong write times. New in the review of e7b34751. | BUDGET-2, BUDGET-6, FRAME-9 | fixed (fd6885d9; fix review accepted) |
| S81-17 | low     | `src/runtime/budget.rs:51-55`, `src/runtime/terminal.rs:189-194,205` | The time of a cycle is the sum of its `update` calls and its `view`, not the time from the first message to the filled buffer: the work of the loop thread between them is not in it, and a `Drawn` of the write before goes into the next cycle. New in the review of e7b34751. | BUDGET-2, BUDGET-3 | fixed (d5e5bdee; fix review accepted) |
| S81-18 | low     | `src/runtime/budget.rs:46-56`, `src/runtime/executor.rs:179-187` | No limit on the records of slow cycles and slow updates: a slow machine writes one for each frame and one for each slow message, and the rolling log of 50 MB then pushes out the events of use. The spec limits only the slow writes (FRAME-8). New in the review of e7b34751. | FRAME-8, TELEM-3 | fixed (d5e5bdee; fix review accepted) |
| S81-19 | low     | `src/runtime/terminal.rs:74`, `src/runtime/terminal_frame.rs:60-69`, `src/runtime/digest.rs:72-77` | The digest of the minute that runs is lost when the loop ends by an error of the draw (a writer that stopped) or by a panic, and an idle minute waits for the next write: up to the whole session. New in the review of e7b34751. | FRAME-9, TELEM-9 | fixed (d5e5bdee, bc29fa36; fix review accepted) |
| S81-20 | low     | `docs/zendo/internals/frame-and-budget.md:57-79`, `src/runtime/budget_tests.rs:12` | The approved spec still says "not written yet" for four acceptance tests that exist, and `a_slow_cycle_gets_a_record` checks `Budget` alone, not "the telemetry log holds one record" as the spec says. New in the review of e7b34751. | BUDGET-3 | fixed (d5e5bdee; fix review accepted) |
| S81-30 | medium  | `src/runtime/terminal_tests.rs:301`, `src/runtime/budget.rs:51-55` | `keys_change_the_screen_while_services_are_slow` lets the frame of a key come up to 1 s after the key. The cycle check does not see work on the loop outside `update` and `view` (S81-17), so a key that waits 300 ms or 900 ms on the loop passes. New in the review of c61aec62. | BUDGET-1, ASYNC-1 | fixed (b9199584; fix review accepted) |
| S81-31 | low     | `src/runtime/terminal_tests.rs:228-243`, `src/runtime/sources.rs:79-91`, `src/runtime/services.rs:155-163` | The fake slows only `perform`. The disk looks, the find worker, the music and the telemetry writer that the keys of the test reach stay real and fast, so a look or a walk of the find panel moved onto the loop passes the test. New in the review of c61aec62. | BUDGET-1, ASYNC-1 | fixed (b9199584; fix review accepted) |
| S81-32 | low     | `src/runtime/terminal_tests.rs:277`, `src/runtime/terminal_tests.rs:98-102` | The test does not check that `j` moves the cursor: its frame changes no cell, the test takes any frame after it, and a `j` that does nothing passes. New in the review of c61aec62. | BUDGET-1 | fixed (b9199584; fix review accepted) |
| S81-33 | medium  | `src/session/pty.rs:163-167`, `src/session/mod.rs:127-135,173-182`, `src/runtime/services.rs:80-81` | The input of a terminal (keys, paste) is written to its pty on the thread of the loop with a blocking write. When the program of the terminal does not read, a paste of a few tens of kB in lines stops the whole UI until the program reads. New in the review of c61aec62. | ASYNC-1, BUDGET-1 | fixed (077ad2fa; fix review accepted) |
| S81-34 | low     | `src/runtime/terminal_tests.rs:306` | In a debug build, the build of `cargo nextest` and of CI, the cycle check allows 5 times the budget (40 ms): an `update` of 30 ms on a key passes. The cycles of the keys measured at most 12.6 ms under load. New in the review of c61aec62. | BUDGET-1 | fixed (b9199584; fix review accepted) |
| S81-35 | low     | `src/runtime/tty.rs:146-153`, `src/bin/zendo-mock-panic/main.rs:43-48` | The test of S81-14 checks the output and the hold that `writer_terminal` returns, not the output of the terminal of the frames: a `writer_terminal` that builds the terminal of the frames on `Out::Stdout` and returns the `Tty` with `Hold::EachWrite` passes all related tests, so the frames go through stdout with no lock. New in the fix review of f680cf15. | FAIL-8 | fixed (3843055c; fix review accepted) |
| S81-36 | low     | `docs/architecture/decisions/0033-the-writer-of-the-frames-has-a-terminal-of-its-own.md` (Decision), `src/runtime/terminal_panic.rs:23` | ADR 0033 says that the way back takes the lock of the writer, and does not name the limit of that wait: `give_back(WRITE_IN_FLIGHT)` waits 500 ms at most and then writes without the lock, which is the case of its open question 1. New in the fix review of f680cf15. | FAIL-8 | fixed (3843055c; fix review accepted) |
| S81-37 | low     | `src/session/pty.rs:253-266` (`write_loop`), `:225-231` (`stop`) | A terminal that is closed, or whose program ends, while its input waits keeps its writer thread until zendo ends: the thread stays in the write to the pty master (`wait_woken`) after the program is gone, with the open `/dev/ptmx`, the master writer and every queued byte. The comment says that a failed write ends the thread, but the write never fails. New in the fix review of 077ad2fa. | FAIL-8, ASYNC-1 | fixed (b913c022; fix review accepted) |
| S81-38 | low     | `src/session/pty.rs:284-286` (`read_loop`), `src/session/pty_tests.rs` | No test checks the answers to the queries of a program (cursor position, device attributes), nor their order with the input: a `read_loop` that drops every answer passes all related tests. 077ad2fa moved the answers into the queue of the input. New in the fix review of 077ad2fa. | - | fixed (b913c022; fix review accepted) |
| S81-39 | low     | `src/runtime/sources.rs:77-84` | The doc comment of `look_now` now sits on `set_look`, joined with the comment of `set_look`; `look_now` has none (as S81-8 and S81-11). New in the fix review of b9199584. | - | fixed (b913c022; fix review accepted) |
| S81-40 | medium  | `src/text/markdown/blocks.rs:41,62`, `src/text/markdown/split.rs:64-67` | Markup that spans a cut of a long paragraph shows as source, in read mode and in write mode: `*emph`, `**bold`, a backtick and `[a link` / `text](http://x.y)` instead of the styled text. More than the line break of C40. New in the review of 42c70ea7. | NOTE-1 | fixed (901af552; fix review accepted) |
| S81-41 | low     | `src/text/markdown/blocks.rs:41`, `src/core/transcript/lay.rs:103,122`, `src/core/ui/read.rs:86` | C40 names a break in read mode only. The cut also shows in write mode, in the chat transcript and in the recaps, and it moves while the user types, when a key changes the hash of a line. The default of C40 ("the read view joins") does not cover these. New in the review of 42c70ea7. | NOTE-1, NOTE-32 | fixed (901af552; fix review accepted) |
| S81-42 | medium  | `src/text/markdown/split.rs:67` | A paragraph whose block starts at a heading, an item, a quote, a table row or an HTML line, with no blank line between them, is never cut. `## B` and 100,000 lines below it give `i` about 2 s and a typed key about 3.7 s (release), as before C31b. At 10,000 lines a typed key takes about 100 ms. New in the review of 42c70ea7. | BUDGET-1 | fixed (901af552; fix review accepted) |
| S81-43 | low     | `src/text/ot_tests.rs:118`, `src/text/ot_scan.rs:11,22` | No test has a difference only in the last byte of a 4 KB block, or only in the first byte of a block counted from the end. A block compare that skips that byte passes all the tests of the diff, and it gives an operation that does not make the new text. New in the review of 93ce7e79. | UNDO-2 | fixed (901af552; fix review accepted) |
| S81-44 | low     | `src/session/pty_tests.rs` (`the_input_of_a_closed_terminal_goes_with_it`), `src/session/pty.rs` (`Drop for Cli`) | The test of S81-37 does not hold the drop of a terminal whose program runs on: the dropped terminal runs `sleep 3`, which ends within the 10 s wait, so its threads end at the end of the output anyway. With no `alive.store(false)` in `Drop for Cli` the test passes; a critic probe with `sleep 30` keeps both threads. New in the fix review of b913c022. | FAIL-8 | fixed (2d2b34d7; fix review accepted) |
| S81-45 | low     | `src/session/pty_io.rs:1-4,26-29` | The comments say that the threads work on copies of the master that do not block. `F_SETFL` on a copy sets `O_NONBLOCK` on the open file that the copies share with the master of `portable_pty`: the master does not block either (probe). No code reads or writes the master now (`resize` and `process_group_leader` are ioctls), but a later reader or writer of the master gets `EAGAIN`. New in the fix review of b913c022. | - | fixed (2d2b34d7; fix review accepted) |
| S81-46 | low     | `src/session/pty_tests.rs` (`the_answer_to_a_question_of_the_program_comes_after_the_input_before_it`) | The test of S81-38 does not hold the order that it names: its input (4 bytes) is in the terminal before the question, so an answer that skips the queue comes after it too. A mutant in which the output thread writes the answer to the terminal at once, ahead of the queued input, passes the test. New in the fix review of b913c022. | - | fixed (2d2b34d7; fix review accepted) |
| S81-47 | low     | `src/text/markdown/change.rs:164-167` (`increasing`), `src/text/markdown/change_tests.rs` | A fast path that tests the order of the old lines (`w[0].0 < w[1].0`, always true, as `pairs` sorts by the old line) returns every pair as the run. Only the time test `the_run_of_pairs_in_order_is_one_pass` fails, by its time; the DOC-19 tests of `follow_all` and the rest of the suite pass. Under it an edited line after a moved line loses its annotation. New in the review of acec49c1. | DOC-19, DOC-24 | fixed (ffc703b7; fix review accepted) |
| S81-48 | low     | `src/session/pty_tests.rs` (`input_threads`, `the_input_of_a_closed_terminal_goes_with_it`) | The test counts the `zendo-pty-input` threads of the whole process. `cargo test` runs the tests of `session::pty` in one process, where the terminals of two other tests have input threads at the same time: `cargo test -q --lib session::pty::tests` fails 5 of 5 at "the pastes wait". Not brought by 2d2b34d7 (the parent fails 3 of 3); `cargo nextest` runs each test in a process of its own and passes. New in the fix review of 2d2b34d7. | - | fixed (ffc703b7; fix review accepted) |
| S81-49 | low     | `src/music/mod.rs` (`Control::report`, `Player::ask` with `Ask::Start`) | The tell of the music output can say the opposite of the state. `report` reads the status again for its tell, so two reports at once (on macOS the error callback of CoreAudio and the thread that opens the stream) can tell `true` after `false`: in a probe with two threads, 1 of 20,000 rounds ended with a last tell unlike the state. And a restart gives the callback to the new control and leaves it in the old one: an old output thread that dies after the restart tells `false` while the new output plays (probe: `[true, true, false]`, the output open). Before 8.5a the poll read the state of the current control every 250 ms. New in the review of edd9f666. | LOFI-3, ASYNC-1 | fixed (90cdaa97; fix review accepted) |
| S81-50 | low     | `src/telemetry/mod.rs` (`Telemetry::due`) | `due` reads `Writer::lost` without `settle`, so a write that failed while nothing new waits gives `None`: probe, a write into a file where the folder goes, 500 ms later `due()` is `None`; after one `tick` it is due. `due` is not used yet; a loop that wakes for the log only at `due` would keep the kept events until the next event or the exit (TELEM-11). New in the review of edd9f666. | TELEM-8, TELEM-11 | fixed (90cdaa97; fix review accepted) |
| S81-51 | medium  | `src/text/editor/edit.rs:29-33` (`insert_str` writes a tab as four spaces), `src/text/editor/fence.rs:49` (`enter`) | Enter after a line indented with a tab gives the new line four spaces: in the real binary, `End` and `enter` on `\tfn three() {` of `code.rs`, then `x`: the file has `\tfn three() {` and `    x`. A Makefile recipe or a Go file gets a mixed indent, and a recipe line with spaces breaks `make`. Not brought by C32 (the indent went through `insert_str` before too). New in the review of 127a9076. | FILES-23 | fixed (ed5948c3; fix review accepted) |
| S81-52 | low     | `src/text/editor/fence_tests.rs` (`enter_in_the_indent_of_code_keeps_the_indent_once`), `docs/zendo/files/files-code.md` (FILES-23) | The test of C32 names TEXT-7, the closing fence. The behavior is FILES-23 ("shall give a new line the indent of the line before it") for code files, and the rule of a code block in `text-formatting.md`, which has no ID. FILES-23 does not say what Enter inside the indent does, so the fix corrects a behavior that no requirement covers, and `AGENTS.md` asks for a requirement then. New in the review of 127a9076. | FILES-23, TEXT-7 | fixed (ed5948c3; fix review accepted) |
| S81-53 | medium  | `src/session/pty.rs` (`Cli::stop`), `src/session/pty_io.rs` (`wait_child`), `src/session/mod.rs` (`stop_all`) | At the quit, a program that ignores the hang-up keeps running after zendo exits. The stop only asks the waiter thread, which sends `SIGHUP` and kills after a grace of 200 ms; zendo exits sooner, and the thread goes with it. Probe: a child process stops a session `trap '' HUP; while :; do sleep 0.1; done` and exits 30 ms later: 1 s later the program still runs, as an orphan. Before eef82e35 the stop killed it before it returned. New in the review of eef82e35. | SESSIONS-19, TERM-18 | fixed (6b81deb9; fix review accepted) |
| S81-54 | low     | `src/session/teller.rs` (`READ_ANYWAY`, `Teller::hooks`) | No test holds the read of the state file at every 10th look. Mutant `\|\| false` in place of `self.looks.is_multiple_of(READ_ANYWAY)`: all 89 tests of `--lib session` and the tests `attention`, `sessions`, `cli_messages` and `lofi` pass. In a probe with real hook files, the turn that ends with `waits` written over `works` with the same size and time is then lost; with the code, its end comes 0.58 s after the write. New in the review of eef82e35. | ATTN-1, ASYNC-1 | fixed (6b81deb9; fix review accepted) |
| S81-55 | low     | `src/telemetry/mod.rs` (`Telemetry::due`, `tick`) | While a write stays open longer than the interval, `due` gives a time in the past, and `tick` does not move it. Probe: a writer that blocks; after a virtual 40 s, `due` is still `t0 + 30 s`, also after a `tick`. The loop of bc29fa36 sleeps until `max(due, kept + TIMER_GAP)`, so it wakes every 20 ms until the write ends, and for ever when the writer thread is gone (`open` stays above 0). New in the review of 90cdaa97. | TELEM-8, ASYNC-1 | fixed (6b81deb9; fix review accepted) |
| S81-56 | low     | `src/session/pty_io.rs` (`read_output`), `src/session/teller.rs` (`Teller::look`) | The thread that reads the PTY also reads the hook state, the messages and the transcript of the session (`stat` and reads, every 100 ms). ASYNC-7 says that this thread only reads the PTY and wakes the loop. A file system that hangs (a root on NFS or sshfs) stops the screen of that terminal, and the program then blocks on its own output. The design of 8.5b was approved; the requirement does not say it. New in the review of eef82e35. | ASYNC-7, FAIL-1 | fixed (6b81deb9; fix review accepted) |
| S81-57 | low     | `docs/zendo/attention.md:118`, `docs/zendo/cli-messages.md:23` | The specs still say that zendo reads the state of a terminal every 0.25 s and the messages "on each tick". After eef82e35 the thread of each terminal reads them at most every 100 ms. The open question of ATTN-1 asks the user about the old number. New in the review of eef82e35. | ATTN-1, CLIMSG-1 | fixed (6b81deb9; fix review accepted) |
| S81-60 | low     | `tests/common/mod.rs` (`ask_slow_when`), `tests/activity.rs` (`a_quiet_turn_shows_the_time_since_the_last_update`), `tests/chat_flows.rs` (`tab_after_pause`), `tests/key_change.rs:115`, `tests/session_names.rs:353`, `tests/tips.rs:107` | The times of the rewritten tests go back, which the loop never does: a question typed at now and sent at now − 61 s; a `Thought` stamped 150 s ago gives "no news for 2 min", so the text comes from a news event, not from time with no news; a tab 2 s ahead, then tabs at now; a `Tick` one hour ahead, then keys at now. The tests pass by `saturating_duration_since`. New in the review of f41018df. | ACT-2, CLAUDE-36, MSG-3 | fixed (f5658675; fix review accepted) |
| S81-61 | low     | the 21 lines of `.arrange(` in `tests/` | None of the lines left names its step of S13a or its reason, as the plan asks for each line left at 8.4. By their content: 5 are step 1, 12 step 2, 4 step 4; no time of a thing in progress is left. New in the review of f41018df. | MODEL-3 | fixed (2fe7e499; fix review accepted) |
| S81-62 | low     | `src/core/transcript/lay_after.rs:64-69` (`status`) | The status line of a turn cuts "no news for N min" when a step runs: the real binary showed `··· reading Read src/parser.rs · 230 s · no news f` at 160, 250 and 400 columns (the chat pane stays about 57 columns wide). A long silence comes mostly in a long step, where the user then does not see the minutes. New in the review of bc29fa36 (not brought by it). | ACT-2 | fixed (f5658675, b7802096; fix review accepted) |
| S81-63 | low     | `src/runtime/terminal_tests.rs` (`an_idle_loop_does_not_wake`) | The test allows one turn for each minute that starts after its read of the clock. A wake for the end of a minute that ended just before the read, but comes after it (late under load), counts as a turn with no minute allowed: the test fails. The window is the lateness of the wake, once a minute; 10 of 10 runs beside a full `cargo nextest run` passed. New in the review of bc29fa36. | ASYNC-1 | fixed (f5658675; fix review accepted) |
| S81-70 | low     | `src/session/stops.rs` (`Sessions::finish`, `Stopped::kill`), `src/session/pty_io.rs` (`wait_child`) | At the exit, a process of a terminal that ignores the hang-up and is not the program of the terminal outlives zendo: a foreground job of a shell, a background job of a shell that ignores the hang-up, and a child in the group of a program that the hang-up ended. `finish` kills a group only for a program that its waiter did not reap, and the waiter kills the program itself 200 ms after the hang-up, so the kill of the group runs only when less than 200 ms of the limit are left. The commit says "No program of a terminal outlives zendo". New in the fix review of 6b81deb9. | SESSIONS-19, TERM-18 | fixed (ba21fe80; fix review accepted) |
| S81-71 | low     | `src/session/mod_tests.rs` (`the_end_stops_a_program_that_ignores_the_hang_up`), `src/session/stops.rs` (`Stopped::kill`) | No test holds the kill of the process group: with no `kill_process_group`, all 60 tests of `--lib session::` pass. The program of the test leads its group, and nothing else in the group ignores the hang-up. New in the fix review of 6b81deb9. | SESSIONS-19 | fixed (ba21fe80; fix review accepted) |
| S81-72 | low     | `tests/document_text.rs` (`the_view_calls_no_renderer`), `src/text/markdown/kept_render.rs` (`Kept::render`) | The test counts the renders of the cache of the document, which only `&mut` code reaches; the view gets `&App`, so the count cannot see a renderer in the view. Hand mutant: `draw_read` calls `markdown::render` on the head rows at each draw; all 100 tests of `document_text`, `view`, `core_source`, `core_update` and `ink_source` pass. The spec asks for "a renderer that counts its calls". New in the fix review of 8f73963a. | VIEW-4 | fixed (b7802096; fix review accepted) |
| S81-73 | low     | `tests/chat_flows.rs` (`the_time_comes_in_the_message`), `src/core/app/tab_model.rs` (`TabRun::step`) | The test passes when the run of tabs reads the clock in place of the time of the message: the third tab goes to the chat both when the run goes on and when a new run starts, so the test cannot tell the two apart. New in the fix review of 8f73963a. | MSG-3, CLAUDE-36 | fixed (b7802096; fix review accepted) |
| S81-74 | low     | `src/docs/tree/scan.rs` (`Tree::scanned`), `src/core/shared/latest_tests.rs` (`a_field_takes_only_the_latest_answer`), `docs/zendo/internals/tickets-and-cancellations.md` | TICKET-2 asks that each field that a command fills has the one type `Latest`. Seven fields have it; the files of the tree take the answer of a scan by their own `pending` and `watched` scans. The acceptance test also asks for a check of the source of the core; the new test checks `Latest` alone. The spec is now `implemented`. New in the fix review of 8f73963a. | TICKET-2 | fixed (3f9d860f; fix review accepted) |
| S81-75 | low     | the 10 `implemented` specs of `docs/zendo/internals`, `docs/zendo/internals/internals.md` | 30 acceptance tests of the `implemented` specs still say "not written yet", the 8 tests of 8f73963a among them; each is a test function now (as S81-20). The parent `internals.md` is `implemented` while four of its children stay `approved`. New in the fix review of 8f73963a. | - | fixed (ba21fe80; fix review accepted) |
| S81-80 | low     | `src/core/transcript/lay_after.rs` (`filled`, `fit_status`) | The room for the parts that the draw fills assumes a turn of at most 999 s and a silence of at most 99 min; beyond, the end of the line is cut again. Probe with `Driver::pass` and a long step: `1230 s · no news for 20 mi` at 100 and 160 columns, `6500 s · no news for 108 m` at 160, `reading Read sr… · 6500 s · no news for 108 mi` at 400. A long silence comes mostly in a long turn. New in the fix review of f5658675 and b7802096. | ACT-2 | fixed (ba21fe80; fix review accepted) |
| S81-81 | medium  | `src/session/stops.rs` (`Stopped::kill_foreground`, `Sessions::finish`), `src/session/pty.rs` (`Cli::stop`) | The foreground group is read at the stop and gets `SIGKILL` at `finish` with no check that it is still a group of the terminal, also when the program and the job ended. An empty group frees its id, and a new process whose pid is that id (each job of a shell leads its group) gets the kill. `stop_all` runs at the second quit (`StopAll`); when a write then fails, the exit stops and zendo stays open (`files.rs:129-139`), and the ids wait in `stopped` until the next exit. New in the fix review of b7802096. | SESSIONS-19, TERM-18 | fixed (a61b4f9c, ba21fe80; fix review accepted) |
| S81-82 | low     | `src/session/stops.rs` (`kill_foreground`, `kill`), the plan (C46) | A command that ignores the hang-up in the group of the program still outlives zendo. Probe, `finish` with a limit of 2 s: a job of `/bin/sh` after `set +m` and a child of a program script (as Claude Code runs its tools) stay; the foreground job of an interactive bash goes. The foreground group of such a terminal is the group of the program, which `kill_foreground` skips, and `kill` runs only for a program not reaped. C46 names only a background job of a shell as what stays. New in the fix review of b7802096. | SESSIONS-19, TERM-18 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| S81-83 | low     | `src/core/ui/mod_tests.rs` (`the_view_calls_no_renderer`), `src/text/markdown/split.rs` (`RENDERS`) | The counter counts the markdown renderer only. Hand mutant after a control run: `draw_read` calls `crate::text::code::render` (the highlighter of code files) at each draw: the test passes. New in the fix review of b7802096. | VIEW-4 | fixed (edd21a84, ace6a072; fix review accepted) |
| S81-84 | low     | `src/runtime/driver_steps.rs` (`now`, `pass`, `input`, `input_at`, `drawn_at`), `src/runtime/driver.rs` (`send_at`), `tests/common/mod.rs` (`ask_slow`) | Only `send`, `settle`, `draw`, `step` and `perform_now` add the time that `pass` let pass. `input`, `input_at`, `drawn_at`, `send_at` and `commands_of` take a time of the caller, mostly `Instant::now()`, and `update` sets `app.now = at`: `ask_slow` or `input` after `pass(61 s)` sends a message 61 s back, with no error. No test mixes them today. New in the fix review of f5658675. | MSG-3 | fixed (ba21fe80; fix review accepted) |
| S81-90 | low     | `src/runtime/budget.rs:102-115` (`limited`) | The ten records of a second are shared by `slow_update` and `slow_cycle`, in the order they come: a cycle with ten slow updates loses its own record, and the records later in that second too. The count of the dropped records waits for the next record, and is lost when none comes. New in the fix review of d5e5bdee. | BUDGET-3, BUDGET-5 | fixed (fd6885d9; fix review accepted) |
| S81-100 | medium  | `src/session/stops.rs` (`Stopped::left`, `Stopped::kill`, `Sessions::stop_all`) | The kill of the group of the program has no guard after the reap, and `left` keeps a stop whose pid leads any group. A stop of a quit that a failed write stopped stays in `stopped`. When the session of the program is gone and a new group gets its pid, the next exit sends `SIGKILL` to that group. Probe: a `Stopped` with `reaped` set and the pid of a `sleep` that leads its own session; `stop_all` kept it, and `finish` killed the `sleep`. Before ba21fe80 the kill of the pid and of its group ran only while the program was not reaped. New in the fix review of ba21fe80. | SESSIONS-19, TERM-18 | fixed (a61b4f9c; fix review accepted) |
| S81-101 | low     | the plan (C46, the open item S81-82) | The plan tells the user that a command that ignores the hang-up in a shell with `set +m` survives the quit. It is killed now (probe). The plan does not say that a child that the program keeps in its group is killed too, also one under `nohup`: a server that a tool of Claude Code starts with `nohup cmd &` in the group of the program ends with zendo (probe with a program script). New in the fix review of ba21fe80. | SESSIONS-19 | fixed (a61b4f9c; fix review accepted) |
| S81-102 | low     | `src/core/transcript/lay_after.rs` (`GROWTH`, `fit_status`) | The room of the numbers lasts one hour after the last lay of the row, and only a message or a wake lays it. Frames with no message cut the end again after that hour. Probe with `draw_alone` 10,100 s after the quiet wake: `10161 s · no news for 169 mi`. New in the fix review of ba21fe80. | ACT-2 | fixed (3f9d860f; fix review accepted) |
| S81-103 | low     | `tests/core_update.rs` (`each_answer_of_the_runtime_has_a_ticket_or_a_reason`) | Four reasons of the list do not hold. `FilesMarked` and `FindMeta` say "in the order of the lane", but `HashFiles` and `FindMeta` are not `in_order`: each runs on a thread of its own, so an older `FilesMarked` can replace a newer set of marks. `WasRead` says "asked once", but it carries the tickets of peek and of the head of the delta inside `Why`, which `ticketed_messages` does not see. `DeltaTold` says "keyed", and `delta_told` matches no key. New in the fix review of ba21fe80. | TICKET-1, TICKET-2 | fixed (3f9d860f; fix review accepted) |
| S81-104 | low     | `src/session/stops.rs` (`Stopped::foreground`), `src/session/mod_tests.rs` | The session check has no test. With `ours = true` (no `getsid`), all 63 tests of `--lib session::` pass, and a group of another session that is stored as the foreground of the stop gets `SIGKILL` (probes with and without the copy of the master). New in the fix review of ba21fe80. | SESSIONS-19 | fixed (a61b4f9c; fix review accepted) |
| S81-110 | low     | `src/session/mod_tests.rs` (`a_nohup_child_of_the_program_survives_the_end`), `src/session/stops.rs` (`Stopped::kill`) | No test holds that the end does not kill the group of the program. A mutant that sends `SIGKILL` to the group of the pid again in `kill` passes all 65 tests of `--lib session::`: in each new test the stop is dropped by `left` before the kill. A program that ignores the hang-up and is not reaped at the end keeps its stop, and the mutant then kills its `nohup` child (probe). New in the fix review of a61b4f9c. | SESSIONS-19 | fixed (3f9d860f; fix review accepted) |
| S81-120 | low     | `tests/core_update.rs` (`answers_of_the_runtime`, `each_answer_of_the_runtime_has_a_ticket_or_a_reason`) | The check reads the answers from six named files of `src/runtime`. The runtime also sends `QuestionNotSent` (`executor.rs`), `ScreenText` (`pointer.rs`), `UpdateFound` and `SyncLabel` (`terminal_start.rs`), and `Procs`, `WatchFailed` and `BoardStirred` (`sources.rs`): none has a ticket or a reason, and the check passes. A new answer with no ticket in such a file passes too. New in the fix review of 3f9d860f. | TICKET-1 | fixed (edd21a84; fix review accepted) |
| S81-121 | low     | `src/core/ui/read.rs:86` (the recap of a note) | The view renders the recap of a note with `markdown::inked(&markdown::plain(..))` inside its memo, so a draw renders when the memo has no entry for that text and width. Every other renderer runs in a command. Found in the fix of S81-83: the source check `the_view_names_no_renderer` lists it as its one named exception. | VIEW-4 | fixed (ace6a072; fix review accepted) |

### S81-1: the writer writes after the terminal went back

The panic hook runs on the thread of the loop before the unwind, and it writes `terminal_off` and
the restore of ratatui to stdout while `zendo-frames` can still write a frame. Then the unwind
drops `Screen`, and `Writer::drop` writes the frame that waits and its bytes. Probe: a build that
panics on F12 in `on_input`, behind a relay that stopped reading. After the unblock, 15,047 bytes
of the frame came after `ESC[?1049l`. The restore sequences landed inside the frame. The shell
screen showed the note text with the panic text written over. With a terminal that reads, the
same probe was clean, so the defect needs a slow terminal. A blocked terminal also hangs the
join after a panic, as the loop hung before.

Suggested fix: one lock for the terminal. The writer holds it for each frame and each block of
bytes. `terminal_off` and the restore take it and set a flag that the terminal went back. Under
the lock, the writer drops all output after the flag. `Writer::drop` does not write during an
unwind (`std::thread::panicking()`). In part 8.1c, a pty test panics with a waiting frame and
checks that no byte comes after `ESC[?1049l` except the failure text.

### S81-2: an older frame ends the time of a newer input

`Responsiveness::drawn` closes every run that waits. Before 8.1b, `Msg::Drawn` came at once after
the draw, so no input came in between. Now it comes when the writer reports the frame. An input
that the loop handles while frame N is on its way to the terminal ends at the write of N. Frame N
does not show its result. Evidence (stats on, relay with a slow read): the write of frame 17 started
at 15.057 and took 3,899 ms. The `page_down` keys read from 15.144 to 16.147 all got a `wait_ms`
that ends at 18.956, the end of the write of frame 17. Their result was in a later frame. With a
terminal that stays slow, the error is up to one write for each action. RESP-1 times come out too
short exactly when the terminal is slow.

Suggested fix: give `Msg::Drawn` the number of the written frame. The runtime knows the number of
each frame that it shows; the core marks each waiting run with the number of the frame after its
input (at `Msg::Frame`). `drawn` ends only the runs whose frame is not newer than the written one
(FRAME-7). A smaller fix: the loop sends `Msg::Drawn` only when `written.number` is at least the
number of the last frame shown with `tell`. This can make a time too long by one frame, but never
too short.

### S81-3: tests that do not run what they name

Hand mutants of `frames.rs`, run against `runtime::frames` and `runtime::terminal::frame`, with a
control run first. Four survive: `write` draws a frame of any size; the cursor is never set;
`terminal.clear()` before each draw, a full redraw and not the difference of FRAME-4; and the
bytes go before the frame. Two mutants are caught: the dropped `tell` mark, and dropping what
waits at `close`. Mutants of the loop survive `program_terminal`, `responsiveness` and all
`runtime::` tests: `written` never sends `Msg::Drawn`, and `draw` without the `gone()` check. The
only guard of `Msg::Drawn` is a count in the source (`tests/responsiveness.rs:138`), but a pty test
can run it.

Suggested fix: in `the_writer_draws_the_frame_and_the_bytes_of_the_loop`, check the cells and the
cursor of the backend after frame 1. Check that the 2 by 1 frame left them unchanged. Check, with a
backend that counts the cells of `draw`, that an equal second frame sends no cell. Add a
`program_terminal` test with `stats = true` where a key action gets its event with `wait_ms`
(`Msg::Drawn` reached the core). Add one for a writer that is gone in 8.1c.

### S81-4: a skipped frame counts as drawn

`write` skips a frame of an old size, but the thread still reports `Written { tell }`. The loop
then sends `Msg::Drawn` for a screen that the terminal does not show. `took` also counts the skip as a write.

Suggested fix: `write` returns whether it drew. For a skipped frame, the writer keeps the `tell`
mark for the next frame that it draws and reports no write.

### S81-5: an error of the terminal no longer ends the loop

Before 8.1b, a failed `term.draw` was an error of `draw`. `exit::way_out` then ended the
executor, and the terminal went back. Now `let _ = terminal.draw(..)` and the write of the bytes
drop each error. The loop goes on with a terminal that takes no frame, for example EIO or EPIPE on
stdout without SIGHUP. `the writer of the frames stopped` only covers a panic. The commit message
says that a writer that is gone takes the existing way out.

Suggested fix: the writer ends its loop after a failed write of a frame with an IO error other than
`Interrupted` or `WouldBlock`. `gone()` is then true, and the next draw takes the existing way out.

### S81-6: the last slow writes get no record

The telemetry ends in `executor.finish` within the exit. The writer finishes only when `Screen` is
dropped at the end of `run`. A report that comes later goes to `written_frames`, which nobody reads.
In the blocked-terminal run, a block of about 8 s at the quit gave no record. The block of 18 s
before the quit gave one.

Suggested fix: finish the writer within the exit limit before the telemetry ends, and record
its last reports. Or write in the specification that a write after the exit has no record.

### S81-7: the mouse reads the built frame

`draw` puts the newest built frame into `shown()`. With a slow terminal, the user sees an older
frame, so a click or a selection names the elements and the text of a frame that is not on the
screen yet.

Suggested fix: keep the built frames by number until the writer reports one, at most the two of
the slot and the write. Set `shown` from the written number. Or state the choice in the
specification of the mouse.

### S81-8: a moved doc comment

`measure` went in between the doc comment of `set_telemetry` and the function.

Suggested fix: move the line `/// The log of the actions of the user that the start of the program
opened.` back above `set_telemetry`.

### S81-9: the cursor after a panic depends on what waits

The restore no longer has a drop of the terminal that shows the cursor. `ratatui::restore` leaves
the raw mode and the alternate screen only, and `terminal_off` sets the shape of the cursor, not
its visibility. When a frame waits at the panic, the writer meets the flag and forgets its
terminal, so a cursor that the last frame hid stays hidden in the shell. Probe: `zendo-mock-panic
writer` in tmux through a relay; its frames have no cursor (`ESC[?25l`). After the end, tmux
reports `cursor_flag=0` on the shell. When nothing waits, `take` returns `None`, the loop of the
thread ends, and `Terminal::drop` writes `ESC[?25h` after `ESC[?1049l`, in a race with the exit.
In the states of zendo that the probes tried (read mode, write mode, help), the frame has a
cursor, so the reach in zendo is small.

Suggested fix: `terminal_off` shows the cursor (`cursor::Show`) as part of the way back, and the
writer forgets its terminal on both ends of its thread once the terminal went back.

### S81-10: the panic test does not model a blocked terminal

In `zendo-mock-panic writer`, `Slow` sleeps one second before it writes the bell of the loop and
holds no lock of stdout while it sleeps. A real terminal blocks inside the write of a frame,
which holds the lock of `std::io::Stdout`. The test checks only that `1111` and `2222` do not
come after `ESC[?1049l`. The bell that was in flight comes after the panic text, and the test
passes: the bytes are
`...ESC[?1049l\r\nthread 'main' panicked at ...\r\nnote: run with RUST_BACKTRACE=1 ...\r\n\x07`.
The defect of S81-1 that remains (see the fix review) passes the test.

Suggested fix: a mock frame write that blocks in its middle, behind the same lock as the
restore, and a check that only the failure text comes after `ESC[?1049l`.

### S81-11: a moved doc comment of `arm`

`given` went in between the doc comment of `arm` ("After `ratatui::init`, on the thread of the
loop: ...") and the function. The two comments now read as one comment on `given`.

Suggested fix: move the three lines back above `arm`.

### S81-12: a writer that stops waits for the next input

`draw` checks `writer.gone()` only when the loop draws. Probe: a build whose writer panics when a
file exists, and the real program in tmux. After the panic, zendo kept running with the last
frame for 6 s with no message. The next key ended it cleanly: the restore, then
`zendo: the thread zendo-frames panicked at ...` and `Error: the writer of the frames stopped`.
The test `a_writer_that_stops_ends_the_loop_within_the_limit` sends a key after 300 ms, so it
does not see the wait.

Suggested fix: the end of the writer thread wakes the loop, for example with a message on the
channel of `written`, and the loop takes the way out when it hears it.

### S81-13: the number that a frame shows is not tested

`draw` gives each frame `count::frames(app)`, the count after the `Msg::Frame` of this draw. Hand
mutant: `count::frames(app).saturating_sub(1)`. All 171 related tests pass (`runtime::`,
`responsiveness::`, `program_terminal`, `responsiveness`). With the mutant, the frame that shows
an action names the frame before it, so the run waits for the next frame after messages. With no
next message, the action gets no time at the exit (RESP-9). `an_action_gets_the_time_to_its_frame`
passes, because the `esc` after `i` builds the next frame. The unit tests of `Responsiveness` and
`Writes` take the number as given.

Suggested fix: a loop test (`run_on` with stats on, or `draw` with a recorder) where one key is the
last input: its event gets `wait_ms` before the quit, or the frame of `draw` carries the count of
the `Msg::Frame` that the same draw sent.

### S81-14: the fallback of the writer passes the tests

Hand mutant: `writer_terminal` takes the `Err` branch, so the writer writes to stdout and holds the
lock for each frame, the design that S81-1 rejected. All 171 related tests pass, also
`no_frame_comes_after_the_terminal_went_back`. The real program with this fallback (probe build,
relay that stops reading, panic on F12) was clean in one run too, so the defect of S81-1 depends on
where the frame is cut, and a test of the program does not find it reliably. The test of the Tty
itself (`a_terminal_that_does_not_read_does_not_hold_the_way_back`) runs on a pipe, not on
`writer_terminal`.

Suggested fix: a test that `writer_terminal` on a pty gives `Out::Tty` and `Hold::EachWrite`, and
an open file of its own with `O_NONBLOCK` while stdout stays blocking.

### S81-15: no decision record for the terminal opened again

c6ad4070 opens the terminal of stdout a second time by its name (`ttyname`) as a non-blocking open
file, and keeps stdout as the fallback where the open fails (stdout is not a terminal, another
user's terminal after `su`). Its defaults also change what the user sees: the way back may block
on a terminal that never reads, and the fallback keeps the defect of S81-1. The doc comments of
`tty.rs` and the commit message hold this, and no document of `docs/` names it.

Suggested fix: a draft decision record in `docs/architecture/decisions/` with the choice, the
fallback, and the two defaults, for the review of the user.

### S81-16: the wiring of the measurements passes the tests when it is wrong

Control run of the related tests (`runtime::budget`, `runtime::digest`, `runtime::terminal`,
`runtime::executor`, `runtime::exit`, `telemetry`, `responsiveness`, `program_terminal`): 91
passed. Of 14 hand mutants, 9 were killed. These survive:

- M4: `executor.viewed(Duration::ZERO)` in `frame`. The `view` is not timed, each record says
  `view_micros: 0`, and the cycle has no `view` time. In the real run the `view` was the largest
  part of a cycle (7 to 15 ms in the debug build).
- M5: the minute of a write is `timestamp()` with no `div_euclid(60)`. Each second becomes a
  "minute", with one `frame_writes` record for each second.
- M1: `Executor::updated` drops the `slow_update` record. No test reads a `slow_update` from the
  log.
- M14: each write time in the digest is at least 50 ms. `a_slow_terminal_is_not_in_the_budget`
  checks only that each mean is 50 ms or more, so it cannot tell the write times from a
  constant.
- M2 (the time of an `update` includes the dispatch of its commands) survives too. It is the
  question of S81-17.

Suggested fix: in `a_slow_terminal_is_not_in_the_budget`, use a view that takes a known time (a
large screen, or a test hook), and check that `view_micros` is more than zero and that `micros`
is at least `view_micros` plus the `update` sums. Check that the means of the digest are between
50 ms and 50 ms plus a margin. Give `written` the minute as an argument, from a clock that the
test sets, and check that two writes in one minute make one record. Check one `slow_update` in
the log with a budget of zero.

### S81-17: a cycle is a sum, not the time from its first message

BUDGET-2 and the table of the measurements say that a cycle goes from "the first message of the
cycle" to "the filled buffer of the frame". `Budget::viewed` adds the `update` times and the `view`
time. The work of the loop thread between them is not in the cycle: the dispatch of the commands
of each message (`executor_run`), the extra `step::finish` of `leaves` in each turn, the
subscriptions, the mapping of an input event to a message, and the wait for the lock of `decor`.
The demo (`src/tea_demo/runtime/budget.rs`) measured the wall time from the first message.

Probe build (a budget of 0 from an environment variable, the time outside `update` and `view`
added to each record), debug build, 200 by 60, 3,000 lines of a note, 160 keys and two resizes:
105 cycles. The time outside was 0.28 ms at p50, 0.39 ms at p90, 2.4 ms at p99, and 5.5 ms at
most. For the cycles whose first message was not `Drawn`, the wall time minus the sum was 0.22 ms
at p50 and 0.66 ms at most. In this run no cycle crossed 8 ms because of the hidden time. Each
cycle that follows a write also starts with the `Drawn` of that write. That message came in a
turn with no draw, up to 9.3 s before the cycle. A pure wall time from the first message
would count that idle time, and this is the reason for the sum.

Open default (1) is not accepted as it is. The sum is a fair measure of the core (BUDGET-1), but
it is not the measure that BUDGET-2 states. A slow command dispatch on the loop thread would not
show as a slow cycle.

Suggested fix: start the clock of a cycle at the start of the first message that makes the loop
draw (the branch that sets `dirty`). Before that, add the `update` times of the messages that do
not draw (`Drawn`). Or the user changes the wording of BUDGET-2 and the table to "the sum of the
`update` calls and the `view`".

### S81-18: no limit on the records of the budget

`slow_cycle` and `slow_update` have no rate limit. A slow `view` makes each frame a record,
also each frame of an animation, and each message of 4 ms or more is a record too. One cycle
can give up to `RESULTS_AT_ONCE` (256) `slow_update` records. Real run of e7b34751 (debug
build, about 5 minutes of scrolling): 155 `slow_cycle` and 192 `slow_update` records against
162 events of use, each of 200 to 600 bytes. Almost every key took 4 ms or more. The log keeps at
most 50 files of 1 MB (TELEM-3). Under a slow machine or a huge note, the measurements push the
events of use out of the log. A release build is faster, so the rate there is lower. FRAME-8
limits the slow writes to 10 a second for the same reason ("the limit keeps the records few").
BUDGET-3 and BUDGET-6 have no limit.

Suggested fix (needs the user): the same limit as FRAME-8 for `slow_cycle` and `slow_update`,
and a count of the records that the limit dropped. Another option: an aggregate of the slow
updates of one cycle in the `slow_cycle` record, which BUDGET-5 already holds.

### S81-19: the last digest is lost on an error or a panic

`Screen::finish` flushes the digest of the minute that runs, but only on the quit path of
`leaves`. When the writer stops (S81-12) or the draw fails, `way_out` ends the loop, and the
`Writes` and their digest are dropped. A panic drops them too. These are the runs where the
write times matter most. An idle minute also waits for the next write of a later minute. In
the real run, the digest of 08:31 was written at 08:33:21, at the next key. So an exit by an
error after a long idle time loses all the write times since the last write. Draws after
`executor.finish` in `exit::end` (the flash of a give-up) can give `slow_cycle` records that
come after the telemetry ended. They are lost too.

Open default (2) is accepted for the normal quit. With this loss it is weak. Suggested fix:
flush a minute that has ended at the next telemetry tick of the loop, not at the next write.
Flush the digest in `way_out` before `end`. A panic may keep the loss (TELEM-9 covers the exit
only).

### S81-20: the acceptance tests in the spec

`frame-and-budget.md` still marks `a_blocked_terminal_does_not_stop_the_loop`,
`the_writer_writes_only_the_newest_frame`, `a_slow_terminal_is_not_in_the_budget` and
`a_slow_cycle_gets_a_record` as "not written yet", and they exist. Open default (3) leaves the
text for 8.3, and the plan names the status change there. That is accepted. The spec describes
`a_slow_cycle_gets_a_record` as a scenario test whose telemetry log holds one record. The test
calls `Budget` with given times and reads the value that it returns. The loop test covers the
`slow_cycle` record in the log, so BUDGET-3 is covered, but under another name.

Suggested fix: in 8.3, when the status changes, either describe the test as a unit test of
`Budget`, or let it run through an `Executor` with telemetry and read the log.

### S81-30: a key may wait up to one second

The test checks two things for each key: its frame comes within 1 s, and the cycle of the key
(the sum of its `update` calls and its `view`) stays within 8 ms (40 ms in debug). The dispatch of
the commands of a key (`executor_run`), the subscriptions and the other work of the loop thread
are not in the cycle (S81-17). So for that work the only check is the window of 1 s. The spec asks
that "the frame after each key is built within the budget".

Mutant: `run_to` in `terminal_effects.rs` sleeps before it gives `Cmd::OpenDocument` (the command
of `enter`) to the executor. The sleep is on the loop, and the frame of `enter` waits for it. A
sleep of 300 ms passes the test, a sleep of 900 ms passes, and a sleep of 2 s fails it. A sleep of
300 ms in `update` of `j` fails the cycle check (303,768 µs), as it should.

Measured, 20 runs (10 of them beside a full `cargo nextest run`, load average about 47): the frame
that shows the text of a key came 2.7 ms to 21 ms after the key. The window is about 50 times the
worst time seen.

Suggested fix: a window of 100 ms for the frame of each key, still 5 times the worst time seen
under load. Or measure the cycle from its first message, as S81-17 suggests, so that the budget
check covers the work on the loop.

### S81-31: the fake does not slow each service that the keys reach

`slow` replaces `perform`, so it slows the commands that `Executor::run` hands to a thread or to
the lane. The keys of the test also make commands that never reach `perform`. In one run there
were 4 `LookAtDisk` (to `Sources::look_now`, a real look of `/loop`), 2 `Find(Walk)`, 1
`Find(Search)` and 4 `Find(Stop)` (to the real find worker), 2 `Music` (the real player) and the
telemetry records (the real writer). Each of them answers at once. So the test does not show that
a key does not wait for them. The spec says "fake services that answer each request after 5
seconds".

Mutants, each passes the test: `look_now` runs the look on the loop instead of on a thread of its
own; `Services::take` walks the roots of the find panel (`grep::walk`) on the loop before it gives
the walk to the worker. On a slow disk (a network folder, a large repository), both freeze the
screen. The code now runs them away from the loop, so this is a gap of the test, not a defect.

Suggested fix: give the test a slow look (`Sources` has the field `look` for a test; the executor
needs a way to set it) and a find worker whose walk and search wait 5 s. The telemetry writer can
stay real, as the test reads its log.

### S81-32: the cursor key is not checked

`j` has no text to wait for (`None`), and the check takes the first frame after it. A probe shows
that the frame after `j` changes no cell of the buffer. Only the cursor of the terminal moves, from
row 2 to row 3. A mutant that drops each `j` (an `update` that returns no command and changes
nothing) passes the test. The spec names "move the cursor" as one of the keys.

Suggested fix: `Odd::flush` also keeps the cursor position (`get_cursor_position`), and the
check for `j` waits for a frame whose cursor is one row lower than in the frame before the key.

### S81-33: a paste into a terminal that does not read stops the UI

`TermCmd::Write` and `TermCmd::Paste` go from `Executor::run` to `Services::term` and then to
`Cli::write`. All of this runs on the thread of the loop. `Cli::write` does `write_all` and `flush`
on the pty master, a blocking file. The kernel keeps the input of a pty while the program does not
read it. When that buffer is full, the write waits.

Probe (a test in `pty_tests.rs`, removed): a `Cli` with `sh -c 'sleep 20'`, then a write of 100 kB
in 1,600 lines through the writer of the `Cli`. The write did not end within 3 s. A write of 100 kB
with no new line ended in 53 ms, as the line discipline drops the bytes past the line limit. A
Python check of the same kind blocked after 20,480 bytes. So a paste of a long text into a shell
that runs a command (a build, `sleep`, a program that does not read) freezes zendo until the
program reads or ends. Keys, frames and the quit all wait. It was not run in the real program. The
path is direct from the loop, and no thread or timeout is on it.

This is outside c61aec62. The test has no terminal, and the spec names no terminal key. 8.5 covers
the polls of the terminals (the hook state, the messages, the busy state), not their input.

Suggested fix: each terminal gets a writer thread with a queue, as the frames have one. The loop
only queues the bytes. A test pastes 100 kB in lines into a terminal whose program sleeps, then
presses a key and checks that the frame of the key comes.

### S81-34: the debug budget is five times the budget

The open default gives a debug build 5 times the budget, and `cargo nextest` and CI run debug
builds. So the check passes an `update` of up to about 40 ms. A mutant with an `update` of 30 ms
on `j` passes. The key cycles measured 1.5 ms to 7.8 ms alone and up to 12.6 ms beside a full
`cargo nextest run` (160 key cycles in 20 runs). The release build was not run.

Suggested fix: 3 times the budget (24 ms) in debug. That is still about twice the worst cycle seen
under load, and it catches an `update` of 30 ms. Or keep 5 times, and write the default in the plan
for the user.

### S81-35: the terminal of the frames is not tied to the output of the test

`the_writer_writes_through_a_terminal_of_its_own` prints `hold` and `out.blocks()` of the parts
that `writer_terminal` returns. Hand mutant K4: `Terminal::new(CrosstermBackend::new(BufWriter::new(Out::Stdout)))`
in `writer_terminal`, which still returns the `Tty` and `Hold::EachWrite`. The frames then go to
`std::io::Stdout`, and the writer takes no lock for them (`Hold::EachWrite` leaves the lock to the
output). The bytes between frames still use the `Tty`. The related tests (`runtime::`,
`program_terminal`, `responsiveness`, 233 tests) pass 3 times of 3, also
`no_frame_comes_after_the_terminal_went_back`. The mutants of the always-fallback (K2) and of a
blocking open again (K3) are killed.

Suggested fix: the `tty` mode of `zendo-mock-panic` also prints whether the writer of the terminal
of the frames blocks, read through `terminal.backend().writer().get_ref()`, and the test expects
`false`. Or `writer_terminal` builds the terminal from the `out` that it returns in one place that
a unit test checks.

### S81-36: ADR 0033 does not name the limit of the wait of the way back

The Decision of ADR 0033 says: "The way back shall set the flag first, take the same lock, and
write its sequences in one write to stdout". The hook and the drop of `Restore` call
`give_back(WRITE_IN_FLIGHT)`, 500 ms. With the terminal of its own, the lock is held for one write
call that does not block, so the limit is not reached. With the fallback to stdout, a blocked frame
holds the lock, and after 500 ms the way back goes on without it. That is why a part of a frame can
come after the way back (open question 1). The other claims of the ADR are true to the code of
f680cf15: the options, the flags of the open file, the hold for each write, the 5 ms wait outside
the lock, CAN first, the bytes between frames through the same open file, the order of the start
and of the normal way back, and the four tests of the Verification section.

Suggested fix: one sentence in the Decision: the way back waits for the lock at most 500 ms, and
then writes without it.

### S81-37: a closed terminal keeps its writer thread while its input waits

Location: `src/session/pty.rs:253-266` (`write_loop`: a blocking `write_all` on the master),
`:225-231` (`Cli::stop`: kill and wait; nothing wakes the writer).

Severity: low (a leak until zendo ends; no loss, no freeze). Requirement: FAIL-8, ASYNC-1. Brought
by 077ad2fa in this form; before it, the same write blocked the loop for good.

Problem: critic probe (a test in `pty_tests.rs`, removed): 50 terminals with `sh -c 'sleep 30'`,
each given the paste of 85 kB in lines of the commit's test, then `Cli::stop`. Two seconds later
the 50 reader threads were gone, and 50 `zendo-pty-input` threads were still there. After 10 s, 5
such threads each sat in the kernel in `wait_woken` and held an open `/dev/ptmx` (fds 4 to 9). The
same with 10 programs that ended by themselves (`sh -c 'sleep 1'`) while the paste waited, also
after the drop of their `Cli`. A paste of 50 MB into a terminal that never reads raised the RSS from
9 MB to 73 MB; after `stop` it stayed at 66 MB, held by the stuck thread. With a small input (one
line) or a shell that reads, the thread ends at the close: no leak. The write to the master does
not return an error once the slave side is closed, so the `break` of the comment never comes.

Control: the old code wrote on the loop, so the same case froze zendo; the new one only leaks. The
quit does not wait for the thread (no join), so zendo still ends.

Suggested fix: the writer thread waits for room with `poll(POLLOUT)` and a short timeout and writes
only what fits, and it ends when the `Cli` is gone (a flag that `stop` and the drop set, or a closed
channel) or the program ended. Test: the probe above, counting `zendo-pty-input` threads after
`stop`.

### S81-38: no test of the answers to the queries of a program

Location: `src/session/pty.rs:284-286` (`read_loop` sends `replies` to the queue).

Severity: low (a gap of the tests). Requirement: none found; the answers keep programs that ask for
the cursor position (shells with a line editor, Claude Code) from a wait of their timeout.

Problem: mutant A2, `read_loop` drops the answers, passes the 101 tests of the terminals (`session::`,
`terminal`, `terminal_output`, `session_input`, `sessions`, `terminal_mouse`, `program_terminal`).
The commit says that the answers go through the same queue in order with the input, and no test
holds it. Critic probe (removed): a program in raw mode that sleeps 2 s, asks `ESC[6n` and reads;
85 kB were pasted before the question. It got the whole paste and then `ESC[1;1R`: the answer waits
behind the bytes that the terminal sent before it, as a real terminal does. That order is right.

Suggested fix: a test in `pty_tests.rs`: a program asks `ESC[6n` and writes what it reads to a
file; the file ends with the answer, after the bytes written before the question.

### S81-39: a moved doc comment of `look_now`

Location: `src/runtime/sources.rs:77-84`. Severity: low. b9199584 put `set_look` between the doc
comment of `look_now` and the function, so `rustdoc` joins "A look at the disk that the core asked
for …" with "The look at the disk is `look`: a slow one of a test." on `set_look`, and `look_now`
has no doc comment. Suggested fix: move `set_look` above the comment of `look_now`.

### S81-40: markup across a cut of a long paragraph shows as source

Location: `src/text/markdown/blocks.rs:41,62` (`join` does not join a line where a block starts),
`src/text/markdown/split.rs:64-67` (`long`).

Severity: medium (the rendered text changes, in both modes). Requirement: NOTE-1. The lines of a
paragraph are joined, and the inline markup is read on the joined line.

Problem: 42c70ea7 cuts a paragraph of more than 64 lines into blocks, and `join` starts a new
logical line at each cut. `inline` reads each logical line alone. Markup that opens on the line
before a cut and closes on the line of the cut is therefore not read. Critic probe (removed): a
paragraph of 300 lines, cut at line 87. Line 86 ends with the opening of the markup, and line 87
starts with its closing (a suffix keeps the content cut at line 87). `render` and `render_live`,
with the cursor on line 0, give:

| Markup | With the cut | The same lines in a short paragraph |
| ------ | ------------ | ----------------------------------- |
| `*emph` / `more*` | `w86 *emph`, `more* w87 …` | `… w86 emph more w87 …` (emphasis) |
| `**bold` / `bold**` | `w86 **bold`, `bold** w87 …` | `… w86 bold bold w87 …` (strong) |
| backtick code | ``w86 `code``, ``code` w87 …`` | `… w86  code code  w87 …` (code) |
| `[a link` / `text](http://x.y)` | `w86 [a link`, `text](http://x.y) w87 …` | `… w86 a link text w87 …` |

The cut depends on the content of the line, so while the user types on such a line, the markup
switches between styled and source. To open a link uses the source line (`open_link_at_reader`), so
a link across two source lines was never opened. Only the shown text changes.

Suggested fix: with C40, join the logical line across a cut before `inline` reads it. Or let the
cut fall only where the logical line before it has no open markup, and add a property test with
the strategy of `the_blocks_render_as_the_whole_document`, small `LONG` and `LONGEST` values, and
lines that open and close markup. A fix of C40 that joins only rows of the view does not fix this.

### S81-41: C40 covers read mode only

Location: `src/text/markdown/blocks.rs:41`. Every render of markdown goes through `join`: write mode
(`render_live`, `Kept::live`), the chat transcript (`src/core/transcript/lay.rs:103,122`,
`inked` and `count_rows`) and the recaps (`src/core/ui/read.rs:86`).

Severity: low (C40 is known; this is its scope). Requirements: NOTE-1, NOTE-32.

Problem: the probe of S81-40 shows the same break in `render_live` as in `render`. The plan
(C40) says "in read mode", and its default is that "the read view joins a paragraph across its
cuts". In write mode the break also moves while the user types: a key on a line changes its FNV
hash, about one line in 32 picks a cut, so a cut comes or goes at the line of the cursor and the
next 64 to 256 lines flow again. A message of the chat with more than 64 hard-wrapped lines in one
paragraph gets the breaks too.

Suggested fix: make the C40 fix in the render of a block (shared by all callers), not in the read
view. Name write mode, the transcript and the recaps in C40, and test each one.

### S81-42: a paragraph that starts at a heading is never cut

Location: `src/text/markdown/split.rs:67` (`[self.start, i - 1, i]` all plain).

Severity: medium. Requirement: BUDGET-1. The commit says that a paragraph of 10,000 lines stays
within the budget.

Problem: `long` cuts only when the first line of the block is plain, to keep items and quotes
whole. A block that starts at a heading, an item, a quote, a table row or an HTML line, with no
blank line before the paragraph that follows it, is never cut. A heading with its text on the next
line (`## B` and then the text) is a common way to write a note. Release measurements of the
critic (`update`, then `update` and the draw, three rounds):

| Note | PgDn | `i` | `x` | `esc` |
| ---- | ---- | --- | --- | ----- |
| `# A`, blank, 10,000 lines | 0.1-0.5 / 1.1-2.1 ms | 2.8-3.9 / 3.9-5.2 ms | 0.5-0.8 ms | 4.4-4.9 ms |
| `# A`, blank, `## B`, 10,000 lines | 5.5-11 / 12-19 ms | 60-65 / 95-103 ms | 101-108 / 135-142 ms | 16-19 ms |
| `- an item`, 10,000 lines | 6-6.4 ms | 56-65 ms | 95-107 ms | 18 ms |
| `> a quote`, 10,000 lines | 5.4-6.6 ms | 54-62 ms | 92-107 ms | 17-21 ms |
| `## B`, 100,000 lines | 144-163 / 295-330 ms | 2.0-2.2 s | 3.7-3.8 s | 313-359 ms |

A quote line and the plain lines after it are separate logical lines: `join` adds a plain line to a
quote only when it starts with `>`. A heading never joins the line after it. So cuts after those
lines change no logical line. Only an item takes the plain lines after it as its own.

Suggested fix: count the length from the first line of the current logical paragraph, not from the
start of the block. Or let a block start at the first plain line after a heading, a quote, a table
row or an HTML line. Keep the item rule. Add the three shapes to `keys_in_a_long_paragraph_stay_small`.

### S81-43: no test of a difference in the last byte of a block

Location: `src/text/ot_tests.rs:118` (`a_change_at_the_edge_of_a_block_is_the_diff_of_the_chars`),
`src/text/ot_scan.rs:11,22`.

Severity: low (a gap of the tests; the code is right). Requirement: UNDO-2.

Problem: the test of the block edges uses `é` (two bytes) and replaces whole chars at chars 2046 to
2049. Each change also changes the first byte of its char, at an even offset. Two hand mutants pass
the 42 tests of `ot`, the history and undo: `same_start` compares `x[at..at + BLOCK - 1]`, and
`same_end` compares `x[n - kept - BLOCK + 1..n - kept]`. Both give a wrong operation when two texts
differ only in byte 4095 of a block, for example `é` to `è` (`C3 A9` to `C3 A8`) at bytes 4094 and
4095, or an ASCII change at byte 4095. The differential probe of the critic finds the first mutant
at once: the operation does not make the new text. The proptest uses at most 12 chars and never
reaches a block.

Suggested fix: in the block test, change one byte at each offset 4094 to 4098, from the start and
from the end (`é` to `è`, and an ASCII text with a change at byte 4095), and compare with
`char_diff`.

### S81-44: the test of S81-37 does not hold the drop of a running terminal

Location: `src/session/pty_tests.rs` (`the_input_of_a_closed_terminal_goes_with_it`),
`src/session/pty.rs` (`Drop for Cli`).

Severity: low (a gap of the tests; the code is right). Requirement: FAIL-8.

Problem: the test starts three terminals with a waiting paste: `sleep 30` (stopped), `sleep 1`
(ends) and `sleep 3` (dropped), and waits up to 10 s for no input thread. The dropped terminal's
program ends after 3 s, so its output ends and the flag `alive` clears without the drop. Hand
mutant: `Drop for Cli` does not clear `alive`. The test passes. A critic probe of 50 terminals,
among them 10 dropped while `sleep 30` runs and 10 of `sleep 300 & exec true` (a child that keeps
the terminal open after the shell ends), fails under the mutant and passes on b913c022: no
`zendo-pty-*` thread is left.

Suggested fix: the dropped terminal runs `sleep 30` (or `sleep 300 & exec true`), and the wait
ends well before the program.

### S81-45: the master does not block either

Location: `src/session/pty_io.rs:1-4` (module comment), `:26-29` (`start`, the comment `SAFETY`).

Severity: low (the comments; no defect now). Requirement: -.

Problem: `fcntl_dupfd_cloexec` makes a new descriptor of the same open file, and `F_SETFL` sets
`O_NONBLOCK` on that open file. So the master that `portable_pty` keeps does not block either: a
probe read `O_NONBLOCK` in the flags of `master.as_raw_fd()`. The comments speak of "copies of
their own" and "a file of the master whose reads and writes do not block", as if the master kept
its mode. Today nothing breaks: zendo calls only `resize` and `process_group_leader` on the master,
which are ioctls, and the child has the slave. A later `try_clone_reader` or `take_writer` would
get `EAGAIN` and end at once. The `unsafe` block is sound: the borrow lives only in the call, each
copy has its own descriptor and closes it once, and the copies keep the open file alive when the
`Cli` closes the master first.

Suggested fix: say in the comment that the master does not block from the start of the threads.

### S81-46: the test of S81-38 does not hold the order

Location: `src/session/pty_tests.rs`
(`the_answer_to_a_question_of_the_program_comes_after_the_input_before_it`).

Severity: low (a gap of the tests; the code is right). Requirement: -.

Problem: the test writes 4 bytes at 700 ms, and the program asks for the cursor at 2 s. The 4
bytes are in the input buffer of the terminal long before the question, so any answer comes
after them. Hand mutant: the output thread writes the answer to its copy of the master at once
and does not queue it. The test passes, and so do the other tests of `session::pty`. With a
paste that waits in the queue, the mutant puts the answer in the middle of the paste.

Suggested fix: write a paste larger than the buffer of the terminal (85 kB) before the question,
and check that the program reads the whole paste and then the answer.

### S81-47: a wrong test of order in the run of the pairs passes the tests of behavior

Location: `src/text/markdown/change.rs:164-167` (`increasing`), `src/text/markdown/change_tests.rs`.

Severity: low (a gap of the tests; the code is right). Requirement: DOC-19, DOC-24.

Problem: acec49c1 returns the pairs as they are when their new lines grow. Hand mutant: the
check reads the old lines (`w[0].0 < w[1].0`), which always grow, so the search never runs. Of
the whole suite only `the_run_of_pairs_in_order_is_one_pass` fails, and only because the
search of its moved vector then takes no time. With the mutant, `follow_all` of `a, b, x, c` to
`c, a, b, y` gives `x` no line (`None`) in place of `y`: the run holds `c` out of order, the part
after it has an empty range of new lines, and the annotation of the edited line is lost. Before
acec49c1 no test had this shape either, but no branch skipped the search.

Suggested fix: a test of `follow_all` with a moved line and an edited line after the run in order,
for example the case above, `[Some(1), Some(2), Some(3), Some(0)]`.

### S81-48: the test of a closed terminal counts the threads of other tests

Location: `src/session/pty_tests.rs` (`input_threads`, `the_input_of_a_closed_terminal_goes_with_it`).

Severity: low (`cargo nextest` and CI pass; `cargo test` fails). Requirement: - (the rule of
`AGENTS.md` that each test can run in parallel with every other test).

Problem: `input_threads` reads `/proc/self/task`, the threads of the whole process. `cargo test`
runs the tests of a binary as threads of one process: the terminals of
`a_paste_waits_for_a_program_that_does_not_read` and of the answer test have their input threads
during the first count. `cargo test -q --lib session::pty::tests` failed 5 of 5 runs at
`assert_eq!(input_threads(), 3, "the pastes wait")` on 2d2b34d7, and 3 of 3 with the tests of
its parent 315b0d93. The larger paste of S81-46 makes the overlap longer, but it was there
before.

Suggested fix: count only the threads of the terminals of the test (a name with an id of each
terminal, or the `alive` flags of its `Cli`s), or mark the tests of `session::pty` that start a
terminal `#[serial]` with the reason.

### S81-49: the tell of the music output can contradict its state

Location: `src/music/mod.rs` (`Control::report`, `Player::ask`).

Severity: low (a narrow race on macOS; the restart is not reachable now, as the runtime asks
`Ask::Start` once, `terminal_start.rs:61`). Requirement: LOFI-3, ASYNC-1.

Problem: `report` computes `was` from the swap or the compare-exchange, then reads `self.open()`
twice more, for the check and for the tell. When two reports run at once, the read can see the
other report: probe, a fresh `Control` with a callback that keeps the last tell, `report(true)`
and `report(false)` on two threads, 20,000 rounds: once the last tell said `true` while the
status was `FAILED`. On macOS the cpal error callback (`DeviceNotAvailable`) runs on a thread of
CoreAudio while the output thread reports the open stream. The core then shows the music as
playing and chimes into a dead output in place of the bell (LOFI-13). Before 8.5a the poll read
the state again every 250 ms, so it came right. Also, `Ask::Start` builds a new `Control` with
the callback and the old one keeps it: probe, `Start(Test)` twice and then `report(false)` on the
first control: the tells are `[true, true, false]` while the current output is open.

Suggested fix: change the status and tell under one small lock of the control (the tell only
sends, so the lock is short, and the readers of the status stay lock-free); the value of the
atomic operation alone is not enough, as two sends can still pass each other. Give the old control
no callback at a restart (a callback slot that `Start` empties). Test: the restart probe.

### S81-50: `Telemetry::due` does not see a failed write

Location: `src/telemetry/mod.rs` (`due`), `src/telemetry/log.rs` (`settle`, `lost`).

Severity: low (`due` is not used yet). Requirement: TELEM-8, TELEM-11.

Problem: `lost` is true only after `settle` has read the result of the write. `tick` settles
first; `due` does not. Probe: the log folder is a file, one event, `tick` at the interval, 500 ms
later `due()` is `None`; one `tick` more and it is due. When the loop of 8.5 wakes for the log only
at `due`, nothing settles, and the kept events wait for the next event or for the exit.

Suggested fix: `due` gives a time also while a write is open, so the loop wakes to settle it, or
`due` takes `&mut self` and settles without a wait. Test: the probe above.

### S81-51: Enter after a tab indent writes spaces

Location: `src/text/editor/edit.rs:29-33` (`insert_str`), `src/text/editor/fence.rs:49` (`enter`).

Severity: medium (it changes the meaning of a Makefile, and the user sees the same columns).
Requirement: FILES-23. Not brought by 127a9076.

Problem: `enter` takes the indent before the cursor with its tabs and gives it to `insert_str`,
which writes each tab as four spaces. In the real binary (a temporary home with `music = false`),
`code.rs` with the line `\tfn three() {`: `End`, `enter`, `x`, `esc`: the file has
`\tfn three() {` and then `    x`. A recipe of a Makefile must start with a tab.

Suggested fix: `enter` inserts the indent as it is (`insert` of each char, or a raw insert), and
only a typed or pasted tab follows the setting of the editor. Test: Enter at the end of a line
with a tab indent keeps the tab.

### S81-52: the test of C32 names the fence requirement

Location: `src/text/editor/fence_tests.rs` (`enter_in_the_indent_of_code_keeps_the_indent_once`),
`docs/zendo/files/files-code.md` (FILES-23), `docs/zendo/panes/text-input/text-formatting.md`
("In a code block, Enter keeps the indent").

Severity: low (traceability). Requirement: FILES-23, TEXT-7.

Problem: TEXT-7 is the closing fence. The test checks the indent of a new line in a code file and
in a code block of prose. FILES-23 covers the code file but says only "the indent of the line
before it", which does not decide Enter inside the indent; the rule of a code block in prose has
no ID. The fix changes a behavior that no requirement states.

Suggested fix: ask the user for the text of FILES-23 (or a new ID): "the new line gets the indent
before the cursor, and the rest of the line keeps its own"; the test names it.

### S81-53: a program that ignores the hang-up outlives the quit

Location: `src/session/pty.rs` (`Cli::stop`), `src/session/pty_io.rs` (`wait_child`),
`src/session/mod.rs` (`stop_all`).

Severity: medium (an agent that ignores `SIGHUP` keeps working, and can change files, after the
user quit; a shell is not affected). Requirement: SESSIONS-19, TERM-18. Brought by eef82e35.

Problem: `Cli::stop` sends `()` to the waiter thread and returns. The thread calls
`portable_pty`'s `kill`: `SIGHUP`, four looks 50 ms apart, then `SIGKILL`. At the quit, the
runtime exits within a few milliseconds of `StopAll`, so the threads end before the kill. The
master closes at the exit too, but the hang-up of the kernel is the same `SIGHUP`. Probe (a test
binary that runs itself as a child): the child opens a session whose program is `trap '' HUP;
echo $$ > pid; while :; do sleep 0.1; done`, calls `stop_all`, waits 30 ms and calls
`std::process::exit(0)`. One second later, `/proc/<pid>` exists: the program runs on as an
orphan. Before eef82e35, `stop` waited for the kill, and `stop_all` returned with each program
gone. The commit names this as a behavior note.

Suggested fix: keep the stop off the loop, but let the exit wait for it. For example, `stop_all`
at the quit gives the join handles of the waiter threads to the exit, which joins them with one
limit (the grace and 100 ms) beside its other waits. Or the exit sends `SIGKILL` to each program
that is still there after the limit. Test: the probe above, which asserts that the program is gone.

### S81-54: no test reads the state file again at the tenth look

Location: `src/session/teller.rs` (`READ_ANYWAY`, `Teller::hooks`).

Severity: low (test gap; the code works). Requirement: ATTN-1, ASYNC-1. Brought by eef82e35.

Problem: `works` and `waits` have the same size. When a hook writes one over the other within one
tick of the clock of the file system, the `Stamp` does not change, and only the read at each 10th
look sees the new word. Probe with `Sessions::open` and a fake Claude Code script that writes the
hook files: `printf works`, then `touch -r` of the state file into a reference file, `printf
waits` and `touch -r` back, so the size and the time stay. With the code, the end of the turn
comes 0.58 s after the write. Mutant `|| false` in place of the 10th-look read: the end of that
turn never comes (2 ends of 3), and all tests pass (89 of `--lib session`, and the tests
`attention`, `sessions`, `cli_messages`, `lofi`).

Suggested fix: a test with a real terminal and a hook file whose word changes while its size and
its time stay (`File::set_modified` to the old time), and which asserts `Finished` within about
one second.

### S81-55: `Telemetry::due` stays in the past while a write hangs

Location: `src/telemetry/mod.rs` (`Telemetry::due`, `Telemetry::tick`), `src/telemetry/log.rs`
(`Writer::unsettled`).

Severity: low (only while a write of the log takes longer than 15 s, as on a disk that hangs).
Requirement: TELEM-8, ASYNC-1. Brought by 90cdaa97, which keeps the log due while a write is
open.

Problem: `due` gives `sent + EVERY` while `open > 0`. `tick` sends only when events wait or
lines were lost, so it does not move `sent` while a write only runs. Probe: a writer that waits
on a channel; one event; `tick(t0 + EVERY)`; at a virtual `t0 + 40 s`, `due()` is `t0 + 30 s`
before and after `tick`. The loop of bc29fa36 sleeps until `max(due, kept + TIMER_GAP)`, so it
runs `housekeep` every 20 ms until the write ends. If the writer thread panics, `settle` sees the
channel gone, `open` never falls, and the wakes go on until the exit.

Suggested fix: while only an open write keeps the log due, give a time ahead of now, for example
`max(sent + EVERY, now + EVERY)`, or let `tick` move `sent` when it finds the write still open.
Test: the probe above, which asserts that `due` is later than the virtual now.

### S81-56: the reader of the PTY waits for the files of the hooks

Location: `src/session/pty_io.rs` (`read_output`), `src/session/teller.rs` (`Teller::look`,
`Teller::hooks`).

Severity: low (local disks answer in microseconds; 20 terminals cost 0.04 s of CPU in 5 s).
Requirement: ASYNC-7, FAIL-1. Brought by eef82e35.

Problem: after each read and each wait of 100 ms, the output thread calls `Teller::look`, which
runs `stat` on the state file, the messages and the transcript and reads the new lines. ASYNC-7
says that the thread of a PTY only reads and wakes the loop. While the file system of the root
(`.zendo/sessions`) or of `~/.claude` hangs, the output of that terminal is not read: its screen
stops, and the program blocks when the buffer of the PTY is full. The design of 8.5b was approved
with this thread; the specification still says the old rule.

Suggested fix: ask the user. Either amend ASYNC-7 (the thread of a PTY also looks at the files
of its session), or move the looks to a thread of their own per terminal or one for all.

### S81-57: the specs keep the period of the poll

Location: `docs/zendo/attention.md:118` (open question of ATTN-1), `docs/zendo/cli-messages.md:23`.

Severity: low (documentation). Requirement: ATTN-1, CLIMSG-1. Brought by eef82e35.

Problem: the open question says "zendo reads the state of a terminal each 0.25 s, so a command
that ends sooner may not ring", and `cli-messages.md` says "zendo reads the new lines on each
tick". The thread of each terminal now looks at most every 100 ms, and a command shorter than
that may not ring.

Suggested fix: change both texts to the look of the thread of the terminal, at most every
100 ms (reference text only).

### S81-60: the times of the rewritten tests go back

Location: `tests/common/mod.rs` (`ask_slow_when`, `ask_slow_ago`), `tests/activity.rs`
(`a_quiet_turn_shows_the_time_since_the_last_update`), `tests/chat_flows.rs` (`tab_after_pause`),
`tests/key_change.rs:115`, `tests/session_names.rs:353`, `tests/tips.rs:107`.

Severity: low (the tests check the same screens as before, and the mutants tried were killed).
Requirement: ACT-2, CLAUDE-36, MSG-3; S13a step 3 ("real messages at chosen times"). Brought by
f41018df.

Problem: in the program a message has the time at which the loop or the input thread got it, so
the times only go forward. In the rewritten tests they go back:

- `ask_slow_ago` types the question at now and sends the send key at now − 61 s.
- `a_quiet_turn_shows_the_time_since_the_last_update` then sends `Event::Thought` stamped now −
  150 s, before the question. "No news for 2 min" then comes from a news event in the past, not
  from time that passes with no news; ACT-2 says that the next news removes the text.
- `tab_after_pause` sends a tab at now + 2 s; the next `tabs` sends its tabs at now, 2 s before
  it. The run goes on only because `saturating_duration_since` gives 0.
- `key_change`, `session_names` and `tips` send a `Tick` one hour ahead; the keys and the events
  after it come at now, an hour before it.

The model gets states that the program cannot reach. A change of the core that keeps the latest
time (for example `news = max(news, now)`) or compares times strictly fails these tests for a
reason that the program does not have, and ACT-2 "counts up" is not shown by time that passes.

Suggested fix: keep the times of each test going forward. ACT-2: ask at t0 = now − 150 s, check
the screen with `Driver::draw_at` at t0 + 61 s ("1 min") and at t0 + 150 s ("2 min", no message
between), then a `Text` at t0 + 151 s removes it. Tabs: give the tabs after a pause times after
it (`input` with a time). Ticks: give the keys after the tick later times, or move the tick to
the end of the test.

### S81-61: the arrange lines left do not name their step

Location: the 21 lines of `.arrange(` in `tests/`.

Severity: low (tracking; the plan allows lines with a reason at 8.4). Requirement: MODEL-3; the
exit rule of S13a ("`test_arrange` is 0 at 8.4, or each line left names its reason for the
user"). Left by f41018df.

Problem: none of the 21 lines has a comment with its step or its reason. By their content:

- Step 1, the config of a start (5): `telemetry.rs:23`, `responsiveness.rs:22`, `usage.rs:24`
  (`Responsiveness::on`), `keymap_hints.rs:127` (the keymap), `fonts_tip.rs:33` (the font
  folders).
- Step 2, the saved state (12): `agent_env.rs:136,141` (sessions), `float.rs:584`,
  `session_names.rs:212,215,218`, `side_panels.rs:105,106,109,112,113` (widths), `wakes.rs:123`
  (the tree).
- Step 4, the outside world (4): `board.rs:29,222` (the board and its fuse), `lofi.rs:164` (a lost
  output), `float.rs:607` (the music question).

No time of a thing in progress is left: step 3 is complete.

Suggested fix: a short comment at each line or its helper, such as `// S13a step 2: the saved
widths`, when the line stays past 8.4.

### S81-62: the time with no news is cut off while a step runs

Location: `src/core/transcript/lay_after.rs:64-69` (`status`).

Severity: low. Requirement: ACT-2. Found in the real run of the review of bc29fa36; not brought
by it.

Problem: the status line of a turn is the spinner, the step, the seconds and then " · no news for
N min". With a step such as `reading Read src/parser.rs`, the line is wider than the chat pane,
and its end is cut. The real binary with the mock agent stopped (`SIGSTOP`) in a tool step showed
`··· reading Read src/parser.rs · 230 s · no news f` in terminals of 160, 250 and 400 columns; the
pane stayed about 57 columns wide. A long silence comes mostly in a long step: then the user does
not see the minutes. The test of ACT-2 uses `thinking`, which fits.

Suggested fix: shorten the step first (an ellipsis inside the step), so that the seconds and the
minutes stay. Test: a turn with a long step title in a chat pane of the default width.

### S81-63: a late wake at the end of a minute fails the idle test

Location: `src/runtime/terminal_tests.rs` (`an_idle_loop_does_not_wake`).

Severity: low (10 of 10 runs passed beside a full `cargo nextest run`). Requirement: ASYNC-1.
Brought by bc29fa36.

Problem: the test allows one turn for each minute that starts between its read of the clock
(`first`) and its end. The minute of the first frame writes is due at its end. When that minute
ends just before the script reads `TURNS` and the clock, and the wake for its digest comes after
the read (a wake late by d ms under load), the wake counts as a turn, and `minutes` is 0: the test
fails. The chance is about d / 60 s for each run.

Suggested fix: count the minutes from a moment before the window, for example `first` as the
minute of one second before the read.

### S81-70: a job of a terminal that ignores the hang-up outlives the quit

Location: `src/session/stops.rs` (`Sessions::finish`, `Stopped::kill`), `src/session/pty_io.rs`
(`wait_child`).

Severity: low (only a process that ignores `SIGHUP`; a terminal emulator that closes its window
leaves the same processes; the program of a terminal, as Claude Code or a shell, now ends).
Requirement: SESSIONS-19, TERM-18. Brought by 6b81deb9 (the claim; the behavior is older).

Problem: probe in `session/mod_tests.rs`, five terminals, `Sessions::finish` with a limit of 2 s,
then 500 ms:

- bash with `sleep 101 &`: the job ends (bash sends the hang-up on to its jobs).
- bash with `trap '' HUP; sleep 102 &`: the job runs on.
- bash with a foreground python that ignores `SIGHUP`: it runs on.
- bash with `vim -n`: vim ends.
- a script as the program of the terminal, as Claude Code is, whose child in its group ignores
  `SIGHUP`: the script ends, the child runs on.

Each of the five programs ended, and `finish` took 100 ms. The jobs of a shell with job control
are in groups of their own, and the child of the script is in a group whose leader its waiter
reaped. `finish` kills a group only for a program that is not reaped, and `portable_pty`'s `kill`
in the waiter sends `SIGKILL` to the pid alone 200 ms after the hang-up and reaps it. So with more
than 200 ms of the limit left, the kill of the group never runs. The kill cannot reach a process
outside the terminal: the program is a session leader (`setsid`), a pid is killed only while it is
not reaped, and the window between the reap and the store of `reaped` is a few instructions.

Suggested fix: ask the user what the quit stops. (a) As a terminal emulator does: the hang-up, and
the kill of a program that ignores it (today); then the commit text and the plan say so. (b) Each
process of the terminal that the user did not put out of the hang-up: before the stop, the
foreground group of the terminal (`tcgetpgrp` on the master) and the group of the program; at the
end of the limit, `SIGKILL` to each of these groups that still has a member, also when the program
was reaped (a group id is not reused while the group has a member). Default: (b). Test: the probe
above.

### S81-71: the kill of the group is not tested

Location: `src/session/mod_tests.rs` (`the_end_stops_a_program_that_ignores_the_hang_up`),
`src/session/stops.rs` (`Stopped::kill`).

Severity: low (test gap). Requirement: SESSIONS-19. Brought by 6b81deb9.

Problem: hand mutants after a control run of the 60 tests of `--lib session::`. No
`kill_process_group`: all pass. No `kill_process` (the group only): all pass, as the group of the
program has its pid. No wait before the kill: killed by the test. The program of the test is the
shell itself, and its `sleep 0.1` children end by themselves.

Suggested fix: with S81-70, a program whose child in its group ignores the hang-up, and a limit
shorter than the grace of the waiter, so that only the kill of the group ends the child.

### S81-72: the count of renders does not see the view

Location: `tests/document_text.rs` (`the_view_calls_no_renderer`, `blocks_made`),
`src/text/markdown/kept_render.rs` (`Kept::render`), `src/core/ui/read.rs` (`draw_read`).

Severity: low (test gap; the view renders nothing today). Requirement: VIEW-4. Brought by
8f73963a.

Problem: `blocks_made` adds `Writer::renders` and `live_renders`, the counts of the cache of the
document. Only code with `&mut` reaches that cache, and the view gets `&App`, so no change of the
view can move the count: the assertion holds by the types, not by the behavior. The free
functions `markdown::render` and `render_block` stay callable from `src/core/ui`. Hand mutant
after a control run: `draw_read` renders the rows of the head of the note with
`crate::text::markdown::render(&plain(..), w, t, false)` at each draw. All 100 tests of
`document_text`, `view`, `core_source`, `core_update` and `ink_source` pass. A render of the whole
text at each draw fails `read_mode_draws_only_the_window`, not the new test.

Suggested fix: count where the renderer is, for example a counter of the tests in `render_from`
and in the highlight, and assert no call during `draw_alone`; or a source check that `src/core/ui`
names no function that renders markdown, highlights code or makes a diff.

### S81-73: the test of the time in the message passes with the clock

Location: `tests/chat_flows.rs` (`the_time_comes_in_the_message`), `src/core/app/tab_model.rs`
(`TabRun::step`).

Severity: low (test gap). Requirement: MSG-3 (`messages.md` stays `approved`), CLAUDE-36.
Brought by 8f73963a.

Problem: hand mutant after a control run: `step` takes `Instant::now()` in place of `now`. The test
passes. On the clock its three tabs come a few ms apart, so the run goes on, and the third tab goes
from the note to the chat, as the first tab of a new run does there. The test cannot tell a run
that goes on from a new run.

Suggested fix: end the test where the two differ, for example a run that starts in the transcript
(the run keeps `from_transcript`), and check that the mutant fails.

### S81-74: TICKET-2 holds for seven fields, not for each

Location: `src/docs/tree/scan.rs` (`Tree::scanned`), `src/core/shared/latest_tests.rs`
(`a_field_takes_only_the_latest_answer`), `docs/zendo/internals/tickets-and-cancellations.md`.

Severity: low (the tree drops old scans in its own way). Requirement: TICKET-2. Brought by
8f73963a (the status).

Problem: TICKET-2 says "Each field of the model that a command fills shall have the one generic
type of the core that keeps only the result of the latest request". `Latest` holds seven fields
(the preview of find, the link that opens, peek, the notes, the head of the work, the notes of the
writer, the composer). The files of the tree come with `Msg::TreeScanned`, the answer of a scan,
and `Tree::scanned` matches it with its own `pending` and `watched` scans. The acceptance test
asks "and the source code of the core ... each field that the answer of a command fills has the
type `Latest`"; the new test checks `Latest` alone. The spec is now `implemented`.

Suggested fix: move the tree, and each other field that an answer fills, to `Latest`, with the
source check of the acceptance test; or ask the user whether a ticket of a model of its own meets
TICKET-2. Until then the spec goes back to `approved`.

### S81-75: the implemented specs still say "not written yet"

Location: the 10 specs of `docs/zendo/internals` with the status `implemented`,
`docs/zendo/internals/internals.md`.

Severity: low (documentation). Requirement: -. Brought by 8f73963a (the status).

Problem: 30 acceptance tests of these specs say "not written yet", and each is a test function
now (S81-20 named four of them in `frame-and-budget.md`). `the_result_of_a_command_comes_back_as_a_message`
and `a_failed_write_keeps_the_text_as_not_saved` say "scenario test with fake services" and use the
real disk with a folder made read-only. The parent `internals.md` has no requirement and is
`implemented` while `async-io.md`, `core-and-runtime.md`, `messages.md` and `model.md` stay
`approved`. The status changes themselves are allowed: each was `approved` with a date, which
stays, and no `draft` changed.

Suggested fix: drop "not written yet" at the tests that exist and name the kind of each (a
reference edit); keep `internals.md` `approved` until its children are `implemented`, or say why
in its `note`.

### S81-80: the time without news is cut again after 999 s

Location: `src/core/transcript/lay_after.rs` (`filled`, `fit_status`).

Severity: low. Requirement: ACT-2. Brought by f5658675 and b7802096 (the fix of S81-62).

Problem: `filled` keeps `999 s` and ` · no news for 99 min` for the parts that the draw fills. A
turn of 1,000 s or more, or a silence of 100 min or more, is wider, and the row is cut at its end
as in S81-62. Probe in `tests/activity.rs` (`busy_chat`, a long step, `pass`, `draw`):

- 1,230 s at 100 and 160 columns: `·   1230 s · no news for 20 mi`.
- 6,500 s at 160 columns: `··· 6500 s · no news for 108 m`; at 400: `··· reading Read sr… · 6500 s · no news for 108 mi`.
- 230 s at 100 to 400 columns: whole.

A turn of Claude Code often runs longer than 17 min, and a long silence comes mostly in a long
turn.

Suggested fix: keep the room of the real values: lay the row again when the seconds get a digit
(a wake at 1,000 s and 10,000 s, as the `quiet` wake), or keep room for five digits and three
digits of minutes. Test: the probe above at 1,230 s and 6,500 s.

### S81-81: the kill of the foreground group can reach a group that is not of the terminal

Location: `src/session/pty.rs` (`Cli::stop`), `src/session/stops.rs` (`Stopped::kill_foreground`,
`Sessions::finish`), `src/core/app/files.rs:126-140`.

Severity: medium (a `SIGKILL` to a process group of the user outside zendo; it needs the reuse of
a pid, which is rare with `pid_max` 4,194,304 but not bounded in time). Requirement: SESSIONS-19,
TERM-18. Brought by b7802096.

Problem: `Cli::stop` reads the foreground group of the terminal (`tcgetpgrp` on the master) and
keeps the number. `finish` sends `SIGKILL` to that group for each stopped program, whether the
program and the job ended or not; the kill of the program itself is guarded by `reaped`, the kill
of the group by nothing. A group id is free again when the group has no member: in the normal
case, the job ends at the hang-up and its id is free from then on. A process that gets that number
as its pid and leads a group, as each job of a shell on the machine does, gets the kill.

The window is usually the rest of the exit. But `stop_all` also runs at the second quit with
Claude Code sessions running (`TermCmd::StopAll`), and the `Stopped` of each terminal stays in
`Sessions::stopped`. When a write then fails during the exit, zendo stays open (S76-3,
`files.rs`: `app.quit = false`), and the numbers wait until the next exit, which can be hours
later. The group cannot be of another session while it has a member (`tcsetpgrp` and `setpgid`
work only within the session), and `tcgetpgrp` of a terminal whose session leader ended gives 0,
so the read itself is sound; the age of the number is the problem.

Suggested fix: kill the group only while it is still of the terminal: check at the kill that the
group has a member in the session of the program (the session id is the pid of the program, from
`setsid`), for example `getsid` of the members found in `/proc/*/stat` (fields `pgrp` and
`session`), and drop the `Stopped` of a stop that is not followed by the end of the exit. Test: a
foreground job that ends at the hang-up, then a process of another session that leads a group
with the same id (or a fake check), and `finish`: no kill.

### S81-82: a command in the group of the program outlives the quit

Location: `src/session/stops.rs` (`kill_foreground`, `kill`), the plan (C46).

Severity: low (a process that ignores `SIGHUP`). Requirement: SESSIONS-19, TERM-18. Left by
b7802096 (the fifth case of S81-70).

Problem: probe in `session/mod_tests.rs`, three terminals, `finish` with a limit of 2 s, then
500 ms:

- `/bin/sh` (bash) after `set +m`, with a command in the foreground that ignores `SIGHUP`: it
  runs on.
- A program script, as Claude Code is the program of a terminal, with a child that ignores
  `SIGHUP`: the child runs on.
- An interactive bash with the same command in the foreground: it is killed (the fix).

Without job control the command stays in the group of the program, which is the foreground group.
`kill_foreground` skips the group of the program, and `kill` (the pid and the group) runs only for
a program that its waiter did not reap, which kills it 200 ms after the hang-up. C46 in the plan
says that only a background job of a shell, in a group of its own, stays after zendo.

Suggested fix: kill the group of the program at the end of the limit also when the program was
reaped, with the check of S81-81; or say in C46 that the children of the program that ignore the
hang-up stay too. Test: the first two probes.

### S81-83: the count of renders sees the markdown renderer only

Location: `src/core/ui/mod_tests.rs` (`the_view_calls_no_renderer`), `src/text/markdown/split.rs`
(`RENDERS`), `src/text/code.rs` (`render`, `inked`).

Severity: low (test gap; the view renders nothing today). Requirement: VIEW-4. Brought by
b7802096.

Problem: the counter is in `render_from`, through which each render of markdown goes. The other
renderers of the text, the highlighter of code files (`text::code::render`, `highlight::pieces`)
and the diff of a version, have none. Hand mutant after a control run: `draw_read` calls
`crate::text::code::render(&["fn main() {}".into()], "rust", w, t)` at each draw: the test passes.
The markdown mutant of S81-72 fails it.

Suggested fix: count in `code::inked` and in the diff too, and draw a code file and a diff in the
test; or a source check that `src/core/ui` names no renderer.

### S81-84: a time of the caller does not see the time that passed

Location: `src/runtime/driver_steps.rs` (`Driver::now`, `pass`, `input`, `input_at`, `drawn_at`),
`src/runtime/driver.rs` (`send`, `send_at`), `src/runtime/driver_msgs.rs` (`commands_of`),
`tests/common/mod.rs` (`ask_slow`).

Severity: low (test infrastructure; no test does it today). Requirement: MSG-3; S81-60. Brought by
f5658675.

Problem: `pass` moves only `Driver::now`, which `send`, `settle`, `draw`, `step` and `perform_now`
use. `input`, `send_at`, `commands_of` and `drawn_at` take a time of the caller, and `send` after
`input_at` uses `clock::at(read)`; the tests give them `Instant::now()` or `clock::now()`.
`step::update` sets `app.now = at`, so a test that calls `ask_slow` (which calls `input` with
`Instant::now()`) after `pass(61 s)` sends its message 61 s before the one before it, and nothing
says so. The local time of `clock::at` is the clock of the machine, while `now` adds the passed
time.

Suggested fix: let the driver keep the time of its last message and refuse (panic) a message with
an earlier time; give `input_at`, `ask_slow` and the helpers `a.now()` in place of
`Instant::now()`.

### S81-90: the slow updates of a cycle take the record of the cycle

Location: `src/runtime/budget.rs:102-115` (`Budget::limited`), called by `updated` and `viewed`.
New in the fix review of d5e5bdee.

Severity: low. Requirement: BUDGET-3, BUDGET-5; the open question C35 of the plan.

Problem: `limited` lets ten records a second through, of either kind, in the order in which they
come. The `slow_update` records of a cycle come before its `slow_cycle` record. Unit probe at
b7802096: with the default budget, twelve `update` calls of 5 ms each in one cycle of 62 ms give
ten `slow_update` records, and the cycle gives none (`viewed` returns no record). The three slow
updates after it in the same second give none either. So the record that BUDGET-3 asks for, with
the sums by type of BUDGET-5, is the one that the limit drops, while ten single updates of the
same cycle stay. The `dropped` count goes only into the next record that passes. A burst at the end
of a session, or before a long calm time, never writes its count, and `finish` does not write it.

Suggested fix: give `slow_cycle` its own ten records a second, or let it always pass and limit only
`slow_update`. Write the dropped count also at `finish`, or in a record of its own at the end of
the second. Test a cycle with more than ten slow updates.

### S81-100: the kill of the group of the program can reach a group that is not of the terminal

Location: `src/session/stops.rs` (`Stopped::left`, `Stopped::kill`, `Sessions::stop_all`).

Severity: medium (a `SIGKILL` to a process group of the user outside zendo; it needs a reused pid
after an exit that a failed write stopped). Requirement: SESSIONS-19, TERM-18. Brought by
ba21fe80.

Problem: `Stopped::kill` sends `SIGKILL` to the group whose id is the pid of the program, also
after the waiter reaped the program. Within one exit this is sound: the kill comes at most the
exit limit after the stop. But `stop_all` also runs at the second quit (`StopAll`), and when a
write then fails, zendo stays open and the stop waits in `stopped`. At the next exit, `left`
keeps the stop when `test_kill_process_group(pid)` succeeds, and that holds for any group with
that id. When each process of the old session ended, the pid is free. A new process that gets it
and leads a group (each job of a shell, each new terminal tab, each daemon) gets the kill. Probe in
`session/mod_tests.rs`: a `sleep` that `setsid` made the leader of its own session, and a
`Stopped` with its pid, `reaped` set, no master and no foreground. `stop_all` kept the stop, and
`finish` killed the `sleep`. Before ba21fe80, the kill of the pid and of its group ran only while
the program was not reaped, and the pid of a zombie cannot be given again.

Suggested fix: keep the group id only while the pid is held: drop each reaped stop at the
`stop_all` of a later quit (S81-81 suggested this for the stops of a stopped exit), or kill the
group of a reaped program only within the exit of its stop. A check that the group is in the
session of the pid cannot tell a reused pid that leads a new session. Test: the probe above.

### S81-101: the plan names the wrong commands as the ones that survive the quit

Location: the plan (C46, the open item S81-82).

Severity: low (a question to the user). Requirement: SESSIONS-19. Brought by ba21fe80.

Problem: the open item says that "a command that ignores the hang-up in a shell with `set +m`, or
a child of a program script in a group of its own (a tool of Claude Code), survives the quit".
Probe in `session/mod_tests.rs`: an interactive `/bin/sh`, `set +m`, then a command that ignores
`SIGHUP`. The command is in the group of the shell, and `finish` killed it. The second half holds
only for a child in a group of its own. A child that the program keeps in its group is killed now,
also one under `nohup`. Probe: a program script that starts `nohup sh -c '...' &` and execs
`sleep`. The `nohup` child ended at `finish`. A tool of Claude Code that starts a server with
`nohup cmd &` and no group of its own is such a child, and it survived the quit before
ba21fe80.

Suggested fix: say in C46 what the quit kills now: each process in the group of the program and
in the foreground group of the terminal, `nohup` or not. Only a job in a group of its own stays.
Ask the user about the `nohup` child of a tool.

### S81-102: the time without news is cut again after an hour with no message

Location: `src/core/transcript/lay_after.rs` (`GROWTH`, `filled`, `fit_status`).

Severity: low (the look of a turn that runs for hours). Requirement: ACT-2. Brought by ba21fe80.

Problem: the row of the status keeps room for the numbers that it will show one hour after its
lay. A message or a wake lays it again. The frames of the spinner come with no message. After the
quiet wake no timer comes. Probe in `tests/activity.rs`: a long step, `pass(61 s)`, a draw, then
`draw_alone` at later times. 4,061 s, 6,062 s and 7,322 s show whole. At 10,161 s the end is cut:
`10161 s · no news for 169 mi`.

Suggested fix: a wake when the digits of the seconds or of the minutes run out, for example
`GROWTH` after the last lay while the turn runs. Test: the probe above.

### S81-103: four reasons of the answers with no ticket do not hold

Location: `tests/core_update.rs` (`each_answer_of_the_runtime_has_a_ticket_or_a_reason`,
`ticketed_messages`), `src/core/app/cmd.rs` (`in_order`), `src/core/app/files_tree.rs`
(`mark_changed`).

Severity: low (stale marks of the tree until the next scan; the list can hide a missing ticket).
Requirement: TICKET-1, TICKET-2. Brought by ba21fe80.

Problem:

- `FilesMarked` and `FindMeta` have the reason "a whole state that the next one replaces, in the
  order of the lane". `in_order` is false for `HashFiles` and `FindMeta`, so the executor runs each
  of them on a thread of its own. Two `HashFiles` that `TreeOut::Changed` asks for can answer in
  the other order. `mark_changed` then sets the older set of marks. `FindMeta` extends a cache of
  titles; it does not replace a state.
- `WasRead` has the reason "asked once". `Why::Peek` and `Why::DeltaHead` carry tickets.
  `ticketed_messages` finds only a field named `ticket` of the variant, so it does not see them.
  The reason hides the tickets that are there.
- `DeltaTold` has the reason "keyed", but `delta_told` puts each answer into the composer and
  matches no key.

Suggested fix: give `HashFiles` a ticket or the lane, and correct the other reasons. Let
`ticketed_messages` also find a ticket inside a field of the variant.

### S81-104: the session check of the foreground group has no test

Location: `src/session/stops.rs` (`Stopped::foreground`), `src/session/mod_tests.rs`.

Severity: low (test gap). Requirement: SESSIONS-19. Brought by ba21fe80.

Problem: hand mutant after a control run: `ours = true` in place of the check with `getsid`. All 63
tests of `--lib session::` pass. A probe that stores the group of a `sleep` in another session as
the foreground of a stop fails: `finish` kills the `sleep`, with the copy of the master and
without it. With the check, the `sleep` stays.

Suggested fix: the probe as a test: a group of another session as the foreground of the stop, and
`finish`, with no kill.

### S81-110: no test holds that the group of the program stays

Location: `src/session/mod_tests.rs` (`a_nohup_child_of_the_program_survives_the_end`),
`src/session/stops.rs` (`Stopped::kill`). New in the fix review of a61b4f9c.

Severity: low (test gap). Requirement: SESSIONS-19; C46 of the plan.

Problem: C46 says that the end does not kill the group of the program, so a `nohup` child of a
tool stays. Hand mutant: `kill` sends `SIGKILL` to the group of the pid again, before the kill of
the program. All 65 tests of `--lib session::` pass. In `a_nohup_child_of_the_program_survives_the_end`
the program ends at the hang-up, so `finish` drops its stop with `left` and never calls `kill`.
The two tests with a `stranger` process have a reaped stop too. Probe: a program script that starts
`nohup sleep 1000 &`, writes the pid, sets `trap '' HUP` and execs `sleep 1000`; then
`finish(Instant::now())`, so the stop is not reaped at the kill. With the code of a61b4f9c the
`nohup` child stays; with the mutant it is killed.

Suggested fix: the probe as a test, or a second case in
`a_nohup_child_of_the_program_survives_the_end` with a program that ignores the hang-up and an end
with no wait.

### S81-120: the check of the answers with no ticket reads six files of the runtime

Location: `tests/core_update.rs` (`answers_of_the_runtime`,
`each_answer_of_the_runtime_has_a_ticket_or_a_reason`). New in the fix review of 3f9d860f.

Severity: low (test gap; each missed answer is an event or a one-time answer today).
Requirement: TICKET-1.

Problem: `answers_of_the_runtime` reads `perform.rs`, `perform_files.rs`, `perform_backup.rs`,
`guard.rs`, `writer.rs` and `services.rs`. A probe that reads each file of `src/runtime` that is
not a test finds seven more messages that the runtime sends to the core and that are not inputs of
the terminal: `QuestionNotSent` (`executor.rs`, the answer of a held question), `ScreenText`
(`pointer.rs`, the answer of `Cmd::ReadScreen`), `UpdateFound` and `SyncLabel`
(`terminal_start.rs`), and `Procs`, `WatchFailed` and `BoardStirred` (`sources.rs`). None carries
a ticket, none is in the list of reasons, and the check passes. A new answer with no ticket that
one of these files sends passes it too.

Suggested fix: read each file of `src/runtime` that is not a test, and name the inputs of the
terminal and of the driver (`Key`, `Tick`, `Frame` and the like) as a group of their own; or name
the files that send no answer, so that a new file is checked by default.

### S81-121: the view renders the recap of a note

Location: `src/core/ui/read.rs:86`.

Severity: low (a render in a draw; the recap is short). Requirement: VIEW-4. Found in the fix of
S81-83.

Problem: the view keeps a memo of the recap, and fills it with `markdown::inked` on a miss. A draw
after a change of the recap or of the width renders markdown. The source check
`the_view_names_no_renderer` names this as its one exception.

Suggested fix: render the recap in a command into the cache of the view, as the other renderers do,
and drop the exception of the source check.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S81-1 | 9710ffce: `Shared` (one lock and a flag) between the writer and the way back; `give_back(500 ms)` in the panic hook and in the drop of `Restore`; the writer checks the flag before each frame and each block of bytes, and forgets its terminal; `Writer::end` does not join during a panic; tests `a_terminal_given_back_gets_no_frame`, `a_panic_does_not_wait_for_a_terminal_that_blocks`, `no_frame_comes_after_the_terminal_went_back` | a critic with a new context that did not write the fix | rejected | Fix review of 9710ffce: rejected. The frame that waits no longer comes after the restore, and the join at a panic is gone. A frame in flight still lands on the shell. The flag is read once for each frame, and a terminal that blocks blocks inside the write of `std::io::Stdout`, which holds the lock of stdout. Probe: a build that panics on F12, a relay pty in tmux that stops reading, a note of 3,000 lines, 30 page-downs. Then `zendo-frames` waits in the tty write (`wait_woken`), and F12 makes the loop panic. After 2.5 s, gdb shows the hook on the thread of the loop in `Mutex::lock_contended` under `Stdout::write_all`, and the writer in `write()` under `BufWriter<StdoutRaw>::flush_buf`. The 500 ms wait ended, but the restore waits for the terminal without a limit. After the unblock, the sequences of `terminal_off` went out between the cells of the frame (`ESC[?1000l` and the frame's blanks, then `ESC[?1004l`). Then came `ESC[?1049l` and the panic text. After them, 1,267 bytes of the frame (rows 55 to 58 of the note, the colors, `ESC[?25h`, `ESC[55;63H`) landed on the shell screen below the panic text. The capture of the pane shows the note text there. `execute!` writes each command with its own lock of stdout, so a part of a frame can also land inside one sequence and leave a mode on. With a terminal that reads, the same panic is clean. Mutants: M1 (the hook without `give_back`) fails `no_frame_comes_after_the_terminal_went_back`; M2 (`hold` ignores the flag) fails it and `a_terminal_given_back_gets_no_frame`; M3 (`end` joins during a panic) fails `a_panic_does_not_wait_for_a_terminal_that_blocks`. Remedy: the writer writes the terminal through a writer of its own, not `std::io::Stdout`. Each write call takes the shared lock and checks the flag, so the restore waits for one write call at most and no byte goes after the flag. The restore writes its sequences in one write. The open default (500 ms, then the terminal is left to its thread with no further output) is not what the code does: the restore waits for the terminal, and the output of the thread goes on. S81-10 covers the test. |
| S81-3 | 9710ffce: tests `the_terminal_gets_the_cells_and_the_cursor_of_each_frame` (a recorder backend: cells, cursor, size check, difference, order of frame and bytes), `an_action_gets_the_time_to_its_frame` (stats on, `wait_ms` in the log), `a_writer_that_stops_ends_the_loop_within_the_limit` | a critic with a new context that did not write the fix | accepted | Fix review of 9710ffce: accepted. Control run of the related tests (`runtime::frames`, `runtime::terminal::tests`, `runtime::exit`, `program_terminal`, `responsiveness`): 44 passed. The six survivors of the review are killed. M4 (a frame of any size) is killed by two frame tests, and M5 (no cursor) by the cells test. M6 (`terminal.clear()` before each draw) is killed by 5 tests. M7 (the bytes before the frame) is killed in 4 of 4 runs by `no_frame_comes_after_the_terminal_went_back`, and in 3 of 4 runs by the cells test, which needs the frame and the bell in one take. M8 (`written` sends no `Msg::Drawn`) fails `an_action_gets_the_time_to_its_frame`, and M9 (`draw` with no `gone()` check) fails `a_writer_that_stops_ends_the_loop_within_the_limit`. |
| E3, E9, Q2 (tea-stage7-part6) | 9710ffce: `run_on` runs the loop on any backend and writer; tests `a_quit_of_the_loop_ends_within_one_limit` (a write that never ends, a shell in the model so that the quit calls the exit twice) and `a_writer_that_stops_ends_the_loop_within_the_limit` replace `the_loop_draws_and_leaves_through_the_exit`, which read the source | a critic with a new context that did not write the fix | accepted | Fix review of 9710ffce: accepted. The tests run the loop. E9 (`draw(..)?` with no `way_out`) fails `a_writer_that_stops_ends_the_loop_within_the_limit` (`given_up` stays empty). Q2 (a new deadline at each turn) fails `a_quit_of_the_loop_ends_within_one_limit`. Q2c (`&mut exit_deadline.take()` in the call of `leaves`), which survived the test that read the source, fails it too. |
| S81-9 | - | - | - | New in the fix review of 9710ffce. |
| S81-10 | - | - | - | New in the fix review of 9710ffce. |
| S81-11 | - | - | - | New in the fix review of 9710ffce. |
| S81-12 | - | - | - | New in the fix review of 9710ffce. |
| S81-1 | c6ad4070: `runtime::tty`: the writer opens the terminal of stdout again by its name (`ttyname`) with `O_NONBLOCK`, each write call takes the shared lock and fails once the terminal went back, `WouldBlock` waits 5 ms outside the lock; `Hold::EachWrite` for the Tty, `Hold::EachFrame` for the fallback to stdout; the way back in one write with CAN first | a critic with a new context that did not write the fix | accepted | Fix review of c6ad4070: accepted. Probe build with a panic on F12, relay pty in tmux that stops reading, 200 by 60, a note of 3,000 lines, 30 page-downs: `zendo-frames` sleeps in `hrtimer_nanosleep` and takes 1 tick of CPU in 2 s (about 0.5 %). The hook waits only for the terminal to take the way back (`wait_woken` on stdout, the default). After the unblock, the frame is cut at a cell, then come CAN, the modes off, `ESC[?25h`, one `ESC[?1049l`, and only the panic text. tmux then shows the cursor, no alternate screen and no mouse mode. The open file of the writer has the flags `O_WRONLY \| O_NONBLOCK \| O_CLOEXEC`; fds 0, 1 and 2 of zendo and of the shell keep `O_RDWR` only, also after the exit. Under `script` the writer opens the pty of `script`, the same as stdout. Start-up bytes go to stdout before the writer starts, and the normal way back comes after the writer ended or was refused, so the two open files do not reorder bytes. CAN comes while the alternate screen is still on, so a terminal that shows a glyph for it shows it on the screen that the way back leaves; tmux shows nothing. Mutants: `hold` that ignores the flag fails 3 tests; no CAN and no show of the cursor fail the program test. Survivors: always the fallback (S81-14) and the lock held during the 5 ms sleep (the way back waits 5 ms more, no defect). The defaults (stdout fallback; the way back may block on a terminal that never reads) are not decided by the user: S81-15. |
| S81-2 | be76a21c: the core counts `Msg::Frame`; each frame carries the count (`Frame.shows`, `Written.shows`); `Msg::Drawn { frame }`; `Writes::drawn` sends once for each newer count; `Responsiveness::framed` marks the runs whose work ended; `drawn(at, frame)` ends the runs not newer than the frame | a critic with a new context that did not write the fix | accepted | Fix review of be76a21c: accepted. Probe with stats on and a relay that reads 64 bytes each 20 ms, 30 page-downs 200 ms apart: the keys read during the write of frame 17 (2.70 to 3.40 s) end at the write of frame 22 (4.03 s), not of frame 17. The keys during frame 28 end at frame 44, and the key at 4.061 s, after frame 28 started, ends at frame 44 too. With a terminal that reads, the times equal those of the build of 9710ffce (`write` 231 against 233 ms, `down` 56 against 56 ms, debug build). Mutants: `drawn` that ignores the number fails 2 tests, and a `Drawn` for each write (`>=`) fails `a_write_tells_the_core_once_of_each_newer_frame`. The wiring of the count into `draw` is not tested: S81-13. |
| S81-4 | be76a21c: `write` returns `Drew::Skipped` for a frame of an old size; no `Written` for it | a critic with a new context that did not write the fix | accepted | Fix review of be76a21c: accepted. A mutant that reports a skipped frame fails `the_terminal_gets_the_cells_and_the_cursor_of_each_frame` and `a_terminal_that_fails_ends_the_writer`. A resize during a block gave a screen equal to a full redraw after the unblock. |
| S81-5 | be76a21c: an IO error other than `Interrupted` or `WouldBlock` ends the writer, `gone()`, and the way out | a critic with a new context that did not write the fix | accepted | Fix review of be76a21c: accepted. A mutant whose writer goes on after `Drew::Failed` fails `a_terminal_that_fails_ends_the_writer`. With S81-12 the loop hears the end with no key. |
| S81-6 | be76a21c: `Screen::finish` in the quit, within min(500 ms, rest of the limit), before `executor.finish`; a write that still runs is a `slow_frame_write` with `ended: false`; the thread is left running | a critic with a new context that did not write the fix | accepted | Fix review of be76a21c: accepted. No `finish` and a `finish` of 30 s both fail `the_last_slow_write_is_in_the_telemetry`. Real quit while the terminal blocks, after an edit: the note is saved, zendo waits only to write the way back, and after the unblock nothing comes after `ESC[?1049l`. A normal quit writes the last frame, `ESC[?25h`, then the way back. The given-up flash after `finish` is not drawn (default): it is printed after the way back. |
| S81-7 | be76a21c: `Writes::built` keeps the built frames by number (a replaced frame leaves), `shown()` is set from the written number | a critic with a new context that did not write the fix | accepted | Fix review of be76a21c: accepted. `built` that keeps a replaced frame fails `the_mouse_reads_the_frame_that_the_terminal_shows`. The queue holds the frame in the write, the one in the slot, and frames skipped for their size until the next write. Real run: a resize from 200 by 60 to 150 by 45, then a drag on row 7, columns 50 to 70: OSC 52 carried `he screen here and th`, the text of that place in the capture of the pane. |
| S81-8 | be76a21c: the doc comment back above `set_telemetry` | a critic with a new context that did not write the fix | accepted | Fix review of be76a21c: accepted. |
| S81-9 | c6ad4070: `terminal_off` writes CAN, the modes off, the shape and color of the cursor and `ESC[?25h` in one write; a writer that ends after the way back forgets its terminal | a critic with a new context that did not write the fix | accepted | Fix review of c6ad4070: accepted. The probes above show the cursor after a panic, a quit and a quit while blocked. A writer that does not forget its terminal fails `the_end_of_a_writer_whose_terminal_went_back_writes_nothing`. |
| S81-10 | c6ad4070: the pty of `program_terminal` stops reading for 1.5 s; the test checks that only the failure comes after `ESC[?1049l` (no ESC, no BEL) and that the way back has CAN, the modes off and `ESC[?25h` | a critic with a new context that did not write the fix | accepted | Fix review of c6ad4070: accepted. The test blocks the terminal, and the bell in flight now fails it. No CAN or no show of the cursor fails it. The fallback to stdout passes it (S81-14). |
| S81-11 | c6ad4070: the doc comment back above `arm` | a critic with a new context that did not write the fix | accepted | Fix review of c6ad4070: accepted. |
| S81-12 | c6ad4070: the end of the writer drops the sender of its reports; the loop draws when the channel closes, and the draw takes the way out | a critic with a new context that did not write the fix | accepted | Fix review of c6ad4070: accepted. A mutant that waits forever on the closed channel fails `the_end_of_the_writer_wakes_the_loop` and `a_writer_that_stops_ends_the_loop_within_the_limit`. The closed channel does not make the loop spin: the next draw returns the error. |
| S81-13 | - | - | - | New in the fix review of be76a21c. |
| S81-14 | - | - | - | New in the fix review of c6ad4070. |
| S81-15 | - | - | - | New in the fix review of c6ad4070. |
| S81-16 | - | - | - | New in the review of e7b34751. |
| S81-17 | - | - | - | New in the review of e7b34751. |
| S81-18 | - | - | - | New in the review of e7b34751. |
| S81-19 | - | - | - | New in the review of e7b34751. |
| S81-20 | - | - | - | New in the review of e7b34751. |
| S81-30 | - | - | - | New in the review of c61aec62. |
| S81-31 | - | - | - | New in the review of c61aec62. |
| S81-32 | - | - | - | New in the review of c61aec62. |
| S81-33 | - | - | - | New in the review of c61aec62. |
| S81-34 | - | - | - | New in the review of c61aec62. |
| S81-13 | f680cf15: test `the_frame_shows_the_frame_message_of_its_draw`: two draws after messages, and the `shows` of each write equals `count::frames` after the draw | a critic with a new context that did not write the fix | accepted | Fix review of f680cf15: accepted. The mutant of the review (`count::frames(app).saturating_sub(1)` in `draw`) fails the new test, and only it, of 246 related tests. The test runs `draw` itself, so the wiring of the count into the frame is held. |
| S81-14 | f680cf15: `Out::blocks()`; the `tty` mode of `zendo-mock-panic` prints the hold of the writer and whether its output and stdout block; test `program_terminal::the_writer_writes_through_a_terminal_of_its_own` expects `writer: EachWrite, its output blocks: false, stdout blocks: true` on a pty | a critic with a new context that did not write the fix | accepted | Fix review of f680cf15: accepted. K2 (`writer_terminal` always takes the fallback, the mutant of the review) and K3 (the terminal opened again with no `O_NONBLOCK`) fail the new test. The two flags tell that the writer has an open file of its own: stdout has no `O_NONBLOCK`, the output of the writer has it. The test does not tie the terminal of the frames to that output: S81-35. |
| S81-15 | f680cf15: draft ADR 0033, the writer of the frames has a terminal of its own, with the three options, the decision, two open questions (the fallback to stdout, a terminal that never reads) and their defaults | a critic with a new context that did not write the fix | accepted | Fix review of f680cf15: accepted. 913 words after the front matter. `status: "draft"` with no `approved`, a `note` and `sources`, as ADR 0032. The sections are those of `docs/guides/templates/adr-template.md`, and the proposal is apart from an accepted decision. No "Decision record" section, no AI attribution, no link into `.agents`. The claims are true to the code of c6ad4070 and f680cf15, but the limit of the wait of the way back is not named: S81-36. |
| S81-35 | - | - | - | New in the fix review of f680cf15. |
| S81-36 | - | - | - | New in the fix review of f680cf15. |
| S81-30 | b9199584: the frame of each key within 100 ms | a critic with a new context that did not write the fix | accepted | Fix review of b9199584: accepted. The mutant of the review, a sleep on the loop before `OpenDocument`, now fails the test at 300 ms (B1) and at 150 ms (B1b). 20 runs beside full `cargo nextest run`s (load average about 50): all passed; in 10 of them the frame of a key came at most 15.7 ms after the key, so the window keeps about 6 times the worst time seen. |
| S81-31 | b9199584: test-only hooks `Executor::slow_services`, `Sources::set_look` and `Services.walk`; `grep::Worker::start` takes a `grep::Walk`; the look and the walk of the test answer after 5 s | a critic with a new context that did not write the fix | accepted | Fix review of b9199584: accepted. Mutant B2 (the look runs on the loop before its thread) fails the test and `a_look_of_the_core_that_panics_tells_its_failure`; B3 (the walk of the find panel runs on the loop) fails the test. The hooks are fields of one executor (`Sources.look`, `Services.walk`), set by a `#[cfg(test)]` method: no global state, so tests in parallel do not see them. The program keeps `disk::look` and `grep::walk`. The gap of the plan (the real `grep::walk` on the loop passes on the empty root of the test) is accepted. The doc comment of `look_now` moved: S81-39. |
| S81-32 | b9199584: `Odd::flush` keeps the cursor; `j` waits for a frame whose cursor row is one lower than in the last frame before the key | a critic with a new context that did not write the fix | accepted | Fix review of b9199584: accepted. Mutant B4 (`update` drops the key `j`) fails the test. The check needs a shown cursor in the frame before the key, so a hidden cursor fails the test and does not pass it. The keys come 200 ms apart, so no frame of the next key is in the window. |
| S81-33 | 077ad2fa: `write_loop`, a `zendo-pty-input` thread with an unbounded queue for each terminal; `Cli::write` and the answers of `read_loop` only queue; test `a_paste_waits_for_a_program_that_does_not_read` | a critic with a new context that did not write the fix | accepted | Fix review of 077ad2fa: accepted, with S81-37 and S81-38. Mutant A1 (a channel with no room, so the second write waits for the first) fails the new test; A3 (the thread writes only the first block) fails 17 tests. Probes (removed): the answer to `ESC[6n` comes after the paste that was sent before the question, as from a real terminal, and the reader no longer waits for the lock of the writer, which before could stop the output of a program that echoes the paste. A ctrl-c after a paste of 85 kB into `sleep 30` did not end it within 3 s (20 ms with no paste): the byte waits behind the paste. Before, the loop itself waited in that write, and a terminal emulator queues its input the same way, so this is no regression. 50 MB queued for a program that never reads took 64 MB and 32 ms: the open default C39. Opened and closed 50 shells: no thread left. A terminal closed while its input waits leaks its thread: S81-37. The quit has no join, so a full queue does not hold zendo. |
| S81-34 | b9199584: three times the budget in debug builds (24 ms) | a critic with a new context that did not write the fix | accepted | Fix review of b9199584: accepted. Mutant B5 (30 ms in each `update` of a key) fails the test. In 10 runs beside a full `cargo nextest run` (load average about 50) the key cycles were 14.5 ms at most, so 24 ms keeps a margin of 1.6 times; a much more loaded CI machine could come near it. |
| S81-35 | 3843055c: the `tty` mode of `zendo-mock-panic` prints `its frames block`, read through `terminal.backend().writer().get_ref()`; ratatui feature `unstable-backend-writer` | a critic with a new context that did not write the fix | accepted | Fix review of 3843055c: accepted. K4 (the terminal of the frames on `Out::Stdout`) now fails `the_writer_writes_through_a_terminal_of_its_own` and `no_frame_comes_after_the_terminal_went_back`. K5 (the frames on a second open of the terminal, not on `out`) survives; it has the same flags and the same lock, so it is no defect. The feature only adds the `writer` accessors of the backends (`ratatui-crossterm`, and weak `?/` features of termion and termina); `cargo tree -i termion` finds nothing, so the release build has no new crate, and only the mock uses the accessor. The new `Cargo.lock` entries (termion, ratatui-termion, numtoa) are not built. |
| S81-36 | 3843055c: ADR 0033 names the wait of at most 500 ms and the write without the lock, in the Decision and in open question 1 | a critic with a new context that did not write the fix | accepted | Fix review of 3843055c: accepted. True to `give_back` in `src/runtime/tty.rs:30-41` (`try_lock` each 5 ms until 500 ms, then none) and to `WRITE_IN_FLIGHT` in `terminal_panic.rs:23`. 971 words after the front matter; the status stays `draft`. |
| S81-37 | - | - | - | New in the fix review of 077ad2fa. |
| S81-38 | - | - | - | New in the fix review of 077ad2fa. |
| S81-39 | - | - | - | New in the fix review of b9199584. |
| C31 (the diff of a save) | 93ce7e79: `Op::diff` compares the bytes by blocks of 4 KB (`ot_scan.rs`), then byte by byte, and moves back to a char start; a proptest against the char diff, a block-edge test, a time test on 100,000 lines | a critic with a new context that did not write the fix | accepted, concern measured | Review of 93ce7e79: accepted. The prefix moved back to a start of a char in both texts has as many chars as the old char prefix: below the first different byte both texts have the same char starts. The same holds for the suffix, and its limit in bytes keeps it after the prefix in both texts, as the limit in chars did. A differential probe against the code of the parent: 4,000,000 cases, no difference, and each operation makes the new text. The cases cover empty texts, one empty text, the same text, changes at offset 0, at the end and at 4 KB edges from both ends, chars of 1 to 4 bytes with the same first or last bytes, CRLF, U+0000, U+10FFFF, ZWJ and combining marks, and repeated units. The operation counts chars, as before, so its callers do not change. Release: `esc` on 100,000 lines of code 45-47 ms (update 44.8-45.5 ms), `i` 16.5-21.8 ms; on a paragraph of 100,000 lines `esc` 47.7-55.6 ms. C31 stays over BUDGET-1 with its default (code up to about 20,000 lines). The test gap is S81-43. |
| C31b (a long paragraph) | 42c70ea7: `Splits::long` cuts a paragraph of more than 64 lines at a line that its FNV hash picks, at most every 256 lines; `join` does not join a line where a block starts | a critic with a new context that did not write the fix | accepted, with S81-40 to S81-42 | Review of 42c70ea7: accepted for speed in the shape that it covers, and for the consistency of the model. Release, a paragraph after a blank line: 10,000 lines PgDn 1.1-2.1 ms, `i` 3.9-5.2 ms, `x` 1.5-2.0 ms (update and draw); 100,000 lines PgDn 1.7-2.7 ms, `i` 23.7-33 ms, `x` 1.8-2.9 ms. With `LONG` 2, `LONGEST` 4 and one line in two picked, the properties `the_blocks_render_as_the_whole_document`, `write_mode_by_blocks_is_write_mode_of_the_whole`, `the_kept_blocks_follow_each_edit` and `an_edit_with_a_limit_keeps_the_rest` pass for 7 seeds. In one run of the 243 tests of the markdown, the editor and the kept blocks, the annotations among them, only four fail: they expect the real sizes of the blocks. So the model after each edit, with a limit, with annotations and after a scroll, is the parse of the whole text (DOC-15 to DOC-18). The cut looks back only to the start of its block, so a walk from a block start finds the blocks of the whole text. A line of identical content never picks, so its paragraph is cut every 256 lines; when such a paragraph moves, the walk stops at the limit and keeps the old blocks by content. The renderer reads no setext heading, link definition or footnote, so a cut does not change one; a rule, a fence, a table row, an HTML line and an empty line are never on either side of a cut, and a line after a hard break was not joined before either. Markup across a cut: S81-40. Scope of C40: S81-41. Blocks that are never cut: S81-42. |
| S81-40 | - | - | - | New in the review of 42c70ea7. |
| S81-41 | - | - | - | New in the review of 42c70ea7. |
| S81-42 | - | - | - | New in the review of 42c70ea7. |
| S81-43 | - | - | - | New in the review of 93ce7e79. |
| S81-37 | b913c022: `src/session/pty_io.rs`, the input and output threads on non-blocking copies of the master, `poll` at most 100 ms, a shared flag `alive` that the end of the output and `Drop for Cli` clear; test `the_input_of_a_closed_terminal_goes_with_it` | a critic with a new context that did not write the fix | accepted, with S81-44 and S81-45 | Fix review of b913c022: accepted. Probes on real terminals (removed): 85,001 bytes of all byte values in one write of 60 kB, a ctrl-c byte and 250 writes of 100 bytes into `stty raw -echo; sleep 2; head -c`: the file is equal byte for byte, so the partial writes and `EAGAIN` resume with no byte lost or doubled. 1,000,000 bytes and `END-MARK`, then the program ends: 1,000,010 bytes read (with `\r\n`) and the mark on the screen, 5 of 5 rounds. CPU over 5 s of an idle terminal and of one with 200 kB that its program does not read: 0 ticks for the four threads. Echo of 60 keys into `cat`: median 65 µs, at most 245 µs from the write to the output (the `poll` wakes on the byte). 50 terminals in five shapes (stopped, ended by themselves, dropped while running, a background child that keeps the slave, `exec cat` stopped): no `zendo-pty-*` thread after them, the descriptors back to the count before. A terminal whose program ended while its `Cli` lives: no thread after 1.5 s. Mutant: no `alive.store` in `Drop` keeps threads in the probe, but not in the test: S81-44. The master itself does not block now: S81-45. |
| S81-38 | b913c022: test `the_answer_to_a_question_of_the_program_comes_after_the_input_before_it` | a critic with a new context that did not write the fix | accepted, with S81-46 | Fix review of b913c022: accepted for the answer itself: a `read_output` that drops the answers fails the test (the program never gets 10 bytes). The order with input that waits in the queue is not held: S81-46. |
| S81-39 | b913c022: the doc comment of `look_now` back on `look_now` | a critic with a new context that did not write the fix | accepted | Fix review of b913c022: accepted; `set_look` and `look_now` each have their own comment. |
| S81-40 | 901af552: the cut of a long paragraph reverted; `src/text/markdown/` equal to 93ce7e79, `tests/long_paragraph.rs` removed | a critic with a new context that did not write the fix | accepted | Fix review of 901af552: accepted. `git diff 93ce7e79 901af552 -- src/text/markdown/` is empty; no caller of the cut is left (`Splits::long` and its constants are gone, the build and clippy are clean). With no cut, markup cannot span one. |
| S81-41 | 901af552: the revert | a critic with a new context that did not write the fix | accepted | Fix review of 901af552: accepted; no cut, so no break in any view. C40 is marked replaced by C41 in the plan. |
| S81-42 | 901af552: the revert; the cost of a paragraph of thousands of lines is the open item C41 of the plan, default "accept until a user writes such notes" | a critic with a new context that did not write the fix | accepted, cost open in C41 | Fix review of 901af552: accepted as a decision of the plan: the slow shape of S81-42 is now the slow shape of every long paragraph, as before 42c70ea7, and C41 records the numbers and the design. It stays over BUDGET-1 until C41 is done. |
| S81-43 | 901af552: test `a_change_of_one_byte_at_the_edge_of_a_block_is_the_diff_of_the_chars` (one byte at 4094 to 4098 from the start and from the end, and `é` to `è` at the last byte of the first block and near the end) | a critic with a new context that did not write the fix | accepted | Fix review of 901af552: accepted. Both hand mutants of S81-43 (`same_start` compares `x[at..at + BLOCK - 1]`; `same_end` compares `x[n - kept - BLOCK + 1..n - kept]`) fail the new test; the older block test passes under both, as before. |
| S81-44 | - | - | - | New in the fix review of b913c022. |
| S81-45 | - | - | - | New in the fix review of b913c022. |
| S81-46 | - | - | - | New in the fix review of b913c022. |
| C34 (the run of the pairs) | acec49c1: `increasing` returns the pairs as they are when their new lines grow strictly, else searches the longest run; test `the_run_of_pairs_in_order_is_one_pass` (the pass at least 4 times faster than the search, side by side) | a critic with a new context that did not write the fix | accepted, with S81-47 | Review of acec49c1: accepted. `pairs` sorts by the old line and keeps a text only when each side has it once, so the new lines of the pairs are distinct. When they grow strictly, the search pushes each pair at the end of `tails`, with the pair before it as `before`, and gives all pairs in order: the result of the pass. An empty list and one pair give the input both ways; equal new lines (which `pairs` cannot give) go to the search, as the check is strict; a text twice on the old side is no pair (`Seen::More`). Differential probe against a copy of the search: 400,000 random lists (new lines that grow with equal old lines, any pairs with ties, permutations as `pairs` gives them; 205,856 took the pass) and 20,000 random edits with moves, deletes, inserts and repeated lines through `pairs` and `follow_all`: no difference. As `increasing` returns the same for every input, `follow_all` and the kept notes do not change; the DOC-19 to DOC-24 tests pass. Nit: in the test, `moved.swap(0, 1)` and `sort_unstable` undo each other; the move is `moved[0].1 = 300_000`. A wrong check of the order passes all tests of behavior: S81-47. |
| S81-44 | 2d2b34d7: the dropped terminal runs `sleep 1000`; the test kills it by its pid after the count and before the assert | a critic with a new context that did not write the fix | accepted, with S81-48 | Fix review of 2d2b34d7: accepted. Mutant: no `alive.store(false)` in `Drop for Cli`: the test fails (the threads stay 10 s), and no `sleep 1000` is left after it, as the kill runs before the assert. On the clean code the program is a zombie (`Z`) before the kill: the drop ends the threads, their copies of the master close, and the hangup ends the program. The child is not reaped, so its pid is not free for another process at the kill. A panic before the kill drops the `Cli` in the unwind, which ends the program the same way. Under `cargo test` the test fails by the threads of other tests: S81-48 (not brought by the fix). |
| S81-45 | 2d2b34d7: comments at the field `master` of `Cli` and at `fcntl_setfl` in `pty_io::start` | a critic with a new context that did not write the fix | accepted | Fix review of 2d2b34d7: accepted. The comments say that the master shares the flag and is used only for its size and the group of its program, which are ioctls (`resize`, `process_group_leader`); true to the code. |
| S81-46 | 2d2b34d7: the test writes a paste of 80,000 bytes (1,600 lines) at 700 ms and checks that the program reads the whole paste, then the answer | a critic with a new context that did not write the fix | accepted | Fix review of 2d2b34d7: accepted. Hand mutant: the output thread writes the answer to its copy of the master at once, with a retry on `EAGAIN`, not through the queue: the test fails. The clean code passes; the terminal takes about 4 kB before the question, so the rest of the paste waits in the queue. |
| S81-47 | - | - | - | New in the review of acec49c1. |
| S81-48 | - | - | - | New in the fix review of 2d2b34d7 (not brought by it). |
| C32 (Enter in the indent) | 127a9076: `Editor::enter` gives the new line only the indent before the cursor (`chars().take(col)`); test `enter_in_the_indent_of_code_keeps_the_indent_once` (columns 0, 2 and 4, a code file and a code block of prose) | a critic with a new context that did not write the fix | accepted, with S81-51 and S81-52 | Review of 127a9076: accepted. `col` counts chars, so `take(col)` never splits a char, also a non-ASCII space (U+00A0, U+3000, which `is_whitespace` takes). Only the code path and the code block of prose use the indent: a list item, a quote and prose go through `split_line(true)`, and the closing fence shadows it, so they do not change. Enter after text keeps the whole indent, as before. zendo has no indent after `{`. Undo takes the enter as one edit, as before. Real binary in tmux (a temporary home with `music = false`, `sound = false`): in `code.rs`, `enter` at column 0 of `    fn two() {` leaves an empty line and `    fn two() {` with the cursor at column 0; at column 2 the line keeps `  ` and the next line is `    fn two() {`, the cursor at column 2; the file on the disk is the same. A tab indent becomes spaces: S81-51 (not brought by the fix). The check of a code block in a note in the real binary did not get there: in some starts no key reached the model after the tips window (Enter, esc, `ctrl-q` read by the input thread, a resize redrew), the same at 2d2b34d7, so not brought by these commits; the unit test covers the block of prose. The test names TEXT-7: S81-52. |
| 8.5a (the music output and the sync label) | edd9f666: `music::Tell`, called by `Control::report` at each change of whether the output plays; `Player::telling`, and `Start` gives the callback to the new control; `Services::new` sends `Msg::MusicOutput` from it; `Worker::set` tells a new label to the callback of `Syncer::tell`, which tells the label of now at once; `tell_the_sync` registers it before the executor starts; `Telemetry::due`; tests `the_player_tells_each_change_of_its_output`, `the_music_output_comes_to_the_core_by_itself`, `the_sync_tells_its_label_when_it_changes`, `the_log_tells_when_its_events_are_due` | a critic with a new context that did not write the fix | accepted as a part, with S81-49 and S81-50 | Review of edd9f666: accepted as a part of 8.5. Both callbacks only send on an unbounded channel and drop the error: no core state, no wait, and a loop that is gone at the exit makes the send fail with no effect. `Worker::set` drops the guard of the state at the end of its statement and then holds the slot of the callback across the send; `Syncer::tell` holds the slot and takes the state inside: one order of the two locks, no deadlock. No first label is lost: probe, the callback registered 1.2 s after the start of a syncer with no remote gets "notes: no remote, local only" at once, and nothing more after a second commit; a `set` between the read and the store of `tell` waits for the slot and tells again (a second equal label at most, which `set_sync` only stores). A label that goes back to none is told, as the poll did. An output that never opened tells nothing (as `news` did), one that died tells `false` once; `Play` (music off and on) does not touch the status; a lost device does not come back (as before). The runtime sends `Start` once. Races and a restart can tell the opposite of the state: S81-49. `due` does not see a failed write: S81-50. |
| S81-47 | ffc703b7: test `a_moved_line_does_not_take_the_place_of_an_edited_one` (`follow_all` of `a, b, x, c` to `c, a, b, y`); the time test moves `moved[0].1` only | a critic with a new context that did not write the fix | accepted | Fix review of ffc703b7: accepted. Hand mutant after a control run of the 5 tests of `change`: the check on the old lines (`w[0].0 < w[1].0`): the new test fails, and the time test too. The nit of the C34 row is gone. |
| S81-48 | ffc703b7: `Cli::threads` (test only) gives a weak handle of the flag `alive`; the test checks that each of its three terminals and their two threads hold the flag (3), then waits for `[0, 1, 0]` | a critic with a new context that did not write the fix | accepted | Fix review of ffc703b7: accepted. `cargo test -q --lib session::pty`: 5 of 5 runs pass (all 5 tests). Hand mutant: no `alive.store(false)` in `Drop for Cli`: the test fails after its 10 s. Each thread holds its clone for its whole life (moved into the closure), so the count is the threads that are there; the input threads of other tests do not count. |
| S81-49 | - | - | - | New in the review of edd9f666. |
| S81-50 | - | - | - | New in the review of edd9f666. |
| S81-51 | - | - | - | New in the review of 127a9076 (not brought by it). |
| S81-52 | - | - | - | New in the review of 127a9076. |
| 8.5b (the terminals tell their changes) | eef82e35: `session/watch.rs` (the rules of the state, the end of a turn, the ready prompt, with the times as values), `session/teller.rs` (the looks of the output thread, at most every 100 ms; `Stamp` of size and time; a read of the state file at each 10th look; changes keyed by an id), a waiter thread that owns the child and stops it, `Sessions::news` only drains and drops the changes of a terminal that is gone | a critic with a new context that did not write the code | accepted, with S81-53, S81-54, S81-56 and S81-57 | Review of eef82e35 with real terminals (`Sessions` and `Cli` in probes). A fake Claude Code that writes the hook files: 3 turns, 3 ends, each once. They came 0.09 s after `idle`, 0.58 s after `waits` written over `works` with the same size and time, and 0.06 s after the state file was deleted and written again. The prompts `one` and `two` came once each; `two` was written in two parts 0.4 s apart. The exit with 3 gave one end. A shell with `sleep 2; echo done`: busy, then free, one end of the command, the result `done`, one `done` line. Text put while a program printed for 1.5 s went in once, after the last line; of two puts, the last one went. A drain held back for 2.5 s gave no second write. A restart of a slot after `stop_all`: the old end did not end the new shell. 20 terminals: 0 changes and 0.04 s of CPU in 5 idle seconds; threads 3 to 62 and back to 2, fds 5 to 65 and back to 5, all 20 programs gone, no zombie. No lock is held across a write to a program. The new ready rule no longer pushes text 3 s after the start into a program that keeps printing: it waits for 150 ms of quiet (accepted). Clean code: clippy clean, `cargo nextest run` 2,649 passed, the doc tests and `cargo test -q --lib session` (82) passed. |
| S81-51 | ed5948c3: `Editor::enter` inserts the indent char by char, so a tab stays a tab; test `enter_keeps_a_tab_indent` (after a tab line, and inside a tab indent) | a critic with a new context that did not write the fix | accepted | Fix review of ed5948c3: accepted. The indent holds only whitespace from the line, `insert` adds no conversion, and the closing-fence path keeps spaces only, as before. |
| S81-52 | ed5948c3: the test names FILES-23 and says that the rule of a code block in prose has no ID; the plan records that the rule needs text from the user | a critic with a new context that did not write the fix | accepted | Fix review of ed5948c3: accepted. The requirement text stays open for the user, as the plan records. |
| S81-49 | 90cdaa97: `music/tell.rs` `Teller` shared by the controls, a number for each start, the state read and told under one lock; tests `a_late_report_of_an_old_output_tells_nothing`, `two_reports_at_once_end_with_the_tell_of_the_state` | a critic with a new context that did not write the fix | accepted | Fix review of 90cdaa97: accepted. Each report stores the status before it takes the lock, so the last report under the lock reads the final status. `restart` sets the told state to closed, and `Music::start` sets the model the same way: open only for `Output::Test`, which reports at once. Hand mutant: the state read before the lock fails the 20,000-round test in 2 of 3 runs. |
| S81-50 | 90cdaa97: `due(&mut self)` settles the ended writes with no wait, and stays due while a write runs or its lines were kept; test `a_failed_write_stays_due` | a critic with a new context that did not write the fix | accepted, with S81-55 | Fix review of 90cdaa97: accepted. `settle(Instant::now())` takes only the answers that are there. A failed write stays due until `tick` sends its lines again. A write that stays open longer than the interval leaves `due` in the past (S81-55). |
| S81-53 | - | - | - | New in the review of eef82e35. |
| S81-54 | - | - | - | New in the review of eef82e35. |
| S81-55 | - | - | - | New in the review of 90cdaa97. |
| S81-56 | - | - | - | New in the review of eef82e35. |
| S81-57 | - | - | - | New in the review of eef82e35. |
| 8.5c (the loop wakes only for news and due work) | bc29fa36: the poll arm and `POLL` gone; `Executor::due` (the earliest of `Telemetry::due` and the end of the digest minute, `Minutes::ends` turned into an `Instant`), never sooner than `kept + TIMER_GAP`; one timer arm runs `Executor::housekeep`; `term_news` only drains, for the Driver; `Telemetry::every`; the test counter `TURNS`; tests `an_idle_loop_does_not_wake`, `a_telemetry_write_comes_while_idle`, `a_sync_label_comes_while_idle` | a critic with a new context that did not write the code | accepted, with S81-55 and S81-63 | Review of bc29fa36: accepted. The poll sent no `Msg::Tick` and drew only for news of the terminals, so no change of the screen with the time depended on it: the blink, a flash, the seconds of a turn, the hint of the tree, the music question and the tips go by `next_wake` and `frame_wait`, as before. The real binary, idle for 3 min and then 4 min in a turn whose agent was stopped: the flash of the new version went at its time; the seconds of the step went on every second; the turn ended within 2 s of `SIGCONT`; `frame_writes` records at 13:47:00.001, 13:49:00.000, 13:50:00.000 and 13:51:00.000, and the log file written at the end of a minute and a few seconds after the last records, with no key. The loop thread had 2 voluntary switches in 40 idle seconds; for 6 s `strace` saw no call of it. A clock that jumps forward makes the minute due at once; one that jumps back keeps the digest until the next frame write or the end of the minute, as the poll did (`tick` flushes only a later minute). In a suspend the monotonic clock stops, so the digest and the log come up to one minute and 15 s after the resume, or at the first frame write; nothing is lost. A write that stays open makes the loop wake every 20 ms: S81-55. The text of ACT-2 is cut while a step runs (S81-62, not brought by it). |
| S13a step 3 (the times of things in progress) | f41018df: `ask_slow`, `ask_slow_at`, `ask_slow_ago`, `ask_slow_in` (type a slow question to the mock agent and send it at a time; the events reach the app only when a test takes them), `tab_after_pause`, `Msg::Tick` at a later time in place of a tick of the status, `Event::Thought` and `Event::TurnEnd` at times; RESP-1 with a real send; `test_arrange` 38 to 21 | a critic with a new context that did not write the code | accepted, with S81-60 and S81-61 | Review of f41018df: accepted. Each rewritten test checks what its name says, and none is weaker: hand mutants of the pause of a run of tabs (100 times longer), of the work in flight of the answers (none), and the second question removed from `an_error_of_the_light_model_shows_once` (a tick one hour ahead does not ask the light model by itself) all fail their test. The mock agent of a test is a process of its own in a folder of the test, and no `zendo-mock-agent` was left after the runs. FILES-37 now uses a tokio test and shows the file again after the switch of the session. The times go back in several tests (S81-60). No `.arrange(` line names its step (S81-61); no time of a thing in progress is left. |
| S81-60 | - | - | - | New in the review of f41018df. |
| S81-61 | - | - | - | New in the review of f41018df. |
| S81-62 | - | - | - | New in the review of bc29fa36 (not brought by it). |
| S81-63 | - | - | - | New in the review of bc29fa36. |
| S81-53 | 6b81deb9: `Sessions::finish(until)` (`session/stops.rs`) stops each terminal, waits until the waiter of each program reaped it or until `until`, then sends `SIGKILL` to the pid and the group of each program left; `Executor::finish` gives `Services::finish` the end of the one limit; test `the_end_stops_a_program_that_ignores_the_hang_up` | a critic with a new context that did not write the fix | accepted, with S81-70 and S81-71 | Fix review of 6b81deb9: accepted. A program of a terminal that ignores the hang-up ends within the limit: the test, and a probe of five terminals (each program ended, `finish` took 100 ms). The group of a program is the session of its terminal (`setsid`), so the kill reaches no process outside it; a pid is killed only while it is not reaped. A job of a shell, and a child of a reaped program, that ignore the hang-up run on (S81-70). The kill of the group has no test (S81-71). |
| S81-54 | 6b81deb9: test `a_word_of_the_same_size_at_the_same_time_still_comes` (`session/teller_tests.rs`) | a critic with a new context that did not write the fix | accepted | Fix review of 6b81deb9: accepted. Mutant `\|\| false` in place of the read at each tenth look: killed by the new test. |
| S81-55 | 6b81deb9: `due` gives `next_after(sent, every, now)` while only an open write keeps the log due; a writer whose thread is gone turns the log off; tests `a_write_that_hangs_is_due_in_the_future`, `a_gone_writer_is_not_due`, `a_hanging_log_write_does_not_spin_the_loop` | a critic with a new context that did not write the fix | accepted | Fix review of 6b81deb9: accepted. Mutant `sent + every` in place of `next_after`: killed by the first and the third test. No turn-off of a gone writer: killed by the second. While events wait, `due` stays `sent + every`, and `tick` then queues a batch behind the open write, so `sent` moves on. |
| S81-56 | 6b81deb9: a thread `zendo-pty-look` for each terminal runs the looks of `Teller`; the output thread only reads; test `a_look_that_blocks_does_not_stop_the_screen` (a fifo as the state file) | a critic with a new context that did not write the fix | accepted | Fix review of 6b81deb9: accepted. Probe with 5 shells: threads 2, then 22, then 2 after `finish`; fds 11, 31, 11; 2 ticks (20 ms) of CPU in 5 idle seconds. A look that blocks keeps its thread and its copy of the master until the file answers, by design. |
| S81-57 | 6b81deb9: the plan names the open question of ATTN-1 for the user at 8.5; `cli-messages.md` says "when the file changes" | a critic with a new context that did not write the fix | accepted | Fix review of 6b81deb9: accepted. The open question needs the words of the user and is not changed. |
| S81-61 | 2fe7e499: `test_arrange` 21 to 2; each line left names its reason | a critic with a new context that did not write the fix | accepted | Fix review of 2fe7e499: accepted (see S13a step 4). |
| S13a step 4 (the outside world and the saved state) | 2fe7e499: `Driver::on_machine` and `Machine.measured` (`init` turns the measurements on; `main.rs` gives `stats`); the real messages of the music and of the agent; the widths and the tree from the saved state of an earlier run; a keymap file with each action `[]`; `Music::lose_output` gone; `test_arrange` 21 to 2 (the fuse of the board, a tree with no rows while its first scan runs) | a critic with a new context that did not write the code | accepted | Review of 2fe7e499: accepted. Hand mutants after a control run: `init` that ignores `measured` fails 9 tests of `responsiveness`, `telemetry` and `usage`; `Msg::MusicOutput` ignored fails `a_dead_output_rings_the_bell_again`. The keymap file leaves no key on any of the 248 actions, as `Keymap::default()` did (probe). `side_panels` and `session_names` now start one app for each width; the old lines wrote the width into the model, which no message did either. The two lines left name their reasons. |
| 8.3a (the doors that only the tests used) | fc119ed0: `Agent::threads_mut` and `Threads::entry_in_test` under `#[cfg(test)]`, `Threads::entry` private to the transcript, `TabRun.at` private; `of_tests` in `tests/core_update.rs` skips a function marked `#[cfg(test)]` as a changer and as a door; test `a_function_of_the_unit_tests_is_no_changer_and_no_door`; `model_changers` 3 to 1, `parent_doors` 27 to 26 | a critic with a new context that did not write the code | accepted | Review of fc119ed0: accepted. An item under `#[cfg(test)]` is not compiled into the program, nor into the library that `tests/` links, so no code of the program and no integration test can reach it (MODEL-3, COMP-11 are about the program). `of_tests` matches only the exact `#[cfg(test)]` on the function: `cfg(any(test, ..))` and a `#[cfg(test)]` impl block still count, which errs on the safe side. The unit tests still build threads past `update` (13 places), as the baseline now says. |
| 8.3b (the specs of the internals `implemented`) | 8f73963a: 17 of 21 specs `approved` to `implemented`; 8 new acceptance tests | a critic with a new context that did not write the code | accepted, with S76-45, S76-46 and S81-72 to S81-75 | Review of 8f73963a: accepted. Each change is `approved` to `implemented`, the date of the approval stays, and no `draft` changed; the four specs that wait for tests with fake services stay `approved`. `cargo test --test traceability` passes. Hand mutants after a control run: `Latest::resolve` that takes any ticket and `start` that cancels nothing: killed; a failed write marked as saved: killed; a delete done in `update`, a dropped answer, a dropped failure: killed. A core that takes the delete as done when it decides (S76-46), a run of tabs on the clock (S81-73) and a view that renders the head rows (S81-72) survive. Spot checks of the tables: WRITE-4 is not shown while a write runs (S76-45); TICKET-2 holds for seven fields (S81-74); COMMAND-1 and COMMAND-2 hold for the delete. |
| S81-70 | - | - | - | New in the fix review of 6b81deb9. |
| S81-71 | - | - | - | New in the fix review of 6b81deb9. |
| S81-72 | - | - | - | New in the fix review of 8f73963a. |
| S81-73 | - | - | - | New in the fix review of 8f73963a. |
| S81-74 | - | - | - | New in the fix review of 8f73963a. |
| S81-75 | - | - | - | New in the fix review of 8f73963a. |
| S81-60 | f5658675: `Driver.passed`, `Driver::now`, `Driver::pass(d)` (a `Tick` at the new time); `ask_slow_ago` gone; the tests of ACT-2, of the tabs, `key_change`, `session_names` and `tips` let time pass with `pass` | a critic with a new context that did not write the fix | accepted, with S81-84 | Fix review of f5658675: accepted. Each test that S81-60 names sends its messages forward now: ACT-2 asks at now, `pass(61 s)` and `pass(89 s)` give 1 min and 2 min with no message between, and a `Text` removes the words; `tab_after_pause` and the hour of the three flash tests use `pass`. `pass` moves only the times that the driver takes itself; a time of the caller, as in `ask_slow` or `input`, can still go back (S81-84). No test does that today. |
| S81-62 | f5658675 and b7802096: `lay_after::status(th, w, now)` cuts the step to the room that the filled parts leave; once the turn is quiet the step gives way, and in a very narrow chat it goes (`STEP_AT_LEAST`) and the short form `quiet N min` (`Place::QuietShort`) can come; the wake `quiet` at 60 s with no news lays the row again; tests `the_time_without_news_shows_whole_beside_a_long_step`, `a_very_narrow_chat_drops_the_step_before_the_time_without_news`, `a_turn_with_no_news_wakes_when_it_gets_quiet` | a critic with a new context that did not write the fix | accepted, with S81-80 | Fix review of f5658675 and b7802096: accepted. Hand mutants after the control runs: no drop of the step (killed by the very narrow test); the `quiet` timer none (killed by the wake test). The wake comes once: `quiet_at` gives a time only while it is in the future, the next news moves it, and it reads only the chat that shows, whose row is laid again when the chat changes; no wake storm. Probe with `pass`: whole at 100 to 400 columns for 230 s; cut again after 999 s or 99 min (S81-80). The short form has no test: at the narrowest chat of the probe (about 30 columns) the long form still fits. |
| S81-63 | f5658675: the minutes count from one second before the read of the counter | a critic with a new context that did not write the fix | accepted | Fix review of f5658675: accepted. A wake for a minute that ended up to 1 s before the read counts with its minute; a wake more than 1 s late still fails the test, which then shows a real lateness. The window of `keys_change_the_screen_while_services_are_slow` went from 100 ms to 250 ms: the mutant B1b of S81-30 (150 ms on the loop before `OpenDocument`) still fails the test, by its cycle check. |
| S81-70 | b7802096: `Cli::stop` reads the foreground group (`process_group_leader`); `Sessions::finish` kills it at the end of the limit when it is not the group of the program; C46 in the plan | a critic with a new context that did not write the fix | rejected | Fix review of b7802096: rejected. The foreground job of an interactive shell that ignores the hang-up goes now (the test, a probe, and the mutant with no `kill_foreground` fails the test). The number of the group gets `SIGKILL` with no check that it is still of the terminal, also long after the stop when an exit stopped for a failed write (S81-81, medium). Without job control, and for a child of a program such as Claude Code, the command stays (S81-82). |
| S81-71 | b7802096: test `the_end_kills_the_foreground_command_of_a_terminal` | a critic with a new context that did not write the fix | rejected | Fix review of b7802096: rejected. The new test holds the kill of the foreground group. The kill of the group of the program in `Stopped::kill`, which S81-71 names, still has no test: with no `kill_process_group` there, all 61 tests of `--lib session::` pass. |
| S81-72 | b7802096: `RENDERS` (test only) in `render_from`; unit test `the_view_calls_no_renderer` in `core/ui/mod_tests.rs`; the old test renamed `a_draw_in_read_mode_makes_no_block` (MODEL-7) | a critic with a new context that did not write the fix | accepted, with S81-83 | Fix review of b7802096: accepted. The mutant of S81-72 (the view renders markdown at each draw) fails the new test. The counter is per thread, and the draw runs on the thread of the test, so other tests do not move it. A view that runs the highlighter of code passes (S81-83). |
| S81-73 | b7802096: `the_time_comes_in_the_message` with two apps: a tab 5 s later in the message starts a new run though it comes at once; a tab 200 ms later in the message goes on with the run though it comes 2.1 s later | a critic with a new context that did not write the fix | accepted | Fix review of b7802096: accepted. Hand mutant after a control run: `TabRun::step` on `Instant::now()` fails the test ("5 s later in the message: a new run"). The test sleeps 2.1 s. |
| S81-74 | b7802096: test `each_answer_of_a_command_goes_into_a_latest` (each field of `src/core` with a `Ticket` outside a `Latest`, three named with their reasons); a note at `a_field_takes_only_the_latest_answer` | a critic with a new context that did not write the fix | rejected | Fix review of b7802096: rejected. The check finds a field that holds a `Ticket` outside a `Latest`; a field that an answer fills with no ticket passes it, so it is not the source half of the acceptance test ("each field that the answer of a command fills has the type `Latest`"). The tree (`Msg::TreeScanned`) and the results of find (`seq` in `find_msg.rs`) are such fields. The test comment says that the tree meets TICKET-1; the question to the user that S81-74 suggests is not in the plan, and `tickets-and-cancellations.md` stays `implemented`. |
| S81-75 | b7802096: the plan asks the user; default: `internals.md` stays `implemented`, and "not written yet" waits for the user | a critic with a new context that did not write the fix | accepted, as an open item | Fix review of b7802096: accepted as an item for the user. The reason of the default, "its own requirements are tested", does not hold: `internals.md` has no requirement row. |
| S81-80 | - | - | - | New in the fix review of f5658675 and b7802096. |
| S81-81 | - | - | - | New in the fix review of b7802096. |
| S81-82 | - | - | - | New in the fix review of b7802096. |
| S81-83 | - | - | - | New in the fix review of b7802096. |
| S81-84 | - | - | - | New in the fix review of f5658675. |
| S81-16 | d5e5bdee: `a_slow_terminal_is_not_in_the_budget` checks `view_micros` > 0, a cycle at least its view and its updates, a `slow_update` in the log (`Budget::each_cycle`), and the means of the digest from 50 to 150 ms; `digest::minute_of` with test `the_interval_is_a_minute`; executor test `a_slow_cycle_gets_a_record` | a critic with a new context that did not write the fix | rejected | Fix review of d5e5bdee, judged on b7802096: rejected. M4 (`viewed` with a span of zero in `frame`) fails `a_slow_terminal_is_not_in_the_budget`. M1 (`Executor::updated` drops the record) fails it and `a_slow_cycle_gets_a_record`. M5 in `minute_of` fails `the_interval_is_a_minute` and the digest test. Two mutants survive the whole suite (2,675 tests). M5 at its place in the loop: `written` gives `executor.wrote` the second (`Utc::now().timestamp()`) in place of `minute_of`. Each second of writes is then a record again, and no tick sends the minute. M14: each write time in the digest is 50 ms, as `Duration::from_millis(50)` or as `took.max(50 ms)`. The fake terminal takes 50 ms for each write, so the constant lies in the new range of 50 to 150 ms. The suggested fix is not done: `written` reads the clock itself, and no test checks that two writes in one minute make one record. Remedy: write times that the test knows and that differ (two fake writes of 50 and 100 ms, or the means against the `slow_frame_write` records of the same writes), and the minute of `written` from a clock that the test sets. |
| S81-17 | d5e5bdee: `Budget` takes the span of each `update` and of the `view`; a cycle runs from the start of its first `update` to the end of the `view`; `Executor::waits` at the end of a turn that does not draw moves the `update` times of that turn into `before`; test `a_cycle_is_the_time_from_its_first_message` | a critic with a new context that did not write the fix | accepted | Fix review of d5e5bdee, judged on b7802096: accepted. Mutants: a `waits` that keeps the start fails `a_cycle_is_the_time_from_its_first_message`, `a_slow_terminal_is_not_in_the_budget` and `keys_change_the_screen_while_services_are_slow`. No `executor.waits()` in the loop fails the last two. The old sum in `viewed` fails the first. In the loop only `Drawn` (`reported`) draws nothing: its `update` time goes into the next cycle, the idle time does not. The dispatch of the commands and the `update` calls of a burst are in the cycle now. The clock starts at the `update` of the first message, so the mapping of the first input event of a burst (`message`, with the lock of `shown()`) stays out, the later ones are in: microseconds, no defect. The rule is the default C36 of the plan, for the user. |
| S81-18 | d5e5bdee: `Budget::limited`, at most 10 records a second, the count of the dropped ones in the next record; `Budget::each_cycle` with no limit for the loop tests; test `the_records_of_the_budget_are_few`; the open question C35 in the plan | a critic with a new context that did not write the fix | accepted, with S81-90 | Fix review of d5e5bdee, judged on b7802096: accepted, with S81-90. A `limited` with no limit fails `the_records_of_the_budget_are_few`. The limit is the default C35, which waits for the user. The limit is shared by both kinds of record, so the record of the cycle is the one that goes, and a count with no record after it is lost: S81-90. |
| S81-19 | d5e5bdee: the digest of the minute in `Executor` (`minutes`); a minute that ended goes at the tick (`housekeep` since bc29fa36, at the end that `due` gives); `finish` flushes the minute that runs, before the telemetry ends; test `the_digest_of_a_minute_goes_out_at_the_tick_and_at_the_end` | a critic with a new context that did not write the fix | accepted | Fix review of d5e5bdee, judged on b7802096: accepted. Each way out reaches `finish`: the quit and an error of the draw through `exit::end` (`way_out`), and a panic through `Drop for Executor`. No flush in `finish` fails the digest test and `a_slow_terminal_is_not_in_the_budget`. A loop with no wake for `due` fails `a_telemetry_write_comes_while_idle`. The draw of `exit::end` after `finish` has no measurement, as its comment says. |
| S81-20 | d5e5bdee: `a_slow_cycle_gets_a_record` runs through an `Executor` with the telemetry on and reads the log; the unit test of `Budget` is `a_slow_cycle_is_one_record_of_its_messages` | a critic with a new context that did not write the fix | accepted | Fix review of d5e5bdee, judged on b7802096: accepted. The log holds one `slow_cycle` record: the paste with a count of 1 and 20,000 µs, and the key with a count of 2, as the spec says. M1 fails the test. The "not written yet" text of the spec stays under the accepted default (3); S81-75 tracks it. |
| S81-90 | - | - | - | New in the fix review of d5e5bdee. |
| S81-70 | ba21fe80: `Stopped` keeps the pid, a copy of the master and the foreground group of the stop; `finish` reads the foreground group again (else it takes the one of the stop), kills it when its session is the pid of the program, always kills the group of the program, and kills the pid while it is not reaped; C46 in the plan | a critic with a new context that did not write the fix | accepted, with S81-100 and S81-101 | Fix review of ba21fe80: accepted. Each process of the probes of S81-70 and S81-82 that ignores the hang-up ends at `finish`: the foreground job of an interactive shell, a command after `set +m`, and a child in the group of a program script. A `nohup` job of an interactive shell, in a group of its own, stays (C46). The kill of the group of the program after the reap has no guard across a stopped exit (S81-100). The plan tells the user that the `set +m` case survives (S81-101). |
| S81-71 | ba21fe80: test `the_end_kills_the_group_of_the_program` | a critic with a new context that did not write the fix | accepted | Fix review of ba21fe80: accepted. Hand mutant after a control run: with no `kill_process_group(pid)` in `Stopped::kill`, the new test fails, and the other tests of `--lib session::` pass. |
| S81-74 | ba21fe80: test `each_answer_of_the_runtime_has_a_ticket_or_a_reason`: 42 answers of the runtime with no ticket, each with a reason | a critic with a new context that did not write the fix | rejected | Fix review of ba21fe80: rejected. The test lists the answers with no ticket and does not change what S81-74 found. The tree (`TreeScanned`) and the results of find (`Found`) still fill fields that are not `Latest`, and their reasons in the list name TICKET-1, not TICKET-2. The question to the user that S81-74 suggests is not in the plan, and `tickets-and-cancellations.md` stays `implemented`. Twelve reasons checked against the code: `ApiChecked`, `ApiFound`, `FilesListed` (`at_asked`), `FoldersListed`, `WorktreeDiff` (the hash of the diff), `RecapInput` (one read at a time), `DiskSeen` (the sequence of the source of the disk) and `StructureLoaded` (the lane) hold; `FilesMarked`, `FindMeta`, `WasRead` and `DeltaTold` do not (S81-103). |
| S81-75 | ba21fe80: `internals.md` back to `approved`; the milestone says 16 of 21, and that the parent waits with the four | a critic with a new context that did not write the fix | accepted | Fix review of ba21fe80: accepted. 16 specifications of `docs/zendo/internals` are `implemented` and 5 are `approved` (the four and `internals.md`), as the milestone says. The words "not written yet" (31 in the implemented specifications) wait for the user, as the plan says. `cargo test --test traceability` passes. |
| S81-80 | ba21fe80: `filled` and `fit_status` keep room for the digits that the numbers have one hour later (`GROWTH`); test `a_long_quiet_turn_shows_its_time_whole` | a critic with a new context that did not write the fix | accepted, with S81-102 | Fix review of ba21fe80: accepted. The cases of S81-80 show whole: 6,100 s and 101 min at 400 columns (the test). Probe with frames and no message after the quiet wake: `4061 s · no news for 67 min`, `6062 s · no news for 101 min` and `7322 s · no news for 122 min` show whole. After more than one hour with no message, the end is cut again (S81-102). |
| S81-81 | ba21fe80: the foreground group is read again at `finish` and killed only when its session is the pid of the program; `stop_all` drops the stops with nothing left (`left`); test `a_stop_with_nothing_left_keeps_no_id` | a critic with a new context that did not write the fix | rejected | Fix review of ba21fe80: rejected. The kill of the foreground group is sound. A group of another session that is stored as the foreground of the stop stays, with the copy of the master and without it (the fallback). The fallback kills a reused id only when that id is also in a session whose id is the pid of the program, which needs two reused ids. The defect moved to the group of the program: `kill` sends `SIGKILL` to the group of the pid also after the reap, and `left` keeps a stop when any group has that id. A stop of a quit that a failed write stopped waits in `stopped`; when a new group gets its pid, the next exit kills that group (S81-100, probe). The session check has no test (S81-104). |
| S81-83 | ba21fe80: the counter of renders also in `text::code::render` | a critic with a new context that did not write the fix | rejected | Fix review of ba21fe80: rejected. The mutant of S81-83 (`draw_read` calls `code::render` at each draw) fails the test now. The same mutant with `code::inked`, the highlighter with no theme that `render` calls, passes it (after a control run). `highlight::file_pieces` and the diff of a version have no count either. S81-83 suggests the count in `code::inked` and in the diff. |
| S81-84 | ba21fe80: `Driver::went_to`, a debug assertion in `send_at` and `commands_of`; `Driver::now` is never before the last message; `ask_slow` takes the clock of the driver; test `a_message_before_the_last_one_is_refused` | a critic with a new context that did not write the fix | accepted | Fix review of ba21fe80: accepted. Each way in of a message of a test reaches `went_to`: `send`, `input`, `input_at` and `drawn_at` go through `send_at`. `settle`, `step` and `perform_now` use `now`, which is never before the last message. The new test panics with the message of the assertion, and the full suite passes with the assertion on. |
| S81-100 | - | - | - | New in the fix review of ba21fe80. |
| S81-101 | - | - | - | New in the fix review of ba21fe80. |
| S81-102 | - | - | - | New in the fix review of ba21fe80. |
| S81-103 | - | - | - | New in the fix review of ba21fe80. |
| S81-104 | - | - | - | New in the fix review of ba21fe80. |
| S81-16 | fd6885d9: `written` takes the time of the write (`utc`) and puts it into the digest of `minute_of(utc)`; the loop and `Screen::finish` give `Utc::now()`; test `the_writes_of_one_minute_are_one_digest_of_their_times` (writes of 30 ms and 120 ms 20 s apart, one of 90 ms in the next minute) | a critic with a new context that did not write the fix | accepted | Fix review of fd6885d9: accepted. The two survivors of the last review are killed by the new test: M5 at its place in the loop (`executor.wrote(utc.timestamp(), ..)`), M14 as a constant 50 ms, and M14 as `took.max(50 ms)`. Each fails only `the_writes_of_one_minute_are_one_digest_of_their_times` among the 240 tests of `runtime::` and `core::docs`. M4 and M1 stay killed (last review). The tick and the write both read the clock of the machine, so the minute of a write and of a tick agree. M2 is S81-17. |
| S81-90 | fd6885d9: `Budget::limited` never drops a `slow_cycle` record (`kept`); `Budget::dropped` gives a `slow_dropped` record of the count that no record took; `Executor::finish` writes it after the digest; tests `a_slow_cycle_keeps_its_record_over_the_limit`, `the_dropped_records_are_counted_at_the_end`, `the_end_writes_the_count_of_the_dropped_records` | a critic with a new context that did not write the fix | accepted | Fix review of fd6885d9: accepted. A `limited` that drops a cycle again (no `!kept`) fails `a_slow_cycle_keeps_its_record_over_the_limit`. An end with no `slow_dropped` record fails `the_end_writes_the_count_of_the_dropped_records`, and a `dropped` that ignores small counts fails both end tests. The record of a slow cycle counts in the ten of a second, so slow updates after it give way; a cycle takes 8 ms or more, so the cycles alone write at most about 125 records a second. The borrows of the budget in `finish` and in the loop end within one statement, so the end after a panic does not borrow twice. |
| S81-100 | a61b4f9c: `Stopped::kill` kills the program only while its waiter has not reaped it, and no group of the program; `left` keeps a stop only while the program is not reaped or a foreground group of its session is there; `finish` drops the other stops before the kill; test `the_end_kills_no_group_of_a_reaped_program` | a critic with a new context that did not write the fix | accepted, with S81-110 | Fix review of a61b4f9c: accepted. The stops.rs of a61b4f9c^ fails `the_end_kills_no_group_of_a_reaped_program` (the `sleep` of another session is killed) and `a_nohup_child_of_the_program_survives_the_end`; a `left` that keeps each stop fails `a_stop_with_nothing_left_keeps_no_id`. No kill of the fix can reach a reused id: the pid is killed only before the reap, and a foreground group is killed only when `getsid` of it is the pid; Linux does not give a pid again while a process uses it as its session or group id. The old `left` alone and a kill of the pid after the reap both pass all session tests, but neither can kill a reused id while `finish` drops reaped stops with no foreground group. A kill of the group of the pid, added back in `kill`, passes all session tests too: S81-110. |
| S81-101 | a61b4f9c: the end does not kill the group of the program (`Stopped::kill`); C46 and its open item in the plan say what survives the quit (a child that ignores the hang-up in the group of the program, a job in a group of its own) and what ends (the program, the foreground job of an interactive shell), and ask the user whether a `nohup` child of a tool outlives zendo (default yes); test `a_nohup_child_of_the_program_survives_the_end` | a critic with a new context that did not write the fix | accepted, with S81-110 | Fix review of a61b4f9c: accepted. The plan text matches the code: the group of the program gets no kill, and the foreground group gets one only when it is not the group of the program, so a command of a `set +m` shell, which runs in the group of the shell, stays. The stops.rs of a61b4f9c^ fails `a_nohup_child_of_the_program_survives_the_end`. The test covers only a program that ends at the hang-up; with a program that ignores it and an end with no wait, only a probe holds the `nohup` child (S81-110). The question to the user is in the plan with a default. |
| S81-104 | a61b4f9c: test `the_end_kills_no_foreground_group_of_another_session` (a `sleep` in a session of its own as the foreground of a reaped stop, then `finish`) | a critic with a new context that did not write the fix | accepted | Fix review of a61b4f9c: accepted. The mutant of the finding (`ours = true`) fails the new test and no other session test. The test has no copy of the master, so it checks the fallback to the group of the stop; the read with the master was probed in the last review. |
| S81-81 | a61b4f9c (after ba21fe80): reaped stops with no foreground group of their session are dropped at `stop_all` and before the kill in `finish`; no kill of the group of the program | a critic with a new context that did not write the fix | accepted | Fix review of a61b4f9c: accepted. The part that ba21fe80 left open, a kill of an id that the system can give again across an exit that a failed write stopped, moved to the group of the program (S81-100), and a61b4f9c removes that kill. `left` with `true` fails `a_stop_with_nothing_left_keeps_no_id`; `ours = true` fails `the_end_kills_no_foreground_group_of_another_session`. |
| S81-110 | - | - | - | New in the fix review of a61b4f9c. |
| S81-74 | 3f9d860f: the marks of the tree are a `Latest` field of `Files` (`marks`), and `HashFiles` carries its ticket; `TreeScanned` and `Found` named in `each_answer_of_the_runtime_has_a_ticket_or_a_reason` as exceptions to TICKET-2 that wait for the user; the question, with the default "keep it", in the open items of the plan | a critic with a new context that did not write the fix | accepted | Fix review of 3f9d860f: accepted. The question that the finding asks for is in the plan with a default, and the exceptions are named as such, so the state of `tickets-and-cancellations.md` waits for the answer of the user. The reasons are true: `Tree::scanned` takes a scan only when it is `pending` or the `watched` scan; the find panel takes hits only for its `seq`. The list of files of `Found` (`grep::Out::Files`) has no `seq`, but one worker thread sends the walks in the order of their jobs, so no older list comes after a newer one; the reason does not say so. The marks: see S81-103. |
| S81-83 | 3f9d860f: the counter also in `code::rows` (under `code::inked`), `highlight::pieces_in` and `delta::compute`, `delta::rows` and `delta::unified`; `the_view_calls_no_renderer` draws a code file too | a critic with a new context that did not write the fix | rejected | Fix review of 3f9d860f: rejected. Each renderer now counts: hand mutants at the start of `draw_read` that call `code::inked`, `highlight::file_pieces`, `delta::rows` of `delta::compute`, or `delta::unified` each fail the test. But the test draws no diff, so it never runs `draw_delta`. A mutant that calls `delta::rows(&delta::compute(..), 80)` at the start of `draw_delta` passes all 101 tests of `--lib core::ui` (after a control run); the counter is read by this test only. S81-83 asked to draw a diff in the test. Remedy: open the delta pane with a diff in the test, or a source check that `src/core/ui` names no renderer (today it names none of `markdown::render`, `code::inked`, `code::render`, `highlight::pieces`, `delta::compute`, `delta::rows`). |
| S81-102 | 3f9d860f: timer "status room" (`wake::room_at`, `lay_after::room_ends_at`): a wake when the seconds of the turn, or the minutes without news of a quiet turn, plus `GROWTH` get one more digit; test `a_quiet_turn_of_hours_keeps_its_time_whole_by_its_wakes` | a critic with a new context that did not write the fix | accepted | Fix review of 3f9d860f: accepted. The timer filtered to none fails the test (`10161 s · no news for 169 mi`). The wake is always later than the time of the lay: at a lay after `n` units it comes at `10^digits(n + GROWTH) - GROWTH` units, more than `n`, so a tick at the wake moves it on (6,400 s, then 96,400 s; 40 min after the news, then 940 min). So it wakes once for each new digit of each number, has no wake while no turn runs (`th.busy`), and cannot come in the past and spin. The lay keeps room up to the next wake. |
| S81-103 | 3f9d860f: `HashFiles` and `FilesMarked` carry a ticket of the `Latest` of the marks (also the answer of the guard); `parts_without_a_ticket` finds a ticket inside the type of a field (`Why::Peek`, `Why::DeltaHead`) and names `WasRead(Why::Step)` and `WasRead(Why::Tab)` with reasons; reasons of `FindMeta` and `DeltaTold` corrected; tests `an_older_answer_of_the_marks_does_not_replace_a_newer_one` and `a_ticket_inside_the_type_of_a_field_counts` | a critic with a new context that did not write the fix | accepted, with S81-120 | Fix review of 3f9d860f: accepted. `mark_changed` that writes with `edit` and no ticket fails the test of the marks; `type_names` that finds nothing fails both checks. The marks cannot get stuck: each `HashFiles` runs on a thread of its own under `guarded`, which answers with its ticket also on a panic, and the next ask takes a new ticket; nothing else wrote `tree.changed`, and the tree is never made again, so a scan does not lose them. The new reasons hold: `FindMeta` extends `meta`, and `asked` asks a path once while the panel is open; `delta_told` adds its text once; `tab_read` returns unless the active tab is its file; `step_read` opens the file of each answer. Within `src/core/app/msg.rs` only `WasRead` is decided by the type of a field (probe). The check misses the answers of runtime files that it does not read (S81-120). |
| S81-110 | 3f9d860f: test `the_kill_of_a_program_spares_its_nohup_child` (a program that ignores the hang-up starts a `nohup` child, then `finish(Instant::now())`) | a critic with a new context that did not write the fix | accepted | Fix review of 3f9d860f: accepted. The mutant of the finding, a `SIGKILL` to the group of the pid in `Stopped::kill`, fails the new test; `a_nohup_child_of_the_program_survives_the_end` still passes with it. The program sets `trap '' HUP` before it writes the pid, so the stop never ends it, and `finish` kills it unreaped. The test kills the child before its assertion. |
| S81-120 | - | - | - | New in the fix review of 3f9d860f. |
| S81-121 | - | - | - | Found in the fix of S81-83. |
| S81-83 | edd21a84: `the_view_calls_no_renderer` also draws the delta pane of a new note; new source check `the_view_names_no_renderer` over `src/core/ui` (`RENDERERS`); ace6a072: the test also draws a note with a recap, and the check has no exception | a critic with a new context that did not write the fix | accepted, with B4D-12 | Fix review of edd21a84 and ace6a072: accepted. The mutant that the fix review of 3f9d860f left alive, a call of `delta::rows(&delta::compute(..), 80)` at the start of `draw_delta`, now fails `the_view_calls_no_renderer` (79 renders against 77, at the draw of the delta pane) and `the_view_names_no_renderer`. The source check misses a renderer that a `use` item with braces imports (B4D-12 in `2026-12-08-tea-84-tests.md`). |
| S81-120 | edd21a84: `answers_of_the_runtime` reads each file of `src/runtime` that is not a test and keeps the names that are variants of `Msg` of the core (not `FilesMsg::` and the like); 59 named answers, the inputs of the terminal and of the loop as a group | a critic with a new context that did not write the fix | accepted | Fix review of edd21a84: accepted. With the reason of `Procs` taken out of the list, the test fails and lists `Procs`, which only `sources.rs` sends. No file of `src/runtime` imports `Msg` under another name or with a glob, and no file outside `src/core` and `src/runtime` names `Msg` of the core. A new file of the runtime is read with no change of the test. |
| S81-121 | ace6a072: `Work` lays the rows of each recap with `WorkMsg::LayRecap` (`lay_recaps` at the start of `fit`, keyed by the text and the width, the last 8 kept); `recap_lines` takes them, and has none before; `the_recap_is_laid_once_for_its_text_and_width` counts `recaps_laid`; unit test `the_model_lays_the_rows_of_a_recap` | a critic with a new context that did not write the fix | accepted, with B4D-12 | Fix review of ace6a072: accepted. The four callers of `note_head` take the widths that `lay_recaps` lays: the read column of the note area and the write column, in both passes, and `kept.width()` of the preview of find. A key of the text and the width cannot give stale rows, and one fit asks for at most five keys, under the 8 kept. Probe in `tests/work.rs`: a recap that the mock agent writes shows its rows at the next draw. The step of the agent event that sets the recap skips the fit (`unfit`, seen with a print); in the driver the answers of its commands fit the model before the draw. The defect comes back unseen when the view renders the recap at a miss of its memo with a `use` with braces: every test passes (B4D-12). |

## Checks run

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,560 passed, 8 skipped.
- `cargo test --doc`: passed.
- Real runs, temporary HOME with `music = false`, `sound = false`, `tips = false`:
  - tmux, 120 by 40: open, type, resize to 90 by 30 and through six sizes to 70 by 22. Copy with
    OSC 52; the tmux buffer got `world`. Quit: the terminal went back, no alternate screen, no
    mouse mode.
  - A relay pty that stops reading: `zendo-frames` waits in the tty write while the loop handles
    keys. A resize during the block gives a screen equal to a full redraw. A quit during the block
    saves the note and ends after the unblock, with the restore last. One `slow_frame_write`
    record of 18,390,703 µs.
  - The RESP-1 run and the panic probe of S81-2 and S81-1.
- Hand mutants of S81-3. Each source file was restored with `git checkout`; the worktree is clean.

Fix review of 9710ffce (worktree `critic-s0-r2`, detached at 9710ffce):

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,566 passed, 8 skipped.
- `cargo test --doc`: passed.
- Real runs through a relay pty in tmux, 200 by 60, temporary HOME with `music = false`,
  `sound = false`, `tips = false`, `stats = false`, a note of 3,000 lines:
  - A panic of the loop (F12 probe) with a terminal that reads: one `ESC[?1049l`, then the panic
    text only; the cursor is shown, and no mode stays on.
  - The same panic with a blocked terminal: S81-1 (rejected).
  - A quit with a terminal that reads, and a quit while the terminal blocks after an edit: the
    note is saved, "saving…" and the last frame come before the restore, nothing comes after
    `ESC[?1049l`, and zendo ends after the unblock.
  - `zendo-mock-panic writer`: S81-9 and S81-10.
  - A panic of the writer thread (probe build): S81-12; the restore is clean, with no deadlock
    on the poisoned lock.
  - The kitty keyboard pop: tmux does not report the protocol, so it was not seen.
  - SIGTERM and SIGHUP: zendo has no handler, so the default action ends it with no restore. This
    did not change in 9710ffce, and FAIL-8 covers errors and panics only.
  - The give-up at the exit limit was not run in the real program. No real write hangs, and
    `a_quit_of_the_loop_ends_within_one_limit` runs it in the loop.
- 12 hand mutants against the related tests after a control run (44 passed); all killed (see the
  fix review). Each file was restored with `git checkout`; the probes were removed, and
  `cargo clean` ran in the worktree.

Fix review of be76a21c and c6ad4070 (worktree `critic-s0-r3`, detached at c6ad4070):

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,577 passed, 8 skipped.
- `cargo test --doc`: passed.
- Real runs through a relay pty in tmux, 200 by 60, temporary HOME with `music = false`,
  `sound = false`, `tips = false`, a note of 3,000 lines; probe builds with a panic on F12, with a
  switch to the fallback to stdout, and the build of 9710ffce for the times:
  - A panic while the terminal blocks, with the Tty and with the fallback; a normal quit; a quit
    while the terminal blocks after an edit; a resize during a block; a mouse copy after a resize;
    zendo under `script`; the flags of the open files; the CPU of the writer while blocked.
  - RESP-1 with `stats = true`: a terminal that reads, and one that reads 64 bytes each 20 ms.
  - The bell was not rung in a real run (it needs the end of an agent turn); it takes the same
    path as the OSC 52 copy, and the program test sends bells.
- 15 hand mutants after a control run of the related tests (171 passed): 12 killed; survivors
  S81-13, S81-14, and the lock held during the 5 ms sleep. Each file was restored with
  `git checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Review of e7b34751 (worktree `critic-s0-r4`, detached at e7b34751):

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,590 passed, 8 skipped.
- `cargo test --doc`: passed.
- Real runs in tmux, 200 by 60, temporary HOME with `music = false`, `sound = false`,
  `tips = false`, `stats = true`, `--mock`, a note of 3,000 lines and 30 small notes:
  - The build of e7b34751: keys, page-downs, two resizes, an idle time of two minutes, a key,
    and a quit. The log has `slow_cycle`, `slow_update` and `frame_writes` records with `at`,
    `zendo`, `os`, `pid` and `kind` (BUDGET-7, TELEM-6), and message types only (BUDGET-4,
    TELEM-7). There was one `frame_writes` record for each minute with writes, 29 to 88 writes,
    up to 56 centroids and up to 909 bytes. The last minute was written at the quit. The digest
    of an idle minute came at the next key, 2 minutes later (S81-19). The record counts are in
    S81-18.
  - A probe build, with a budget of 0 and the time outside `update` and `view` in each record:
    S81-17.
- Probe test of the digest (removed): 100,000 values sorted down, alternating between the ends,
  all equal, two values, values near 1e15, zeros, log-normal sets of 60, 3,600 and 1,000,000
  values, and 200 sorted batches of 500. Each had 57 to 71 centroids (at most 100), the counts
  summed to the number of values, and the means were in order. For log-normal times, the rank
  error from p0.1 to p99.9 was 0.14 percentage points at most (3,600 values) and 0.06 (1,000,000
  values). No NaN can come from a `Duration`. The merge bound of the comment holds: two neighbors
  that did not merge span more than 1 of k1 together.
- `RefCell` of the budget: `updated` and `viewed` drop their borrow before `measure`. No caller
  holds the borrow of `services` across `send_at` (`service_messages`, `screens` and `term_news`
  return values), so no path borrows twice. The cost is two `Instant::now` and one `BTreeMap`
  entry for each `update`.
- 14 hand mutants after a control run of the related tests (91 passed): 9 killed; survivors in
  S81-16. Each file was restored with `git checkout`; the probes were removed, the tmux server
  was killed, and `cargo clean` ran in the worktree.

Review of c61aec62 (worktree `critic-s0-r5`, detached at c61aec62):

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,591 passed, 8 skipped.
- `cargo test --doc`: passed.
- `keys_change_the_screen_while_services_are_slow`, 20 runs: 10 beside a first full
  `cargo nextest run` and 10 beside a second one (2,591 passed), all passed. In the first full
  run, 18 tests of `chat_flows` and `chat_history` failed with "failed to exec", because a
  concurrent `cargo nextest` of the loop relinked them. That was the setup of the probe, not the
  code. The second round ran the test binary directly. Key frame 2.7 to 21 ms after the key, key
  cycles 1.5 to 12.6 ms (debug).
- Probes, removed: the frames before and after each key. The text of each key is not in the frame
  before it, so no step passes on an old frame. `j` changes no cell and moves the cursor (S81-32).
  The commands of the keys are listed in S81-31.
- Parallel safety: `STATS` is a folder of the test (`test_folder::own`, named by the test) and is
  removed at the start and the end. Under nextest each test has a process and a folder of its
  own. Under `cargo test`, `#[serial(shown)]` keeps the tests that share `STATS` and the frame of
  the mouse apart. No finding.
- Hand mutants after a control run: a sleep before `OpenDocument` on the loop of 300 ms and 900 ms
  survives, and one of 2 s is killed (S81-30). A look on the loop survives, and so does a find walk
  on the loop (S81-31). A sleep of 300 ms in `update` of `j` is killed. A sleep of 30 ms survives
  (S81-34), and so does a `j` that does nothing (S81-32).
- A pty probe for S81-33, removed. Each source file was restored with `git checkout`, and
  `cargo clean` ran in the worktree.

Fix review of f680cf15 (worktree `critic-s0-f10`, detached at 78ba6065, whose parent is f680cf15):

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,597 passed, 8 skipped.
- `cargo test --doc`: passed. `cargo test -q --lib runtime::exit::tests` 3 times: 20 passed each
  time.
- The ADR: word count, front matter, sections and claims checked against `src/runtime/tty.rs`,
  `terminal_panic.rs`, `terminal_modes.rs`, `terminal.rs`, `frames.rs` and the named tests.
- 4 hand mutants after a control run, each with the related tests (`runtime::`,
  `program_terminal`, `responsiveness`): K1 (`shows` one less), K2 (always the fallback) and K3 (no
  `O_NONBLOCK`) killed; K4 (the terminal of the frames on stdout) survives 3 runs (S81-35). Each
  file was restored, and `cargo clean` ran in the worktree.

Fix review of 3843055c, 077ad2fa and b9199584 (worktree `critic-s0-f12`, detached at 72b3a714),
while other agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,611 passed, 8 skipped (two runs; a third without the
  keys test, beside its timed runs: 2,610 passed).
- `cargo test --doc`: passed.
- `cargo tree -i termion` and `cargo tree -e features -i ratatui`: termion is not in the graph; the
  feature `unstable-backend-writer` is the only change.
- Probes in `pty_tests.rs` (removed): open and close 50 terminals with a waiting paste and 50 shells,
  10 programs that end while the paste waits, a grandchild that keeps the terminal open, the
  threads, open files and `wchan` after 10 s (S81-37); ctrl-c behind a paste; the answer to
  `ESC[6n` after a paste (S81-38); 50 MB queued for a program that never reads.
- `keys_change_the_screen_while_services_are_slow`: 10 runs beside a full `cargo nextest run`, and
  10 more with the times printed beside another one: all passed; frames at most 15.7 ms after the
  key, cycles at most 14.5 ms.
- Hand mutants after a control run of the related tests (terminals: 101, `runtime::` with
  `program_terminal` and `responsiveness`: 179): A1, A3, B1, B1b, B2, B3, B4, B5 and K4 killed; A2
  (S81-38) and K5 (no defect) survive. Each file was restored with `git checkout`; the probes were
  removed, no tmux session was used, and `cargo clean` ran in the worktree.

Review of 93ce7e79 and 42c70ea7 (worktree `critic-s0-p1`, detached at 42c70ea7), while other
agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`: no warning.
- `cargo nextest run --no-fail-fast`: 2,620 passed, 8 skipped.
- `cargo test --doc`: passed.
- A differential probe outside the repository, with the old char diff of the parent and the new byte
  diff, debug assertions on: 4,000,000 random cases in 8 seeds (short texts of chars with the same
  first or last bytes, mutations near the ends and near the 4 KB edges of texts of 1,500 to 5,500
  chars, repeated units), and the fixed cases `""`/`""`, `""`/`x`, `é`/`è`, `😀`/`😁`, `\r\n`/`\n`
  and `©é`/`éé`. No difference, and each operation makes the new text. The probe finds the mutant of
  S81-43 at once.
- Release measurements in a temporary integration test, through `commands_of` and a draw at 120 by
  40, keys PgDn, `i`, `x`, `esc` and PgDn, three rounds each: paragraphs of 10,000 and 100,000
  lines after a blank line, after `## B`, after `- an item` and after `> a quote`, 10,000 and
  100,000 identical lines, 100,000 lines of Rust, and 200 lines of 20 kB each. The numbers are in
  C31, C31b and S81-42. The 200 long lines: `i` 114-120 ms and `x` 190-197 ms in `update`, a cost
  of long lines and not of the cut.
- Probes of the render in a temporary integration test: markup across a cut in `render` and
  `render_live` (S81-40), and the blocks after an edit of the line after a cut.
- The constants `LONG` 2, `LONGEST` 4 and one line in two picked: the markdown, editor and kept
  tests (243) with the default seed, and the four properties named in C31b with the seeds 11, 22,
  33, 44, 55 and 66.
- Hand mutants after the control run, each with the related tests (`ot`, the history and undo: 42;
  the markdown tests and `long_paragraph`: 118): M1 (`join` joins at a cut), M2 (no check of the
  first line of the block), M3 (no cut at `LONGEST`) and M4 (`LONG` 1) killed; the two block
  compares of S81-43 survive. Each file was restored with `git checkout`; the probes were removed,
  and `cargo clean` ran in the worktree.

Fix review of b913c022 and 901af552 (worktree `critic-s0-f13`, detached at 901af552), while other
agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  2,620 passed, 8 skipped. `cargo test --doc`: passed. `cargo test -q --lib
  runtime::exit::tests`: 20 passed.
- Probes in `src/session/pty_tests.rs` with a byte counter in `read_output`, real terminals: the
  paste of 85,001 bytes, 1 MB of output at the end of a program (5 rounds), the CPU of an idle and
  of a blocked terminal over 5 s, the echo time of 60 keys, 50 open and close cycles in five
  shapes with the threads and the descriptors, the flags of the master. The numbers are in the
  rows of S81-37 and S81-38.
- Hand mutants after the control run: no `alive.store` in `Drop for Cli` (the S81-37 test passes,
  the probe fails: S81-44); the answers written to the terminal at once (the `session::pty` tests
  pass: S81-46); the two block compares of S81-43 (both fail the new test). Each file was restored
  with `git checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Review of acec49c1 and fix review of 2d2b34d7 (worktree `critic-s0-f14`, detached at 2d2b34d7),
while other agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  2,623 passed, 8 skipped. `cargo test --doc`: passed. `cargo test -q --lib
  runtime::exit::tests`: 21 passed.
- A differential probe in `change_tests.rs` against a copy of the search (C34 row).
- Hand mutants after the control run: the check of the order on the old lines (whole suite: only
  the time test fails, S81-47); no `alive.store` in `Drop for Cli` (killed); the answers written
  to the terminal at once (killed). `cargo test -q --lib session::pty::tests` 5 times on the
  clean code and 3 times with the tests of 315b0d93 (S81-48). Each file was restored with `git
  checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Review of 127a9076 and edd9f666 and fix review of ffc703b7 (S81-47, S81-48), in the worktree
`critic-s0-f15` (detached at ffc703b7), while other agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,631 of 2,632 tests passed, 8 skipped; one abort of
  `page_up_from_the_end_shows_every_line` ("free(): invalid size", the known fault of the machine)
  passed alone. The doc tests pass. `cargo test -q --lib session::pty` 5 times: 5 passed each.
- Probes: in `music/mod_tests.rs`, a restart with the old control reporting after it, and 20,000
  rounds of two reports at once (S81-49); in `setup/sync/mod_tests.rs`, a callback registered
  1.2 s after the start of a syncer on a repo with no remote; in `telemetry/mod_tests.rs`, `due`
  after a failed write (S81-50).
- The real binary in tmux with a temporary home (`music = false`, `sound = false`): Enter at
  columns 0 and 2 of an indented line and after a tab indent in a code file (C32, S81-51). Some
  starts ignored every key after the tips window (the input thread read them; a resize redrew;
  `ctrl-q` did not quit; no music question on the screen); the binary of 2d2b34d7 did the same 3
  of 3 times with the same keys, and both closed the tips with Enter in each of 25 clean starts.
- Hand mutants after the control runs: the order check on the old lines (killed by the new test of
  S81-47), no `alive.store` in `Drop for Cli` (killed). The files were restored with `git
  checkout`; the probes were removed, the tmux server was killed, and `cargo clean` ran in the
  worktree.

Review of eef82e35 (8.5b) and fix review of ed5948c3 (S81-51, S81-52, S76-40) and 90cdaa97
(S81-49, S81-50), in the worktree `critic-s0-g1` (detached at 90cdaa97):

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  2,649 passed, 8 skipped. `cargo test --doc` and `cargo test -q --lib session` (82): passed.
- Probes with real terminals in a test module of `session`: a fake Claude Code started by
  `Sessions::open` that writes the state and the messages through `$ZENDO_STATE` and
  `$ZENDO_MESSAGES`; `/bin/sh` with `put`; a program that prints for 1.5 s before its shell; a
  program that exits with 3; `stop_all` and a new shell in the same slot; 20 `Cli` at once
  (threads, fds, CPU, zombies); a child test process that stops a program that ignores `SIGHUP`
  and exits (S81-53). `Telemetry::due` with a writer that blocks (S81-55). In
  `files_apply_tests.rs`, operations under the target of a held move (S76-41).
- Hand mutants after the control runs: no read at the 10th look (survives, S81-54); `goes_under`
  as an equal name (killed by `a_folder_operation_on_the_names_of_a_waiting_move_waits_for_it`);
  the state of the music read before the lock (killed in 2 of 3 runs). The files were restored
  with `git checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Review of bc29fa36 (8.5c) and f41018df (S13a step 3), in the worktree `critic-s0-g2` (detached
at f41018df), while other agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  2,652 passed, 8 skipped, three times (once alone, twice under the load of the runs below).
  `cargo test --doc`: passed.
- Load: `an_idle_loop_does_not_wake` 10 times beside a full `cargo nextest run`: 10 passed. The
  test files that f41018df changed and the tests of `runtime::terminal` (126 tests) 5 times beside
  it: 4 clean runs; in one, `keys_change_the_screen_while_services_are_slow` (not changed by
  these commits) missed its frame within 100 ms at line 321; it passed 5 of 5 alone after.
- The real binary in tmux with a temporary home (`music = false`, `sound = false`, the mock agent
  as the agent): 3 min idle at the start (the tips, the flash of a new version), then 4 min in a
  turn whose agent was stopped with `SIGSTOP` in a tool step, with screens every 10 s and the
  voluntary context switches of each thread; `strace` of the loop thread; the telemetry log
  (`frame_writes` and the times of its file); widths 160, 250 and 400 (S81-62); `SIGCONT` and
  the end of the turn; quit with `ctrl-q`.
- Hand mutants after a control run of 13 related tests (all passed): a poll of 250 ms back in the
  loop (killed by `an_idle_loop_does_not_wake`); `due` without the log (killed by
  `a_telemetry_write_comes_while_idle`); `Minutes::ends` at the start of the minute (killed by
  `an_idle_loop_does_not_wake`); the pause of a run of tabs 100 times longer (killed by
  `the_first_tab_goes_to_the_sister_pane_of_the_chat`); no answer in the work in flight (killed
  by `an_action_waits_for_the_work_that_it_started`); the second question removed from
  `an_error_of_the_light_model_shows_once` (killed). One build hit an internal compiler error
  ("uninterned StableCrateId") twice from a broken incremental cache of `read_window_marks`; it
  built after that cache was removed. The files were restored with `git checkout`; the probes
  were removed, the tmux server was killed, and `cargo clean` ran in the worktree.

Fix review of 6b81deb9 (S81-53 to S81-57, S76-41) and review of 2fe7e499 (S13a step 4), fc119ed0
(8.3a) and 8f73963a (8.3b), in the worktree `critic-s0-g3` (detached at 8f73963a):

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast
  -j 16`: 2,668 passed, 8 skipped. `cargo test --doc`: passed. `cargo test --test traceability --
  --nocapture`: passed.
- Probes in `session/mod_tests.rs` with real terminals: five terminals (bash with a background
  job, bash that ignores `SIGHUP` with a background job, bash with a foreground python that ignores
  `SIGHUP`, bash with `vim -n`, a script as the program with a child that ignores `SIGHUP`), then
  `Sessions::finish` with a limit of 2 s (S81-70); five shells for 5 idle seconds and after
  `finish`: threads, fds and CPU (S81-56). The processes left were killed by the probe.
- Probes in `tests/write_conflicts.rs` (the screen while `WriteNote` waits, S76-45) and
  `tests/keymap_hints.rs` (the keys of the 248 actions after the keymap file of 2fe7e499).
- Hand mutants after the control runs, each with its related tests: in `stops.rs` no group kill
  and no pid kill (survive, S81-71), no wait (killed); `next_after` and the gone writer (killed);
  no read at the tenth look (killed); `goes_under` without the new clause (killed); `init` that
  ignores `measured` and `MusicOutput` ignored (killed); `Latest` with any ticket and with no
  cancel (killed); a failed write marked as saved (killed); a delete in `update`, a dropped answer,
  a dropped failure (killed); the delete taken as done at the decision (survives, S76-46); a run
  of tabs on the clock (survives, S81-73); the view that renders the whole text (killed by
  `read_mode_draws_only_the_window`) and the head rows (survives, S81-72). Each file was restored
  with `git checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Fix review of f5658675 (S81-60, S81-62, S81-63) and b7802096 (S81-62, S81-70 to S81-75, S76-45,
S76-46), in the worktree `critic-s0-g4` (detached at b7802096):

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast
  -j 16`: 2,675 passed, 8 skipped. `cargo test --doc`: passed. `cargo test --test traceability`:
  passed.
- Probe in `tests/activity.rs`: the status line of a quiet turn with a long step at 230 s, 1,230 s
  and 6,500 s, at 100 to 400 columns (S81-80).
- Probe in `session/mod_tests.rs` with real terminals: `/bin/sh` after `set +m`, a program script
  with a child, and an interactive bash, each with a command that ignores `SIGHUP`, then `finish`
  with a limit of 2 s (S81-82). The processes left were killed by the probe.
- Real binary in tmux, 120 by 30, temporary HOME with `music = false`, `sound = false`,
  `tips = false`, `--mock`: typing, two autosaves and `esc`, with the raw output of the pane
  (S76-50); quit.
- Hand mutants after the control runs, each with its related tests: the delete taken as done at
  the decision (killed by the three tests of S76-46); the view renders markdown (killed) and the
  view renders code (survives, S81-83); `TabRun::step` on the clock (killed); no
  `kill_foreground` (killed); no `kill_process_group` in `Stopped::kill` (survives, S81-71); no
  drop of the step (killed); the `quiet` timer none (killed); `draw_saving` only at a quit
  (killed); 150 ms on the loop before `OpenDocument` (killed, by the cycle check). Each file was
  restored with `git checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Fix review of d5e5bdee (worktree `critic-s0-g5`, detached at b7802096):

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast
  -j 16`: 2,675 passed, 8 skipped. `cargo test --doc`: passed.
- Hand mutants on the tests of `budget`, `digest`, `terminal`, `executor`, `exit` and `telemetry`
  (135 tests), the survivors again on the whole suite: M1, M4, M5 in `minute_of`, the sum rule,
  no `waits`, no limit, no flush in `finish` and no wake for `due` killed; M5 in `written` and M14
  (two forms) survive (S81-16).
- Unit probe of `Budget` (removed): twelve slow updates in one cycle (S81-90).

Fix review of ba21fe80 (S81-70, S81-71, S81-74, S81-75, S81-80, S81-81, S81-83, S81-84, S76-50),
in the worktree `critic-s0-g6` (detached at ba21fe80):

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast
  -j 16`: 2,681 passed, 8 skipped. `cargo test --doc`: passed. `cargo test --test traceability`:
  passed.
- Probes in `session/mod_tests.rs` with real terminals and processes that `setsid` made group
  leaders: a group of another session stored as the foreground of a stop, with and without the
  copy of the master (stays); a reaped stop whose pid another group leads (killed, S81-100); a
  `nohup` job of an interactive shell (stays); a `nohup` child of a program script and a command
  after `set +m` (killed, S81-101). Each probe killed what it started.
- Probe in `tests/activity.rs`: `draw_alone` 4,000 s to 10,100 s after the quiet wake (S81-102).
- Hand mutants after the control runs: no `getsid` check (all session tests pass, S81-104); no
  `kill_process_group(pid)` (killed); no `retain(Stopped::left)` (killed); `draw_read` calls
  `code::render` (killed) and `code::inked` (survives, S81-83); `saving_shows` with no quit
  (killed by four tests of `runtime::exit`). Each file was restored from its copy; the probes were
  removed, and `cargo clean` ran in the worktree.

Fix review of fd6885d9 (S81-16, S81-90, S75-14, S74-36) and a61b4f9c (S81-81, S81-100, S81-101,
S81-104), in the worktree `critic-s0-r1` (detached at d0d42089):

- Control run of `--lib` `runtime::`, `core::docs` and `session::` (113 tests in the first filter):
  passed.
- Hand mutants on `runtime::` and `core::docs` (240 tests): M5 in `written`, M14 as a constant and
  as `max`, no `!kept`, no `slow_dropped` at the end, `dropped` only over 100, no drain in
  `Loads::written`, a drain that drops the written text too: each killed.
- Hand mutants on `session::` (65 tests): the stops.rs of a61b4f9c^ (killed by 2 tests), `left`
  that keeps each stop (killed), `ours = true` (killed); the old `left` alone, a kill of the pid
  after the reap, no `retain` in `finish` (survive, no defect: no reused id can be reached); a kill
  of the group of the pid in `kill` (survives, S81-110).
- Probe in `session/mod_tests.rs`: a program that ignores the hang-up with a `nohup` child, and
  `finish` with no wait (S81-110). Each file was restored with `git checkout`; the probe was
  removed, and `cargo clean` ran in the worktree.

Fix review of 3f9d860f, in a worktree at 3f9d860f:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run -j 8`: 2,692 passed,
  8 skipped. `cargo test --doc`: passed.
- Hand mutants: `mark_changed` with `edit` and no ticket, the timer "status room" filtered to
  none, a kill of the group of the pid in `Stopped::kill`, `type_names` that finds nothing: each
  killed by its new test. Calls of `code::inked`, `highlight::file_pieces`, `delta::rows` and
  `delta::unified` at the start of `draw_read`: each killed. A call of `delta::rows` at the start
  of `draw_delta`: survives all 101 tests of `--lib core::ui` (S81-83).
- Probes in `tests/core_update.rs`: the types of the core with a ticket and the variants that
  they decide (only `WasRead`); each `Msg::` that a file of `src/runtime` sends and the check does
  not read (S81-120). Each file was restored from a copy; the probes were removed, and
  `cargo clean` ran in the worktree.

Fix review of edd21a84 and ace6a072 (S81-83, S81-120, S81-121), in a worktree at ace6a072:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run -j 8`: 2,696
  passed, 8 skipped.
- Hand mutants: a call of `delta::rows(&delta::compute(..), 80)` at the start of `draw_delta`
  (killed by `the_view_calls_no_renderer` and `the_view_names_no_renderer`); the reason of
  `Procs` taken out of the list (killed); the recap rendered by the view at a miss of its memo,
  through a `use` with braces (survives every test, B4D-12 of `2026-12-08-tea-84-tests.md`).
- Probe in `tests/work.rs`: a recap that the mock agent writes shows its rows at the next draw;
  a print in `step` showed that the step that sets the recap skips the fit. Each file was restored
  from a copy in `/tmp`; the worktree is a clean ace6a072.
