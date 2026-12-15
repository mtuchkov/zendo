# Plan: #319 step 4 against ADR 0042 revision 2 (draft, waits for the user)

One commit per item, TDD, the full check before each.

## Commit order (traceability stays at its baseline)
1. ADR 0042 rev2 (after the user approves it) and docs/zendo/internals/commands.md rev2 with `status: "approved"` (the check counts only implemented/completed specs), from notes/commands-rev2.md.
2. 4a and 4b with their tests, naming COMMAND-8, COMMAND-9, COMMAND-10.
3. The commit that adds the last acceptance function (`a_command_whose_success_tells_nothing_answers_only_its_failure`, `a_safe_command_gets_no_answer`) sets commands.md back to `status: "implemented"`.

## 4a. SafeCmd
`app::SafeCmd::{Cancel, NoteFollowed, Record}`, `attention::SafeCmd::Ring` (replaces `attention::Cmd`), `fonts::SafeCmd::Escape`; `Cmd::Safe(SafeCmd)`. Match sites: executor.rs, driver.rs, driver_steps.rs, terminal_effects.rs, services.rs, perform.rs, perform_fonts.rs, lane.rs, cmd_order.rs, exit.rs, core app/attention.rs, app/fonts.rs, task.rs. The work of a safe command runs under the guard also on the loop thread (COMMAND-10). `[tea_flat_messages_kept]` loses Cancel and Record (governance_exceptions −2).

## 4b. Failure answers (COMMAND-8), closes #354
`Log` (also the log of `Background`, owned by `background`) and `Copy`: a failure message of the owner only on failure; the owner shows each kind once (FAIL-1); the copy failure names the tools and says the copy went only to the terminal (FAIL-6). `copy_outside` keeps its own thread and sends the failure through the sink of the executor. Tests: `.zendo` as a file for a failed append; the list of clipboard tools as a parameter, not PATH.
