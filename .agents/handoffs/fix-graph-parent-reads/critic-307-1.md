# Critic review 1 of #307 (140c492a, 586f602b)

Verdict: **changes needed** (one high finding on the end of a `[numbers]` item; the rest are low).

## What holds

- **Cycles.** `sets` takes the strongly connected sets by mutual reachability (equivalent to
  Tarjan/Kosaraju, O(groups × arcs), fine at this size). `order` is the Held-Karp style subset DP
  of the minimum linear ordering: `best[s ∪ {v}] = best[s] + Σ_{u∈s} w[v][u]`. It is complete
  (each order is a path of the subset lattice), terminates (t > s, each s is set before it is
  processed, so `usize::MAX + back` never overflows), and is exact: a min feedback arc set equals
  the min cost of the back arcs over the linear orders, and the forward arcs left are acyclic. The
  cost of an arc is its count of distinct node pairs, and `keys` lists the pairs of the cut arcs
  through `pairs` with the same `keep`, so the key equals the cut value. The tests check the tie,
  the ring, the chain, the weak edge, the IO pairs and the bound.
- **Measured cuts.** 17 = every arc into `root` (agent 6, docs 5, jobs 3, editor 2, transcript 1).
  32 for the top modules. Samples found in the source: `core/jobs.rs:5,17` (`RecapJob`),
  `core/docs/out.rs:32,55` (`app::Cmd`, `app::Task`), `core/agent.rs:21,47` (`ChatView`),
  `responsiveness/mod.rs:8,43` (`Trigger`), `setup/doctor/checks.rs:12,166` (`syntax_load`,
  `music::probe`), `atomic/lock.rs:15,30` (`config::config_dir`). The total is plausible.
- **Weight.** It matches the draft. Distance 0 is a fallback (same component, or two modules of
  one top module outside the core), stated in the ADR and in `weight.rs`. No key item has weight 0
  today, and every node pair item has a weight. `sort_by_key` is stable, so equal weights keep the
  key order (node index, which comes from sorted files and stays relative under renumbering).
  `Reverse(None)` sorts last. `listed()` strips `, weight N` with `rsplit_once`, so the new/removed
  messages of `failure::check` (which run before the new assert) stay as they were.
- **Stricter items check.** It is deterministic (BTreeMaps, sorted sources, a stable sort). It is
  stricter by design: a change of weight, of an item order, or of an exception's end (the
  `governance_exceptions` items) now needs `ZENDO_UPDATE_GRAPH=1`. That is the intent of the ADR
  ("the order of a list"), and I found no source of nondeterminism.
- **ADR 0047.** Template sections, 977 words without the table marks (doc_limits counts the same
  way, and it does not cover `decisions/`). `status: "draft"`, no `approved`, auto-approved note,
  numbers dated to #306 with the start values of 2026-12-22. The content matches the code.
- **Commits.** No AI attribution. Headers ≤ 72 characters. `Refs #307` / `Closes #307` as the
  brief says. No `src/` change. Module docs link the ADR.

## Findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| 1 | `tests/graph-baseline.toml` `[numbers]` `graph_component_cycle_cut … issue = 187` | high | `baseline-check.sh` `admit` → `stale_end`: an approved new exception needs an end that no exception of the base names. #187 ends 21 items at the base, so the check refuses this item **even after** `Exception approved: numbers.graph_component_cycle_cut`, and `governance_exceptions = 101` then also fails (`check_count` admits only the approved items). #188 is named by no item at the base (`fix/graph-macro-reads`), so that item passes once approved. #301 is taken too (1 item). `by_design` would not be honest: a plan (#187) lowers the key. | Honest default: a new leaf issue of #187, "Break the cycle of the components of the core" (move `ChatView`/`ChatPane`/`AgentLink`, `RecapJob`, `ui::memo` out of the root, and the `Cmd`/`Task` of `docs`). The item ends at that issue. Creating a ticket needs the user ("no new tickets"), so put it in the PR body as a gate with this default, next to the two approval lines. Until then keep `issue = 187`, and say in the PR body that the check refuses it as "not new" and why. Do not change the rule of `baseline-check.sh`. |
| 2 | `tests/graph-baseline.toml` reason of `graph_top_cycle_cut` | low | "phase 3 of the structural refactor lowers it" contradicts ADR 0047 ("phase 3 alone leaves the cycle"): the key already sets the core→IO pairs aside. The 32 pairs are `text → core::ui` (`Theme`, `memo`, `ink`), into `setup`, and `responsiveness → core::shared::telemetry`. | Write a true reason, e.g. "pairs that close a cycle of the top modules past `graph_core_to_io`: the moves of `Theme`, `memo` and the paths of the config lower it". Keep #188 as the issue's default. |
| 3 | `cycles_tests.rs` `the_fewest_cut_is_exact` | low | The case (a⇄b 2/3, a⇄c 4/1) gives 3 under the greedy "remove the cheapest arc of a cycle" too, so it does not show exactness. The comment "no single arc is the cheapest" is wrong as well: `c → a` is the cheapest arc and it is in the cut. | Add a case where greedy fails. Hub arc `u → v` (3) and three paths `v → pᵢ` (2), `pᵢ → u` (5): greedy cuts 6, the exact cut is `u → v` (3). Fix the comment. |
| 4 | `weight_tests.rs` | low | Every level of the distance has a test except the added level 0. | Assert 0 for a pair inside one component, e.g. `core::c::X → core::c::C`. |
| 5 | `cycles.rs` `BOUND` doc and `order` | low | "its time doubles with each group" is wrong: the cost is O(2ⁿ·n²), and `back` is summed again for each (s, v). At 20 groups and opt-level 0 (dev profile), that is about 4·10⁸ closure steps, run twice under `ZENDO_UPDATE_GRAPH` (`keys` and `section`). | Say "grows as 2ⁿ·n²". Optional: keep `in[v][s]` incrementally (`back(s∪{u}, v) = back(s, v) + w[v][u]`), or compute the cycles once and pass them to the report. |
| 6 | Report vs ADR "Verification" | low | The ADR says the test fails when "the order of a list of `tests/app-graph.md` differs from the code", but only the summary and "Items of the keys" are compared. The sets of `## Cycles` (for example "14 groups, 1248 pairs inside") can go stale with no failure. | Compare `## Cycles` as well (it is cheap), or narrow the ADR line to "the items of the keys". |
| 7 | `report.rs` (371 lines) | info | `code_size.rs` scans only `src/`, so this is no defect. The brief asked for a split of large modules by topic. | Optional: move `items`, `items_of`, `listed`, `WEIGHT` and `ITEMS` into `report_items.rs`. |
| 8 | `app_graph.rs` comment above `the_numbers_of_the_graph_of_the_app_only_go_down` | info | One comment line is over 100 characters after the edit (rustfmt does not wrap comments). | Wrap it. |
| 9 | Top cut, `text::ink::Hue/Ink/Row → core::ui::theme…`, `Hue → docs::delta::fn` | info | 5 of the 32 pairs, including the only `text → docs` pair, come from `impl Hue/Ink/Row` blocks in `src/core/ui/ink.rs`. The graph gives them to the type in `text`. This modelling choice is older than this change (`graph_cross_edges` lists them too), but the "Consequences" of the ADR read as if `text` names `core`. | Optional: one sentence in the ADR (a method of a type counts for the type, wherever its `impl` is). Moving these `impl` blocks lowers the cut. |
