# Critic review of 67bfc2a7 (#295, the board half of a fork that blinks), round 2

Verdict: **ACCEPT**. Findings 2 to 5 of round 1 are fixed. The behavior is right for sessions
and for forks. No snapshot, baseline or version line changed. The new findings are all Low. N1
also points at a defect that the commit did not cause (BOARD-37 `!`); it must go to the pull
request.

## Round-1 findings

| # | Outcome | Evidence |
|---|---------|----------|
| 1 | Not in this commit (goes to the PR) | The new commit says `Refs #295`, but the body of c361241a still ends with `Closes #295`. See N6. |
| 2 | Fixed | `board_send` (`board_deliver.rs:49-56`): the fork branch sends `transcript::Msg::Ask` and then returns `app_attention::calls(app, cmds, &key)`. `board_held` (`:85`): `calls(app, cmds, &key_of_id(r))` replaces `if r < SESSIONS { turn_ended }`. |
| 3 | Fixed | `tests/evidence/snapshots.rs`: "The steps are those of `fork_blink`; the frames add `!` on `F6` and on the tab (ASIDE-20)." This matches the frames: `F6!` in both, `0-0!` in the second. |
| 4 | Fixed | The comments of the three question tests now read "the kept default of the open point of ADR 0046 … not a settled reading of ACT-11". This matches the note of ADR 0046 (draft). See N3 for the two board tests, which reuse the wording where it does not apply. |
| 5 | Fixed | `a_question_of_a_hidden_fork_blinks_its_parent_and_then_its_tab` sends `SidesMsg::Show { session: 0, key: Some(key) }` and runs `attention_tick`. It then asserts `sees_fork`, `(fork_since, blinking) == (None, false)` and that `fork_waits` still holds, so the `!` stays. |
| 6 | Not in this commit (goes to the PR) | — |

## Checks of the brief

- **A session in `board_send` is unchanged.** `side_chats::is_tab` is false for a session key, so
  the session takes the old path: `send_now`, then `Msg::Blink` while `!sees(r)`. The comment at
  line 59 still holds.
- **A session in `board_held` is unchanged.** `calls` matches on `id_of_key(key_of_id(r))`.
  `key_of_id(r) = session_key(r)` for `r < SESSIONS`, and `id_of_key` finds the exact `n` with
  `session_key(n) == key`. So `turn_ended(r)` runs as before, with the bell and the blink. A fork
  goes to `fork_turn_ended`. For a fork that has closed, `session_of` is `None` and the function
  returns early. A fork in its terminal (`board_slot` is `Some`) takes `board_send_cli` and does
  not blink. A session in its terminal does not blink either, so the two agree.
- **A fork that the user sees does not blink.** `fork_turn_ended` checks `!sees_fork` before it
  sends `Fork`. This is the guard that `a_question_of_a_seen_fork_does_not_blink` covers. The board
  paths have no test of their own for a fork that the user sees (N4).
- **No double blink or ring.** `Attention::start_fork` adds a fork only when
  `fork_since(fork).is_none()`. A second `Fork` from the turn end that the board message starts
  keeps the first `since` and does not restart the pulse (`a_fork_blinks_through_the_slot_of_its_parent`).
  `Fork` never returns `Out::Call`, so a fork never rings. While a message waits behind a running
  turn, `chat_turn_ended` with `queued` calls nothing. The session path is unchanged.
- **The new tests fail on the old code.** On c361241a, `board_send` returned before any call for
  a fork, and `board_held` skipped `r >= SESSIONS`, so `fork_since(fork)` was `None` in both new
  tests. Each test names its requirements (BOARD-2 or BOARD-37, ATTN-13, ASIDE-20). The log
  `/tmp/s4-check-295b.log` shows the zendo 0.165.118 build, 4992 tests passed, the doc tests
  passed, and format-check passed with and without `--base 14254ff9`. The three board tests and
  the extended attention test are in the list.
- **No `!` for a board message.** This is right by ASIDE-20, which covers "a question of the agent
  … (ASK-2)". BOARD-2 delivers the message "as a question of the user", so no question of the
  agent waits and the tab gets no `!`. For a held delivery, ASIDE-20 is still not the rule that
  applies: BOARD-37 is (N1).
- **Rules.** The core does no IO, because `calls` only sends attention messages. `board_deliver.rs`
  has 174 lines, and `board_send` is about 55 lines. No new import edge: `app_attention` was
  imported already. No snapshot, `tests/*baseline*` or `Cargo.toml` changed. The header has 68
  characters and is a Conventional Commit. The author is the user. There is no attribution line.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|----------|----------|------|---------|---------------|---------|
| N1 | `src/core/app/board_deliver_tests.rs:174-176` (comment of `a_held_delivery_to_a_hidden_fork_blinks_its_parent`); the commit body ("show no `!` (ASIDE-20)"); `src/core/app/board_deliver.rs::board_held` | Low (comment); the gap it points at is a Medium defect that the commit did not cause | BOARD-37 (`board-limits.md`, `implemented`): "hold the next deliveries, show `!` on the buttons of their sessions"; AGENTS.md Defects | The test names BOARD-37 and says "the tab shows no `!`". BOARD-37 asks for the opposite. The assertion itself (`!fork_waits`) checks only ASIDE-20, which is right. The real gap is older: nothing shows the `!` of BOARD-37 for a session either. The `!` on a button comes only from `cli().state(n) == Waits` or `side_tabs::asks` (`ui/cli.rs::agent_label`), and `board_held` adds an `Info` item and calls the user, nothing more. | In the test, drop "so the tab shows no `!`", or change it to say that ASIDE-20 shows no `!` because no question of the agent waits. Put the missing BOARD-37 `!`, for sessions and for forks, in the pull request or an existing issue, or fix it in a commit of its own. | open |
| N2 | `src/core/app/board_deliver_tests.rs:98-99` (doc of `with_hidden_fork`) | Low | Accuracy of a test comment | The doc says "the chat on agent session 2, and the fork `0-0` of agent session 1". The code opens the fork of session 0 (`OpenFork { session: 0 }`, `ids::fork(0, 0)`) and switches the chat to session 1. `with_fork` in `attention_tests.rs` counts sessions the same way as the code ("of agent session 0"). | "the chat on agent session 1, and the fork `0-0` of agent session 0". | open |
| N3 | Comments of `a_board_message_to_a_hidden_fork_blinks_its_parent` and `a_held_delivery_to_a_hidden_fork_blinks_its_parent` | Low | AGENTS.md Tests (a test names what it verifies) | Both comments give "no bell" as "the kept default of the open point of ADR 0046". That open point is only whether a *question* of a fork rings. For BOARD-2, a session gets `Msg::Blink`, which is "with no call", so no bell for a fork is simply what a session does. For BOARD-37, a session rings "as at the end of a turn", and the end of a fork's answer rings nothing (ATTN-13), so no bell follows from ATTN-13. A later decision on the open point would find these two tests by mistake. | BOARD-2 test: "no bell, as for a session (`Msg::Blink` makes no call)". BOARD-37 test: "no bell, as at the end of the answer of a fork (ATTN-13)". | open |
| N4 | `src/core/app/board_deliver_tests.rs` | Low | AGENTS.md Tests | The commit rewrote the session path of `board_held` (now `calls` → `id_of_key` → `turn_ended`). No test checks that a held delivery to a hidden session still rings once and blinks. `the_fuse_holds_a_chain_until_the_user_asks` checks only the `Info` item. No test checks that `board_send` or `board_held` to a fork that the user sees does not blink. The shared guard covers that case today. | Add `a_held_delivery_to_a_hidden_session_rings_and_blinks` (`bells() == 1`, `since(n).is_some()`). Optionally add a `board_send` to a seen fork that asserts `fork_since(fork) == None`. | open |
| N5 | `board_deliver_tests.rs::{with_hidden_fork, fork_waits}` vs `attention_tests.rs::{with_fork, fork_waits}` | Low | Maintainability | `fork_waits` is copied word for word, and `with_hidden_fork` is `with_fork(1)`. | Optional: share one test helper. Otherwise no change. | open |
| N6 | Body of c361241a (`Closes #295`) | Low | Round-1 finding 1; AGENTS.md Commits (`## Requirement changes` for a PR that closes a Task) | The new commit uses `Refs #295`, but the earlier commit of the same branch still says `Closes #295`. If the branch reaches `main` with its commits (a merge commit, not a squash), GitHub closes #295 from that message, whatever the PR description says. | Before the merge, either the user approves the requirement text (finding 1) or the merge is a squash with a PR body that says `Refs #295`. Or reword the commit while the branch is still a draft. | open |

## Verdict

**ACCEPT** for findings 2 to 5. N1 to N6 are Low and do not block. N1 and N6 must reach the pull
request: the BOARD-37 `!` gap is a defect of `implemented` code that this change did not cause,
and `Closes #295` is still in the history of the branch.
