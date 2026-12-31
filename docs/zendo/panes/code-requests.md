---
status: "implemented"
revision: "4"
date: "2026-12-27"
approved: "2026-12-30"
parent: "panes.md"
prev: "code-navigation.md"
next: "code-hover.md"
level: "the life of a request of code navigation: what it waits for, what ends it, what `esc` does, and what the flash line says"
note: "Split from code-navigation.md, revision 2, to keep each document within two pages. From the review of the code of stage 3 on 2026-12-11: the request ends on a change of the mode, the float, the focus or the text (NAV-7), `esc` only cancels while a request waits (NAV-22), a place opened from write mode ends write mode (NAV-23), and the flash line tells the wait, an error and an unknown place (NAV-24 to NAV-26). Approved by the user on 2026-12-11 in chat. Revision 2: on 2026-12-11 the user decided in chat that a request waits only during the first indexing of the server, not during a check after a save (NAV-24, NAV-40). Revision 3 (2026-12-11): on 2026-12-11 the user decided in chat that zendo turns the check of rust-analyzer after a save off, as zendo shows no diagnostics (issue #174), through the key `options` of an entry, the `initializationOptions` of its server (LSP-23), and that the first indexing ends when no work has been open for 3 s (NAV-50). The user approved revision 3 on 2026-12-11 in chat. Implemented in zendo 0.163.0. Revision 4 (issue #85, ADR 0054; the user, 2026-12-27): a place that opens in another tab keeps the tab that the user leaves in write mode, as the tab keeps its mode (NAV-23, TABS-11). Revision 4: the text of NAV-23 is the one that the user accepted on 2026-12-27 (relayed: \"85 ok\"); the paragraph \"Write mode\" follows it. The user approved the whole text on 2026-12-30."
---

# Requests of code navigation

Parent: [Panes and layouts](panes.md). Before: [Code navigation](code-navigation.md). Next:
[Hover in code](code-hover.md).

A ctrl-click or an action of [code navigation](code-navigation.md) is a *request* to the language
server of the file. During the first indexing of the server
([Code navigation](code-navigation.md)), the answer can take a minute or more, so the request
waits, and the user goes on working. A check that the server runs after a save, as `cargo check` of
rust-analyzer, holds no request back: the request goes to the server at once (NAV-40).

**The wait.** While a request waits, the flash line says so, such as
`rust-analyzer reads the code: the place opens when it answers · esc cancels` (NAV-24). The place
opens when the answer comes.

**What ends it.** A request belongs to the place where the user asked it. It ends, and zendo tells
the server to drop it, when the user starts a new request, changes the tab or the agent session,
changes the mode or opens a float, moves the focus out of the note pane, or changes the text in
write mode (NAV-7). Without this, a late answer would open a place in the middle of typing, save a
half-typed text, or take the keys of the chat, and lines typed above the name would move its place.

**`esc`.** While a request waits, `esc` cancels it and does nothing else: the selection and write
mode stay (NAV-22). With no request that waits, `esc` does what it did before.

**Write mode.** A place of the same document that opens from write mode ends write mode first, as a
link does, so the back button works; a place in another tab keeps the tab left in write mode
(NAV-23).

**What the flash line says.**

| Case | The flash line |
| ---- | -------------- |
| The server knows no place | `the language server knows no definition of the name under the cursor`, with the kind of the request (NAV-8) |
| The server answers with an error | `the language server could not answer: …` (NAV-25) |
| The place under the cursor is not known yet, as right after a change of the mode | `code navigation: the place under the cursor is not known yet; try again` (NAV-26) |

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-7 | Event   | When a request waits and the user starts a new request, changes the tab, the agent session, the mode, the float or the focus, changes the text in write mode, or presses `esc`, the system shall cancel the request that waits. | Design |
| NAV-8 | Unwanted | If the server knows no place for a request, then the system shall say so in the flash line and open nothing. | Design |
| NAV-22 | State   | While a request waits, the system shall take `esc` only to cancel it, and keep the selection and the mode. | User, 2026-12-11 |
| NAV-23 | Event   | When a place of the document of the active tab opens from write mode, the system shall end write mode first, as a link does; when the place opens in another tab, the system shall keep the tab that the user leaves in write mode (TABS-11). | User, 2026-12-11; User, 2026-12-27 |
| NAV-24 | State   | While a request waits for a server in its first indexing, the system shall say in the flash line that the place opens when the server answers and that `esc` cancels. | User, 2026-12-11 |
| NAV-25 | Unwanted | If the server answers a request with an error, then the system shall say so in the flash line with the error, and open nothing. | User, 2026-12-11 |
| NAV-26 | Unwanted | If zendo does not know the place under the cursor yet, then the system shall say so in the flash line and ask nothing. | User, 2026-12-11 |
| NAV-40 | State   | While a language server runs a check after its first indexing, as `cargo check` of rust-analyzer after a save, the system shall send the requests of code navigation, of the hover, of the occurrences and of the Symbols tab to it at once, and shall not wait for the check. | User, 2026-12-11 |
| NAV-50 | Event | When no work of a language server has been open for 3 s in a row after its first work, the system shall end the first indexing of the server. | User, 2026-12-11 |

Tests that verify detailed requirements are in `tests/code_nav/code_navigation.rs`,
`src/core/app/code_nav*_tests.rs` and, for NAV-40, `a_check_after_the_first_indexing_holds_no_request_back`
and `only_the_first_indexing_holds_the_requests_back`, and for NAV-50
`a_work_within_settle_extends_the_first_indexing`, `a_work_after_the_first_indexing_holds_nothing`
and `a_late_first_indexing_holds`; each test names its requirements.
