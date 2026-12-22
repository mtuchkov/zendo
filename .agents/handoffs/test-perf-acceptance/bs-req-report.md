# Boyscout part II (requirements): branch test/perf-acceptance (#369)

Change: `git diff 31f37065...f1da860c` (8 commits, 15 files). Rules: AGENTS.md sections Project
structure, Documentation and requirement authority, No AI attribution, Failure requirements, Code,
Tests, Book, Commits, Visual evidence; VERSION.md; skill part II of f1da860c.

## Findings

| ID | part | severity | rule | where | summary | fix |
|---|---|---|---|---|---|---|
| B-1 | requirements | medium | AGENTS.md, Documentation: a specification states only requirements that stay valid in every milestone; temporary behavior goes to the milestone (template: mechanisms and numeric limits belong in the code) | docs/zendo/internals/frame-and-budget.md:116 | The new paragraph says that on `main` opening the chat and expanding every folder are over 8 ms. That is a fact about today's code: a known gap of BUDGET-1, which will change. The paragraph also repeats the gate rule (reference +20 %), a process rule that AGENTS.md "Boyscout review" and the skill already hold. The spec is `implemented`; the gap is recorded nowhere that tracks temporary behavior. The doc is at 998 of 1,000 words. | Move the sentence about the two steps over 8 ms to `docs/milestones/tea-architecture.md`, which already lists "the time budget on very large notes" as open for the user. Leave at most one line in the spec that links the gate to AGENTS.md, "Boyscout review". |
| B-2 | requirements | low | AGENTS.md, Tests: tests name the requirements they verify; a test of a rule of AGENTS.md names its section | src/runtime/terminal_perf_tests.rs:346, :370, :382, :391 | `a_step_over_its_gate_fails_the_check`, `each_step_keeps_its_best_of_the_runs`, `the_runs_that_perf_compare_asks_for` and `a_test_lists_the_references_of_its_steps` test the harness of part III: the gate +20 %, the best of three runs, `ZENDO_PERF_RUNS`, the PERF-REF lines for perf-compare.sh. They name only BUDGET-1 (8 ms per cycle), which none of them checks. | Name "AGENTS.md, Boyscout review (part III)" in their comments, with BUDGET-1 or in its place. |
| B-3 | requirements | low | AGENTS.md, Tests: a test that cannot run in parallel is `#[serial]` and states the reason in a comment at the test | src/runtime/terminal_perf_tests.rs:287, :295, :320, :340 | The four perf tests are `#[serial_test::serial(shown)]`. The reason (one loop at a time: `RESULTS`, the wait of the loop, the shown frame) is only in the doc comment of the static `RESULTS` (line 57), not at the tests. | Add the reason in the comment of each of the four tests, as `terminal_frame_tests.rs:82` does. |
| B-4 | requirements | low | AGENTS.md, Code: prefer iterators to nested loops | src/runtime/terminal_perf_data_tests.rs:159, :133 | `tree` nests three `for` loops (folder, sub, file). `transcript` nests a `while` inside a `for`. | Build `tree` from one iterator over the (folder, sub, file) triples (`flat_map`). Build the turns of `transcript` from an iterator that gives the events of each turn. |
| B-5 | requirements | low | AGENTS.md, Tests: test-driven development, a test first | .githooks/perf-compare.sh:107 | The awk program that gives the verdicts has no test: within, lower the reference, new step, removed, no value, the reference of rev-a or rev-b, the exit code. The overlay of the test onto a revision without it (lines 54-62) has no test either. `tests/boyscout.rs` tests only the checker, which repeats the rules but does not run this script. | Let the table part take two `.perf` files with no build (a function or a mode of the script), and test it with fixed PERF/PERF-REF lines for each verdict. |
| B-6 | requirements | low | AGENTS.md, Project structure: `about` says what lives where; a change needs the approval of the user | project-structure.toml:45 (and :40) | The `about` of `.boyscout` names parts I and II and the critics, but not the table of part III that the file now holds. The `about` of `.skills` describes zendo-boyscout without performance. Not wrong, but stale. | Show the user a one-line diff of the two `about` texts and ask for approval, or let the user decide "no change needed". Do not edit the file without approval. |

## Checked, no finding

- Project structure: the new files are in `src/runtime` (code modules) and `.githooks`. No top-level folder or folder of `docs/` changed, and `project-structure.toml` did not change.
- Requirements and status: no new requirement ID and no retired ID. The acceptance blocks name existing BUDGET-1 (a known decision, waiting for the review of the user; the issue body asked for it). Each named acceptance test is a test function (traceability passes). The front matter enum is valid.
- Documents: no decision record, no new doc, and the tree and links are unchanged. The doc is 998 words by the doc_limits count, under the limit; doc_limits passes with an unchanged baseline.
- Failures and user data: tests write only generated data in `test_folder::temp` folders. `perf-compare.sh` writes only under `mktemp -d`. `user_data_writes` passes and no new `OWN` entry is needed.
- Tests:
  - Each perf test cleans its folder at its start (`root`) and has a folder of its own.
  - No environment variable or current directory changes. `ZENDO_PERF_RUNS` is only read; `without_stalls` is thread-local.
  - Polls use `WITHIN` (30 s) and name what they wait for. The loop timeout is `ENDS_WITHIN`×5.
  - The time bound runs at most three times and passes at the first run within the bound. The exactly-three mode under `ZENDO_PERF_RUNS` follows the user's "best of three runs" decision on #369.
  - The debug build skips the perf runs, as decided.
  - `tests/boyscout.rs` tests use their own repo folders, which they clean first.
  - The module doc names AGENTS.md, "Boyscout review".
- Code:
  - `external_programs` passes and has no new `KNOWN` entry; the agent `/bin/false` is the pattern of existing tests.
  - No utility for the user. No workflow changed, so no actionlint was needed.
  - Non-test sources stay within limits: `terminal.rs` has 278 lines. `code_size` passes.
  - Tests live in `*_tests.rs` files.
- Checks: in `/data0/tmp/s49/check10.log` (EXIT 0, 4220 passed, 13 skipped) and the implementer's `impl-369d-check.log`, these pass: traceability, doc_limits, code_size, core_source, core_update, project_structure, handoffs, book_review, snapshots and boyscout (all 47).
- References table: each line of `terminal_perf_reference_tests.rs` equals the origin/main column of `/data0/tmp/s49/compare3.out`, rounded up to the next whole ms. That is the run of 31f37065 with three runs; for example 8,486 → 9, 11,773 → 12, 3,446 → 4, 6,079 → 7.
- Commits:
  - All 8 messages pass `.githooks/commit-msg`.
  - Each commit raises PATCH by 1 and Cargo.lock agrees. The first commit jumps 0.163.8 → 0.163.76, above the other branches at 0.163.x (acp-one-lock 0.163.75).
  - The head 0.163.83 is above `main` 0.163.8. origin/ci/boyscout-rule-drift is at 0.163.78, below the head.
  - The author is the user.
- No AI attribution: no Co-Authored-By line, no tool or model name, and no session link in the messages or the diff.
- Visual evidence and book: the screen and the book did not change.

## Note for the pull request (not a finding yet)

No pull request exists for the branch. #369 is a Task, so its description needs `## Requirement
changes`, for example: `- BUDGET-1 (docs/zendo/internals/frame-and-budget.md): four release-build
acceptance tests that hold each step of the loop within its gate on main`.
`.githooks/pr-requirements.sh` checks that section.
