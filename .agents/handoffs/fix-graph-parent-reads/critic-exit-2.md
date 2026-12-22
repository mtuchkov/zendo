# Critic review: #301 group `exit` (`leaving`), round 2

Reviewer: a critic with a fresh context that did not write the fixes. Read-only review of the
staged change on `refactor/group-exit` (`git diff --cached`) against the findings of
`critic-exit-1.md`. No cargo run, no file changed but this one.

## Verdict

**Accept.** F1, F2 and F4 are fixed. The breakdown that F1 asks for in the PR body matches the
items of the key. One new finding (N1, low, text) that I do not block on.

## Findings of round 1

| # | Outcome | Check |
|---|---------|-------|
| F1 | fixed (comment), PR-body part checked | The comment at `Out::Settle` (`src/core/app/leaving.rs:25-28`) is true to the code. `cli::settle_quit` asks the agent's terminals (`CheckQuit`, `QuitOver`, then `QuitAgain`), sends `leaving::Msg::quit_processes` with the keymap's `ok` key, and on `quit_now` touches the work and the docs (`work::end_visit`, `find::track_recent`) or flashes the status. Its result comes back to the group as `leaving::Msg::settled(ends)`. That is the same ask and answer shape as `Out::Place` → `background::place` → `leaving::Msg::placed`. The breakdown for the PR body matches `git diff refactor/group-look -- tests/app-graph.md` (72 against 77). Eight items are removed: `agent_log→status`, `background→agent`, `background→agent_log`, `background→status`, `ending→agent`, `ending→background`, `ending→docs`, `ending→status`. Three are added: `leaving→agent`, `leaving→docs`, `leaving→status`. So: −1 `background→agent_log` (now inside the group); −3 merged parallel pairs (agent 2→1 is −1, status 3→1 is −2, docs 1→1 is 0); −1 `ending→background` (both ends in one child, while the root keeps the rule of the quit, COMP-9). The total is −5. |
| F2 | fixed (doc line) | The comment at `Msg::Placed` (`src/core/background.rs:136-137`) is true. `Out::Place(spots)` maps `self.placing` in order. `app/background.rs::place` maps the groups in the same order, one `Option<String>` for each, and calls `leaving_msg(.. Msg::placed(threads))` in the same step. |
| F4 | fixed | `docs/zendo/internals/commands.md:96` now reads `leaving::Cmd::Log(agent_log::Cmd::Append)`. That matches `leaving::Cmd::Log` (`src/core/leaving.rs:132`), `runtime/perform.rs:111`, and the test at `perform_tests.rs:1549` (`Cmd::Leaving(leaving::Cmd::Log(..))`). |
| F3, F5 | no change needed | Unchanged, as decided in round 1. |

## New finding

| # | Location | Severity | Requirement | Problem | Suggested fix | Outcome |
|---|----------|----------|-------------|---------|---------------|---------|
| N1 | `src/core/app/leaving.rs:25-26` | low | — | The comment says that "between the settle of the ending and the quit of the processes" the rule asks the terminals, the docs and the status line. Only the terminals (`CheckQuit`, `QuitOver`) come between. The docs (`quit_now`) and the status line (`flash`) come after `quit_processes`, together with `QuitAgain`. | Write "around" for "between", or: "it asks the terminals of the agent before the quit of the processes, and the docs and the status line after it, which are outside the group". Optional. | open |
