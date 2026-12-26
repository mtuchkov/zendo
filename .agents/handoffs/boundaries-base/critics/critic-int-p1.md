# Critic: P1 integration onto boundaries/base (round 1)

Range: `fd6a6e6b..726b9d18` on `boundaries/base` (`f9f299dd` handoff refresh, `5b5286b8` P1 squash,
`726b9d18` docs). Source: `/data0/tmp-s4/s6/p1` `36bcd19a..e32a71fa`. Clone
`/data0/tmp-s4/s6/crit-int-p1` at `726b9d18`, target `/data0/tmp-s4/s6/crit-int-p1-target` (deleted
at the end). Logs and helpers: `/data0/tmp-s4/s6/crit-int-p1-tools/`.

## Verdict

**Changes requested, low only.** The code of the squash is accepted: it carries exactly the source and
the base, the conflicts are resolved keeping both sides, the graph is honest, no baseline rose, the
full check is green, and the platform crate depends on base only. Two low findings in the handoff
text of the docs commit `726b9d18` (round 1, so they get a fix; a fixup of `726b9d18` is enough, no
code change). `f9f299dd` has no finding.

## Findings

| ID | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| L1 | `.agents/handoffs/boundaries-base.md` lines 3-5, 66-68, 242 | Low | AGENTS.md Handoffs (state what is done, what is next) | At the tip the head line still says "Head at the handoff: the commit that refreshes this file, on `fd6a6e6b` (pushed)"; §2 still says "Rows 18 (P1) and 19 (R1) are in work (§3)" while §3 says P1 is done; §4 item 1 "P1 is done locally" is a state, not a next step. §2 "Part 2 entries" has no P1 entry (S6 has one). | Head line: `726b9d18` on `5b5286b8`, not pushed (origin `fd6a6e6b`); §2: row 18 done locally, push and CI open; drop or reword §4 item 1; add a P1 line to "Part 2 entries" (one line with `5b5286b8`). |
| L2 | `.agents/handoffs/boundaries-base/review-of-the-user.md` "From P1" | Low | AGENTS.md (new IDs only in a user-reviewed spec; drafts non-authoritative) | The plan's Done paragraph sends "the decisions D-A1..D-D10" and the layout departures to `review-of-the-user.md`, but "From P1" names neither them nor the new requirement PILLAR-18 (pillars.md revision 7, draft), the changed IO line of `AGENTS.md` (Architecture: "or `crates/zendo-platform/src`") and the ADR 0049 layer row and note. The brief's five items are all there; these are what the user must also see at the final review. | Add one item: PILLAR-18 and pillars.md revision 7 (draft), the AGENTS.md IO line, the ADR 0049 row/note, the decisions D-A1..D-A5, D-B1..D-B5, D-C1..D-C19, D-D1..D-D10 (reports `p1a`..`p1f`) and the layout departures (app assembly at the runtime root, `event_loop`, `tree_git` in documents), auto-approved for the final review. |
| I1 | `project-structure.toml:214` | Info | AGENTS.md Project structure | The entry `crates/zendo-runtime/src/runtime/platform` names a path that no longer exists at the tip; `docs::structure::check` does not test existence, so no check fails. It is recorded as item 2 of "From P1" and must wait for the user. | None now (user's diff). |
| I2 | `tests/graph-baseline.toml` comment of `graph_platform_to_pillar`, `pillar_keys.rs:6` | Info | - | Comments still say "(src/runtime/platform)"; same in the source and the base, accepted by the P1 critics. | Optional, with the next touch of these files. |

## Evidence

- **Squash = source + base.** `git merge-tree --write-tree --merge-base 36bcd19a f9f299dd e32a71fa`
  gives tree `e8bc92bb` with conflicts in exactly six files: `exit_tests.rs`, `pillars.md`,
  `graph-baseline.toml`, `app-graph.md`, `app-graph.dot`, `app-graph-top.dot`. `git diff e8bc92bb
  5b5286b8` touches only these six files: every auto-merged file (renames, adds, deletes, the three
  renamed files `driver_msgs.rs`, `driver_tests.rs`, `exit_tests.rs` with base's edits) is byte-equal
  to the mechanical merge. Resolutions read hunk by hunk:
  - `exit_tests.rs`: base's `assert!(!query::docs(&app).writing(), "read mode")` + P1's `run(`.
  - `pillars.md`: P1's retired line (PILLAR-5 replaced by PILLAR-18) + base's "Retired identifiers
    are never reused."; ranges kept on one line each; P1's open-point rows, the screen/machine/media
    row shortened. `doc_limits` and `traceability` pass.
  - `graph-baseline.toml`: P1's `graph_platform_to_pillar = 0` text; base's `graph_top_cycle_cut`
    comment (the S6 removal dropped `graph_core_to_io`, so P1's comment naming it would be stale)
    with value 22.
  - Graph files: regenerated.
- **Semantic conflicts.** Files changed by `36bcd19a..f9f299dd` ∩ files P1 deleted or renamed = the
  three renamed files only; the base range deleted no file. Mentions of `runtime/platform` /
  `runtime::platform` at the tip vs the source differ only by the S6 removal's test edits in
  `app_graph.rs` (`does_io(module("runtime::platform::clipboard"))` stays valid: the crate keeps the
  module path). `graph_core_to_io` at the tip appears only in history text of ADRs and milestones,
  the same set as `f9f299dd`.
- **Graph.** `ZENDO_UPDATE_GRAPH=1 cargo nextest run -p zendo-checks --test governance app_graph`:
  162 passed, `git status --porcelain` empty: byte-equal.
- **Baselines** (`f9f299dd` -> tip): `graph_cross_edges` 1189->1179, `graph_platform_to_pillar`
  92->0, `graph_top_cycle_cut` 23->22, `governance_exceptions` 85->84 (exception line of
  `graph_platform_to_pillar` removed); `lists-baseline.toml` 14 items follow moves (baseline-check
  "Auto approve"); no other baseline file changed. None rose.
- **Full check on `726b9d18`** (`crit-int-p1-tools/check.log`, first run, no rerun, no crash):
  clippy `-D warnings` 0; nextest 5678 passed, 14 skipped, 0 failed; doc tests 0; fmt 1.100.1 0;
  `.githooks/baseline-check.sh --base f9f299dd` 0; tree clean after.
- **Platform crate.** `cargo tree -p zendo-platform -e normal`: only `zendo-base`. Planted
  `zendo_core::core::app::App::default` in `crates/zendo-platform/src/lib.rs`: `error[E0433]: cannot
  find module or crate zendo_core` (file restored by copy, tree clean).
- **Messages.** `.githooks/commit-msg` exits 0 for `f9f299dd`, `5b5286b8`, `726b9d18`. Author and
  committer Mikhail Tuchkov; no Co-Authored-By, no AI attribution (the "Claude" hits in the diff are
  product text: Claude Code sessions, `Focus::Claude`, `claude_task`).
- **No forbidden changes.** `git diff f9f299dd 726b9d18 -- project-structure.toml docs/book
  tests/snapshots` empty; `Cargo.toml` only adds `crates/zendo-platform` to members and
  default-members; no version change.
- **Docs commit.** Critic reports p1a, p1b, p1c, p1d, p1f, p1g and `p1-plan.md` are byte-equal to the
  scratch copies. `review-of-the-user.md` holds the five brief items: (1) the rule changes of
  2026-12-25 evening as the user's decision (AGENTS.md still five rounds), (2) the
  `project-structure.toml` need with critic-p1d I3, (3) I4, (4) I1 hook moves and F2/F3, (5) the
  pending records N13, L1 of r1afix5, part 4 (8 shapes), part 5 (11 items, 198 vs 187), r1bfix N1,
  the k1 gap; also critic-p1g L1/L2. All match `orchestrator-state.md` "Pending records". Each is
  marked auto-approved; docs stay draft. The s6-state numbers (93->8 of part B, 22/15 names) match
  the reports.
- **`f9f299dd`.** Hashes `36bcd19a`, `26ed714d`, `232afa14`, `3b1fde36`, `3e16bfcc`, `fd6a6e6b`,
  `19e350e8`, `16b8f320` exist with the named subjects; origin heads (ls-remote) match the table
  (`wip/s6-agent12` 25c36bc5, `wip/s6-docs7` 35847d5d, `wip/s6-removal` 780b1ed2, `wip/s6-docs9`
  ea39b20c, `ci/chain-tip` 19e350e8). `wip/p1-platform-2` is now `ee436b70` (16b8f320 is its
  ancestor; true at the time, and the tip calls it an older copy). Gate G1 text is consistent. No
  finding.
