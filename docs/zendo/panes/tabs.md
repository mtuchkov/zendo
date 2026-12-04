---
status: "draft"
revision: "2"
date: "2026-12-03"
parent: "panes.md"
prev: "side-panels.md"
next: "links.md"
level: "the tabs of the note pane: what a tab holds, when a tab opens and closes, the tabs of each agent session"
note: "From the request of the user on 2026-12-03 in chat: document tabs in the main view; a link opens its document in a tab; tabs belong to one agent session; a repeated open shows the tab that is open; a tab of a file outside the repository has a danger color, a new color of the theme. Approved by the user on 2026-12-03. Implemented in zendo 0.138.3. Revision 2 (request of the user on 2026-12-03): a tab is a container: the active tab holds what the note pane shows, also a preview of the tree, and the tab row shows also one tab (TABS-4, TABS-5); at most 12 tabs (TABS-17); the marks of the tab row are buttons (TABS-18). Revision 2 also: a `×` closes a tab (TABS-20), and the inactive tabs have the color of the inactive buttons of the agent sessions (TABS-5). Revision 2 waits for the review of the user."
---

# Tabs of the note pane

Parent: [Panes and layouts](panes.md). Next: [Links](links.md). The decision is
[ADR 0031](../../architecture/decisions/0031-tabs-of-a-session-and-links-found-on-demand.md).

The note pane keeps a row of *tabs* at its top. A tab is a container: it holds a document and its
place, the first row on the screen and the cursor. The active tab holds what the note pane shows:
the file tree, also its preview, find and the notes list put their document into it (TABS-4). A link
opens a new tab, at most 12 (TABS-1, TABS-17).

**Tab row.** Each tab shows its file name and a close button `×`: the active tab on the accent
color, the others as the inactive buttons of the agent sessions, a file outside the repository on
the danger color. `‹` and `›` lead to hidden tabs. `alt-.` and `alt-,` show the next and the
previous tab, and `alt-w` closes the active one.

**Sessions.** Each agent session (`F6` to `F10`) has its own tabs, in the version of its checkout,
and comes back to its active tab ([Last document of a session](../files/files-session-doc.md)).

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| TABS-1 | Event   | When a link opens a document that no tab of the active agent session shows, the system shall open the document in a new tab right of the active tab and make the new tab active. | User, 2026-12-03 |
| TABS-2 | Event   | When a link opens a document that a tab of the active agent session shows, the system shall make that tab active and open no new tab. | User, 2026-12-03 |
| TABS-3 | Event   | When the user chooses an agent session, the system shall show the tabs of that session and make its last active tab active. | User, 2026-12-03 |

### Acceptance tests

The tests are in `tests/doc_tabs.rs`.

**`a_link_opens_a_tab_and_a_second_open_shows_it`** (mock agent; verifies TABS-1, TABS-2)

- Given a repository with `a.md`, which links to `b.md`, in a terminal of 120 × 30.
- When the user opens `a.md`, ctrl-clicks the link, makes `a.md` active again and ctrl-clicks the
  link again.
- Then the tab row shows `a.md` and `b.md`, `b.md` is active, and there are two tabs.

**`each_session_has_its_own_tabs`** (mock agent; verifies TABS-3)

- Given a repository whose worktree `.worktrees/1` has `a.md` and `b.md`.
- When the user opens two tabs in agent session 1, chooses session 2, then session 1 again.
- Then session 2 shows one tab, and session 1 shows its two tabs with the same active tab.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| TABS-4 | Event      | When the user opens a document from the file tree, also in its preview, from find or from the notes list, the system shall put it into the active tab, or make the tab that holds it active, and show its name in the tab row at once. | User, 2026-12-03 |
| TABS-5 | Ubiquitous | The system shall show a row of tabs at the top of the note pane, also with one tab, with the file name of each tab, the active tab on the accent color and the other tabs on the second accent, as the buttons of the agent sessions that the chat does not show. | User, 2026-12-03 |
| TABS-6 | Ubiquitous | The system shall show a tab of a file outside the checkout of the session and outside the notes folder in the danger color of the theme: as its background while the tab is active, as its ink while it is not. | User, 2026-12-03 |
| TABS-7 | Ubiquitous | The system shall define a danger color in each theme. | User, 2026-12-03 |
| TABS-8 | Event      | When the user runs the action `global.next_tab` or `global.prev_tab`, or clicks a tab, the system shall make that tab active and show its document at its place. | User, 2026-12-03 |
| TABS-9 | Event      | When the user runs the action `global.close_tab`, the system shall close the active tab and make its neighbour active, unless it is the last tab of the session. | Design |
| TABS-10 | Ubiquitous | The system shall give the actions `global.next_tab`, `global.prev_tab` and `global.close_tab` default keys with a modifier. | User, 2026-12-03 |
| TABS-11 | Event      | When the active tab changes in write mode, the system shall save the document of the tab that the user leaves. | Design; FAIL-2 |
| TABS-12 | State      | While the tabs do not fit the width of the pane, the system shall show the tabs around the active tab and a mark at each end that has more tabs. | Design |
| TABS-13 | Ubiquitous | The system shall keep the tabs of each agent session, with their places, in the local state of the repository, so that they stay after zendo quits. | Design; FILES-52 |
| TABS-14 | Event      | When the user renames or moves a file in zendo, the system shall change the path of each tab that had the file. | Design; FILES-53 |
| TABS-15 | Unwanted   | If the save of TABS-11 fails, then the system shall keep the active tab and the text in write mode, and say that the document is not saved. | Design; FAIL-2 |
| TABS-16 | Event      | When the active tab changes, the system shall keep the place of the tab that the user leaves, also the cursor of write mode, and show the new active tab at its own place. | User, 2026-12-03 |
| TABS-17 | Event      | When a link opens a thirteenth tab in an agent session, the system shall close the tab that was active the longest time ago, other than the active tab. | User, 2026-12-03 |
| TABS-18 | Event      | When the user clicks the mark `‹` or `›` at an end of the tab row, the system shall make the nearest hidden tab on that side active. | User, 2026-12-03 |
| TABS-19 | Unwanted   | If the document of the active tab is missing in the checkout of the session and the main checkout has it, then the system shall keep that tab and put the document on the screen into a tab of its own. | Design; FILES-51 |
| TABS-20 | Event      | When the user clicks the `×` of a tab, the system shall close that tab, unless it is the last tab of the session, and keep the document on the screen when the tab is not active. | User, 2026-12-03 |

Tests that verify detailed requirements are in `tests/doc_tabs.rs`, `tests/tab_waits.rs`, `src/core/ui/theme_tests.rs`,
`src/core/ui/tab_row_tests.rs` and `src/core/tabs_tests.rs`; each test names its requirements.
