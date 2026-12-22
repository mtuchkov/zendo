---
status: "draft"
revision: "1"
date: "2026-12-22"
parent: "pillars.md"
level: "the place of each module of src/core and src/runtime: a pillar, the platform, the root or shared"
note: "From ADR 0045, which the user approved on 2026-12-16, and the component tree of tests/app-graph.md of 2026-12-22 (#363, step 1). Auto-approved for the final review of the user (2026-12-22). The moves come after the approval of the folders (#363, step 2)."
---

# The placement of the modules

Parent: [Pillars over a shared platform](pillars.md).

A module is a `mod` of `src/core/mod.rs` or of `src/runtime/mod.rs`. Its files and its children go
with it. The core has 56 modules, the runtime 62. A component goes into the pillar of what the user
sees through it (PILLAR-11); a handler of the runtime goes into the pillar of the owner whose
commands it does, and a module that names no pillar and serves several goes into the platform
(PILLAR-12).

## The core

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
| Open (4) | `leaving` (the group), `agent_log`, `background`, `ending` | The quit: see the open points. |

## The runtime

| Place | Modules | Why |
| ----- | ------- | --- |
| Agent (4) | `agent_gate`, `board_worker`, `perform_board`, `perform_forks` | The commands of the agent, of the board and of the forks. |
| Documents (13) | `find`, `large_save`, `link_resolve`, `perform_backup`, `perform_docs`, `perform_files`, `perform_link`, `perform_view`, `range_read`, `range_scan`, `tab_whose`, `tree_git_base`, `tree_git_read` | The commands of the documents, of find, of the links, of the tabs and of the base window. |
| Code navigation (2) | `lsp_client`, `lsp_servers` | The language servers. |
| Screen and input (3) | `copy_worker`, `perform_fonts`, `pointer` | The clipboard, the font list, the mouse. |
| Machine setup (4) | `perform_settings`, `syntax_load`, `syntax_watch`, `uncovered` | The settings of the run and the syntaxes. |
| Media (2) | `music`, `perform_music` | The music. |
| Platform: engine (12) | `abort`, `budget`, `clock`, `executor`, `exit`, `exit_words`, `lane`, `perform`, `services`, `sink`, `sources`, `sources_polled` | ADR 0045; `perform` only gives each command to its handler. |
| Platform: terminal (4) | `digest`, `frames`, `terminal`, `tty` | ADR 0045; `digest` holds the times of the frames. |
| Platform: test driver (3) | `driver`, `driver_msgs`, `driver_screen` | ADR 0045. |
| Platform: file layer (15) | `block_sum`, `disk_look`, `folder_watch`, `given_paths`, `line_scan`, `placed`, `tree_git`, `tree_git_submodule`, `tree_walk`, `tree_watch`, `tree_watch_hooks`, `tree_watcher`, `tree_watching`, `write_locked`, `writer` | ADR 0045: the watches, git, the reads and writes, the digests and the scans. |

`large_save`, `range_read` and `range_scan` read and write files, but they name the types of
`large`, so they are handlers of Documents (PILLAR-5); `block_sum` and `line_scan` name no pillar
and stay in the file layer.

Today these modules of the platform name the types of a pillar: `executor`, `exit`, `lane`,
`perform`, `services`, `sink`, `sources`, `sources_polled`, `terminal`, the three modules of the
test driver, `tree_watch`, `tree_watching` and `writer`. The move of each pillar takes its names out
of them, so that the key of PILLAR-5 reaches 0.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Are the folder names `documents`, `agent`, `codenav`, `screen`, `machine` and `media` right? Default: yes. | PILLAR-1 | User, with the diff of `project-structure.toml` |
| Where does the quit go: the `leaving` group with `ending`, and its children `background` (the background processes of the chat) and `agent_log` (the log of the agent)? Default: they stay in place; the proposal is the root for `leaving` and `ending`, and Agent for `background` and `agent_log`. | PILLAR-1, PILLAR-13 | User |
| A component whose parent is the root today, such as `base_pick`, `copies` or `status`: does it become a child of a group in its pillar, so that the root holds one model for each pillar? Default: yes, in the move of its pillar. | PILLAR-4 | User |
| The views of `ui` and the parts of `app` that serve one pillar: do they move into that pillar? Default: yes, in the move of the pillar. | PILLAR-1, PILLAR-7 | User |
| A handler that does the commands of more than one pillar: `perform_docs` (Documents and Agent), `perform_settings` (Machine setup, Documents, Agent, Screen and input), `perform_forks` (Agent and Machine setup). Default: it splits by owner in the moves, and stays in the listed pillar until then. | PILLAR-12 | User |
| The test driver sends messages to the components of every pillar (`driver_msgs`). Does it stay in the platform with these names, or do the pillars give it their test messages? Default: the pillars give them. | PILLAR-5 | User |
