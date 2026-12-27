---
status: "draft"
approved: "2026-11-18"
revision: "5"
date: "2026-12-27"
parent: "zendo.md"
prev: "interactivity.md"
next: "background-line.md"
level: "the background processes of the agent and of Claude Code: that they still run, which ones, their end, their stop, and the quit"
note: "Draft from the request of the user on 2026-11-18 in chat: show that background processes still run, and which ones; much asked for. It replaces ACT-12, INTER-4 and INTER-12, which are retired. Approved by the user on 2026-11-18. Revision 2, draft from the user on 2026-11-18 in chat: the line counted processes that it did not show and an MCP server; quit again did not quit; a click on the mark shall open the list of all processes (BG-11, BG-12, BG-4, BG-5). Revision 2 approved by the user on 2026-11-18. Revision 3 (user, 2026-11-18, in chat; the text waits for the review of the user): BG-13 and BG-14, no `ps` and no signal 0 (ADR 0023). Revision 4 (2026-12-15, issue #238), to keep each document within two pages: rows BG-6 to BG-8, BG-11 and BG-12 moved unchanged to background-line.md; rows BG-5, BG-13 and BG-14 moved unchanged to background-tree.md. Revision 5 (2026-12-27, issue #94): BG-15, the agent learns that the user stopped its process; the text waits for the review of the user."
---

# Background processes

The agent often starts a command that goes on after its step, such as a dev server, a watch, a
long test run or a monitor. The user must see at any time that such a process still runs, and which
one, also after the turn ended. zendo finds these processes itself, in the processes that it
started: the agent and each Claude Code session
([ADR 0016](../architecture/decisions/0016-background-processes-from-the-process-tree.md)). So this
works on ACP v1 and v2, in a Claude Code session, and with each agent. How zendo reads its tree, and
which processes count, are in [Process tree of the background processes](background-tree.md).

**What counts.** A background process is a command of the agent or of Claude Code that still runs
when no step runs it: its step ended, or it was started in the background.

**The background line.** While a background process of the agent session runs, the chat pane shows
one line above the chat input with the command and the time of each process, also between turns:
`⏵ 2 running · npm run dev 12 min · cargo watch -x test 3 min`. The line, the list of all processes,
the number on the session buttons and the end of a process are in
[Background line](background-line.md).

**Stop one.** `×` at a name in the background line, or `x` on its step in the transcript, stops only
that process and the processes that it started; the turn and the agent go on. zendo asks the
process to end, and ends it by force when it does not end within 5 s (Design).

**When the agent goes.** Background processes can outlive the agent: when the agent stops or a
Claude Code session ends, zendo keeps them in the line until they end. When zendo goes back from a
Claude Code session to the agent ([Back to the agent](back-to-the-agent.md)), the processes stay.

**Quit.** When the user quits zendo while background processes run, zendo asks first, as for the
terminals (SESSIONS-6): stop them, or leave them running. The default answer stops them (User,
2026-11-18). The quit key a second time also stops them and quits.

## Architecturally significant requirements

| ID   | Pattern    | Requirement | Source |
| ---- | ---------- | ----------- | ------ |
| BG-1 | State      | While a background process of the agent or of a Claude Code session of an agent session runs, the system shall show its command and its time in one background line of the chat of that session, also between turns. | User, 2026-11-18 |
| BG-2 | Ubiquitous | The system shall find the background processes in the processes that zendo started for the agent and for each Claude Code session, with each agent and on each ACP version. | User, 2026-11-18; Design |
| BG-3 | Event      | When the user stops one background process, the system shall end only that process and the processes that it started, and the turn and the agent shall go on. | User, 2026-11-18 |
| BG-4 | Unwanted   | If background processes run when the user quits zendo, then the system shall ask the user whether to stop them or to leave them running, with stop as the default answer. | User, 2026-11-18 |

### Acceptance tests

Tests: `tests/sessions_term/background.rs`, with the mock agent and the mock command line. Each test
starts real child processes in a folder of its own.

**`a_background_process_shows_after_the_turn`** (mock agent; verifies BG-1, BG-2)

- Given a turn of the mock agent with a step that starts `sleep 60` and leaves it running.
- When the turn ends.
- Then the background line shows `⏵ 1 running · sleep 60` and its time, and the next draw still
  shows it.

**`a_claude_code_session_shows_its_background_process`** (mock command line; verifies BG-1, BG-2)

- Given a mock command line that starts `sleep 60` in a process group of its own.
- Then the chat of its agent session shows the background line with `sleep 60`.

**`one_process_stops_and_the_turn_goes_on`** (mock agent; verifies BG-3)

- Given a running turn, and two background processes of the agent.
- When the user clicks `×` at the first one.
- Then the first process and its children end, the second one runs, and the turn still runs.

**`quit_asks_about_background_processes`** (mock agent; verifies BG-4)

- Given one background process of the agent.
- When the user quits zendo.
- Then zendo asks whether to stop it or to leave it running, and `enter` stops it.

**`quit_again_stops_background_processes`** (mock agent; verifies BG-4)

- Given one background process of the agent, and the question of the quit.
- When the user presses the quit key again.
- Then zendo stops the process and quits.

Detailed tests: `a_group_runs_while_its_leader_runs` (BG-10, BG-14) in `crates/zendo-runtime/src/procs/linux_tests.rs`.
`the_agent_learns_that_the_user_stopped_a_process` (BG-15) in
`crates/zendo-core/src/core/agent/background_work/background_tests.rs`.

## Detailed requirements

| ID   | Pattern    | Requirement | Source |
| ---- | ---------- | ----------- | ------ |
| BG-9 | Unwanted   | If a stopped process does not end within 5 s, then the system shall end it by force. | Design |
| BG-10 | State     | While a background process runs after its agent stopped or its Claude Code session ended, the system shall keep it in the background line until it ends. | Design |
| BG-15 | Event     | When a background process that the user stopped ends, the system shall tell the agent of its thread that the user stopped it, before the text of the next question that zendo sends to that agent in the thread. | Issue #94 (AT-37) |

BG-6 to BG-8, BG-11 and BG-12, on what the user sees, are in [Background line](background-line.md).
BG-5, BG-13 and BG-14, on the process tree, are in
[Process tree of the background processes](background-tree.md).

Retired: ACT-12 (the background line on ACP v2 only), INTER-4 and INTER-12 (the stop of one task on
ACP v2 only), because BG-1 to BG-3 cover them on every version (User, 2026-11-18).

## Open points

None. The user answered the open points on 2026-11-18.
