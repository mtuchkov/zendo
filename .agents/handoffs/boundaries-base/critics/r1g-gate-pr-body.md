## Summary

Step 11.4 of plan R1 of the real boundaries (decision D-R1-12, gate G1): the eight numbers of
`tests/graph-baseline.toml` that no plan drives to 0 leave the gate and become information until
step 12b deletes the graph. The report keeps listing their items. Deleting the graph while
`graph-baseline.toml` keeps eight frozen numbers would be a way around #229; this PR makes each one
information with the approval of the user first.

`graph_cross_edges` is not one of them: the user removed it on 2026-12-26 (it counts legitimate
references between the top modules of `src/`; no TEA rule), with its number, its item of
`[numbers]` and its computation (`boundaries/base`, commit `892334f6`).

- `app_graph/failure_tests.rs` (new, test first): the eight keys are information; an information
  key keeps no number.
- `app_graph/failure.rs`: `INFORMATION` holds the eight keys (2 -> 10); the rule of
  `governance_exceptions` goes, since it is no key of the graph now.
- `tests/graph-baseline.toml`: the eight lines leave the numbers and go into `[information]`, each
  with its comment and reason; their eight items of `[numbers]` go.
- `governance_exceptions` moves to the head of `tests/lists-baseline.toml` (80 -> 72, the eight
  items of `[numbers]`), so that it outlives the graph; `exceptions.rs` reads it there;
  `app_graph.rs` no longer counts it as a key.
- `AGENTS.md`: the line on the count names `tests/lists-baseline.toml`.
- `.githooks/graph-changes.sh`: its header says that its comment of a pull request shows only the
  numbers before the first table of the graph baseline, so after this PR it no longer shows the
  eight keys nor the count of the exceptions.
- `tests/app-graph.md`: regenerated.

The keys of R1 that go to 0 (`graph_decisions_outside_owner`, `tea_components_without_shape`)
still gate. With `graph_root_fan_out`, the fan-out half of PILLAR-7 leaves the gate here, before
PILLAR-7 retires with the graph in 12b; the loose parts of the pillars
(`graph_pillar_loose_parts_<pillar>`) stay strict at 0 until then.

## User approvals

Only the user writes these eight lines (G1), unindented and outside a code block; this PR leaves
the gate only with them. The block below is inert: `.githooks/baseline-check.sh` skips fenced
blocks.

For `graph_cross_edges` the pull request to `main` needs no line. `main` has no
`tests/graph-baseline.toml`, so the check against its merge base never sees the key; its output
against `31f37065` is the same before and after the removal. No `Exception approved:` line can let a
key above 0 leave in any other way: against a base that holds the key, such as `973b7437`, the check
reports "`graph_cross_edges` ... was 1167 at the base, and no baseline of the checkout holds it. A
key leaves at 0", and only the `[information]` route has a line.

```
Exception approved: information.graph_core_cross_edges
Exception approved: information.graph_split_structs
Exception approved: information.graph_public_model_fields
Exception approved: information.graph_root_fan_out
Exception approved: information.graph_component_cycle_cut
Exception approved: information.graph_top_cycle_cut
Exception approved: information.tea_components_without_alone_test
Exception approved: information.tea_edges_through_the_root
```
