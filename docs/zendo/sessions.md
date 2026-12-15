---
status: "draft"
revision: "13"
date: "2026-12-15"
parent: "zendo.md"
prev: "threads.md"
next: "sessions-view.md"
level: "Claude Code sessions that zendo runs: open, leave, states, up to five at a time"
note: "Draft from the requests of the user on 2026-11-12. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. Revision 12: SESSIONS-1 lets zendo take a quiet session back to the agent (back-to-the-agent.md, User, 2026-11-18). On 2026-12-01 the user approved the new text of SESSIONS-7 and 10: a requirement names the action of the keymap, not its key. Revision 13 (2026-12-15, issue #238), to keep each document within two pages: rows SESSIONS-7 to SESSIONS-12 and SESSIONS-16 moved unchanged to sessions-view.md."
---

# Sessions

A *Claude Code session* is a Claude Code process that zendo runs for one of its five agent sessions
(`F6` to `F10`, see [Threads](threads.md)), in a terminal of its own inside zendo. It keeps running
when the user goes back to zendo: one researches while the user discusses in another. See
[ADR 0005](../architecture/decisions/0005-sessions-in-own-terminals.md).

**Open and leave.** `ctrl-o` in the chat opens the Claude Code session of the active agent session
in a view of the whole screen: see [Session view](sessions-view.md).

**States.** Each running Claude Code session has one state, which Claude Code itself tells zendo:
*works*, *waits* (for an answer or a permission of the user), or *idle* (the turn ended). The
chat of the agent session and the bottom line of the session view show it. A session button
shows only `!`, while its session waits.
[Attention](attention.md) has the bell and the blinking button.

**One writer for a thread.** While a Claude Code session runs, a question in its chat goes to Claude
Code, not through ACP; Claude Code queues it while it works. The chat shows its prompts and answers
([Claude Code messages in the chat](cli-messages.md)). When the session ends, zendo opens the agent
session again.

A quiet session that the user left goes back to the agent of the chat by itself
([Back to the agent](back-to-the-agent.md)).

**Quit.** A Claude Code session lives while zendo runs; the conversation stays. If sessions run,
the first quit asks. With Codex, `ctrl-o` starts `codex resume` ([Codex in its terminal](codex-cli.md)).

## Architecturally significant requirements

| ID         | Pattern    | Requirement                                                                                                                    | Source           |
| ---------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------ | ---------------- |
| SESSIONS-1 | Event      | When the user leaves a Claude Code session, the system shall keep it running until it ends, zendo quits, or zendo takes the thread back to the agent (RETURN-1). | User, 2026-11-12; User, 2026-11-18 |
| SESSIONS-2 | Ubiquitous | The system shall run up to five Claude Code sessions at a time, one for each agent session.                                  | User, 2026-11-12 |
| SESSIONS-3 | Ubiquitous | The system shall run each Claude Code session in a terminal that zendo owns, without tmux, a multiplexer, or a server process. | User, 2026-11-12 |
| SESSIONS-4 | State      | While a Claude Code session runs, the system shall send the questions of the chat of its agent session to that Claude Code session, not to the agent. | User, 2026-11-12 |
| SESSIONS-5 | Event      | When the state of a Claude Code session changes, the system shall show the new state within 1 s.                              | Design           |
| SESSIONS-6 | Unwanted   | If the user quits zendo while a Claude Code session runs, then the system shall ask the user before it stops the sessions.     | Design           |

### Acceptance tests

The **mock command line** replaces `claude`. The tests are in `tests/sessions_term/sessions.rs`.

**`left_sessions_keep_running`** (mock command line; verifies SESSIONS-1, SESSIONS-2, SESSIONS-3)

- Given two agent sessions with session IDs.
- When the user opens and leaves the Claude Code session of each, waits, and opens the first again.
- Then two processes of zendo run, both counters grew, and the view shows the last counter.

**`chat_of_an_open_session_goes_to_claude_code`** (mock agent and mock command line; verifies SESSIONS-4)

- Given a running Claude Code session.
- When the user sends a question in its chat.
- Then the mock agent gets no prompt, and the mock command line gets the question.

**`state_shows_within_a_second`** (mock command line; verifies SESSIONS-5)

- Given a running Claude Code session that the user left.
- When the mock command line reports *waits*.
- Then within 1 s the session button shows *waits*.

**`quit_asks_while_sessions_run`** (mock command line; verifies SESSIONS-6, SESSIONS-19)

- Given a running Claude Code session.
- When the user quits zendo twice.
- Then zendo asks the first time, and stops the session and quits the second time.

## Detailed requirements

| ID          | Pattern    | Requirement                                                                                                                                         | Source           |
| ----------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| SESSIONS-13 | Event      | When a Claude Code session ends, the system shall open its agent session again, so that the chat shows the messages from Claude Code.               | Design           |
| SESSIONS-14 | Ubiquitous | The system shall show the state of each running Claude Code session in the bottom line of the session view, and shall show `!` on the session button only while the session waits for the user. | Design; User, 2026-11-14 |
| SESSIONS-17 | Unwanted   | If Claude Code does not report a state, then the system shall show *works* while the session prints and *idle* otherwise.                          | Design           |
| SESSIONS-18 | Ubiquitous | The system shall not change the settings files of Claude Code of the user, except the zendo section of SESSIONS-22.                                                                        | Design           |
| SESSIONS-19 | Event      | When the user quits again within 5 s of the question, the system shall stop each Claude Code session and quit.                                     | Design           |
| SESSIONS-20 | State      | While a Claude Code session runs, the system shall show its state at the end of the chat of its agent session, with a spinner while it works.      | User, 2026-11-12 |

SESSIONS-7 to SESSIONS-12 and SESSIONS-16, on the session view, are in
[Session view](sessions-view.md). Test of SESSIONS-20:
`chat_shows_the_state_of_its_claude_code_session` in `tests/sessions_term/sessions.rs`. SESSIONS-21
and SESSIONS-22, on what zendo tells the agent of a session, are in
[zendo session](zendo-session.md).

Retired in revision 4: SESSIONS-15 (zendo refused `ctrl-o` while the chat answered); [Hand-off during a turn](handoff.md) replaces it. Revision 11 changed SESSIONS-14: the buttons have no dots for *works* and *idle*. Revision 10 moved SESSIONS-21 and SESSIONS-22 to [zendo session](zendo-session.md).
