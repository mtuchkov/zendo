# Critic report, round 5: ADR 0044 on the top of the stack (e2422ef5)

Verdict: **ACCEPT**. Round-4 finding 2 is fixed. Finding 1 of round 4 needed no change. The new
findings are low and optional.

Evidence: `git show e2422ef5`, the source of `src/bin/zendo-mock-panic/main.rs`,
`src/runtime/terminal_panic.rs` (`end`, `ends_within`, `wait_for_the_end`, `Drop for Restore`),
`tests/sessions_term/program_terminal.rs` (`in_terminal`, `until_within`, `panics_with`,
`ends_by_a_panic`, `the_wait_for_the_end_knows_the_hold_of_the_mock`,
`the_loop_that_ends_during_a_panic_waits_for_its_end`) and `tests/common/waits.rs`. The log
`/tmp/s4-check-adr44-h.log` has 4932 tests passed, 16 skipped, `EXIT-CORE 0`. In that log,
`the_loop_that_ends_during_a_panic_waits_for_its_end` passes in 2.2 s and
`the_wait_for_the_end_knows_the_hold_of_the_mock` passes in 0.011 s. The log does not name its
HEAD, so I took its tie to e2422ef5 from the brief. I built nothing. The repository has no
`.config/nextest.toml`, so no nextest timeout cuts the 90 s wait.

## Round-4 finding 2: fixed

The wait of the loop for `IN_THE_HOOK` now has the limit `HOLD`. `ends_by_a_panic` waits
`2 * MOCK_HOLD + WITHIN` (90 s). That wait starts in `until_within`, right after `in_terminal`
spawns the child, so it covers the start of the program too.

### Worst case: does the end limit of mode `drop` cut off the words?

No. `ends_within(2 * HOLD)` only stores the limit. The timer thread starts in `end`, the hook of
the panic, on the thread that takes the end (`ENDS.swap` false). It starts before `crash_of` and
before the report. So the time that the loop spends waiting for the hook does not count against
the limit.

- **The hook starts at almost `HOLD`, then holds.** The hook starts at time T, and the 60 s timer
  starts with it. `add_report_and_hold` sets `IN_THE_HOOK` after the append and holds at most
  `HOLD` from that point. In a healthy program the loop sees `IN_THE_HOOK`, drops the guard and
  parks in `wait_for_the_end` with `WAITS` set. The hold then ends at once with "waits for the
  end". In a broken program the hold runs its full `HOLD`. Either way, the line `the loop: ...`
  goes to the report file before the terminal goes back. After the hold, at least
  `HOLD - (crash_of + append)`, about 30 s, is left before the timer fires. The way back
  (`WRITE_IN_FLIGHT` is 500 ms, and the terminal reads) and the message fit easily. The end
  comes at about T + `HOLD` + a little, which is at most about 60 s after the spawn. The test
  waits 90 s.
- **The hook never starts within `HOLD`.** The assert of the loop panics, and the loop's hook
  takes the end. The timer starts then, and the hold runs its full `HOLD` with "neither waits for
  the end nor went on within its hold". The end comes at about 2 × `HOLD` + start time, within
  the 90 s, and the timer leaves `HOLD` of margin.
- **Even if the timer fired,** `process::exit(PANICKED)` would end the program with status 101,
  not with a kill. The test would see a failure status and then a missing printed `said`, and the
  named assertion `{mode}: {part:?} is not printed after the screen went back: {output:?}` would
  fail with the output.

### Is every failure still named?

Yes.
- The program end: `timeout: the program ends` plus the screen.
- The loop's own limit: "the hook of the panic of the thread does not run within its limit".
  This message reaches the output when the loop's hook takes the end. The test then fails on the
  missing `said` of the thread, and the loop's message is in the output that it prints.
- A hold that runs out: the report says "neither waits for the end nor went on within its hold",
  and `the_loop_that_ends_during_a_panic_waits_for_its_end` prints it in
  `assert!(reports.contains("the loop: waits for the end"), "{reports}")`.

### Does `the_wait_for_the_end_knows_the_hold_of_the_mock` stay true?

Yes. Line 115 of the mock is still `const HOLD: Duration = Duration::from_secs(30);`, and
`MOCK_HOLD` is 30 s. The check still passes (0.011 s in the log). It ties the number, not the
two uses of it (new finding 1).

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `tests/sessions_term/program_terminal.rs` `the_wait_for_the_end_knows_the_hold_of_the_mock`, `src/bin/zendo-mock-panic/main.rs:144` | low | AGENTS.md Tests (a test means what it says) | The wait of the test now rests on two uses of `HOLD` in the mock: the hold of the hook and the wait of the loop. The source check ties only the value of `const HOLD`. If someone put a literal back into `panic_while_the_loop_ends`, the check would still pass. The doc comments of `HOLD` and `MOCK_HOLD` record the tie, so a reader finds it. | Optional, together with round-4 finding 1: give `MOCK_HOLD` to the mock as an argument so that one constant sets both uses. No change is needed for this stack. |
| 2 | `src/bin/zendo-mock-panic/main.rs:148` | low | AGENTS.md Tests (the failure names what it waited for) | The message lost its number: "does not run within its limit" in place of "within 30 s". It still names what the loop waited for, but not how long it waited. | Optional: `"the hook of the panic of the thread does not run within {HOLD:?}"`. |
| 3 | `src/bin/zendo-mock-panic/main.rs:57-65` (mode `writer`), test at `tests/sessions_term/program_terminal.rs:1012-1017` | low | AGENTS.md Tests (deadline far above the normal time) | Mode `writer` has the same shape as round-4 finding 2, and this commit does not touch it. The program waits a literal 30 s for a full terminal, starting after about 0.3 s of frames. The test waits `WITHIN` (30 s) for the file `full`, starting at the spawn. A terminal that never fills makes the test time out with `timeout: the terminal is full and the loop panics` before the program's own assert fires. Both are failures and both are named, and the normal time is milliseconds. This is older than e2422ef5. | Optional: name the limit in the mock and tie it to the wait of the test, as mode `drop` now does, or leave it as it is. No change is needed for this commit. |
| 4 | `src/runtime/terminal_panic.rs:161-166` with `src/bin/zendo-mock-panic/main.rs:145-149` | low (info) | none | Suppose the thread's hook has taken `ENDS` but has not yet set `IN_THE_HOOK` (it is still in `crash_of` or the append) when the loop's limit runs out. The loop's assert then panics, and its hook parks without printing. The failure shows only as the report line "neither waits for the end nor went on within its hold", so the test names the symptom, not the cause. This needs `crash_of` plus the append to take about 30 s, and it is older than this commit. | No change needed. |

Other checks:

- No sleep was added. The polls keep their deadlines and their named failures.
- The commit message passes `.githooks/commit-msg` (rc 0). Its header has 70 characters. The
  change is small, so the body needs no `Motivation:`/`Modifications:`/`Result:` sections. The
  message has no `Co-Authored-By` line and names no AI tool.
- The commit changes two test files (+12/-9) and no product code, so CORE-1 and the model rules
  are not touched. The functions stay within the size limits.
- `Cargo.toml` is not changed. That matches the earlier commits of the stack, which round 2 noted
  as an older practice.
- The comments in `main` of the mock ("The hook holds for up to `HOLD`: the end gets a limit above
  it") and in `ends_by_a_panic` match the behavior.

## Short verdict

ACCEPT. Round-4 finding 2 is fixed. The end limit of mode `drop` starts in the hook, so the
loop's wait for the hook does not use it up. The hook's report line is written before the way
back, and about `HOLD` of margin is left after the longest hold. In the worst case the program
ends after about 60 s, within the 90 s wait of the test. Every failure path is named, and the
source check of the hold still passes. The four new findings are low and optional.
