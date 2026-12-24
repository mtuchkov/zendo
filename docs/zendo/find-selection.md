---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "zendo.md"
prev: "find-preview.md"
next: "find-list.md"
level: "the selection as the query of the find panel, and a query across lines"
note: "Split from find.md revision 6 on 2026-12-11 by the decision of the user, with FIND-19 and FIND-20 unchanged."
---

# Find: the selection

The find panel is in [Find](find.md).

A selection goes into the query: `/` and `alt-/` with selected text open the panel with
that text as the query. The query field has one line, so each line break of the text shows as `⏎`.
In read mode, a row that only wraps a long line joins the row before it with a space. The search
reads each `⏎` as a line break again: the query finds the text whose lines follow one another as the
lines of the query. Letter case, indentation, the marks of headings, quotes and lists, and blank lines
between the lines do not count, and a space also matches a line break, because read mode joins the
lines of a paragraph. A query with `⏎` is text, also when it starts with `#` or `?`.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| FIND-19 | Event      | When the user runs the action `global.find` while text is selected, the system shall open the find panel with the selected text as the query, each line break of the text as `⏎`. | User, 2026-11-18 |
| FIND-20 | Event      | When the query has `⏎`, the system shall list the files whose text the mode searches (FIND-53) and has the lines of the query one after another, with a line break for each `⏎`, without regard to letter case, indentation, the marks of headings, quotes and lists, and blank lines. | User, 2026-11-18; Design |

Tests that verify detailed requirements: the tests of `tests/find/find_selection.rs` (FIND-19,
FIND-20), and the tests of `crates/zendo-runtime/src/docs/search_lines_tests.rs` (FIND-20).
