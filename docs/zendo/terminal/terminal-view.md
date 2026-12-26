---
status: "implemented"
approved: "2026-11-18"
revision: "7"
date: "2026-12-15"
parent: "terminal.md"
prev: "shell-blocks.md"
next: "terminal-keys.md"
level: "the view of a terminal: the chat pane, the full screen, the keys to leave and to go to another session, the buttons"
note: "From the requests of the user on 2026-11-12, split from terminal.md; the user approved the requirements in the chat on 2026-11-14, with TERM-14 for the terminal buttons at the top of the right edge. Revision 5 (the user, 2026-11-17): TERM-15 marks the terminal in the chat pane as the active button, in the accent color. Revision 6 (the user, 2026-11-17): TERM-52 (`F5` goes through the terminals), TERM-53 and TERM-54 (the `[+]` button); the user approved them and marked the document implemented on 2026-11-18. On 2026-12-01 the user approved the new text of TERM-13, 19, 22, 38, 39, 41, 49 and 51: a requirement names the action of the keymap, not its key. On 2026-12-01 the text of TERM-52 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 7 (2026-12-15, issue #238), to keep each document within two pages: rows TERM-13, TERM-22 and TERM-39 moved unchanged to terminal-keys.md; rows TERM-14, TERM-15, TERM-48, TERM-53 and TERM-54 moved unchanged to terminal-buttons.md."
---

# Terminal view

**The chat pane.** A terminal shows in the chat pane, in place of the transcript and the input; the
other panes stay on the screen. The user types into the shell there. The terminal has the size of
the chat pane.

**The full screen.** `ctrl-o` makes the terminal full screen, with the bottom line of the session
view (see [Sessions](../sessions.md)). `ctrl-o` is not a toggle: on the full screen it goes to the
shell. The full screen ends when the user leaves the terminal; the next time, the terminal shows in
the chat pane again.

**Leave and go on.** `alt-q` leaves the terminal from both modes, and the command continues.
`alt-]` goes to the next agent session, and after the last one through the terminals: `F5`, then the
`[>]` terminals from the top, then the first agent session again. `alt-[` (`alt-}` on macOS) goes the same way back.
`F5` in a terminal goes to the next terminal that is open: `F5`, then the `[>]` terminals from the
top, then `F5` again. It shows the next terminal in the chat pane, also from the full screen.
The keys keep the view: in the chat pane they show the next item in the chat pane; on the full
screen they show the next session or terminal that runs on the full screen.
All other keys and paste go to the shell, except the keys that choose a session: see
[Keys of a terminal](terminal-keys.md).

**Buttons.** `F5` and the `[>]` buttons stand under the agent buttons, and `[+]` starts a new
terminal: see [Terminal buttons](terminal-buttons.md).

## Architecturally significant requirements

| ID      | Pattern | Requirement | Source |
| ------- | ------- | ----------- | ------ |
| TERM-37 | Event   | When the system shows a terminal, the system shall show it in the chat pane, and keep the other panes on the screen. | User, 2026-11-12 |
| TERM-38 | Event   | When the user runs the action `chat.handoff` while the chat pane shows a terminal, the system shall show that terminal on the full screen. | User, 2026-11-12 |
| TERM-41 | Event   | When the user runs the action `global.next_session`, the system shall show the next item of this sequence: the agent sessions, the `F5` terminal, the `[>]` terminals from the top, and then the first agent session again. | User, 2026-11-12; User, 2026-11-13 |
| TERM-49 | Event   | When the user runs the action `global.prev_session`, the system shall show the previous item of the sequence of TERM-41, and after the first agent session the last item. | User, 2026-11-13 |
| TERM-52 | Event   | When the user runs the action `global.terminal` while a terminal is in the chat pane or on the full screen, the system shall show in the chat pane the next item of this sequence: the `F5` terminal, the open `[>]` terminals from the top, and then the `F5` terminal again. | User, 2026-11-17 |
| TERM-51 | State   | While a session or a terminal is on the full screen, when the user runs the action `global.next_session` or `global.prev_session`, the system shall go to the next or the previous agent session or terminal that runs: it shall show one that runs on the full screen, and for an agent session without a Claude Code session it shall show the chat on that agent session. | User, 2026-11-13; User, 2026-11-14 |

### Acceptance tests

The tests are in `tests/sessions_term/terminal.rs`, with `/bin/sh` as the shell.

**`f5_goes_through_the_terminals`** (terminal check; verifies TERM-11, TERM-52)

- Given the `F5` terminal and two `[>]` terminals that run, and the focus on the note.
- When the user presses `F5` four times, then `ctrl-o`, and then `F5`.
- Then the chat pane shows `F5`, the first `[>]`, the second `[>]`, and `F5` again; after the last
  `F5` the chat pane shows the first `[>]`, and the full screen ends.

**`a_terminal_shows_in_the_chat_pane`** (terminal check; verifies TERM-37, TERM-40)

- Given a screen of 120 columns and 40 lines, and an answer with a shell block.
- When the user presses `alt-F5` on the block, and runs `stty size`.
- Then the chat pane shows the terminal, the note is on the screen, and the shell has the width of
  the chat pane, not 120.

**`ctrl_o_makes_the_terminal_full_screen`** (terminal check; verifies TERM-38, TERM-39, TERM-40, TERM-42)

- Given the `F5` terminal in the chat pane.
- When the user presses `ctrl-o`, runs `stty size`, presses `ctrl-o` again, presses `alt-q`, and
  then `F5`.
- Then after the first `ctrl-o` the shell has the size `39 120`; the second `ctrl-o` goes to the
  shell; after `F5` the terminal is in the chat pane and the note is on the screen.

**`alt_bracket_goes_through_the_terminals`** (terminal check; verifies TERM-41, TERM-49)

- Given the `F5` terminal and one `[>]` terminal that run, and the chat on agent session 5.
- When the user presses `alt-]` three times, and then the key of TERM-49 three times.
- Then the chat pane shows `F5`, then the `[>]` terminal, then agent session 1; and then the `[>]`
  terminal, `F5`, and agent session 5.

**`alt_bracket_keeps_the_full_screen`** (terminal check; verifies TERM-51)

- Given the `F5` terminal and one `[>]` terminal that run, and `F5` on the full screen.
- When the user presses `alt-]`, and then the key of TERM-49 two times.
- Then the full screen shows the `[>]` terminal, then `F5` again, and then zendo shows the chat on
  agent session 5, which has no Claude Code session.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-40 | Event      | When the area of a terminal changes, the system shall set the size of the terminal to the size of the new area. | Design |
| TERM-42 | Event      | When the user leaves a terminal that is on the full screen, or goes to a different terminal or session, the system shall stop the full screen mode of that terminal. | User, 2026-11-12 |
| TERM-19 | —          | Retired on 2026-12-01: PANES-17 covers the keys of the terminals. | User, 2026-12-01 |

TERM-13, TERM-22 and TERM-39, on the keys that go to the shell, are in
[Keys of a terminal](terminal-keys.md). TERM-14, TERM-15, TERM-48, TERM-53 and TERM-54, on the
buttons, are in
[Terminal buttons](terminal-buttons.md), with their tests.

Revision 3 changed TERM-51: the step leaves no agent session out. Retired on 2026-12-01: TERM-19,
which PANES-17 covers. Retired identifiers are never reused.
`the_linux_keymap_gives_alt_brackets_to_the_sessions` and
`the_mac_keymap_gives_alt_brace_to_the_previous_session` in `tests/ui_panes/keymap_hints.rs` verify
TERM-41 and TERM-49; `the_mac_and_linux_keymaps_differ_only_in_the_previous_session` verifies
PANES-17.
