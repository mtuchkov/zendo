---
status: "approved"
approved: "2026-12-16"
date: "2026-12-16"
note: "From a discussion of the user in session 4 on 2026-12-15 and 2026-12-16 about the grab bag of `core::library::Library` (#177, #301). The user approved the map of the pillars and the platform, and decided that file watching, git, and file reads and writes are platform, not a pillar, and that the folders of the pillars come before the workspace of #191. The user approved this record on 2026-12-16, with the guards against rot, the charter of each pillar and the skill that keeps their roles mutually exclusive."
sources:
  - "0028-a-core-that-decides-and-a-runtime-that-does.md"
  - "0043-the-runtime-answers-a-command-through-a-function-typed-by-its-owner.md"
  - "../../zendo/internals/core-and-runtime.md (CORE-1)"
  - "../../zendo/internals/components.md (COMP-1 to COMP-7)"
---

# 0045 Architectural pillars over a shared platform

## Context

ADR 0028 splits zendo into a core that decides and a runtime that does, a hard and checked boundary
(CORE-1). Inside each layer no boundary is visible: `crates/zendo-core/src/core` holds about sixty modules in one
folder, and `crates/zendo-runtime/src/runtime` about seventy.

The cost shows in `core::library::Library`: 38 fields, two unrelated halves (LCOM4 = 2 in
`tests/app-graph.md`), and about 40 getters that the docs group reads. Nothing told a maintainer
where the catalog of the documents, the file actions and the state of the disk belong.

#301 groups the leaves of the root by the messages that they exchange. Two components of one
feature that exchange no message land in different groups, which make no sense to a maintainer.

## Options

| Option | Benefit | Cost |
| ------ | ------- | ---- |
| A. Groups by the graph only (#301 as it is) | Computed | Groups that no maintainer recognizes |
| B. Pillars by feature over a shared platform, as folders | A feature in one place; checkable | Many moves; a judgment per module |
| C. Pillars as a list in a file | No moves | A list that drifts (#229) |
| D. Pillars as crates (#191) | The compiler checks | Too coarse; the workspace is cut by layer |

## Decision

Option B.

- **Layers stay first.** The core decides and the runtime does (ADR 0028); the core part of a pillar
  does no IO (CORE-1). A pillar never weakens the layer boundary.
- **A pillar is a feature or an element that the user sees.** The first pillars: Documents,
  Agent, Code navigation, Screen and input, Machine setup, Media. `pillars.md` places each module.
- **The platform belongs to no pillar.** The engine (executor, lane, services, sources, clock,
  aborts, budget, exit), the terminal (frames, tty, modes), the test driver, and the file layer
  (file watching, git, file reads and writes, digests and scans).
- **The runtime is the platform plus a thin handler for each pillar; the core is the pillars plus
  the root and `shared`.** The root is the common parent of the pillars (COMP-3, COMP-7).
- **The folder is the mapping.** A module of a pillar lives in `crates/zendo-core/src/core/<pillar>/` or
  `crates/zendo-runtime/src/runtime/<pillar>/`; the platform lives in `crates/zendo-runtime/src/runtime/platform/`. No list names the pillar
  of a module. A new pillar is a new folder, so it is a change of the project structure, which only
  the user approves.
- **Typed answers follow the pillars (ADR 0043).** A handler answers only the owner of its pillar;
  the platform answers for no owner.
- **Order.** The folders come with #301, before the workspace of #191; #191 cuts the crates by
  layer, and the pillars are modules inside each crate. #301 runs after #187, so that no component
  moves twice.

### Guards against rot

Each guard is a check, not a rule in prose.

1. **No read across pillars, by the compiler.** The `mod.rs` of a pillar makes public only its
   messages, commands, out-messages and view; everything else is `pub(super)` or narrower. A read of
   the model of another pillar does not compile.
2. **One direction.** A pillar may name the platform; the platform names no type of a pillar. A key
   of `tests/graph-baseline.toml` counts the edges from the platform to a pillar, strict at 0.
3. **No new grab bag.** `shared` holds plain types: no model and no function with a decision, checked
   on the graph of the app. The fan-out of the root may only go down.
4. **No pillar becomes a grab bag.** The report of the graph gives the cohesion (LCOM4) of each
   pillar, and its key may only go down (part of the key of #301).

### The charter of each pillar

- Each pillar folder of the core holds an `AGENTS.md`, at most one page: its purpose in one
  sentence; **Owns**, the elements that the user sees which it owns; what does not belong; its
  **Interface**, the public messages, commands, out-messages and view; and how to review a change
  against rot. A `CLAUDE.md` beside it imports it (`@AGENTS.md`), so that an agent that works in
  the folder reads it. The entry of the folder in `project-structure.toml` keeps one line of
  purpose.
- A governance test checks each charter: it is there and within its size; its Interface names
  exactly what the `mod.rs` of the pillar makes public; and no element of Owns is in the Owns of
  two pillars.
- One skill, `.skills/update-pillar-agents/SKILL.md`, has one job: keep the charters true and the
  roles of the pillars mutually exclusive. It runs when a change adds, moves or exposes a module. It
  updates the charter, compares the Owns of every pillar, and stops at each overlap for the user.
- The boyscout review reads the charter of each pillar that a pull request touches, and checks the
  change against its rules.

## Consequences

- A specification, `docs/zendo/internals/pillars.md`, beside `core-and-runtime.md`, places each
  module and states the requirements of the guards and the charters. Its acceptance tests are the
  governance tests of the folders and of the charters.
- The project structure gains `crates/zendo-core/src/core/<pillar>/`, `crates/zendo-runtime/src/runtime/platform/` and
  `crates/zendo-runtime/src/runtime/<pillar>/`, with the approval of the user of the exact change. The moves are pure,
  one pull request per pillar, and no number of `tests/graph-baseline.toml` rises.
- #301 changes its criterion: the pillars first; the graph of cohesion checks the groups inside a
  pillar; a parent of the TEA only where its leaves exchange messages.
- `library` splits inside Documents into parts of one purpose each; the work that places it in its
  pillar chooses the parts.
- `AGENTS.md`, the skill of a TEA component and the boyscout skill gain a step: choose the pillar,
  and read its charter.
- A module that fits no pillar is a question for the user, not a new pillar by default.

## Verification

- The governance tests of the folders and of the charters.
- The keys of the guards: the edges from the platform to a pillar at 0; `shared` without a model or
  a decision; the fan-out of the root and the cohesion of each pillar only down.
- A read of the model of another pillar fails to compile.
- Each move keeps every number of `tests/graph-baseline.toml` at or below its value.
