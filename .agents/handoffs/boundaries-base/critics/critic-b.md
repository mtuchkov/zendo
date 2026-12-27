# Critic of part B (drop the graph machinery), HEAD f3831613e, START ec2fdbd0c

Clone `/data0/tmp-s4/s6/crit-b` (clean at the end), target `/data0/tmp-s4/s6/crit-b-target` (deleted),
logs `/data0/tmp-s4/s6/crit-b-logs/`, tools `/data0/tmp-s4/s6/crit-b-tools/`.

## Verdict

**Changes needed (2 medium, 2 low).** Every compiler claim in the changed text holds. I planted each
violation and the compiler or a check refused it. Every rule that a check holds is still held:
`governance_exceptions` is still counted, and no baseline number rises. The full check passes.
Two places still point to things that part B deleted: the PILLAR-18 acceptance test of
`pillars.md`, and the live text of two draft milestones.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| F1 | `docs/zendo/internals/pillars.md:88-92`, acceptance test `the_platform_names_neither_the_core_nor_a_pillar` | Medium | PILLAR-18; AGENTS.md "Tests" (an acceptance test that a specification names shall be a test function) | The test function was deleted with `app_graph.rs` (commit 127aea5e2). Commit f3831613e still lists it as a "unit test, `crates/zendo-checks/tests/governance`; verifies PILLAR-18", and only rewrote its When step ("reads its dependencies"). The spec names a check that no longer exists. Traceability does not catch this today only because `pillars.md` is `draft`. The rule itself still holds: plant P9 (`zendo-core` as a dependency of `zendo-platform`) fails `workspace::the_checks_and_the_test_support_depend_on_no_crate_of_zendo`. | Name `the_checks_and_the_test_support_depend_on_no_crate_of_zendo` (`workspace.rs`) as the acceptance test of PILLAR-18 and name PILLAR-18 in its comment. Or move a small test with this name into `workspace.rs`. | open |
| F2 | `docs/milestones/pillars-move.md:32-33` (Temporary behavior: "No move raises a number of `tests/graph-baseline.toml`", "The key `graph_platform_to_pillar` does not rise"); `docs/milestones/legacy-io-and-seam.md:97-101` (Acceptance: the keys "have left `tests/graph-baseline.toml`, and their checks are strict", `parent_doors` is 3, `graph_cross_edges` not above 1230) and `:113-114` (Open items: "main drops the lines at 0 … from `tests/graph-baseline.toml`") | Medium | Brief of part B (no hit outside `.agents/` except history text); ADR 0051 Verification (its own grep statement) | These are live rules, not history text. They tell an agent to keep a gate of a deleted baseline, or to edit the deleted file. Both milestones are `draft`, and part B edited `pillars-move.md:75` in the same way but left lines 32-33. The b-report does not list these hits. | Make reference-only edits like the one at `pillars-move.md:75` ("gone with the graph, ADR 0051") in both draft milestones. List the hits that stay in the report. | open |
| F3 | `crates/zendo-core/src/core/docs/msgs/picks.rs:3-4`, `crates/zendo-core/src/core/agent/view_msgs.rs:2-3` | Low | D-B6 (comments give their reason without the graph) | Two comments still give "the graph of the app sees a function as an item, not one that a macro writes" as the reason. The phrase wraps across a line break, so the D-B6 rewrite of 27 comments missed it. | Reword them like the others ("the search of the code sees …"). | open |
| F4 | `/data0/tmp-s4/s6/b-report.txt` | Low | Brief of part B, Report ("state each kept hit and why"; "the status changes for the user") | The report has no list of the grep hits that stay, with the reason for each. It also has no explicit list of status changes for the final review of the user: ADR 0047 → superseded; the verification parts of approved ADR 0045 and completed ADR 0040 now name deleted checks; approved milestone `structural-refactor.md:38-39,86`; the retirement of PILLAR-7 (source "User, 2026-12-16") through the default of its open point. Today these are spread over D-B5 and the notes of ADR 0047, ADR 0051 and `pillars.md`. No approved document was edited, so nothing was applied silently. | Add the list of hits that stay and a section "status changes for the user" to the report, so the integrator can copy it into `review-of-the-user.md`. | open |

## Compiler and check claims, planted (all reverted; the tree is clean)

| Plant | Claim (where) | Answer |
| -- | -- | -- |
| P1 `zendo_platform::anything()` in `core/app/at_keys.rs` | crates and their dependencies hold the core (AGENTS.md Architecture; ADR 0051; tea-component §5, §8: "the core crate cannot name a module of IO") | E0433, unresolved crate `zendo_platform` (`plant-r1.log`) |
| P2 `crate::core::docs::editing::Editing` from `core/app` | visibility `pub(in …)` of the pillars (AGENTS.md; ADR 0051; ADR 0050 COMP-2) | E0603, module `editing` is private |
| P3 `d.read_mark` of `docs::Docs` from `core/app` | private fields of each model (AGENTS.md, ADR 0048 rule 1; ADR 0048 Verification as edited; tea-component §4) | E0616 |
| P4 `Cell<u8>` field in `Leaving` | type pins of the core (AGENTS.md; ADR 0051) | E0277 at `the_model_holds_no_handle` (`mod_tests.rs:33`) |
| P5 `std::thread::spawn` and `std::fs::read_to_string` in `core/app` | bans of the clippy file of the core (AGENTS.md; ADR 0051) | clippy: disallowed method, twice (`plant-r3.log`) |
| P6 `zendo_core::core::app::at_keys::update_at` and `zendo_core::core::docs::editing::Editing` from `zendo-runtime/src/runtime/driver.rs` | "the handlers of the root are `pub(in crate::core)`" (driver_tests.rs comment as edited; tea-component §8; ADR 0050 MSG-2 row as edited) | E0603 twice (`plant-r4.log`) |
| P7 a model in `zendo-base` `shared/session.rs` that holds `zendo_core::core::app::App` | PILLAR-6 acceptance (pillars.md rev 9: "the build fails (E0433)"); ADR 0051 | E0433, unresolved crate `zendo_core` (`plant-r5.log`) |
| P8 a new item in `[external_programs]` of `tests/lists-baseline.toml` | `governance_exceptions` still counts the exceptions (AGENTS.md Code, as edited; D-B1) | `exceptions::each_exception_names_its_issue_or_its_approval` fails, left 71, right 70. `external_programs` tests fail too (`plant-r6.log`) |
| P8b P8 with `governance_exceptions = 71` | baseline-check refuses a new exception (boyscout skill, AGENTS.md) | `--base ec2fdbd0c`: ✗ "named exception that the base does not have … `Exception approved:`" |
| P9 `zendo-core` as a dependency of `zendo-platform` | PILLAR-18 "on the dependencies of `zendo-platform`" (ADR 0051) | `workspace::the_checks_and_the_test_support_depend_on_no_crate_of_zendo` fails, `zendo-platform -> zendo-core (normal)` |
| P10 `documents_over_limit = 1` (was 0) | "No number of a baseline of `tests/` goes up" (boyscout skill) | `--base ec2fdbd0c`: ✗ "is 1, above 0 at the base" |

## Known limits (no finding: review holds them, or ADR 0050 records them)

- KL1 MODEL-2: a `Mutex<u8>` and an `AtomicU8` field in the pinned `Leaving` pass
  `cargo clippy -p zendo-core --all-targets -- -D warnings` with exit 0 (`plant-kl.log`). ADR 0050
  records them as known limits ("a lock, an atomic, a `OnceLock`"), and the core clippy file keeps
  the locks on purpose.
- KL2/KL3 COMP-2: a group (`conversation`) that names a type of its sibling (`background_work::Msg`)
  and of its parent (`agent::Cmd`) compiles (same log). ADR 0050 records it ("a name of a sibling or
  of the parent").
- Review holds the following, as stated: COMP-1, COMP-4, COMP-7, COMP-8, CORE-3, ADR 0048 rules 2 and 3,
  KEYMAP-5, TICKET-1, TICKET-2 (`latest_tests.rs`: "held by review"), MSG-3, MODEL-7, and the public
  `step::update` and the testing hooks (MSG-2 row).
- baseline-check against START compares `governance_exceptions` (now in `lists-baseline.toml`) with
  its START value 79 in `graph-baseline.toml`, so a rise from 70 to 79 passes the number line. This
  is no bypass: `exceptions.rs` asserts that the number equals the real count (P8), and every new item is a
  named exception that needs its line (P8b). After the merge, the base holds 70.
- Not part B, recorded only: against main (`31f37065`), P8b and P10 pass. Main has no
  `lists-baseline.toml`, so its tables are new (the documented rule of a new table), and main's
  `documents_over_limit` is 16.

## Grep for the deleted names (outside `.agents/`)

The hits that stay, and what kind of text each one is:
- `.boyscout/pr-176.boyscout:120`: evidence of an old review. No test reads it (D-B7).
- ADR 0040 (completed) and ADR 0045 (approved): history, and they cannot be edited. They go to the user.
- ADR 0047, ADR 0048 (`sources`, Consequences "keeps the checks of 2026-12-22"), ADR 0050 Context and ADR 0051 (its list of what was deleted): history.
- `tea-architecture.md:47,82` (a stage record with test counts), `structural-refactor.md:38-39,86` (approved, goes to the user), `pillars-move.md:8,75`: history.
- **Live text:** `pillars-move.md:32` and `legacy-io-and-seam.md:55-61,98,113-114`. See F2.
- No hook, workflow, skill, AGENTS.md line or code tells an agent to run or regenerate a deleted
  thing. `ZENDO_UPDATE_GRAPH` has no hit.

## Tests removed (test functions in source, START vs HEAD; `crit-b-tools/start.txt`, `head.txt`)

- 4328 → 4106 in `crates/` (`tests/` of the root 1367 = 1367). Added:
  `baseline_check::a_table_of_information_holds_named_exceptions_as_any_table`. The 223 removed
  tests are in `app_graph*` (190, including the members, skill and tea tests), `graph_changes` (16),
  `core_source*` (16), `core_update*` (13) and `baseline_check` (the 3 tests of `[information]`).
- All are graph or core-baseline checks, except two:
  - `the_platform_names_neither_the_core_nor_a_pillar` (PILLAR-18). `workspace.rs` still holds the rule (P9), but the spec still names the deleted test (F1).
  - The strict text checks `each_event_goes_through_update` (COMP-1) and `the_view_names_no_renderer` (VIEW-4). Both were retired by decision G4 and ADR 0050/0051.
- These checks still run at HEAD: exceptions, code_size, clippy_files, traceability, doc_limits, external_programs, handoffs, workspace, baseline_check, test_binaries and the rest. `cargo nextest run -p zendo-checks` runs 338 tests (`plant-r6.log`, with the plants).
- `exceptions::the_script_reads_the_issues_of_the_check` lost `assert!(!listed.is_empty())`. The equality check stays, and `a_closed_issue_of_an_exception_fails_in_ci` covers the reading of an issue. Acceptable.

## Requirements

- No approved document was edited. PILLAR-7 is retired in `pillars.md`, which is `draft`, as rev 9 and D-B5 record. It has to be listed for the user (F4).
- The traceability baseline is unchanged, and the traceability test passes.

## Other checks

- Full check of common.md on HEAD (`full-exit.txt`): clippy 0, nextest 0 (5549 passed, 14 skipped), doc 0, fmt 0.
- `actionlint .github/workflows/*.yml`: exit 0.
- Baselines: the doc-limits and traceability baselines are unchanged. `lists-baseline.toml` only adds `governance_exceptions = 70` (79 at START). The snapshots, `project-structure.toml` and `docs/book` are unchanged.
- `baseline-check.sh --base ec2fdbd0c` exits 1 (`bc-start.log`). The only failures are the keys that leave above 0: `graph_core_cross_edges` 236, `graph_split_structs` 52, `graph_public_model_fields` 129, `graph_decisions_outside_owner` 114, `graph_root_fan_out` 22, `graph_top_cycle_cut` 22, `tea_components_without_shape` 8, `tea_components_without_alone_test` 3, `tea_edges_through_the_root` 48, plus the tables `[information]` and `[numbers]` of `graph-baseline.toml`. This is gate G1 (D-O10), not a finding.
- `baseline-check.sh --base 31f37065` exits 1 (`bc-main.log`): `frame_reads` 3, `test_arrange` 2, `model_changers` 1, `parent_doors` 26, `model_cells` 2 of `core-baseline.toml`. doc-limits, lists and traceability pass.
- `.githooks/commit-msg` exits 0 for all 5 commits. The author of each commit is the user. There is no attribution line. The only "CLAUDE.md" is the user's own words, quoted.
