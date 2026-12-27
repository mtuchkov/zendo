# Critic of part B, round 2 (the fixes of critic-b): f3831613e..5d4d9da7a

Clone `/data0/tmp-s4/s6/crit-b2` at 5d4d9da7a. It was clean at the end. The target
`/data0/tmp-s4/s6/crit-b2-target` is deleted. Logs: `crit-b2-checks.log`, `crit-b2-bc.log`, `crit-b2-msg-*.txt`.

## Verdict

**Accepted.** Each of F1 to F4 holds what it claims. I found two new low findings. They go to the
handoff, and they get no fix round.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| N1 | `docs/milestones/legacy-io-and-seam.md:66-69` (Temporary behavior) | Low | Brief of part B (no live text names a deleted gate); claim "No live text of a document names a removed check" of 5d4d9da7a | Two rules of the draft milestone still describe the deleted baselines as live: "The keys above 0 are exceptions with an item in the table `[numbers]` of their baseline (#229). A key at 0 keeps its line at 0 until the merge" and "The item of `parent_doors` ends at 3 (decision D2)". The baselines of these keys (graph, core) are gone. The grep of the brief does not catch this text, and F2 did not claim this section, so the result line of the commit goes too far. No file is left to edit, so an agent cannot act on it. | Rewrite in the past tense, or replace with "The keys and their items went with ADR 0051". The doors rule is already in Acceptance. | open |
| N2 | Message of commit 5d4d9da7a, legacy-io-and-seam bullet | Low | `.skills/git-commit` (the message says what the commit does) | The message says that the acceptance names "pub(in crate::core) handlers, ADR 0050", "parent_doors as dropped by G4", "governance_exceptions in the lists baseline" and "graph_cross_edges as removed by the user". The text was trimmed to stay under 1,000 words, and it now names none of these. The `graph_cross_edges` item is just deleted. | Reword the bullet when the chain is squashed. | open |

## Evidence for each fix

- **F1 holds.** `pillars.md:88` names `the_checks_and_the_test_support_depend_on_no_crate_of_zendo`
  in `crates/zendo-checks/tests/governance/workspace.rs:240`. The test exists, and the comment at
  `:236` names PILLAR-18. `MAY_USE` lets `zendo-platform` depend only on `zendo-base`. I planted two
  dependencies, and the test failed each time:
  - `zendo-core` as a normal dependency of `zendo-platform`: FAILED, `from: "zendo-platform", to: "zendo-core", kind: "normal"`.
  - `zendo-runtime`, the crate of the runtime pillars, as a dev-dependency of `zendo-platform`: FAILED, `to: "zendo-runtime", kind: "dev"`.

  I reverted both plants from HEAD (`git show HEAD:<file> >`), and the tree is clean. The text of
  the acceptance (Given, When, Then) matches what the test does.
- **F2 holds.** The grep of the brief, run outside `.agents/`, gives exactly the hits that
  `b-report.txt` keeps. I checked every file and line range:
  - `.boyscout/pr-176.boyscout:120`
  - ADR 0040 :69,74,77,78,101
  - ADR 0045 :22,68,98,113
  - ADR 0047 :8,59,93-95
  - ADR 0048 :9,12,88-92
  - ADR 0050 :20
  - ADR 0051 :9,54-57,71-72
  - `legacy-io-and-seam.md` :55-58,60
  - `pillars-move.md` :8
  - `structural-refactor.md` :38-39,86
  - `tea-architecture.md` :47,82-83

  Each kept hit is history, an approved record that goes to the user, or the record of the removal.
  `pillars-move.md:32-33` now says that the graph baseline is gone. `legacy-io-and-seam.md`
  (Counters, Acceptance, Open items) is in the past tense or points to ADR 0051. `ZENDO_UPDATE_GRAPH`
  has no hit. N1 is a residue that the grep does not catch.
- **F3 holds.** `picks.rs` and `view_msgs.rs` now say "the search of the code sees". I ran a
  multi-line search for "graph of the app" across line breaks and `//!` prefixes over all
  `.rs/.toml/.sh/.yml` files: no hit.
- **F4 holds.** `b-report.txt` has the section "KEPT HITS" with the reason for each hit. It also
  has the section "STATUS CHANGES AND REVIEW ITEMS FOR THE USER", items 1 to 7, which list:
  - ADR 0047 → superseded, ADR 0045, ADR 0040 and `structural-refactor.md`;
  - the retirement of PILLAR-7, the review of ADR 0051 and of pillars.md rev 9;
  - the acceptance items whose meaning changed.

## Other checks

- `cargo nextest run -p zendo-checks --no-fail-fast`: exit 0, 338 passed. This includes `doc_limits` and `traceability`.
- Words, counted with the rule of `doc_limits.rs`:
  - `legacy-io-and-seam.md`: 918
  - `pillars-move.md`: 981
  - `pillars.md`: 972

  All are at most 1,000, and `documents_over_limit = 0`.
- The fix changes no file `tests/*-baseline.toml`. `.githooks/baseline-check.sh --base f3831613e`
  exits 0 (doc-limits, lists and traceability: no rise, no new exception).
- `.githooks/commit-msg` exits 0 for 400051884 and 5d4d9da7a. The author is the user. Neither the
  messages nor the diff has an attribution line.
