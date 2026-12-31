---
status: "approved"
revision: "1"
date: "2026-12-27"
approved: "2026-12-30"
parent: "panes.md"
prev: "tabs.md"
next: "tab-row.md"
level: "the life of a tab of the note pane: when it opens and closes, how it keeps write mode, how it follows a rename and a delete in zendo, and what it says when its file is gone"
note: "Split from tabs.md, revision 4, on 2026-12-27 (issue #85, ADR 0054) to keep each document within two pages. TABS-9 and TABS-20 move here unchanged (approved by the user on 2026-12-03). New and changed rows from the behavior that the user approved for #85 on 2026-12-27: TABS-11, TABS-14, TABS-17, TABS-19 change; TABS-26 to TABS-28 and TABS-30 to TABS-33 are new. Defaults of the design: the last tab of a workspace stays after a delete and says that its file is not there (TABS-33); with 11 other tabs whose text is not saved, a 13th tab opens and the workspace has 13 tabs until a save completes (TABS-17); a file that comes back to the path of its tab shows again (TABS-26). The requirement rows are the texts that the user accepted on 2026-12-27 (relayed: \"85 ok\"); the prose around them was shortened to keep the document within two pages. The user approved the whole text on 2026-12-30."
---

# The life of a tab

Parent: [Panes and layouts](panes.md). Before: [Tabs of the note pane](tabs.md). Next:
[The tab row](tab-row.md).

A [tab](tabs.md) opens when the user opens a document that no tab of the workspace holds; a move of
the cursor of the file tree opens none (TABS-28). Over 12 tabs, the tab unused the longest closes,
never the active tab and never a tab whose text is not saved (TABS-17). A tab keeps write mode: a
change of the tab saves the text (TABS-11), and a tab that comes back looks for a change from
outside before it takes a key (TABS-30).

**The file of a tab.** A rename or move in zendo changes the path of the tab of the file in each
workspace in one step (TABS-14). A delete in zendo, also of a folder, closes the tab of each deleted
file in each workspace (TABS-33). A file renamed, moved or deleted outside zendo keeps its tab on
the old path, which says that the file is not there (TABS-26).

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| TABS-9 | Event      | When the user runs the action `global.close_tab`, the system shall close the active tab and make its neighbour active, unless it is the last tab of the session. | Design |
| TABS-11 | Event     | When the active tab changes, also by a choice of another workspace, while the tab that the user leaves is in write mode, the system shall save its document and keep the tab in write mode. | Design; FAIL-2; User, 2026-12-27 |
| TABS-14 | Event     | When the user renames or moves a file in zendo, the system shall change the path of the tab of the file in each workspace in the same step in which the file tree shows the new path, and keep the state of the tab (TABS-25). | User, 2026-12-27 |
| TABS-17 | Event     | When an open makes a thirteenth tab in a workspace, the system shall close the tab that was active the longest time ago, other than the active tab and a tab whose text is not saved. | User, 2026-12-27 |
| TABS-19 | Unwanted  | If the document of a tab does not exist in the checkout of its workspace, then the system shall keep the tab on its path and, while the tab is active, show the note of FILES-40. | User, 2026-12-27; FILES-40 |
| TABS-20 | Event     | When the user clicks the `×` of a tab, the system shall close that tab, unless it is the last tab of the session, and keep the document on the screen when the tab is not active. | User, 2026-12-03 |
| TABS-26 | Unwanted  | If the file of a tab is renamed, moved or deleted outside zendo, then the system shall keep the tab on its path and, while the tab is active, show in the note pane that the file is not there. | User, 2026-12-27 |
| TABS-27 | State     | While the note pane waits for the files of a chosen workspace to load, the system shall open each document that the user opens in the tabs of the chosen workspace. | Design; issue #85 |
| TABS-28 | Event     | When the user moves the cursor of the file tree, the system shall open no tab and keep the document of the active tab. | User, 2026-12-27 |
| TABS-30 | Event     | When a tab in write mode becomes active, the system shall look at its file for a change from outside (UNDO-15) before it takes a key of the user. | Design; UNDO-13 |
| TABS-31 | Event     | When a tab in write mode closes, the system shall leave write mode as `esc` does: save the text, and add a missing title or front matter (NOTE-22, NOTE-23). | Design |
| TABS-32 | Unwanted  | If a rename or move in zendo gives a file the path of a tab that says that its file is not there, then the system shall close that tab and keep the tab of the moved file; if that tab has text that is not saved, then the system shall refuse the move and say why. | Design; TABS-29 |
| TABS-33 | Event     | When the user deletes a file or a folder in zendo, the system shall close the tab of each deleted file in each workspace; where that tab is the last tab of a workspace, the system shall keep the tab and show that the file is not there. | User, 2026-12-27; Design (the last tab, TABS-9) |

Tests that verify these requirements are in `tests/tree_worktrees/doc_tabs.rs`,
`tests/ui_panes/tab_waits.rs`, `tests/editor/agent_work.rs`,
`crates/zendo-core/src/core/app/note_tabs_tests.rs` and
`crates/zendo-core/src/core/docs/editing/tabs_tests.rs`; each test names its requirements. Among
them:

- `a_file_gone_outside_keeps_its_tab` (TABS-26);
- `a_delete_in_zendo_closes_the_tab_in_each_workspace` (TABS-33);
- `a_rename_in_zendo_changes_the_path_of_its_tab`, `a_rename_changes_the_tab_in_one_step` (TABS-14);
- `at_most_twelve_tabs_open`, `a_tab_with_unsaved_text_stays_over_twelve_tabs` (TABS-17);
- `a_tab_of_a_document_missing_in_the_session_stays` (TABS-19);
- `an_open_during_a_workspace_switch_stays` (TABS-27);
- `a_tab_in_write_mode_sees_a_change_from_outside` (TABS-11, TABS-30);
- `closing_a_tab_in_write_mode_leaves_write_mode` (TABS-31);
- `a_move_onto_a_gone_file_keeps_one_tab`, `a_move_onto_a_tab_with_unsaved_text_is_refused`
  (TABS-32);
- `the_tabs_stay_after_a_restart` (TABS-13).
