# Critic review of 496fca67 (issue #314), round 2

Commit on `refactor/link-names`: `496fca67` fix(board): build the board sessions only while zendo
has a board. It answers L1 and L2 of [round 1](critic-314r-1.md). I ran no cargo command.

## Verdict

**ACCEPT.** L1 and L2 are fixed. No new finding blocks the commit.

## L1: fixed

- `BoardLink::opened` is `self.dir.is_some()`. `BoardLink::watch` returns `None` exactly when
  `self.dir` is `None` (`let dir = self.dir.clone()?;`). The early return in `board_sub` therefore
  gives the same value in both cases: `None` without a board, and the same `Sub::Board(watch)` with
  one.
- The work that the early return skips (`zendo_ids`, `zendo_name`, `board_state`) only reads the
  model. No effect and no state change is lost.
- A board that opens later is not dropped. `board_sub` is a pure function of the model, and
  `sub::subscriptions` is computed again after each message (`runtime/driver.rs:255` and
  `driver_sources.rs:88` sync it with the services). `Msg::board_open` sets `dir`, so the next sync
  gets `Some`.
- `Agent::has_board` passes the child query through 1:1, the same way as `board_holds`.
  `tests/app-graph.md` lists the new reads `BoardLink.opened` and `Agent.has_board`, and nothing
  else changes there.
- `the_group_gives_the_watch_of_the_board` now checks that `has_board` agrees with `board_watch`
  before and after the open.

## L2: fixed

- `the_answer_to_a_task_of_the_board_gives_only_its_command` goes through `Agent::update` only. It
  opens the board, folds a task with no target, ticks with all sessions ready, takes the request
  from `Out::BoardAsk`, and then answers through `transcript::Msg::Choose`. The test has the
  COMP-4 shape.
- The test runs the `Some(msg)` arm of `BoardLink` `Msg::Reply`. That arm returns the append and
  `Out::Replied`. The test asserts that the outs of the group are exactly
  `[Out::BoardCmd(Cmd::Board(BoardCmd { ask: Append, .. }))]`. This proves that `Replied` stays in
  the group (`lift::board_said` drops it) and that no `agent::Cmd::Reply` reaches the agent (the
  `replied` guard in `lift.rs`).
- The comment of `the_outs_of_the_board_become_outs_of_the_group` now calls it a unit test of the
  lift and names the two tests through `update`.
- The new test names COMP-3, COMP-4, COMP-7 and BOARD-10. Each ID is in a requirement table.

## Other checks

- No key changes. The commit touches no keymap, action or `esc` code.
- Size: `board.rs` has 119 lines and `reads.rs` 170. `board_link.rs` has 328 lines, but only 261
  of them are code, which is under the 300 limit of `tests/governance/code_size.rs`.
- No version bump. Commit 787744bc dropped that rule, and the earlier commits of the branch keep
  0.165.118 too.
- The commit message has a header within 72 characters, a Motivation/Modifications/Result body,
  and no AI attribution.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| L1 | `src/core/app/board.rs` (`board_sub`) | low | From round 1: the session list was built without a board. | Return early on `!app.agent.has_board()`. | fixed |
| L2 | `src/core/agent_tests.rs` | low | From round 1: no test through `update` checked that the board answer gives only `BoardCmd`. | `the_answer_to_a_task_of_the_board_gives_only_its_command`. | fixed |
