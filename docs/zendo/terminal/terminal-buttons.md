---
status: "implemented"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "terminal.md"
prev: "terminal-keys.md"
next: "terminal-output.md"
level: "the buttons of the terminals beside the chat: where they stand, their names and colors, and the `[+]` button"
note: "Split from terminal-view.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; terminal-view.md is implemented, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Terminal buttons

The view of a terminal, its full screen and its keys are in [Terminal view](terminal-view.md). This
document states the buttons of the terminals.

**Buttons.** Under the agent buttons `F6` to `F10` come a gap with a horizontal line, `F5`, and the
`[>]` buttons. Terminal buttons have the color of the text, whitish in a dark theme, so that they
differ from agent sessions at once. While a terminal shows in the chat pane, its button is the
active one, in the accent color, and no agent button is. Under the last terminal button comes
`[+]` while fewer than four `[>]` terminals are open: a click on it starts a new `[>]` terminal and
shows it in the chat pane.

```text
 F9
 F10
 ──
 F5
 [>]
 [+]
```

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-14 | Ubiquitous | The system shall show the terminal buttons on the right edge of the chat, first `F5`, then a `[>]` button for each open `[>]` terminal: while the agent buttons are on the right edge (NAMES-8), under them after a gap with a horizontal line; while the agent buttons are in the row above the chat header, from the top of the right edge with no line. | User, 2026-11-12; User, 2026-11-14 |
| TERM-48 | Unwanted   | If the keymap in effect gives the first terminal another key than `F5`, then the system shall name it `[>]`, as the other terminals. | User, 2026-11-13 |
| TERM-15 | Ubiquitous | The system shall show the terminal buttons in the color of the text of the theme, the button of the terminal in the chat pane in the accent color, and mark the session on the screen in the bottom line of the full screen. | User, 2026-11-12; User, 2026-11-17 |
| TERM-53 | State      | While fewer than four `[>]` terminals are open, the system shall show a `[+]` button under the last terminal button. | User, 2026-11-17 |
| TERM-54 | Event      | When the user clicks the `[+]` button, the system shall start a new `[>]` terminal and show it in the chat pane. | User, 2026-11-17 |

`play_button_and_terminal_buttons` in [Shell blocks](shell-blocks.md) verifies TERM-14.
`the_terminal_in_the_chat_pane_is_the_active_button` in `tests/sessions_term/session_names.rs`
verifies TERM-15. `the_plus_button_opens_a_new_terminal` in `tests/sessions_term/terminal.rs`
verifies TERM-53 and TERM-54.
`other_session_keys_name_the_buttons_0_to_4_and_the_terminal_by_its_mark` in
`tests/ui_panes/keymap_hints.rs` verifies TERM-48.

Retired in revision 3 of terminal-view.md: TERM-16 (a busy mark on the button of a terminal that
runs a command); the user removed the dots from the buttons on 2026-11-14. Retired identifiers are
never reused.
