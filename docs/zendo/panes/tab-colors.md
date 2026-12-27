---
status: "implemented"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "panes.md"
prev: "tabs.md"
next: "links.md"
level: "the colors of a tab: the active tab, the other tabs, a file outside the checkout, a file that the checkout holds but does not own"
note: "Split from tabs.md on 2026-12-10 to keep each document within two pages; TABS-6 and TABS-7 move here unchanged (approved by the user on 2026-12-03). From the request of the user on 2026-12-10 in chat: a file in the tree of the repository that is not ours, as a file that git ignores in `target/` or a file of a submodule, needs a color of its own; the worktrees are not such files. TABS-21 is the requirement of issue #150: a file of another checkout shows a red tab. Approved by the user on 2026-12-10 in chat. Implemented in zendo 0.163.0."
---

# Tab colors

Parent: [Panes and layouts](panes.md). Before: [Tabs of the note pane](tabs.md). Next:
[Links](links.md).

The color of a tab tells whose file it holds:

- **The checkout of the session.** The active tab is on the accent color, the others as the
  inactive buttons of the agent sessions (TABS-5).
- **In the checkout, but not ours.** A file that git ignores, as a file in `target/` that a build
  script or a macro wrote, or a file of a submodule, has the *foreign color* of the theme (TABS-22,
  TABS-23). [Code navigation](code-navigation.md) often leads there.
- **Outside the checkout.** A file outside the checkout of the session and outside the notes
  folder, as a file of the standard library or of `~/.cargo/registry`, has the danger color
  (TABS-6, TABS-7).

A file of another checkout, as a worktree of another session or the main checkout for a session
with a worktree of its own, is outside the checkout, also when its folder `.worktrees/<id>` is in
the checkout of the session: it has the danger color, not the foreign color (TABS-21, issue #150).

The color is the background of the active tab, and the ink of a tab that is not active.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| TABS-6 | Ubiquitous | The system shall show a tab of a file outside the checkout of the session and outside the notes folder in the danger color of the theme: as its background while the tab is active, as its ink while it is not. | User, 2026-12-03 |
| TABS-7 | Ubiquitous | The system shall define a danger color in each theme. | User, 2026-12-03 |
| TABS-21 | State   | While the file of a tab is in another checkout than the checkout of the agent session, as a worktree of another session or the main checkout for a session with a worktree of its own, the system shall show the tab in the danger color (TABS-6), also when the folder of that checkout is in the checkout of the session. | User, 2026-12-10; issue #150 |
| TABS-22 | Ubiquitous | The system shall show a tab of a file in the checkout of the session that git ignores, or of a file of a submodule, in the foreign color of the theme: as its background while the tab is active, as its ink while it is not. | User, 2026-12-10 |
| TABS-23 | Ubiquitous | The system shall define a foreign color in each theme, other than the danger color. | User, 2026-12-10 |

Tests that verify detailed requirements are in `tests/tree_worktrees/doc_tabs.rs`,
`crates/zendo-base/src/core/shared/theme_tests.rs`, `crates/zendo-core/src/core/ui/tab_row_tests.rs`,
`crates/zendo-core/src/core/docs/editing/tabs/whose_tests.rs`, `crates/zendo-core/src/core/app/tab_colors_tests.rs` and
`crates/zendo-runtime/src/runtime/docs/tab_whose_tests.rs`; each test names its requirements.
