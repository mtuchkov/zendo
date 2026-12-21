# Critic report, round 4: ADR 0044 on the top of the stack (25e2dc9e)

Verdict: **ACCEPT**. Both low findings of round 3 are fixed. The new findings below are low, and
none of them blocks the commit.

Evidence: `git show 25e2dc9e`, the source of `src/runtime/exit.rs` (`way_out`, `late_writes`,
`given_up`, `ended_before`, `way_out_words`), `src/runtime/executor.rs` (`finish`),
`src/runtime/executor_late.rs` (`do_late`), `src/runtime/lane.rs` (`close`, `take_until`),
`src/runtime/writer.rs` (`settle`), `src/bin/zendo-mock-panic/main.rs`,
`tests/sessions_term/program_terminal.rs` and `docs/zendo/failures.md`. The log
`/tmp/s4-check-adr44-g.log` belongs to this tree (HEAD `25e2dc9e`). It shows 4932 tests passed,
`EXIT-CORE 0`, and passing doc tests and format check. The changed tests pass:
`a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases` (0.074 s),
`a_way_out_does_the_moves_that_its_drain_releases` (0.079 s),
`the_wait_for_the_end_knows_the_hold_of_the_mock` (0.011 s),
`the_loop_that_ends_during_a_panic_waits_for_its_end` (2.2 s) and
`a_panic_ends_zendo_and_touches_no_file` (2.2 s). I built nothing.

## Round-3 findings

| # | Outcome | Notes |
| - | ------- | ----- |
| 1 | fixed | Both timed tests take `Instant::now()` right before `way_out` and `took` right after it. In the `Some(said)` branch, both assert `took >= runtime::EXIT_LIMIT` before `return Err(..)`. The assertion message gives `took` and the words. The first test keeps its check of the backup words after that assertion. The second test had no check of words within the limit before; now it has one too. |
| 2 | fixed | `const HOLD` (30 s) is the hold of `add_report_and_hold`, and the end limit of mode `drop` is `2 * HOLD`. The text of the hold no longer says "30 s". `ends_by_a_panic` waits `MOCK_HOLD + WITHIN`. The new test checks that the source of the mock holds the line `const HOLD: Duration = Duration::from_secs(<MOCK_HOLD>);`. |

### Is `took >= EXIT_LIMIT` sound?

Yes. In `way_out`, every path that gives words because time ran out waits on an `Instant`
deadline that is at least `start + EXIT_LIMIT`:

- `way_out` sets `end = now + EXIT_LIMIT` after its `step::update`, so `end >= start + EXIT_LIMIT`.
- `finish` sets its own `end` later still. `Lane::close` returns `Some(change)` only after its loop
  has seen `Instant::now() >= end`. `Writer::settle` returns `false` only when `Instant::now() >= end`.
- `do_late` returns a non-empty rest only when `Instant::now() >= until`, when `settle(until)` is
  false, or when `recv_timeout(until - now)` fails.

Two of these paths can return before the deadline, and both are defects. `recv_timeout` in
`do_late` and in `take_until` fails at once with `Disconnected` when the command thread panics.
The 16-round cap of `late_writes` can also leave writes behind, but the chains of these scenarios
need about 4 to 5 rounds. Words that need no limit, such as a failed write ("its text is not
saved") or a text that waits for the choice of a version, cannot come in these scenarios unless
something is broken: a defect or a fault of the machine.

So no legitimate run gives words before `EXIT_LIMIT`. Load only makes `took` longer, so the
assertion does not depend on time in the bad direction. A defect that gives words early now fails
at once, with its words and the time it took. It no longer goes through three runs as "the limit
of the way out ran out". That is stricter than round 3, and the failure names its cause.

### Is the `include_str!` check reasonable?

Yes, as a guard.

- **Requirement.** It names FAIL-13 in the `// FAIL-13:` comment, as the other tests of the file
  do. It guards the test of FAIL-13, `the_loop_that_ends_during_a_panic_waits_for_its_end`. The
  label is a little indirect, because the check verifies the test setup, not the status of the
  process. But it matches how the file and the mock use FAIL-13 (the loop must not go on to an end
  with a success status). The traceability test passed.
- **Can it pass while the numbers differ?** Only in contrived cases. The source would need the
  exact line somewhere that does not set the hold, such as in a comment or in a second scope with
  its own `HOLD`, while the real hold has another value. A change of the value, or a change to
  `from_millis`, fails the check with `the mock program has no "const HOLD: ..."`.
- **Brittle?** It is brittle on the safe side. Rustfmt does not touch the line, and any change of
  its form fails loudly and says what to fix. It cannot hide a defect.
- **Not covered.** The check does not tie `ends_within(2 * HOLD)` to the wait of the test. The wait
  does not need that tie, because a loop that never waits ends the program at the end of the hold.
- A single source of truth would be stronger (new finding 1).

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `tests/sessions_term/program_terminal.rs` `the_wait_for_the_end_knows_the_hold_of_the_mock`, `MOCK_HOLD` | low | AGENTS.md Tests (a test means what it says) | The hold still has two sources: a constant in the test and a constant in the mock. They agree only through a text match on the source of the mock. That is acceptable as a guard. But the check verifies the setup of the test, not behavior, and it would pass in the contrived case of a duplicate line. | Optional: give the hold to the mock as an argument (or an environment variable of the child process only) from `MOCK_HOLD`. Then one constant sets both, and the source check can go. No change is needed for this stack. |
| 2 | `src/bin/zendo-mock-panic/main.rs:142`, `panic_while_the_loop_ends` | low | AGENTS.md Tests (a deadline far above the normal time) | Mode `drop` has a second 30 s literal: the wait for `IN_THE_HOOK` before the hold starts. In the worst case, the hook starts at almost 30 s and then holds `HOLD`. The end then comes after about 60 s plus the start, which is the whole wait of the test (`MOCK_HOLD + WITHIN`, from the spawn). The test would then fail with "timeout: the program ends" and not with the words of the hook. Both are failures and nothing passes wrongly, and the normal time of the hook is milliseconds. | Optional: write this wait in terms of `HOLD`, or say in the comment of `MOCK_HOLD` that the hook of a healthy program starts at once. No change is needed. |

Other checks:

- The commit message header has 66 characters, and `.githooks/commit-msg` accepts the message
  (rc 0). The body has `Motivation:`, `Modifications:` and `Result:`.
- The message has no `Co-Authored-By` line and no line that names an AI tool.
- The commit changes three files (+38/-10). Two are test files. The third is the mock program, a
  test binary. No product code changed, so CORE-1 and the model rules are not touched.
- There are no sleeps, and the poll of `until_within` keeps its named failure.
- The function sizes stay within the limits, and the format check passed.
- `Cargo.toml` is not changed. That matches the earlier commits of the stack. Round 2 recorded that
  the conflict between this practice and `VERSION.md` is older than the stack.

## Short verdict

ACCEPT. Round-3 finding 1 is fixed. Words count as a run over the limit only when the run took at
least `EXIT_LIMIT`, and words within the limit fail at once. No legitimate path of `way_out` gives
words early. Round-3 finding 2 is fixed. The hold of the mock has a name, and the wait of the test
is that hold plus `WITHIN`. A source check fails when the two numbers differ. The two new findings
are low and optional.
