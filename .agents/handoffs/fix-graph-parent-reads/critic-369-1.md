# Critic report: #369 on the stack of #177, round 1 (0b647efb..f782c35f)

Branch `test/perf-acceptance-stack`, worktree `.worktrees/4`. Role: critic, fresh context; did not
write the change. Read-only: no cargo, no change of the worktree but this file; scratch in
`/tmp/critic369.*`.

## Verdict: changes needed

The merge keeps both sides, the port measures what the branch measured, and F1, B-1 to B-5 and
B-7 are fixed right, with a test where code changed. One medium finding: on the stack,
`.githooks/perf-compare.sh origin/main <head>` cannot give a table today, so part III, as
AGENTS.md states it, cannot run with the committed tool until `main` holds the perf test.

## Findings

| # | location | severity | problem | suggested fix |
|---|---|---|---|---|
| C-1 | `.githooks/perf-compare.sh:49-69` (`overlay`, `copy`); `.skills/zendo-boyscout/SKILL.md` part III "The run"; AGENTS.md "Boyscout review", part III | medium | The local `origin/main` (31f37065) has no `src/runtime/terminal_perf_tests.rs`, so the script overlays the test of the checkout, which is the stack port. That port uses the API of the stack: `crate::core::shared::agent::Event`, `core::app::query::root`, `setup::config::settings_of`, `Msg::agent`. Main does not have these (`src/core/shared/agent*` and `src/core/app/query.rs` are absent at 31f37065). The build of rev-a fails, the script prints "no numbers of …", and it exits 2. It fails loudly and gives no wrong table, but no table at all. Part III can run on the stack only (a) after `test/perf-acceptance` is merged into `main`: then `main` has its own test, written for its API, no overlay happens, and the stack keeps its port; or (b) with `perf-compare-local.sh`, which overlays rev-a from `/data0/tmp/perf-tool` (the tests of `origin/test/perf-acceptance`). Its table awk is the same as the committed one (diff: one comment and the file arguments). It hard-codes `/data0/...` paths, so it cannot be committed. | Choose one. (1) Let the script take the source of the overlay for a revision without the test, e.g. `PERF_TEST_FROM=<rev>`: git archive of `src/runtime/terminal_perf*_tests.rs` of that revision, the checkout by default. Test it in `perf_compare.rs` like the overlay test, then run `PERF_TEST_FROM=origin/test/perf-acceptance .githooks/perf-compare.sh origin/main HEAD` and delete `perf-compare-local.sh`. (2) Or state the order in the stack handoff and the PR body: `test/perf-acceptance` goes into `main` before the stack leaves draft, and part III of the stack runs after the stack merges that `main`. In both cases, update the paragraph of `.agents/handoffs/fix-graph-parent-reads.md:161-169`. `perf-tool-188` is no longer needed, because the head of the stack now holds its own test (the overlay applies only to rev-a). |
| C-2 | `.agents/handoffs/test-perf-acceptance.md`, `.agents/handoffs/test-perf-acceptance/` (brought in by aba2a53c) | low | The handoff of another branch now lives on the stack. It says "Each commit raises PATCH by one" (`test-perf-acceptance.md:45`, `brief-part-ii-fixes.md:12`), which ADR 0041 replaced. AGENTS.md "Handoffs": `main` holds no handoff, and `tests/handoffs.rs` fails a PR to `main` that still holds it. | Add to the stack handoff a step that deletes `.agents/handoffs/test-perf-acceptance*` in the last commit of the #369 work, or move the notes that still matter into the stack's handoff now. Mark the PATCH line as stale, or drop it. |
| C-3 | `.skills/zendo-boyscout/SKILL.md:169-181` ("The check.") | low (nit) | The F1 rewrap leaves a short line ("lists; on a reference other than the one of the script (the table of") in the middle of the paragraph. | Reflow the paragraph to 100 columns. |

## What I checked, no finding

**Merge aba2a53c**
- Files changed on both sides since 31f37065: AGENTS.md, Cargo.toml/lock, `.githooks/boyscout.sh`,
  the skill, `terminal.rs`, `terminal_tests.rs`, `tests/boyscout.rs`.
  - For AGENTS.md, `frame-and-budget.md`, `perf-compare.sh` and `terminal.rs`, the branch diff
    (31f37065..^2) is the same as what the merge adds on the stack (^1..merge).
  - The skill differs only in the joined description line, which keeps "or of a rule on main" and
    Part III.
  - `terminal_tests.rs` differs only in the rustfmt of `waits_so_with`.
  - `boyscout.sh` keeps the stack's ADR 0041 rule-file check and the late-file check with
    `core.quotePath=false` and `read -r` (now in `changed_after`), plus all of part III.
- Every file of the branch is in the merge, except `tests/boyscout.rs`, which the stack moved.
  All 81 test names of the branch's `tests/boyscout.rs` are in `tests/governance/boyscout.rs` or
  `boyscout/performance.rs`. Each body is the same after normalization, except two bodies that
  differ only by rustfmt and `std::fs` → `fs`. No test of the stack is gone.
- Ported perf tests: the port in `perf-tool/` differs from the branch only in the three API
  lines (Context root, `settings_of` with `machine()`, the agent message) and in `Event` paths.
  The committed files differ from the port only in imports, rustfmt, `Msg::agent(event)` (=
  `Msg::Agent(event.into())`), the B-2/B-3/B-7 comments, and the B-4 generators. The steps, the
  waits, `drive`, `best_of_three` and the PERF/PERF-REF lines are the same.
- Writes stay in the test folder:
  - The lock folder is `Context::new(root).locks` = `root/.zendo/locks`. `machine()` on the stack
    has no lock field.
  - The telemetry goes to `root/telemetry-data`, the syntaxes to `root/syntaxes`, and the config
    to `root/zendo-config.toml`.
  - `keymap` is unset, so no file of the home folder is read. `root` is `test_folder::temp`.
  - The data test uses `test_folder::temp("zendo-perf-data-tree")` and cleans it first.
- The reference table still parses with the regexes of `boyscout.sh` (`listed_steps`) after
  rustfmt: 33 declared, 33 read.

**Findings of the earlier reviews**
- F1: `table_faults` loops over `origin/main main` only. The comments of the header and the
  function, and the skill, match. The new test `a_run_that_names_a_commit_of_the_base_branch_before_its_arrow_fails`
  passes `lower` as the base, with `lower` before `->`. Under the old loop, `$base` would accept
  it, so the test catches the regression. CI fetches with depth 0, so `origin/main` exists for
  stacked PRs.
- B-5: the `--table` and `--copy` modes reuse the functions of the full run. `--table` needs no
  git. 9 tests cover within, lower the reference, new step, removed, OVER, new step over the
  head's gate, both kinds of no value, best of runs, start on stderr, exit 2 for no numbers and
  for usage, and the overlay with and without the test. I ran `--table` by hand in `/tmp`: it
  gives the OVER row and exit 1. The folders are per test (`test_folder::own` + tag).
- B-4: `tree` builds one `flat_map` of the triples. `transcript` builds `turn_events` with
  padded zips. I traced it against the old loop, and the order of the seeded draws is the same:
  user text; then answer, call, answer, call while both last; then the end of the turn. The ranges
  are the same: `turn*n/users .. (turn+1)*n/users`. The hash test pins the count and the FNV of
  each generator. Its use of `Debug` of `Event` can only fail loudly.
- B-1: the spec keeps one line that links to AGENTS.md. The gap is in "Open for the user" of
  `docs/milestones/tea-architecture.md`. No requirement text, ID or status changed. Word counts,
  done like `doc_limits`: frame-and-budget 972, milestone 882.
- B-2, B-3, B-7: the comments name "AGENTS.md, Boyscout review (part III)". Each serial test
  states its reason. `start` is described the same way in the module doc, `START`,
  perf-compare.sh and the skill.

**Rules of AGENTS.md**
- Code limits: `terminal.rs` has 282 lines. The rest are `*_tests.rs` or files under `tests/`.
  No comment line of the two scripts is over 100 columns.
- Tests: no new sleep. The polls use `WITHIN` and say what they wait for. No env or cwd
  change: `Command::current_dir` only.
- Core/runtime: only test code in `src/runtime`. `src/core` is unchanged.
- No AI attribution in the diff or the messages. All 7 non-merge messages pass
  `.githooks/commit-msg`, and the merge header is exempt. Cargo.toml/lock are unchanged, which is
  right under ADR 0041.
- Failure requirements: `perf-compare.sh` writes only under `mktemp -d` or the folder that
  `--copy` names. No user data.

Not verified here: the build, clippy and the test runs (no cargo, as the brief says). The perf
harness has never run in release on the stack.
