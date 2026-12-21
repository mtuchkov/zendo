# Critic report, round 3: ADR 0044 on the top of the stack (6641a6d0)

Verdict: **ACCEPT**. Both findings of round 2 are fixed. The new findings below are low, and none
of them blocks the commit.

Evidence: `git show 6641a6d0`, the source of `src/runtime/exit.rs` (`given_up`, `ended_before`,
`way_out`, `late_writes`), `src/runtime/executor.rs` (`finish`), `src/runtime/executor_late.rs`
(`do_late`), `src/runtime/lane.rs` (`change_of`), `src/runtime/terminal_panic.rs` (`end`),
`src/testing.rs` (`within_three_runs`), `src/bin/zendo-mock-panic/main.rs` and
`tests/sessions_term/program_terminal.rs`. I also read the log `/tmp/s4-check-adr44-f.log`. It ends
`EXIT-CORE 0`, the doctests and the format check pass, and both changed tests pass:
`a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases` in 0.081 s and
`the_loop_that_ends_during_a_panic_waits_for_its_end` in 2.2 s. I built nothing.

## Round-2 findings

| # | Outcome | Notes |
| - | ------- | ----- |
| 1 | fixed | The check that ran first for every run (`!given…contains("backup")`) is gone. It is now inside `if let Some(said) = given`, before `return Err(..)`, as `said.contains("zendo ended before the write of") \|\| !said.contains("backup")`. A run where the save of `c.md` still runs at the limit therefore returns `Err` and runs again, in its own folder `zendo-way-out-late-save-{run}`. A run with no words still checks the files. |
| 2 | fixed | `ends_by_a_panic` now waits `2 * WITHIN` (60 s from the spawn) for the end of the program, through `until_within`. The hold of mode `drop` takes at most 30 s from the panic, so a loop that never reaches its wait now ends the program within about 30 s plus the start. The report line `the loop: neither waits for the end nor went on within 30 s` then reaches `reports`, and `the_loop_that_ends_during_a_panic_waits_for_its_end` fails with `{reports}`, which names it. A loop that went on fails earlier, at "the program went on after the panic". `until` keeps its 30 s and calls `until_within`, so the other waits did not change. |

### The questions of the brief

- **The phrase matches `exit.rs`.** `ended_before` gives `format!("zendo ended before {what} ended{words}")`. `what` starts with `the write of <paths>` whenever a write runs, because `writes` comes first in the chain. The backup words come only when `writes.is_some()` or when `change == Some("the write of a document")`. `given_up` and `way_out_words` put these words at the start of what they return. So a correct claim of a backup always comes with "zendo ended before the write of", either `…the write of <path>` or `…the write of a document`. The other words of the way out contain no "backup": "is not saved: it waited for the move of", "zendo ended before its write", "failed: its text is not saved" and "waits for the choice of a version". One shape claims a backup without the phrase: `change == "the write of a document"`, no write in the model, and a move waiting ("zendo ended before the move of … ended: … backup name~~"). It cannot happen in this scenario. The writer holds no document write during `finish`, because the save of `c.md` is held until the model takes the answer of the move, and that happens after `finish`. If it did happen, the test would panic at once, which is the strict side.
- **(1) still catches its defect.** Without words, a run gets past the limit check only when the files are right. A run within the limit whose words claim a backup with no running write panics at once. Words that name a running write as one whose backup stays go back to `within_three_runs`. If those words come from a defect in every run, the test fails after three runs with `no run within its bounds: [...]`, and the list holds the words verbatim. That is just as strict as round 2, which returned `Err` for any words too. Only the failure message is weaker: it calls a defect "the limit of the way out ran out" (new finding 1).
- **(2) still names what it waited for.** The timeout still says `timeout: the program ends` and shows the screen. A longer deadline hides no requirement in the other modes. No test bounds the time of the end with `WITHIN`. It is the far deadline of a poll, and the time bounds of the end (for example the 300 ms limit of mode `writer`) are checked elsewhere. The only cost is that a hang in another mode takes 60 s to fail, not 30 s.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `src/runtime/exit_tests.rs`, `a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases`, the `Some(said)` branch | low | AGENTS.md Tests (a failure names its cause) | The test assumes that words mean a run over the limit, but it does not check this. In `way_out`, words come only after `end = now + EXIT_LIMIT` has passed (`do_late` returns what is left only at `until`, and `finish` gives a change only at its limit). Words that come sooner are a defect. If such a defect names a running write with its backup, it now takes three runs to fail, and it is reported as "the limit of the way out ran out". The verdict is still right, but the message points to time and not to the defect. | Take `Instant::now()` before `way_out`. In the `Some` branch, assert `start.elapsed() >= runtime::executor::EXIT_LIMIT` with the words, before `return Err(..)`. A busy machine only makes a run slower, so this check does not depend on load. |
| 2 | `tests/sessions_term/program_terminal.rs` `ends_by_a_panic`, the new comment and `2 * common::waits::WITHIN` | low | AGENTS.md Tests (a deadline far above the normal time) | The comment says the hook holds "for up to `WITHIN`". But the mock (`add_report_and_hold`, `panic_while_the_loop_ends`) has its own literal `Duration::from_secs(30)`, and the end limit of mode `drop` is 60 s. The margin holds today only because these numbers agree. If `WITHIN` or the hold changes alone, the margin breaks without notice. If the end hangs after the hold, the 60 s end limit of the program (from the panic) and the 60 s deadline of the test (from the spawn) race. Both outcomes are named failures, so nothing is hidden. | Name the hold of the mock in the comment ("the 30 s hold of `zendo-mock-panic`"). Or give the deadline as the hold plus `WITHIN`, with a comment that ties both numbers to the mock. |

Other checks: the header has 69 characters, and `.githooks/commit-msg` accepts the message (rc 0).
The body has `Motivation:`, `Modifications:` and `Result:`. It has no `Co-Authored-By` line and no
line that names an AI tool. The commit changes two test files (+23/-6) and no product code, so
CORE-1 and the model rules are not touched. `until_within` keeps the poll of 50 ms with a far
deadline and the named failure. `Cargo.toml` is not changed. That follows `VERSION.md`, as in the
earlier commits of the stack, and round 2 noted that this contradiction is older than the stack.

## Short verdict

ACCEPT. Round-2 finding 1 is fixed: a save that still runs at the limit runs again, and words
within the limit that claim a backup with no running write still fail at once. Round-2 finding 2 is
fixed: the words of the hold reach the test, and the timeout still names what it waited for. The
two new findings are low: one improves a failure message, and the other is the tie between the
numbers. They can go in a later commit.
