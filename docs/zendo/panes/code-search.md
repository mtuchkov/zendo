---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "panes.md"
prev: "code-keys.md"
next: "code-occurrences.md"
level: "the Symbols tab of the find panel: the uses, the implementations and the calls of a name, and the symbols of the project, from the language server"
note: "From the request of the user on 2026-12-11 in chat: the other searches of a language server, beyond the definition, the type, the implementations and the uses, are needed too. On 2026-12-11 the user decided: the places of a search of code show in the find panel, in a tab Symbols that only code opens, and a button adds the symbols of the dependencies, off by default. Approved by the user on 2026-12-11 in chat. Revision 2: on 2026-12-11 the user decided in chat that `code.references`, `code.callers` and `code.callees` open the Symbols tab only with more than one place, as `code.implementations` does (NAV-29, NAV-41); that the row of a plain use shows `·`, the name, the text of its line and its place (NAV-42); and that only the first indexing of the server holds the tab back (NAV-35). Implemented in zendo 0.163.0."
---

# Searches of code

Parent: [Panes and layouts](panes.md). Before: [Keys of code](code-keys.md). Next:
[Occurrences in code](code-occurrences.md). The server is in
[Language servers](../language-servers.md), the other actions in
[Code navigation](code-navigation.md).

The language server knows each name by its meaning, not by its text: a `new` of `Store` is not a
`new` of `Tab`, and a call through a trait leads to each implementation. The searches of this
document use that knowledge; the occurrences of a name in its file are in
[Occurrences in code](code-occurrences.md).

## The Symbols tab of the find panel

Each search of code that gives more than one place shows its places in the
[find panel](../find.md), in its own tab **Symbols**, in place of a search of the text (NAV-30).
The tab is there only when code opens the panel: the panel that `global.find` opens has its four
modes and no Symbols tab. Code opens the tab with the keys below; where `g r`, `g i`, `g c` or `g C`
finds only one place, that place opens at once, with no panel (NAV-41):

| Key   | Action                 | What the tab shows |
| ----- | ---------------------- | ------------------ |
| `g r` | `code.references`      | each use of the name under the cursor |
| `g i` | `code.implementations` | each implementation |
| `g c` | `code.callers`         | each function that calls the function under the cursor, at the place of the call |
| `g C` | `code.callees`         | each function that it calls, at the place of the call |
| `g s` | `code.symbols`         | the symbols of the project whose name matches the query that the user types |

The query line names what code asked, such as `uses of Store`; for `g s` it takes the query. Each
row shows the kind of the symbol as one letter, its name, its container or calling function, and
its place, such as `S  Store  zendo::docs  src/docs/store.rs:12`. A plain use has no kind and no
container from the server, so its row shows `·`, the name, the text of its line, and its place,
such as `·  Store  let s = Store::open(dir)?;  src/main.rs:9` (NAV-42). The preview of the panel
shows the place in its file, as for a match of the text. `enter` opens the place, as a move of the
[history](history.md) (NAV-29). `tab` goes to the other modes of the panel, which search the text,
and back to Symbols; the tab goes when the panel closes.

**Calls one level at a time.** `g c` or `g C` on the function where a call opened shows the next
level, so the user walks the tree of the calls one step at a time (NAV-33).

**Dependencies.** The button `[deps]` at the end of the query line of the Symbols tab, as the
button `[.*]` of [Find: regex](../find-regex.md), adds the symbols of the dependencies, as the
standard library and the crates; it is off when the panel opens (NAV-37).

**No server.** The tab searches through the server of the checkout of the active agent session.
During the first indexing of that server ([Code navigation](code-navigation.md)), the list says
so; a check after a save does not hold the tab back (NAV-40). Where no server is on, the keys of
code do nothing, as [Keys of code](code-keys.md) states.

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-29 | Event   | When the user runs `code.references`, `code.implementations`, `code.callers` or `code.callees` and the server gives more than one place, or runs `code.symbols`, the system shall open the find panel in its Symbols tab with the places, each with its kind, name, container or calling function and place, and the preview of the place. | User, 2026-12-11 |
| NAV-30 | State   | While the find panel was opened by `global.find`, the system shall show its four modes and no Symbols tab. | User, 2026-12-11 |

### Acceptance tests

The tests are in `tests/code_nav/code_search.rs` and use the mock language server.

**`the_uses_of_a_name_open_in_the_symbols_tab`** (mock agent; verifies NAV-29, NAV-30)

- Given a mock server that gives three uses of `Store`, and two callers of `open`.
- When the user presses `g r` on `Store`, closes the panel, presses `g c` on `open`, then opens the
  find panel with `global.find`.
- Then the panel shows the Symbols tab with the three uses, then with the two callers, each with
  its preview; `enter` opens the first; the panel of `global.find` shows four modes and no Symbols.

**`the_symbols_tab_finds_a_struct_and_the_dependencies_on_demand`** (mock agent; verifies NAV-29,
NAV-37)

- Given a mock server that gives `Store` of the project for the query `sto`, and `std::string`
  only with the dependencies.
- When the user presses `g s`, types `sto`, then clicks `[deps]`.
- Then the list shows `S  Store`, then also the symbol of `std`.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| NAV-32 | Ubiquitous | The system shall give the action `code.callers` the default key `g c`, `code.callees` the key `g C`, and `code.symbols` the key `g s`. | Design |
| NAV-33 | Event      | When the user runs `code.callers` or `code.callees` on the function where a place of calls opened, the system shall show the next level of calls. | Design |
| NAV-34 | Event   | When the user presses `tab` in the Symbols tab, the system shall go to the other modes of the panel, which search the text, and the Symbols tab shall stay until the panel closes. | User, 2026-12-11 |
| NAV-35 | State   | While the server of the active checkout is in its first indexing, the system shall say so in the list of the Symbols tab. | Design |
| NAV-37 | Event   | When the user clicks `[deps]` or runs its action in the Symbols tab, the system shall add or drop the symbols of the dependencies; the button shall be off when the panel opens. | User, 2026-12-11 |
| NAV-36 | Event      | When the user opens a symbol, a call or an occurrence, the system shall add the move to the navigation history (HIST-2). | User, 2026-12-11 |
| NAV-41 | Event      | When `code.references`, `code.implementations`, `code.callers` or `code.callees` gives exactly one place, the system shall open that place at once and shall not open the find panel. | User, 2026-12-11; NAV-6 |
| NAV-42 | Optional   | Where the server gives a place with no kind and no container, as a plain use of a name, the system shall show in its row `·`, the name, the text of its line of code, and the place `file:line`. | User, 2026-12-11 |
