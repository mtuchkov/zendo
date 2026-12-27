---
status: "approved"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "background-line.md"
next: "terminal/terminal.md"
level: "how zendo finds the background processes in its own process tree: which ones count, and when and how it reads the tree"
note: "Split from background.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; background.md is approved, and these requirements were part of it. Approved by the user on 2026-12-15 (#323) with the status of background.md; the text of BG-13 and BG-14 still waits for the review of the user, as in background.md."
---

# Process tree of the background processes

What the user sees and does with the background processes is in
[Background processes](background.md), with BG-2 for where zendo finds them, and in
[Background line](background-line.md).

**The tree.** zendo reads its own tree from `/proc` on Linux and from libproc on macOS; it starts no
program for it, lists no other process of the computer, and sends a signal only to stop a group
(BG-14). It reads the tree only while a command step runs, for 10 s after the start of the last
command step, and while the background line shows a process (BG-13,
[ADR 0023](../architecture/decisions/0023-nothing-that-looks-like-an-attack.md)).

**What counts.** A background process is a command of the agent or of Claude Code that still runs
when no step runs it: its step ended, or it was started in the background. A process that the agent
needs for itself, such as an MCP server, does not count. The agents run each command in a shell, so
zendo counts only a process group in which a shell or the background terminal of Claude Code runs.

## Detailed requirements

| ID   | Pattern    | Requirement | Source |
| ---- | ---------- | ----------- | ------ |
| BG-5 | Ubiquitous | The system shall not count a process that the agent needs for itself, such as an MCP server, as a background process: a process group counts only when a shell or the background terminal of Claude Code runs in it. | Design; User, 2026-11-18 |
| BG-13 | State     | While no command step runs, the last command step started more than 10 s ago, and the background line shows no process, the system shall not read the process tree. | User, 2026-11-18; ADR 0023 |
| BG-14 | Ubiquitous | The system shall find the background processes without a start of a program, without a list of the other processes of the computer, and without a signal other than the stop of a group (BG-3, BG-9). | User, 2026-11-18; ADR 0023 |

Tests: `a_group_without_a_shell_does_not_count` (BG-5) in `crates/zendo-runtime/src/procs/procs_tests.rs`;
`the_tree_is_read_only_around_commands` (BG-13) in `crates/zendo-core/src/core/app/background_app_tests.rs`;
`a_group_runs_while_its_leader_runs` (BG-10, BG-14) in `crates/zendo-runtime/src/procs/linux_tests.rs`.
