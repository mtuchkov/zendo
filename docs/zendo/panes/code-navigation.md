---
status: "implemented"
approved: "2026-12-11"
revision: "5"
date: "2026-12-11"
parent: "panes.md"
prev: "history.md"
next: "code-requests.md"
level: "code navigation in the note pane: a ctrl-click or a key on a name opens its definition, its type, its implementations or its uses, the way back, the progress of the server"
note: "From the request of the user on 2026-12-10 in chat: navigation by a click in code to a struct, a trait, a variable and more, as in VS Code, through rust-analyzer; the progress of the server shows with a live animation; a file outside the checkout opens as any other file, and its tab has its color (TABS-6, TABS-22). On 2026-12-10 the user added: a name keeps its colors and format and gets no extra char, as a markdown link has, also in write mode; read mode of a code file needs keys of its own, as in vim (code-keys.md). Approved by the user on 2026-12-10 in chat. Revision 2 (approved by the user on 2026-12-11 in chat): what ends a request and what the flash line says move to code-requests.md, with NAV-7 and NAV-8 and the new NAV-22 to NAV-26. Revision 3 (2026-12-11): the way back goes through the navigation history (NAV-3, HIST-3), and `code.definition` has `g d` and `F12` (NAV-9). The user approved this text on 2026-12-11 in chat. Revision 4: on 2026-12-11 the user decided in chat that only the first indexing of a server, after it starts or starts again, holds navigation and the hover back, and the checks that the server runs after a save do not (NAV-40). Revision 5 (2026-12-11): on 2026-12-11 the user decided in chat that zendo turns the check of rust-analyzer after a save off, as zendo shows no diagnostics (issue #174), through the key `options` of an entry, the `initializationOptions` of its server (LSP-23), and that the first indexing ends when no work has been open for 3 s (NAV-50). The user approved revision 5 on 2026-12-11 in chat. Implemented in zendo 0.163.0."
---

# Code navigation

Parent: [Panes and layouts](panes.md). Before: [Navigation history](history.md). Next: [Requests of code navigation](code-requests.md). The keys are in
[Keys of code](code-keys.md). The server that knows the code is
in [Language servers](../language-servers.md). The decision is
[ADR 0037](../../architecture/decisions/0037-language-servers-as-plugins.md).

In a code file of a language whose server is on, a name leads to the place where it is defined, as
in VS Code: a struct, a trait, a function, a field, a variable, a macro.

**A name is no link.** A name keeps the colors of its language and its format. zendo adds no char
to it: a markdown link shows its brackets in write mode, a name shows none, in either mode (NAV-10).

**Open a definition.** A ctrl-click on a name, in read mode or in write mode, opens its definition
(NAV-1). A [link](links.md), such as a path in a comment, wins: where the text under the pointer is
a link, the ctrl-click opens the link, and only where no link is there zendo asks the server. In
read mode and in write mode, the action `code.definition` opens the definition of the name under the
cursor (NAV-2); its default key is `F12`, as in VS Code.

**More places.** Three more actions ask the server about the name under the cursor:

- `code.type_definition`: the definition of the type of a variable or an expression;
- `code.implementations`: the implementations of a trait, or of a method of a trait;
- `code.references`: each place that uses the name, with the definition.

**Where it opens.** A place in the open file is a [jump](jumps.md): the cursor moves, and the back
button `↩` leads back. A place in another file opens in a [tab](tabs.md), as a link does, with the
cursor on the name (TABS-1, TABS-2). A file outside the checkout, as one of `~/.cargo/registry`,
opens as any other file, and its tab has its color (TABS-6, TABS-22).

**More than one place.** When the server gives more than one place, zendo shows them in the Symbols
tab of the find panel, with the preview of each ([Searches of code](code-search.md), NAV-6).

**The way back.** `read.jump_back` goes back one place of the [navigation history](history.md), also
into another tab: from a definition that opened a tab, it makes the tab of the name active again, at
its place (NAV-3).

**The first indexing.** A server reads the whole code when it starts or starts again: its *first
indexing*, a minute or more in a large repository. Meanwhile the right end of the tab row shows the
server with a live animation and its progress, such as `⠹ rust-analyzer 42%` (NAV-4). Only the first
indexing holds a request back; a check that the server runs after a save, as `cargo check` of
rust-analyzer, does not (NAV-40). It ends when no work has been open for 3 s (NAV-50); zendo
turns the checks of rust-analyzer, at its start and after a save, off (LSP-23). A request waits and opens its place when the answer comes; what ends a request that waits, and what the flash line says, is in
[Requests of code navigation](code-requests.md). Where the server is off or missing, a ctrl-click
on a name does what it did before (LSP-3, LSP-4).

## Architecturally significant requirements

| ID    | Pattern | Requirement | Source |
| ----- | ------- | ----------- | ------ |
| NAV-1 | Event   | When the user ctrl-clicks a name that is no link in a code file of a language whose server is on, in read mode or in write mode, the system shall open the definition of the name. | User, 2026-12-10 |
| NAV-2 | Event   | When the user runs the action `code.definition`, `code.type_definition`, `code.implementations` or `code.references` on a name in a code file, the system shall open the place that the server gives. | User, 2026-12-10 |
| NAV-3 | Event   | When the user runs the action `read.jump_back` after a definition opened a tab, the system shall go back through the navigation history of the agent session (HIST-3) and make the tab of the name active again, at its place. | User, 2026-12-10; HIST-3 |
| NAV-4 | State   | While the server of the active checkout reads the code, the system shall show the name of the server, a live animation and its progress at the right end of the tab row. | User, 2026-12-10 |

### Acceptance tests

The tests are in `tests/code_nav/code_navigation.rs` and use the mock language server of
[Language servers](../language-servers.md).

**`a_ctrl_click_on_a_name_opens_its_definition_in_a_tab`** (mock agent; verifies NAV-1, NAV-3)

- Given a repository with `Cargo.toml`, `src/main.rs` and `src/store.rs`, the choice of `rust` on,
  and a mock server that gives line 7 of `src/store.rs` for the name `Store` in `src/main.rs`.
- When the user ctrl-clicks `Store` in `src/main.rs`, then runs `read.jump_back`.
- Then a tab of `src/store.rs` opens with the cursor on line 7, and after the back the tab of
  `src/main.rs` is active with the cursor on `Store`.

**`each_action_asks_the_server_for_its_place`** (mock agent; verifies NAV-2)

- Given the same repository and a mock server with one place for each kind of request.
- When the user runs each of the four actions on a name.
- Then each action opens the place that the mock server gives for its kind.

**`the_progress_of_the_server_shows_in_the_tab_row`** (mock agent; verifies NAV-4)

- Given a mock server that reports its progress at 42% and does not finish.
- When the user opens `src/main.rs` and ctrl-clicks a name.
- Then the right end of the tab row shows `rust-analyzer 42%`, its animation changes between two
  frames, and no place opens.

## Detailed requirements

| ID    | Pattern | Requirement | Source |
| ----- | ------- | ----------- | ------ |
| NAV-5 | Event   | When the user ctrl-clicks a link in a code file, the system shall open the link and shall not ask the server. | LINK-1 |
| NAV-6 | Event   | When the server gives more than one place, the system shall show them in the Symbols tab of the find panel, with the preview of each, and open the place that the user chooses. | User, 2026-12-11 |
| NAV-9 | Ubiquitous | The system shall give the action `code.definition` the default keys `g d` and `F12`. | Design; NAV-20 |
| NAV-10 | Ubiquitous | The system shall show a name in a code file in the colors of its language and its format, and add no char to it, in read mode and in write mode. | User, 2026-12-10 |
