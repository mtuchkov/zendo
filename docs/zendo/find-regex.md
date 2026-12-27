---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "zendo.md"
prev: "find-background.md"
next: "find-code.md"
level: "the regex button of the find panel and of the filter of the file tree"
note: "Design that the user decided and approved on 2026-11-17. On 2026-12-01 the text of FIND-44 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 2 (2026-12-10, approved by the user on 2026-12-11; the code implements it since 2026-12-11): `[.*]` stands before the order button of find-sort.md; FIND-44 says after the query."
---

# Find: regex

The find panel is in [Find](find.md), its modes in [Find: modes](find-modes.md).

The button `[.*]` stands after the query, before the order button ([Find: sort](find-sort.md)). A click on it or `alt-r` turns the regular
expression on or off. While it is on, the query is a regular expression (the syntax of ripgrep),
for the path and for the text, without regard to letter case; the button has the accent color.
While it is off, the query is plain words, as before. A query that starts with `#` or `?` keeps its
meaning. If the expression does not compile, then the button has the color of an error, and the
list keeps the results of the last valid query. The panel opens with the state of the last use.
The filter of the file tree has the same button (FILES-67).

```
 tab  Notes  Docs  Code  All
 > config.*(json|toml)                [.*] [rank]
```

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-44 | Event      | When the user clicks `[.*]` after the query or runs the action `list.regex` in the find panel, the system shall turn the regular expression on or off, and run the search again. | User, 2026-11-17 |
| FIND-45 | State      | While the regular expression is on, the system shall match the query as a regular expression in the path and in the text, without regard to letter case, except a query that starts with `#` or `?`. | User, 2026-11-17 |

### Acceptance tests

**`the_regex_button_turns_on_and_off`** (unit test; verifies FIND-44)

- Given a repository with `src/config.json` and `docs/config-toml.md`.
- When the user types `config.*json` in Code mode, presses `alt-r`, then clicks `[.*]`.
- Then the list is empty with the button off, shows `src/config.json` after `alt-r`, and is empty
  again after the click.

**`a_regex_matches_path_and_text`** (unit test; verifies FIND-45)

- Given `docs/a.md` with the line `Retry after 30 s`, and the button on.
- When the user types `retry.*[0-9]+ s` in Docs mode.
- Then the list shows `docs/a.md` with the line, and the match is marked.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-46 | Unwanted   | If the regular expression does not compile, then the system shall show `[.*]` in the error color and keep the results of the last valid query. | Design |
| FIND-47 | Ubiquitous | The system shall keep the state of `[.*]` from one open of the panel to the next. | Design |

Tests that verify detailed requirements: `a_bad_regex_keeps_the_last_results` (FIND-46),
`the_regex_state_stays` (FIND-47).
