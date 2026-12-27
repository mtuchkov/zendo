---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "terminal.md"
prev: "terminal-watch.md"
next: "terminal-mouse.md"
level: "what the agent gets from a watched command: push, pull, the marks of the messages of zendo, and the check-in"
note: "Split from terminal-watch.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Not reviewed by the user."
---

# What the agent gets from a watch

The buttons, the start and the end of a watch are in [Watched commands](terminal-watch.md). This
document states how the output of a watched command reaches the agent. See
[ADR 0018](../../architecture/decisions/0018-command-results-to-the-agent.md).

**Push** wakes the agent. zendo sends a message of zendo to the thread of the session when the
command ends, and with the new output after each progress interval while it runs. During a turn,
zendo keeps the output and sends one message when the turn ends. The message is marked as an
event of zendo, not as a question of the user.

**Pull** serves the agent in a turn. The tool `command_result` of the MCP server `zendo`
([zendo session](../zendo-session.md)) gives the new output, and can wait a short time for more.
Push and pull share one position in the output, so each line goes to the agent once. Long output
keeps the last 500 lines (TERM-32).

**The check-in.** A watch has no time limit. After each check-in interval (10 min by default),
zendo asks the agent whether the run goes well: how long the command runs, how long ago the last
output came, and the new output. The check-in comes also when the command prints nothing, so the
agent sees a command that hangs. The agent answers in the chat; it can end the watch with the tool
`end_watch`, for example for a dev server that runs well. It cannot stop the command.

## Architecturally significant requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-56 | Event      | When a watched command ends, the system shall send to the thread of its session, as a message of zendo, the command, the exit code and the output that the agent did not get yet. | User, 2026-11-17 |
| TERM-57 | State      | While a watched command runs, the system shall send its new output to the thread of its session after each progress interval in which new output came. | User, 2026-11-17 |
| TERM-58 | State      | While the agent of a session is in a turn, the system shall keep the output for that session and send it as one message when the turn ends. | User, 2026-11-17 |
| TERM-59 | Event      | When the agent calls the tool `command_result` of the MCP server `zendo`, the system shall return the output of the watched commands of its session that the agent did not get yet, and their state. | User, 2026-11-17 |
| TERM-60 | Ubiquitous | The system shall give each line of a watched command to the agent at most once, by push or by `command_result`. | User, 2026-11-17 |
| TERM-61 | Ubiquitous | The system shall mark each message of zendo in a thread so that the agent can tell it from a message of the user, and shall keep the output from closing the mark. | Design |
| TERM-70 | State      | While a watched command runs, the system shall send a check-in to the thread of its session after each check-in interval, with the run time, the time since the last output and the new output, and ask the agent whether the run goes well. | User, 2026-11-17 |

### Acceptance tests

The tests are in `tests/terminal_watch.rs`. They use the mock agent, and `bash` as the shell.

**`progress_goes_to_the_agent_while_the_command_runs`** (mock agent; verifies TERM-57)

- Given a progress interval of 1 s, and a watched block
  `echo a; sleep 2; echo b; sleep 2; echo c`.
- When the command runs to its end.
- Then the agent gets `a`, then `b`, then a message with the exit code `0` and `c`.

**`output_waits_for_the_end_of_the_turn`** (mock agent; verifies TERM-58)

- Given an agent in a turn that lasts 3 s, and a watched command that ends within 1 s.
- When the turn ends.
- Then the agent gets one message with the result, after the end of the turn.

**`push_and_pull_give_each_line_once`** (mock agent; verifies TERM-59, TERM-60)

- Given a watched command that printed `a` and `b`, and a push with `a`.
- When the agent calls `command_result`.
- Then the result holds `b` and not `a`, and the next push holds no `b`.

**`a_silent_command_gets_a_check_in`** (mock agent; verifies TERM-70)

- Given a check-in interval of 2 s, and a watched block `sleep 5`.
- When 3 s pass.
- Then the agent got one check-in with the run time and no output, and `sleep` still runs.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| TERM-64 | Event      | When the agent calls `command_result` with a wait, the system shall answer when the command ends, when new output comes, or when the wait ends, whichever is first. | User, 2026-11-17 |
| TERM-65 | Event      | When the system sends a message of zendo, the system shall show it in the chat as one line with the command, its state and the number of lines. | Design |
| TERM-66 | State      | While a session runs in Claude Code in a terminal, the system shall keep the output for that session and send it when the session comes back to the chat. | Design |
| TERM-69 | Ubiquitous | The system shall take the progress interval from the config, 30 s by default, and the check-in interval, 10 min by default. | User, 2026-11-17 |
