---
status: "draft"
date: "2026-12-22"
scope: "commit ef41e917 on fix/wrapped-command-probe (closes #216)"
reviewer: "critic with a fresh context (critic-216p)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: ef41e917, the macOS capture of #216

The review covers commit ef41e917. The commit adds two recorder tests that use the bytes from the
macOS probe of #216. It also makes `two_results` check the whole output of each terminal, and
changes the doc comment of `wrapped`. The test bytes are equal to the raw captures. Both new tests
fail with the rule before #373 and pass with it. The stricter check adds no time dependence. The
findings concern the text that records the cause of #216 and its open edge, not the code.
Verdict: **ACCEPT**.

## Scope

Reviewed: the diff of ef41e917 (`src/session/output_tests.rs`, `src/session/echo.rs`,
`tests/sessions_term/terminal_output.rs`), the commit message, the probe report
`.agents/handoffs/fix-graph-parent-reads/probe-216.md`, the raw artifacts in
`/tmp/probe-216/mac/`, the CI log of run 49033008935, issue #216, PR #373 and the TERM-27 and
TERM-78 rows of `docs/zendo/terminal/terminal-output.md`.

Not reviewed: the probe branch code (`origin/ci/macos-probe`) beyond the artifacts it produced. No
run on macOS.

## Verification

- **The bytes.** I rebuilt the text of each test in Python and compared it with the raw `.out`
  files. Test 1 is equal byte for byte to `run4/.../sh-linked/mode0-000-pad00-pass.out` (run
  51221874464, link path, 60 runs, 1 md5). Test 2 is equal byte for byte to
  `.../sh/mode0-000-pass.out` (run 51216476152, real path, 300 runs, 1 md5; the 150 loaded runs
  have the same md5). The command is 144 and 152 columns long. The CI failure of run 49033008935
  (`/var/folders/jn/h2s6…`, seed `7380372638278438207`) has the same path and seed lengths as the
  capture, and its text shows the same tail (`-ui-out-again-…; echo first` + `first`).
- **They fail before #373.** In a copy of ef41e917, I made `wrapped` return `false`. That gives the
  old rule for a one-line command: only `after_prompt` stays, and no Painted form applies to one
  line. With it, both new tests fail with exactly the texts of the report:
  `t\nfirst` and `-ui-out-again-…; echo first\nfirst`. Without the change, all 35 recorder tests
  pass.
- **`two_results`.** The command line of a shell without marks ends by the 300 ms free and quiet
  rule (TERM-27). After the end, `finish` copies the result to `last`, and neither terminal gets
  another command. So the output that the two waits saw is the output that the equality checks.
  The equality fails only if an early end leaves echo text that contains `first` or `second`.
  The `echo ` count of `alt_o_again_goes_through_the_terminals` already catches that case, so the
  check adds no new time dependence. It does extend the check to
  `alt_o_takes_the_terminal_viewed_last`. On Linux, all three `alt_o_*` tests pass.
- **Requirement IDs.** TERM-78 is the right ID: it leaves out the echo of a command that zendo
  sends, also when the line wraps. TERM-27 (the output from the moment the command went into the
  shell, with no marks) fits too. The earlier wrapped tests use the same pair.
- **#216 "Fix".** The issue asks for a test that fails first with a command wider than the
  terminal, in a readline shell without marks, and then a fix. #373 holds the fix and is an
  ancestor of ef41e917. The new tests use real bash 3.2 bytes and fail before #373. That part is
  closed, but the issue's "Cause" section still describes a timing element (R-2).
- **Commit message.** Its claims match the report and the artifacts, with small inaccuracies in the
  wording (R-4). `commit-msg-lint.sh` exits 0. The header has 69 characters, and the message has
  no attribution line. No version bump is needed (ADR 0041).

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | issue #216, PR #373 body, `.agents/handoffs/fix-graph-parent-reads.md:168,198` | `Closes #216` closes the issue with its "Cause" section still describing a timing race. The body of #373 still says that #216 stays open for a timing part and that no macOS capture exists. The handoff still says that the timing part needs a capture. All three contradict the probe. | - | |
| R-2 | medium | `src/session/echo.rs:113-116` | The comment changed "an edge that #216 leaves open" to "an edge that stays open", with no tracker. When #216 closes, the known loss of `done` (`printf 'x\r'; echo done`) has no tracker. That loss breaks TERM-27 ("take as the result the output"). | TERM-27 | |
| R-3 | low | `docs/zendo/terminal/terminal-output.md:88-93` | The list of tests that verify TERM-78 does not name the two new tests. | TERM-78 | |
| R-4 | low | commit message, Modifications | The message mixes units: "the command was 144 columns" counts the command, but "160 columns" counts the line with the prompt (the command is 152). "The next commit" 13b504a5 is a sibling rewrite of 0f104627 on parent 548f1ad6, not its child. "(one md5)" holds for each configuration: the link path, the real path and `bash --posix` each have their own md5. | - | |
| R-5 | low | `src/session/output_tests.rs:610-613` | The comment of the second test does not say that its bytes are a capture, and does not name their run (51216476152). The first test names its run. | - | |
| R-6 | low | `tests/sessions_term/terminal_output.rs:173` | The new check in the shared helper names #216 but no requirement. The tests that call the helper name TERM-24, TERM-28 and TERM-29. The short relative command never wraps, so the check only guards: it exercises no wrap. | TERM-78 | |

### R-1: The record of the cause

Suggested fix: Before the merge, post a comment on #216 with the cause: the length of the path,
the two runs, and no timing element. Update the "What is not explained" section of #373. Change
lines 168 and 198 of the handoff to say that #216 closes with ef41e917.

### R-2: A tracker for the open edge

Suggested fix: Name where the edge is tracked: an existing issue, or the PR body and the handoff
plan (the epic rule allows no new tickets). Put that reference in the doc comment in place of
"stays open".

### R-3: The test list of TERM-78

Suggested fix: Add `a_command_wrapped_by_bash_3_2_leaves_no_tail_in_the_result` and
`a_command_that_fills_its_rows_in_bash_3_2_leaves_no_tail` to the list. The edit changes only a
reference, so it needs no approval.

### R-4: The wording of the commit message

Suggested fix: If the commit is amended, write "the command was 144 columns (152 with the prompt)
… 152 columns (160 with the prompt)". Write "the rewritten probe commit 13b504a5" and "one md5 per
path".

### R-5: The source of the second capture

Suggested fix: Add "the bytes are a capture of the macOS probe of #216 (run 51216476152), the same
in each of its 450 runs" to the comment.

### R-6: The requirement of the check in the helper

Suggested fix: Write the comment as "TERM-78: the whole output, …".

## Checks run

In `/data0/tmp-s4/critic-216p`, an archive of ef41e917:

- `cargo test --lib -- session::output::tests`: 35 passed.
- The same with `wrapped` forced to `false`: 5 failed, including both new tests, with the texts
  above.
- `cargo test --test sessions_term -- terminal_output::alt_o`: 3 passed.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test --test governance -- traceability code_size`: 8 passed.
- `rustfmt --check` on the three files: clean.
- `commit-msg-lint.sh` on the message: exit 0.
- A Python comparison of the test bytes with the raw `.out` captures: equal.
