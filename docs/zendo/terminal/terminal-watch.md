---
status: "draft"
revision: "2"
date: "2026-12-15"
parent: "terminal.md"
prev: "terminal-command-end.md"
next: "terminal-watch-agent.md"
level: "watched commands: the play-and-watch button, what output goes to the agent, push and pull, the check-in, the end of a watch"
note: "Draft from the requests of the user on 2026-11-17. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. See ADR 0018. On 2026-12-01 the user approved the new text of TERM-55: a requirement names the action of the keymap, not its key. Revision 2 (2026-12-15, issue #238), to keep each document within two pages: rows TERM-56 to TERM-61, TERM-64 to TERM-66, TERM-69 and TERM-70 moved unchanged to terminal-watch-agent.md."
---

# Watched commands

The agent proposes a command, the user runs it, and the agent must see the output, also while the
command runs. A *watched command* gives the output to the agent without `alt-o`
([Terminal output](terminal-output.md)). The user still starts each command (TERM-2). See
[ADR 0018](../../architecture/decisions/0018-command-results-to-the-agent.md).

**Two buttons.** Each shell block shows two buttons ([Shell blocks](shell-blocks.md)):

`▶` (`F5`) puts the command into a terminal, as today. `▶▶` (`alt-F5`) runs it and *watches* it
for the agent session of the answer that holds the block. `▶` is the way to run a command without
a watch. Only the output of that command goes to
the agent, and only to that session; a typed command or a command of `▶` does not.

**Push, pull and the check-in.** zendo sends the output to the agent when the command ends and
while it runs, the agent can ask for it with the tool `command_result`, and a check-in asks the
agent whether a long run goes well: see [What the agent gets from a watch](terminal-watch-agent.md).

**The end.** A watch ends with the command, when the user clicks the line of the watch in the chat,
when the agent calls `end_watch`, or when zendo quits. The command continues after the watch. While a session runs in Claude Code
([Sessions](../sessions.md)), zendo does not type into it: the push waits for the chat.

`Run in zendo shell` on a question of the agent starts a watch too
([Questions of the agent](../questions.md), ASK-4).

**Safety.** Each watch starts with a choice of the user; the agent cannot start one. The output can
hold secrets and text that asks the agent to act. zendo sends it as data, and each command of the
agent waits for the user (ASK-2).

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-55 | Event      | When the user runs the action `global.terminal_run` or clicks `▶▶` on a shell block, the system shall run the command as TERM-21 does, and watch it for the agent session of the answer that holds the block. | User, 2026-11-17 |
| TERM-62 | Ubiquitous | The system shall end a watch only when its command ends, when the user or the agent stops the watch, or when zendo quits, and shall not stop the command at the end of a watch. | User, 2026-11-17 |

### Acceptance tests

The tests are in `tests/terminal_watch.rs`. They use the mock agent, and `bash` as the shell.

**`double_play_runs_and_sends_the_result_to_its_thread`** (mock agent; verifies TERM-55, TERM-56, TERM-61)

- Given an answer of agent session 2 with a block `echo zendo-$((40+2)); false`.
- When the user clicks `▶▶` on the block.
- Then the `F5` terminal shows `zendo-42`, and session 2 gets one message of zendo with the
  command, the exit code `1` and `zendo-42`. Session 1 gets nothing.

**`only_the_watched_command_goes_to_the_agent`** (mock agent; verifies TERM-25, TERM-55)

- Given an answer with a block `echo one`.
- When the user presses `F5` and `enter` on it, then types `echo two` and `enter`.
- Then the agent gets no message.

**`a_click_on_the_watch_line_stops_the_watch`** (mock agent; verifies TERM-62, TERM-67)

- Given a progress interval of 1 s, and a watched block `echo a; sleep 3; echo late`.
- When the agent got `a`, and the user clicks the line of the watch in the chat.
- Then the agent gets no `late`, and `late` shows in the terminal.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-63 | Ubiquitous | The system shall show a play-and-watch button `▶▶` after `▶` on the first line of each shell block. | User, 2026-11-17 |
| TERM-67 | Event      | When the user clicks the line of a watch in the chat, the system shall send the output that the agent did not get yet, and end the watch. | User, 2026-11-17 |
| TERM-71 | Event      | When the agent calls the tool `end_watch` of the MCP server `zendo` for a watch of its session, the system shall end the watch and show in the chat that the agent ended it. | Design |

TERM-56 to TERM-61, TERM-64 to TERM-66, TERM-69 and TERM-70, on what the agent gets from a watch,
are in [What the agent gets from a watch](terminal-watch-agent.md).
