---
status: "draft"
approved: "2026-11-17"
revision: "8"
date: "2026-12-15"
parent: "zendo.md"
prev: "note-to-spec-float.md"
next: "float-look.md"
level: "the new note in a float: how it opens, what it shows, how it closes"
note: "Draft of the decisions of the user on 2026-11-13, approved by the user. Revision 2: the test names and kinds as in the code. Revision 3: FLOAT-16 (the float color of the theme), asked and reviewed by the user on 2026-11-14. Revision 4: FLOAT-16 states that the float stands out of the theme and that its text and code read on it, asked by the user on 2026-11-14 and approved on 2026-11-15. Revision 5: the note starts with an empty title line and the cursor on the body (FLOAT-17, FLOAT-22), and the title is in float-title.md, asked by the user on 2026-11-17, approved by the user on 2026-11-17. Revision 6: a long path loses its first chars to fit the buttons (FLOAT-24), asked by the user on 2026-11-17; not reviewed yet. 2026-11-18: the notes list is the Notes view of the tree (FILES-69); FLOAT-5 and FLOAT-15 name it. Revision 7, asked and approved by the user on 2026-11-19 (revision 6 waits for its review): FLOAT-3 and FLOAT-13 hold for `esc`; `[ → spec ]` closes the float and opens the note (SPEC-6). On 2026-12-01 the text of FLOAT-1, 5, 11 and 14 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 8 (2026-12-15, issue #238), to keep each document within two pages: rows FLOAT-6 to FLOAT-9, FLOAT-16, FLOAT-22 and FLOAT-24 moved unchanged to float-look.md."
---

# New note in a float

A new note opens in a float: a window over the open file that shows only the note, with no file
tree, chat, delta or key hints, so the user writes without distraction. The screen behind the float
stays as it was, in dim colors.

`alt-n` opens the float in every pane and every mode, also over the full screen of a Claude Code
session or a terminal. `n` in read mode and `n` in the Notes view of the tree open the same float.
The float is the only way to write a new note. A note that is already there opens in the note pane,
as every other file. Notes, titles and file names: [Notes list and search](notes-list.md); write
mode: [Write mode](write.md).

## What the float shows

The float shows a top line with the path of the note, and the note in write mode with its head:
see [Look of the float](float-look.md).

The user starts with the text, not with the title: the cursor is on the first line of the body
under an empty title line (FLOAT-17). The agent writes the title: see
[Title of a new note](float-title.md).

## Keys and saving

The keys of write mode work in the float as in the note pane: move, select, bold, italic, cut and
paste, `say`. Keys that open a pane or move the focus to another pane do nothing. `alt-?` shows the
keys of the float.

The float saves as write mode does: after a pause, without a save key. At the first save, the file
gets its name from the date and the title (NOTE-7). A note with no text makes no file.

`esc` saves the note and closes the float. After the float closes, the screen is as it was before:
the same file, pane, mode, cursor and selection. The new note is in the Notes view of the tree and
in the recent files ([Find](find.md)); zendo does not open it in the note pane. `[ → spec ]` on the
line of the date is the other way out: it closes the float and opens the note
([Note to spec](note-to-spec.md)).

## Architecturally significant requirements

| ID      | Pattern  | Requirement                                                                                                                                             | Source           |
| ------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| FLOAT-1 | Event    | When the user runs the action `global.new_note` in any pane or mode, the system shall open a new note in write mode in a float over the open file.                         | User, 2026-11-13 |
| FLOAT-2 | State    | While the float is open, the system shall show only the float with its note in normal colors, the screen behind in dim colors, and no key hints.         | User, 2026-11-13 |
| FLOAT-3 | Event    | When the user closes the float with `esc`, the system shall save the note and show the screen as it was before the float: the same file, pane, mode, cursor and selection. | Design           |
| FLOAT-4 | Unwanted | If the user opens the float while the open file is in write mode, then the system shall save the open file first.                                      | Design           |

### Acceptance tests

**`alt_n_opens_a_float_from_every_pane`** (unit test; verifies FLOAT-1)

- Given a repository with one note, open in read mode.
- When the user presses `alt-n` in read mode, in write mode, in the chat, in the file tree and in the
  delta.
- Then each time a float opens in write mode with an empty note: an empty title line, an empty
  line, and the cursor on the first line of the body.

**`the_float_hides_the_panes_and_the_hints`** (integration test on a test terminal of 120×40; verifies FLOAT-2)

- Given the file tree, the note and the chat open, on a standard screen (SIDE-3).
- When the user presses `alt-n`.
- Then the float shows the notes folder, `new note`, the branch and `[ esc close ]` on its top line,
  the panes behind show in dim colors, and the status bar shows no key hints.

**`esc_saves_the_float_and_restores_the_screen`** (unit test; verifies FLOAT-3)

- Given `docs/design.md` open in read mode with the cursor on line 12 and a selection.
- When the user presses `alt-n`, types `# Tea` and a line of text, and presses `esc`.
- Then `docs/notes/<date>-tea.md` holds the text, and `docs/design.md` is open in read mode with the
  cursor on line 12 and the same selection.

**`the_float_saves_the_open_file_first`** (unit test; verifies FLOAT-4)

- Given `docs/design.md` in write mode with text that is not saved yet.
- When the user presses `alt-n`.
- Then `docs/design.md` on disk has the text, before the user types in the float.

## Detailed requirements

| ID       | Pattern    | Requirement                                                                                                                                         | Source           |
| -------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| FLOAT-5  | Event      | When the user runs the action `read.new`, or `tree.new_note` in the Notes view of the tree, the system shall open the new note in the float.                                       | User, 2026-11-13 |
| FLOAT-10 | State      | While the float is open, the system shall do the keys of write mode in the float, and do nothing for the keys that open a pane or move the focus.   | Design           |
| FLOAT-11 | State      | While the float is open, the system shall do nothing for the action `global.new_note`.                                                                                   | Design           |
| FLOAT-12 | Unwanted   | If the user closes the float and the note has no text, then the system shall make no file.                                                          | Design           |
| FLOAT-13 | Event      | When the user closes the float with `esc`, the system shall not open the new note in the note pane.                                                            | Design           |
| FLOAT-14 | State      | While a Claude Code session or a terminal is on the full screen, the system shall open the float over it when the user runs the action `global.new_note`, and not send the key to the program. | User, 2026-11-13 |
| FLOAT-15 | Event      | When the user opens a note that is already there, from the Notes view of the tree or elsewhere, the system shall show it in the note pane as every other file, not in the float. | User, 2026-11-13 |
| FLOAT-17 | Event      | When the user opens the float, the system shall start the note with an empty title line, `# `, and an empty line, with the cursor on the first line of the body. | User, 2026-11-17 |

FLOAT-6 to FLOAT-9, FLOAT-16, FLOAT-22 and FLOAT-24, on what the float shows, are in
[Look of the float](float-look.md).

Tests that verify detailed requirements: `n_opens_the_float` (FLOAT-5),
`pane_keys_do_nothing_in_the_float` (FLOAT-10, FLOAT-11), `an_empty_float_makes_no_file` (FLOAT-12),
`alt_n_opens_the_float_over_a_full_screen_session` in `tests/sessions_term/terminal.rs` (FLOAT-14),
`n_opens_the_float` (FLOAT-15), `alt_n_opens_a_float_from_every_pane` (FLOAT-17).

