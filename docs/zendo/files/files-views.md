---
status: "implemented"
approved: "2026-12-15"
revision: "8"
date: "2026-12-15"
parent: "files.md"
next: "files-view-column.md"
level: "the views of the file tree, folding, the marks, the bottom of the tree"
note: "Split from files.md revision 2 (user, 2026-11-14). Revision 2 changes FILES-4: the `v` cycle has the two worktree views after folders (user, 2026-11-14); implemented in zendo 0.62.0. Revision 3, from the request of the user on 2026-11-17 and approved by the user on 2026-11-17: the all and folders views go (FILES-4, FILES-17), the folders start closed (FILES-56), `[+]` and `[-]` open and close every folder (FILES-57), and the tree follows the open document (FILES-58); implemented in zendo 0.85.0. Revision 4, from the request of the user on 2026-11-17: each start shows the structure view (FILES-66), and FILES-10 keeps only the folders between runs; approved by the user on 2026-11-17; implemented in zendo 0.89.0. Revision 5 (approved by the user on 2026-11-18): FILES-4 ends with the Notes view of files-view-column.md, and a strip of letters shows the views. FILES-79: the text view walked the files on the UI thread and hung it (the user, 2026-11-18). On 2026-12-01 the user approved the new text of FILES-4: a requirement names the action of the keymap, not its key. Revision 6, approved by the user on 2026-12-02: each row of a long tree is in reach of the keys and the wheel (FILES-88), the wheel scrolls the rows alone (FILES-89), and a key shows the selection again, and a key that acts on it first only shows it (FILES-90); tests in `tests/tree_worktrees/tree_scroll.rs`. Revision 7, approved by the user on 2026-12-10: the walks of FILES-79 follow the disk (files-watch.md, ADR 0036) in place of a scan every few seconds. Revision 8: on 2026-12-15 the pattern of FILES-58 changed from Event to State to match its text (issue #238); the text is unchanged; approved by the user on 2026-12-15 (#323)."
---

# File tree: views

Parent: [File tree](files.md).

The file tree has three views of the repository:

- **structure**: the main materials of [project-structure.toml](../project-structure.md), in the
  order of that file;
- **docs**: the files that match `**/docs/**`;
- **text**: every text file: markdown, code and configuration, and every folder, also an empty
  one. The text view shows each extension in the color of its kind of file (prose, code,
  configuration, scripts, web), from the theme. How a file that is not markdown opens is in
  [Code files](files-code.md).

`v` shows the next view, after text the two worktree views, then the Notes view. A strip of
letters on the left edge of the tree shows the views; see [The view strip](files-view-column.md).
`j` and `k` move; `+` and `-`, `l` and `h`, or a click on `[+]` and `[-]` open and close a folder.
The structure view is the default: each start of zendo shows it, or the docs view where the
repository has no main materials. The view that the user chooses stays until the quit.

Every folder and main material starts closed. Under the head of the tree, on the right, `[+]` opens
every folder and `[-]` closes every folder; the keys `*` and `_` do the same.

While the tree shows, it follows the open document: it opens the folders above the document and
selects its row. It does this when the tree opens, when the agent session changes, when a file opens
(from the tree, from find, from a search result, also the file that is open), and when anything else
changes the open document. Outside the worktree views, a file of the worktree of the session shows
at its place in the repository.

At the bottom, the tree shows what the selected item is (`about`) and the start of its rules for
Claude.

Two more views show the worktree of the active agent session: worktree and worktree changed; see
[Worktree views](files-worktree.md).

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| FILES-4 | Event | When the user runs the action `tree.view`, the system shall show the next view: structure, docs, text, worktree, worktree changed, notes. | User, 2026-11-12; User, 2026-11-14; User, 2026-11-17; User, 2026-11-18 |
| FILES-5 | Event | When the user clicks `[+]` or `[-]`, or presses its key, the system shall open or close the folder. | User, 2026-11-11 |
| FILES-6 | Ubiquitous | The system shall show a folder that holds only one folder as one row, for example `svc/orders/docs`. | Design |
| FILES-7 | Ubiquitous | The system shall mark with `Δ` the files that changed since the last visit that counted. | Design |
| FILES-8 | Ubiquitous | The system shall show the `about` and the start of the Claude rules of the selected item at the bottom. | User, 2026-11-11 |
| FILES-9 | Event | When a file of the tree changes on disk, the system shall show the change in the tree without a restart. | Design |
| FILES-10 | Event | When the user opens and closes folders, the system shall keep them for the repository. | Design; User, 2026-11-17 (the view goes, FILES-66) |
| FILES-66 | Event | When zendo starts, the system shall show the structure view in the tree, or the docs view where the repository has no main materials, and not the view of the last run. | User, 2026-11-17 |
| FILES-17 | Ubiquitous | The text view shall show every folder, also an empty one or one without a text file. | User, 2026-11-12; User, 2026-11-17 |
| FILES-20 | Ubiquitous | The system shall have a text view that shows every text file that git does not ignore: a file of at most 2 MB whose start is UTF-8 without a NUL byte. | User, 2026-11-12 |
| FILES-24 | Ubiquitous | The system shall show each file extension in the text view in the color that the theme gives its kind of file. | User, 2026-11-12 |
| FILES-56 | Ubiquitous | The system shall show each folder and each main material of the tree closed until the user or FILES-58 opens it. | User, 2026-11-17 |
| FILES-57 | Event | When the user clicks `[+]` or `[-]` under the head of the tree, or presses its key, the system shall open or close every folder and main material of the view. | User, 2026-11-17 |
| FILES-58 | State | While the tree shows, when the tree opens, the agent session changes, a file opens, or the open document changes, the system shall open the folders above the open document and select its row. | User, 2026-11-17 |
| FILES-88 | Ubiquitous | The system shall let the user reach each row of the file tree with the actions `tree.down`, `tree.up`, `tree.top` and `tree.bottom` and with the mouse wheel. | User, 2026-12-02 |
| FILES-89 | Event | When the user turns the mouse wheel over the file tree, the system shall scroll the rows and keep the selection on its row, also off the screen. | User, 2026-12-02 |
| FILES-90 | Event | When the selection of the file tree is off the screen after a scroll by the wheel, and the user presses a key of the tree or of the name filter, opens a document, or switches the view of the tree, the system shall scroll the rows to the selection; a key that acts on the selected row (open, preview, add to the chat) shall only show the row, and act at the next press. | User, 2026-12-02 |
| FILES-79 | Ubiquitous | The system shall walk the files of the text view and of the worktree view on a thread of its own, so that a switch to the view and the walks that follow the disk do not wait for it; the view shows `Reading the files…` until the first walk ends (ADR 0009). | User, 2026-11-18 |

Tests that verify detailed requirements: `rows_join_single_folders_and_collapse` (FILES-5, FILES-6,
FILES-56), `the_text_view_shows_every_folder` (FILES-17), `structure_view_lists_main_materials_in_file_order`
and `the_worktree_views_follow_text_only_with_a_worktree` (FILES-4), `the_text_view_shows_every_text_file` (FILES-20),
`expand_all_and_collapse_all` (FILES-57), `the_tree_follows_the_open_document` (FILES-58),
`tests/tree_worktrees/tree_fold.rs` (FILES-56, FILES-57, FILES-58),
`tests/tree_worktrees/tree_text.rs` (FILES-20, FILES-24), `tests/tree_worktrees/tree_start.rs`
(FILES-66), `the_text_view_walks_off_the_ui_thread` (FILES-79), and
`tests/tree_worktrees/tree_scroll.rs` (FILES-88, FILES-89, FILES-90).
