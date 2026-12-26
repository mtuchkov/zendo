# Critic of R1 part H2 (12a.2, 12a.4, 12a.3), round 1

Change `e6da88ed..7dbf64f9` (3 commits) of `r1j`, checked in the clone `/data0/tmp-s4/s6/crit-r1h2`
at `7dbf64f9`. Logs: `/data0/tmp-s4/s6/crit-r1h2-logs/`.

## Verdict

**Changes requested: 3 medium, 3 low findings.** The full check is green. The removal is clean, the
pins hold, and D-RH6 follows the rule. The three medium findings are claims that do not hold:
ADR 0050 and the commit messages say the compiler holds VIEW-1 and the "past `update`" rule more
fully than it does, and AGENTS.md lost its ratchet sentence for the graph baseline.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix |
| -- | -- | -- | -- | -- | -- |
| 1 | ADR 0050 l. 60-61; message of `e24bdf6b` and `7dbf64f9` ("a helper with `&mut App`: dead code"); report 12a.4 | medium | VIEW-1 | The pins only cover code that the view entries reach. A `pub` (or `pub(crate)`) fn in `core/ui` that takes `&mut App` and is called from outside the view passes every check. `zendo-core` is a library, so its `pub` items are never dead code. Plant `pub fn plant_view_pub(app: &mut App) -> bool` in `ui/mod.rs`: `cargo clippy -p zendo-core --all-targets -D warnings` rc 0, and `cargo nextest run -p zendo-checks` passes 598/598 (`plant-view-pub*.log`). The retired check caught it: with `core_source.rs` restored, it gives "`view_takes_mut_app` ... is 0, the code has 1: src/core/ui/mod.rs" (`oldcheck-on-plants.log`). This is a guarded rule that the change lets through. | Keep a strict check in `tea_rules`, as AGENTS.md now asks for a rule that the compiler cannot hold: no fn signature of a non-test file of `core/ui` takes `&mut App` (syn, with a fixture). Or move it to G4. In both cases, correct the "dead code" claim. |
| 2 | ADR 0050 l. 62-63; message of `7dbf64f9` (MSG-2 row); plan section 5 | medium | MSG-2, MODEL-3, CORE-3 | The ADR says the narrow interface holds the runtime and the tests past `update` ("a call of a handler ... is E0603"). That is not true. `core::app::step::run`, `step::finish`, `files::save`, `files::open_file`, `float::close_float`, `events::agent_msg`, `fit::fit` and `input::open_help` are `pub` in `pub` modules, and no caller outside the core uses `step::run` or `step::finish`. A plant in `tests/sessions_term/core_messages.rs` type-checks: `step::run(core, \|a, c\| zendo::core::app::files::save(a, c))` and `zendo::core::app::float::close_float(core, &mut cmds)` give only the style lints `redundant_closure` and `absolute_paths`, with no E0603 (`plant-handlers.log`). `step::run(core, \|_, _\| ())` passes clippy with rc 0 (`plant-steprun.log`). Only the graph key `tea_tests_past_update` catches it, with "core_messages.rs:417 ... → core::app::step::run (call)" (`plant-steprun-checks.log`), and the graph goes in 12b. The retired strict half of `the_writes_of_the_tests_into_the_model_are_the_baseline` ("a step that is no call of zendo", B4D-11) caught it too (`oldcheck-on-plants.log`). Section 5, the ADR and G4 do not name that half. Nothing is open at this tip, but the ADR is not true to the code, and 12b would remove the last guard. | Correct the ADR: the graph keys hold this until 12b. Name the step-body half of the writes check: private fields hold the field writes, and the graph holds the rest until 12b. Add a 12b precondition: narrow `step::run`, `step::finish` and the `pub` handlers to `pub(in crate::core)`, or keep a strict check. Then the planted call gives E0603. |
| 3 | AGENTS.md l. 226-231 (`b731aa02`) | medium | Rules of AGENTS.md, ADR 0040 | The change deleted "The agent shall not raise a number of the baseline, and shall lower it in the same commit WHEN it removes an old pattern". The next item still says that `app_graph.rs` "checks its numbers in `tests/graph-baseline.toml` by the same rule (ADR 0040)", which now refers to nothing. AGENTS.md no longer states the rule to lower a graph key in the same commit (section Code l. 141 only forbids raising). Also, "the compiler holds the rest" claims too much: the graph keys and review (G4) hold part of it. | Move the ratchet sentence into the graph item. Say "the compiler, the graph of the app and review (ADR 0050) hold the rest". Update user item U1. |
| 4 | ADR 0050 l. 89-91 (Verification) | low | ADR true to the code | The ADR says the tests of `tea_rules` "on small sources" find a planted `Sender` field, a `Vec<Cmd>` field, a `waits::Signal` and IO in the windows model. No such fixture tests exist. Fixtures exist only for cells, `shared` and the S6 guard. The other proofs were one-off plants. | Reword it ("planted and reverted, named in the commit of the removal"), or add the fixtures. |
| 5 | ADR 0050 l. 44-47 | low | consistency | The ADR lists cells under MODEL-3. AGENTS.md ("no handle, lock, cell or atomic"), plan section 5, the doc of `tea_rules.rs` and the commit message list them under MODEL-2. "No item of a call leaves `lsp::symbols` whole" does not describe `the_core_keeps_the_item_of_a_call_whole`, which checks that the core neither makes a call item nor reads its JSON text. | Move cells to the MODEL-2 bullet. Name the call-item check by what it checks. |
| 6 | `crates/zendo-checks/tests/governance/baseline_check.rs:1-2` | low | brief: nothing names the retired file | The doc comment still says that `.githooks/baseline-check.sh` checks "a number of `tests/graph-baseline.toml` or `tests/core-baseline.toml`". The fixture names in its tests (temp dirs) and in `test_binaries.rs:362-366` (`core_source/paths.rs` strings) are synthetic and can stay. | Make it "a number of a baseline of `tests/`". |

## Evidence

**Full check of common.md, run once on `7dbf64f9` (`full.log`).**
- clippy: rc 0.
- nextest: 5785 passed, 14 skipped, rc 0, first run, no crash.
- Doc tests: rc 0.
- fmt 1.100.1: rc 0.
- Tree: clean.
- `baseline-check.sh --base e24bdf6b`: rc 0.
- `--base 172b1108`: rc 1, with exactly three lines:
  - "✗ `frame_reads` of tests/core-baseline.toml was 3 at the base, and no baseline of the checkout holds it. A key leaves at 0: fix its items first (#229)."
  - The same line for `parent_doors` (24) and for `model_cells` (2).

**D-RH6.** At `e24bdf6b` each key of `tests/core-baseline.toml` is 0, and its `[numbers]` items are gone. The counting checks still ran there and passed at 0, so the keys reached 0 because the code changed. AGENTS.md says "A key at 0 leaves the baseline". A 12a.3 branch stacked on a base where the keys are 0 follows that rule exactly. It is no way around #229, as long as 12a.3 is never merged with R1 into a base where the keys are above 0. ADR Consequences l. 81-82 states that condition.

**Section 5 proofs, re-run by me with my own plants, then reverted (tree clean after each).**
- Five plants in five files at once (`plant-tea.log`). Each target check fails:
  - `std::cell::Cell` field in `TabRun`: `the_models_of_the_core_hold_no_cell` ("TabRun.plant").
  - `std::sync::mpsc::Sender` field in `KeyHelp`: `the_model_holds_no_handle`.
  - `Vec<crate::core::app::Cmd>` field in `Copies`: `the_model_holds_no_command` ("field plant_queue").
  - `impl Pointer { pub fn plant_clear(&mut self) }`: `only_update_changes_the_model`.
  - `KeyCode::Tab` in `status.rs`: `the_core_names_no_key_but_esc` (`key_literals`).
  - Expected side effects: `mpsc` also fails CORE-4, and the `app::Cmd` path fails COMP-2.
- VIEW-1 (`plant-view1.log`): `&mut App` in `ui::draw`, `ui::draw_over` and `ui::draw_screen` gives E0308 at each pin (`mod_tests.rs:23`, `:30`, `:40`), and at the callers.
- My own probes: findings 1 and 2.

**Grep for the retired names** (`.githooks`, `.github`, `.skills`, `docs`, code).
- `.githooks`, `.github`, `.skills` and `project-structure.toml`: none.
- `docs`: ADR 0048 l. 89 and the milestones `legacy-io-and-seam.md`, `tea-architecture.md` and `structural-refactor.md`. These are approved documents, recorded as U5.
- Code: `tea_rules.rs:8` ("retired", correct); `baseline_check.rs` (finding 6); `test_binaries.rs` (fixture strings); `.agents/handoffs` (history).

**Kept rules.** Each test of the deleted files falls into one of three groups:
- moved in H1;
- held by the compiler: `arrange` (E0599) and the private `on_*` handlers;
- dropped in G4: `frame_reads`, `app_methods`, VIEW-4, S13B-3, TICKET-2, `parent_doors`.

Two parts fit none of these groups: the `&mut App` in `ui` outside the entries (finding 1) and the strict step-body half of the writes check (finding 2).

**Documents.**
- ADR 0050:
  - draft, 879 words after the front matter;
  - number 0050 is free: `origin/main` tops at 0039, the open PRs (184) at 0048, and no remote branch has 005x;
  - its links resolve;
  - its requirements use EARS ("shall").
- `model.md` and `components.md`: the acceptance names are unchanged, and the new paths exist (`tea_rules/source.rs:238`, `changers.rs:466`, `neighbors.rs:302`).
- `core-and-runtime.md`: a note only.
- The skills are true, apart from finding 3's twin in AGENTS.md: both skills keep "lower in the same commit".
- U1 is recorded.

**Commits.**
- All three messages pass `.githooks/commit-msg`.
- Author and committer: the user.
- No attribution.
- No change of `Cargo.toml`, `project-structure.toml`, `docs/book`, snapshots or the graph.

My target dir `/data0/tmp-s4/s6/crit-r1h2-target` was deleted at the end.
