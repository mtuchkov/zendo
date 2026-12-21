# Critic review, round 3: commit e34f67a8 (fixes of N2 and N3 of round 2)

Reviewed: `e34f67a8` on `refactor/large-module-move`, against the round-2 report
`critic-278s2-2.md`, `AGENTS.md` and `.skills/tea-component/SKILL.md` §11. The log of the full
check of this tree (`/tmp/s4-check-278i.log`) shows clippy, 4950 tests passed (16 skipped) and the
doc tests green. I built nothing.

## N2: fixed

`src/core/app/write_large_tests.rs:286` now names only DOC-32 ("The system shall let the user edit
a document of each size in write mode"), which the test checks. FILES-19 no longer appears in the
file. The round-2 report also asked for a handoff note that "a new file opens in write mode" has
no requirement. That note is missing (finding 2).

## N3: not fixed (the drop hides a read)

- **Same value: yes.** `Shape::default()` in `src/text/windows/mod.rs:41-43` is
  `Self { budget: BUDGET, margin: MARGIN }`, so `Shape::default().margin == windows::MARGIN`.
  Production behavior does not change.
- **Report and baseline agree: yes.** `tests/graph-baseline.toml`, the summary and the
  `core -> text` arrow of `tests/app-graph.md` (359 -> 358), the fan-out and cohesion rows of
  `large` and `core::large::registry`, the item list of `graph_cross_edges`,
  `tests/app-graph.dot` and `tests/app-graph-top.dot` (22 -> 21) all show the same one-pair drop.
- **Honest drop: no.** The pair `LargeDocs -> text::windows::fn` really goes, because the code no
  longer names the free code of `text::windows`. But it is replaced by a read of the public field
  `Shape.margin` on the value of an associated function call. §11, second item: "The graph does not
  type a call through … an associated function (`T::new(..)`)". `returns.rs::called` types only
  free functions (`Kind::Free`). The report confirms this: after the commit the `large` fan-out row
  lists `Shape, Shape.budget` but no `Shape.margin`, and no `LargeDocs -> text::windows::Shape
  (reads)` item appears. If the graph saw the read, the pair would count in `graph_foreign_reads`,
  where the same kind of read already counts: `core::large::owner::Large -> text::windows::Shape
  (reads)` (`tests/app-graph.md:3605`). The honest counts of this commit are therefore
  `graph_cross_edges` 1054 and `graph_foreign_reads` 739, not 738. The design did not change:
  `LargeDocs` still takes the margin from `text::windows`, now through a field that the graph cannot
  see instead of a constant that it can. One counted item became an uncounted one. §11 says a
  critic rejects a lower count that comes from such code.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `src/core/large/registry.rs:93` `margin: Shape::default().margin`; `tests/graph-baseline.toml` `graph_cross_edges = 1054` | medium | COMP-2 (graph honesty), tea-component §11 | The cross edge is lower only because the field read on an associated function call is invisible to the graph. That read would add `LargeDocs -> text::windows::Shape (reads)` to `graph_foreign_reads` (738 -> 739). The commit message calls this a drop, but no design changed. | Revert N3: `margin: windows::MARGIN`, `graph_cross_edges = 1055`, and regenerate `tests/app-graph.md` and the `.dot` files (N3 was optional in round 2). A visible read (for example `let shape: Shape = Shape::default();`) would make `graph_foreign_reads` 739, a raised number, so it is not a fix either. Lower the count only through a real change where `LargeDocs` no longer needs the margin value from `text::windows`, and show that the graph sees every read of it. | open |
| 2 | `.agents/handoffs/fix-graph-parent-reads.md` | low | AGENTS.md, requirement authority (no new ID without the user) | Round 2 asked to note, for the user's review, that "a new file opens in write mode" has no requirement, since FILES-19 does not cover it. The handoff has no such note. The older code still cites FILES-19 for it (`files_open.rs:74`, `library.rs:50`, `library_said.rs:36`, `out.rs:36`). That is outside this change, but it is the reason for the note. | Add one line to the open items of the handoff (or the PR description) that names the gap for the user. Add no ID. | open |

## Verdict

REJECT. N2 is fixed. N3 is not: the value is the same and the report files agree, but the lower
`graph_cross_edges` comes from a read that the graph cannot see (§11), not from a change of the
design. Revert N3 to `windows::MARGIN` with `graph_cross_edges = 1055`, or make a real change of
what `LargeDocs` depends on. Add the handoff note of finding 2.
