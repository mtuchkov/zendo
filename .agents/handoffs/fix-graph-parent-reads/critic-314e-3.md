---
status: "draft"
date: "2026-12-22"
scope: "2816fa9c..bf4c2711 on refactor/link-throwaway, focus on the fixes of round 2 (b397c4d3, da6a2407, bf4c2711), #314"
reviewer: "critic with a new context (critic-314e-3)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2816fa9c..bf4c2711 (#314, round 3)

This review checks the fixes of round 2 (`.agents/handoffs/fix-graph-parent-reads/critic-314e-2.md`)
against AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, the code limits, the tests),
`.skills/tea-component/SKILL.md` section 11, and issue #314, and looks at the whole range again.
R2-1 to R2-5 are fixed. I found no behavior change, no lost requirement ID and no lost coverage.
Three new low findings remain, none of which blocks. Verdict: **ACCEPT**.

## Scope

Reviewed: `git log -p 2816fa9c..bf4c2711`, mostly b397c4d3, da6a2407 and bf4c2711; the code that
they touch or call (`agent.rs`, `agent/asks.rs`, `agent/wrap.rs`, `agent/cmd.rs`, `agent/board.rs`,
`agent/reads.rs`, `link.rs::news`, `link/reads.rs`, `app/new_tests.rs`, `app/chat_tests.rs`,
`app/events.rs`, `app/events_said.rs`); the graph report diffs; the requirement tables of the IDs
that the new tests name; issue #314; the commit messages of the whole range.

Not reviewed again: the design decisions of 511139f5..8517a4e2 that rounds 1 and 2 found correct.
R-1 and R-4 of round 1 wait for the user and are not findings.

### Round 2 findings

| Finding | State | Note |
| ------- | ----- | ---- |
| R2-1 | fixed | No commit message of the range says `Closes`, `Fixes` or `Resolves`; 8517a4e2 says `Refs #314`. |
| R2-2 | fixed | b397c4d3: the wrappers are gone; `Agent::link_said` and `Agent::image_said` are private methods in `agent.rs`, and `route` calls them. The bodies are the same as before, only `unasked` is now `asks::unasked`. The three chat-input constructors move to `wrap.rs` without a change. |
| R2-3 | fixed | da6a2407: `board_tests.rs` takes `Outgoing`, `Ask` and `Item` from `core::shared`. No test in `agent/` imports `crate::core::app::Outgoing`. |
| R2-4 | fixed | da6a2407: `a_session_whose_question_waits_takes_the_board_only_in_claude_code`, driven only by messages. It fails if `asking()` is removed from `board_sessions` (session 0 claims), if it is removed from `session_state` (the state is "idle"), or if `|| slot` is removed (no claimant after the terminal runs). |
| R2-5 | fixed | bf4c2711: `light_prompt`, `checks_light` and `image_named` are gone. `light_found`, `light_checked` and `Cmd::to_agent` remain, with their reason in the doc comment. Their callers (`new_tests`, `conflict_tests`, `spec_tests`, `cli_tests`, `board_deliver_tests`) check what the root does: key hints, backups, what goes to the agent. That is the first option of the suggested fix. |

### Behavior checks (no finding)

- The deleted `app/events_tests.rs` named NAMES-15 and NAMES-16. `agent/asks_tests.rs` checks both
  paths with the same IDs: `a_name_that_no_light_model_takes_goes_to_a_throwaway_session` (prompt
  `(recap) name 1`) and `a_question_that_the_light_model_takes_starts_no_job` (`AskApi` with the
  prompt). The root routing `AgentOut::LinkAsk -> cmds.link` (`events.rs:42`,
  `events_said.rs:82`) is still exercised by root tests that read `cmds.link`, such as
  `cli_tests.rs:128`.
- Requirement IDs: no ID on a removed line of `2816fa9c..bf4c2711` (src, tests) is missing from the
  added lines.
- `new_tests::a_broken_strict_setting_turns_its_light_model_off` now reads `naming_off()` and not
  the `CheckApi` command. The names half now checks only that the root turns the naming off from
  the config. `light_found` still drives the hints half, and
  `link_tests::with_the_naming_off_no_light_model_names` checks that a found model starts no check
  when the naming is off. Together they cover the old assertion, and each test checks one level.
- The image label moved from `chat_tests` to
  `agent_tests::the_name_of_an_image_labels_the_chip_of_its_session` (CLAUDE-47, CLAUDE-38). The
  label is set in the group by the path of the chip (`ChatMsg::LabelImage`), and the active session
  of the root plays no part. So the group test covers what the root test checked.
- Graph: b397c4d3 removes two edges inside the agent group (`agent -> images` 7 -> 6,
  `agent -> link` 14 -> 13). The baseline did not change, and the drop comes from
  deleted code, not from code that hides an edge (tea section 11).
- Commit messages: `.githooks/commit-msg` accepts the three new messages. No version bump is due
  (VERSION.md, ADR 0041).

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R3-1 | low | `src/core/agent/board_tests.rs:175`, `:190`, `:231`; `src/core/agent/board.rs:46` | The new board tests and `session_state` name BOARD-22, which says: "If the watch ends for any reason, then it shall print one line with the reason before it exits." The tests do not verify that requirement, and the state of a session on the board ("waits", "works", "idle", "claude code") has no requirement. This pattern is older than the range (`app/board.rs` cited BOARD-22 for the heartbeat at 2816fa9c), but this range adds three tests that name it. | Tests shall name the requirements that they verify (AGENTS.md) | |
| R3-2 | low | `src/core/agent/reads.rs:70` | `Agent::light_pending` lost its last production reader in this range (`app/work_names.rs` at 2816fa9c). It is now a public read of the link that only tests use, outside `cfg(test)`. `asks_light_model` (`reads.rs:75`) was already in that state before the range. | COMP-4, tea section 11 | |
| R3-3 | low | `src/core/agent/asks_tests.rs:97-102`; `src/core/agent_tests.rs:22-71` | Duplicated test code: `a_question_that_the_light_model_takes_starts_no_job` builds the same `Api` literal as the helper `api()` of the same file (line 26). `the_name_of_an_image_labels_the_chip_of_its_session` (new) repeats `the_name_of_an_image_reaches_its_chip_in_the_group` and adds only the second session. | - | |

### R3-1: BOARD-22 named for the state of a session

Suggested fix: remove BOARD-22 from the three test comments and from the doc comment of
`session_state`, and name ADR 0021 or the BOARD ID that holds the heartbeat. Because no requirement
states the board states, note the gap in the pull request or the handoff. Per the user's rule for
#177, do not open a new ticket.

### R3-2: test-only reads outside cfg(test)

Suggested fix: put `light_pending` and `asks_light_model` under `#[cfg(test)]`, as `to_agent` is.
The other way: delete them and assert on the outs in the tests (`Out::Light { checking: true }`,
an `AskApi` command).

### R3-3: duplicated test code

Suggested fix: use `api()` in `a_question_that_the_light_model_takes_starts_no_job`. Fold the
second-session check into `the_name_of_an_image_reaches_its_chip_in_the_group` and keep one test
with CLAUDE-37, CLAUDE-38 and CLAUDE-47.

## Checks run

- I ran only read-only git commands in the worktree. No cargo ran there.
- I extracted `git archive bf4c2711` into `/data0/tmp-s4/critic-314e-3`, built it with its own
  target and `CARGO_INCREMENTAL=0`, and deleted it afterwards.
  - `cargo clippy --all-targets -- -D warnings`: clean.
  - `cargo nextest run --lib --test governance --no-fail-fast`: 3950 run, 3949 passed, 1 failed,
    12 skipped. The one failure, `setup::doctor::tests::this_checkout_is_the_zendo_repo`, comes
    from the archive, which has no `.git`. It is not a defect of the change, and round 2 saw the same
    failure. The new tests pass:
    `a_session_whose_question_waits_takes_the_board_only_in_claude_code` and
    `the_name_of_an_image_labels_the_chip_of_its_session`. So do `code_size`, `traceability` and
    the graph baseline tests.
- `.githooks/commit-msg` accepts the messages of b397c4d3, da6a2407 and bf4c2711.
- I compared the requirement IDs on the removed and added lines of the range diff: no ID is lost.
- Not run: doc tests, and the integration tests other than governance.
