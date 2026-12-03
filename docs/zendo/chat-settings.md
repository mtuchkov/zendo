---
status: "draft"
revision: "1"
date: "2026-12-03"
parent: "zendo.md"
prev: "chat.md"
next: "chat-chips.md"
level: "the model and the reasoning effort of the agent session, set from the chat input"
note: "Draft from the request of the user on 2026-12-03 in chat: `/model` works with Claude, and the user wants the model and the effort to change with Codex too. AGENTSET-6 (`/models`) comes from the request of the user on 2026-12-03 in chat. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. The decision is ADR 0030."
---

# The model and the effort of the session

With Claude, `/model` and `/effort` are commands of Claude Code. The agent lists them, and zendo
passes them through as each other command of the agent ([Chat](chat.md), CLAUDE-28). Codex lists no
such commands. It offers the model and the reasoning effort of its session as settings of the
session (ACP session config options), and its own terminal sets them with its own keys.

**zendo fills the gap.** When the agent offers a setting of the model or of the reasoning effort,
and lists no command with its name, zendo lists its own `/model` or `/effort` with the commands of
the agent. zendo does such a command itself and sends no prompt to the agent
([ADR 0030](../architecture/decisions/0030-commands-for-the-settings-of-the-session.md)):

- `/model <value>` and `/effort <value>` set the setting of the session of the chat, and the thread
  shows the new value.
- `/model` and `/effort` alone show the current value and the values that the agent offers.
- A value that the agent does not offer changes nothing; the thread shows the values that it offers.
- `/models` shows the ID and the name of each model that the agent offers, and the current one,
  so that the user knows what to give `/model`. zendo lists it also when the agent has its own
  `/model`, as Claude Code has.

**The command of the agent wins.** Unlike `/new`, a command of the agent with the same name wins
over the one of zendo: the agent knows its settings best. So with Claude nothing changes. Until the
agent lists its commands, zendo lists none of its own.

**The setting belongs to the session.** A new thread is a new session, and it starts with the
default of the agent.

## Architecturally significant requirements

| ID         | Pattern  | Requirement | Source |
| ---------- | -------- | ----------- | ------ |
| AGENTSET-1 | Optional | Where the agent offers a setting of the model or of the reasoning effort of its session and lists no slash command `/model` or `/effort`, the system shall list that command in the chat input and, when the user sends it with a value, set that setting of the session of the chat without a prompt to the agent. | User, 2026-12-03 |
| AGENTSET-2 | Optional | Where the agent lists a slash command `/model` or `/effort` of its own, the system shall send that command to the agent as the user typed it. | User, 2026-12-03; CLAUDE-28 |
| AGENTSET-6 | Optional | Where the agent offers a setting of the model of its session and lists no slash command `/models`, the system shall list `/models` in the chat input and, when the user sends it, show in the thread the ID and the name of each model that the agent offers, and the current model. | User, 2026-12-03 |

### Acceptance tests

**`zendo_sets_the_model_and_the_effort_when_the_agent_has_no_command`** (mock agent; verifies
AGENTSET-1, AGENTSET-3, AGENTSET-4, AGENTSET-6) in `tests/chat_flows.rs`

- Given the mock agent, which offers the settings `model` and `reasoning_effort`, lists no command
  for them, and refuses the model `broken`.
- When the user sends `/model light`, `/effort HIGH`, `/model nope`, `/model broken`, `/model` and
  `/models`, then a question.
- Then the list of commands has `/model`, `/models` and `/effort`; the thread shows the new
  values; `nope` and `broken` change nothing and show the values; `/models` shows the ID and
  the name of each model; and the agent answers the question with the light model and the high
  effort.

**`models_shows_the_ids_and_names_of_the_models`** (unit test; verifies AGENTSET-6) in
`src/agent/settings_tests.rs`

- Given an agent that lists `/model` of its own and offers the setting of the model.
- When zendo makes the list of commands and gets `/models`.
- Then the list has `/models`, and the thread gets the ID and the name of each model.

**`a_command_of_the_agent_wins_over_the_one_of_zendo`** (unit test; verifies AGENTSET-2) in
`src/agent/settings_tests.rs`

- Given an agent that lists `/model` and offers the settings of the model and of the effort.
- When zendo makes the list of commands and gets `/model x` and `/effort high`.
- Then the list has one `/model`, the one of the agent; `/model x` goes to the agent, and zendo
  does `/effort high` itself.

## Detailed requirements

| ID         | Pattern  | Requirement | Source |
| ---------- | -------- | ----------- | ------ |
| AGENTSET-3 | Event    | When the user sends `/model` or `/effort` of zendo without a value, the system shall show in the thread the current value and the values that the agent offers. | Design |
| AGENTSET-4 | Unwanted | If the agent does not offer the value that the user names, or refuses it, then the system shall keep the setting and show in the thread the values that the agent offers. | Design |
| AGENTSET-5 | Ubiquitous | The system shall take a value by its ID or by its name, with no difference between capital and small letters. | Design |

Test of AGENTSET-5: `a_value_matches_by_id_or_name_in_any_case` in `src/agent/settings_tests.rs`.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Should a new thread keep the model and the effort that the user set, instead of the default of the agent? Until the user answers: no. | AGENTSET-1 | User |
| Should a key of the keymap open a list of the values, besides the commands? Until the user answers: no. | AGENTSET-1 | User |
