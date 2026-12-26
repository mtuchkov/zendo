# Critic of R1 part G, round 4 (fixes P1, P2 of critic-r1g3.md)

Change: `git diff 6e46b660 6c07361f` (chain `172b1108..6c07361f`, autosquashed, 5 commits). Clone
`/data0/tmp-s4/s6/crit-r1g4`, target `/data0/tmp-s4/s6/crit-r1g4-target` (deleted at the end).

## Verdict

**Approved. No finding.** P1 and P2 are fixed. No new defect, no medium or high finding, so no fix
round. No low finding for the handoff.

## Findings

| # | Sev | Where | Finding | Suggested fix | Goes to |
| - | --- | ----- | ------- | ------------- | ------- |

(none)

## Fix check

- P1 (`tests/sessions_term/handoff.rs`, `args`): the raw text is cut at the first `"\ntick "`, and
  the whitespace is dropped only after that. `screen::printed` ends each row that is not wrapped
  with `\n`, and the mock prints `tick N\r\n` on a row of its own. So a tick line always starts
  with `\ntick `. A path holds `/`, not `tick ` with a space, so it cannot end the arguments.
  `"mock cli:"` starts the first row, so a wrap cannot split it. Probes ran in my clone with a
  temporary `eprintln!` of the raw text, then went back with `git show HEAD:… >`; `git status` is
  clean.
  - **A: `TMPDIR` that holds `tick`** (`/data0/tmp-s4/s6/crit-r1g4-tick`): 5/5 handoff tests passed.
    The raw text shows all of the arguments, path and prompt included, before the tick lines, so
    `!said(.., "Continue")` in `ctrl_o_during_a_turn_waits_for_its_end` checks real arguments.
    Log: `crit-r1g4-p1a.log`.
  - **B: the wrap just before the space of "Continue it."** (`TMPDIR=…-tick` + 11 `x`): in
    `handoff-late` the rows read `…stopped. Continue\n it.`, and 5/5 passed. Log:
    `crit-r1g4-p1b.log`. The path appears twice before the prompt, so a longer `TMPDIR` moves the
    prompt by an even number of columns. In this clone that cannot put the space in the last
    column.
  - **C: the space in the last column, where it is lost** (`TMPDIR` with one wide character `字`
    placed so that the terminal wraps it early, which moves the prompt by an odd number of
    columns): the rows read `…stopped. Continue\nit.`, so the space was lost, and 5/5 passed. Log:
    `crit-r1g4-p1c.log`.
  - **M1: wrong argument, with the `tick` `TMPDIR` of A**. `CONTINUE` was changed to "The last turn
    was stopped. Continue." and the prompt was always given (`events_said.rs`). The 3 argument
    tests failed (`ctrl_o_during_…` at :134, `ctrl_o_again_…` at :170, `claude_code_starts_…` at
    :234). The 2 other tests passed. Log: `crit-r1g4-m1.log`.
  - The doc comment of `args` describes the new cut correctly. The message of `6c07361f2` is still
    true. The cut at the tick line folds into the same fix, and the history never held the
    defect that depends on the path, so the message does not need to name it.
- P2: the rev 8 note of `docs/zendo/internals/pillars.md` and D-RG5 of `r1g-user-items.txt` now
  record "small features" (the paragraph of the ground) and "S6 kept this." (the open point on the
  guards). I compared the text with base `172b1108`, and every cut is now recorded. `doc_limits`
  passes.

## Evidence

- Full check on `6c07361f` (exact tree, `CARGO_INCREMENTAL=0`), log `/data0/tmp-s4/s6/crit-r1g4-full.log`:
  - clippy `--all-targets -D warnings`: ok.
  - nextest: 5678 passed, 14 skipped, 0 failed.
  - Doc tests: ok.
  - `cargo +1.100.1 fmt --all -- --check`: ok.
  - `.githooks/baseline-check.sh --base 172b1108`: ok for all five baselines.
  - `git status`: clean, so the graph is current.
- Baselines vs `172b1108`: `model_cells` went from 2 to 0 (its `[numbers]` entry went too), and
  `governance_exceptions` went from 84 to 83. Only a comment changed for `test_arrange`. No
  number rises.
- Messages: all 5 commits pass `.githooks/commit-msg`. Author and committer are the user. There is
  no attribution and no Co-Authored-By line. Neither `Cargo.toml` nor `docs/book` changed.
- Range-diff `172b1108..6e46b660` vs `172b1108..6c07361f`: commits 2-4 are unchanged. Only commit 1
  (the note) and commit 5 (`args`) differ, as the report says.
- Note, not a finding (not new): the three argument tests wait until `args` is not empty, which
  means `"mock cli:"` has been printed. The mock prints its whole line in one write, which arrives
  in one read of the PTY, so a partial line is very unlikely. This wait is the same as before the
  change.
