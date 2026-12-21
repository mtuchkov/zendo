# Critic report, round 2: ADR 0044 on the top of the stack (3827fb70)

Verdict: **REJECT**. Findings 1 and 4 of round 1 are fixed. Finding 2 is fixed only in part: the
most likely way for a run to go over the limit still fails the test at its first run, with no
second run (new finding 1, medium). Finding 3 is fixed in the program, but the test cannot see the
new words (new finding 2, low). The commit removes no test, and the two restored tests are the same
as in `b619ac53`, byte for byte.

Evidence: `git show 3827fb70`, `git diff b619ac53 3827fb70`, the trees of both commits, the source of
`src/runtime/exit.rs`, `executor_late.rs`, `terminal_panic.rs` and `tests/sessions_term/program_terminal.rs`,
and the log `/tmp/s4-check-adr44-e.log`. In that log nextest gives 4931 passed and 16 skipped, the
doctests pass, the format check passes, and the log ends `EXIT-CORE 0`. I built nothing.

## Round-1 findings

| # | Outcome | Notes |
| - | ------- | ----- |
| 1 | fixed | `a_way_out_does_the_moves_that_its_drain_releases` counts its runs as its siblings do (`zendo-way-out-late-moves-{run}`). `on_disk_with` removes the folder first, so each run starts clean. Nothing else in the test changed. |
| 2 | partly fixed | `a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases` now runs in `within_three_runs`, in `zendo-way-out-late-save-{run}`. `held_moves_answered(.., 0)` loops while `moves_waiting(false).len() > 0`, which is the old `!is_empty()` loop. Only the panic text changes ("the answer of a move"). The "no backup" check stays, and it runs before the return. The test is also stricter now: a run with words (`given` is `Some`) is a run over the limit, and three of them fail the test. Before, words without "backup" passed. That is right for this scenario, because a run within the limit leaves nothing out and `told` gives `None`. But the order of the checks leaves the main timing case unwrapped. See new finding 1. |
| 3 | fixed in the program, not visible in the test | Mode `drop` sets `ends_within(60 s)` after `reports_in`. `end()` reads `END_LIMIT_MS` before it starts its limit thread, and it starts that thread before the report, so the 30 s hold of `add_report_and_hold` now ends before the limit. `panic_while_the_loop_ends` asserts with a message at 30 s and no longer falls through. But `ends_by_a_panic` waits for the end of the program with `until(.., WITHIN)`, which is 30 s counted from the spawn. The hold is 30 s counted from the panic, which comes later, so the test always times out first. See new finding 2. |
| 4 | fixed | The `note` adds "The review of the merge added to the Consequences, on 2026-12-21 and not yet seen by the user: the work in the queue of a worker that still runs, and the test program `tests/sessions_term/panic_probe.rs`." Both items are in `## Consequences` (lines 77–83). `status: "approved"` and `approved: "2026-12-15"` did not change. The paragraph is wrapped again at 100 columns at most, and the broken "Only the" line is gone. The body has 1049 words, as in `b619ac53`, so the word count did not grow. |

## The two restored tests

`a_way_out_writes_a_save_that_a_refusal_in_its_drain_sends_back` (14 lines) and
`a_failed_keep_of_each_stopped_text_keeps_the_words_of_the_quit` (16 lines) are byte-identical in
`b619ac53` and `3827fb70` (`cmp` of the extracted functions). The list of `fn` lines in
`exit_tests.rs` is the same in both commits (112), and so is the list of `#[test]`,
`#[tokio::test]`, `#[ignore]` and `#[serial]` attributes. The diff of `exit_tests.rs` has only the
two hunks of findings 1 and 2. No test was removed, and no other test changed.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `src/runtime/exit_tests.rs`, `a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases` (the `assert!(!given…contains("backup"))` before `if let Some(said) = given`) | medium | AGENTS.md Tests: a test shall not depend on time, and timed work runs up to three times and passes at the first run within the bound (the aim of round-1 finding 2) | The backup check runs before the check for a run over the limit. The last step of the way out is the late save of `c.md`, so the most likely way to go over the 2 s limit is that this write still runs at `end`. `do_late` then returns an empty list after `settle(Some(until))` fails, so `unsent` is empty. The model still has `c.md` in `writes().view().running`, and `ended_before` says "zendo ended before the write of …c.md ended: a file written in place keeps its backup name~~ for the next start". These words are true, and they contain "backup", so the test panics at its first run with no second run. Only the less likely shapes return `Err` and run again: the move not done, or the save not sent (`unsent`). | Check the claim of a backup only in words that do not name a running write, inside the `Some` branch, then return `Err`. For example: `if let Some(said) = given { assert!(said.contains("zendo ended before the write of") \|\| !said.contains("backup"), "{said}"); return Err(…); }`. A held or unsent save still may not claim a backup (B4B-91, B4B-120), and a save that runs at the limit runs again. |
| 2 | `tests/sessions_term/program_terminal.rs` `ends_by_a_panic` (`until("the program ends", …)`, 30 s from the spawn) together with `src/bin/zendo-mock-panic/main.rs` `add_report_and_hold` and `panic_while_the_loop_ends` (30 s from the panic) | low | AGENTS.md Tests: the failure of a poll names what it waited for | The 30 s deadline of the hold, and of the new assert in `panic_while_the_loop_ends`, starts after the start of the program and the panic. The deadline of the test starts at the spawn, so it always runs out first. A loop that never reaches its wait therefore fails as "timeout: the program ends" with the screen. The test never reads the report line "the loop: neither waits for the end nor went on within 30 s", or the message of the assert. The commit message says "each wait of the mock program ends with words". That is true inside the program, but the test cannot see those words. The test still fails, so no defect hides. | In mode `drop`, wait for the end of the program for longer than the hold plus the end, for example `2 * WITHIN`, through a variant of `until` with a deadline parameter. Or give the hold and the assert a deadline that is still far above normal but below the deadline of the test (for example 20 s), and say why in a comment. |

Observation, not a finding against this commit: AGENTS.md (Commits) says that each commit shall raise
the version in `Cargo.toml`, but `VERSION.md` and ADR 0041 say that only a release commit changes it.
`3827fb70` follows `VERSION.md` (0.165.118, the same as the earlier commits of the stack). The
contradiction is older than this branch.

Other checks: the header has 68 characters, and `.githooks/commit-msg` accepts the message (rc 0).
The body has `Motivation:`, `Modifications:` and `Result:`. No line names an AI tool and there is no
`Co-Authored-By`. `main.rs` of the mock has 209 lines. The comment at the `drop` arm is accurate.
CORE-1 is not touched: only test code, a test binary and a document changed.

## Short verdict

REJECT, for new finding 1 alone. The wrapping of round-1 finding 2 retries only the less likely ways
to go over the limit. The likely one, a save still in flight at the end of the limit, still fails the
first run on a busy machine, which is the failure that finding 2 asked to remove. The fix takes one
line: move the backup check into the branch of a run over the limit and skip it for words that name
a running write. New finding 2 is low and can go in the same commit. Findings 1 and 4 of round 1 are
done, and the restored tests are unchanged.
