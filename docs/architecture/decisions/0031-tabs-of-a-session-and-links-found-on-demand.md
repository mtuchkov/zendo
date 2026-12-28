---
status: "draft"
date: "2026-12-03"
note: "From the request of the user on 2026-12-03 in chat: document tabs in the note pane and links that open in them. Approved by the user on 2026-12-03. Implemented in zendo 0.138.3. A change of 2026-12-03 (a tab is a container, at most 12 tabs) waits for the review of the user. ADR 0052 (draft, waits for the review of the user, 2026-12-27) proposes to replace the join of a row of the transcript with its neighbour rows by the line of the row from the marks of the word wrap."
sources:
  - "The user, 2026-12-03: tabs belong to one agent session; a ctrl-click opens a link, a plain click places the cursor; enter opens the link under the cursor, ctrl-enter in write mode; external URLs open through a program of the system; the most common line references count, a path only when its file is found."
  - "The user, 2026-12-03: the change goes on top of main and stays easy to merge into the branch of the TEA architecture."
  - "../../zendo/panes/tabs.md, ../../zendo/panes/links.md, ../../zendo/panes/jumps.md"
  - "The user, 2026-12-03: a link to a place inside the open document moves there, and a button at the left of the read view leads back."
  - "../../zendo/files/files-session-doc.md (FILES-50 to FILES-55)"
  - "ADR 0026, ADR 0028"
---

# 0031 Tabs of a session and links found on demand

## Context

The note pane shows one document. Each agent session keeps its *last document* with its place in
`.zendo/db.json` (FILES-52), and a tick follows the open document into it. The user wants tabs, and
links that open in them from the note and from the transcript.

Two facts of the code shape the design:

- The renderer of markdown drops the target of a link: only its text reaches the rows. The rows of
  the transcript are wrapped plain text (ADR 0026).
- The branch of the TEA architecture (ADR 0028) rewrites the app, the frozen rows of the
  transcript and the draw. A change of those parts on `main` makes a hard merge.

## Options

1. **Link spans at render.** The renderer records each link with its rows and columns, as the
   chips of the transcript do. A click looks up the span. Exact, but it changes the renderer, the
   frozen rows and the draw: the parts that the TEA branch rewrites. A path is a link only when its
   file exists, so the render would check the disk for each word that looks like a path.
2. **Links found on demand.** When the user opens a link, zendo takes the source text under the
   pointer or the cursor and finds the link in it: in the note, the source line (the cursor map
   gives it); in the transcript, the row with its neighbour rows, for a path that the wrap broke.
   It checks the disk only for that text.
3. **Tabs as a list of last documents.** Each session keeps a list of places and the index of the
   active one. The last document of FILES-50 stays, and is the active tab.

## Decision

zendo takes options 2 and 3.

- A pure parser in `crates/zendo-base/src/text` finds the link at a column of a text: markdown, note link, web
  address, path with a line reference. It returns candidates, longest first; a resolver in the app
  keeps the first one whose file exists (LINK-3, LINK-7).
- The tabs are a pure model of their own: a list of places, the active index and the time each
  tab was last active, for each session, kept in the local state beside the last documents. A tab
  is a container: each tick writes the document of the note pane into the active tab, also while
  the tree shows a preview, so the file tree, find and the notes list change the active tab with no
  change of their code (TABS-4). A session comes back to its active tab. At most 12 tabs: a new tab
  closes the tab that was active the longest time ago (TABS-17).
- The tab row takes the row under the top bar, which the layout keeps empty, over the width of the
  note pane.
- A web address goes to the opener that the app has for a link of a chip (`open` or `xdg-open`,
  already a known program).
- A ctrl-click is a click with ctrl and no drag. A drag with ctrl stays a free selection.
- A link to a place of the open document is a jump, not a tab: the tabs keep a stack of jumps for
  each document in memory only, and the back button is drawn from the last one (jumps.md).

## Consequences

- The renderer, the frozen rows and the draw of the transcript do not change. The new code is in
  new files; the existing files get calls only. A merge into the TEA branch moves the calls.
- A link that the renderer shows in its text only, such as `[text](a.md)` in read mode, opens
  through the source line, so the click must be on the text of the link in the source line; the
  cursor map gives that column.
- The transcript has no source line. A path that the wrap broke inside a word is found by a join
  with the next or the previous row; a target that the transcript hides, such as the target of a
  markdown link in a message of the agent, does not open.
- `enter` keeps its old action where no link is under the cursor: the disk check runs on each
  `enter` in read mode and in the transcript, for one line only.

## Verification

The acceptance tests of `tabs.md` and `links.md`, in `tests/tree_worktrees/doc_tabs.rs` and
`tests/ui_panes/links.rs`, and the unit tests of the parser.
