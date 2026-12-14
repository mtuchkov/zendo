---
status: "approved"
approved: "2026-11-19"
revision: "6"
date: "2026-12-14"
parent: "zendo.md"
prev: "terminal/terminal.md"
next: "project-structure.md"
level: "how zendo calls the user back when a turn of an agent or a command of a terminal ends: the bell, the blinking button, the sound button"
note: "From the requests of the user on 2026-11-12 and 2026-11-14. Approved by the user on 2026-11-14. On 2026-11-18 the user moved the branch left of the buttons (ATTN-7). It answers the open point on the bell in sessions.md. Revision 5, after the code review of 2026-11-19: `/new` with no text is no question (ATTN-5); approved by the user on 2026-11-19. Revision 6 (decision of the user on 2026-12-13, issue #252): ATTN-13, the blink at the end of the turn of a fork; it waits for the review of the user in the pull request of #252."
---

# Attention

When a long task of an agent session or a terminal stops while the user is elsewhere, the terminal
bell rings once, and the button of the session blinks until the user looks at it.

**What stops.** A *turn* ends in three cases:

- The answer of the agent in the chat of an agent session ends (see [Claude](claude.md)).
- A Claude Code session goes from *works* to *idle* or *waits* (see [Sessions](sessions.md)). Only
  a state that a hook of Claude Code reports counts: the start of Claude Code and quiet output do
  not ring.
- A command in a terminal ends, and the shell shows its prompt again (see [Terminal](terminal/terminal.md)).

An answer that the user stopped, an answer with a question in the queue after it, and the end of
a process do not count.

**Seen.** The user *sees* a session while its view, or the chat on that agent session, is on the
screen and the terminal has the focus (from the focus events of the terminal; without them, always).
The user sees a fork while the terminal has the focus and one of these is on the screen: the chat
of its parent with the tab of the fork open, or the terminal of the fork. A turn that the user sees
rings nothing and blinks nothing.

**The blink.** The button fades to the accent color and back each 2 s; a button in the accent
color fades to the second accent. The buttons in the chat and in the bottom line of
the session view blink. While they are not on the screen, the top line shows each session that
blinks, left of the sound button. The blink stops when the user sees the session.

**Forks.** The end of the answer of a [fork](forks.md) is no turn of ATTN-1 and ATTN-2: it rings
nothing. Its turn in its terminal (FORK-20) is a turn of that terminal: the bell follows the
terminal (ATTN-1), also while the tab of the fork is open, and the blink follows whether the user
sees the fork (ATTN-13), in place of ATTN-2.

**The sound button.** `[sound]` is left of the name of the git branch in the top line. A click turns
the bell off (the button is struck through) or on, and saves `sound` in `~/.zendo/config.toml`. The
sound does not depend on the terminal: on a Mac, zendo plays a system sound itself, so the user
hears it also where the bell of the terminal is off. Over SSH and on other systems zendo rings the
terminal bell, and the terminal decides what the user hears.

## Architecturally significant requirements

| ID     | Pattern  | Requirement | Source |
| ------ | -------- | ----------- | ------ |
| ATTN-1 | Event    | When a turn ends while the user does not see its session, the system shall play its sound once, where the sound is on. | User, 2026-11-12 |
| ATTN-2 | Event    | When a turn ends while the user does not see its session, the system shall blink the button of that session. | User, 2026-11-12 |
| ATTN-13 | Event   | When the answer of a fork, or its turn in its terminal, ends while the user does not see the fork, the system shall blink the button of its parent agent session while the chat of the parent is not on the screen, and the tab of the fork while it is, until the user sees the fork or the fork closes. | User, 2026-12-13 |
| ATTN-3 | State    | While a button blinks, the system shall change its background color smoothly from its color to the accent color and back, with a period of 2 s and at least 20 shades in each period. | User, 2026-11-12 |
| ATTN-7 | Ubiquitous | The system shall show the sound button `[sound]` right of the name of the git branch in the top line: in the blue of the theme while the sound is on, in the gray of the theme while it is off. | User, 2026-11-12; User, 2026-11-14; User, 2026-11-18 |
| ATTN-8 | Event    | When the user clicks the sound button, the system shall turn the sound off or on and save the setting `sound` in `~/.zendo/config.toml`. | User, 2026-11-12 |

### Acceptance tests

The tests are in `tests/sessions_term/attention.rs`, with the mock command line of
[Sessions](sessions.md) and `/bin/sh`.

**`a_claude_code_turn_rings_and_blinks_while_the_user_is_away`** (mock command line; verifies ATTN-1, ATTN-2, ATTN-4, ATTN-6)

- Given a Claude Code session of agent session 1, and the chat on agent session 2.
- When Claude Code starts, and then its hooks report *works* and *idle*.
- Then the start rings nothing, the turn rings once and blinks `F6`, and the chat of agent session 1
  stops the blink.

**`a_turn_on_the_screen_rings_only_without_the_focus`** (mock command line; verifies ATTN-1, ATTN-2, ATTN-4, ATTN-11)

- Given the session view on the screen.
- When a turn ends with the focus, a turn ends without it, and the focus comes back.
- Then only the second turn rings and blinks, and the focus stops the blink.

**`the_end_of_a_terminal_command_rings_and_blinks`** (terminal check; verifies ATTN-1, ATTN-2)

- Given the `F5` terminal that runs `sleep 1`, and the user back in zendo.
- When the command ends.
- Then the bell rings once and `F5` blinks.

**`the_end_of_a_chat_answer_rings_and_blinks`** (unit test of the events; verifies ATTN-1, ATTN-2, ATTN-5)

- Given the chat on agent session 1.
- When answers of agent session 3 end, stopped and normal, and one of agent session 1 ends.
- Then only the normal end in session 3 rings and blinks `F8`.

**`a_blinking_button_fades_to_the_accent_and_back`** (unit test of the frame; verifies ATTN-3)

- Given the `F7` button in the second accent color.
- When it blinks, with a frame each 100 ms.
- Then each frame has a new shade: the accent after 1 s, its own color after 2 s.

**`the_end_of_a_fork_blinks_its_parent_and_then_its_tab`** (unit test of the frame; verifies ATTN-13)

- Given fork `0-0` of agent session 1, and the chat on agent session 2.
- When its answer ends, the user chooses agent session 1, and then the tab of `0-0`.
- Then `F6` blinks, then the tab of `0-0`, and then nothing.

**`the_sound_button_turns_the_bell_off_and_saves_it`** (unit test of the frame; verifies ATTN-7, ATTN-8, ATTN-1)

- Given the branch `main` in the top line.
- When the user clicks `[sound]`, a turn ends, and the user clicks again.
- Then `[sound]` is right of `main`; after the first click it is struck through, the config has
  `sound = false`, and the turn only blinks; after the second, `sound = true`.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| ATTN-4  | Event      | When the user sees a session whose button blinks, the system shall stop the blink within 0.5 s. | Design |
| ATTN-5  | Unwanted   | If the user stopped the answer, or a question waits in the queue after it, then the system shall not ring and shall not blink. `/new` with no text is no question (HISTORY-9). | Design |
| ATTN-6  | Unwanted   | If no hook of Claude Code reported the change of the state, then the system shall not take it as the end of a turn. | Design |
| ATTN-9  | Optional   | Where `~/.zendo/config.toml` has `sound = false`, the system shall start with the sound off; without the setting, with the sound on. | User, 2026-11-12 |
| ATTN-10 | State      | While the session buttons are not on the screen, the system shall show each session that blinks in the top line, left of the sound button, and open it on a click. | Design |
| ATTN-11 | Ubiquitous | The system shall take the focus from the focus events of the terminal, and take a terminal without focus events as one that has the focus. | Design |
| ATTN-12 | Optional   | Where zendo runs on macOS and not over SSH, the system shall play the sound of ATTN-1 itself, with a system sound; elsewhere, or if the player does not start, the system shall ring the terminal bell. While the [music](lofi.md) plays, its chime takes the place of this sound (LOFI-13). | User, 2026-11-14 |

Tests: `a_blinking_session_shows_in_the_top_line_while_the_chat_is_closed` (ATTN-10),
`the_config_sets_the_sound` (ATTN-9), `sound_goes_into_the_config_and_back` (ATTN-8, ATTN-9), and the
tests of `pulse` and `mix` in `src/ui/theme_tests.rs` (ATTN-3), and the tests of
`src/runtime/terminal_sound_tests.rs` (ATTN-12), and `a_closed_fork_ends_its_blink` (ATTN-13).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| zendo reads the state of a terminal each 0.25 s, so a command that ends sooner may not ring. Is that acceptable? | ATTN-1 | User |
| The sound button has no key yet. Should a key of the keymap turn the sound off and on? | ATTN-8 | User |
