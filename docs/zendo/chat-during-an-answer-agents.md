---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "zendo.md"
prev: "chat-during-an-answer.md"
next: "background.md"
level: "how the messages during an answer and the stop differ for Claude and for Codex"
note: "Issue #83, from the decisions of the user on 2026-12-27. The shared behavior is in chat-during-an-answer.md; this document states only the difference of each agent (ADR 0046). CLAUDE-75 and CLAUDE-78 to CLAUDE-81 are new identifiers. It waits for the review of the user. Later on 2026-12-27: limit (a) says that Claude answers a message of the window right after the stop, as an answer of its own, and a turn that fails puts back as a stop does (contract of the adapter). Later on 2026-12-27 (C-11 of the review of #132): CLAUDE-78 leaves the text of `chat.steer_now` in the input, as the user worded it; it waits for the review of the user."
---

# Messages during an answer: each agent

Parent: [zendo](zendo.md). Previous: [Messages during an answer](chat-during-an-answer.md). Next:
[Background processes](background.md). The decision on the adapter of Claude is
[ADR 0055](../architecture/decisions/0055-zendo-ships-its-own-fork-of-the-claude-acp-adapter.md).

**Claude** steers through the adapter of zendo, which holds a message of `enter` and hands it to
Claude at the next tool step. For about 0.2 s after a hand-over, `ctrl-s` can still overtake that
message, and an `esc` then leaves it with Claude, which answers it right after the stop, as an
answer of its own (CLAUDE-77). When a tool call ends without its hook, such as after a refused
permission, the message waits for the end of the turn. zendo learns which messages a stop dropped
only from the report of the adapter; a turn that fails puts back the same way. With another
Claude adapter, such as an agent command of the user, every message waits for the end of the turn,
and `ctrl-s` says that the urgent send needs the adapter of zendo.

**Codex** reads a message at its next step, also while its commands run; `esc` leaves its commands
running, also the one in the foreground. Codex has no monitors and no workflows. Codex tells no
read of a message, so a message that Codex read just before a stop can come back into the input.

CLAUDE-75 and CLAUDE-81 are the differences of CLAUDE-34; CLAUDE-79 and CLAUDE-80 of INTER-1 and
INTER-7; CLAUDE-78 of INTER-8.

## Architecturally significant requirements

| ID        | Pattern  | Requirement | Source |
| --------- | -------- | ----------- | ------ |
| CLAUDE-75 | Optional | Where the agent is Claude, the system shall take as not read at a stop each message that the adapter of zendo reports as dropped, or, where the stop comes with no report, each message whose hand-over the adapter did not report. | User, 2026-12-27; proposed |
| CLAUDE-79 | Optional | Where the agent is Codex, when the user runs `chat.send` while the agent answers, the system shall give the message to Codex at once, so that Codex reads it at its next step, also before its running commands end. | User, 2026-12-27; proposed |
| CLAUDE-81 | Optional | Where the agent is Codex, the system shall take as not read at a stop each message after which Codex showed no new text and no new step, and shall leave each command of Codex running, also a command in the foreground. | Design; proposed |

### Acceptance tests

Tests: `tests/chat/chat_during_an_answer_agents.rs`, with the mock agent, which acts as the adapter
of zendo, as another Claude adapter, or as Codex.

**`esc_with_claude_puts_back_what_the_adapter_dropped`** (mock agent as the adapter of zendo;
verifies CLAUDE-75)

- Given a running turn, `a` handed over and `b` held by the adapter.
- When the user presses `esc`, and the adapter reports `b` as dropped.
- Then the input holds `b`, and `a` does not come back.

**`a_stop_without_a_report_puts_back_what_was_not_handed_over`** (unit test; verifies CLAUDE-75)

- Given a running turn, `a` handed over and `b` held by the adapter.
- When the user presses `esc`, and the stopped turn comes with no report of the adapter.
- Then the input holds `b`, and `a` does not come back.

**`claude_without_the_adapter_of_zendo_waits_for_the_end_of_the_turn`** (mock agent as another
Claude adapter; verifies CLAUDE-78)

- Given a running turn.
- When the user sends `a` with `chat.send`, and types `b` and runs `chat.steer_now`.
- Then nothing goes during the turn, `b` stays in the input, zendo says that the urgent send needs
  the adapter of zendo, and when the turn ends the agent gets `a`.

**`codex_reads_a_message_at_its_next_step`** (mock agent as Codex; verifies CLAUDE-79, CLAUDE-80)

- Given a running turn with a command that runs, and `b` in the queue.
- When the user sends `a` with `chat.send`, and later types `c` and runs `chat.steer_now`.
- Then Codex gets `a` at once, and then `b` and `c` in one message, while the command runs.

**`esc_with_codex_puts_back_what_got_no_answer`** (mock agent as Codex; verifies CLAUDE-81)

- Given a running turn with a command in the foreground, `a` sent and followed by new text, and `b`
  sent with no new text or step after it.
- When the user presses `esc`.
- Then the input holds `b`, `a` does not come back, and the command goes on.

The tests of the adapter of zendo with real Claude run in its own repository: the hold, the
hand-over, the order, the report of a drop, and the workflows that go on after `esc`.

## Detailed requirements

| ID        | Pattern  | Requirement | Source |
| --------- | -------- | ----------- | ------ |
| CLAUDE-78 | Unwanted | If the adapter of Claude does not announce that it holds messages for zendo, then the system shall treat Claude as an agent that cannot steer (INTER-8), leave the text of `chat.steer_now` in the input, and say that the urgent send needs the adapter of zendo. | Design; proposed |
| CLAUDE-80 | Optional | Where the agent is Codex, when the user runs `chat.steer_now`, the system shall send the waiting messages of `chat.send_now` and the text of the input in the order sent, after the messages of `chat.send` that Codex already holds. | Design; proposed |

CLAUDE-76 is reserved for a stop of a command of Codex that runs on after `esc`.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| A command of Codex in the foreground goes on after `esc`; offer a stop for it? Default: not now; the command ends by itself. | CLAUDE-81 | User |
| In the 0.2 s after a hand-over, send the urgent text at the priority "next"? Default: no; the limit stays. | INTER-7 | User |
