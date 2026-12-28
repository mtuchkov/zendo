---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "zendo.md"
prev: "claude.md"
next: "agent-env.md"
level: "the start instructions of the user: which file, when an agent session gets it, and what the user sees when it cannot"
note: "Split from claude.md on 2026-12-27 for issue #78, to keep each document within two pages: CLAUDE-9 moved here with a new text, and CLAUDE-83 to CLAUDE-85 are new. The user approved the texts of CLAUDE-9, CLAUDE-83 to CLAUDE-85, the note under CLAUDE-9 and the line of the README in substance on 2026-12-27 (`.zendo/prompt.md` becomes `.zendo/instructions_on_session_start.md`; the file goes as the system prompt of each session start, never in a question, a board message or the input). It waits for the review of the user."
---

# Start instructions

The user writes instructions for the agent in `.zendo/instructions_on_session_start.md` of the
repository: requirement style, tone, how blunt. zendo gives the file to the agent as the start
instructions of each agent session of a thread, through the system prompt of the Agent Client
Protocol (ACP `systemPrompt`, mode `append`). The agent adds them to its own instructions. No
question, board message or chat input carries them, so the thread shows only what the user wrote
([Claude](claude.md)). With no file, zendo gives no instructions of its own.

The agent keeps the instructions with the session. An edit of the file therefore reaches new
threads and `/new`; an open, resumed or forked thread keeps the text it started with until the
agent compacts it. zendo reads only this name: a repository with the old `.zendo/prompt.md` gets a
line that asks for the rename. An agent that takes no start instructions gets no file, and a line in
the thread says so.

## Architecturally significant requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| CLAUDE-9 | Event   | When the system starts an agent session for a thread (a new thread, `/new`, the resume of an earlier thread, a fork, or a new session for another model), the system shall give the agent the text of `.zendo/instructions_on_session_start.md`, as the file is at that moment, as the start instructions of the session (ACP `systemPrompt`, mode `append`), and shall put no part of it into a question, a board message or the chat input. | User, 2026-12-27; Issue #78 |

Note (what the agent does with it, measured with Claude and Codex, not a promise of zendo): a new
thread and `/new` follow the text of the file at their start. A resumed or forked thread follows the
text that it started with; after the agent compacts it, it follows the text of its last resume or
fork. A thread from before this change gets the file only at its next compaction.

### Acceptance tests

**`each_session_start_of_a_thread_gets_the_start_instructions`** (mock agent; verifies CLAUDE-9)

- Given the mock agent, which takes start instructions.
- When zendo opens a new thread, sends the first question of another one, resumes an earlier
  session and forks one, each with the start instructions.
- Then each new, loaded and forked session gets them as its system prompt in the mode `append`, and
  no question carries them.

**`a_new_thread_and_new_start_with_the_file_as_it_is_then`** (mock agent; verifies CLAUDE-9,
CLAUDE-83)

- Given a repository with the file.
- When the user asks, edits the file, asks again in the same thread, and then sends `/new` with a
  question.
- Then the first session starts with the first text, the second question goes to the same session,
  the session of `/new` starts with the edited text, and no question carries the file.

## Detailed requirements

| ID        | Pattern  | Requirement | Source |
| --------- | -------- | ----------- | ------ |
| CLAUDE-83 | Event    | When the user edits `.zendo/instructions_on_session_start.md`, the system shall not send the edited text into a session that runs, and shall give it only at the next start of a session (CLAUDE-9). | User, 2026-12-27; Issue #78 |
| CLAUDE-84 | Unwanted | If the agent does not advertise start instructions (`sessionCapabilities.systemPrompt`), then the system shall not send the file and shall show one line in the thread at its start that names the file and says that this agent takes no start instructions (CLAUDE-14). | User, 2026-12-27; Issue #78 |
| CLAUDE-85 | Unwanted | If `.zendo/prompt.md` exists and `.zendo/instructions_on_session_start.md` does not, then the system shall not send `.zendo/prompt.md`, and shall show at the start of each new thread the line "rename .zendo/prompt.md to .zendo/instructions_on_session_start.md: zendo reads only the new name". | User, 2026-12-27; Issue #78 |

Tests: `an_agent_without_start_instructions_gets_none_and_says_so_when_ready` and
`an_agent_without_start_instructions_says_so_in_the_thread` (CLAUDE-84),
`only_the_old_name_is_not_read_and_each_new_thread_asks_for_the_rename` and
`a_file_that_zendo_cannot_read_is_there_and_shows_as_a_warning` (CLAUDE-85),
`a_side_chat_starts_its_fork_with_the_file` (CLAUDE-9), in `tests/chat/start_instructions.rs`; `the_start_instructions_come_from_their_file_and_not_from_the_old_name`
(CLAUDE-9, CLAUDE-85) in the library.
