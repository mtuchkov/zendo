---
status: "implemented"
approved: "2026-12-10"
revision: "3"
date: "2026-12-10"
parent: "panes.md"
prev: "code-hover.md"
next: "code-search.md"
level: "the keys of read mode in a code file whose language server is on: the keymap pane `code`, its keys as in vim, the sequences of keys"
note: "From the request of the user on 2026-12-10 in chat: the actions of code navigation may need keys as in vim for read mode, other than the keys of read mode, where the language server of the file is on. Approved by the user on 2026-12-10 in chat. Revision 2 (approved by the user on 2026-12-11 in chat): the rule of the keys of `code` in write mode (NAV-27). Revision 3 (2026-12-11, from the navigation history that the user approved): `ctrl-o` and `g g` are keys of `read` that `code` lets through, and `g` starts a sequence in read mode of every document. The user approved this text on 2026-12-11 in chat. Also approved by the user on 2026-12-11 in chat: where a sequence works (NAV-38), and a key alone of the user over the default sequences (NAV-39). Implemented in zendo 0.163.0."
---

# Keys of code

Parent: [Panes and layouts](panes.md). Before: [Hover in code](code-hover.md). The actions are in
[Code navigation](code-navigation.md) and [Hover in code](code-hover.md); the keymap is in
[Keys](keymap.md).

Read mode already moves as vim does: `h` `j` `k` `l`, `g` and `G`, `v` and `y`. In a code file whose
language server is on, read mode adds the keys of vim and of its language clients for code
navigation.

**The pane `code`.** The keymap gets the pane `code`. While the note pane shows a code file in read
mode and the server of its language is on, a key of `code` comes first, and every other key does
what it does in `read` (NAV-18). In every other file, and where the server is off or missing, read
mode keeps its keys. In write mode a key of `code` counts only when it types nothing (it has `ctrl`
or `alt`, or it is a function key such as `F12`) and no key of write mode, of the selection or of
`global` takes it, so typing and the keys of write mode stay as they are (NAV-27). A ctrl-click
works in write mode too.

**Sequences.** A key of the keymap can be a sequence of two keys, written with a space, as
`"g d"`. After the first key, the status bar shows it and the keys that can follow, until the
second key comes. `esc`, or a key that ends no sequence, drops the sequence and does nothing else
(NAV-19). There is no time limit, so a slow hand loses nothing. A sequence works in `read`,
`write`, `chat`, `transcript`, `tree`, `delta`, `tools` and `code`; in `write` and `chat` its first
key has `ctrl` or `alt`, or is a function key; a sequence anywhere else is a problem of the keymap (NAV-38). A key alone of
the user in `read`, as `g` of an older keymap file, wins over the default sequences of `code`
that start with it, also in a code file; two keys of the user that clash are a problem of the
keymap (NAV-39).

**Default keys.** As in vim with a language client:

| Key      | Action                   | What it does |
| -------- | ------------------------ | ------------ |
| `g d`    | `code.definition`        | the definition of the name; `F12` too |
| `g y`    | `code.type_definition`   | the definition of the type of the name |
| `g i`    | `code.implementations`   | the implementations of a trait or a method |
| `g r`    | `code.references`        | the list of the places that use the name |
| `K`      | `code.hover`             | the type and the documentation of the name |
| `ctrl-o` | `read.jump_back`         | one place back in the [history](history.md); a key of `read` that `code` lets through |
| `g g`    | `read.top`               | the top of the file |

In `code`, `g` starts a sequence, so the top of the file is `g g`, as in vim, and `K` shows the
hover in place of a selection up, which `shift-up` still does (NAV-20). The help (`?`) shows the
keys of `code` above the keys of `read` that stay.

## Architecturally significant requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-18 | State   | While the note pane shows a code file in read mode and the server of its language is on, the system shall take the keys of the keymap pane `code` first and the keys of `read` for every other action. | User, 2026-12-10 |
| NAV-19 | Ubiquitous | The system shall let a key of the keymap be a sequence of two keys, show the keys that can follow while a sequence waits, and drop the sequence on `esc` or on a key that ends none. | User, 2026-12-10 |

### Acceptance tests

The tests are in `tests/code_nav/code_keys.rs` and use the mock language server of
[Language servers](../language-servers.md).

**`g_d_opens_the_definition_only_where_the_server_is_on`** (mock agent; verifies NAV-18, NAV-19)

- Given a repository with `Cargo.toml`, `src/main.rs`, `src/store.rs` and `notes/a.md`, the choice
  of `rust` on, and a mock server that gives line 7 of `src/store.rs` for `Store`.
- When the user puts the cursor on `Store` in `src/main.rs` in read mode and presses `g`, then `d`;
  then opens `notes/a.md` and presses `g`, then `g`.
- Then after `g` the status bar shows `g` and the keys that can follow; after `d` a tab of
  `src/store.rs` is active on line 7; in `notes/a.md`, `g g` moves the cursor to the top, as `g`
  starts a sequence in read mode of every document (HIST-5).

**`a_key_that_ends_no_sequence_does_nothing`** (unit test; verifies NAV-19)

- Given the keymap pane `code` with its default keys.
- When the keys `g` and `x` come.
- Then no action runs, and the next `g d` runs `code.definition`.

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| NAV-20 | Ubiquitous | The system shall give the pane `code` the default keys `g d`, `g y`, `g i` and `g r` for the four actions of code navigation, `K` for `code.hover`, and the keys of `read` `ctrl-o` for `read.jump_back` and `g g` for `read.top`, which `code` lets through. | User, 2026-12-10; Design |
| NAV-27 | State | While the note pane shows a code file in write mode and the server of its language is on, the system shall take a key of the keymap pane `code` only when the key types nothing and no action of write mode, of the selection or of `global` has it. | User, 2026-12-11 |
| NAV-38 | Ubiquitous | The system shall run a sequence of two keys in the panes `read`, `write`, `chat`, `transcript`, `tree`, `delta`, `tools` and `code`, with a first key that has `ctrl` or `alt`, or is a function key, in `write` and `chat`, and report a sequence anywhere else as a problem of the keymap. | User, 2026-12-11 |
| NAV-39 | Ubiquitous | The system shall let a key alone of the user in `read` win over the default sequences of `code` that start with it, and report two keys of the user that clash as a problem of the keymap. | User, 2026-12-11 |
| NAV-21 | Ubiquitous | The system shall show the keys of the pane `code` in the help while the pane applies, above the keys of `read` that stay. | Design |
