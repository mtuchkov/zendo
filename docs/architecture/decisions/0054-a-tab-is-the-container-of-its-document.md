---
status: "approved"
date: "2026-12-27"
approved: "2026-12-27"
note: "From issue #85 and the investigation of 2026-12-27 on origin/main 31d3ae727: the tab row named one file while the note pane showed another. The user approved the behavior of the tabs on 2026-12-27 and decided the same day: the container of a document holds all the state of its view, the tab is only its label; the tab keeps write mode; a file has one container and one tab in a workspace; each workspace is a drawer of its own, and a delete in zendo closes the tab of the file in each workspace. Workspaces are issue #462. This record replaces the part of ADR 0031 that says that each tick writes the document of the note pane into the active tab; the rest of ADR 0031 stays. The numbers 0052 and 0053 are taken by pull requests #126 and #453. On 2026-12-27 the user decided that undo is kept for each workspace and file (relayed: \"85 - per file/tree / per workspace\"), and accepted this record with the requirements of step 2 (relayed: \"85 ok\"). The undo lists of each workspace come with the pull request of the undo of #80, which changes UNDO-4. The user confirmed the approval on 2026-12-30. The same day the user approved one change of the Decision: the tabs ask for the files of all tabs of a workspace after a new tab opens, and keep no answer; and that the text follows the code on who owns the text whose save waits and the fact whether the file is there."
sources:
  - "The user, 2026-12-27: each tab has its own file, cursor, place and selection; the screen shows the active tab; a rename in zendo changes the path in one step; a new file from anywhere opens in a new tab; moving the cursor in the tree makes no tabs; a file that is already open: go to its tab; more than 12 tabs in a workspace: the one unused the longest closes, not the active one and not an unsaved one; a file renamed or deleted outside zendo: the tab stays on the old path and says that the file is not there."
  - "The user, 2026-12-27: the pane where the document is open is the container, as a folder in a filing drawer; the tab is the label that sticks out of the folder; everything in the folder is in that one folder; keep the edit mode in the tab; one folder cannot have two labels; each workspace is its own drawer; a delete is a message to each workspace, which decides for its own tabs.; the back and forward history belongs to the workspace."
  - "0031-tabs-of-a-session-and-links-found-on-demand.md"
  - "0045-pillars-over-a-shared-platform.md"
  - "0048-opaque-modules-and-decisions-with-their-data.md"
  - "../../zendo/panes/tabs.md (TABS-1 to TABS-29)"
  - "../../zendo/panes/tab-lifecycle.md (TABS-9 to TABS-33)"
  - "../../zendo/panes/text-input/undo-documents.md (UNDO-4, UNDO-6, UNDO-11 to UNDO-15)"
  - "../../zendo/files/files-session-doc.md (FILES-50 to FILES-55)"
  - "../../zendo/internals/components.md (COMP-1 to COMP-7, TICKET-1)"
---

# 0054 A tab is the container of its document

## Context

Since ADR 0031 the note pane has one open document and one editor, with its cursor, selection and
mode, shared by all tabs and workspaces. After each key and tick the app copies the open document
into the active tab. The copy has gates (a document that still opens, a float, a workspace switch, a
document with no text in memory), and each can leave the tab on the old name. Three tests fail on
`main`: a large file and an unreadable file keep the name of the file before them; a file opened
during a workspace switch is lost. A fallback to the newest note, a rename in two messages and a
second record of the last document (FILES-50) change the pane too. The tab follows the screen, and
the state of the view lives beside the tab.

## Options

| Option | Benefit | Cost |
| ------ | ------- | ---- |
| A. Keep the copy, fix each gate | Ten lines | The next gate or opener breaks it again. |
| B. A preview tab that an open from the tree replaces | Fewer tabs | A second kind of tab, the same copy; the user chose none. |
| C. A live editor for each tab | Instant tab change | Memory and layout for up to 60 tabs (BUDGET-1). |
| D. The tab is the container of its document | One record; the row and the pane agree | A rework of the open path and of the editor state. |

## Decision

Option D.

- **The container holds the view.** A tab is one record: the container of one document and its label
  in the tab row. The container holds all the *state* of the view: the path, the place, the cursor,
  the selection, and read or write mode (TABS-24, TABS-25). The writes own the text whose save
  waits, and the library knows whether the file is there: the docs group gives the tabs these facts.
  A later state of the view, such as a find inside the document, goes there too. A *cache*, rebuilt
  from the state and the file (layout, text read from the file, windows of a large file), is no
  state.
- **An exception names its owner and its reason.** The navigation history belongs to the workspace,
  as it goes through all documents; no workspace shares it (HIST-1). Undo belongs to the workspace
  and the file: each workspace keeps one undo list for each file and one for its file tree. A list
  outlives the tab, its close and a restart (UNDO-4, UNDO-11). An edit that another workspace saves
  into the same file is a change from outside for this list, and zendo asks before it undoes over it
  (UNDO-6, UNDO-12). A hover and a waiting request end with the tab (NAV-7, NAV-14).
- **One label, one container, one file.** In a workspace a file has at most one tab (TABS-29). The
  key of a tab is the path in the checkout of the workspace, or the absolute path outside it, with
  `.` and `..` resolved in the core with no IO (CORE-1). After a new tab
  opens, the runtime tells which file each tab of the workspace holds, all of one look, also through
  a symbolic link or another case of letters, and the tabs close a second tab of a file. They keep
  no answer: a disk can give the inode of a gone file to a new one.
- **One open, one direction.** Every opener sends one message: open this path, at this line if it
  has one. The tabs of the workspace decide (TABS-1, TABS-2, TABS-17); no opener writes into a tab.
  The open document of the library is the path of the active tab, given in the messages of the docs
  group (COMP-7). The copy into the tab and its gates go.
- **The editor is a cache of the active tab,** keyed by its identity; an answer for a tab that is
  not active is dropped (COMP-6, TICKET-1).
- **A file event is a message to each workspace.** A rename or move in zendo is one message, applied
  to the tree, the library and the tab of the file in each workspace in one `update` (TABS-14). A
  delete in zendo, also of a folder, is one message to each workspace, which closes its own tabs of
  the deleted files (TABS-33). A file gone outside zendo keeps its tab, which says so (TABS-19,
  TABS-26); the fallback to the newest note goes.
- **One record of the last document:** the active tab of the workspace, in its state, also in write
  mode (FILES-54, FILES-55).

This replaces the sentence of ADR 0031 "A tab is a container: each tick writes the document of the
note pane into the active tab ... (TABS-4)". The rest of ADR 0031 stays.

## The tabs of a workspace as one part

Each workspace is a drawer of its own. Its tabs are one component with its own model, messages and
`update` (COMP-1): the order and the containers. It reads no state of another workspace or of the
library, gets each input as its own message, and gives each effect as an out-message or a command.
The docs group holds one part for each workspace and routes by workspace. When #462 gives each
workspace all its state, the workspace takes over this part as a child with no change of its model
or messages; only the routing parent changes.

## Consequences

- The tab row and the note pane cannot disagree; the limit of 12 bounds the row.
- A tab change saves a tab in write mode (TABS-11); a tab that comes back looks for a change from
  outside (TABS-30). A save in one workspace is a change from outside for the tab of the file in
  another (UNDO-13).
- `.zendo/db.json` keeps the tabs of each workspace with their state; the record of the last
  document goes. TABS-4, TABS-16, FILES-52 and FILES-53 retire; NAV-23 changes.

## Order of work

All in pull request #452, which closes #85, a commit for each step with green tests: the name gate
for large and unreadable files; these documents; the tabs of a workspace as one component with one
open message and one tab for each file; the state of the view in the container, with the editor as
its cache; rename and delete as messages to each workspace; the last document merged into the tabs.
Verification: the acceptance tests of `tabs.md`, `tab-lifecycle.md` and `files-session-doc.md`.
