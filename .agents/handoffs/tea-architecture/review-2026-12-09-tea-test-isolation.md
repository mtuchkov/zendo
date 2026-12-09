---
status: "completed"
date: "2026-12-09"
scope: "commit 3b7465b7: the terminal tests of the library get a terminal and a stats folder of their own; the fixes in 4d4b2275"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the isolation of the terminal tests

The review covers commit 3b7465b7. Under `cargo test --lib`, the tests of `runtime::terminal`
shared two things of the process: the one terminal lock `GIVEN`, and the telemetry folders
`STATS` and `IDLE_STATS`. In a test build, `Restore::given` now returns a terminal of the thread
of the caller, and `stats`/`idle_stats` make a folder for each test with `test_folder::temp`.
Result: the change removes the shared state and leaves the program build unchanged. Two low
findings remain: the test build splits the lock of the writer from the lock of the way back, and
the new test names requirements that it does not verify. A third finding is outside the commit:
the full `cargo test --lib` still fails, now in two tests of `runtime::exit`, from a timing
window under load.

## Scope

Reviewed: `src/runtime/terminal_panic.rs`, `src/runtime/terminal_tests.rs`, and their callers:
`src/runtime/terminal.rs`, `src/runtime/terminal_frame.rs`, `src/runtime/terminal_start.rs`,
`src/runtime/terminal_frame_tests.rs`, `src/runtime/terminal_scenario_tests.rs`,
`src/test_folder.rs`, `src/main.rs`, and `src/bin/zendo-mock-panic/main.rs`.

Not reviewed: the time bounds of the tests, which the commit does not change.

The review checked these points, with no defect:

- The program build is unchanged. `OWN_GIVEN` and its branch in `given` are `cfg(test)`. The
  `cfg(test)` flag is set only when the library itself is the test harness. `src/main.rs`,
  `zendo-mock-panic` and the integration tests in `tests/` link the library without it, so they
  use the static `GIVEN`, as before.
- Each loop gets the terminal of its own test. `Screen::new` calls `Restore::given` on the
  thread that polls `run_on`. Each `#[tokio::test]` here uses a runtime of the current thread, so
  that thread is the thread of the test. libtest runs each test on a new thread, also with
  `--test-threads=1`, so the thread-local value is new for each test.
- The script threads of `idle_loop` and `recorded` do not call `given`, `stats` or `idle_stats`.
  `a_telemetry_write_comes_while_idle` passes the path to its script, which is correct:
  `test_folder::tag` hashes the name of the thread, and the script thread has no name.
- A writer thread that a test leaves blocked keeps only its own `Arc` of the lock of the ended
  test. No later test takes that lock.
- `stats()` and `idle_stats()` are called on the test thread in each test and in each `begin_*`
  function: `begin` runs inside `run_on`, on the test thread. The repeated calls return the same
  path; `test_folder::own` locks and cleans it only at the first call.

## Findings

| ID    | Severity | Location                              | Finding                                                                                              | Requirement | Outcome |
| ----- | -------- | ------------------------------------- | ---------------------------------------------------------------------------------------------------- | ----------- | ------- |
| TIS-1 | low      | `src/runtime/terminal_panic.rs:54`    | In a test build, the writer holds `OWN_GIVEN`, but the way back of `Restore` takes `GIVEN`.           | FAIL-8      | fixed (4d4b2275; fix review accepted) |
| TIS-2 | low      | `src/runtime/terminal_tests.rs:467`   | The new test names FAIL-8 and FRAME-1, but it verifies only a property of the test build.             | -           | fixed (4d4b2275; fix review accepted) |
| TIS-3 | medium   | `src/runtime/exit_tests.rs:1311`      | `all_answers` takes 300 ms of silence as the end of the answers; under load two exit tests fail.     | -           | fixed (4d4b2275; fix review accepted) |
| TIS-10 | low     | `src/session/mod_tests.rs:166`        | The doc comment of `alive` now heads `ignores_the_hang_up`; `alive` has none. New in the review of 4d4b2275. | -           | fixed (d133f223; fix review accepted) |
| TIS-11 | low     | `src/runtime/terminal_tests.rs:487`   | `the_way_back_takes_the_terminal_of_the_writer` checks the flag `back`, not that `restore` runs with the lock of the terminal; `let _ = given.give_back(..)` passes every test. New in the review of 4d4b2275. | FAIL-8      | fixed (d133f223; fix review accepted) |
| TIS-12 | low     | `src/setup/config/change_tests.rs:48` | `freed` is a copy of the one in `src/atomic/backup_tests.rs`, and this copy names no holder on failure. New in the review of 4d4b2275. | -           | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| TIS-13 | low     | `src/agent/api/cli_tests.rs:7`        | `mock_claude` writes a script and runs it at once; a program that another test starts holds the open file between its fork and its exec, and the run fails with "text file busy". Outside 4d4b2275. | -           | fixed (d133f223; fix review accepted) |
| TIS-20 | medium  | `tests/write_mode_copies.rs:136`      | `a_draw_of_write_mode_copies_no_note` failed in 1 of 2 recorded runs of the full `cargo nextest run` at d133f223 and passes alone. Outside d133f223. | BUDGET-1    | fixed (f67ae327; fix review accepted) |

### TIS-1: two locks in a test build

`Restore::given` returns `OWN_GIVEN` in a test build. The hook of `Restore::arm`
(`terminal_panic.rs:54`) and `Drop for Restore` (`terminal_panic.rs:70`) still call
`GIVEN.give_back` directly. In a test build, the way back therefore does not wait for the
writer and does not stop it. The comment of `GIVEN` (`terminal_panic.rs:17`) says that the writer
and the way back share it; that is false in a test build. No test of the library arms `Restore`
today, so no test passes wrongly now. A later test of the way back with a loop would pass
without the lock that FAIL-8 needs.

Suggested fix: let the hook and `drop` take the lock through `Self::given()`, for example
`let given = Self::given(); let _terminal = given.give_back(WRITE_IN_FLIGHT);`. The program
then uses `GIVEN` everywhere, and a test build uses one lock of the thread for the writer and the
way back. Both run on the thread of the loop: the hook acts only for that thread.

### TIS-2: the new test names requirements that it does not verify

`each_test_thread_has_a_terminal_of_its_own` checks that two threads of a test build get two
locks. That is a property of the test harness, not of FAIL-8 or FRAME-1. AGENTS.md says that
tests name the requirements that they verify. The names add no coverage either: other tests
already name FAIL-8 and FRAME-1.

Suggested fix: remove the IDs from the comment, and name the rule that the test serves: the
tests of AGENTS.md (each test runs in parallel with every other test).

### TIS-3: the full library run fails in the exit tests

The commit does not change this code, but the commit makes it visible. The full
`cargo test --lib` failed in 3 of 3 runs at 3b7465b7, each time in the same two tests:

- `runtime::exit::tests::a_title_move_there_back_and_there_again_goes_to_the_runtime`, at
  run 16 or 17 of 20: "a move still waits after all answers" (`exit_tests.rs:1428`).
- `runtime::exit::tests::four_title_moves_end_at_the_last_name`, at run 16 of 20
  (`exit_tests.rs:1546`).

Evidence that this is a timing window and not shared state:

- With the parent versions of the two changed files, the full run failed in the terminal tests
  (2 of 2 runs), and the two exit tests passed.
- At 3b7465b7, with `runtime::terminal::tests` skipped, or with only
  `a_blocked_terminal_does_not_stop_the_loop` skipped, the full run passed (5 of 5 runs, apart
  from unrelated flakes of `session::` tests in 2 runs).
- The exit tests together with `a_blocked_terminal_does_not_stop_the_loop`, with no other load,
  passed. `cargo test --lib runtime::` passed 3 of 3 runs.

`all_answers` (`exit_tests.rs:1311`) ends when no answer comes for 300 ms. When the terminal
tests now run to their end, the load of the full suite comes at another time, and a move answer
on the real disk (`/tmp` is on xfs here) can come later than 300 ms. The test then asserts on a
move that is still on its way.

Suggested fix: let `all_answers` wait for a state, not for silence: take answers until the app
has no move and no write in flight, with a deadline of some seconds. The assertion `!waits` then
checks that the moves end within the deadline, which is still the point of B4B-220 and B4B-242.

### TIS-10: a doc comment on the wrong function

4d4b2275 put `ignores_the_hang_up` between the doc comment of `alive` and `alive`. The doc
comment of `ignores_the_hang_up` now starts with "The process `pid` is there and not a zombie,
after a moment for a kill to land", which describes `alive`. `alive` has no doc comment.

Suggested fix: move the first line back above `fn alive`.

### TIS-11: the test of the way back does not check the lock

`Restore::given_back` says that `restore` runs with the lock of the terminal, after a write in
flight ends (FAIL-8, S81-1). The new test checks only that the terminal is back (`is_back`) during
`restore`, and that `hold` gives nothing after it.

Hand mutant W1: `let _ = given.give_back(WRITE_IN_FLIGHT);` in `given_back`. The guard then drops
at once, and a write in flight can go out during `restore`. W1 passes
`the_way_back_takes_the_terminal_of_the_writer`, all 273 tests of `runtime::` (nextest), and the 11
tests of `tests/program_terminal.rs`. The gap was there before 4d4b2275, but the new test is the
one that names this rule.

Suggested fix: in the test, check from `restore` that the writer cannot take the lock, for example
a thread that calls `writer.hold()` and must not return while `restore` runs (a channel with a
timeout of some 100 ms), or a `#[cfg(test)]` `Shared::is_held` that tries the lock.

### TIS-12: two copies of `freed`

`src/atomic/backup_tests.rs` and `src/setup/config/change_tests.rs` each define the same `freed`,
with the same comment. Only the first one prints `holders(&locks)` on failure, so a failure of
`the_backup_of_a_running_write_is_not_left` does not name the process that holds the lock.

Suggested fix: one `pub(crate)` `#[cfg(test)]` helper beside the lock, for example in
`src/atomic/lock.rs` or a test helper module of `atomic`, with `freed` and `holders`, used by
both tests.

### TIS-13: a script that another test holds open for writing

`cargo test --lib` at 4d4b2275 failed in 1 of 4 runs, in
`agent::api::cli::tests::claude_auth_status_tells_the_login` (`cli_tests.rs:89`,
`assertion failed: api(&yes).usable()`). The other 3 runs passed, 2116 tests each.

`mock_claude` writes the script with `fs::write` and the test runs it right after. A thread of
another test that starts a program at that moment forks with the open write descriptor of the
script. Until the exec of that program closes it (`O_CLOEXEC`), the kernel refuses to run the
script (`ETXTBSY`). `cli::logged_in` takes the failed start as "not logged in". This is the same
window that 4d4b2275 names for the lock files. The program has no such window: zendo does not run
a file that it wrote.

Suggested fix: let `mock_claude` wait until the script runs, for example a loop of up to 10 s that
runs `<path> auth status` until the start does not fail with `ETXTBSY` (as `freed` does for the
lock), or let the helper write the script in a process of its own (`sh -c 'cat > path'`), whose
descriptor no thread of the tests can copy.

### TIS-20: the allocation test of a draw fails under the load of the full check

At d133f223, `cargo nextest run` (all tests, `-j 8`) failed in 1 of the 2 runs whose summary
was recorded, in
`zendo::write_mode_copies a_draw_of_write_mode_copies_no_note` (5.4 s). The other 3129 tests
passed. `cargo nextest run --test write_mode_copies` passed 3 of 3 runs. The log of the failed
run was not kept, so the failed assertion is not known. The test compares the bytes that one
draw allocates for a note of 20,000 and of 80,000 paragraphs, with a counter of the thread
(`ALLOCATED`), so the allocations of other threads do not count. A difference under load
therefore comes from work in the draw that depends on time, for example a state that a slow
earlier step has not reached when the measured draw runs. No commit of this review touches the
test or the draw. A test that fails the full check now and then breaks the check of every
commit (AGENTS.md, Tests).

Suggested fix: run the test under CPU load until it fails, and print both counts and the screen in the assertion messages. Then let the measured
draw start from a settled state: a draw and a `settle` before the measured draw, or a check that
names the state that the two draws must share.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| TIS-1 | 4d4b2275: `Restore::given_back` takes the terminal through `Self::given()`; the hook and `drop` call it; `GIVEN` is `cfg(not(test))`; test `the_way_back_takes_the_terminal_of_the_writer` | a critic with a new context that did not write the fix | accepted | Fix review of 4d4b2275: accepted. A test build has no `GIVEN` any more, so no code of the test build can give back another lock than the one of the writer: the compiler checks it. The program build uses `GIVEN` for the writer and the way back, as before. The hook runs only on the thread of the loop, which is the thread whose `OWN_GIVEN` the writer got. The new test checks the flag but not the lock; see TIS-11. |
| TIS-2 | 4d4b2275: the comment of `each_test_thread_has_a_terminal_of_its_own` names the rule of AGENTS.md (Tests) and no requirement ID | a critic with a new context that did not write the fix | accepted | Fix review of 4d4b2275: accepted. The comment names what the test checks. FAIL-8 and FRAME-1 stay covered by other tests. |
| TIS-3 | 4d4b2275: `all_answers` takes answers until no move that went to the runtime and no write waits (deadline 10 s), then until 300 ms pass with none | a critic with a new context that did not write the fix | accepted | Fix review of 4d4b2275: accepted. `moves_waiting(true).len() == moves_waiting(false).len()` holds when no sent move waits; a held move that waits for a choice of the user does not hold the wait, and `moves_wait()` after it still sees it, so a move that the core never sends still fails the test. A move that the runtime never answers keeps the wait for 10 s and then fails `!waits`, as before. A held move that the core sends on an answer is sent in the same `update`, so the next check sees it. `cargo test --lib`: 4 runs, no failure in the exit tests; nextest `--stress-count 20` of `runtime::exit::`: 20 of 20. |
| TIS-10 | d133f223: the doc comment "The process `pid` is there and not a zombie, after a moment for a kill to land" is back above `fn alive` | a critic with a new context that did not write the fix | accepted | Fix review of d133f223: accepted. `ignores_the_hang_up` starts with its own doc comment, and `alive` has the comment that describes it. |
| TIS-11 | d133f223: `Shared::is_held` (`#[cfg(test)]`, `pub(super)`, `src/runtime/tty.rs`) tries the lock; `the_way_back_takes_the_terminal_of_the_writer` checks from `restore` that the lock is held, and after it that the lock is free | a critic with a new context that did not write the fix | accepted | Fix review of d133f223: accepted. Hand mutant W1, `let _ = given.give_back(WRITE_IN_FLIGHT);` in `given_back`: the test fails at "the restore runs with the lock of the terminal of the writer" (`terminal_tests.rs:497`). `try_lock` on the thread that holds the guard gives `WouldBlock` and does not block. `is_held` exists only in a test build. |
| TIS-13 | d133f223: the helper `program` of `src/agent/api/cli_tests.rs` writes the script with `/bin/sh -c 'printf … > path'` and sets the mode; `mock_claude` uses it; test `a_written_program_runs_while_other_tests_start_programs` | a critic with a new context that did not write the fix | accepted | Fix review of d133f223: accepted. The write descriptor lives only in the `sh` process (`printf` is a builtin, so no fork holds it), and the test process opens the file only for `metadata` and `set_permissions`, which take no write descriptor. With `program` changed back to `std::fs::write`, the new test fails in 3 of 3 runs (2, 6 and 7 of 200 programs busy); with the fix, `cargo test --lib` passes 3 of 3 sequential runs (2118 tests each). `program` is in a `_tests.rs` file, which `tests/external_programs.rs` does not scan, and that test passes. |
| TIS-30 | ab2a7d8e: `read_held` (`src/atomic/lock.rs`) holds the shared lock of `read_with` and `read_within` in a `Held`, so its `Drop` unlocks it when the read ends; test `the_end_of_a_read_lets_the_lock_go_while_a_program_holds_a_copy` | a critic with a new context that did not write the fix | accepted | Fix review of ab2a7d8e: accepted. The unlock comes after the read: `_held` is a named local, and `fs::read(path)` is the tail expression, so the bytes are read before the locals drop. Both paths that take the shared lock call `read_held`; `read` goes through `read_with`, and `hold` already used `Held`. Hand mutant M1 (`read_held` binds `shared` and does not unlock): the new test fails at "the lock is free". The new test calls `read_held` and not the two read paths; see TIS-40. |
| TIS-31 | ab2a7d8e: `a_busy_folder_in` takes a wake as capped when the last change that it heard is less than `QUIET` before the wake, and then asserts at least 800 ms after the first change and less than 2 s after the start | a critic with a new context that did not write the fix | accepted | Fix review of ab2a7d8e: accepted. "Capped" no longer depends on `CAP`. The wait sets its end to `CAP` after the time of `heard[0]`, so a correct cap gives at least 1 s and the bound of 800 ms does not depend on the load. A quiet that the machine makes gives `woke >= last + QUIET` and the scenario runs again, as before. Hand mutant C600 (`CAP` = 600 ms): `a_burst_wakes_the_look_once_when_it_ends` fails with "a busy folder wakes the look at its cap, not before: 600.07ms". |

## Checks run

### Fix review of ab2a7d8e

All at ab2a7d8e, with `-j 8`, in a separate worktree; each mutant restored from ab2a7d8e after
its run.

- `cargo test --lib`, 2 sequential runs: 2143 passed, 7 ignored, no failure, each time.
- `cargo test --test doc_limits --test traceability --test project_structure`: 4, 5 and 1 pass.
- Hand mutants: M1 (no unlock in `read_held`) fails the new read test; C600 (`CAP` = 600 ms)
  fails the burst test; R1 (`all_answers` without the check of the moves of the tree, and no
  wait for the new file to open) fails `a_new_file_in_a_folder_that_is_renamed_waits_for_a_late_rename`
  ("g/n.md is there": `(false, false)`), and the test of 20 runs on the normal disk passes. M2
  (`read_with` and `read_within` call `fs::read` in place of `read_held`): all 2143 tests pass
  (TIS-40).

### Fix review of d133f223

All at d133f223, with `-j 8`, in a separate worktree.

- `cargo clippy --all-targets -- -D warnings`: passes.
- `cargo test --lib`, 3 runs one after the other: 2118 passed each time.
- `cargo nextest run`, 3 runs: 1 passed (3130 tests); 1 failed in
  `a_draw_of_write_mode_copies_no_note` (TIS-20); the summary of the first run was not kept. `cargo test --doc`: passes.
- `cargo nextest run --test write_mode_copies`, 3 runs: 4 passed each time.
- Hand mutants, each restored from d133f223 after its run: W1 (TIS-11) fails the test of the way
  back; `program` with `std::fs::write` (TIS-13) fails the new test in 3 of 3 runs.

### Review of 4d4b2275

All at 4d4b2275, with `-j 8`, in a separate worktree.

- `cargo clippy --all-targets -- -D warnings`: passes.
- `cargo test --lib`, 4 runs one after the other: 3 passed (2116 tests); 1 failed in
  `agent::api::cli::tests::claude_auth_status_tells_the_login` (TIS-13). No failure of a test
  that 4d4b2275 touches; `the_look_does_not_wait_for_a_second_zendo` passed in all 4.
- `cargo nextest run --lib --stress-count 20 -E 'test(/^session::tests::/) |
  test(/^session::pty::/) | test(/^atomic::backup::/) | test(/^setup::config::change::/) |
  test(/^runtime::terminal/) | test(/^runtime::exit::/)'`: 20 of 20 iterations pass, 138 tests
  each.
- Hand mutants on the product side, each restored from 4d4b2275 after its run:
  - N1, the nohup sparing removed: the waiter kills the group of the program before
    `child.kill()` (`pty_io.rs`). Both nohup tests fail at `survived`.
  - P1, a sleep of 30 ms in `Cli::write` for a write over 1,000 bytes: the paste test fails,
    "the write waited 30.19 ms".
  - E1, a `Msg::Tick` after each `Msg::Key` in `on_input`: `each_event_becomes_one_message`
    fails at the timer check (the quit key gives a second timer after the burst).
  - I1, a branch of 2 s in the `select!` of the loop: `an_idle_loop_does_not_wake` fails.
  - W1 (TIS-11): survives.
- The pty bounds against S81-34. The rule of S81-34, as fixed in b9199584 and accepted: "three
  times the budget in debug builds (24 ms)", and 1 times in a release build. `budget()` of
  `pty_tests.rs` is that rule. The paste and the stop are measured on the clock that leaves out
  the waits for a CPU (TCK-1); a sleep or a block in the write still counts, as P1 shows. The ^D
  write has a bound of 1 s, which is not a budget bound: it checks only that the write does not
  wait for the program (2 s). It runs the same code path as the paste, which the budget bounds,
  so no loop work escapes a bound.
- The lock window of the lock tests. `src/atomic/lock.rs` opens the lock file with
  `std::fs::OpenOptions`, which sets `O_CLOEXEC` on Linux; the lock is a `flock` on the open
  file. A child holds the lock only from its fork to its exec. The programs of zendo start through
  `std::process::Command` or `portable_pty`, whose `pre_exec` also closes each descriptor above 2.
  So no program that zendo starts keeps a lock; no product finding. In the program the same window
  can make one `try_lock` of a look see a held lock for a moment; the next look sees the backup,
  and `lock` and `hold` try for 1 s.

### Review of 3b7465b7

All at 3b7465b7, with `-j 8`, in a separate worktree.

- `cargo clippy --all-targets -- -D warnings`: passes.
- `cargo test --lib runtime::`, 3 runs: 320 passed each time.
- `cargo test --lib`, 2 runs and 1 more for the messages: 2 failed each time (TIS-3).
- `cargo nextest run --lib --stress-count 20 -E 'test(/^runtime::terminal::tests::/)'`: 20 of
  20 iterations pass, 12 tests each.
- `cargo nextest run --lib --stress-count 20 -E 'test(/^runtime::terminal/)'`: 20 of 20
  iterations pass, 29 tests each.
- The comparison runs of TIS-3, listed there.

## Lock on drop (d70af997)

The review covers commit d70af997: `Locked` (`src/atomic/in_place.rs`) and `Held`
(`src/atomic/lock.rs`) unlock in `Drop`; the tests drop `freed` and `holders`; the burst tests
of the folder watch record what the wait heard and run a scenario again when a stall of the
machine made a quiet. Only findings of medium or high severity are reported (decision of the
user, 2026-12-09).

The review checked these points, with no defect:

- No holder shares a write lock on purpose. No code of `src` calls `try_clone` on a lock file;
  `Locked` and `Held` are not `Clone`, and each lock file is opened once for each `Locked` or
  `Held`. `flock` acts on the open file description, so the `unlock` in `Drop` frees only the
  lock of that value, and a second `Locked` or `Held` of the same file in the process has its
  own description and its own lock.
- The unlock never comes before the data is on the disk. `Locked::write_with` returns only after
  `Step::Put` (`write_all` and `sync_all`), the removal of the backup and `Step::Folder` (the
  sync of the folder). Each caller (`in_place`, `under_lock` in `src/runtime/perform_files.rs`,
  `settle` and `here` in `src/setup/sync/land.rs`, `src/runtime/perform_backup.rs`) keeps the
  `Locked` until the write, the `replace` (rename) or the read ended. The close of the file adds
  no durability, so an unlock before the close changes nothing for FAIL-2.
- Error paths and panics. On an error or a panic that unwinds, `Drop` unlocks where the close of
  the file unlocked before; a backup that a stopped write left stays on the disk for the next
  look (FAIL-7, WRITE-23). The profiles set no `panic = "abort"`; at an exit of the process the
  kernel closes the files, as before.
- The quiet time stays checked. Hand mutant Q0 (the quiet loop does not run:
  `end = Instant::now()`): `a_burst_wakes_the_look_once_when_it_ends` and
  `a_slow_write_wakes_the_look_after_it_ends` fail at the first try in `keeps_the_rule` ("the
  look woke 4.08µs after the last change that it heard"). Hand mutant Q10 (`QUIET` = 10 ms): both
  tests fail after their tries.

### Findings

| ID     | Severity | Location                                 | Finding                                                                                                  | Requirement         | Outcome |
| ------ | -------- | ---------------------------------------- | -------------------------------------------------------------------------------------------------------- | ------------------- | ------- |
| TIS-30 | medium   | `src/atomic/lock.rs:132`, `:161`         | The shared lock of `read`, `read_with` and `read_within` still lets go only when its last copy closes: right after a read, a `try_lock` of the same file sees it held while another thread starts a program. | WRITE-17, WRITE-23  | fixed (ab2a7d8e; fix review accepted) |
| TIS-31 | medium   | `src/runtime/folder_watch_tests.rs:107`  | The busy-folder scenario no longer checks the lower bound of the cap (800 ms): a cap of 600 ms passes the new test and failed the old one. | WRITE-16 (S75-1)    | fixed (ab2a7d8e; fix review accepted) |
| TIS-40 | medium   | `src/atomic/lock_tests.rs:317`           | The test of TIS-30 calls `read_held` itself: with `read_with` and `read_within` changed back to `fs::read` under the lock, every test passes. New in the fix review of ab2a7d8e. | WRITE-17, WRITE-23  | fixed (74b097fb; fix review accepted) |
| TIS-41 | low      | `src/atomic/lock_tests.rs` `copy_of_open` | The helper duplicates every fd of the process with `borrow_raw`; under `cargo test` those include the fds of other tests, which breaks I/O safety in theory. Suggested fix: read `/proc/self/fd/<n>` first and duplicate only the fd of the lock file. New in the fix review of 74b097fb. | — | skipped (deferred: the user stopped the review rounds on 2026-12-09) |

### TIS-30: the shared lock of a read stays held after the read

`read_with` and `read_within` take `try_lock_shared` on a plain `File` (`shared`) and let it go
by its close at the end of the function. This is the window that d70af997 closes for `Locked`
and `Held`: a program that another thread starts between its fork and its exec holds a copy of
the descriptor, and the lock stays held. A `try_lock` of the file in that moment gives `None`.

Evidence: a temporary probe in `lock_tests.rs` (removed after the run) ran 3000 times "take the
lock, drop it, `try_lock`" while a second thread ran `true` in a loop. At d70af997: after
`read`, 227 of 3000 `try_lock` calls found the lock held; after `lock`, 0; after `hold`, 0. With
the two `unlock` calls of d70af997 removed: 248, 66 and 35. So the fix works for the write lock
and the hold, and the read lock has the same defect, more often.

Effect: `left_backups` (`src/setup/config/change.rs:55`) reads the config through
`UserConfig::load_from`, under the shared lock in `user_locks()`, and then calls `try_lock` on the
same config in the same folder at start (`move_old.rs:280`) and in `zendo doctor`. In that window
`left_of` takes a left backup of the config for the backup of a running write and reports nothing
(WRITE-23, FAIL-7). The look of `perform_backup.rs:16` gives `Found::Busy` after a read of the
same file. The comment of `Drop for Locked` ("no look takes its backup for a write that runs")
holds only for the writes.

Suggested fix: hold the shared lock of a read in a `Held` (or call `shared.unlock()` after the
read) in `read_with` and `read_within`, and add a test as the two new ones: a copy of the
descriptor of a read, then `try_lock`. `read_with` would need a test seam that gives the copy,
for example the `between` callback with a third `ReadStep` under the lock.

### TIS-31: the busy-folder scenario lost the lower bound of the cap

Before d70af997 the scenario asserted `took >= 800 ms && took < 2000 ms`. Now
`a_busy_folder_in` sets `capped = woke >= watch.heard[0] + CAP` and asserts only
`took < 2000 ms` when it is capped. The condition uses the constant `CAP` itself, so a shorter
cap is always "capped" and passes. The burst scenario catches a cap below the 400 ms of the
burst plus `QUIET`, but not one between about 500 and 800 ms.

Evidence: hand mutant C600 (`CAP` = 600 ms). With the test file of d70af997,
`a_burst_wakes_the_look_once_when_it_ends` passes (3.8 s). With the test file of d70af997~1 and
the same mutant, it fails: "a busy folder wakes the look within its cap: 699.965287ms".

Suggested fix: decide "capped" from the heard times, not from `CAP`: the wait ended at its cap
when the last change that it heard is less than `QUIET` before the wake
(`woke < last + QUIET`); a wake with `woke >= last + QUIET` is a quiet that the machine made and
runs again. When capped, assert `took >= 800 ms && took < 2000 ms` with these literal bounds, as
before.

### TIS-40: the test of TIS-30 does not reach the read paths

The commit message says that the `try_clone` test fails without the fix. It fails only when
`read_held` itself does not unlock. The defect of TIS-30 was in the two read paths, and the test
does not run them: it takes the shared lock by hand and calls `read_held`.

Evidence: hand mutant M2 at ab2a7d8e. `read_with` (`lock.rs:162`) and `read_within` (`:133`) go
back to `fs::read(path)`, and `read_held` stays unused. All 2143 tests of `cargo test --lib` pass.
So a later change of either read path can bring back the missed config backup of TIS-30
(WRITE-23, FAIL-7) with no failing test.

Suggested fix: test through `read` and `read_within`. For example, give `read_with` a third
`ReadStep` that runs under the shared lock with access to the lock file, so that a test can take
a `try_clone` there. Let `read_within` share that path, or give it the same seam. Then assert
that `try_lock` of the file succeeds after the read while the copy stays open. Check that M2
fails the test.

### Checks run

All at d70af997, with `-j 8`, in a separate worktree; each mutant restored from d70af997 after
its run.

- `cargo test --lib`, 3 sequential runs: 2132 passed, 7 ignored, no failure, each time.
- `cargo nextest run --lib --stress-count 20 -E 'test(/^atomic::|^setup::config::|^runtime::folder_watch::/)'`:
  20 of 20 iterations pass, 248 tests each.
- The probe of TIS-30 at d70af997 and with the unlocks of d70af997 removed.
- Hand mutants Q0 and Q10 (quiet time): the burst and the slow-write tests fail. Hand mutant
  C600 (cap): see TIS-31.
