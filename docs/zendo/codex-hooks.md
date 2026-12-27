---
status: "implemented"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "codex-cli.md"
next: "back-to-the-agent.md"
level: "the hooks of zendo for Codex in a terminal: how Codex gets them, how its config comes to trust them, and how zendo doctor checks and repairs that trust"
note: "From the decisions of the user on 2026-12-10 in chat: Codex gets every feature that its hooks allow (ZENDO-10); zendo records the trust of its hooks in the Codex config after the user agrees in a popup; when zendo cannot, Codex shows its own review in the F5 terminal; zendo doctor checks the trust, and zendo doctor --fix asks in a terminal and skips when no one can answer. CODEXCLI-5 to CODEXCLI-11 are new identifiers. Approved by the user on 2026-12-10."
---

# Codex hooks

Parent: [zendo](zendo.md). Previous: [Codex in its terminal](codex-cli.md). Next:
[Back to the agent](back-to-the-agent.md).

Codex 0.176 runs hooks as Claude Code does: a command for each event, with the input of the event
as JSON. zendo gives Codex the same hooks that it gives Claude Code, for that run only, with the
option `-c` of the command line; it changes no hook file of the user. The hooks report the state of
the session (*works*, *waits*, *idle*) and the start of a new conversation (FORK-22).

**Trust.** Codex runs a hook only when its config, `$CODEX_HOME/config.toml` (by default
`~/.codex/config.toml`), holds the hash of that hook in the table `hooks.state`. Before zendo starts
Codex, it computes the hashes of its hooks as Codex does and looks for them there. When one is
missing, a popup asks the user: trust the hooks of zendo, trust them in Codex, or no.

- *Trust*: zendo adds its entries to `hooks.state` and keeps the rest of the file, its comments
  and its order as they are. Codex writes the same entries when the user trusts a hook in its own
  review.
- *Trust in Codex*, or a record that fails: zendo opens Codex with its hooks in the `F5` terminal.
  Codex shows its review of the hooks, and zendo tells the user to choose to trust them there.
- *No*: Codex starts without the hooks of zendo, as before. The popup comes again only when the
  hooks of zendo or the records of trust change (CMD-32).

**Doctor.** `zendo doctor` reports whether Codex trusts the hooks of zendo. `zendo doctor --fix`
asks the user in a terminal and records the trust when the user agrees. Without a terminal, as in
the installer and the upgrade of the top bar, it skips this repair and shows the command that does
it ([Upgrade](cli/upgrade.md)).

**Deviations (ZENDO-10).** Codex runs the hook of a new conversation only at its first question,
so after `/clear` or `/new` in Codex the forks close at that question. The prompts and the answers
of Codex do not show in the chat ([Codex in its terminal](codex-cli.md)).

## Architecturally significant requirements

| ID          | Pattern  | Requirement | Source |
| ----------- | -------- | ----------- | ------ |
| CODEXCLI-5  | Event    | When the system starts Codex in a terminal, the system shall give it the hooks of zendo for that run only, as it gives them to Claude Code (SESSIONS-18). | User, 2026-12-10 |
| CODEXCLI-6  | Unwanted | If the Codex config does not trust the hooks of zendo, then the system shall ask the user in a popup before it starts Codex; when the user agrees, the system shall record the trust of those hooks in the Codex config, and when the user declines, it shall start Codex without them. | User, 2026-12-10 |
| CODEXCLI-7  | Ubiquitous | The record of the trust shall change only the `hooks.state` entries of the hooks of zendo in the Codex config and keep the rest of the file as it is; if the write does not complete, the Codex config shall stay as it was, and the system shall say so and start Codex without the hooks of zendo. | User, 2026-12-10 |

### Acceptance tests

**`codex_gets_the_hooks_of_zendo`** (mock command line; verifies CODEXCLI-5)

- Given Codex as the agent, and a Codex config that trusts the hooks of zendo.
- When the user presses `ctrl-o` in a session with a thread ID.
- Then the command line has `-c` with the hooks of zendo, and a hook of the mock command line
  changes the state of the session.

**`a_popup_asks_to_trust_the_hooks_of_zendo`** (mock command line; verifies CODEXCLI-6, CODEXCLI-7)

- Given Codex as the agent, and a Codex config with a comment, a table of the user and no trust of
  the hooks of zendo.
- When the user presses `ctrl-o` and chooses *Trust* in the popup.
- Then the config holds the hashes of the hooks of zendo, the comment and the table stay, and Codex
  starts with the hooks.

**`the_hash_of_a_hook_is_the_hash_of_codex`** (unit test; verifies CODEXCLI-6)

- Given a hook whose hash Codex 0.176 recorded.
- When zendo computes its hash.
- Then the two are equal.

## Detailed requirements

| ID          | Pattern  | Requirement | Source |
| ----------- | -------- | ----------- | ------ |
| CODEXCLI-8  | Unwanted | If the system cannot record the trust, then the system shall open Codex with the hooks of zendo in the `F5` terminal, where Codex shows its own review of the hooks, and shall tell the user how to trust the hooks of zendo there. | User, 2026-12-10 |
| CODEXCLI-9  | Event    | When the user runs `zendo doctor`, the system shall report whether the Codex config trusts the hooks of zendo. | User, 2026-12-10 |
| CODEXCLI-10 | Event    | When the user runs `zendo doctor --fix` in a terminal and the Codex config does not trust the hooks of zendo, the system shall ask the user, and shall record the trust (CODEXCLI-7) when the user agrees. | User, 2026-12-10 |
| CODEXCLI-11 | Unwanted | If the input of `zendo doctor --fix` is not a terminal, then the system shall skip the record of the trust and show the command that does it. | User, 2026-12-10 |
