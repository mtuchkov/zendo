---
status: "draft"
revision: "1"
date: "2026-12-22"
parent: "../internals.md"
prev: "../document/document.md"
children:
  - "placement.md"
level: "the grouping of the core and the runtime into pillars over a shared platform, and the guards and charters that keep the groups"
note: "From ADR 0045, which the user approved on 2026-12-16 (#363, step 1). Auto-approved for the final review of the user (2026-12-22): the requirement IDs PILLAR-1 to PILLAR-16, the folder names and the placement of the modules wait for that review. The folders come only with the approval of the user of the shown diff of project-structure.toml (#363, step 2)."
---

# Pillars over a shared platform

Sources: [ADR 0045](../../../architecture/decisions/0045-pillars-over-a-shared-platform.md).

Parent: [Internals of the TUI](../internals.md). Child: [The placement of the modules](placement.md).

## Layers first, then pillars

The core decides and the runtime does ([Core and runtime](../core-and-runtime.md)). Inside each
layer, a pillar groups the modules of one feature that the user sees. A pillar never weakens the
boundary of the layers.

| Pillar | What the user sees | Folder (Design) |
| ------ | ------------------ | --------------- |
| Documents | The note, the tabs, the file tree, find, the backups | `documents` |
| Agent | The chat, the sessions, the terminals, the board | `agent` |
| Code navigation | The jumps, the hover, the occurrences | `codenav` |
| Screen and input | The panes, the keys, the mouse, the status bar, the theme | `screen` |
| Machine setup | The questions about the machine | `machine` |
| Media | The bell and the music | `media` |

**The core** is the pillars, the root and `shared`. The root is the common parent of the pillars
(COMP-3, COMP-7). `shared` holds plain types that every pillar may name.

**The runtime** is the platform and a thin handler for each pillar. The platform belongs to no
pillar: the engine, the terminal, the test driver and the file layer (ADR 0045).

**The folder is the mapping.** A module of a pillar lives in `src/core/<pillar>/` or
`src/runtime/<pillar>/`; the platform lives in `src/runtime/platform/`. No list names the pillar of
a module. A new pillar is a new folder, so only the user adds it. The child document places each
module of today.

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| PILLAR-1 | Ubiquitous | Each module of the core shall live in the folder of one pillar, in the root, or in `shared`, and each module of the runtime shall live in the platform or in the folder of one pillar. | User, 2026-12-16 |
| PILLAR-2 | Ubiquitous | The folder of a module shall be the only record of its pillar. | User, 2026-12-16 |
| PILLAR-3 | Ubiquitous | The core part of a pillar shall do no IO. | CORE-1; User, 2026-12-16 |
| PILLAR-4 | Ubiquitous | The module of a pillar shall make public only the messages, the commands, the out-messages and the view of the pillar. | User, 2026-12-16 |
| PILLAR-5 | Ubiquitous | The platform shall name no type of a pillar. | User, 2026-12-16 |
| PILLAR-6 | Ubiquitous | `shared` shall hold no model and no function that makes a decision. | User, 2026-12-16 |
| PILLAR-7 | Ubiquitous | The fan-out of the root and the cohesion number (LCOM4) of each pillar shall not rise above their numbers in the baseline of the graph. | User, 2026-12-16 |
| PILLAR-8 | Ubiquitous | Each pillar folder of the core shall hold a charter `AGENTS.md` of at most one page, and a `CLAUDE.md` that imports it. | User, 2026-12-16 |
| PILLAR-9 | Ubiquitous | The Interface of a charter shall name exactly what the module of its pillar makes public. | User, 2026-12-16 |
| PILLAR-10 | Ubiquitous | An element that the user sees shall be in the Owns of at most one charter. | User, 2026-12-16 |

### Acceptance tests

**`each_module_lives_in_one_place`** (unit test, `tests/governance`; verifies PILLAR-1, PILLAR-2)

- Given the folders `src/core` and `src/runtime`.
- When the test reads the path of each module.
- Then each module of the core is in a pillar folder, in `app`, in `ui` or in `shared`, each module
  of the runtime is in `platform` or in a pillar folder, and the test needs no list of modules.

**`the_core_uses_no_io`** (unit test; verifies PILLAR-3)

- Given the source code of the core, with its pillar folders.
- When the test looks in it for the file system, the network, a clock, a process and tokio.
- Then it finds none.

**`a_pillar_makes_public_only_its_interface`** (unit test, `tests/governance`; verifies PILLAR-4)

- Given the module of each pillar.
- When the test reads its public items.
- Then each one is a message, a command, an out-message or the view of the pillar.

**`the_graph_keeps_the_pillars`** (unit test, keys of `tests/graph-baseline.toml`; verifies PILLAR-5, PILLAR-6, PILLAR-7)

- Given the type graph of the app.
- When the test counts the edges from the platform to a pillar, the models and decisions of
  `shared`, the fan-out of the root and the LCOM4 of each pillar.
- Then the first two counts are 0, and no count is above its baseline.

**`each_pillar_has_a_true_charter`** (unit test, `tests/governance`; verifies PILLAR-8, PILLAR-9, PILLAR-10)

- Given each pillar folder of the core.
- When the test reads its `AGENTS.md`, its `CLAUDE.md` and its module.
- Then the charter is there and within one page, `CLAUDE.md` imports it, its Interface equals the
  public items of the module, and no element of its Owns is in another charter.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| PILLAR-11 | Ubiquitous | A module of the core shall go into the pillar of the feature that the user sees through it. | User, 2026-12-16 |
| PILLAR-12 | Ubiquitous | A module of the runtime shall go into the pillar of the owner whose commands it does, and a module that does the commands of no single owner and names no type of a pillar shall go into the platform. | User, 2026-12-16; ADR 0043 |
| PILLAR-13 | Unwanted | If a module fits no pillar, then the module shall stay in its place until the user chooses its place, and no change shall add a pillar for it. | User, 2026-12-16 |
| PILLAR-14 | Ubiquitous | A charter shall state the purpose of its pillar in one sentence, its Owns, what does not belong, its Interface, and how to review a change against rot. | User, 2026-12-16 |
| PILLAR-15 | Event | When a change adds, moves or exposes a module, the skill `update-pillar-agents` shall update the charter of each pillar that the change touches and shall stop for the user at each element in the Owns of two charters. | User, 2026-12-16 |
| PILLAR-16 | Event | When a pull request touches a pillar, the boyscout review shall check the change against the charter of that pillar. | User, 2026-12-16 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| The open points of the folder names and of the placement are in [The placement of the modules](placement.md). | PILLAR-1, PILLAR-13 | User |
