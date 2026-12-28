---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "cli.md"
prev: "doctor.md"
next: "keymap-wizard.md"
level: "how zendo doctor gives the install of a missing Node.js to the agent of the user"
note: "Draft for issue #82 (2026-12-27). The user reviewed the texts of CMD-43 to CMD-47 on 2026-12-27; the document waits for the review of the user."
---

# Doctor: the agent installs Node.js

The chat needs Node.js and npm: the adapter of the agent runs on Node.js, and npm installs it
([Doctor](doctor.md), CMD-40). zendo installs no program by itself. When the check of Node.js or
npm fails, `zendo doctor --fix --agent` gives the install to the agent of the user, in the same
terminal and in the same way as the repair of a font recipe ([Font recipe](../fonts-recipe.md),
FONT-25, FONT-44). The session starts the program `claude` or `codex` itself, not the adapter, so
it works without Node.js when that program comes from its own installer.

**The approval mode.** The agent runs in the approval mode that its own settings give. zendo does
not make it stricter or looser: it passes only the first message.

**After the session.** Doctor checks Node.js and npm again. An install changes the start files of
the shell, not the `PATH` of the running zendo, so doctor then names a new terminal.

**No agent.** Without `claude` and `codex`, or without a terminal, doctor starts no session. It
names the two ways: install Node.js 22 LTS, or install Claude Code with its own installer, which
needs no Node.js.

## Detailed requirements

| ID     | Pattern    | Requirement | Source           |
| ------ | ---------- | ----------- | ---------------- |
| CMD-43 | Event      | When the check of Node.js or npm fails and the user runs `zendo doctor --fix --agent` in a terminal, the system shall start the interactive session of the agent of FONT-44 in the same terminal to install Node.js 22 LTS. | User, 2026-12-27 |
| CMD-44 | Ubiquitous | The first message of the session of CMD-43 shall name the operating system, the missing program, the version that zendo needs, and the home folder of the user as the place of the install. | User, 2026-12-27 |
| CMD-45 | Ubiquitous | The system shall start each interactive session of the agent of `zendo doctor` in the approval mode that the settings of the agent give, and shall pass no flag and no text that makes it stricter or looser. | User, 2026-12-27 |
| CMD-46 | Event      | When the session of CMD-43 ends, the system shall check Node.js and npm again with the agent environment and say whether they work; if they do not, it shall name a new shell and `zendo doctor --fix`. | User, 2026-12-27 |
| CMD-47 | Unwanted   | If neither `claude` nor `codex` is on the `PATH`, or the input is not a terminal, then `zendo doctor --fix --agent` shall start no session, and shall name the install of Node.js 22 LTS and of Claude Code by its own installer. | User, 2026-12-27 |

CMD-45 holds for the session of the font recipe (FONT-25) and for the session of Node.js
([ADR 0046](../../architecture/decisions/0046-identical-entities-share-their-behavior.md)).

Tests that verify detailed requirements: `the_agent_installs_node_with_its_own_approval_mode`
(CMD-43, CMD-44, CMD-45), `after_the_session_doctor_checks_node_again` (CMD-46),
`without_a_terminal_or_an_agent_no_session_starts` (CMD-47) and
`the_session_is_for_a_missing_node_or_npm` (CMD-43), in `src/setup/doctor/node_fix_tests.rs`;
`a_session_of_the_agent_gets_only_its_first_message` and
`the_first_messages_give_no_approval_instruction` (CMD-45), in `src/setup/doctor/fonts_tests.rs`; `doctor_fix_agent_without_a_terminal_names_the_install_of_node`
(CMD-47), in `tests/cli_ops/doctor_npx.rs`.
