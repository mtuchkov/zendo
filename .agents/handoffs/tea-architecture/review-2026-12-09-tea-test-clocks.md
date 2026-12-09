---
status: "completed"
date: "2026-12-09"
scope: "commit 5ecc8c98: the cycle budget tests of the terminal leave out the wait for a CPU"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the clock of the cycle budget tests

The review covers commit 5ecc8c98. The commit gives the budget measurements of the loop a clock
of their own, `budget::now`. In a test that calls `budget::without_stalls`, the clock leaves out
the time that the thread waited for a CPU. The review checks that the clock of the program does
not change, that the tests still fail when the code does extra work, and that the tests stay
portable. Result: the design is sound; one defect in the order of the two reads can shorten a
measured span below its real work.

## Scope

Reviewed: `src/runtime/budget.rs`, `src/runtime/budget_tests.rs`, `src/runtime/terminal.rs`,
`src/runtime/terminal_frame.rs`, `src/runtime/terminal_tests.rs`, and BUDGET-1 and BUDGET-2 in
`docs/zendo/internals/frame-and-budget.md`.

Not reviewed: the other measurements of the runtime, which still use `Instant::now`.

The review checked these points, with no defect:

- The clock of the program does not change. The flag `WITHOUT_STALLS`, `without_stalls`,
  `without`, `stalled` and `wait_of` are all `cfg(test)`; in a build of the program, `now` is
  `Instant::now()`. The flag is thread-local and `pub(super)`, so only a test of `runtime` sets
  it, and only for its own thread. The two tests run the loop on that thread (`#[tokio::test]`
  with the current-thread runtime), and libtest and nextest give each test a new thread.
- The tests still fail on extra work. A busy loop of 30 ms after the `update` of each key, and
  then a `thread::sleep` of 30 ms in its place, each fail
  `keys_change_the_screen_while_services_are_slow` at the BUDGET-1 assertion
  (cycles of 32 to 35 ms). Time on the CPU and time asleep are both still measured; only the
  time on the run queue is left out.
- Portability. Where `/proc/thread-self/schedstat` cannot be read (macOS), the wait is zero and
  the tests measure wall time, as before the commit. A Linux kernel without `CONFIG_SCHED_INFO`
  shows `0 0 0`, with the same result. The read uses `std` only.
- The read of `/proc` is not a write of user data and starts no program; `user_data_writes`,
  `external_programs` and `code_size` pass. The change is in `src/runtime`, not in the core.

## Findings

| ID    | Severity | Location                      | Finding                                                                                              | Requirement | Outcome |
| ----- | -------- | ----------------------------- | ---------------------------------------------------------------------------------------------------- | ----------- | ------- |
| TCK-1 | low      | `src/runtime/budget.rs:52`    | `now` reads the wait after the time, so a wait between the two reads shortens the span that ends there. | BUDGET-1    | fixed (cc5b6b91; fix review accepted) |
| TCK-2 | low      | `src/runtime/budget_tests.rs:213` | `a_thread_without_stalls_measures_forward` fails for no undone part of the fix: it passes with the stall-free clock turned off and without the lift to the last time. | BUDGET-2    | fixed (e7201282; fix review accepted) |
| TCK-3 | low      | `src/runtime/budget.rs:125`   | The lift of a start to the last time can shorten a span by up to the wait of the last try of the end before it, against the comment "the span is never shorter than its work". | BUDGET-1    | fixed (e7201282; fix review accepted) |

### TCK-1: the wait is read after the time

`now` takes `Instant::now()` first and reads `/proc/thread-self/schedstat` after it. The read
opens, reads and closes a file: a window of tens of microseconds in which the thread can lose
its CPU. If the thread waits a time W in that window, the wait goes into the reading of the
time that was taken before the wait. For the end of a span, this subtracts W, which is outside
the span:

- The span is shorter than its work by W. Under load, W is one or more time slices (several
  milliseconds). A cycle that does more work than the budget allows can then pass the BUDGET-1
  check of `keys_change_the_screen_while_services_are_slow`.
- The clock is not monotonic: a later reading can be earlier than the reading before it. A span
  then saturates to zero. `a_slow_terminal_is_not_in_the_budget` asserts `view > 0`
  (`src/runtime/terminal_tests.rs:229`); a wait at the end of the view longer than the view
  fails this assertion. This is a new way for the test to fail on a loaded machine.

The other order (the wait first, then the time) has the opposite error at the start of a span.
Neither order alone is exact.

Suggested fix: read the wait before and after `Instant::now()`, and take the time only when
both reads are equal; retry a few times, then take the reading with the later read. Add a unit
test of the pure part (for example a function that gets the reads and the time as arguments)
that a wait between the time and the read is not subtracted.

### TCK-2: the test of the thread clock checks no part of the fix

Commit cc5b6b91 adds `a_thread_without_stalls_measures_forward`. Its comment says that a loop
thread that asks measures without its stalls, and that its clock does not go back. The test
checks only that 200 readings do not decrease and that the first is not after the clock.
`Instant::now` has both properties, so the test does not tell the two clocks apart:

- With `stall_free` turned off (`WITHOUT_STALLS.with(|on| on.get() && false)`), the test passes.
- With the lift to the last time removed, the test passes: real readings rarely go back.

The pure tests of `measured` cover the lift. No test checks the gate: that `without_stalls`
turns the clock on for its own thread only. With the flag ignored
(`on.get() || true`), `a_measurement_of_the_program_is_the_clock` also passes, because a new
test thread has almost no wait.

Suggested fix: assert the gate directly. On a new thread, `stall_free(Edge::Start)` is `None`;
after `without_stalls()` it is `Some`; on another thread it stays `None`. Keep the check of the
200 readings as a smoke check, or remove it.

### TCK-3: a lifted start can shorten its span

`measured` returns `time.max(last)` for both edges. When an end needs the fallback, it takes
the later bound, `now - before`. That bound is above the exact time by the wait between the
first read of the wait and the read of the clock of the last try: up to a time slice, several
milliseconds, not only microseconds. When the next start is exact, the lift moves it up to that
end, and the next span is shorter than its work by almost the same amount. The span before is
longer by it, but each cycle is checked on its own. The comment of `measured` and the commit
message say that a span never gets shorter.

The case needs eight tries in a row, each with a wait between its two reads of a few tens of
microseconds. A thread that loses its CPU gets a new time slice, so the tries are not
independent, and the case is very rare. The effect on the 24 ms budget of the debug tests is
therefore small, but a one-line change removes it.

Every span that the budget measures goes from a `start()` to an `end()` of the same thread
(`Budget::updated` and `Budget::viewed`). A start that is earlier than the last end makes no
span shorter, and an end lifted to the last time makes a span only longer.

Suggested fix: lift only an end: `Edge::Start => earlier`,
`Edge::End => last.map_or(later, |last| later.max(last))`. Change the comment of
`the_clock_without_stalls_never_goes_back` and of `a_thread_without_stalls_measures_forward`:
an end is never before the last time. With this change, the budget tests and the two cycle
tests pass.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| TCK-1   | cc5b6b91 | a critic with a new context that did not write the fix | accepted | `start` and `end` read the wait before and after the clock and take an equal try; the fallback bounds are on the long side of the span. Mutants: no retry (`1..1`) fails `a_wait_beside_the_read_of_the_clock_is_read_again` and `a_measurement_without_an_equal_try_never_shortens_its_span`; swapped edges fail the second; no lift fails `the_clock_without_stalls_never_goes_back`. A busy loop of 30 ms and a sleep of 30 ms after the `update` of each key each fail `keys_change_the_screen_while_services_are_slow` and `a_slow_terminal_is_not_in_the_budget`. In a build of the program, `stall_free` is the `cfg(not(test))` stub that returns `None`, so `start` and `end` are `Instant::now`. New findings: TCK-2, TCK-3. |
| TCK-2   | e7201282 | a critic with a new context that did not write the fix | accepted | `the_clock_without_stalls_is_on_only_for_the_thread_that_asks` asserts the gate: `None` on a new thread, `Some` for a start and an end after `without_stalls()`, `None` on a thread that this thread starts. Mutants, each restored: the clock turned off (`on.get() && false`) fails it at "on after the ask"; the flag ignored (`on.get() \|\| true`) fails it at "off on a new thread"; a flag of the process (a static `AtomicBool` in place of the thread-local) fails it at "off on another thread". No other budget test fails on these mutants, so the test is the one that holds the gate. The old smoke test is gone, as the finding allowed. |
| TCK-3   | e7201282 | a critic with a new context that did not write the fix | accepted | `measured` keeps a start (`Edge::Start => earlier`) and lifts only an end to `later.max(last)`; `next` keeps `last` at the latest time, so a start before it does not move it back, and an end is never before its own start or the end before it. A start takes the earlier bound and an end the later bound or more, so no span is shorter than its work. Mutants, each restored: a lifted start fails `an_end_never_goes_back_and_a_start_is_never_lifted` and `the_last_time_is_the_latest_one`; `last.set(Some(time))` fails `the_last_time_is_the_latest_one` (55 ms, not 60 ms); no lift of an end fails both. A busy loop of 30 ms and a sleep of 30 ms in `send_at` after the `update` of a key each fail `keys_change_the_screen_while_services_are_slow` at the BUDGET-1 assertion; `a_slow_terminal_is_not_in_the_budget` passes on both, as its bound is 50 ms. Checked, no finding: when an end takes its fallback bound, the next span can now start before that end, so in a cycle record the `update` times and the view can sum to more than the cycle by that error; this needs eight tries in a row without equal reads, the same rare case as TCK-3. The commit changes only `cfg(test)` code. |

## Checks run

Run in a worktree at 5ecc8c98, debug build, load average 14 to 19 on 64 CPUs:

- `cargo nextest run --lib` of the `budget` tests, the two cycle tests, and the binaries
  `user_data_writes`, `external_programs` and `code_size`: 29 passed.
- `cargo nextest run --stress-count 30` of `a_slow_terminal_is_not_in_the_budget` and
  `keys_change_the_screen_while_services_are_slow`: 30 of 30 iterations passed.
- Mutant, a busy loop of 30 ms after the `update` of each key: the BUDGET-1 test fails.
- Mutant, `thread::sleep` of 30 ms in the same place: the BUDGET-1 test fails, with cycles of
  `[34887, 33041, 33319, 32822, 34145, 32583, 32884, 32672]` microseconds. The file was restored
  from a saved copy.
- `cargo clippy --all-targets -- -D warnings`: no warning.

Run in a worktree at cc5b6b91, debug build, load average 13 to 26 on 64 CPUs, for the review of
the fix of TCK-1:

- `cargo nextest run --lib` of the `budget` tests and the tests of `runtime::terminal`: 43 passed.
- `cargo nextest run --stress-count 30` of the same tests: 30 of 30 iterations passed.
- Mutants, each run on the budget tests and the two cycle tests, each file restored from a saved
  copy and compared: no retry, swapped edges, no lift, the clock turned off, the flag ignored, a
  busy loop of 30 ms, a sleep of 30 ms. Results are in the Fix review and in TCK-2.
- The suggested fix of TCK-3 (lift only an end): the budget tests and the two cycle tests pass.
- `cargo clippy --all-targets -- -D warnings`: no warning.

Run in a worktree at e7201282, debug build, load average 8 to 15 on 64 CPUs, for the review of
the fixes of TCK-2 and TCK-3:

- `cargo nextest run --lib` of the `budget` tests and the tests of `runtime::terminal`: 44 passed.
- `cargo nextest run --stress-count 30` of the same tests: 30 of 30 iterations passed.
- Mutants, each run on the budget tests or the two cycle tests, each file restored from a saved
  copy and compared: a lifted start, `last` set to the last time, no lift of an end, the clock
  turned off, the flag ignored, a flag of the process, a busy loop of 30 ms, a sleep of 30 ms.
  Results are in the Fix review.
- `cargo clippy --all-targets -- -D warnings`: no warning. `traceability` and `code_size`: 6
  passed.
