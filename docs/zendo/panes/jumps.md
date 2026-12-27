---
status: "implemented"
approved: "2026-12-03"
revision: "2"
date: "2026-12-03"
parent: "panes.md"
prev: "links.md"
next: "history.md"
level: "jumps inside the open document: a link to a place of it, the back button, the way back"
note: "From the request of the user on 2026-12-03 in chat: a link to a place inside the document that is open moves there, and a clickable button at the left side of the read view leads back. Approved by the user on 2026-12-03. Implemented in zendo 0.138.3. Revision 2 (2026-12-11, from the navigation history that the user approved on 2026-12-11): the jumps are moves of the history of the agent session; JUMP-2, JUMP-4, JUMP-5 and JUMP-6 changed. The user approved this text on 2026-12-11 in chat."
---

# Jumps inside a document

Parent: [Panes and layouts](panes.md). Before: [Links](links.md). The decision is
[ADR 0031](../../architecture/decisions/0031-tabs-of-a-session-and-links-found-on-demand.md).

A [link](links.md) can name a place in the document that the note pane shows: a heading,
`[text](#heading)`, or a line, such as `docs/a.md:40` in `docs/a.md`. Such a link opens no tab: the
cursor *jumps* to that place in the same tab.

**Headings.** `#heading` names the heading whose slug it is, as GitHub makes it: lower case, a space
is `-`, and only letters, digits, `-` and `_` stay. `## The plan: step 2` has the slug
`the-plan-step-2`. `path#heading` names a heading of another document, which opens in its tab at
that heading ([Tabs](tabs.md)). A second heading of the same name has `-1`. Only a markdown file has
headings, and a `#` line in a code block or in the front matter is none.

**Back button.** After a jump, or another move of the [navigation history](history.md), read mode
shows a back button `↩`, on the add color, in the margin of the note pane left of the line where
the move landed, while that place is the current one of the history. It never stands on the rule
of the pane. In a code file it stands on the number of that line. The button keeps its line: an
edit above it moves the text, not the button. A click on it, or `alt-left` or `ctrl-o` (the action
`read.jump_back`), goes back one place of the history, with the same first row on the screen.

**Many jumps.** Each jump is a move of the history of the agent session, which goes through every
document and stays after zendo quits ([Navigation history](history.md)). Each back goes one place
back, and the button shows at the line where the move to the current place landed.

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| JUMP-1 | Event   | When the user opens a link to a place in the document that the note pane shows, the system shall move the cursor to that place in the same tab and show a back button left of the line of that place. | User, 2026-12-03 |
| JUMP-2 | Event   | When the user clicks the back button or runs the action `read.jump_back`, the system shall go back one place of the navigation history of the agent session (HIST-3), with the cursor and the first row on the screen where they were. | User, 2026-12-03; User, 2026-12-11 |

### Acceptance tests

The tests are in `tests/ui_panes/jumps.rs`.

**`a_link_inside_the_document_jumps_and_the_button_leads_back`** (mock agent; verifies JUMP-1,
JUMP-2)

- Given `docs/a.md` with a link `[the assignment](#assignment)` near its top and the heading
  `## Assignment` 40 lines below, in a terminal of 120 × 30.
- When the user ctrl-clicks the link, then clicks the back button.
- Then after the ctrl-click the cursor is on the heading, there is one tab, and `↩` stands on the
  row of the heading; after the click the cursor is on the link again, and `↩` is gone.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| JUMP-3 | Ubiquitous | The system shall read `#heading` in a markdown link as the heading of the same document with that slug, and `path#heading` as the heading of that document, with the slug of GitHub. | User, 2026-12-03 |
| JUMP-4 | Event      | When the user goes back after many moves, the system shall go back one place of the history at a time and show the button at the line where the move to the current place landed. | Design; HIST-3 |
| JUMP-5 | Ubiquitous | The system shall keep the jumps in the navigation history of the agent session, which stays after zendo quits (HIST-6). | User, 2026-12-11 |
| JUMP-6 | Ubiquitous | The system shall give the action `read.jump_back` the default keys `alt-left` and `ctrl-o`. | User, 2026-12-03; User, 2026-12-11 |
| JUMP-7 | Ubiquitous | The system shall show the back button inside the note pane, never over another pane. | Design |

Tests that verify detailed requirements: `a_heading_of_another_document_opens_at_the_heading` (JUMP-3)
and `jumps_go_back_one_at_a_time` (JUMP-4, JUMP-6) in `tests/ui_panes/jumps.rs`; `a_heading_has_the_slug_of_github`
and `a_link_to_a_heading_names_the_heading` in `crates/zendo-base/src/text/link_ref_tests.rs`, and
`a_heading_link_gives_the_line_of_the_heading` in `crates/zendo-runtime/src/runtime/docs/link_resolve_tests.rs` (JUMP-3);
`the_history_goes_back_one_step_at_a_time_and_stays` and `a_rename_changes_the_places_of_the_history` in
`crates/zendo-core/src/core/docs/tabs_tests.rs` (JUMP-4, JUMP-5); `the_button_stays_in_the_note_pane` and `the_button_works_beside_the_tree_and_the_chat` (JUMP-7),
`a_jump_from_write_mode_finds_the_heading_of_the_new_text`, `a_jump_past_the_end_has_its_button_at_the_last_line`
and `the_float_has_no_jumps` (JUMP-1) in `tests/ui_panes/jumps.rs`; `a_heading_is_found_as_github_finds_it` (JUMP-3).
