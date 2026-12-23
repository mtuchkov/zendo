# Implementer brief: #363 step 3, the guards against rot

- **Where.** Only `/data0/src/zendo/.worktrees/4`, the branch named in the launch message (checked out, clean). Never touch another worktree or the main checkout, never switch branches, never push. Do the work yourself: no sub-agents.
- **Read first.** `gh issue view 363` (step 3); ADR 0045 "Guards against rot" (`docs/architecture/decisions/0045-*.md`); ADR 0048 (the user's middle way: decisions with their data, reads through `pub fn` are no debt, existing groups stay); the spec `docs/zendo/internals/pillars.md` (PILLAR-4, -5, -6, -7, -17, the Terms, the acceptance tests `a_pillar_shows_only_its_interface` and `the_graph_keeps_the_pillars`, the open points and their defaults); the milestone `docs/milestones/pillars-move.md`; the handoff `.agents/handoffs/fix-graph-parent-reads.md` (the #363 item: what each pillar exposes today, the deferred points for guard 1: the layout-independent group rule, the door check's hard-coded parent list, the Media exposures, the `syntax_load` PILLAR-5 gap); `tests/governance/pillars.rs`, `tests/governance/app_graph/`, `tests/graph-baseline.toml`; the reports of the moves `/tmp/s4-impl-363-*.md`.

## Decisions for this work (main session; auto-approved for the final review of the user)

- The pillars are moved (step 2 done on the chain). The open point of the spec holds with its default: "the root keeps the models that no group of their pillar holds, and PILLAR-4 and the term mean each model of the pillar".
- Keys new in `tests/graph-baseline.toml` are named exceptions until the user approves them: baseline-check fails on a NEW key above 0 — that is a gate for the user's merge review (the user: rules bind main, not stacked branches). A key at 0 that is strict needs no approval.
- Never hide a read or a decision to drop a number (ADR 0048, skill `.skills/tea-component/SKILL.md` §11).

## What (the launch message says which part)

**Part A — guards 2, 3, 4 as keys (PILLAR-5, -6, -7):**
1. `graph_platform_to_pillar` (PILLAR-5): the edges from a module of `src/runtime/platform` to a type of a pillar (core or runtime pillar folders). Measure. Its goal is 0; this part only measures it, names each item in `tests/app-graph.md`, and makes it only go down.
2. `graph_shared_models_and_decisions` (PILLAR-6): a model type, or a function with a decision (ADR 0048's definition, reuse `decisions.rs`), in `src/core/shared`. Measure; if 0, make it strict at 0.
3. PILLAR-7: the fan-out of the root (`graph_root_fan_out`, the number of pillar/component modules the root names) and the cohesion (LCOM4) of each pillar (`graph_pillar_lcom4_<pillar>` or one key with one item per pillar — choose the form the graph code supports best). Each only goes down.
4. The acceptance test `the_graph_keeps_the_pillars` (name it exactly so) checks PILLAR-5/6/7 via the keys. Tests on small sources first for each key.

**Part B — guard 1, the interface of a pillar (PILLAR-4, PILLAR-17), and the deferred rules:**
1. The acceptance test `a_pillar_shows_only_its_interface` (name it exactly so): for each pillar folder of the core, the items visible outside the folder are only what PILLAR-4 allows (messages, commands, out-messages, view, `update`, the constructor of the model, the types these carry, the model type with no visible field). For a pillar with no group (Screen and input, Machine setup) the interface is what its `mod.rs` makes visible, per the open point's default. For the runtime (PILLAR-17): a pillar folder shows only the handler the engine calls.
2. Narrow the visibilities so the test passes (children `pub(in crate::core::<pillar>)` where only the pillar names them; what code outside names stays as needed — if an item outside the allowed set must stay visible, record it in a known list of the test with its reason, as the flat-layout guard does, and report it).
3. The deferred points of the handoff: the group rule independent of the layout (`x.rs` + `x/` and `x/mod.rs` alike; it will make `nav`'s, `chat_input`'s, `library`'s and `tabs`' model children components — the numbers change honestly: report each), and the door check's parent list derived from the groups instead of hard-coded. Each with tests first.

**Part C — PILLAR-5 to 0:** take the names of the pillars out of the platform modules (the milestone lists them: `executor`, `exit`, `lane`, `perform`, `services`, `sink`, `sources`, `sources_polled`, `syntax_load`, `terminal`, the test driver, `tree_watch`, `tree_watching`, `writer`): the platform depends on traits or plain types it owns, and each pillar's runtime handler implements or supplies them; `perform` only gives each command to its handler (ADR 0045: "`perform` only gives each command to its handler"). No behaviour change; perf: no new allocation or dynamic dispatch on a hot path without measuring it. The key goes to 0 and becomes strict.

## Rules

- TDD; files ≤ 300 lines, functions ≤ 70 lines; iterators; unit tests in `*_tests.rs`; `cargo +1.100.1 fmt --all` before each commit. No IO in the core.
- No AI attribution anywhere. Commit messages checked with `.githooks/commit-msg <file>`; Conventional Commit headers ≤ 72 chars, `Refs #363`. No version bump. Do not change `project-structure.toml`, `docs/book`, or requirement text of a spec (an open point or a reference is fine).
- **Builds:** `CARGO_INCREMENTAL=0`, one cargo command at a time, never under /tmp. `df -h /data0` first; stop below 50 GB free.
- **Safety:** never `rm -rf` on a variable; never `git checkout -- .`, `git stash`, `git restore`, `git reset`, `--no-verify`, force-push, push.
- **Check before each commit; commit only if it exits 0:** `CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings && CARGO_INCREMENTAL=0 cargo nextest run --no-fail-fast && CARGO_INCREMENTAL=0 cargo test --doc && cargo +1.100.1 fmt --all -- --check`, then `.githooks/baseline-check.sh --base <base branch of the launch message>` (report each failure: only new keys above 0 may fail, as gates). A test binary that dies with SIGSEGV before it runs was corrupted at link: delete it by its literal path, rebuild, rerun, report it.

## Report

Write the report file named in the launch message: the commits; each key (definition, value, items); the tests; visibilities narrowed and any known list with reasons; numbers that changed and why; what stays open. Reply with a short summary.
