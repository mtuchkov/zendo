# Part 1 step 8: the 17 open pull requests outside the tip (survey of 99866ad5, 2026-12-23)

None of the 17 heads is in the tip. `origin/main` (31f37065) is in the tip, so every other open PR is too. Every fix PR's issue is still open and its bug is still on the tip, except where noted. Every one of the 17 bumps the version in `Cargo.toml`: drop those hunks (ADR 0041, release-only versions since 787744bc). "Context" = share of the PR's context lines that still exist on the tip at the file's current path; low = rewrite by hand.

| PR | What | Rec. | Why / how |
|---|---|---|---|
| #126 | process tests where /bin/sh is dash (#70) | TAKE, easy | tests only; un-ignores 2 tests; small fmt conflicts |
| #127 | wheel by screen rows in write mode (#87) | TAKE, port by hand, hard | context 1/6, 3/24, 1/17; `core/shared/row_span.rs` has no `spans_at` and no wheel fix; real lag on large notes (BUDGET-1) |
| #130 | keep a warning while its cause holds (#75) | LEAVE | rewrites FAIL-4 text (user's decision); `status.rs` drifted 35 commits |
| #131 | paste with `\r` line ends (#77) | TAKE, easy | one line in `pasted_into_chat` (now `core/app/chat_inputs.rs`) + one test |
| #132 | fork shows the parent thread (#83) | TAKE, medium | the copy must go through the agent component's messages |
| #133 | side-chat tab keys in transcript (#92) | TAKE, medium | key routing rewritten (`chat_keys` 1/8, `input` 1/5) |
| #134 | background list above the line (#93) | TAKE, easy–medium | rewrite in `core/agent/background/view.rs` |
| #135 | shell prompt out of a typed command (#96) | TAKE, medium | `session/output.rs` 45/51 but 4 later #216 commits in the same file |
| #136 | prompt block with output gets ▶ | TAKE only if the user approves the TERM-7 text, else LEAVE | applies cleanly |
| #137 | slash commands after a space, /side (#103) | TAKE only if the user approves CLAUDE-28 (approved `chat.md`), else LEAVE | `slash.rs` 31/36 |
| #138 | merge main and fix PR checks automatically | CLOSE | superseded by 787744bc (#205, ADR 0041); the tip test `no_workflow_or_hook_checks_the_version_of_a_commit` fails while `version-merge.yml` exists; conflicts with #308 |
| #140 | pin file times in driver_draw (#129) | CLOSE | fixed differently by ffefba15; #129 closed 2026-12-12 |
| #141 | table chip cells in columns (#107) | TAKE, easy–medium | `chip_view.rs` (now `core/agent/chat_input/`) 7/9 |
| #199 | only the tokio features zendo uses (#192) | TAKE, easy, before C2 | conflicts only in Cargo.toml/lock, `git_tests.rs` |
| #200 | one lock for ACP shared state (#193) | TAKE, medium, before C5 (or LEAVE: "no refactoring on the tip") | `acp.rs` 42/56 |
| #308 | investigate with the copilot CLI | LEAVE | CI only; the user decides on the secret and subscription |
| #366 | true date of approval in a stacked PR (#293) | TAKE, hard (write its 7 commits again) | `baseline-check.sh` still rejects a true `by_design` date before the base; hits every stacked PR |

Order if taken: #366 and #199 before C2; then #126, #131, #134, #141; then #132, #133, #135, #200 before C5; last #127. Closing (#138, #140) and every TAKE/LEAVE is the user's decision (part 1 step 8 of the plan).

Collisions: `origin/ci/macos-probe` (the #216 probe, no PR) touches `src/session/*` — delete or merge before C5 (the user may delete it; it is not for merge). `fix/baseline-date-window` (worktree `.worktrees/4-6`, no PR) is an earlier #366 — goes away with #366. Stale remote branches with no PR: `tea-architecture`, `fix/ci-process-tests`, `fix/config-reader-strings`, `build/smaller-target`.
