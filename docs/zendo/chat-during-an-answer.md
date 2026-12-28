---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "zendo.md"
prev: "interactivity.md"
next: "chat-during-an-answer-agents.md"
level: "what the user can send while the agent answers, the three ways to send, and the stop; the behavior that all agents share"
note: "Issue #83. The three ways to send and the stop, from the decisions of the user on 2026-12-27; INTER-1, INTER-6 and INTER-8 moved unchanged from interactivity.md; INTER-7, INTER-13 and INTER-14 moved from interactivity.md with a new text; CLAUDE-66 and CLAUDE-34 moved from chat.md with a new text; CLAUDE-72 to CLAUDE-74, CLAUDE-77 and CLAUDE-82 are new identifiers. The difference of each agent is in chat-during-an-answer-agents.md (ADR 0046). It waits for the review of the user. Later on 2026-12-27 (C-12 of the review of #132): CLAUDE-66 also covers a question that zendo sends by itself; it waits for the review of the user."
---

# Messages during an answer

Parent: [zendo](zendo.md). Previous: [Interactivity of the chat](interactivity.md). Next:
[Messages during an answer: each agent](chat-during-an-answer-agents.md). The adapter of zendo for
Claude is [ADR 0055](../architecture/decisions/0055-zendo-ships-its-own-fork-of-the-claude-acp-adapter.md).

**Three ways to send.** While the agent answers, `enter` (`chat.send`) gives the message to the
agent, which reads it in the same turn when the commands that run now end. `ctrl-s`
(`chat.steer_now`) is urgent: the agent reads at once all that waits, in the order sent, and then
the new text; on an empty input it gets only what waits. `alt-enter` (`chat.send_now`) keeps the
message in a queue under the answer until the turn ends, also from a code block. While no answer
runs, each key sends. An agent *can steer* when it takes a message during a turn: Claude
through the adapter of zendo, and Codex.

**Stop.** `esc` stops only the answer. Sub-agents, workflows, background commands and monitors go
on. Each message that the agent did not read goes back into the input, once and in order, before
the text typed after `esc`. Nothing is sent by itself.

## Architecturally significant requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| INTER-1   | Event      | When the user sends a question while a turn runs, where the agent can steer, the system shall give the question to the agent in the running turn when the step that runs now ends. | User, 2026-11-18 |
| INTER-7   | Event      | When the user runs `chat.steer_now` while a turn runs, the system shall give the agent at once, in one message, each message that waits, in the order that the user sent them, and then the text of the input, or only the waiting messages where the input is empty. | User, 2026-11-18; User, 2026-12-27 |
| CLAUDE-66 | Event      | When the user runs `chat.send_now`, or zendo sends a question by itself, while the agent answers, the system shall show the message in a queue under the answer, and send it when the turn ends, each message as a question of its own, in order. | User, 2026-11-12; User, 2026-12-27 |
| CLAUDE-34 | Event      | When the user presses `esc` while the agent answers, the system shall stop only the answer, put each message that the agent did not read back into the chat input, once and in the order that the user sent them, and send nothing by itself. | User, 2026-11-12; User, 2026-12-27 |
| CLAUDE-72 | Ubiquitous | The system shall give `chat.send`, `chat.steer_now`, `chat.send_now` and `esc` the same meaning for each agent, with the keys of the three actions from the keymap and `esc` as the fixed key. | User, 2026-12-27; proposed |
| CLAUDE-73 | Event      | When the system stops an answer, the system shall leave the background work of the agent running: its sub-agents, workflows, background commands and monitors. | User, 2026-12-27; proposed |
| CLAUDE-74 | Ubiquitous | The system shall give each message of the user to the agent once, also through `chat.steer_now`, a stop and the end of the turn. | User, 2026-12-27; proposed |

### Acceptance tests

Tests: `tests/chat/chat_during_an_answer.rs`, with a mock agent.

**`a_question_during_a_turn_steers_it`** (mock agent; verifies INTER-1, INTER-7)

- Given a turn with a step that runs.
- When the user sends `use the tests` with `chat.send`, and later `stop` with `chat.steer_now`.
- Then the agent gets `use the tests` in the turn when the step ends, and `stop` at once; the
  transcript shows each with `↪`.

**`steer_now_sends_what_waits_in_order_then_the_input`** (mock agent; verifies INTER-7, CLAUDE-74)

- Given a running turn, `a` sent with `chat.send` and not handed over, and `b` in the queue.
- When the user types `c` and runs `chat.steer_now`.
- Then the agent gets one message `a`, `b`, `c`, each once.

**`steer_now_on_an_empty_input_sends_what_waits`** (mock agent; verifies INTER-7, CLAUDE-74)

- Given a running turn and `b` in the queue.
- When the user runs `chat.steer_now` in the empty input.
- Then the agent gets `b` at once; the queue is empty.

**`send_now_during_an_answer_waits_for_the_end_of_the_turn`** (mock agent; verifies CLAUDE-66)

- Given a running turn.
- When the user sends `x` and `y` with `chat.send_now`.
- Then both show in the queue under the answer, and when the turn ends the agent gets `x`, then `y`.

**`esc_stops_only_the_answer_and_puts_back_what_the_agent_did_not_read`** (mock agent; verifies
CLAUDE-34, CLAUDE-73)

- Given a running turn with a background task, `a` handed over, `b` not handed over, `c` in the
  queue.
- When the user presses `esc`.
- Then the turn stops, the background task goes on, and the input holds `b` and `c`.

**`the_three_keys_mean_the_same_for_claude_and_codex`** (mock agent as Claude and as Codex;
verifies CLAUDE-72)

- Given the default keymap.
- When the same keys run during an answer of each mock agent.
- Then the agent gets the same messages in the same order.

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| INTER-6   | Ubiquitous | The system shall show a question that steers a turn at the place where it went, with `↪ next step` while it waits and `↪` after the agent got it. | Design |
| INTER-8   | Unwanted   | If the agent cannot steer, then the system shall keep a question that the user sends during a turn until the turn ends, and then send it. | Design |
| INTER-13  | Event      | When the turn ends while a message of `chat.send` waits, the system shall give it to the agent as the next question, before the messages of `chat.send_now`. | Design |
| INTER-14  | Event      | When the user brings a waiting message back into the input with `up` (HISTORY-5), the system shall take it out of the waiting messages where zendo holds it; where the agent holds it, the system shall leave it with the agent and say that it already went. | Design; User, 2026-12-27 |
| CLAUDE-77 | Ubiquitous | The system shall let a turn of the agent end at its answer while the background agents of the agent go on, and shall show each answer that comes outside a turn as a turn of its own. | Design; proposed |
| CLAUDE-82 | Unwanted   | If the agent does not accept a message during a turn, then the system shall keep the message waiting and give it to the agent as the next question when the turn ends. | Design; proposed |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Windows Terminal takes `alt-enter` for full screen. Default: `ctrl-enter` stays bound beside it. | CLAUDE-66 | User |
| `up` on a message that the agent holds. Default: it stays with the agent; zendo says so. | INTER-14 | User |
