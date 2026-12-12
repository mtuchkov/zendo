---
status: "approved"
approved: "2026-12-03"
date: "2026-12-03"
note: "Draft of the decision of the user on 2026-12-03 in chat: side chats through a copy of the session over ACP, for Claude and Codex alike. Approved by the user on 2026-12-03."
sources:
  - "../../zendo/side-chats.md (ASIDE-1 to ASIDE-16)"
  - "0001-claude-through-acp.md: zendo is an ACP client"
  - "0027-zendo-slash-commands.md: commands of zendo in the chat input"
  - "The user, 2026-12-03: a side chat as `/side` of Codex and `/btw` of Claude Code; a copy from the end, a boundary first, no to each permission, the session ends with the side chat; the copy may stay in the history of the agent"
---

# 0032 Side chats through a copy of the session

## Context

The user wants a side chat beside a thread, as `/side` of Codex and `/btw` of Claude Code, for both
agents ([Side chats](../../zendo/side-chats.md)). Neither command reaches zendo. `/side` is a part
of the terminal program of Codex, and `codex-acp` 2.6.0 does not offer it. `/btw` is a control
request of Claude Code that `claude-agent-acp` 0.106.0 never sends, and the Agent SDK has no public
call for it.

Both adapters offer `session/fork` of ACP: a new session with a copy of the history, from its end or
from a turn. It is unstable in ACP; the Rust crate has it behind the feature `unstable_session_fork`.
The copy is a normal session of the agent, so it shows in `claude --resume` and `codex resume`.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| `session/fork` over ACP, with a boundary in the first question, the read-only mode, and *no* to each permission | One way for each ACP agent that can fork; the agent loop, its tools to read and its cache stay; no new program | An unstable ACP method; the copy stays in the history of the agent |
| zendo reads the history file of the agent and asks with `claude -p --no-session-persistence` | No copy in the history of the agent | Depends on the history format of two programs; no shared cache, so each question sends the whole thread again; no tools; no known way for Codex |
| Wait until the adapters offer `/btw` and `/side` | No work in zendo | No date; the two may differ |

## Decision

Proposal, chosen by the user on 2026-12-03: the first option.

The chat of zendo shall open a side chat with `session/fork` from the end of the thread, at the first
question of the side chat, and only where the agent says that it can fork. It shall send the boundary
of a side chat with that question, set the read-only mode of the agent where it has one (`plan` for
Claude, `read-only` for Codex), answer *no* to each permission request of the side chat, and end
the session of the copy when the side chat closes.

## Consequences

- zendo turns on `unstable_session_fork` of `agent-client-protocol`. A new version of the crate or
  of an adapter can change the method; the mock agent and a check with real Claude and real Codex
  find it.
- `zendo-mock-agent` learns `session/fork` and the capability that announces it.
- The history of each agent gets one session for each side chat with a question. zendo does not
  delete it (ASIDE-14).
- A side chat and its thread work in the same checkout. The boundary, the read-only mode and the
  *no* to each permission keep the side chat from changing files.
  A limit: in the `plan` mode of Claude Code, a tool that the settings of the user already allow
  runs without a permission request, so only the boundary and the mode guard it; the `read-only`
  mode of Codex is a sandbox.
- While the thread runs in Claude Code or Codex in a terminal (ASIDE-16), the copy comes from the
  history that the terminal has written; a turn that runs there is not in it.
- Another ACP agent without the capability or without a read-only mode gets no side chat (ASIDE-6).
- `/side` and `/btw` are names of commands of the agents, against the advice of ADR 0027 to choose
  names that the agents do not use. Neither command reaches zendo over ACP, so zendo takes them.
- The copy keeps the MCP servers of its thread, also the server `zendo`; each call that asks for a
  permission gets *no*.

## Verification

The acceptance tests of [Side chats](../../zendo/side-chats.md) in `tests/chat/side_chats.rs` with the mock
agent; a check with real Claude and real Codex: a side chat answers from the history of the thread,
the thread does not change, and an asked edit gets *no*.
