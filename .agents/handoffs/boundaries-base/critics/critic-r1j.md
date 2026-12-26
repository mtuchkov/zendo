# Critic report: join of the R1 chains onto the P1 tip (r1j)

Critic with a fresh context. Clone `/data0/tmp-s4/s6/crit-r1j`, target `/data0/tmp-s4/s6/crit-r1j-target`
(deleted at the end). Reviewed trees: `187d8ff1`, `0361c6e4`, `4d863d46` on `172b1108`. After the brief, the
implementer reworded the first message; the chain is now `a62dcbb4`, `55ea7219`, `38d586b7` (**new tip
`38d586b7`**). Each new commit has the same tree as the old one (`52075fbb`, `de79dfdb`, `e0c6f5cd`) and the
same parent chain on `172b1108`. The messages were checked at the new shas.

## Verdict

**Approve.** Each squash carries exactly its source. The only differences from a mechanical merge are in the
named conflict files, and each resolution is correct. The 3.4 deviation is forced. Each commit has a fresh
graph. The baselines are honest and not above `172b1108`, and governance_exceptions is 82 with 82 items. The
full check is green on the tip. There is no medium or high finding.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
| - | -------- | -------- | ---- | ------- | ------------- | ------- |
| 1 | message of `a62dcbb4`, Motivation | low | brief join-r1 step 2 ("each D-R.. decision list by name") | The body names only the plan decision D-R1-1. The source commits of parts 4 and 6 cite D-R1-3 (each component gets a view) and D-R1-2 (the root keeps a copy of the routing facts), and the squash does not name them. The part lists D-RA..D-RF and N1 of part C are kept in full. | Add "D-R1-2, D-R1-3" to the decision of the Motivation line, or leave it: plan §11 records both. | low: to the handoff (rule 3), no round |
| 2 | header of `55ea7219` | info | - | `test(runtime): ...` understates 3.3 and 3.4 (`App.keys` private, the strict switch). The join brief dictated this header, and the body describes both. | none | no change needed |

## Evidence

**Sources.** The four sources match the brief: r1comb `2c380219`, r1 `9ed5cae3`, r1e `c534157b`, r1g `6c07361f`.
r1 forks from r1comb at `fd6a6e6b`; `5e672712` is not an ancestor of r1comb, so the 6 fixes were cherry-picked
onto the `scratch` branch (`3aaaca6b`).

**Mechanical merges** (`git merge-tree --write-tree --merge-base`), compared with the real trees:
- scratch = merge(base `5e672712`, r1comb, r1). Conflicts: app-graph.md and graph-baseline.toml. These are
  also the only files that differ from `scratch`. The baseline resolution is 126 / 192 -> 127, i.e. r1comb's
  126 plus the +1 of `7857c329`.
- squash 1 = merge(base `fd6a6e6b`, `172b1108`, scratch). Conflicts and the only differing files: ADR 0049,
  app-graph-top.dot, app-graph.md. ADR note: P1's clause is kept and the R1 part-1 clauses are appended. The
  graph files are regenerated.
- squash 2 = merge(base `172b1108`, squash 1, r1e). Conflicts and the only differing files: ADR 0049,
  app-graph-top.dot, app-graph.md, core-baseline.toml, graph-baseline.toml.
  - ADR 0049 is a pure union: R1's Limitations text plus r1e's 5 new lines, which are all r1e changed in
    docs/.
  - core-baseline: parent_doors 0, and its item is removed.
  - graph-baseline: graph_core_cross_edges 243 / 249 -> 242 (243 - 1 for `CodeNav -> lsp::State`), and
    governance_exceptions 84 -> 83.
- squash 3 = merge(base `172b1108`, squash 2, r1g). Conflicts: transcript_tests.rs, app-graph.md,
  core-baseline.toml. Differing files: those three plus graph-baseline.toml.
  - governance_exceptions: both sides said 83, so git merged the value silently. It was fixed by hand to 82,
    which is correct.
  - transcript_tests: r1g's `walks_of_events` is taken. It drops the three reads through `&`, including the
    line where R1 had changed `names::told` to `size_to_name()`. The imports agree: `names`, `items` and
    `hint` are all gone.

**Semantic conflicts R1 vs P1.** None of the 106 files that P1 renamed or deleted is among the 249 files that
R1 changed. 13 files changed on both sides:
- shared.rs, new.rs, panics.rs and app_graph.rs: the P1 and R1 changes are disjoint (a module line, a doc
  path, the terminal_panic path, platform_names vs the `tea::owner` filter).
- The ADR and the graph files: resolved as above.
- The flow tests: auto-merged.
- r1e and r1g are based on `172b1108`.

`Attention::sound()` is called only in `crates/zendo-runtime/src/runtime/perform_tests.rs`. The reworded
message of `a62dcbb4` says exactly this, and it is true. The old wording ("tests of the platform") was wrong.

**The 3.4 deviation is forced.** The two checks together make the deviation forced:
- `the_parents_open_no_door_into_their_children` (core_update.rs:743) asserts that parent_doors equals the
  doors found. Once r1e makes `keys` private, the doors found are 0.
- exceptions.rs:202 refuses an item of `[numbers]` whose number is not above 0 ("names no number above 0").

So the number, the removal of the item and the recount cannot be split into two green commits on top of the
one r1e squash. The implementer's red logs show both failures: `strict-red-bare.log` ("is 1 and has no
item") and `strict-red-stray.log` ("names no number above 0").

**Graph.** `ZENDO_UPDATE_GRAPH=1 cargo nextest run -p zendo-checks app_graph` on the tip: 162 passed, and the
tree stays clean (byte-equal). On `55ea7219` and `a62dcbb4` I ran:
- `cargo check --all-targets`: rc 0;
- `ZENDO_UPDATE_GRAPH=1 cargo nextest run -p zendo-checks`: 619 and 617 passed, tree clean;
- `baseline-check.sh --base 172b1108`: rc 0.

**Baselines.** A script compared each baseline number of each commit with `172b1108`. In no commit does a
number rise or a key appear or disappear. The changes:

| Commit | Key changes |
| ------ | ----------- |
| squash 1 | parent_doors 24 -> 1, graph_core_cross_edges 250 -> 243, graph_decisions_outside_owner 217 -> 127, tea_components_without_shape 22 -> 8 |
| squash 2 | adds parent_doors 0, graph_cross_edges 1168, graph_core_cross_edges 242, graph_public_model_fields 129, governance_exceptions 83 |
| squash 3 | adds model_cells 0, governance_exceptions 82 |

governance_exceptions agrees with an item count of all tables of `tests/*-baseline.toml` without
`[information]`: 84 / 84 / 83 / 82. On the tip the items are core 1 (frame_reads), graph 11, lists 70.

**Messages.** All three pass `.githooks/commit-msg` at the new shas. Author and committer are Mikhail
Tuchkov. There is no Co-Authored-By and no attribution; the "claude" hits are product names (the mock
`claude`, test names). The Result numbers of each body match the measured changes, and the bodies keep N1 of
part C and the D-RA/RB/RC/RD/RF lists.

**Untouched areas.** No change of project-structure.toml, docs/book, tests/snapshots or any Cargo.toml (the
version stays 0.165.118). The only file in `.agents/` is c0-details.md, carried from r1comb.

**Full check on `4d863d46`** (same tree as `38d586b7`), first run, no rerun:

| Command | Result |
| ------- | ------ |
| clippy `--all-targets -D warnings` | rc 0 |
| nextest `--no-fail-fast` | rc 0: 5803 passed, 14 skipped |
| `cargo test --doc` | rc 0 |
| fmt 1.100.1 `--check` | rc 0 |
| `.githooks/baseline-check.sh --base 172b1108` | rc 0 |

The tree is clean afterwards. Logs: `/data0/tmp-s4/s6/crit-r1j-logs/` (full.log, graph.log, mid.log).
