---
status: "draft"
date: "2026-12-09"
scope: "the merge of origin/main 4127f02c (side chats and forks) into tea-architecture: 386cc3b0, fbd5477a, 11bf556d"
reviewer: "a critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the merge of main (side chats and forks)

The merge ports the side chats and forks of main from the old modules `src/app` and `src/ui` into
the TEA core and runtime of the branch. The review found the port faithful except two medium
defects: a skipped uncommitted-changes check and a fork without the history of its parent.

## Scope

Reviewed: 386cc3b0, fbd5477a, 11bf556d; the ported modules, their tests, `KNOWN`, the ADR renumber.

Not reviewed: the unchanged code of main and of the branch.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| MRG-1 | medium | `src/core/app/fork_io.rs:85`, `side_chat_keys.rs:15`, `chat.rs:83` | The git check now answers later; a switch of session before the answer makes the action run for the new session with no dirty check, and a dirty answer names the checkout of the current session. Fix: carry the session and the key in `Then` and the folder in `what`, and use them on re-entry. | HISTORY-12, FORK-19 | fixed (ee8d8af1; fix review accepted) |
| MRG-2 | medium | `src/core/app/board_deliver.rs:28` | `send_now` replaced `dispatch` and skips `fork_side`: a board message to a fork opened with an empty `/fork` starts a fresh session without the history of its parent. Fix: send a tab without a session through `fork_side`, or keep it not ready until it has a session. | FORK-1 | fixed (ee8d8af1; fix review accepted) |
| MRG-3 | low | `src/core/app/forks.rs` `number_told` | Two `/fork` asks in flight get the same number and open a second tab with the same key. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| MRG-4 | low | `on_error` | `is_tab` where main used `is_side`: the error of a fork also gives its pending question back. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| MRG-5 | low | the unit tests of the side chats | The FORK-14 assertion "the forks stay" was lost with `Sides::clear`. | FORK-14 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| MRG-10 | medium | `src/core/app/board_deliver.rs:29` | The board decides at a tick that an empty fork is ready and its claimed messages come back later; a first question of the user to that fork in the window runs `fork_side` twice, overwrites the pending question, so it is never sent, and sends a second fork. Fix: skip `fork_side` while a question is pending, or send the board message through the queue of the tab. New in the review of ee8d8af1. | FORK-1 | fixed (d7a77009; fix review accepted) |
| MRG-11 | low | `src/core/app/forks.rs:46` `number_told` | It puts back an empty text for `chat.fork`, which adds a leading newline to the draft. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| MRG-12 | low | `src/core/app/board_deliver.rs` | A fork whose parent has no session gets the board message in its input with an error, and the sender gets no reply. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| MRG-20 | medium | `src/core/app/board_deliver.rs:31` | In the MRG-10 window, a board message queued in a fork tab is drained into the input as its label only by Esc (`stop_answer`), a failed fork (`side_failed`) or the exit of the agent (`reopen_sides`): the tagged text never reaches the agent, and after Esc the sender gets no answer. Fix: flag board messages in the queue and keep them out of TakeQueue and Unsend. New in the review of d7a77009; open for the user at the hand-off (the merge rounds ended). | FORK-1 | skipped (deferred by the user on 2026-12-09) |
| MRG-21 | low | `src/core/app/board_deliver.rs` | TurnEnded lands the id of a queued board message before it is sent, so the next message of the sender is no longer held. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
