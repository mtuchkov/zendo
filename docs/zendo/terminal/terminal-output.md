---
status: "draft"
revision: "7"
date: "2026-12-21"
parent: "terminal.md"
prev: "terminal-buttons.md"
next: "terminal-command-end.md"
level: "the result of the last command of a terminal: how zendo finds it, and how the user puts it into the chat of an agent session"
note: "Draft from the requests of the user on 2026-11-12. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. A child of terminal.md. Revision 2 changed TERM-25: a watched command also gives its output to the agent (terminal-watch.md, user, 2026-11-17). Revision 4 (user, 2026-11-18, in chat; not reviewed): TERM-26 and TERM-27 changed, TERM-74 to TERM-76 added. On 2026-12-01 the user approved the new text of TERM-36: a requirement names the action of the keymap, not its key. On 2026-12-01 the text of TERM-24 and 28 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. Revision 6 (2026-12-15, issue #238), to keep each document within two pages: rows TERM-34, TERM-35 and TERM-74 to TERM-77 moved unchanged to terminal-command-end.md. Revision 7 (2026-12-21, issue #216): TERM-78 added from the decision of the user of 2026-12-18 that the result of a command that zendo sends holds no echo of that command, also when its line wraps; auto-approved for the final review of the user (2026-12-21); it covers a block of several lines too."
---

# Terminal output

A command in a [terminal](terminal.md) fails, and the user wants an agent to see why. zendo keeps the
result of the last command of each terminal: the command, the exit code, and the output without ANSI
codes. In the input of a chat, `alt-o` puts the result of the terminal that the user viewed last into
the input, and does not send it. The user reads it, changes it if necessary, and presses `enter`. An
agent sees the output of a terminal only when the user puts it in, or when the user started the
command with `▶▶` ([Watched commands](terminal-watch.md)).

**Through the terminals.** The next `alt-o` replaces the inserted text with the result of the next
terminal, from the terminal viewed last to the terminal viewed first, and then from the start again.
A terminal without a result does not count. The result of a command that still runs is the output up
to that moment, marked as not complete.

**Long output.** Of a long output, zendo keeps the last 500 lines and tells how many lines it
dropped.

**The limits of a command.** zendo starts the shell as it is. A command ends when the terminal
becomes free, or earlier at the end mark that the shell of the user sends: see
[The end of a command](terminal-command-end.md).

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-23 | Ubiquitous | The system shall keep the result of the last command of each terminal: the command, the exit code, and the output. | User, 2026-11-12 |
| TERM-24 | Event      | When the user runs the action `chat.insert_output` in the input of a chat, the system shall put into that input the result of the terminal that the user viewed last, without sending it. | User, 2026-11-12 |
| TERM-25 | Ubiquitous | The system shall give the output of a terminal to an agent only when the user puts it into the input, or when the user watches the command for that agent (TERM-55). | Design; TERM-2; User, 2026-11-17 |
| TERM-26 | Event      | When the shell sends the OSC 133 command-end mark before the command ends by TERM-27, the system shall end the command at the mark, take the exit code from the mark, and take the output from the output-start mark, or from the moment when the command went into the shell when no output-start mark came. | User, 2026-11-12; User, 2026-11-18 |
| TERM-27 | Event      | When no program of the command runs in the terminal and the terminal was quiet for 300 ms, the system shall end the command, also while the shell sends OSC 133 marks, take as the result the output from the moment when the command went into the shell, and show the exit code as unknown. | User, 2026-11-12; User, 2026-11-18 |

### Acceptance tests

The tests are in `tests/sessions_term/terminal_output.rs`. They use `bash` with a `.bashrc` that
sends the marks as the shell with marks, and `/bin/sh` as the shell without marks.

**`alt_o_puts_the_result_into_the_input_and_does_not_send_it`** (terminal check; verifies TERM-23, TERM-24, TERM-25, TERM-26)

- Given the `F5` terminal with `bash` and a `.bashrc` of the user that sends the marks, where
  `echo zendo-out; false` ended, and the user in the input of a chat.
- When the user presses `alt-o`.
- Then the input holds the command, the exit code `1` and `zendo-out`, and not the prompt of the
  shell. The agent got no message.

**`a_shell_without_marks_gives_the_output_and_no_exit_code`** (terminal check; verifies TERM-27)

- Given the `F5` terminal with `/bin/sh`, where `alt-F5` ran a block `echo plain-out`.
- When the user presses `alt-q`, and `alt-o` in the input of the chat.
- Then the input holds `plain-out`, and shows the exit code as unknown.

**`alt_o_takes_the_terminal_viewed_last`** (terminal check; verifies TERM-24)

- Given the `F5` terminal where `echo first` ended, and a `[>]` terminal where `echo second` ended
  later. The user viewed `[>]`, and then `F5`.
- When the user presses `alt-o` in the input of a chat.
- Then the input holds `first`, and not `second`.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-28 | Event      | When the user runs the action `chat.insert_output` again before any other key, the system shall replace the inserted result with the result of the next terminal, in the sequence from the terminal viewed last to the terminal viewed first, and then from the start again. | User, 2026-11-12 |
| TERM-29 | State      | While the system goes through the terminals, the system shall skip each terminal that has no result. | Design |
| TERM-30 | State      | While a terminal runs a command, the system shall give the output up to that moment, and mark it as not complete. | Design |
| TERM-31 | Unwanted   | If no terminal has a result, then the system shall put nothing into the input, and shall tell the user. | Design |
| TERM-32 | Event      | When the output is longer than 500 lines, the system shall keep the last 500 lines, and shall tell how many lines it dropped. | User, 2026-11-12 |
| TERM-33 | Ubiquitous | The system shall put the result into the input as the command, the exit code, and the output without ANSI codes. | Design |
| TERM-78 | Ubiquitous | The system shall leave the echo of a command that it sends to the shell out of the result of that command (TERM-26, TERM-27), also when the command line wraps over more than one row of the terminal. | User, 2026-12-18 |
| TERM-36 | —          | Retired in revision 5: PANES-17 covers the key of `chat.insert_output`. | User, 2026-12-01 |

Tests that verify detailed requirements: `alt_o_again_goes_through_the_terminals`,
`a_command_that_runs_gives_output_that_is_not_complete`, `no_result_puts_nothing`,
`a_long_output_keeps_the_last_500_lines` in `tests/sessions_term/terminal_output.rs` (TERM-28 to
TERM-33).
`a_wrapped_command_leaves_no_tail_in_the_result`, `a_wrapped_command_over_three_rows_and_in_pieces`,
`a_command_wrapped_by_bash_3_2_leaves_no_tail_in_the_result`,
`a_command_that_fills_its_rows_in_bash_3_2_leaves_no_tail`,
`a_prompt_with_no_space_leaves_no_echo` and, for a block of several lines,
`a_block_of_three_lines_with_bracketed_paste_leaves_no_echo`,
`a_block_with_a_wrapped_line_with_bracketed_paste_leaves_no_echo`,
`a_block_of_three_lines_in_zsh_leaves_no_empty_lines`, `a_joined_block_of_three_lines_leaves_no_echo`,
`a_wrapped_joined_block_leaves_no_echo`, `a_block_after_a_prompt_with_no_space_leaves_no_echo`,
`marks_without_c_leave_no_echo_of_a_block` and `a_c_mark_leaves_the_output_of_a_block_as_it_is` in
`crates/zendo-runtime/src/session/output_tests.rs` verify TERM-78; `an_output_equal_to_the_end_of_the_command_stays`,
`an_output_equal_to_a_line_of_the_block_stays`, `the_empty_lines_of_a_joined_block_in_zsh_stay`,
`a_progress_row_that_is_not_the_end_of_the_command_stays` and
`a_progress_row_with_no_space_that_is_not_the_end_of_the_command_stays` verify its limit with
TERM-27: output that only looks like the end or a line of the command stays.

TERM-34, TERM-35 and TERM-74 to TERM-77, on the start of the shell and the end of a command, are in
[The end of a command](terminal-command-end.md), with the history of these requirements.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| One result is kept for each terminal. Is a history of more than one command necessary? | TERM-23 | User |

Revision 5 retired TERM-36: PANES-17 covers its key.
