---
status: "draft"
revision: "1"
date: "2026-12-03"
parent: "panes.md"
prev: "key-hints.md"
next: "links.md"
level: "the tabs of the note pane: what a tab holds, when a tab opens and closes, the tabs of each agent session"
note: "Draft from the request of the user on 2026-12-03 in chat: document tabs in the main view; a link opens its document in a tab; tabs belong to one agent session; a repeated open shows the tab that is open; a tab of a file outside the repository has a danger color, a new color of the theme. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document."
---

# Tabs of the note pane

Parent: [Panes and layouts](panes.md). Next: [Links](links.md). The decision is
[ADR 0031](../../architecture/decisions/0031-tabs-of-a-session-and-links-found-on-demand.md).

The note pane shows one document at a time and keeps a row of *tabs* at its top: one tab for
each document that the user opened from a [link](links.md). A tab holds the path of its document
and the place in it: the first row on the screen and the cursor.

**Open.** A link opens its document in a new tab right of the active tab, or makes the tab that
shows it active. The file tree, find and the notes list change the document of the active tab.

**Tab row.** The row shows the file name of each tab, the active tab on the accent color, and a tab
of a file outside the repository in the *danger* color (TABS-5, TABS-6, TABS-12). A click on a tab
makes it active.

**Keys.** `alt-.` and `alt-,` (the actions `global.next_tab` and `global.prev_tab`) show the next
and the previous tab, in read mode and in write mode. `alt-w` (`global.close_tab`) closes the active
tab, but not the last one.

**Sessions.** Each agent session (`F6` to `F10`) has its own tabs, in the version of its checkout.
The active tab is the last document of the session
([Last document of a session](../files/files-session-doc.md)); zendo keeps the tabs as it keeps
that document.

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
| TABS-4 | Event      | When the user opens a document from the file tree, find or the notes list, the system shall show it in the active tab. | Design |
| TABS-5 | State      | While the active agent session has two or more tabs, or one tab of a file outside, the system shall show a row of tabs at the top of the note pane, with the file name of each tab and the active tab on the accent color. | User, 2026-12-03 |
| TABS-6 | Ubiquitous | The system shall show a tab of a file outside the checkout of the session and outside the notes folder in the danger color of the theme. | User, 2026-12-03 |
| TABS-7 | Ubiquitous | The system shall define a danger color in each theme. | User, 2026-12-03 |
| TABS-8 | Event      | When the user runs the action `global.next_tab` or `global.prev_tab`, or clicks a tab, the system shall make that tab active and show its document at its place. | User, 2026-12-03 |
| TABS-9 | Event      | When the user runs the action `global.close_tab`, the system shall close the active tab and make its neighbour active, unless it is the last tab of the session. | Design |
| TABS-10 | Ubiquitous | The system shall give the actions `global.next_tab`, `global.prev_tab` and `global.close_tab` default keys with a modifier. | User, 2026-12-03 |
| TABS-11 | Event      | When the active tab changes in write mode, the system shall save the document of the tab that the user leaves. | Design; FAIL-2 |
| TABS-12 | State      | While the tabs do not fit the width of the pane, the system shall show the tabs around the active tab and a mark at each end that has more tabs. | Design |
| TABS-13 | Ubiquitous | The system shall keep the tabs of each agent session, with their places, in the local state of the repository, so that they stay after zendo quits. | Design; FILES-52 |
| TABS-14 | Event      | When the user renames or moves a file in zendo, the system shall change the path of each tab that had the file. | Design; FILES-53 |
| TABS-15 | Unwanted   | If the save of TABS-11 fails, then the system shall keep the active tab and the text in write mode, and say that the document is not saved. | Design; FAIL-2 |

Tests that verify detailed requirements, in `tests/doc_tabs.rs`: `the_keys_and_a_click_change_the_tabs`
(TABS-4, TABS-8, TABS-9, TABS-10), `a_link_opens_a_tab_and_a_second_open_shows_it` (TABS-5),
`a_tab_outside_the_repository_has_the_danger_color` (TABS-6), `a_change_of_the_tab_saves_the_document`
(TABS-11), `a_failed_save_keeps_the_tab` and `an_empty_new_note_does_not_hold_the_tab` (TABS-15), `a_click_on_the_help_changes_no_tab` (TABS-8), `the_tabs_stay_after_a_restart` (TABS-13); in `src/ui/theme_tests.rs`:
`each_theme_has_a_danger_color_of_its_own` (TABS-7); in `src/ui/tab_row_tests.rs`:
`the_tabs_around_the_active_one_show_when_they_do_not_fit` (TABS-12); in
`src/setup/doc_tabs_tests.rs`: `a_rename_changes_each_tab_of_the_file` (TABS-14).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Is a limit of the number of tabs needed? Default: no limit. | TABS-1 | User |
