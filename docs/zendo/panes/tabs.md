---
status: "draft"
revision: "4"
date: "2026-12-27"
parent: "panes.md"
prev: "side-panels.md"
next: "tab-lifecycle.md"
level: "the tabs of the note pane: a tab is the container of one document with the state of its view, one tab for each file, the tab row, the tabs of each workspace"
note: "From the request of the user on 2026-12-03 in chat: document tabs in the main view; a link opens its document in a tab; tabs belong to one agent session; a repeated open shows the tab that is open; a tab of a file outside the repository has a danger color, a new color of the theme. Approved by the user on 2026-12-03. Implemented in zendo 0.138.3. Revision 2 (request of the user on 2026-12-03): a tab is a container: the active tab holds what the note pane shows, also a preview of the tree, and the tab row shows also one tab (TABS-4, TABS-5); at most 12 tabs (TABS-17); the marks of the tab row are buttons (TABS-18). Revision 2 also: a `×` closes a tab (TABS-20), and the inactive tabs have the color of the inactive buttons of the agent sessions (TABS-5). Revision 3 (request of the user on 2026-12-10 in chat): the colors of a tab move to tab-colors.md, with a file of another checkout in red (TABS-21, issue #150) and the new foreign color (TABS-22, TABS-23). The user approved revision 3 on 2026-12-10 in chat. The user approved this document on 2026-12-11 in chat. Revision 4 (issue #85, ADR 0054; the user, 2026-12-27): a tab is the container of one document with all the state of its view, and the tab row shows its label (TABS-24, TABS-25); each open of a document that no tab holds opens a tab (TABS-1); a file has one tab in a workspace (TABS-29); a workspace is what `F5` to `F10` switch between; TABS-4 and TABS-16 retire; how a tab opens, closes and follows its file moves to tab-lifecycle.md. Revision 4 is a draft: The requirement rows are the texts that the user accepted on 2026-12-27 (relayed: \"85 ok\"); the prose around them was shortened to keep the document within two pages and waits for the review of the user. The split of the tab row into tab-row.md waits for that review too."
---

# Tabs of the note pane

Parent: [Panes and layouts](panes.md). Next: [The life of a tab](tab-lifecycle.md). The decisions are
[ADR 0031](../../architecture/decisions/0031-tabs-of-a-session-and-links-found-on-demand.md) and
[ADR 0054](../../architecture/decisions/0054-a-tab-is-the-container-of-its-document.md).

The note pane keeps a row of *tabs* at its top ([The tab row](tab-row.md)). A tab is the container
of one document with all the state of its view: its path, its place, its cursor, its selection and
its mode (TABS-24, TABS-25). A file has one tab in a workspace (TABS-29). The note pane shows the
document of the active tab. A document that no tab holds opens in a new tab (TABS-1); a document
that has a tab shows its tab (TABS-2). The back and forward history and undo belong to the
workspace, not to the tab (HIST-1, UNDO-4). How a tab opens, closes and follows its file is in
[The life of a tab](tab-lifecycle.md).

**Workspaces.** A *workspace* is what `F5` to `F10` switch between; other documents call it an
agent session. Each workspace is a drawer of its own, with its own tabs in the version of its
checkout, and comes back to its active tab
([Last document of a session](../files/files-session-doc.md)). One file can have a tab in two workspaces; a delete in zendo closes it in each (TABS-33).

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| TABS-1 | Event   | When the user opens a document that no tab of the active workspace holds, from the file tree, also from its preview, from find, from the notes list, from a link, from a step of the transcript, from the navigation history (HIST-3), or as a new file, the system shall open the document in a new tab right of the active tab and make the new tab active. | User, 2026-12-03; User, 2026-12-27 |
| TABS-2 | Event   | When the user opens a document that has a tab in the active workspace, the system shall make its tab active in the state of TABS-25, put the cursor on the line that the open names, if it names one, and open no new tab. | User, 2026-12-03; User, 2026-12-27 |
| TABS-3 | Event   | When the user chooses an agent session, the system shall show the tabs of that session and make its last active tab active. | User, 2026-12-03 |
| TABS-24 | Ubiquitous | The system shall keep each tab on the path that it opened with, until a rename in zendo changes it (TABS-14), show in the note pane only the document of the active tab, and show the name of that path in the tab row, also for a large document and for a document that cannot be read. | User, 2026-12-27 |
| TABS-25 | Ubiquitous | The system shall keep in each tab the state of the view of its document: the place, the cursor, the selection, read or write mode, and the text whose save waits, and show the document in that state when the tab becomes active. | User, 2026-12-27 |
| TABS-29 | Ubiquitous | The system shall hold each file in at most one tab of a workspace, and shall count two paths as one file when they name the same file: relative or absolute, with `.` or `..`, through a symbolic link, or in another case of letters on a file system that ignores case. | User, 2026-12-27 |

### Acceptance tests

The tests are in `tests/tree_worktrees/doc_tabs.rs`, with the mock agent.

**`a_link_opens_a_tab_and_a_second_open_shows_it`** (verifies TABS-1, TABS-2)

- Given a repository with `a.md`, which links to `b.md`, in a terminal of 120 × 30.
- When the user opens `a.md`, ctrl-clicks the link, makes `a.md` active again and ctrl-clicks the
  link again.
- Then the tab row shows `a.md` and `b.md`, `b.md` is active, and there are two tabs.

**`each_session_has_its_own_tabs`** (verifies TABS-3)

- Given a repository whose worktree `.worktrees/1` has `a.md` and `b.md`.
- When the user opens two tabs in agent session 1, chooses session 2, then session 1 again.
- Then session 2 shows one tab, and session 1 shows its two tabs with the same active tab.

**`every_open_of_a_new_document_opens_a_tab`** (verifies TABS-1, TABS-28)

- Given `a.md` open, and `b.md`, `c.md`, `d.md` and `e.md`.
- When the user moves the cursor of the tree over `b.md`, then opens `b.md` from the tree, `c.md`
  from find, `d.md` from the notes list and `e.md` by a link.
- Then the tab row shows five tabs in that order, `e.md` active.

**`a_tab_names_the_document_on_the_screen`** (verifies TABS-24)

- Given `small.md` open, a large file and a file that cannot be read.
- When the user opens each one.
- Then the tab row, the saved tabs and the note pane name the same file each time.

**`each_tab_keeps_the_state_of_its_view`** (verifies TABS-25)

- Given `a.md` in write mode with the cursor on line 5, and `b.md` in read mode with a selection.
- When the user changes the tab twice.
- Then `a.md` is in write mode at its place and cursor, and `b.md` in read mode with the same
  selection.

**`a_file_has_one_tab_whatever_its_path`** (verifies TABS-29)

- Given `docs/a.md`, a symbolic link `link.md` to it, and a link `./docs/../docs/a.md`.
- When the user opens `docs/a.md` from the tree, then the link, then `link.md`.
- Then the tab row shows one tab of `a.md`, active.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| TABS-13 | Ubiquitous | The system shall keep the tabs of each workspace, with their places, cursors, selections and modes, in the local state of the repository, so that they stay after zendo quits. | Design; FILES-52; User, 2026-12-27 |

Retired: TABS-15 (keep the tab when the save fails): a tab change saves in the background (User, 2026-12-03).
Retired in revision 4: TABS-4 and TABS-16, as a tab is the container of its document (TABS-1, TABS-24, TABS-25; ADR 0054).

Tests that verify detailed requirements are in `tests/tree_worktrees/doc_tabs.rs` and
`crates/zendo-core/src/core/docs/editing/tabs_tests.rs`; each test names its requirements.
