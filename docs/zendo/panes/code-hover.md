---
status: "approved"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "panes.md"
prev: "code-requests.md"
next: "code-keys.md"
level: "the hover in code: when the type and the documentation of a name show, where, and when they go"
note: "From the request of the user on 2026-12-10 in chat: as in VS Code, the type and the documentation of a name show when the mouse pointer rests on it. Approved by the user on 2026-12-10 in chat."
---

# Hover in code

Parent: [Panes and layouts](panes.md). Before: [Requests of code navigation](code-requests.md). Next: [Keys of code](code-keys.md). The server is
in [Language servers](../language-servers.md). The decision is
[ADR 0037](../../architecture/decisions/0037-language-servers-as-plugins.md).

**Show.** When the mouse pointer stops on a name in a code file of a language whose server is on,
and rests there for half a second, a *hover* shows over the code, under the name or above it where
the room below is too small (NAV-11). It holds what the server knows of the name: its signature or
its type in the colors of the language, then its documentation, rendered from its markdown as a
note in read mode. The cursor
does not move, and the text of the file does not change.

The action `code.hover` shows the hover of the name under the cursor, for the user who works with
the keys (NAV-12).

**Size.** The hover is at most as wide as the text column and at most half as high as the note
pane. A longer hover scrolls with the wheel while the pointer is on it (NAV-13).

**Go.** The hover goes when the pointer leaves the name and the hover, when the user presses a key,
clicks, or scrolls the code, and when the tab changes (NAV-14). The pointer can move from the name
into the hover, to scroll it or to select its text, and the hover stays.

**Nothing to show.** When the server knows nothing of the name, nothing shows, and the flash line
stays quiet: a pause of the pointer is no request of the user (NAV-15). While the server reads the
code, nothing shows either; the tab row shows its progress (NAV-4). A pause that the server answers
after the pointer moved on shows nothing (NAV-16).

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-11 | Event   | When the mouse pointer rests on a name in a code file of a language whose server is on for half a second, the system shall show the type and the documentation of the name that the server gives, over the code, with no move of the cursor. | User, 2026-12-10 |

### Acceptance tests

The tests are in `tests/code_hover.rs` and use the mock language server of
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
| NAV-14 | Event   | When the pointer leaves the name and the hover, the user presses a key, clicks or scrolls the code, or the tab changes, the system shall close the hover. | Design |
| NAV-15 | Unwanted | If the server knows nothing of the name, then the system shall show no hover and no message. | Design |
| NAV-16 | Event   | When the answer of the server comes after the pointer left the name, the system shall show nothing. | Design |
