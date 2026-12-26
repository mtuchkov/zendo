# Critic of R1 part G, round 3 (fixes N1-N5 of critic-r1g2.md)

Change: `git diff f33812a8 6e46b660` (chain `172b1108..6e46b660`, autosquashed, 5 commits, the new
`6e46b660f` fixes N5). Gate draft `r1g-gate` `85a25c51`. Clone `/data0/tmp-s4/s6/crit-r1g3`, target
`/data0/tmp-s4/s6/crit-r1g3-target` (deleted at the end).

## Verdict

**Changes requested: 1 medium, 1 low.** N1, N2 and N3 are fixed. N4 is fixed for the three cuts it
named, but two other cuts of the change are recorded nowhere (P2). The N5 fix sees through a wrap
and still fails on a wrong argument. But it adds a new defect of the same kind: the tests now pass
or fail with the temp folder path (P1).

## Findings

| # | Sev | Where | Finding | Suggested fix |
| - | --- | ----- | ------- | ------------- |
| P1 | medium | `tests/sessions_term/handoff.rs:65-70` (`args`), commit `6e46b660f` | The fix brings back the defect it removes, in another form: a test that passes or fails with the path. `args` now strips all whitespace *before* it cuts at `"tick"` (it used to cut at `"tick "`, with a space). The printed arguments start with `--mcp-config <TMPDIR>/zendo-ui-handoff-…/.zendo/sessions/1.mcp.json --settings …`, before the prompt. So if the temp folder path holds the letters `tick` anywhere (`/home/stick`, `/tmp/ticket-42`), the cut lands inside the path and drops the prompt. Shown here: with `TMPDIR=/data0/tmp-s4/s6/crit-r1g3-stick`, `ctrl_o_again_stops_the_turn_and_continues_in_claude_code` and `claude_code_starts_if_the_turn_does_not_stop` fail ("the prompt to continue: --mcp-config/data0/tmp-s4/s6/crit-r1g3-s"), and `ctrl_o_during_a_turn_waits_for_its_end` passes without checking anything, because its `!said(.., "Continue")` looks at a cut string. The handoff.rs of `f33812a8` passes all 5 tests with the same `TMPDIR`. The commit says "the three checks of the arguments hold at any wrap", which holds, but they now depend on the path. | Cut at the first tick line in the raw text, *then* strip whitespace. For example `let raw = a.terminal_printed(0); raw.split_once("mock cli:").map(\|(_, rest)\| rest.split("\ntick ").next().unwrap_or(rest).split_whitespace().collect()).unwrap_or_default()`. A tick line always starts a row (`\r\n` comes before it), so a wrap cannot split its marker. Then rerun the probe with a `TMPDIR` that holds `tick`. Fold it into `6e46b660f`. |
| P2 | low | `docs/zendo/internals/pillars.md` rev 8 (vs base `172b1108`), note of rev 8, D-RG5 of `r1g-user-items.txt` | N4 asked that each cut be recorded. Two cuts of the change are still recorded nowhere: (1) "small features" after "Media (`media`)" in the paragraph of the ground; (2) "S6 kept this." in the open point on the guards that count `screen`, `machine` and `media`. A reader loses little (one says why the plain modules have no pillar rules; the other is history), but the record is not complete. Everything else is recorded: the Retired sentence, the seams sentence and the seams item in the core list, the platform parts and "of no pillar", and PILLAR-7 in the root-models open point. | Add both cuts to the note of rev 8 and to D-RG5. They fit, because the note does not count toward the 1,000 words. |

## Fix check (N1-N5)

- N1: the `model_cells` comment in `tests/core-baseline.toml` has the suggested wording. Fixed.
- N2: the field, the helper and the column are `moved` / `items_moved`, and the draw probe of a long turn
  prints only its time. Fixed. The list field in `items.rs` is still named `walked`, and its doc says it
  counts moves. N2 did not ask for that rename.
- N3: D-RG2 names the three files, and D-RG5 names the Open points row and the cuts of round 2/3. Fixed,
  apart from P2.
- N4: "each takes the facts of the others in its messages and asks for the rest in its outs" and "(layer
  `core` or `runtime`)" are back word for word (the paragraph matches base `172b1108`). The new cuts lose
  nothing a reader needs:
  - The seams sentence is now a Related link, and its title carries the gloss.
  - The platform parts and "belongs to no pillar" are in ADR 0045 (lines 45-46, the linked Source). ADR
    0049 also lists them. PILLAR-1 already puts the platform apart from the pillars.
  - The PILLAR-7 row still says the same thing.
  - `doc_limits` passes (1,000 words), and the docs of `d3d86675c` are byte-equal to the tip.
  - The rev 8 note no longer claims that the groups paragraph points to PILLAR-11, so it agrees with the
    text.
  - The cuts are recorded, apart from P2.
- N5: the commit is a commit of its own. It names the defect (`claude_code_starts_if_the_turn_does_not_stop`
  passed or failed with the path of the clone) and its cause (rows joined with no space, the end-of-row
  space lost, the wrap moving with the folder tag and the mock ID). `said` strips whitespace on both
  sides, so a wrap anywhere, inside a word too, cannot change the result.
  - Mutation M1 (made in my clone, then put back): `CONTINUE` = "The last turn was stopped. Continue." and
    the prompt always given (`Some(CONTINUE)`). All three argument checks fail
    (`ctrl_o_during_a_turn_waits_for_its_end`, `ctrl_o_again_…`, `claude_code_starts_…`). So the test
    still fails on a wrong argument.
  - The path dependence is P1.

## Evidence

- The full check on `6e46b660` (exact tree, `CARGO_INCREMENTAL=0`):
  - clippy `--all-targets -D warnings`: ok.
  - nextest: 5678 passed, 14 skipped, 0 failed.
  - Doc tests: ok.
  - `cargo +1.100.1 fmt --all -- --check`: ok.
  - `.githooks/baseline-check.sh --base 172b1108`: ok for all five baselines.
  - The tree stayed clean, so the graph is current.
  - Log: `/data0/tmp-s4/s6/crit-r1g3-full.log`.
- Baselines vs `172b1108`: only `model_cells` 2 -> 0 and `governance_exceptions` 84 -> 83 changed. Nothing
  rises.
- P1 probe: `/data0/tmp-s4/s6/crit-r1g3-m2.log` (tip, `TMPDIR` with "stick": 2 failed) and
  `crit-r1g3-m2-old.log` (handoff.rs of `f33812a8`, same `TMPDIR`: 5 passed). The file went back to the
  tip with `git show 6e46b660:… >`, and `git status` is clean.
- Mutation M1: `/data0/tmp-s4/s6/crit-r1g3-m1.log` (3 failed). The file went back the same way, and the
  status is clean.
- Messages: the five commits and the gate commit pass `.githooks/commit-msg`. Author and committer are the
  user. No attribution, no version bump, no `docs/book` change.
- Gate: `git format-patch -1 85a25c51` equals `r1g-gate-pr.patch` (From line aside), its parent is
  `6e46b660`, and `git apply --check` on the tip is ok.
