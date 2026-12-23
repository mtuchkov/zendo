# Implementer brief: #363 step 2, the move of one pillar (the launch message names the pillar and the branch)

- **Where.** Only `/data0/src/zendo/.worktrees/4`, the branch named in the launch message (checked out, clean). Never touch another worktree or the main checkout, never switch branches, never push.
- **Read first.** `gh issue view 363`; `docs/zendo/internals/pillars.md` (the spec, draft, auto-approved for the final review of the user) and `docs/milestones/pillars-move.md` (the plan of the moves: the place of each module, and the open items with their defaults); ADR 0045 (`docs/architecture/decisions/0045-*.md`); `.agents/handoffs/fix-graph-parent-reads/pillars-structure.diff` (the entries of `project-structure.toml`); `/data0/src/zendo/AGENTS.md` (Architecture; Code; Project structure); `.skills/tea-component/SKILL.md`; `tests/governance/app_graph/` and `tests/graph-baseline.toml` (how the graph names a component and a module: a move can change the names of nodes).

## Decisions of the user for this work (2026-12-22: "drive #177 to full completion"; each is auto-approved for the final review of the user)

- The shown diff of `project-structure.toml` (`pillars-structure.diff`) is applied: each pillar pull request adds the entries of its own folders (core and runtime), in the place the diff shows, only for folders that exist after the move (`tests/project_structure.rs` checks the paths).
- The folder names: `docs` (the user, 2026-12-22: "rename documents to docs"; the spec, the milestone and the diff say `documents` until the first move commit changes them), `agent`, `codenav`, `screen`, `machine`, `media`, `src/runtime/platform`.
- Every default of the open items of the milestone holds. For the quit: `leaving` and `ending` go to the root folder `app`; `background` and `agent_log` go to Agent.
- The pillar folder is a module that groups the modules of one feature. Where a group component already exists (`agent`, `docs`, `codenav`, `sound` → its pillar `media`, `look` inside `screen`), the group becomes the pillar module or lives in it; `docs` keeps its name. Where the pillar has no group yet (Screen and input, Machine setup), do NOT create a group component only for the pillar (ADR 0048 rule 3, the user's middle way of 2026-12-22, on branch `refactor/tea-middle-way`): the folder holds the modules, the root keeps holding their models as today, and the folder's `mod.rs` re-exports only what the root uses. This overrides the default "the root holds one model for each pillar" of the milestone's open items (auto-approved for the user's final review; update that open item's text in the milestone in the first move).
- Judge reads by ADR 0048: a read through a `pub fn` is fine; a decision (a function giving a `Cmd`/`Msg`/out from another component's state) belongs to the owner. Do not chase `tea_edges_past_the_parent` or `graph_foreign_reads` (information keys now).
- The runtime part of the pillar moves in the same pull request into `src/runtime/<pillar>/` (handlers named in the milestone), unless the launch message says otherwise.

## What

1. Pure moves first (`git mv`, so history follows), then the paths (`crate::core::x` → `crate::core::<pillar>::x`, the `mod` lines, the tests, `tests/` paths, `docs/` links that name a moved file, the paths in governance lists such as `OWN`/`KNOWN` of `tests/user_data_writes.rs`/`tests/external_programs.rs`, `tests/core-baseline.toml`, `tests/governance/*` path lists). 
2. Re-measure `tests/graph-baseline.toml` with `ZENDO_UPDATE_GRAPH=1` and commit `tests/app-graph.*`. No number rises (milestone, Temporary behavior). If a move renames graph nodes so that a number changes without a real change of edges, say so in the report with the mapping; if a number rises for real, find why and fix the code; if no honest fix exists, keep the true value and report it as a gate (user decision 2026-12-21).
3. Update the "plan of the moves" table of the milestone only if a module goes somewhere else than planned (the folders win), and say why.
4. No behaviour change, no snapshot change.

## Rules

- Files ≤ 300 lines, functions ≤ 70 lines (a `mod.rs` or group file that grows must split by topic); iterators; unit tests in `*_tests.rs`; `cargo +1.100.1 fmt --all` before each commit. No IO in the core (CORE-1).
- No AI attribution anywhere. Commit messages checked with `.githooks/commit-msg <file>`; Conventional Commit headers ≤ 72 chars, `Refs #363`. No version bump (ADR 0041). Do not change `docs/book`.
- **Builds:** `CARGO_INCREMENTAL=0`, one cargo command at a time. `df -h /data0` first; stop below 50 GB free.
- **Safety:** never `rm -rf` on a variable; never `git checkout -- .`, `git stash`, `git restore`, `git reset --hard`, `--no-verify` (not even for a temporary commit), force-push.
- **Check before each commit; commit only if it exits 0 (baseline-check may fail only for keys you report, and for the known failures of the chain: `graph_component_cycle_cut`, `graph_top_cycle_cut`, `governance_exceptions` of #422, and the four gates of #427):** `CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings && CARGO_INCREMENTAL=0 cargo nextest run --no-fail-fast && CARGO_INCREMENTAL=0 cargo test --doc && cargo +1.100.1 fmt --all -- --check`, then `.githooks/baseline-check.sh --base <base branch of the launch message>`. A test binary that dies with SIGSEGV before it runs was corrupted at link: delete that binary by its literal path, rebuild, rerun, and report it.

## Report

Write the report file named in the launch message: the commits; the modules moved (core and runtime) and the new group, if any; the entries of `project-structure.toml` added; keys before → after (with the node-name mapping where names changed); deviations from the plan and why. Reply with a short summary.

## Lessons of the first move (Media, 069f2e75) — follow them

Read the section "For the next moves" of `/tmp/s4-impl-363-media.md` and follow it. In short:
- The pillar is `src/core/<p>/mod.rs`; a group's `<group>.rs` becomes `mod.rs` (`<group>_tests.rs` → `mod_tests.rs`, fix `#[path]`); its private parts stay private `mod`s; child components move in as files and are declared WITH a visibility (`pub(crate)`/`pub(super)`): the visibility makes a module a component in every check (`tests/governance/pillars.rs`). A private `mod` child is merged into the group — never do that to a component.
- Components keep their leaf name: a pure move changes no baseline number. If a number drops, suspect a merged component (check the component tree of `tests/app-graph.md`).
- Grep `tests/governance` for the moved names; update the parent lists of `core_source.rs` (`component_files`, `names_a_neighbor`) and `core_update.rs` (`NOT_COMPONENTS`, synthetic paths); `tests/lists-baseline.toml` paths.
- `project-structure.toml`: only entries of folders that exist, word for word from the diff, in the diff's order before `resources`.
- Imports: `/data0/tmp-s4/s4-media-scripts/fix_uses.py` (copy it; adapt the pillar and module names), then `cargo +1.100.1 fmt --all`, then the compiler.
- A runtime handler `pub(super)` in `src/runtime/x.rs` becomes `pub(in crate::runtime)` in `src/runtime/<p>/`.
- Parts of `app` that take `&mut App` stay in the root (as `app::sound`, `app::attention` did).
- The milestone is at ~995 words: no notes there; put deviations in your report (I put them in the PR).
