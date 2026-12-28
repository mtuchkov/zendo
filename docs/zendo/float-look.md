---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "float.md"
next: "float-title.md"
level: "what the float of a new note looks like: its top line, the head of the note, its size and place, and its colors"
note: "Split from float.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; float.md holds which of these requirements the user approved. Not reviewed by the user. On 2026-12-27 FLOAT-7 and FLOAT-22 name the file in the head in place of the title, from the decision of the user of that day that the head of every note names its file (relayed); the new text waits for the review of the user."
---

# Look of the float

How the float opens, its keys and how it closes are in [New note in a float](float.md). This
document states what the float shows.

## What the float shows

- The top line: the path of the note on the left, in dim colors; the branch and `[ esc close ]` on
  the right. Until the first save, the path is the notes folder and `new note`.
- The text of the note in write mode, with the head of the note: the name of its file, and under it
  the date and the time when the user opened the float, in dim colors. Until the note has a file,
  `new note` stands in place of the name, in dim colors. The title is a heading of the text, in its
  place, as in every note (NOTE-52).

Design: the float is as wide as the text column, with a margin of 4 chars on each side. It is as
tall as the screen, less one row at the top and one at the bottom. It stands over the note pane.
Where the note pane is narrower than the float, the float stands at the center of the screen.

## Detailed requirements

| ID       | Pattern    | Requirement                                                                                                                                         | Source           |
| -------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| FLOAT-6  | Ubiquitous | The system shall show on the top line of the float the path of the note, the branch and `[ esc close ]`, and the notes folder and `new note` until the first save. | User, 2026-11-13 |
| FLOAT-7  | Ubiquitous | The system shall show in the head of the float, under the name of the file, the date and the time when the user opened the float.                 | User, 2026-11-13; User (relayed), 2026-12-27 |
| FLOAT-8  | Ubiquitous | The system shall make the float as wide as the text column with a margin of 4 chars on each side, and as tall as the screen less one row at the top and at the bottom. | Design           |
| FLOAT-9  | Ubiquitous | The system shall put the float over the note pane, and at the center of the screen where the note pane is narrower than the float.                  | Design           |
| FLOAT-22 | State      | While the note in the float has no file, the system shall show `new note` in dim colors in place of the name of the file in the head.           | User, 2026-11-17; User (relayed), 2026-12-27 |
| FLOAT-24 | Ubiquitous | The system shall cut the first chars of a path that does not fit on the top line of the float, put `…` in their place, and keep two spaces before the branch and after `[ esc close ]`. | User, 2026-11-17 |
| FLOAT-16 | Ubiquitous | The system shall paint the background of the float with the float color of the theme, a color of its own that stands out of the background of the theme: a light sand in a dark theme and a dark color in a light theme. The system shall paint the text, the border and the code of the float in colors that read on it. | User, 2026-11-14 |

Tests that verify detailed requirements: `the_float_has_the_float_color_of_the_theme`,
`each_theme_has_a_float_color_of_its_own`, `the_float_stands_out_of_its_theme` and
`the_rows_of_the_float_have_its_ink` (FLOAT-16),
`the_top_line_shows_the_path_after_the_first_save` (FLOAT-6), `the_float_fits_the_text_column` and
`a_narrow_note_pane_centers_the_float` (FLOAT-8, FLOAT-9),
`the_float_shows_new_note_in_the_head_and_the_title_in_the_text` (FLOAT-22),
`a_long_path_loses_its_head_to_fit_the_buttons` (FLOAT-24).
