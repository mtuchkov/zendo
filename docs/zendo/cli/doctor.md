---
status: "draft"
approved: "2026-11-18"
revision: "2"
date: "2026-12-27"
parent: "cli.md"
prev: "init.md"
next: "doctor-node.md"
level: "what zendo doctor checks, and what its flags --fix, --agent and --live add"
note: "Draft from the requests of the user on 2026-11-14, split from commands.md. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. The flags: `--claude` of doctor is `--agent`, and `--agent CMD` is `--agent-cmd CMD`, on the request of the user on 2026-11-18 (approved by the user on 2026-11-18). On 2026-12-10 the user decided that a question of doctor comes again only when its state changed, also when trust or hooks are gone (CMD-32 and CMD-33, new identifiers, approved by the user on 2026-12-10). Revision 1 was approved by the user on 2026-11-18. Revision 2, a draft for issue #82 (2026-12-27): CMD-40 is new, its text is not reviewed by the user; its limit of 10 seconds for the answer of the registry is the decision of the user of 2026-12-27."
---

# Doctor

`zendo doctor` checks every step and reports. It is safe to run at any time and in any folder: it
writes no file. See [Commands](cli.md) for the checks and the other commands.

**What it reports.** Each check with its result, and for each failed check what failed and the fix
(CMD-2). When the state of the machine or of the repository is older than zendo, doctor says so and
names the command that repairs it: `zendo doctor --fix`.

**`--fix`.** `zendo doctor --fix` repairs what the checks found. It does the writes of
[Setup](setup.md) on the machine and, in a repository, the writes of [Init](init.md), and it also
repairs by itself what it can in a `project-structure.toml` that zendo does not understand
(STRUCT-2). Each repair has one result for the same input: `--fix` does not call the agent and asks
no question. It reports each file that it changes.

**`--agent`.** `zendo doctor --fix --agent` also gives to the agent what `--fix` cannot repair by
itself in `project-structure.toml` (STRUCT-7, STRUCT-11, see
[Project structure](../project-structure.md)).

It also repairs a broken font recipe in an interactive session of the agent (FONT-25, see
[Font recipe](../fonts-recipe.md)), and gives the install of a missing Node.js to the agent
([The agent installs Node.js](doctor-node.md)).

**Language servers.** Doctor reports the choice and the server of each language that it finds in
the repository, and `--fix` installs only a server that the user chose
([The choice of a language server](../language-server-choice.md), LSP-9 to LSP-11).

**`--live`.** `zendo doctor --live` also sends one short prompt to Claude and shows the answer.

## Architecturally significant requirements

| ID     | Pattern    | Requirement                                                       | Source           |
| ------ | ---------- | ----------------------------------------------------------------- | ---------------- |
| CMD-14 | Ubiquitous | `zendo doctor` without `--fix` shall not create or change a file. | User, 2026-11-14 |

### Acceptance tests

**`doctor_writes_no_file`** (integration test with the mock agent; verifies CMD-14)

- Given a repository without `project-structure.toml`, without the zendo sections and without the
  zendo lines of `.gitignore`, and a home folder without the zendo section of the user.
- When the user runs `zendo doctor`.
- Then no file of the repository and no file of the home folder changes, and the output names
  `zendo doctor --fix`.

**Questions come once.** zendo keeps the answer to each question of doctor with the state that the
question is about, and asks again only when that state changes (CMD-32): for the trust of the
hooks of zendo, the hooks, their hashes and the records of trust in the config of the agent; for
the variables of a profile, the profile and its error; for the font recipe, the terminal. A yes
persists as its result, the record of the trust or the font recipe; a recipe that does not work
counts as not persisted, and its question comes again in a popup when zendo starts next (CMD-33).

## Detailed requirements

| ID     | Pattern | Requirement                                                                                                                                                                                  | Source           |
| ------ | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| CMD-32 | Event   | When the user answers a question of doctor or of the trust of the hooks of zendo, the system shall not ask it again until the state that it asks about changes. | User, 2026-12-10 |
| CMD-33 | Unwanted | If the system cannot persist an answer of the user, then the system shall ask the question again when zendo starts next. | User, 2026-12-10 |
| CMD-7  | Event   | When the user runs `zendo doctor --live`, the system shall send one short prompt to Claude and show the answer.                                                                              | Design           |
| CMD-15 | Event   | When the user runs `zendo doctor --fix`, the system shall do each repair that needs no agent and no answer of the user, on the machine and in the repository, and report each file that it changes; the record of the trust of the hooks of zendo in the Codex config asks the user (CODEXCLI-10, CODEXCLI-11). | User, 2026-11-14; User, 2026-12-10 |
| CMD-40 | Unwanted | If the adapter is not installed and npm is missing or does not reach the registry within 10 seconds, then `zendo doctor` shall not start the agent through npx, and shall show that the handshake did not start, its cause, and the fix of the cause: Node.js for a missing npm, `zendo setup` for the registry. | User, issue #82; User, 2026-12-27 |

Tests that verify detailed requirements: `doctor_fix_repairs_the_repository_and_the_machine` and
`fix_without_claude_does_not_call_the_agent` (CMD-15), in `tests/cli_ops/doctor_fix.rs`;
`doctor_starts_no_npx_without_the_registry` (CMD-40), in `tests/cli_ops/doctor_npx.rs`;
`doctor_waits_for_the_registry_at_most_ten_seconds` and
`a_registry_that_gives_no_answer_fails_at_the_limit` (CMD-40), in
`src/setup/doctor/agent_checks_tests.rs`;
`a_registry_that_npm_does_not_reach_stops_npx_and_an_answer_does_not` (CMD-40), in
`src/setup/doctor/no_npx_tests.rs`.
