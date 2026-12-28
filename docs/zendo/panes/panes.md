---
status: "draft"
approved: "2026-12-11"
revision: "9"
date: "2026-11-17"
parent: "../zendo.md"
next: "../notes.md"
children:
  - "selection.md"
  - "wrapped-text.md"
  - "transcript-selection.md"
  - "transcript-follow.md"
  - "keymap.md"
  - "text-input/text-input.md"
  - "key-change.md"
  - "key-hints.md"
  - "side-panels.md"
  - "tabs.md"
  - "tab-colors.md"
  - "links.md"
  - "jumps.md"
  - "history.md"
  - "code-navigation.md"
  - "code-requests.md"
  - "code-hover.md"
  - "code-keys.md"
  - "code-search.md"
  - "code-occurrences.md"
level: "the panes as a whole: widths, focus, scrolling, themes"
note: "Rewrite of the reference of zendo 0.9.1. Revision 5 moves this document to panes/panes.md, and the selection and the keys to its children selection.md and keymap.md, to keep each document within two pages; no requirement changed. Revision 6 adds PANES-46: a click in a pane moves the focus and the keys there, and PANES-47: a click off a panel over the screen closes it. Revision 8 (2026-12-02) names the actions of the keymap in PANES-10, PANES-15, PANES-22 and PANES-46, as main does since PR #60, and PANES-15 opens the theme picker. Revision 7 retires PANES-1, PANES-2, PANES-4 to PANES-9 and PANES-21: the side panels of side-panels.md (approved 2026-11-30) replace the layout presets and the hiding of panes. The user approved this document on 2026-12-11 in chat. Revision 9 (issue #97) adds PANES-72: while the file that a change of `width` goes to is the profile file or an overrides file and sets `width`, the width keys write the text column there; PANES-22 keeps the width for the repository in the other cases, also when only the repository file of the team sets `width`. Not reviewed by the user."
---

# Panes and layouts

zendo has four panes: the file tree, the note, the chat with Claude and the delta. The note is the
main pane. The other panes open and close on the request of the user. Each pane has its own
document for what it shows: [Notes](../notes.md), [File tree](../files/files.md), [Claude](../claude.md),
[Work, delta and recaps](../work.md). The topics that hold for all panes are child documents:
[Text selection](selection.md), [Text that the word wrap broke](wrapped-text.md), [Selection in the transcript](transcript-selection.md), [The transcript follows new output](transcript-follow.md), [Keys, hints and help](keymap.md), [Text input](text-input/text-input.md),
[Change a key](key-change.md), [Key hints](key-hints.md),
[Side panels and the width of the screen](side-panels.md), [Tabs of the note pane](tabs.md),
[Links](links.md) and [Jumps inside a document](jumps.md).

The note is the main pane, and the other panes are side panels beside it: the width of the terminal
window decides how many of them show ([Side panels](side-panels.md)). The top bar shows the file and the branch; each frequently used action has a key.

Keys in every pane: `tab` moves the focus to the next pane, `ctrl-shift-b` or `alt-b` opens or
closes the file tree, `ctrl-←` and `ctrl-→` move the edge of the pane in focus, `alt-=` and `alt--`
make the text column wider or narrower (kept for the repository, or written into the profile
file or the overrides file that a change of `width` goes to, when that file sets `width`). The font size is the terminal's
own: most terminals change it with `ctrl-+` and `ctrl--`. In read mode: `t` opens the theme picker.

## Architecturally significant requirements

The architecturally significant requirements of the layout are SIDE-1 to SIDE-5 of
[Side panels and the width of the screen](side-panels.md), with their acceptance tests.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| PANES-10 | Event      | When the user drags the separator between two panes, or runs the action `global.edge_left` or `global.edge_right`, the system shall change the width of the pane. | User, 2026-11-11 |
| PANES-11 | Ubiquitous | The system shall keep a minimum width for the note, and give the note the width that the other panes do not use.                    | Design           |
| PANES-12 | Event      | When the user changes the width of a pane, the system shall keep the width for the repository.                                       | Design           |
| PANES-14 | Event      | When the user turns the mouse wheel, the system shall scroll the pane under the pointer.                                             | Design           |
| PANES-46 | Event      | When the user clicks in a pane, the system shall move the focus and the keys to that pane, as the action `global.next_pane` does; in the chat pane, to the transcript for a click in the transcript, with its cursor under the pointer, and to the chat input for a click in any other place of the pane. | User, 2026-11-17 |
| PANES-47 | Event      | When the user clicks off a panel that stands over the screen (the float of a new note, the find panel or the help), the system shall close the panel as `esc` does. | User, 2026-11-17 |
| PANES-20 | Event      | When scroll events come faster than one each 40 ms, as from a trackpad, the system shall scroll one line for each event and draw once for all the events that are waiting. | User, 2026-11-12 |
| PANES-15 | Event      | When the user runs the action `read.theme`, the system shall open the theme picker beside the note (SIDE-1), show each theme on the note while the user moves in its list, and keep the theme that the user keeps. | User, 2026-11-11 |
| PANES-22 | Event      | When the user runs the action `global.wider` or `global.narrower`, the system shall make the column of the open file 4 chars wider or narrower, the code column for a code file and the text column for markdown, and keep the width for the repository, except as PANES-72 says. | User, 2026-11-12 |
| PANES-72 | State      | While the file that a change of `width` goes to (REPO-3, PROFILE-23) is the profile file or an overrides file of the run and sets `width`, when the user runs the action `global.wider` or `global.narrower` on the text column, the system shall write the new width into that file, change only the line of `width` (CMD-19), keep no width for the repository, and show the text column with the width of the settings. | Design (issue #97); waits for the user |

Tests that verify detailed requirements: `the_width_keys_change_the_text_column` and `the_width_keys_change_the_code_column_on_a_code_file`
(PANES-22), `the_width_keys_write_the_profile_file_that_sets_the_width` and
`the_width_keys_keep_the_width_for_the_repository_without_a_width_in_the_profile` (PANES-72), the tests of `tests/ui_panes/pane_click.rs`,
`a_click_puts_the_cursor_of_the_transcript_under_the_pointer` and
`col_at_finds_the_char_under_the_pointer` (PANES-46), `a_click_off_the_float_closes_it`,
`a_click_off_the_help_closes_it` and `a_click_off_the_find_panel_closes_it` (PANES-47).

If the write of PANES-72 does not complete, then the system shall keep the content of the file
(FAIL-2), say in the status bar that the width is not saved, and keep the new width until zendo ends.
A width that only the repository file of the team sets stays a width of the repository (PANES-22):
the width keys write no overrides file, which would apply in every repository.

Retired in revision 7: PANES-1, PANES-2, PANES-4 to PANES-9 and PANES-21 (the layout presets and the
hiding of panes from the edges); SIDE-1 to SIDE-11 of [Side panels](side-panels.md) replace them
(User, 2026-11-30).

The other `PANES` identifiers are in [Text selection](selection.md) (PANES-3, PANES-13, PANES-34 to
PANES-45, PANES-69), in [Text that the word wrap broke](wrapped-text.md) (PANES-70, PANES-71), in [Selection in the transcript](transcript-selection.md) (PANES-50 to PANES-59), in [The transcript follows new output](transcript-follow.md) (PANES-60 to PANES-68) and in [Keys, hints and help](keymap.md) (PANES-16 to PANES-19, PANES-23 to PANES-33).
