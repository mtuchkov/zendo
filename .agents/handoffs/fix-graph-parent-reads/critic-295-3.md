# Critic review of 64c5e312 and 221ac1c4 (#295, fixes of round 2), round 3

Verdict: **REJECT**. N2 to N5 are fixed. N1 also fixes the behavior: the `!` of BOARD-37 shows,
for sessions and for forks. But the shape of the read is wrong. `app::board::board_holds` is a
1:1 wrapper in the root that adds a read of a grandchild past its parent
(`app.agent.board().holds(id)`). It adds no new item only because the item
`core::app::board::fn → core::board_link::BoardLink (reads)` already exists. An honest shape adds
no item and no read past the parent (F1). The other new findings are Low.

## Round-2 findings

| # | Outcome | Evidence |
|---|---------|----------|
| N1 | Fixed in behavior; shape rejected (F1) | `BoardLink.held` is filled in `deliver` while `turns >= FUSE`, cleared at the start of each real tick and by `Msg::UserAsked`, and reset by `Msg::Open`. `ui/cli.rs::agent_label` and `ui/side_tabs.rs::marked` show `!`. The test comment now says where the `!` of BOARD-37 comes from. The defect has a commit of its own that names the defect and its cause (AGENTS.md, Defects). |
| N2 | Fixed | `with_hidden_fork` is gone. `with_fork(1)` (`new_tests.rs`) says "the chat on agent session `shown`, and the fork `0-0` of agent session 0". This matches the code. |
| N3 | Fixed | BOARD-2 test: "No bell, as for a session: its blink of a message of the board makes no call (`Msg::Blink`)". BOARD-37 test: "No bell, as at the end of the answer of a fork, which rings nothing (ATTN-13)". Only the question tests still name the open point of ADR 0046. |
| N4 | Fixed | `a_held_delivery_to_a_hidden_session_rings_and_blinks`: `bells() == 1` and `since(2).is_some()`. It guards the session path through `calls → id_of_key → turn_ended`. `a_board_message_or_a_held_delivery_to_a_seen_fork_does_not_blink`: `(bells, blinking) == (0, false)`. `blinking()` covers forks (`!self.forks.is_empty()`), so the test fails if the `!sees_fork` guard goes. Both tests are guards of present behavior, so they pass on c361241a too; the brief of N4 asked for exactly that. |
| N5 | Fixed | `with_fork` and `fork_waits` live once in `new_tests.rs`, next to `tests::app()`. `attention_tests.rs` and `board_deliver_tests.rs` import them. |
| N6 | Not fixed (out of these commits) | The body of c361241a still ends with `Closes #295`. It goes to the pull request, as round 2 said. |

## Checks of the brief

- **`board_holds`: a 1:1 wrapper or an honest shape?** It is a 1:1 wrapper:
  `pub fn board_holds(app, id) -> bool { app.agent.board().holds(id) }`. The implementer kept it
  because a direct read from the view raised three keys. The graph does not hide the read:
  `BoardLink.holds` now shows in the row of `core::app::board` and in the `root` row (1980/3900 →
  1982/3902). No count went down, so the letter of §11 holds. The read is still a read of a
  grandchild past its parent, though. The parent of `board_link` is `agent`, not the root
  (Component tree). `Agent::board()` gives `&BoardLink`, which is a borrow and not a fact. The
  wrapper places the new read on an item that is already debt (`graph_foreign_reads`,
  `tea_edges_past_the_parent`), so the move of that item gets one more read to undo. See F1.
- **Is `BoardLink::holds` a query that gives a fact?** Yes. It takes `&self` and a `usize` and
  gives a `bool` (step 4). Only `agent`, the direct parent, may read it freely. The screen is part
  of the root, so the screen cannot read it as a query of a direct child of the root. Through a
  query of `Agent` it could: `query::agent(app)` is the direct child, and `ui::cli::fn → Agent`
  and `ui::side_tabs::fn → Agent` exist already.
- **One owner? Refilled and cleared at the right moments?** `held` is a fact that the owner
  derives in its `update` from `state`, `turns` and the sessions of the tick (pattern 4 of
  `docs/guides/elm-refactoring.md`). No query can compute it again without those sessions, so
  keeping it is right, and `BoardLink` is its only owner. The moments:
  - A question of the user clears it at once.
  - A delivery that goes some other way (a claim of another zendo, a message that ends), or a
    session or fork that closes or stops being `ready`, leaves it at the next real tick. A tick
    that waits for an answer or polls keeps the old marks; that is one beat at most, and a closed
    fork has no tab and no entry in `asks` anyway.
  - Offline, the tick clears the marks: offline, no agent runs and the deliveries wait for that
    reason, not for the fuse. This is acceptable.
  - The clear at the start of `tick` has no test (F2).
- **`!` as BOARD-37 says.** The button of a held session shows `!`, also while the user looks at
  it, and the `!` goes after the next question of the user. The integration test sees `F8!` and
  then no `F8!` after the delivery. That matches "show `!` on the buttons of their sessions, and
  deliver them after the next question of the user".
- **The reading for forks and ADR 0046.** By ADR 0046, a fork behaves as a session, and the tab is
  the button of the fork. The button of the parent marks too, as for every other `!` of a tab
  (ASIDE-20, through `asks`). That is consistent. `marked` gives a side chat no mark, because
  `id_of_key` gives `None` for a key that is no session and no fork.
- **The extended `the_fuse_holds_a_chain_until_the_user_asks`.** Extending the test is fine: the
  test keeps its one `arrange`, so `test_arrange` does not go up, and it still checks the chain of
  BOARD-37 end to end. The extension makes it check the `!` on `F6`, `F8` and `0-0` while the fuse
  holds. After the question of the user, the test checks only `F8` (F3).
- **Tests fail on the old code, named, COMP-4.** `the_fuse_marks_the_sessions_whose_deliveries_it_holds`
  does not compile without `holds`. It also fails if the `held.push` or the clear at `UserAsked`
  goes. It names COMP-4 and BOARD-37 and uses only `board_link`, `shared` and the id helpers of
  `text`. The screen assertions of the integration test fail on 67bfc2a7, which shows no `F8!`.
- **Snapshots, keys, rules.** No snapshot, baseline or keymap changed. The headers are
  Conventional Commits under 72 characters. The author is the user, and there is no attribution
  line. By AGENTS.md of this tree (ADR 0041), a commit needs no version bump. The log
  `/tmp/s4-check-295c.log` shows zendo 0.165.118: clippy passed, 4995 tests passed (all the new
  ones among them), the doc tests passed, and format-check passed with and without
  `--base 14254ff9`.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|----------|----------|------|---------|---------------|---------|
| F1 | `src/core/app/board.rs:32-36` (`board_holds`); its calls in `src/core/ui/cli.rs:204` and `src/core/ui/side_tabs.rs:53` | Medium | AGENTS.md Architecture (COMP-2: a component reads no model of another one); `.skills/tea-component/SKILL.md` step 4 and §11 (a count changes only with the design); elm-refactoring pattern 1 ("Not: a parent that reads a grandchild past its child") and pattern 4 ("Only the parent calls the query") | The root reads `BoardLink`, a child of `agent`, through `Agent::board() -> &BoardLink`. The wrapper is 1:1. It exists so that the read lands on an item that already exists (`core::app::board::fn → BoardLink`) and does not make new items from `ui::cli` and `ui::side_tabs`. That adds new code to a read past the parent that the TEA move must remove. The code base already has the honest shape: `Docs::backup_holds(path) { self.conflicts.holds(path) }` and `Agent::agent_running() { self.link.running() }`. | Add `pub fn board_holds(&self, n: usize) -> bool { self.board.holds(n) }` to `src/core/agent/reads.rs`, call `query::agent(app).board_holds(n)` from the two views, and delete `app::board::board_holds`. Then regenerate the graph: `BoardLink.holds` leaves the rows of `root` and `core::app::board`, and no key goes up. | open |
| F2 | `src/core/board_link.rs:186` (`self.held.clear()` in `tick`); `src/core/board_link_tests.rs` | Low | AGENTS.md Tests (a test fails on the defect that it guards) | If the clear at the start of `tick` goes, every test still passes. Without it, a mark stays until the next question of the user after its delivery went another way or its session stopped being ready, and `held` grows by one entry for each held session on every tick. | In `the_fuse_marks_the_sessions_whose_deliveries_it_holds`, tick once more while the fuse holds, with session 2 not `ready` (or with its message taken), before `UserAsked`. Assert `marks == [fork]`. | open |
| F3 | `tests/chat/board.rs` (`the_fuse_holds_a_chain_until_the_user_asks`, last assertion) | Low | AGENTS.md Tests | After the question of the user, the test checks only `F8`, not that `F6!` and `0-0!` go. The unit test covers the clear for both, so this is only a gap on the screen. | Optional: wait for the delivery to the fork as well, and assert `marks == [false, false, false]`. If a reason keeps `0-0` marked (for example, the mock agent asks), say it in a comment. | open |
| F4 | `src/core/ui/cli.rs:194-196` (doc of `agent_label`) | Low | Accuracy of a comment | The doc still says that `!` shows "while its Claude Code session waits for the user". Only the inline comment names ASIDE-20 and BOARD-37. | Add "or a tab of it waits, or the fuse holds its deliveries (ASIDE-20, BOARD-37)" to the doc. | open |

## Verdict

**REJECT**, for F1 alone. The behavior and the tests are right. The read must become a query of
`Agent`, which is the direct parent of `board_link`, so that the root reads a fact of its direct
child, as `Docs::backup_holds` does. The fix is small and no key goes up. F2 to F4 are Low. N6 still
goes to the pull request.
