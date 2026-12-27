---
status: "draft"
revision: "9"
date: "2026-12-26"
parent: "internals.md"
prev: "document/document.md"
next: "seams.md"
level: "the grouping of the core and the runtime into pillars over a shared platform, and the guards that keep the groups"
note: "From ADR 0045, which the user approved on 2026-12-16 (#363, step 1). Auto-approved for the final review of the user (2026-12-22): the requirement IDs, the terms marked Design, and the defaults of the open points wait for that review. The plan of the moves, with the place of each module of today, is the milestone docs/milestones/pillars-move.md. Revision 2 (2026-12-22): the place of each module moved to that milestone, PILLAR-2 and PILLAR-3 are retired, and the terms are measured. 2026-12-23: an open point on the models that the root holds, which also names the loose parts that PILLAR-7 gates (auto-approved for the final review of the user). Revision 3 (2026-12-23, decision D1 of the plan of real boundaries, auto-approved for the final review of the user): #363 stops after the written guards; PILLAR-5 and the charters are retired. Revision 4 (User, 2026-12-23 (D7), decision D7 of the plan of real boundaries, auto-approved for the final review of the user): three pillars; Screen and input is the ground under them; Machine setup and Media are plain modules; PILLAR-1, PILLAR-4, PILLAR-11 and PILLAR-12 name the place `seams`, the facts and the events; the rule of `seams` is proposed in seams.md. Revision 5 (User, 2026-12-25): the three groups of the documents, with the routing of the docs group between them. Revision 6 (2026-12-25, step S6, auto-approved for the final review of the user): each group is a component that takes the facts of the others in its messages; the text is shorter, with each design statement kept, and one paragraph names the groups of both pillars. Revision 7 (2026-12-25, step P1 of the plan of real boundaries, principle 9 of 2026-12-24, auto-approved for the final review of the user): the platform is a crate below the pillars that names neither the core nor a pillar (PILLAR-18, new; it replaces retired PILLAR-5 and does not reuse its ID); the runtime root assembles the app (PILLAR-1 and PILLAR-12 changed); `screen`, `machine` and `media` still count as pillars. Revision 8 (2026-12-26, part 0 of step R1 of the plan of real boundaries, decision D-R1-1, auto-approved for the final review of the user): the receiver of a message decides with the facts in it; a decision on the data of two pillars goes into the pillar whose state it changes, with the facts of the other pillar from its out-messages (PILLAR-11 changed; this replaces the decision of step S5 that the root decides); PILLAR-6 stays, and an open point proposes that PILLAR-7 goes with the graph of the app (step 12b of R1; its fan-out leaves the gate at 11.4), both as the user said on 2026-12-16. The core lists no seams module, and the link to seams.md is a Related link; to keep 1,000 words, the Retired line no longer repeats that retired IDs are never reused (an AGENTS.md rule), the paragraph of the ground no longer calls the plain modules small features, the open point on the guards that count `screen`, `machine` and `media` no longer says that S6 kept this, the paragraph of the runtime no longer lists the parts of the platform (event loop, terminal, executor, file layer) nor says that the platform is of no pillar (ADR 0049 names its parts, and PILLAR-18 says that it names no pillar), and the open point on the models of the root no longer names PILLAR-7. Revision 9 (2026-12-26): the graph of the app is gone (ADR 0051, the user, 2026-12-26), so PILLAR-7 retires as its open point said, PILLAR-6 rests on the place of `shared` in base (ADR 0050), and the acceptance of PILLAR-18 reads only the dependencies."
---

# Pillars over a shared platform

Sources: [ADR 0045](../../architecture/decisions/0045-pillars-over-a-shared-platform.md).

Parent: [Internals of the TUI](internals.md). Related: [Seams between the pillars](seams.md).

## Layers, then pillars

In each layer of [Core and runtime](core-and-runtime.md), a pillar groups the modules of one
feature the user sees; its core part keeps CORE-1. There are three pillars (User, 2026-12-23 (D7)).

| Pillar | What the user sees | Folder (Design) |
| ------ | ------------------ | --------------- |
| Documents | Note, tabs, file tree, find, backups | `docs` |
| Agent | Chat, sessions, terminals, board | `agent` |
| Code navigation | Jumps, hover, occurrences | `codenav` |

**Groups** (User, 2026-12-25): components in their own folders, naming no sibling, which the
group of their pillar holds and routes (COMP-2, COMP-7). Documents: navigation (library, tree,
find, link search, base window), editing (editors, tabs, large documents, delta), storage
(writes, moves, undo history, backups); each takes the facts of the others in its messages and asks for
the rest in its outs. Agent: `connection` (link, log), `conversation` (threads, chat
view, inputs, waiting view, images), `sessions` (terminals, tabs, names, board),
`background_work` (jobs, titles, processes); `Agent` also holds the repository root.

**The ground** is Screen and input (`screen`): panes, keys, mouse, status bar, theme, the stack
of overlays. **Plain modules** are Machine setup (`machine`) and Media (`media`).
Neither has rules of a pillar.

**The core** is the pillars, the ground, the plain modules, the root (their common
parent: `crates/zendo-core/src/core/app`, `crates/zendo-core/src/core/ui`; COMP-3, COMP-7) and `shared` (plain types).

**The runtime** is a thin handler for each pillar, the runtime root, which assembles the app, and
the platform crate below them (`crates/zendo-platform`).

**The folder is the place**: no list names the pillar of a module; only the user adds
pillars.

## Terms

- **Visible outside a pillar**: code outside the pillar folder can name the item. An item that only
  the pillar uses is `pub(in crate::<layer>::<pillar>)` (layer `core` or `runtime`) or narrower
  (Design): `pub(super)` in the `mod.rs` of a pillar reaches the whole layer.
- **The interface of a pillar**: the items visible outside it; PILLAR-4 lists them (Design).
- **A decision**: a function that returns a command, a message or an out-message (Design).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| PILLAR-1 | Ubiquitous | Each module of the core shall live in the folder of one pillar, in `screen`, `machine`, `media` or `seams`, in `app` or `ui` of the root, or in `shared`, and each module of the runtime shall live in the platform, in the runtime root, in the folder of one pillar, or in `screen`, `machine` or `media`. | User, 2026-12-16; User, 2026-12-23 (D7) |
| PILLAR-4 | Ubiquitous | The interface of a pillar of the core shall hold only its messages, its commands, its out-messages, its view, its `update`, the constructor of its model, the facts and the events that it reports, the types that these carry, and its model type with no visible field. | User, 2026-12-16; User, 2026-12-23 (D7); Design |
| PILLAR-6 | Ubiquitous | `shared` shall hold no model and no decision. | User, 2026-12-16 |
| PILLAR-18 | Ubiquitous | The platform shall name neither the core nor a pillar. | User, 2026-12-24 (principle 9) |

### Acceptance tests

**`each_module_lives_in_one_place`** (unit test, `crates/zendo-checks/tests/governance`; verifies PILLAR-1)

- Given the folders of the core and of the runtime.
- When the test reads the path of each module.
- Then each module is in a place that PILLAR-1 allows.

**`a_pillar_shows_only_its_interface`** (unit test, `crates/zendo-checks/tests/governance`; verifies PILLAR-4)

- Given each pillar folder of the core.
- When the test reads the items visible outside the folder.
- Then PILLAR-4 allows each one.

**`shared` stays below the core** (build check and review; verifies PILLAR-6)

- Given `shared` in the crate `zendo-base`, below the core (ADR 0050).
- When a change gives `shared` a model or a decision that names a type of the core.
- Then the build fails (E0433), and review finds a model or a decision on the own types of
  `shared`.

**`the_checks_and_the_test_support_depend_on_no_crate_of_zendo`** (unit test, `crates/zendo-checks/tests/governance/workspace.rs`; verifies PILLAR-18)

- Given the metadata of the crates of the workspace.
- When the test reads the dependencies of `zendo-platform`.
- Then it needs only `zendo-base`, so it can name neither the core nor a pillar.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| PILLAR-11 | Ubiquitous | A module of the core shall go into the pillar, into `screen`, `machine` or `media`, of the feature that the user sees through it; a decision shall go into the component that receives the message that it answers, and a decision on the data of two pillars into the pillar whose state it changes. | User, 2026-12-16; User, 2026-12-23 (D7); Design |
| PILLAR-12 | Ubiquitous | A module of the runtime shall go into the pillar, or into `screen`, `machine` or `media`, of the owner whose commands it does; a module that assembles the app shall go into the runtime root; a module that names no type of an owner shall go into the platform when it is a part that ADR 0045 names or when several owners call it, and to its callers in each other case. | User, 2026-12-16; User, 2026-12-23 (D7); ADR 0043; Design |
| PILLAR-13 | Unwanted | If a module fits no pillar, then the plan of the moves shall name it as an open point for the user, and no change shall add a pillar for it. | ADR 0045 (Consequences) |
| PILLAR-17 | Ubiquitous | The interface of a pillar of the runtime shall hold only the handler that the engine calls. | Design |

Retired: PILLAR-2, PILLAR-3, PILLAR-5 (PILLAR-18 replaces it), PILLAR-7 (ADR 0051),
PILLAR-8 to PILLAR-10, PILLAR-14 to PILLAR-16.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Are the terms marked Design right? Default: yes. | PILLAR-4, PILLAR-6 | User |
| Does guard 1 also cover the runtime part? Default: yes (PILLAR-17). | PILLAR-17 | User |
| The folder names and the place of each module: see [the milestone](../../milestones/pillars-move.md). | PILLAR-1, PILLAR-13 | User |
| The root holds models that no group of their pillar holds (ADR 0048 rule 3): Machine setup, and Screen and input but `look`'s `fonts` and `picker`. Default: the root keeps them; PILLAR-4 means each model of the pillar. | PILLAR-4 | User |
| The guards count `screen`, `machine` and `media` as pillars and do not read `seams`. Default: yes. | PILLAR-1 | User |
