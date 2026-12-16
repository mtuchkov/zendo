---
status: "approved"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "note-to-spec.md"
next: "float.md"
level: "the note to spec from the float of a new note: when the button shows, and what a title that comes after the click changes"
note: "Split from note-to-spec.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Approved by the user on 2026-12-15 (#323)."
---

# Note to spec from the float

The button `[ → spec ]`, the task and the session that gets it are in
[Note to spec](note-to-spec.md) (SPEC-6 for the button in the float). The float is in
[New note in a float](float.md).

**From the float.** `[ → spec ]` in the float saves the note, closes the float, opens the note in
the note pane, and sends the task at the click, with the name that the file has. When the name model
titles the note later ([Title of a new note](float-title.md)), the title goes in only when the note
has none, the file keeps its name, and nothing else changes (User, 2026-11-19). A note that has no
file yet shows no button.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| SPEC-7 | Event      | When the name model titles a note (FLOAT-19) after the note went to spec, the system shall put the title into the note only when the note has no title, keep the name of the file, and change no other state: not the open document, the agent session or the mode. | User, 2026-11-19 |
| SPEC-8 | Unwanted   | If the note in the float has no file yet, then the system shall show no `[ → spec ]` button in the float. | User, 2026-11-19 |

Tests that verify detailed requirements: `a_late_title_changes_only_the_note`,
`a_late_title_goes_into_the_open_editor`, `a_note_that_goes_to_spec_after_esc_keeps_its_name` and
`a_late_title_does_not_replace_the_title_of_a_note_that_went_to_spec` (SPEC-7). The acceptance test
`the_float_sends_the_note_to_spec_at_the_click` of [Note to spec](note-to-spec.md) verifies SPEC-7
and SPEC-8.
