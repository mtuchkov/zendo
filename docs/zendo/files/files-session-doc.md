---
status: "implemented"
revision: "4"
date: "2026-12-27"
approved: "2026-12-30"
parent: "files.md"
prev: "files-worktree-note.md"
next: "files-branch.md"
level: "the last document of each workspace: the document of its active tab, which zendo shows again in the state of the tab when the user goes back to the workspace and at start"
note: "Draft from the request of the user on 2026-11-17: remember the last opened document of a session and open it when the user switches back. The user approved FILES-50 to FILES-55 on 2026-11-17. Implemented in zendo 0.76.0. Revision 2: the user answered both open points with yes on 2026-11-17: FILES-54 (the place) and FILES-55 (the start), in zendo 0.77.0. Revision 3: the user chose on 2026-12-03 that the last document is the active tab, also when a preview of the tree filled it (TABS-4). Revision 4 (issue #85, ADR 0054; the user, 2026-12-27): the last document is the active tab of the workspace, and the tabs are its one record; the tab keeps its mode, so a return and a start show the state of the tab (FILES-54, FILES-55); FILES-52 and FILES-53 retire (TABS-13, TABS-14). Revision 4: the requirement rows are the texts that the user accepted on 2026-12-27 (relayed: \"85 ok\"); the prose around them was shortened to keep the document within two pages. The user approved the whole text on 2026-12-30."
---

# File tree: the last document of a session

Parent: [File tree](files.md). Before: [Document of the session](files-worktree-note.md).

Each workspace (`F5` to `F10`, an agent session in the other documents) has a *last document*: the
document of its active [tab](../panes/tabs.md). zendo keeps it as its path without the worktree, as
the open document ([Document of the session](files-worktree-note.md)).

**Going back.** When the user chooses a workspace, the note pane shows the document of its active
tab, in the version of the checkout of the workspace, in the state of the tab: its mode, the same
first row on the screen, the same cursor and the same selection. Where the workspace has no tab,
the open document opens in its first tab, as FILES-39 says.

**Start.** zendo starts on the active tab of the active workspace, in the state of the tab. Where
there is none, zendo starts on the newest note, as before.

**Why the mode stays.** On 2026-11-17 the last document was a record of its own that held only a
place, and one editor served all workspaces, so a return showed read mode. Now the last document is
the active tab, and the tab keeps its mode (the user, 2026-12-27).

**What counts.** The last document is the document of the active [tab](../panes/tabs.md) of the
workspace. The float and a session on the full screen do not change it.

**Kept.** zendo keeps the tabs of each workspace with their state in `.zendo/db.json`, with the
active workspace (CLAUDE-5, TABS-13), so they stay after zendo quits. A place is in rows of the
screen: after a change of the width of the column it is near the old place, not on it.

## Architecturally significant requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| FILES-50 | Event   | When the user chooses a workspace, the system shall show in the note pane the document of the active tab of that workspace (TABS-3), in the version of the checkout of that workspace. | User, 2026-11-17; User, 2026-12-27 |

### Acceptance tests

The tests are in `tests/tree_worktrees/worktree.rs`.

**`a_session_opens_its_last_document_again`** (verifies FILES-50, FILES-51)

- Given a repository whose worktrees `.worktrees/1` and `.worktrees/2` both have `a.md` and `b.md`.
- When the user opens `a.md` in agent session 1, `b.md` in session 2, and then chooses session 1,
  session 2, session 3, and session 1 after `.worktrees/1/a.md` is deleted.
- Then the note pane shows `.worktrees/1/a.md`, then `.worktrees/2/b.md`, then `b.md` of the main
  checkout, then the tab `a.md` of session 1 with the note of FILES-40.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ---------------- |
| FILES-51 | Unwanted   | If the chosen workspace has no tab, then the system shall open in a first tab of that workspace the version of the open document in its checkout (FILES-39). | User, 2026-12-27 |
| FILES-54 | Event      | When the system shows the active tab of a workspace again, the system shall show its document in the state of the tab: its mode, its place, its cursor and its selection (TABS-25). | User, 2026-11-17; User, 2026-12-27 |
| FILES-55 | Event      | When zendo starts and the active workspace has a tab, the system shall open the document of its active tab in the state of the tab (FILES-54) in place of the newest note. | User, 2026-11-17; User, 2026-12-27 |

Retired in revision 4: FILES-52 (keep the last document in the local state), as TABS-13 keeps the tabs and the last document is the active tab.
Retired in revision 4: FILES-53 (a rename changes the last document), as TABS-14 changes the path of the tab (ADR 0054).

Tests that verify detailed requirements, in `tests/tree_worktrees/worktree.rs`:
`a_session_opens_its_last_document_again` (FILES-51),
`the_last_document_of_a_session_stays_after_a_restart` (TABS-13),
`the_last_document_of_a_session_follows_a_rename` (TABS-14),
`a_session_goes_back_to_the_place_in_its_last_document` (FILES-54), and
`zendo_starts_on_the_last_document_of_the_active_session` (TABS-13, FILES-55).
