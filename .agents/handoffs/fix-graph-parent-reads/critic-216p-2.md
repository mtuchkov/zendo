---
status: "draft"
date: "2026-12-22"
scope: "commit f57315ca on fix/wrapped-command-probe (closes #216), the corrected form of ef41e917"
reviewer: "critic with a fresh context (critic-216p-2)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: f57315ca, the macOS capture of #216 (second round)

This review covers commit f57315ca. The commit corrects ef41e917 after the first critic review
(`.agents/handoffs/fix-graph-parent-reads/critic-216p-1.md`, R-1 to R-6). All six findings are
fixed. Since ef41e917, the test code changed only in comments: the comment of the second test and
the comment of the check in `two_results`. The probe report and the raw artifacts support the claims
of the commit message, except one phrase about bash 5 in "Result". Four low findings remain, and
none of them is in the code. Verdict: **ACCEPT**.

## Scope

Reviewed: `git show f57315ca`, `git diff ef41e917 f57315ca`, the commit message, the probe report
`.agents/handoffs/fix-graph-parent-reads/probe-216.md`, the raw `.out` artifacts in
`/tmp/probe-216/mac/`, the comment on issue #216, the body of PR #373, the handoff
`.agents/handoffs/fix-graph-parent-reads.md`, and the parents of 0f104627 and 13b504a5.

Not reviewed: the behavior of the tests. The test bodies are the same as in ef41e917, and the first
critic ran those bodies (they fail before #373 and pass with it). No cargo run, as the brief says.

## R-1 to R-6 of the first review

| Finding | State | Evidence |
| ------- | ----- | -------- |
| R-1 | fixed | #216 has the comment "Cause found: no timing element". It gives both runs, both paths with their column counts, the false pass `t\nfirst`, and the edge of #373 left out of scope. The #373 body has an update note at the top and in "What is not explained" (a capture exists, the two runs had paths of different lengths). The handoff changes items 8 and "Remaining" (lines 168 and 198) to "path length" and "done on `fix/wrapped-command-probe`". |
| R-2 | fixed (see N-1) | The doc of `wrapped` (`src/session/echo.rs:113-117`) now says "recorded in the pull request that closes #216 and in the handoff of #177". |
| R-3 | fixed | `docs/zendo/terminal/terminal-output.md:87-88` adds the two test names to the TERM-78 list. The edit changes only references. |
| R-4 | fixed | "144 columns (152 with the prompt)" and "160 columns" both count the line with the prompt. 13b504a5 is called "a rewritten sibling of 0f104627": both have parent 548f1ad6. "for one path and one shell setup … (one md5)". |
| R-5 | fixed | `src/session/output_tests.rs:612-614` says "The bytes are a capture of the macOS probe of #216 (run 51216476152, the same in each of its runs)". |
| R-6 | fixed | `tests/sessions_term/terminal_output.rs:173` starts with "TERM-78: the whole output". |

## Verification

- **Code of the tests.** `git diff ef41e917 f57315ca -- src tests` shows comment changes in
  `echo.rs`, `output_tests.rs` and `terminal_output.rs`. It also shows `src/core/agent/settle_tests.rs`,
  which comes from the separate parent commit f822d006, not from f57315ca. `git show f57315ca` has
  no change to any statement.
- **Commit message against the probe report and the artifacts.**
  - Runs 51216476152 and 51221874464, `macos-15-intel`, bash 3.2.57: report, table "Commits and
    runs".
  - "Hundreds of times, also split at the margin and under load": 822 macOS runs in modes 0, 1
    and 2, including `sh-loaded`.
  - "For one path and one shell setup … one md5": I counted the md5 values in the artifacts.
    `sh` has 300 runs and 1 md5, `sh-loaded` has 150 runs and the same md5, `bash-posix` has 150
    runs and 1 md5, and `sh-linked` has 60 runs and 1 md5. `sh-pads` has 162 runs and 81 md5
    values, one for each pad (path length), so modes 0 and 1 give the same bytes for each pad.
  - "Pieces of 1 to 30 bytes": report, "Counts".
  - 144/152 and 152/160 columns, the ` \r` at the full row, and the `t` that the old test did not
    see: report, "Result in short" and "Raw bytes".
  - "Both fail with the rule before #373 and pass with it": report, proposal 1, and the run of the
    first critic.
  - "The wrapped echo of … bash 5 is pinned by real bytes": not supported (N-2).
- **Commit message form.** `.githooks/commit-msg` exits 0. The header is 69 characters. The
  message has no attribution line. `Cargo.toml` does not change, as in the first round (ADR 0041).
- **#216 comment.** "0 failures in 762 runs" on Linux equals the Linux rows of the report:
  300 + 300 + 162. The PR that it names as the base (#424) exists and is open.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| N-1 | low | `src/session/echo.rs:113-114`, commit message "Result" | Both name "the pull request that closes #216" and the handoff as the record of the open edge. No PR with head `fix/wrapped-command-probe` exists yet. The handoff is deleted by the last commit of the work, so after the merge the code points to a file that no longer exists. The body of #373 already records the edge and will stay. | TERM-27 | |
| N-2 | low | commit message "Result" | "The wrapped echo of bash 3.2 and bash 5 is pinned by real bytes": the commit adds only bash 3.2 bytes. The one-line wrap tests of #373 are built from the known behavior of readline (the #373 body says so). The bash 5.2.26 captures are blocks with bracketed paste. The probe report does not support the bash 5 part. | - | |
| N-3 | low | `src/session/output_tests.rs:613`, `src/session/echo.rs:115` | The new comment line 613 is 101 columns. The new line 115 is not reflowed, so it ends far before the margin, as a diff artifact. Cosmetic: no check covers comment width, and older lines are longer. | - | |
| N-4 | low | `.agents/handoffs/fix-graph-parent-reads.md:168` | Item 8 still says "#216: the echo requirement next to TERM-27, for the review of the user". That requirement is TERM-78 (PR #402). Next to "done" at line 198, the item reads as if #216 still waits. | - | |

### N-1: A record of the edge that lasts

Suggested fix: Name PR #373 in the doc of `wrapped`, because its body ("What is not explained")
already states the edge. If the comment keeps "the pull request that closes #216", put the edge in
that PR's body when the PR opens. Remove "the handoff of #177" from the code comment, because the
handoff does not reach `main`.

### N-2: Bash 5 in the result

Suggested fix: If the commit is amended, write "The wrapped echo of bash 3.2 is pinned by real
bytes". Or write "bash 3.2 by these captures, bash 5.2 by the captures of wrapped blocks".

### N-3: The width of the new comments

Suggested fix: Reflow the comment of `a_command_that_fills_its_rows_in_bash_3_2_leaves_no_tail` to
100 columns, and reflow the paragraph of the doc of `wrapped`.

### N-4: Item 8 of the handoff

Suggested fix: Write "#216: closed by `fix/wrapped-command-probe`; the echo requirement is TERM-78
(#402), for the review of the user".

## Checks run

- `git show f57315ca`, `git diff ef41e917 f57315ca` (the diff includes f822d006): no change to a
  test statement.
- `git log -1 --format='%H %P'` for 13b504a5 and 0f104627: both have parent 548f1ad6.
- `md5sum` of each `.out` file per folder and mode in `/tmp/probe-216/mac/`: counts as above.
- `.githooks/commit-msg` on the message: exit 0.
- `gh issue view 216 --comments`, `gh pr view 373`, `gh pr list --head fix/wrapped-command-probe`
  (no PR).
- `git grep "fn wrapped"` on `origin/fix/wrapped-command-tail`: the #373 body names
  `wrapped_echo`, the correct name on that branch.
