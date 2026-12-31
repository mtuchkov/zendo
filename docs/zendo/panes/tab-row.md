---
status: "approved"
revision: "1"
date: "2026-12-27"
approved: "2026-12-30"
parent: "panes.md"
prev: "tab-lifecycle.md"
next: "tab-colors.md"
level: "the tab row of the note pane: what it shows, its marks, the keys and clicks that change the active tab"
note: "Split from tabs.md, revision 4, on 2026-12-27 (issue #85) to keep each document within two pages; TABS-5, TABS-8, TABS-10, TABS-12 and TABS-18 move here unchanged (approved by the user on 2026-12-03, in tabs.md approved on 2026-12-11). The rows are unchanged. The user approved the whole text on 2026-12-30."
---

# The tab row

Parent: [Panes and layouts](panes.md). Before: [The life of a tab](tab-lifecycle.md). Next:
[Tab colors](tab-colors.md).

The row of [tabs](tabs.md) at the top of the note pane shows the label of each tab: its file name
and a close button `×`, in the colors of [Tab colors](tab-colors.md). `‹` and `›` lead to hidden
tabs. `alt-.` and `alt-,` show the next and the previous tab, and `alt-w` closes the active one.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| TABS-5 | Ubiquitous | The system shall show a row of tabs at the top of the note pane, also with one tab, with the file name of each tab, the active tab on the accent color and the other tabs on the second accent, as the buttons of the agent sessions that the chat does not show. | User, 2026-12-03 |
| TABS-8 | Event      | When the user runs the action `global.next_tab` or `global.prev_tab`, or clicks a tab, the system shall make that tab active and show its document at its place. | User, 2026-12-03 |
| TABS-10 | Ubiquitous | The system shall give the actions `global.next_tab`, `global.prev_tab` and `global.close_tab` default keys with a modifier. | User, 2026-12-03 |
| TABS-12 | State      | While the tabs do not fit the width of the pane, the system shall show the tabs around the active tab and a mark at each end that has more tabs. | Design |
| TABS-18 | Event      | When the user clicks the mark `‹` or `›` at an end of the tab row, the system shall make the nearest hidden tab on that side active. | User, 2026-12-03 |

Tests that verify these requirements are in `tests/tree_worktrees/doc_tabs.rs`,
`tests/ui_panes/tab_waits.rs`, `crates/zendo-base/src/core/shared/theme_tests.rs`,
`crates/zendo-core/src/core/ui/tab_row_tests.rs`, `crates/zendo-core/src/core/docs/editing/tabs_tests.rs`
and `crates/zendo-core/src/core/docs/editing/tabs_feed_tests.rs`; each test names its requirements.
