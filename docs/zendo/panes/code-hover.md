---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "panes.md"
prev: "code-requests.md"
next: "code-keys.md"
level: "the hover in code: when the type and the documentation of a name show, where, and when they go"
note: "From the request of the user on 2026-12-10 in chat: as in VS Code, the type and the documentation of a name show when the mouse pointer rests on it. Approved by the user on 2026-12-10 in chat. Revision 2: on 2026-12-11 the user decided in chat the rules of the hover that zendo already follows (NAV-43 to NAV-49, and NAV-14 for a hover of `code.hover`), and that only the first indexing of the server holds the hover back (NAV-40). Implemented in zendo 0.163.0."
---

# Hover in code

Parent: [Panes and layouts](panes.md). Before: [Requests of code navigation](code-requests.md). Next: [Keys of code](code-keys.md). The server is
in [Language servers](../language-servers.md). The decision is
[ADR 0037](../../architecture/decisions/0037-language-servers-as-plugins.md); the core holds the
highlight of the code of a hover
([ADR 0039](../../architecture/decisions/0039-the-core-holds-the-highlight-of-code-in-comments-and-in-the-hover.md)).

**Show.** When the mouse pointer stops on a name in a code file of a language whose server is on,
and rests there for half a second, a *hover* shows over the code, under the name or above it where
the room below is too small (NAV-11). It holds what the server knows of the name: its signature or
its type in the colors of the language, then its documentation, rendered from its markdown as a
note in read mode. Where the server gives plain text in place of markdown, the hover shows it as it
is, with no colors of a language (NAV-49). The cursor does not move, and the text of the file does
not change.

The hover shows only while the note pane has the focus, and not while the pane shows another
version of the file, as while the user holds the key of `read.peek_main` (FILES-45, NAV-48).

The action `code.hover` shows the hover of the name under the cursor, for the user who works with
the keys (NAV-12).

**Size.** The hover is at most as wide as the text column and at most half as high as the note
pane. A longer hover scrolls with the wheel while the pointer is on it (NAV-13).

**Go.** The hover goes when the pointer leaves the name and the hover, when the user presses a key,
clicks, or scrolls the code, and when the tab changes (NAV-14), the text changes, or the terminal
window loses the focus (NAV-46). A hover that `code.hover` opened stays when the pointer moves
(NAV-45). `esc` in a note only closes the hover (NAV-43). After a key closed it, the hover shows
again only over another name (NAV-44). The pointer can move from the name into the hover, to scroll
it or to select its text, and the hover stays; the release of the mouse button copies the selected
text (NAV-47).

**Nothing to show.** When the server knows nothing of the name, nothing shows, and the flash line
stays quiet: a pause of the pointer is no request of the user (NAV-15). During the first indexing of
the server, nothing shows either, and the tab row shows its progress (NAV-4); a check that the
server runs after a save does not hold the hover back (NAV-40). A pause that the server answers
after the pointer moved on shows nothing (NAV-16).

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-11 | Event   | When the mouse pointer rests on a name in a code file of a language whose server is on for half a second, the system shall show the type and the documentation of the name that the server gives, over the code, with no move of the cursor. | User, 2026-12-10 |

### Acceptance tests

The tests are in `tests/code_nav/code_hover.rs` and use the mock language server of
[Language servers](../language-servers.md).

**`a_pause_on_a_name_shows_its_hover_and_a_move_hides_it`** (mock agent; verifies NAV-11, NAV-14)

- Given a repository with `Cargo.toml` and `src/main.rs`, the choice of `rust` on, and a mock
  server that gives `pub struct Store` and `The store of the notes.` for the name `Store`.
- When the pointer moves onto `Store` and rests for half a second, then moves to an empty row.
- Then the hover shows both lines under the name, the cursor stays where it was, and after the
  move the hover is gone.

**`a_short_pause_shows_nothing`** (mock agent; verifies NAV-11, NAV-16)

- Given the same repository.
- When the pointer rests on `Store` for 0.2 s, then moves on before the server answers.
- Then no hover shows.

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-12 | Event   | When the user runs the action `code.hover`, the system shall show the hover of the name under the cursor. | Design |
| NAV-17 | Ubiquitous | The system shall render the documentation of a hover from its markdown, as a note in read mode. | User, 2026-12-10 |
| NAV-13 | Ubiquitous | The system shall show a hover at most as wide as the text column and at most half as high as the note pane, and scroll a longer hover with the wheel. | Design |
| NAV-14 | Event   | When the pointer leaves the name and a hover that a pause opened, the user presses a key, clicks or scrolls the code, or the tab changes, the system shall close the hover. | Design |
| NAV-15 | Unwanted | If the server knows nothing of the name, then the system shall show no hover and no message. | Design |
| NAV-16 | Event   | When the answer of the server comes after the pointer left the name, the system shall show nothing. | Design |
| NAV-43 | Event   | When the user presses `esc` in the note pane while a hover shows, the system shall close the hover and do nothing else. | User, 2026-12-11 |
| NAV-44 | Event   | When a key closed the hover, the system shall show a hover again only when the pointer rests on another name. | User, 2026-12-11 |
| NAV-45 | Event   | When the pointer moves while a hover that the action `code.hover` opened shows, the system shall keep the hover. | User, 2026-12-11 |
| NAV-46 | Event   | When the text of the file changes or the terminal window loses the focus, the system shall close the hover. | User, 2026-12-11 |
| NAV-47 | Event   | When the user releases the mouse button after a selection of text in the hover, the system shall copy the selected text. | User, 2026-12-11 |
| NAV-48 | State   | While the note pane does not have the focus, or shows another version of the file (FILES-45), the system shall show no hover. | User, 2026-12-11 |
| NAV-49 | Optional | Where the server gives the hover as plain text, the system shall show it as it is, with no colors of a language. | User, 2026-12-11 |
