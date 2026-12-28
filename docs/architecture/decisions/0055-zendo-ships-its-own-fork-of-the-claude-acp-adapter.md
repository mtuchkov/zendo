---
status: "draft"
date: "2026-12-27"
note: "Issue #83, PR #132. Amends ADR 0001 in one point: zendo starts a pinned build of its own fork of the Claude adapter in place of a pinned version of the official adapter. It waits for the review of the user."
sources:
  - "The user, 2026-12-27: option B, with zendo's own fork of agentclientprotocol/claude-agent-acp (Apache-2.0)."
  - "The user, 2026-12-27: we can use only the official Claude tools, the Agent SDK or ACP."
  - "The user, 2026-12-27 (\"83 ok\"): the same keys for Claude and Codex; `enter` reaches the agent after the running command, `ctrl-s` at once with all that waits, `alt-enter` at the end of the turn, `esc` stops only the answer; the adapter comes pinned from the GitHub releases of the fork, nothing goes to npm, and there is no automatic update."
  - "The probes of issue #83 on 2026-12-27 with SDK 0.3.355 and adapter 0.120.1: the runs b2, e1, p1, h2, h3, c1, w5 and w6 named here."
  - "0001-claude-through-acp.md"
  - "0015-acp-v2-behind-experimental.md"
  - "../../zendo/chat-during-an-answer.md"
  - "../../zendo/chat-during-an-answer-agents.md"
  - "../../zendo/cli/setup.md"
---

# 0055 zendo ships its own fork of the Claude ACP adapter

## Context

[Messages during an answer](../../zendo/chat-during-an-answer.md) gives the same keys to Claude and
Codex: `enter` reaches the agent in the same turn after the running command, `ctrl-s` gives it at
once all that waits, in order, and the new text, `alt-enter` waits for the end of the turn, and
`esc` stops only the answer while sub-agents, workflows, background commands and monitors go on.

The official adapter `@agentclientprotocol/claude-agent-acp` cannot do it. Its steering request
pushes a message into Claude's queue at once, so a later urgent message overtakes it: Claude reads
the urgent text first and the earlier message one tool step later (probe b2). No public call takes
a queued message back. On `esc`, the adapter stops each background workflow, and it drops Claude's
queue with `cancelAsyncMessage`. zendo pins the adapter at 0.106.0 today (ADR 0001).

The fork and zendo use only official Claude tools (the user, 2026-12-27): what the published types
`sdk.d.ts` of `@anthropic-ai/claude-agent-sdk` export, and ACP with its extension points. Public:
`SDKUserMessage.priority`, the streaming input, `Options.hooks`, `Query.interrupt`,
`Query.stopTask` and `Options.perTaskStopAffordance`. Not public: `Query.cancelAsyncMessage`, which
is not in the interface `Query`. An earlier draft of the fork used it to take a queued message back
(`promoteQueued`); the fork drops that draft, and also upstream's `dropQueuedMessages`, which calls
it on `esc`.

## Options

| Option | Benefit | Cost or constraint |
| -- | -- | -- |
| A fork that holds a message of `enter` until the next tool step | The order holds with public calls only: the urgent request carries the held messages. A message arrives at the same step as with the official adapter (probes e1, p1, h2, h3). | A fork to keep in step with upstream by hand. Three limits of the public SDK (below). |
| The official adapter, with zendo holding every message | No fork. | `enter` waits for the end of the turn, which takes hours while background agents run; workflows die on `esc`. |
| The same change as a pull request upstream | No fork, if accepted. | Not chosen by the user; the time of an acceptance is not in zendo's hands. |

## Decision

The first option.

zendo shall start the pinned build of its fork for Claude, and the fork shall use only the public
calls of the Agent SDK and ACP.

- **The fork.** The public repository `mtuchkov/claude-agent-acp-zendo`, a fork of the official
  adapter (Apache-2.0; NOTICE names upstream, and each changed file names its change). Its
  release tag is `v<upstream version>-zendo.<n>`, the first `v0.120.1-zendo.1`; the asset is the
  packed tarball with its checksum.
- **The hold.** The fork does not push a message of `enter` into Claude's queue. It holds it and
  hands it to Claude when no tool call of the main thread runs, as the public hooks PreToolUse,
  PostToolUse and PostToolUseFailure count them, and at the hook Stop.
- **The contract with zendo**, only for a client that declares `_meta.zendo.steering` in
  `initialize`:
  - `initialize` announces `_meta.zendo.steering` (version 1: hold, order, drop report, task stop).
    Without it zendo treats Claude as an agent that cannot steer (CLAUDE-78).
  - `_session/steering` at the priority "next" with the id of the message: the fork holds it, and
    the notification `_zendo/steering/handed_over` tells zendo the ids of each hand-over.
  - `_session/steering` at the priority "now" with `_meta.zendo.sequence`: the ids of held messages
    and the texts that zendo holds, in the order sent. The fork sends them as one message, skips an
    id that it already handed over, and answers with the ids that it sent.
  - `session/cancel` interrupts with the per-task stop kept, stops no workflow, calls no
    `cancelAsyncMessage`, drops the held messages, and answers the turn as cancelled with their ids
    in `_meta.zendo.dropped`; a turn that fails carries the same report in the data of its error.
  - The answer of `session/fork` carries `_meta.zendo.fork`, the parent and its last message of the
    user, used by the fork check (#454).
  - `_zendo/task/stop` stops one background task through `Query.stopTask`; zendo uses it later.
- **zendo** declares `clientCapabilities.subagents`, so that the adapter keeps background agents on
  `esc`, and keeps the `alt-enter` queue itself, for each agent. Codex needs no fork: it takes
  `_session/steering` at once and reads it at its next step.
- **Distribution.** zendo's Claude profile pins the version and the URL of the release asset, and
  `zendo setup` installs it with npm from that URL into the data folder of zendo (CMD-5); the
  dependencies come from the npm registry as today. Nothing is published to npm. zendo starts the
  installed adapter only when its version is the pin. No workflow of the fork publishes or updates
  by itself, and zendo does not update the adapter by itself yet.

## Consequences

- Three limits of the public SDK, accepted by the user: (a) for about 0.2 s after a hand-over,
  Claude has not taken the message in, so a `ctrl-s` overtakes it, and an `esc` leaves it with
  Claude, which answers it right after the stop, as an answer of its own (CLAUDE-77); (b) a tool
  call that ends without its Post hook, such as a refused permission, delays the hand-over to the
  end of the turn; (c) zendo learns of a drop only from `_meta.zendo.dropped` (CLAUDE-75).
- Workflows go on after `esc`, as sub-agents, background commands and monitors do (probe w6).
- A person merges each new upstream release into the fork and makes a release; zendo moves to it
  with a change of the pin in a pull request. The fork can lag upstream until then.
- With another Claude adapter, every message waits for the end of the turn, and `ctrl-s` says
  that it needs the adapter of zendo.
- When upstream gets the same abilities, the fork can end and the profile can go back to the
  official package.

## Verification

- The fork: its tests of the hold, the hand-over, the order, the drop report and the workflows that
  go on after `esc`, with real Claude, in its own repository.
- zendo: the tests of [Messages during an answer](../../zendo/chat-during-an-answer.md) and
  [each agent](../../zendo/chat-during-an-answer-agents.md) with the mock agent, which acts as the
  fork, as another Claude adapter and as Codex; and the test of CMD-5.
