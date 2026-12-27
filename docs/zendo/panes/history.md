---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "panes.md"
prev: "jumps.md"
next: "code-navigation.md"
level: "the navigation history of an agent session: which moves it keeps, how back and forward walk it through documents, notes and code"
note: "From the request of the user on 2026-12-11 in chat: the keys of navigation work in documents and notes too, with one history of navigation back and forth through the documents, one for each zendo session. On 2026-12-11 the user decided that the history stays after zendo quits, as the tabs do. Approved by the user on 2026-12-11 in chat. On 2026-12-11 the user decided that an open from the file tree, find or the notes list goes into the history, and back to a place whose tab is closed opens it again. The actions are `read.jump_back`, `read.jump_forward` and `read.follow_link`: `read.back` is the action of `esc`, and `read.jump_back` keeps the keymap files of the users (2026-12-11). The user approved this text on 2026-12-11 in chat. Implemented in zendo 0.163.0."
---

# Navigation history

Parent: [Panes and layouts](panes.md). Before: [Jumps](jumps.md). Next:
[Code navigation](code-navigation.md).

Each agent session (`F6` to `F10`) has one *navigation history*: the places that the user went to,
in order, through every kind of document, a note, a document of `docs`, a code file. Back and
forward walk it as in a browser or VS Code (HIST-1).

## What goes into the history

A *move* is a step of navigation; before it, zendo keeps the place that the user leaves, and after
it the place where the user lands (HIST-2):

- a link that opens another document, or a place of the same document ([Links](links.md),
  [Jumps](jumps.md));
- a definition, a type, an implementation or a use that [code navigation](code-navigation.md)
  opens, also from the list of places;
- an open of a document from the file tree, from find or from the notes list.

A place is the document, the line and the column of the cursor, and the first row on the screen.
Back to a place whose tab the user closed opens the tab again (HIST-3). A change between tabs that
are open and the moves of the cursor are no moves (Design).

## Back and forward

**Back** (`read.jump_back`) goes to the place before the current one: it makes the tab of that document
active, opens it in a new tab when no tab of the session shows it, and puts the cursor and the
first row where they were. **Forward** (`read.jump_forward`) goes the other way (HIST-3). A new move
after a step back drops the places ahead of it, as a browser does (HIST-4).

The keys, in read mode of every document:

| Key | Action |
| --- | ------ |
| `alt-left`, `ctrl-o` | `read.jump_back`: the place before |
| `alt-right` | `read.jump_forward`: the place after |
| `g d` | `read.follow_link`: the link under the cursor in a document or a note; the definition of the name in a code file ([Keys of code](code-keys.md)) |

Forward is not `ctrl-i` as in vim: most terminals send it as `tab`, the key of the next pane. `g d` needs the sequences of two keys of
[Keys of code](code-keys.md): in read mode of every document, `g` starts a sequence and the top of
the document is `g g` (HIST-5).

The back button `↩` of [Jumps](jumps.md) stays: it shows at the line where the last move landed,
while that place is the current one of the history, and a click on it is `read.jump_back`.

## Limits

The history keeps the last 100 places of a session (Design). It stays after zendo quits, in the
local state of the repository, as the tabs do (HIST-6). A place whose document is gone is skipped, and the
flash line says so once (HIST-7). A rename or a move of a file in zendo changes its places
(HIST-8). Each agent session keeps its own history: a move in one does not change another, and a
session comes back to its history when the user chooses it (HIST-1).

These requirements change JUMP-2 (back goes through the history of the session, not of the
document), JUMP-4, JUMP-5 and NAV-3 of [Jumps](jumps.md) and
[Code navigation](code-navigation.md).

## Architecturally significant requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| HIST-1 | Ubiquitous | The system shall keep one navigation history for each agent session, through every document, note and code file, and a move in one session shall not change the history of another. | User, 2026-12-11 |
| HIST-3 | Event      | When the user runs `read.jump_back` or `read.jump_forward`, the system shall make the tab of the place before or after the current one active, or open it in a new tab, and put the cursor and the first row where they were. | User, 2026-12-11 |

### Acceptance tests

The tests are in `tests/code_nav/history.rs`.

**`back_and_forward_go_through_documents_notes_and_code`** (mock agent and mock language server;
verifies HIST-1, HIST-3)

- Given a note `notes/a.md` with a link to `docs/b.md`, which has a link to `src/main.rs`, where
  `Store` has its definition in `src/store.rs`, and the choice of `rust` on.
- When the user follows both links, presses `g d` on `Store`, then `ctrl-o` three times, then
  `alt-right` twice.
- Then the cursor is in `src/store.rs`, `src/main.rs`, `docs/b.md`, `notes/a.md`, `docs/b.md` and
  `src/main.rs` in turn, each at the place where the user left it.

**`each_session_has_its_own_history`** (mock agent; verifies HIST-1)

- Given the same documents.
- When the user follows a link in agent session 1, chooses session 2, presses `ctrl-o`, and
  chooses session 1 again and presses `ctrl-o`.
- Then in session 2 nothing moves, and in session 1 the cursor goes back to the link.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| HIST-2 | Event      | When the user follows a link, makes a jump, opens a place of code navigation, or opens a document from the file tree, find or the notes list, the system shall add the place that the user leaves and the place where the user lands to the history of the session; a change between open tabs and a move of the cursor shall add nothing. | User, 2026-12-11; Design |
| HIST-4 | Event      | When the user makes a move after a step back, the system shall drop the places after the current one. | Design |
| HIST-5 | Ubiquitous | The system shall give `read.jump_back` the keys `alt-left` and `ctrl-o`, `read.jump_forward` the key `alt-right`, and `read.follow_link`, the opening of the link under the cursor, the sequence `g d`, in read mode of every document, with `g g` for the top. | User, 2026-12-11; Design |
| HIST-6 | Ubiquitous | The system shall keep at most 100 places in the history of a session, in the local state of the repository, so that the history stays after zendo quits. | User, 2026-12-11; Design |
| HIST-7 | Unwanted   | If the document of a place of the history is gone, then the system shall skip the place and say so once in the flash line. | Design |
| HIST-8 | Event      | When the user renames or moves a file in zendo, the system shall change the places of the file in every history. | Design |
