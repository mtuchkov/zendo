---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "terminal.md"
prev: "terminal-output.md"
next: "terminal-watch.md"
level: "how a terminal starts its shell, and how zendo finds the end of a command, with and without the OSC 133 marks of the shell"
note: "Split from terminal-output.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Not reviewed by the user."
---

# The end of a command

The result of the last command, and how the user puts it into a chat, are in
[Terminal output](terminal-output.md), with TERM-26 and TERM-27 for the end of a command. This
document states how the shell starts, and the details of the end of a command.

**The limits of a command.** zendo starts the shell as it is: it gives the shell no startup file
and no variable for its startup files, so that an endpoint security product does not see a change of
the shell configuration ([ADR 0018](../../architecture/decisions/0018-shells-start-as-they-are.md)).
A command ends when the terminal becomes free (no program of the command runs, and the terminal was
quiet for 300 ms); the exit code is then unknown. This rule holds also while the shell sends OSC 133
marks, so that marks that are not complete do not hold a command forever. When the shell of the user
sends the marks itself (a shell integration of the user), the end mark ends the command earlier and
gives the exit code, and a new prompt ends a command whose end mark got lost.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-34 | —          | Retired in revision 3: zendo loads no script into the shell. Replaced by TERM-77. | User, 2026-11-18 |
| TERM-35 | Ubiquitous | The system shall not show the OSC 133 marks on the screen of the terminal. | Design |
| TERM-77 | Ubiquitous | The system shall start the shell of a terminal as it is: without a startup file of zendo, and without a change to the variables that select the startup files of the shell (`ZDOTDIR`, `ENV`, `BASH_ENV`). | User, 2026-11-18; ADR 0018 |
| TERM-74 | Unwanted   | If the OSC 133 prompt-start or command-line mark comes while a command runs, then the system shall end the command with the output up to the mark, and shall show the exit code as unknown. | User, 2026-11-18 |
| TERM-75 | Event      | When the command-end mark comes after the command ended by TERM-27 and before the next command, the system shall give the result the exit code of the mark. | Design, 2026-11-18 |
| TERM-76 | Ubiquitous | The system shall start the shell of a terminal without the variable `VTE_VERSION`, because the terminal of zendo is not a VTE terminal and `vte.sh` would add marks that a prompt of the user can break. | User, 2026-11-18 |

Tests that verify detailed requirements: `bash_starts_as_it_is`, `zsh_starts_as_it_is` and
`fish_starts_as_it_is` in `tests/sessions_term/terminal_output.rs` (TERM-77);
`a_c_mark_without_d_ends_when_the_terminal_is_quiet`,
`a_b_mark_without_c_ends_when_the_terminal_is_quiet`, `an_a_mark_in_the_output_ends_the_command`,
`a_b_mark_in_the_output_ends_the_command` and
`marks_without_c_end_a_quiet_command_and_a_late_d_gives_the_exit_code` in
`crates/zendo-runtime/src/session/output_tests.rs`, and `a_shell_gets_no_vte_version` in `crates/zendo-runtime/src/session/pty_tests.rs`
(TERM-27, TERM-74 to TERM-76).

## History

Revision 2 of terminal-output.md changed TERM-34: the POSIX shells get the marks too, so that a
command that prints nothing for a long time does not end before its end.

Revision 3 retired TERM-34 and added TERM-55, TERM-77 since revision 5: CrowdStrike Falcon killed
zendo together with the zsh that zendo started with its own `ZDOTDIR` (ADR 0018). A command of the
shell that prints nothing for a long time and starts no program (a loop of the shell) can now end
before its end.

Revision 4 made TERM-27 hold also with marks, and added TERM-74 to TERM-76: with `VTE_VERSION` of
the terminal of the user, `vte.sh` sent the output-start mark from `preexec`, the prompt of the user
dropped the end mark, and zendo waited for the end of each command forever.

Revision 5 renamed TERM-55 of terminal-output.md to TERM-77, because
[Watched commands](terminal-watch.md) had TERM-55 first.
