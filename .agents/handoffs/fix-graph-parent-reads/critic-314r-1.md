# Critic review of e1a2b9b4 and 82d61b54 (issue #314), round 1

Commits on `refactor/link-names`:

- `e1a2b9b4` refactor(agent): build the link and board messages in the group
- `82d61b54` refactor(agent): lift the outs and the watch of the board to the group

Checked against AGENTS.md "Architecture" (COMP-1 to COMP-8, TICKET-1),
`docs/zendo/internals/components.md` and `.skills/tea-component/SKILL.md` §11. I ran no cargo
command. The implementer's report says the full check passed on each exact tree.

## Verdict

**ACCEPT.** No finding blocks the commits. Two low findings are optional improvements. Four
info notes need no change.

## What holds

1. **Behavior is unchanged.**
   - `BoardCmd`: `agent_said` handles it at the same place in its loop over the outs as the old
     `Out::Board(Command)`. The value is the same. Before, it was `Cmd::agent(cmd)` through
     `From<board_link::Cmd> for agent::Cmd` (`Cmd::Board`). Now it is `Cmd::Agent(Cmd::Board(cmd))`,
     built in `lift::board_said`. The order of the commands does not change.
   - `Replied`: at a02a2046 the only consumer of `Out::Board(Replied)` was the drop arm of the
     root (`Context(_) | Replied => {}`). `lift::replied` reads the raw outs of the board
     (`board_link::Out::Replied`) before the lift, so moving the drop into the group has no
     effect. `an_answer_goes_to_the_board_or_to_the_agent` still covers that path through
     `update`.
   - `board_sub`: it gives the same result. `BoardLink::watch` has the same body as the old root
     code: the same `dir`, `repo`, the same filter of the posts by repo, and the same tuple. The
     only cost is extra work when there is no board (L1).
2. **The drops are real.**
   - The pairs that left are names and reads deleted from the root: the uses of `link::Msg`,
     `link::cmd::Question` and `board_link::msg::{Msg, Out}`, and the reads of
     `BoardLink.{dir, repo, state}`.
   - The root has no 1:1 wrapper and no view that holds a moved getter. No pattern from §11 hides
     an edge: the constructors are associated functions on the root's own child `agent::Msg`, as
     in `sound::Msg::…()`. The root does `.map(Sub::Board)` on the query value and reads none of
     its fields.
   - `Agent::board_watch` passes the child's query through 1:1, the same way as `board_holds`.
     The design still changed: the decision about what the source watches (the live posts of
     this repository) moved from the root into the board, which owns it.
   - The new pair `Agent → BoardWatch (uses)` is honest. The group names the plain data that its
     child's query gives.
3. **The reasons for what stays in the root hold.**
   - The throwaway job: both trials were measured (`tea_flat_messages` +1, or
     `Agent → RecapJob` +1).
   - `board_link::Session`: the root's facts in `board_tick`.
   - `BoardWatch` in `Sub::Board`: the root carries it to the runtime, and subscriptions per group
     are out of the scope of #314.
4. **Tests and the other rules.**
   - Each new test names its requirements. NAMES-15 and NAMES-16 stay on
     `ask_light_asks_the_light_model_or_gives_the_prompt_back`.
   - `the_board_answers_through_the_group` and `the_group_gives_the_watch_of_the_board` have the
     COMP-4 shape: a model and a message in, the outs checked.
   - Size limits: the code lines without comments are within 300 per file (agent.rs about 294,
     board_link.rs about 258, new.rs about 287, cli.rs about 271). `Agent::route` is about 57
     lines. `agent_said` is at 70 body lines (I2).
   - No AI attribution in the code or the messages. Both commits say `Refs #314`.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| L1 | `src/core/app/board.rs:33-43` (`board_sub`) | low | `board_sub` now builds the session list on every `subscriptions()` call, also when zendo has no board: `SESSIONS` (5) plus the forks, each with `zendo_name` (a `String`) and a thread lookup. The driver calls `subscriptions()` about five times per pass (`driver_sources.rs` 35/54/70/88, `driver.rs` 255). The result is the same and the cost is small. | Optional: let `Agent::board_watch` / `BoardLink::watch` take `impl FnOnce() -> Vec<SessionInfo>` and call it only after `dir` is `Some`. Otherwise keep it as it is and note it in the PR. | open |
| L2 | `src/core/agent_tests.rs` (`the_outs_of_the_board_become_outs_of_the_group`) | low | The test calls the helper `lift::board_said` directly, not a model and a message (COMP-4). Through `Agent::update`, only `BoardContext` and `BoardCmd` are checked, and the claim "`Replied` stays in the group" is not asserted on the outs of the group. | In `an_answer_goes_to_the_board_or_to_the_agent`, also assert that the outs of the board answer are only `BoardCmd` (no other board out). Or keep the helper test as a unit test of the lift and say so in its comment. | open |
| I1 | `src/core/app/events.rs` (`ask_light`) | info | `ask_light` now takes any `agent::Msg`. A message that is not an ask never gives `Unasked`, so the function returns `None` ("asked") without a sign. The doc comment names `ask_name` and `ask_title`, and both callers use them. | None. | no change needed |
| I2 | `src/core/app/events_said.rs:12-92` (`agent_said`) | info | The six-variant board arm takes the function body to 70 lines of code, the exact limit (about 67 before). The next out will break the limit. | Later: one arm with a predicate on `Out` (`out if out.from_board()`), or a helper that routes the board outs. | no change needed |
| I3 | `src/core/app/board.rs` (`board_said`, `BoardContext(_) => {}`) | info | The arm drops an out, against §11 ("no arm drops one"). This was there before (`Context(_) \| Replied => {}`). The only sender takes `BoardContext` from the direct `update` in `board_posts_context`. | None. | no change needed |
| I4 | `src/core/agent/reads.rs:137` (`Agent::board()`) | info | No code in `src` calls it now. Only tests read it (`app/new_tests.rs`, `tests/chat/board.rs`). | None. It serves the tests. | no change needed |
