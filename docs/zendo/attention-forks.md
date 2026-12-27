---
status: "approved"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "attention.md"
next: "attention-sound.md"
level: "what calls the user back when the answer of a fork or its turn in its terminal ends"
note: "ATTN-13 widened on 2026-12-21 to the questions and the board messages of a fork (#295), auto-approved for the final review of the user (2026-12-21); a question of a fork rings nothing (the open point of ADR 0046, decided the same way). Split from attention.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. ATTN-13 comes from the decision of the user on 2026-12-13 (issue #252); the user approved it on 2026-12-15 (#296)."
---

# Attention for forks

When a turn ends, what the user sees, and what rings and blinks, are in [Attention](attention.md).
This document states the turns of a [fork](forks.md).

**Forks.** The end of the answer of a fork is no turn of ATTN-1 and ATTN-2: it rings nothing. A question of a fork, and a message of the board to it, blink as the end of its answer does and ring nothing. Its
turn in its terminal (FORK-20) is a turn of that terminal: the bell follows the terminal (ATTN-1),
also while the tab of the fork is open, and the blink follows whether the user sees the fork
(ATTN-13), in place of ATTN-2. When the user sees a fork is in [Attention](attention.md), under
**Seen**.

## Architecturally significant requirements

| ID     | Pattern  | Requirement | Source |
| ------ | -------- | ----------- | ------ |
| ATTN-13 | Event   | When the answer of a fork, or its turn in its terminal, ends, or a question of its agent waits (ACT-11), or a message of the board comes to it or is held for it (BOARD-2, BOARD-37), while the user does not see the fork, the system shall blink the button of its parent agent session while the chat of the parent is not on the screen, and the tab of the fork while it is, until the user sees the fork or the fork closes. | User, 2026-12-13; User, 2026-12-21 |

### Acceptance tests

The tests are in `tests/sessions_term/attention.rs`.

**`the_end_of_a_fork_blinks_its_parent_and_then_its_tab`** (unit test of the frame; verifies ATTN-13)

- Given fork `0-0` of agent session 1, and the chat on agent session 2.
- When its answer ends, the user chooses agent session 1, and then the tab of `0-0`.
- Then `F6` blinks, then the tab of `0-0`, and then nothing.

Test of a detailed case: `a_closed_fork_ends_its_blink` (ATTN-13).
