# Critic review of 51967b7c (#295, fixes of round 3), round 4

Verdict: **ACCEPT**. F1 to F4 are fixed. The new pair `core::agent::Agent → core::board_link::BoardLink
(reads)` is an honest read of a parent of its child through a query. Behavior, snapshots and the
keys of the graph do not change. The new findings are Low and optional.

## Round-3 findings

| # | Outcome | Evidence |
|---|---------|----------|
| F1 | Fixed | `Agent::board_holds(&self, n: usize) -> bool { self.board.holds(n) }` is in `src/core/agent/reads.rs:18-21`, next to `agent_running`, with the same shape as `Docs::backup_holds`. `ui/cli.rs:205` (`agent_label`) and `ui/side_tabs.rs:53` (`marked`) call `query::agent(app).board_holds(..)`. `app::board::board_holds` is deleted, and the two `use ... board` imports go with it. A grep of `src` and `tests` finds no other caller. In the graph, the edges `ui::cli::fn → app::board::fn` and `ui::side_tabs::fn → app::board::fn` go. `BoardLink.holds` leaves the rows of `root` and `core::app::board`, and `Agent.board_holds` shows in the rows of `root`, `ui::cli` and `ui::side_tabs`. The counts of the `root` row go down (1982/3902 → 1980/3900), and so do those of `core` (5392/5891 → 5390/5889). The summary keys of `tests/app-graph.md` and `tests/graph-baseline.toml` do not change, and governance passes in the log. |
| F2 | Fixed | The test `the_fuse_marks_the_sessions_whose_deliveries_it_holds` now ticks once more while the fuse holds, with session 2 not `ready`, and asserts `marks == [fork]`. This tick reaches `BoardLink::tick`, because the link waits for no answer (otherwise the marks would stay `[2, fork]` and the test would fail). Without `self.held.clear()` at `board_link.rs:186`, `held` would still hold `2` from the earlier ticks, `marks` would be `[2, fork]`, and the assertion would fail. The comment of the test names the new step. |
| F3 | Fixed | After the delivery to session 2, the test switches back to agent session 0 and asserts `[false, false, false]` for `F6!`, `F8!` and `0-0!`, with the screen in the failure message. A comment says why: the tabs of fork `0-0` show only on the chat of its parent. The test comment now says "the three `!` go". |
| F4 | Fixed | The doc of `agent_label` now names all three reasons for `!`: the Claude Code session waits, a question of the agent of one of its tabs waits (ASIDE-20), and the fuse holds the deliveries to it (BOARD-37). |

## Checks of the brief

- **Is `Agent → BoardLink (reads)` an honest parent read?** Yes. `BoardLink` is the field `board`
  of `Agent`, so it is the direct child. `BoardLink::holds(&self, n: usize) -> bool` takes `&self`
  and a fact, with no `&mut`, no callback and no type parameter. It gives a flag, which is a fact
  (`.skills/tea-component/SKILL.md` step 4). The root now reads `Agent::board_holds`, a query of
  its direct child `Agent`. It no longer reads past it through `Agent::board() -> &BoardLink`.
  `holds` reads only `held`, which `BoardLink` derives in its own `update` (`tick`/`deliver`,
  `UserAsked`). One owner holds it.
- **Behavior unchanged.** The two call sites compute the same `bool` as before:
  `app.agent.board().holds(id)` and `query::agent(app).board_holds(id)` read the same field. No
  snapshot, baseline or keymap file is in the commit.
- **Tests.** The unit test still names COMP-4 and BOARD-37 and uses only `board_link` and its
  helpers. The integration test keeps its one `arrange`. The log `/tmp/s4-check-295d.log` shows
  clippy clean, 4995 tests passed, the doc tests passed, and format-check passed with and without
  `--base 14254ff9`.
- **Commit.** The header `refactor(board): read the held marks through the agent group` is a
  Conventional Commit of 61 characters with no period. The body has `Motivation:`,
  `Modifications:` and `Result:` and ends with `Refs #295`. The author is the user. There is no
  attribution line, and no AI tool is named.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|----------|----------|------|---------|---------------|---------|
| G1 | `tests/chat/board.rs` (`the_fuse_holds_a_chain_until_the_user_asks`, last assertion) | Low | AGENTS.md Tests (a test fails on the defect that it guards) | `[false, false, false]` checks that the text `0-0!` is absent. If the tab of the fork were not drawn at all after `switch_session(0)`, the check for `0-0` would still pass. Today the same layout shows `0-0!` earlier in the test, so the risk is small. | Also assert that the screen contains the tab `0-0`, for example `shown.contains("0-0")`. | open (optional) |
| G2 | `src/core/ui/cli.rs:200-202` (inline comment in `agent_label`) | Low | Accuracy of comments (duplication) | Since F4, the doc of `agent_label` names ASIDE-20 and BOARD-37. The inline comment above the condition says the same thing again. | Remove the inline comment, or keep only the part that the doc does not say. | open (optional) |
| G3 | `tests/chat/board.rs:529` (drive condition) | Low | Consistency (no rule broken: tests may read the children of the agent group, per `reads.rs`) | The test still reads `query::agent(x[0]).board().holds(fork)`, while the code now has `board_holds`. | Optional: use `query::agent(x[0]).board_holds(fork)`. | open (optional) |

## Verdict

**ACCEPT**. F1 is fixed: the view now asks the agent group, the direct parent of the board link,
through a query that gives a fact. F2 to F4 are fixed, and each one has a test or a doc that shows
it. G1 to G3 are Low and optional. N6 (the `Closes #295` in the body of c361241a) still goes to the
pull request, as rounds 2 and 3 said.
