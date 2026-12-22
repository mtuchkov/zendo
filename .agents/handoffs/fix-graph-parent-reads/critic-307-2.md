# Critic review 2 of #307 (c1b3b01e), wrap-up

Verdict: **accept**. Findings 2–6, 8 and 9 of `critic-307-1.md` are fixed. Finding 1 goes to the
PR body, and finding 7 is optional and was not done. No key number changed. I read the code; I
did not run cargo.

## Findings of review 1

| # | Outcome | Check |
| - | ------- | ----- |
| 2 | fixed | The reason of `graph_top_cycle_cut` no longer names phase 3. "The moves of `Theme`, `memo` and the paths of the config" match the items of `tests/app-graph.md`: 21 `text → core::ui` pairs and 3 into `setup::config::paths`. It names no step for the other 8 pairs (`responsiveness → telemetry` 4, `setup → runtime` 2, `docs → setup::doctor::fix` 2), but "lower it" claims no more than that. The diff of the baseline changes only this reason. |
| 3 | fixed | `the_fewest_cut_is_exact_where_the_cheapest_arcs_are_not`: the arc `u → v` (3) and the arcs `v → pᵢ` (2) and `pᵢ → u` (5). A cut must break the three cycles: either `u → v` (3), or one arc of each path, at least 3 × 2 = 6. So the exact cut is unique, the greedy cheapest-arc cut is 6, and the assert `[(u, v)]` separates the two searches. `between_of` reuses the pairs `(i, i+1000)` on every arc. That does no harm: `fewest` takes the `len` of each arc and never joins the sets. The old case is now `the_fewest_cut_breaks_each_cycle`, with a true comment, and its cut (`a → b`, `c → a`) is unique too. |
| 4 | fixed | Distance 0 is checked on both paths of `distance`: `core::c::Z → core::c::C` takes the arm `x == y`, and `text::Z → text::Line` takes the fallback `_ => 0`. The comment and the ADR name level 0. |
| 5 | fixed | The doc of `BOUND` now says "2ⁿ·n²". The optional incremental `back` was not done; that is acceptable. |
| 6 | fixed | `report_cycles::section_of` cuts the report from `\n## Cycles\n` up to `report::ITEMS`. `markdown` writes `section` and then `ITEMS`, so the cut gives back the exact output of `section`, and the new test `the_section_of_the_cycles_is_read_back_from_the_report` checks that round trip and the `None` case. The comparison is deterministic: `between` is a BTreeMap of BTreeSets, `sets` come from a BTreeSet, the DP has a fixed order and keeps the first tie, and each cut is sorted. The text of the section does not change: a `\` at the end of a line drops the indent of the next one, and the split `write!` gives the same bytes. So `tests/app-graph.md` stays current without a rewrite. The ADR line now says "the cycles or the items of the keys". |
| 8 | fixed | The comment above `the_numbers_of_the_graph_of_the_app_only_go_down` and the changed lines of the commit are at most 100 characters. The longer lines in `app_graph.rs` and `report.rs` are older. |
| 9 | fixed | Consequences now say that a method counts for its type wherever its `impl` is, with the 5 pairs from `core/ui/ink.rs`. |

ADR 0047 has 974 words after the front matter without the table marks (977 before), the same
count as review 1, so it stays under 1,000. `.githooks/commit-msg` accepts the message, and the
commit has no AI attribution.

## New findings (for later)

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | -------- | ------------- |
| N1 | `app_graph.rs` the new `## Cycles` assert | info | `report_cycles::section(&graph)` runs the exact search again on every run, not only under `ZENDO_UPDATE_GRAPH`: two searches in a normal run, three or four in an update run. At 14 groups this costs nothing. At the bound of 20 it is about 4·10⁸ steps per search at opt-level 0. | Optional: compute `components` and `tops` once and pass them to `keys` and `section`, as review 1 suggested (finding 5). |
| N2 | ADR 0047 Context | info | The commit also removes two lines that review 1 did not ask about: the "by design" keys that motivate the weight, and the measured move of `ui::memo` on a copy, which showed that the model predicts the cut. The commit message does not mention these removals. Nothing that remains refers to them. | Optional: name the removals in the PR body, or restore the `ui::memo` measurement, which still fits under 1,000 words. |
| N3 | `Cargo.toml` | info | This commit, like the four before it on the branch, keeps `0.165.118`. AGENTS.md asks for a version bump in each commit. The branch is above `main` (`0.163.8`). | Settle this with the convention of the stack before the merge (`version-bump.sh above`). |
