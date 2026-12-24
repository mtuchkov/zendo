---
status: "draft"
date: "2026-12-23"
version: "0.165.118"
parent: "structural-refactor.md"
spec: "../zendo/internals/pillars.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "Steps 2 and 3 of issue #363 (decision D1 of the plan of real boundaries, 2026-12-23, stops the rest), from ADR 0045, which the user approved on 2026-12-16, and the component tree of tests/app-graph.md of 2026-12-22. Auto-approved for the final review of the user (2026-12-22). The version is the one of the branch that adds the document; it changes to the version of main when the milestone completes."
---

# Milestone: the moves into the pillars

Parent: [the structural refactor](structural-refactor.md).

This is the plan of the moves of issue #363 as of 2026-12-22: the place of each module of
`crates/zendo-core/src/core` and `crates/zendo-runtime/src/runtime` today, by the rules of [the pillars](../zendo/internals/pillars.md).
When the plan and the folders differ, the folders win. The last move of #363 deletes the plan of
the moves from this document, because no list names the pillar of a module (ADR 0045).

## Scope

In scope: the folders of the pillars and of the platform, after the approval of the user of the
shown diff of `project-structure.toml`; pure moves, one pull request for each pillar; the written
guards (step 3 of #363); D1 (2026-12-23) drops the charters and their skill.

Out of scope: the workspace of #191, which cuts the crates by layer after this milestone.

## Temporary behavior

- A module stays in its folder of today until the move of its pillar. PILLAR-1 holds after the
  last move.
- No move raises a number of `tests/graph-baseline.toml`.
- The key `graph_platform_to_pillar` does not rise.

## The plan of the moves

A module is a `mod` of `crates/zendo-core/src/core/mod.rs` or of `crates/zendo-runtime/src/runtime/mod.rs`; its files and its children go
with it. The core has 56 modules, the runtime 62.

### The core

| Place | Modules | Why |
| ----- | ------- | --- |
| Agent (15) | `agent` (the group), `board_link`, `chat_input`, `hold`, `images`, `jobs`, `link`, `meta`, `names`, `recaps`, `reviews`, `side_chats`, `terms_io`, `titles`, `transcript` | The agent group and its children. |
| Documents (13) | `docs` (the group), `base_pick`, `conflicts`, `editor`, `find`, `large`, `library`, `link_open`, `logs`, `tabs`, `tree`, `work`, `writes` | The docs group and its children; the base window of the file tree; the links of the note. |
| Code navigation (3) | `codenav` (the group), `lsp`, `nav` | The code group and its children. |
| Screen and input (11) | `copies`, `help`, `key_seq`, `look` (the group), `fonts`, `picker`, `pointer`, `rekey`, `side`, `status`, `tips` | The clipboard, the keys, the mouse, the side panels, the status bar, the theme and its fonts. |
| Machine setup (4) | `codex_trust`, `syntax_ask`, `version`, `watch_limit` | The questions about the machine: the trust of the hooks, the syntaxes, a newer zendo, the limit of the watches. |
| Media (3) | `sound` (the group), `attention`, `music` | The sound group: the bell and the music. |
| Root (2) | `app`, `ui` | The common parent of the pillars and its view. |
| Shared (1) | `shared` | Plain types. |
| Placed (4) | `leaving`, `ending` in `app`; `agent_log`, `background` in Agent | The quit. |

### The runtime

| Place | Modules | Why |
| ----- | ------- | --- |
| Agent (4) | `agent_gate`, `board_worker`, `perform_board`, `perform_forks` | The commands of the agent, of the board and of the forks. |
| Documents (13) | `find`, `large_save`, `link_resolve`, `perform_backup`, `perform_docs`, `perform_files`, `perform_link`, `perform_view`, `range_read`, `range_scan`, `tab_whose`, `tree_git_base`, `tree_git_read` | The commands of the documents, of find, of the links, of the tabs and of the base window. |
| Code navigation (2) | `lsp_client`, `lsp_servers` | The language servers. |
| Screen and input (3) | `copy_worker`, `perform_fonts`, `pointer` | The clipboard, the font list, the mouse. |
| Machine setup (3) | `perform_settings`, `syntax_watch`, `uncovered` | The settings of the run and the syntaxes. |
| Media (2) | `music`, `perform_music` | The music. |
| Platform: engine (12) | `abort`, `budget`, `clock`, `executor`, `exit`, `exit_words`, `lane`, `perform`, `services`, `sink`, `sources`, `sources_polled` | ADR 0045; `perform` only gives each command to its handler. |
| Platform: terminal (4) | `digest`, `frames`, `terminal`, `tty` | ADR 0045; `digest` holds the times of the frames. |
| Platform: test driver (3) | `driver`, `driver_msgs`, `driver_screen` | ADR 0045. |
| Platform: file layer (16) | `block_sum`, `disk_look`, `folder_watch`, `given_paths`, `line_scan`, `placed`, `syntax_load`, `tree_git`, `tree_git_submodule`, `tree_walk`, `tree_watch`, `tree_watch_hooks`, `tree_watcher`, `tree_watching`, `write_locked`, `writer` | ADR 0045: the watches, git, the reads and writes, the digests and the scans; `syntax_load` reads the syntaxes for several pillars. |

`large_save`, `range_read` and `range_scan` read and write files, but they name the types of
`large`, so they are handlers of Documents (ADR 0045).

Today these modules of the platform name a pillar: `executor`, `exit`, `exit_words`, `lane`,
`perform`, `services`, `sink`, `sources`, `sources_polled`, `syntax_load`, `terminal`, the three
modules of the test driver, `tree_watch`, `tree_watching` and `writer`. The move of each pillar
takes its names out of them.

## Acceptance

The milestone is accepted when these acceptance tests of the specification pass:
`each_module_lives_in_one_place` (not written yet) and `the_graph_keeps_the_pillars`;
`a_pillar_shows_only_its_interface` moves to step S6 (D1).

## Open items

| Open item | Affected | Needed from |
| --------- | -------- | ----------- |
| The folder names: `docs` (the user, 2026-12-22), `agent`, `codenav`, `screen`, `machine` and `media`. Decided: yes, auto-approved for the final review of the user. | PILLAR-1 | User, with the diff of `project-structure.toml` |
| Where does the quit go: the `leaving` group, `ending`, `background` (the background processes of the chat) and `agent_log` (the log of the agent)? Decided (auto-approved for the final review of the user): the root folder `app` for `leaving` and `ending`, and Agent for `background` and `agent_log`. | PILLAR-1, PILLAR-13 | User |
| A component whose parent is the root today, such as `base_pick`, `copies` or `status`: does it become a child of a group in its pillar, so that the root holds one model for each pillar? Decided: no; it moves into the folder of its pillar and the root keeps holding its model, because ADR 0048 (rule 3) adds no group only for the rules. Auto-approved for the final review of the user. | PILLAR-4 | User |
| The views of `ui` and the parts of `app` that serve one pillar: do they move into that pillar? Decided in the move of Media (auto-approved for the final review of the user): a part or a view that takes only the model of one pillar moves with it; a part of `app` that takes the `App`, such as `app::sound`, stays in the root, because it would name its parent (COMP-2). | PILLAR-1, PILLAR-7 | User |
| A handler that does the commands of more than one pillar: `perform_docs`, `perform_settings`, `perform_forks`. Default: it splits by owner in the moves, and stays in the listed pillar until then. | PILLAR-12 | User |
| A helper that names no pillar and that one pillar calls: `uncovered` (only `perform_settings`), `block_sum` (only the handlers of `large`). Default: `uncovered` goes with its caller; `block_sum` is a digest, so it stays in the file layer. | PILLAR-12 | User |
| The test driver names the messages of every pillar (`driver_msgs`). Default: the pillars give it their test messages. | ADR 0045 | User |
