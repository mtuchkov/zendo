---
status: "approved"
approved: "2026-12-03"
date: "2026-12-03"
note: "From the request of the user on 2026-12-03 in chat: change the model and the effort with Codex as with Claude. Approved by the user on 2026-12-03."
sources:
  - "../../zendo/chat-settings.md (AGENTSET-1, AGENTSET-2)"
  - "../../zendo/chat.md (CLAUDE-28): zendo passes the slash commands of the agent through"
  - "0027-zendo-slash-commands.md: the commands of zendo"
---

# 0030 Commands of zendo for the settings of the session

## Context

With Claude, the user changes the model with `/model`: Claude Code lists the command, and zendo
passes it through (CLAUDE-28). The ACP adapter of Codex lists no `/model` and no `/effort`. It offers
the model (`model`, category `model`) and the reasoning effort (`reasoning_effort`, category
`thought_level`) as session config options, which a client sets with
`session/set_config_option`. zendo reads these options only to choose the model of the sessions
that name things (NAMES-12). So with Codex the chat cannot change the model or the effort.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| Commands of zendo, `/model` and `/effort`, for an agent that lists none | The same words as with Claude; no new key; the slash list shows them | A second kind of command of zendo: the command of the agent wins, unlike `/new` |
| An action of the keymap that opens a list of the values | The values are visible before the choice | A new dialog and a new key; with Claude, two ways to do one thing |
| Nothing; `ctrl-o` and `/model` in `codex resume` | No code | The chat does not know the change; it ends with the terminal session |

## Decision

Commands of zendo, `/model` and `/effort`, and `/models`, which shows the ID and the name of
each model, so that the user knows what to give `/model`. The agent layer of zendo (`crates/zendo-runtime/src/agent`) does them, as an
adapter would: it lists them with the commands of the agent, and for such a prompt it sets the
config option of the session instead of a turn, then reports the result as the text of the agent and
ends the turn. The chat and the queue see a normal turn.

A command of the agent with the same name wins: zendo lists and does its command only where the
agent lists none. This differs from `/new` (ADR 0027), which wins over the agent: `/new` is about
the threads of zendo, and `/model` is about the session of the agent, which the agent knows best.

zendo takes the setting from the category of the option (`model`, `thought_level`), or else from its
ID (`model`, `effort`, `reasoning_effort`).

## Consequences

- Each agent that offers these options gets the commands, also an agent that zendo does not know.
- With Claude, `/model` stays the command of Claude Code; `/models` of zendo shows, and where
  Claude Code lists no `/effort` but offers the option, zendo's `/effort` shows.
- The list of commands now changes when the options of a session change, not only when the agent
  sends its commands.
- Until the agent sends its list of commands, zendo cannot know which commands it lacks: it lists
  none of its own and sends each command to the agent. An agent that never sends a list gets no
  `/model` and `/effort` of zendo.
- A command of zendo for a setting takes no attachments; chips in the input with it are dropped.

## Verification

The tests of [The model and the effort of the session](../../zendo/chat-settings.md).
