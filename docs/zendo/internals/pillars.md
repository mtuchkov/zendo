---
status: "draft"
revision: "2"
date: "2026-12-23"
parent: "internals.md"
prev: "document/document.md"
level: "the grouping of the core and the runtime into pillars over a shared platform, and the guards and charters that keep the groups"
note: "From ADR 0045, which the user approved on 2026-12-16 (#363, step 1). Auto-approved for the final review of the user (2026-12-22): the requirement IDs, the terms marked Design, and the defaults of the open points wait for that review. The plan of the moves, with the place of each module of today, is the milestone docs/milestones/pillars-move.md. Revision 2 (2026-12-22): the place of each module moved to that milestone, PILLAR-2 and PILLAR-3 are retired, and the terms are measured. 2026-12-23: an open point on the models that the root holds, which also names the loose parts that PILLAR-7 gates (auto-approved for the final review of the user)."
---

# Pillars over a shared platform

Sources: [ADR 0045](../../architecture/decisions/0045-pillars-over-a-shared-platform.md).

Parent: [Internals of the TUI](internals.md).

## Layers, then pillars

In each layer of [Core and runtime](core-and-runtime.md), a pillar groups the modules of one
feature the user sees; its core part keeps CORE-1.

| Pillar | What the user sees | Folder (Design) |
| ------ | ------------------ | --------------- |
| Documents | Note, tabs, file tree, find, backups | `docs` |
| Agent | Chat, sessions, terminals, board | `agent` |
| Code navigation | Jumps, hover, occurrences | `codenav` |
| Screen and input | Panes, keys, mouse, status bar, theme | `screen` |
| Machine setup | Questions about the machine | `machine` |
| Media | Bell, music | `media` |

**The core** is the pillars, the root (their common parent: `src/core/app`, `src/core/ui`;
COMP-3, COMP-7) and `shared` (plain types).

**The runtime** is a thin handler for each pillar and the platform (`src/runtime/platform`, of no
pillar): engine, terminal, test driver, file layer.

**The folder is the place**: no list names the pillar of a module; only the user adds a pillar
folder.

## Terms

- **Visible outside a pillar**: code outside the pillar folder can name the item. An item that only
  the pillar uses is `pub(in crate::<layer>::<pillar>)` (layer `core` or `runtime`) or narrower
  (Design): `pub(super)` in the `mod.rs` of a pillar reaches the whole layer.
- **The interface of a pillar**: the items visible outside it. The root holds the model of each
  pillar in a field and calls its constructor and `update`: these, and the model type with no
  visible field, are in it (Design).
- **A decision**: a function that returns a command, a message or an out-message (Design).
- **One page**: at most 500 words by `tests/governance/doc_limits.rs` (Design).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| PILLAR-1 | Ubiquitous | Each module of the core shall live in the folder of one pillar, in `app` or `ui` of the root, or in `shared`, and each module of the runtime shall live in the platform or in the folder of one pillar. | User, 2026-12-16 |
| PILLAR-4 | Ubiquitous | The interface of a pillar of the core shall hold only its messages, its commands, its out-messages, its view, its `update`, the constructor of its model, the types that these carry, and its model type with no visible field. | User, 2026-12-16; Design |
| PILLAR-5 | Ubiquitous | The platform shall name no type of a pillar. | User, 2026-12-16 |
| PILLAR-6 | Ubiquitous | `shared` shall hold no model and no decision. | User, 2026-12-16 |
| PILLAR-7 | Ubiquitous | The fan-out of the root and the cohesion number (LCOM4) of each pillar shall not rise above their numbers in the baseline of the graph. | User, 2026-12-16 |
| PILLAR-8 | Ubiquitous | Each pillar folder of the core shall hold a charter `AGENTS.md` of at most one page, and a `CLAUDE.md` that imports it. | User, 2026-12-16 |
| PILLAR-9 | Ubiquitous | The Interface of a charter shall name exactly the interface of its pillar. | User, 2026-12-16 |
| PILLAR-10 | Ubiquitous | An element that the user sees shall be in the Owns of at most one charter. | User, 2026-12-16 |

### Acceptance tests

**`each_module_lives_in_one_place`** (unit test, `tests/governance`; verifies PILLAR-1)

- Given the folders `src/core` and `src/runtime`.
- When the test reads the path of each module.
- Then each module is in a place that PILLAR-1 allows.

**`a_pillar_shows_only_its_interface`** (unit test, `tests/governance`; verifies PILLAR-4)

- Given each pillar folder of the core.
- When the test reads the items visible outside the folder.
- Then PILLAR-4 allows each one.

**`the_graph_keeps_the_pillars`** (unit test, `tests/graph-baseline.toml`; verifies PILLAR-5, PILLAR-6, PILLAR-7)

- Given the type graph of the app.
- When the test counts what PILLAR-5, PILLAR-6 and PILLAR-7 limit.
- Then the counts of PILLAR-5 and PILLAR-6 are 0, and no count is above its baseline.
- And PILLAR-7 counts the loose parts of each pillar, not LCOM4.

**`each_pillar_has_a_true_charter`** (unit test, `tests/governance`; verifies PILLAR-8, PILLAR-9, PILLAR-10)

- Given each pillar folder of the core.
- When the test reads its `AGENTS.md`, `CLAUDE.md` and interface.
- Then PILLAR-8, PILLAR-9 and PILLAR-10 hold.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| PILLAR-11 | Ubiquitous | A module of the core shall go into the pillar of the feature that the user sees through it. | User, 2026-12-16 |
| PILLAR-12 | Ubiquitous | A module of the runtime shall go into the pillar of the owner whose commands it does; a module that names no type of a pillar shall go into the platform when it is a part that ADR 0045 names or when several pillars call it, and into the pillar of its callers in each other case. | User, 2026-12-16; ADR 0043; Design |
| PILLAR-13 | Unwanted | If a module fits no pillar, then the plan of the moves shall name it as an open point for the user, and no change shall add a pillar for it. | ADR 0045 (Consequences) |
| PILLAR-14 | Ubiquitous | A charter shall state the purpose of its pillar in one sentence, its Owns, what does not belong, its Interface, and how to review a change against rot. | User, 2026-12-16 |
| PILLAR-15 | Event | When a change adds, moves or exposes a module, the skill `update-pillar-agents` shall update the charter of each pillar that the change touches and shall stop for the user at each element in the Owns of two charters. | User, 2026-12-16 |
| PILLAR-16 | Event | When a pull request touches a pillar, the boyscout review shall check the change against the charter of that pillar. | User, 2026-12-16 |
| PILLAR-17 | Ubiquitous | The interface of a pillar of the runtime shall hold only the handler that the engine calls. | Design |

Retired in revision 2: PILLAR-2 (PILLAR-1 checks the folder), PILLAR-3 (CORE-1
covers it). Retired identifiers are never reused.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Are the terms marked Design right? Default: yes. | PILLAR-4, PILLAR-6, PILLAR-8 | User |
| Does guard 1 also cover the runtime part? Default: yes (PILLAR-17). | PILLAR-17 | User |
| The folder names and the place of each module: see [the milestone](../../milestones/pillars-move.md). | PILLAR-1, PILLAR-13 | User |
| The root holds models that no group of their pillar holds (ADR 0048 rule 3): `base_pick`, `link_open`, Agent's `background` and `agent_log` (in `leaving`), Machine setup, and Screen and input but `look`'s `fonts` and `picker`. Default: the root keeps them, PILLAR-4 and the term mean each model of the pillar, and PILLAR-7 gates the loose parts of a pillar (no model held outside it), not LCOM4 (information), which counts these models; reword after the user's review. | PILLAR-4, PILLAR-7 | User |
