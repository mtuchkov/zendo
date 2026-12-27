# Architecture note of the pull request `boundaries/base` → `main` (draft)

Written from `docs/guides/templates/architecture-note.md` for the pull request of the plan of real
boundaries (#177), for the state after part B (the removal of the graph). Copy the section
`## Architecture` into the description of the pull request; check each number against the head
first. The facts come from [the handoff](../boundaries-base.md), [s6-state.md](s6-state.md) and
[review-of-the-user.md](review-of-the-user.md).

## Architecture

### What the change touches

| Item             | In this change |
| ---------------- | -------------- |
| Crates           | New: `zendo-base` (plain types, below the core), `zendo-core`, `zendo-runtime`, `zendo-platform`, `zendo-checks`, and beside them `zendo-test-support` and `zendo-tea-demo` (ADR 0049). The root package holds `main`, the version and the build values. |
| Pillars          | Agent, documents and code navigation, each closed by visibility: each inner module is `pub(in crate::core::<pillar>)`, so a path into it from outside fails to build (E0603). `shared` holds plain types; `platform` left the core (P1). |
| Components       | Agent: four groups (connection, conversation, background work, sessions). Documents: three groups (navigation, editing, storage). Code navigation: one. No component names its parent or a sibling (`component_neighbors` 8 → 0), and the components of the core have no cycle: the docs group names no type of the root (`graph_component_cycle_cut` 5 → 0, part A). |
| New `pub` items  | The pillar interfaces: agent 22 names, documents 15, code navigation 13, each a pillar-level type (the pillar, `Msg`, `Cmd`, `News`, `Out`, facts, view functions). The rest of the core is `pub(in crate::core)` or narrower. Public for tests and the runtime: `step::update`, the hooks of the feature `testing`, `info::flash_red`, `info::flash_each` (L24). |
| New dependencies | `zendo-core` → `zendo-base`; `zendo-platform` → `zendo-base`; `zendo-runtime` → `zendo-platform`, `zendo-core`, `zendo-base`; `zendo-test-support` as a dev-dependency only. `MAY_USE` of `crates/zendo-checks/tests/governance/workspace.rs` holds the table; `zendo-base` has no crossterm, rustix, mio or signal-hook on any target (K1). |

### Against The Elm Architecture

| Question | Answer |
| -------- | ------ |
| Does a decision live outside the component that owns its data (ADR 0048, rule 2)? | No. By the Elm debt test the debt is 13 → 0 (R1, part K). 114 decisions stay in the root as coordination: each needs the state of several pillars, and the root is their nearest common parent (D-O2, D-R1-1). |
| Does a component write into the model of another component (MODEL-3, COMP-2)? | No. Fields are private; `parent_doors` 24 → 0 and the model changers 1 → 0. A new `pub` changer would pass the compiler (L9). |
| Does a message go past the nearest common parent of its sender and receiver (COMP-7)? | No known case. Where one decision needs two pillars, the pillar whose state changes decides, and the root builds its message from an out-message of the other pillar, never from a query (D-R1-1, `docs/zendo/internals/seams.md` revision 5). |
| Do two components share state: a cell, a lock, a global, or a field of both? | No. `model_cells` 2 → 0; each part of `App` but the documents and the agent is pinned to `Sync`. Those two keep immutable rows in an `Rc`, so they have no pin, and a cell there would pass the compiler (L1). |
| Does the core do IO (CORE-1), or does the runtime decide (CORE-3)? | No. The core depends only on `zendo-base`, and the clippy files forbid the IO calls, the channels, the crossterm queries and the syntect disk reads; `graph_platform_to_pillar` 92 → 0. The parsers of `src/lsp` and `src/docs/link_find.rs` in the root package are outside that guard (L7). |

### Known limits

The change adds the known limits L1–L27 of ADR 0050
(`docs/architecture/decisions/0050-the-compiler-holds-the-rules-of-the-core.md`): the forms that
the compiler lets through for MODEL-2, MODEL-3, COMP-2, CORE-4, COMMAND-6, VIEW-1, KEYMAP-5,
TICKET-1, MSG-2, MSG-3, MODEL-7, PILLAR-6, A6W-8, D-R1-2 and the one-arm rule (#186). L26 (the
`Debug` of `CallItem`) and L27 (a variant under `#[cfg]`) wait for their rows in the record. The
change uses L1, L7, L9 and L24 above. Part A adds LA-1 (a sibling of `app` in one crate can name
the `pub` `app::Cmd`) and LA-2 (`app` re-exports the shared `Task`). About 6,000 lines of text
checks went (R1, part H), and part B removed the graph of the app, its baseline, the core baseline
and their checks, about 36,700 lines (ADR 0051, draft): review holds each limit, with this note in
each pull request.

### Verdict

Improves the architecture: the boundaries of the core are held by the build (crates, visibility
of the pillars, clippy bans, type pins) instead of by counts of a text check that each review
could bypass, the Elm debt is 0, and no component names its neighbour. What is lost is the count
of the graph; the 27 known limits and LA-1, LA-2 are now seen only in review.

Follow-up: none for erosion. The open doc fixes of ADR 0050 (L26, L27, H6-3) are in
`review-of-the-user.md`.
