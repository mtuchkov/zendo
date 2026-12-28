---
status: "draft"
approved: "2026-11-18"
revision: "10"
date: "2026-11-21"
parent: "zendo.md"
prev: "work.md"
next: "agent-env.md"
level: "the connection to Claude: what zendo sends, what Claude may do, the agents, failures"
note: "Rewrite of the reference of zendo 0.9.1. Not reviewed by the user. Revision 4 moved the threads to threads.md. Revision 5: CLAUDE-26 names the choice of the open document (chat-chips.md), asked by the user on 2026-11-17; not reviewed yet. The flags: `--claude` of doctor is `--agent`, and `--agent CMD` is `--agent-cmd CMD`, on the request of the user on 2026-11-18 (approved by the user on 2026-11-18). Revision 6 (draft, not reviewed): the questions of the agent moved to questions.md; CLAUDE-3, CLAUDE-12 and CLAUDE-33 retired (the user, 2026-11-17). Revision 7, from the user on 2026-11-21: zendo does not wait for Claude at the start (CLAUDE-1, ZENDO-2); not reviewed. Revision 8, from the user on 2026-12-10: the open document goes only while the user selected it (CLAUDE-26, TOOLS-3); approved by the user on 2026-12-10. Revision 9 (#193): CLAUDE-67, approved by the user on 2026-12-12 in pull request #200, is retired before it reached main, because ADR 0044 (User, 2026-12-15) decides that a panic stops zendo (FAIL-9). Revision 10 (#98): CLAUDE-69, the time after which the status bar shows that the agent of the start does not answer, 10 s in place of 60 s, and 180 s for a command that downloads the agent first; not reviewed."
---

# Claude

zendo is an Agent Client Protocol (ACP) client. It starts the Claude Code adapter in the root of the
repository. The adapter uses the Claude Code login of the user. zendo opens the screen with no wait
for the connection. See [ADR 0001](../architecture/decisions/0001-claude-through-acp.md).

**What zendo sends.** With the first question of a thread, zendo sends the instructions of the user
from `.zendo/prompt.md`, when that file exists. With each question, zendo sends the name of the open
file and, when the user selected text, the text with its line numbers. When the open file did not
go with one of the last 20 questions, zendo also attaches the file and sends the rules of
`project-structure.toml` that cover it. A slash command (`/name …`) goes to the agent as the user
typed it, without context.

**What Claude may do.** Claude reads and edits files itself, and zendo allows it at once. Every
other tool call, a shell command too, waits for the user in the chat
([Questions of the agent](questions.md)). The agent gets the output of a command that the user runs
with `▶▶` or allows ([Watched commands](terminal/terminal-watch.md)).

**When Claude is not available.** At the start, zendo opens with no wait, and the status bar shows
that Claude does not answer (ZENDO-2). While zendo runs, the
chat shows why the agent stopped, and zendo starts it again with the next question.

**Agents.** zendo works with Claude (the default) and with Codex (`zendo setup --agent-cmd codex`), each
through its pinned ACP adapter, and with any other ACP agent command. What an agent cannot do turns off
only its keys. With Codex, the hand-off to the command line (`ctrl-o`) starts `codex resume`
([Codex in its terminal](codex-cli.md)); the rest works the same.

The five threads of the chat, and how zendo keeps and resumes them, are in [Threads](threads.md).
Claude Code sessions that run in the background while the user works in zendo are in
[Sessions](sessions.md). The chat input, its chips and attachments are in [Chat](chat.md).

## Architecturally significant requirements

| ID       | Pattern  | Requirement                                                                                                                                 | Source                 |
| -------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------- |
| CLAUDE-1 | Event    | When zendo starts without `--offline`, the system shall start the agent, and shall open the screen with no wait for the ACP handshake and the login check. | ZENDO-2; User, 2026-11-21 |

### Acceptance tests

**`the_screen_opens_when_claude_does_not_answer`** (mock agent, not written yet; verifies CLAUDE-1). See
[zendo](zendo.md).

The tests of the questions of the agent (ASK-1 to ASK-7) are in
[Questions of the agent](questions.md). `shell_is_blocked_and_resume_replays` in
`tests/chat/acp_mock.rs` becomes `resume_replays_the_thread` and verifies CLAUDE-6 only.

## Detailed requirements

| ID        | Pattern    | Requirement                                                                                                                  | Source           |
| --------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| CLAUDE-4  | Unwanted   | If the agent stops while zendo runs, then the system shall show the reason in the chat and start the agent with the next question. | Design      |
| CLAUDE-69 | Unwanted   | If the agent that zendo starts at its own start has not completed the ACP handshake 10 s after zendo started it, or 180 s after for a command that runs a program that downloads the agent first (`npx`, `pnpx`, `bunx`, `uvx`, `pnpm dlx`, `yarn dlx`, `npm exec`, `npm x`, `bun x`, `pipx run`, also by its path and after `env` with its options and `NAME=value` words, in the words of a shell), then the system shall show in the status bar that the agent does not answer, while it runs and has not answered. | Issue #98 (User, 2026-12-10); Nielsen 1993, the limit of 10 s |
| CLAUDE-9  | Event      | When the first question of a thread goes to Claude, the system shall send `.zendo/prompt.md`, if it exists. | Design |
| CLAUDE-26 | Event      | When a question goes to Claude with the open file (the user selected `open document`, TOOLS-3, or the question is about that file, TOOLS-14) and the file did not go with one of the last 20 questions, the system shall attach the file and send the project rules for it. | User, 2026-11-12; User, 2026-11-17 |
| CLAUDE-13 | Ubiquitous | The system shall work with Claude and with Codex through their pinned ACP adapters, and with any ACP agent command.         | User, 2026-11-11 |
| CLAUDE-14 | Unwanted   | If the agent cannot do a feature, then the system shall turn off only the keys and hints of that feature.                   | User, 2026-11-11 |
| CLAUDE-11 | Event      | When the user presses `esc` during an answer, the system shall stop the answer.                                              | Design           |

The requirements of the threads (CLAUDE-5, CLAUDE-6, CLAUDE-10, CLAUDE-27, CLAUDE-31, CLAUDE-32,
CLAUDE-35, CLAUDE-40) are in [Threads](threads.md).

Retired in revision 1: CLAUDE-2 (wait for the decision of the user on an edit), CLAUDE-7 (show a proposed edit inline in the note) and CLAUDE-8 (`e` opens a proposed edit in the editor), because zendo does not wait for the user on an edit (User, 2026-11-12). Retired in revision 6: CLAUDE-3 (reject each shell command without a question), CLAUDE-33 (allow each call that is not a shell command; the queue of [Chat](chat.md), which had the same ID, is now CLAUDE-66) and CLAUDE-12 (do not tell the agent that zendo runs commands): the user, 2026-11-17, wants each other call as a question in the chat, and a shell command in a terminal of zendo; ASK-1 and ASK-2 replace them. Retired in revision 9: CLAUDE-67 (find the shared state of the agent connection as it was after a panic), because a panic stops zendo (FAIL-9, ADR 0044). Retired identifiers are never reused.

Tests: `one_thread_for_every_file_and_the_file_goes_once` (CLAUDE-26) in `tests/chat/chat_flows.rs`.
`the_agent_is_late_only_past_its_limit`, `an_agent_of_npx_has_time_to_download` and
`the_warning_goes_when_the_late_agent_answers` (CLAUDE-69) in
`crates/zendo-core/src/core/app/info_tests.rs`, `a_command_that_downloads_first_has_180_s`,
`a_command_that_starts_at_once_has_10_s`, `the_words_are_those_of_the_split_of_the_runtime` and
`a_downloader_after_the_options_of_env_has_180_s` (CLAUDE-69) in
`crates/zendo-core/src/core/app/agent_limit_tests.rs`, `the_first_frame_does_not_wait` (CLAUDE-69) in
`tests/sessions_term/core_messages.rs`, and `an_agent_that_does_not_answer_is_late_at_a_wake`
(CLAUDE-69) in `tests/ui_panes/wakes.rs`.
