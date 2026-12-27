---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "panes.md"
prev: "code-search.md"
level: "the occurrences of the name under the cursor in its file: when they show, and how"
note: "Split from code-search.md to keep each document within two pages. From the request of the user on 2026-12-11 in chat: the other searches of a language server are needed too. Approved by the user on 2026-12-11 in chat. Revision 2: on 2026-12-11 the user decided in chat that only the first indexing of the server holds the occurrences back, not a check after a save (NAV-31, NAV-40). Implemented in zendo 0.163.0."
---

# Occurrences in code

Parent: [Panes and layouts](panes.md). Before: [Searches of code](code-search.md). The server is in
[Language servers](../language-servers.md).

## The occurrences in the file

When the cursor rests on a name for 300 ms, in read mode or in write mode, each other occurrence
of that name in the file has a background: the dim selection color where the name is read, and the
selection color where it is written, as `x = 1` (NAV-28). The background goes when the cursor leaves
the name, and during the first indexing of the server nothing shows; a check that the server runs
after a save does not hide them (NAV-40). A name with no other occurrence shows
nothing. The text, its colors and the cursor do not change.

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-28 | State   | While the cursor rests on a name in a code file whose server is on, the system shall give each other occurrence of the name in the file a background, one for a read and one for a write, and change no text. | User, 2026-12-11 |

### Acceptance tests

The tests are in `tests/code_nav/code_search.rs` and use the mock language server.

**`the_occurrences_of_a_name_have_a_background`** (mock agent; verifies NAV-28)

- Given `src/main.rs` with `let x = 1; x += 2; f(x);` and a mock server that gives the three
  occurrences, the second as a write.
- When the cursor rests on the first `x` for 300 ms.
- Then the second `x` has the selection color, the third the dim selection color, and the text
  is the same.

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-31 | State      | While the server is in its first indexing, or the cursor is not on a name, the system shall show no background of occurrences. | Design |
