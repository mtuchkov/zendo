# Critic review of 417f99fc (#363, step 1: the specification of the pillars)

Reviewed: `docs/zendo/internals/pillars/pillars.md`, `docs/zendo/internals/pillars/placement.md`,
the reference change of `docs/zendo/internals/internals.md`, and
`.agents/handoffs/fix-graph-parent-reads/pillars-structure.diff`, against ADR 0045, issue #363 and
`AGENTS.md`.

## Verdict

**Changes needed** (two medium findings, the rest low). The placement is complete and accurate;
the structure diff is correct; the limits pass.

## What holds

- Completeness: the core table holds all 56 `mod` items of `src/core/mod.rs` once each; the
  runtime table holds all 62 non-test `mod` items of `src/runtime/mod.rs` once each (`tree_tests`
  is `#[cfg(test)]`, rightly left out). The other flat files (`base_pick_git`, `tabs_history`,
  `executor_due`, `terminal_caret`, ...) are `#[path]` children of a listed module. The 53 core
  components match the component tree of `tests/app-graph.md`; `app`, `ui` and `shared` are the
  only non-components.
- Sample of placements checked against the code: `tree_git_base` and `tree_git_read` (name
  `core::base_pick`, so Documents), `tab_whose` (`core::tabs`), `syntax_watch` (`core::syntax_ask`),
  `perform_view` (`core::work`), `agent_gate` (`core::agent`, `link`), `uncovered` (only
  `perform_settings` calls it), `disk_look` and `tree_git` (only `core::shared`, so platform),
  `digest` (frame times, so terminal), `logs`/`work`/`base_pick`/`codex_trust`/`version` in the
  core. All plausible. The list of platform modules that name pillar types today is exact
  (checked by a scan of `core::<pillar>` paths).
- Open questions are real: `leaving` is a root group whose children are agent things;
  `perform_settings`, `perform_docs`, `perform_forks` serve several owners; `driver_msgs` names
  most pillars.
- IDs: `PILLAR-` is used nowhere else in HEAD, `origin/main` or any remote branch.
- Every requirement row starts with the word of its pattern; words after the front matter, as
  `tests/governance/doc_limits.rs` counts: `pillars.md` 950, `placement.md` 772. Parent and child
  links both ways; `internals.md` lists the child and the table row. Status `draft`; no
  attribution phrase. No requirement writes user data, so no failure requirement is due.
- The diff applies cleanly to a copy of `project-structure.toml`, the result parses as TOML
  (47 entries), and its 13 paths are the folders the spec names. `project-structure.toml` is
  unchanged in the commit.
- `cargo nextest run --test governance --test project_structure`: 459 passed.

## Findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| 1 | `placement.md` (whole); PILLAR-2 | Medium | `placement.md` is a list that names the pillar of each module, which PILLAR-2 and ADR 0045 ("No list names the pillar of a module"; option C rejected for drift, #229) forbid once the folders exist. Parts of it also state the state of today ("Today these modules of the platform name...", "Default: they stay in place"), which goes stale with the first move. PILLAR-2 itself is not testable: its acceptance test checks that the test "needs no list of modules", a property of the test, not of the system. | Say in `placement.md` that it is the plan of the moves of #363 as of 2026-12-22, that the folders win on any difference, and that the last move of #363 removes the table (or move the "today" parts to the handoff or a milestone). Rephrase PILLAR-2 so a test can check it, for example "No file of the repository shall map a module to a pillar", or fold it into PILLAR-1. |
| 2 | `pillars.md`, PILLAR-4 and `a_pillar_makes_public_only_its_interface` | Medium | "Public" is not defined (`pub`, `pub(crate)`, or visible outside the pillar folder). The root must name the model of each pillar to hold it in a field, and the runtime handler must name the commands and the answer types (ADR 0043); neither is a message, command, out-message or view, so the test cannot pass or cannot be written. ADR 0045 says "everything else is `pub(super)` or narrower", but `pub(super)` in `src/core/<pillar>/mod.rs` is visible to all of `src/core`, other pillars included, so it does not give "a read of the model of another pillar does not compile". It is also open whether PILLAR-4 covers the runtime handler module. | State what "public" means (visible outside the pillar folder) and how the root holds a pillar model (an opaque model type with no public field, or a field of the root that only `app` names), and whether PILLAR-4 covers the runtime part. If this needs a choice beyond the ADR, add it as an open point with a default ("auto-approved for the final review"). |
| 3 | `pillars.md`, PILLAR-13 | Low | "The module shall stay in its place until the user chooses its place" conflicts with PILLAR-1 (a flat module of `src/core` is in no allowed place) and is not in ADR 0045, which says only "a question for the user, not a new pillar by default". Source "User, 2026-12-16" overstates it. | "If a module fits no pillar, then the placement shall name it as an open point for the user, and no change shall add a pillar for it." Source: ADR 0045 (Consequences). Keep "stay in place" as the default of the open point in `placement.md`. |
| 4 | `pillars.md`, PILLAR-3 | Low | It restates CORE-1 ("the core shall do no IO"); AGENTS.md asks to reuse an identifier rather than define a competing requirement. Its acceptance test is the existing CORE-1 test `core_source::the_core_uses_no_io`. | Drop PILLAR-3 (keep the sentence in the prose with a link to CORE-1) and retire the number, or keep it but word it as the part CORE-1 does not cover. |
| 5 | `pillars.md`, PILLAR-8 and PILLAR-6 | Low | "At most one page" and "a function that makes a decision" have no measure, so `each_pillar_has_a_true_charter` and `the_graph_keeps_the_pillars` cannot decide them. | Give the charter a word limit (for example 500 words, Design) and define a decision for `shared` (for example a function with a branch on its input, or one that returns a command; Design), or add both as open points with defaults. |
| 6 | `pillars.md`, "The folder is the mapping" and `each_module_lives_in_one_place` | Low | The root as folders (`app`, `ui`) appears only in the acceptance test; the prose says "the root" only. If `leaving` goes to the root (the proposal), it is unclear whether it becomes `app/leaving` or a third root folder. | Say in the prose that the root is `src/core/app` and `src/core/ui`, and that a module of the root lives in one of them. |
| 7 | `pillars.md`, PILLAR-12 | Low | The rule does not decide a helper that names no pillar type but serves one owner (`uncovered`, called only by `perform_settings`; ADR 0045 puts "scans" in the file layer). The placement chose Machine setup by judgment. | Add "a module that only one handler calls goes with that handler" or list such helpers in the open points. |
| 8 | `pillars-structure.diff`, the `about` lines | Low | The lines enumerate features, which drift (user preference: describe what a folder holds, do not enumerate), and they differ from the table of `pillars.md` (core Agent adds forks and jobs, core Code navigation adds the language servers, core Screen adds the clipboard). | One line of purpose each, consistent with the table, for example "The Documents pillar of the core; its charter is the `AGENTS.md` of the folder." |
| 9 | `docs/zendo/internals/pillars/` | Low | Issue #363 and ADR 0045 name `docs/zendo/internals/pillars.md`; the child forces the folder `pillars/` (tree rule, correct). AGENTS.md counts "the folders of `docs/`" as project structure, so a reader may see a new folder without approval. | Name the folder and its reason in the gate list of the pull request, so the user's review covers it. |
