# Critic review of c361241a (#295, a question of a fork blinks), round 1

Verdict: **REJECT**. The code is right for questions. Two medium findings block the merge. The fix of
#2 is about three lines plus tests. #1 needs requirement text that the user approves.

## What holds

- **Behavior.** `attention::calls` sends a session key to `turn_ended`, which rings and blinks as
  before. It sends a fork key to `fork_turn_ended`, which blinks with no bell, and only while
  `!sees_fork`. Any other key does nothing. `id_of_key(session_key(n)) == Some(n)`, so
  `on_question` and `board_ask` behave as before for a session. A key that is not a fork
  (`fork_id` filters on `fork_of`) and a side chat still do nothing. A fork whose parent is gone
  returns early, as before. `chat_turn_ended` is unchanged: the guard, then the same match moved
  into `calls`. The blink ends through the shared `attention_tick` path (`ForksSeen` when the user
  sees the fork or the fork closes).
- **`board_ask` for a fork (BOARD-10, ACT-11).** The question goes to the fork's thread, `!` shows
  (ASIDE-20), and the parent's button or the fork's tab blinks with no bell. This matches the code
  path of a question of the agent of the fork.
- **The session test still passes.** `tests/sessions_term/activity.rs::a_question_away_rings_and_blinks`
  (ACT-11) is unchanged and passes. The log `/tmp/s4-check-295a.log` shows 4990 passed, the doc
  tests passed, and format-check passed, also with `--base 14254ff9`.
- **Snapshots.** The commit adds one new file, `tests/snapshots/fork-question-blink.frames`, and
  changes no existing snapshot. Against `fork-blink.frames` the only differences are `F6!` in both
  frames and `0-0!` in the second frame. These are ASIDE-20, and they shift the later columns by
  one. The blink colors are the same as in `fork-blink` (`#CDA699` on F6 in the hidden frame,
  `#B1B393` on the tab in the shown frame). Without the change F6 would have its plain color, so
  the snapshot follows from the change. `fork_blink` now goes through `fork_scene`, and the commit
  does not touch `fork-blink.frames`, which still passes. The repository folder is
  `snap-fork-question-blink`, its own folder.
- **Perception test.** The code has no perception tests yet, so the milestone
  (`docs/milestones/visual-evidence-snapshots.md`, EVID-44) applies: the pull request describes the
  blink in words. No perception test is due.
- **The graph drop is real.** `questions.rs` no longer imports `SESSIONS` or `session_key`. It had
  its own copy of the session half of `id_of_key`, and it now calls `attention::calls`. No new edge
  appears elsewhere: `attention.rs` already depended on `SESSIONS` and `id_of_key`, and
  `questions → attention::fn` and `board_deliver → attention::fn` existed before. The baselines go
  down, not up.
- **Size and rules.** `attention.rs` has 198 lines, `board_deliver.rs` 173 and `questions.rs` 68.
  The new functions are short. The core does no IO. No version bump is due (the worktree
  `AGENTS.md` and ADR 0041 apply). The commit header is in the right format, the author is the
  user, and the commit names no AI tool. The tests name their requirements. The style of the tests
  (root functions on `App`) is the same as the rest of `attention_tests.rs` and
  `board_deliver_tests.rs`.
- **Test-first order.** One commit cannot show the order. The hidden-fork test and the board test
  would fail on the parent commit. The seen-fork test guards a case that already passed.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | Commit body `Closes #295`; `docs/zendo/attention-forks.md` (ATTN-13); `docs/zendo/activity.md` (ACT-11) | Medium | AGENTS.md Documentation and requirement authority; Failure requirements ("IF a fix corrects behavior that no requirement covers, THEN … add a requirement"); Commits (`## Requirement changes`, `.githooks/pr-requirements.sh`) | No requirement states the new behavior. ATTN-13 covers only "the answer of a fork, or its turn in its terminal, ends". ACT-11 says a question "shall ring and blink". ADR 0046 (draft) says a session's requirement holds for a fork unless the fork's difference is stated. The tests cite ATTN-13 and ACT-11, but they assert something that neither text says, including "rings nothing". #295 is a Task whose to-do is to state this in the docs. A pull request that closes it fails `pr-requirements.sh` unless it changes a specification file and lists the changed ID. | Put the proposed wording in the pull request for the user. For example, ATTN-13: "When the answer of a fork, or its turn in its terminal, ends, or a question of its agent waits (ACT-11), while the user does not see the fork, …". In the prose of `attention-forks.md`: "A question of a fork rings nothing." Keep the pull request in draft until the user approves the wording, then commit it with a `## Requirement changes` item. Until then, write "Part of #295" in place of "Closes #295". |
| 2 | `src/core/app/board_deliver.rs:48-54` (`board_send`, the fork returns before the `Msg::Blink` of lines 58-67); `src/core/app/board_deliver.rs:82` (`board_held`, `if r < SESSIONS`) | Medium | ADR 0046 ("forks behave as regular sessions"); #295, whose body names "a question **or a board message** of a fork" | The change leaves out the board-message half of #295. A board message delivered to the chat of a hidden session blinks, but one delivered to a hidden fork does not. Held deliveries (BOARD-37) ring and blink for a session but call nothing for a fork, though `board_link::deliver` can give `Held(r)` with `r` a fork. Now that `calls` exists, keeping the `r < SESSIONS` guard is the only thing that keeps forks different. For BOARD-2 the user rarely notices, because the fork's turn end blinks later (ATTN-13). For BOARD-37 the difference is real: nothing calls the user. | In `board_held`, use `app_attention::calls(app, cmds, &key_of_id(r))`: a session rings and blinks as before, and a fork blinks with no bell. In `board_send`, after the `transcript::Msg::Ask` of the tab branch, call `app_attention::calls(app, cmds, &key)` when `r >= SESSIONS`. For a fork this is a blink with no bell, the same as `Msg::Blink` for a session. Add two tests in `board_deliver_tests.rs`. If the change leaves this out on purpose, the pull request must say so and name an existing issue or the handoff plan, and #295 must not close. |
| 3 | `tests/evidence/snapshots.rs`, comment of `fork_question_blink`: "The frames are those of `fork_blink`." | Low | Accuracy of a test comment | The frames are not the same: they add `!` on `F6` and on the `0-0` tab (ASIDE-20). Only the steps are shared. | "The steps are those of `fork_blink`; the frames add `!` on `F6` and on the tab (ASIDE-20)." |
| 4 | `src/core/app/attention_tests.rs` (the two new tests), `src/core/app/board_deliver_tests.rs` (new test): asserts "a question of a fork rings nothing" | Low | AGENTS.md Tests (tests name their requirements); ADR 0046 note | No ring is the default that the change keeps on a point that is still open (the note of ADR 0046). The test comments present it as settled behavior under ACT-11 and ATTN-13, so a later decision would not find these assertions. | Add to the comments: "no ring: the kept default of the open point of ADR 0046". Or point to the requirement text once #1 is approved. |
| 5 | `src/core/app/attention_tests.rs::a_question_of_a_hidden_fork_blinks_its_parent_and_then_its_tab` | Low | ATTN-13 "until the user sees the fork" | The test does not show that the blink of a question ends when the user opens the fork's tab. The shared path is covered for the turn end by `a_shown_parent_blinks_the_tab_of_the_fork`. | Optional: at the end of the test, show the fork's tab, run `attention_tick`, and assert `fork_since(fork) == None` while `fork_waits` still holds. This shows that the `!` stays after the blink ends. |
| 6 | The pull request description | Low | EVID-44 (milestone of the snapshots) | The change alters what the user sees over time (a blink). | In the pull request, describe in words what blinks, where, and until when. No perception test is due while the milestone holds. |
