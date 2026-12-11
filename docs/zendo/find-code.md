---
status: "approved"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "zendo.md"
prev: "find-regex.md"
next: "find-sort.md"
level: "which files each mode of the find panel shows, the search in the text of code, and the rules of the config"
note: "Design that the user decided on 2026-12-10 and approved on 2026-12-11. Replaces FIND-29 of find-modes.md."
---

# Find: code and the rules of the modes

The panel is in [Find](find.md), its modes in [Find: modes](find-modes.md), its order in
[Find: sort](find-sort.md).

## Code files

A markdown file is a file with the extension `md`. A code file is any other file for which zendo
knows a syntax other than Markdown and Plain Text: one that comes with zendo, or a plugin in
`~/.zendo/syntaxes/`. A syntax names its extensions, for example `proto` or `pb.txt`. A file
matches by its whole name (`Makefile`) or by the end of its name after a `.`, and the longest end
decides: `a.pb.txt` is `pb.txt`, `a.txt` is plain text. Each known syntax counts, also one that
`[highlight] languages` leaves off.

Code mode shows the code files by path and by text, and the other text files that are not markdown
by path. Design: an ID (FIND-32) is found in the text of both.

## The rules of the config

The table `[find]` in `~/.zendo/config.toml` adds rules. Each rule has a list of extensions `ext`,
without the dot, and a list of globs `glob`.
Design: a glob matches the whole path from the root of the repository, `*` within one folder and
`**` across folders (FIND-56).

```toml
[find]
exclude = { glob = ["vendor/**"] }

[find.code]
include = { ext = ["avsc"] }
exclude = { ext = ["lock"], glob = ["gen/**"] }
```

- `[find] exclude`: the file is in no mode; Design: also not in the recent files.
- `[find.<mode>] exclude`: the file is not in this mode, by path and by text.
- `[find.<mode>] include`: the file is in this mode, by path and by text.
- `<mode>` is `notes`, `docs` or `code`.

An earlier rule in this list wins, and each rule wins over the default of the mode. The rules apply
only to the files of the walk: a hidden or ignored file stays out (FIND-16). A rule with an error,
or a key of `[find]` that no find document names, costs only its own setting (CMD-17).

A file is in each mode whose rules take it: a markdown file that `[find.code] include` names is in
Docs and in Code. An include of Notes does not make a note: `?`, the
[note to spec](note-to-spec.md) and the notes by age do not take the file.

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-49 | State      | While the panel is in Code mode, the system shall, by default (FIND-55), search the code files by path and by text, the other text files that are not markdown by path and for an ID only, and list the recent ones for an empty query. | User, 2026-12-10; Design |
| FIND-50 | Ubiquitous | The system shall count as code each file, other than a markdown file, whose whole name or the longest end of whose name after a `.` is an extension of a syntax that zendo knows, with the plugins, other than Markdown and Plain Text. | User, 2026-12-10 |
| FIND-51 | Optional   | Where `[find.<mode>]` of the config has `include` or `exclude`, the system shall search by path and by text in that mode each file that `include` matches, unless an exclude wins (FIND-55), and keep out of the mode each file that `exclude` matches. | User, 2026-12-10 |
| FIND-52 | Optional   | Where `[find]` of the config has `exclude`, the system shall show a file that it matches in no mode and not in the recent files. | User, 2026-12-10; Design |
| FIND-53 | Ubiquitous | The system shall show a file in each mode whose rules take it, and search its text in each of them that takes its text. | User, 2026-12-10 |
| FIND-54 | Ubiquitous | The system shall show each file at most one time in All mode, whatever modes the file is in. | User, 2026-12-10 |

### Acceptance tests

**`code_mode_finds_the_text_of_a_plugin_syntax`** (unit test; verifies FIND-49, FIND-50)

- Given a plugin with the extensions `proto` and `pb.txt`, and `a.proto`, `b.pb.txt`, `c.txt`,
  `d.rs` and `Makefile`, each with `zebra` and `#REQ-1` in the text, and `d.rs` recent.
- When the user opens the panel, presses `tab` to Code mode, and replaces the query with `zebra`, `c.txt` and
  `#REQ-1`, one after another.
- Then the list shows `d.rs`; then all files but `c.txt`; then `c.txt`; then all five files.

**`include_and_exclude_change_a_mode`** (unit test; verifies FIND-51)

- Given `[find.code] include = { ext = ["avsc"] }` and `exclude = { glob = ["gen/**"] }`, and
  `s.avsc` and `gen/g.rs`, each with `zebra` in the text.
- When the user replaces the query in Code mode with `zebra`, and then with `g.rs`.
- Then the list shows `s.avsc`, and then nothing.

**`a_global_exclude_hides_a_file_in_every_mode`** (unit test; verifies FIND-52)

- Given `[find] exclude = { glob = ["vendor/**"] }`, `vendor/v.md` and `vendor/v.rs` with `zebra`
  in the text, and `vendor/v.md` in the recent files.
- When the user opens the panel, and types `zebra` and `vendor` in each mode.
- Then no list shows a file of `vendor`.

**`a_file_in_two_modes_shows_once_in_all`** (unit test with generated cases; verifies FIND-53,
FIND-54)

- Given any set of files, any rules of `[find]`, any query, both orders, and limits and a page
  larger than the number of files.
- When the search ends.
- Then each mode shows the files that its rules take and the query finds; All shows the union of
  Notes, Docs and Code, and each file of it one time.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-55 | Ubiquitous | The system shall apply the rules to the files of the walk (FIND-16) in this order, the first that matches wins: `[find] exclude`, `[find.<mode>] exclude`, `[find.<mode>] include`, the default of the mode. | User, 2026-12-10 |
| FIND-56 | Ubiquitous | The system shall match an `ext` of a rule as FIND-50 matches the extensions of a syntax, and a glob against the whole path from the root, a note of the notes repo as `notes/…`. | Design |
| FIND-57 | Event      | When the find panel opens, the system shall read the syntaxes and the rules of `[find]` again, off the UI thread. | Design |
| FIND-58 | Ubiquitous | The system shall not count a file that an include puts in Notes mode as a note for `?`, the note to spec, and the notes by age. | Design |

Tests that verify detailed requirements: `the_first_rule_wins` (FIND-55),
`a_rule_matches_a_long_extension_and_a_note` (FIND-56), `a_new_plugin_counts_at_the_next_open`
(FIND-57), `an_included_file_is_not_a_note` (FIND-58).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Does a repository need its own rules, in `project-structure.toml`, beside the rules of the user? | FIND-51, FIND-52 | User |
