---
status: "draft"
date: "2026-11-28"
version: "0.127.0"
spec: "../zendo/tea-demo/tea-demo.md"
level: "the scope, the temporary behavior, and the acceptance of one milestone"
note: "Not reviewed by the user. The items come from the code review of the tea demo of 2026-11-28 and from the critics of its fixes."
---

# Milestone: the tea demo as a clean example

`zendo tea-demo` ran and passed its tests. A code review on 2026-11-28 found 22 places where the
code worked but did not show the rule of its chapter, or lost data on a rare path; the critics of
the fixes found 14 more. The redesign of zendo copies its patterns from the demo, so the milestone
fixes these places first.

## Scope

In scope: TEA-1 to TEA-16 of [The tea demo](../zendo/tea-demo/tea-demo.md), and the items below.

Out of scope, with no milestone planned, because the demo has no part that needs them: the cache
of the view (VIEW-4, VIEW-6, VIEW-7), the animation (VIEW-8 to VIEW-10), and the merge of a
conflict (WRITE-12, WRITE-20 to WRITE-22).

## Temporary behavior

TEA-2 holds for each part that the demo has. These parts are not in the demo yet:

- The writer does not tell the number of the last frame that it wrote (FRAME-6, FRAME-7).
- The frame writes are not collected in a t-digest (FRAME-9, FRAME-10).
- A key message holds no time (MSG-3): nothing in the core reads or compares a time.

## Items

The IDs are those of the code review report `2026-11-28-tea-demo`; R-23 to R-36 came from the
critics of the fixes.

| ID | Problem | Breaks | Outcome |
| -- | ------- | ------ | ------- |
| R-1 | The store and the dialog named types of the board. | COMP-2 | fixed |
| R-2 | Each view named the message of the root. | COMP-4 | fixed |
| R-3 | The parent changed components with calls, not messages. | MSG-5 | fixed |
| R-4 | The tests of the core used the runtime. | CORE-1 | fixed |
| R-5 | The views held keys and a file name. | KEYMAP-5 | fixed |
| R-6 | The start of the watch blocked the UI loop. | ASYNC-1 | fixed |
| R-7 | The runtime gave each result its address. | COMP-6 | fixed |
| R-8 | A write destroyed a backup that waited. | WRITE-26 | fixed |
| R-9 | The exit did not try a failed write again. | WRITE-7 | fixed |
| R-10 | A failure of the running watch was no message. | MSG-7 | fixed |
| R-11 | A ticket field was written with no ticket. | TICKET-2 | fixed |
| R-12 | The modal background wrote no cell. | VIEW-12 | fixed |
| R-13 | `unsaved` and `save` could disagree. | CORE-3 | fixed |
| R-14 | A failed "keep mine" left a part of the file. | FAIL-2 | fixed |
| R-15 | The source test of the core missed a clock. | CORE-1 | fixed |
| R-16 | The root declared the subscriptions. | SUB-5 | fixed |
| R-17 | The board can hold tiles without a seed. | MODEL-6 | fixed |
| R-18 | The store and the overlay stack both hold the conflict. | MODEL-1 | no change needed |
| R-19 | The backup did not keep the permissions. | WRITE-5 | fixed |
| R-20 | An error or a panic left the terminal in raw mode. | none | fixed |
| R-21 | Three tests did not test what they named. | AGENTS.md | fixed |
| R-22 | `tea-demo.md` was too long. | AGENTS.md | fixed |
| R-23 | The check of `update` saw only `pub fn`. | COMP-1 | fixed |
| R-24 | A file and a backup that are both not valid block each write. | TEA-12 | fixed |
| R-25 | A read from before a write replaced the board. | TICKET-1 | fixed |
| R-26 | The checks of IO and of neighbors had gaps. | CORE-1 | fixed |
| R-27 | The link of the conflict relied on an empty stack. | OVERLAY-5 | fixed |
| R-28 | A failed write left a backup that stopped each write. | WRITE-6 | fixed |
| R-29 | No run cleaned the test folders. | AGENTS.md | fixed |
| R-30 | No test stopped a write halfway. | WRITE-6 | fixed |
| R-31 | A stale dialog touched the conflict of a second demo. | WRITE-26 | fixed |
| R-32 | A state file that is not text could not be replaced. | TEA-12 | fixed |
| R-33 | A failure named no file. | FAIL-6 | fixed |
| R-34 | Two demos on different screens rewrote the file without end. | TEA-10 | fixed |
| R-35 | A backup that cannot be read was named as the state file. | FAIL-6 | fixed |
| R-36 | After a first read that fails, the screen offers a write. | WRITE-33 | fixed |

## Acceptance

The milestone is accepted when the acceptance tests of [The tea demo](../zendo/tea-demo/tea-demo.md)
pass, each item has an outcome that a critic accepted, and the checks of
`crates/zendo-checks/tests/governance/tea_demo_source.rs` pass (CORE-1, CORE-8, COMP-1, COMP-2, COMP-6, COMP-11,
KEYMAP-5).

## Open items

The user accepted these rules on 2026-11-28 and 2026-11-29, as rules of zendo. Each is now a
requirement in the specification of its subject.

| Proposal | Specification |
| -------- | ------------- |
| A parent changes a child only with a message. | components |
| A component names no parent and no sibling; the core, with its tests, names no runtime. | components, core |
| The runtime gives a result as a message of the component and does not know its place in the tree. | COMP-6 |
| A value from a second source answers a new request; data that events edit is inside the ticket field (R-17). | TICKET-2 |
| Each name of a key on the screen comes from the keymap. | keymap |
| A source starts and stops outside the UI loop; its failure is a message. | SUB-2, MSG-7 |
| A write removes only its own backup; a choice applies only to the versions that the conflict showed. | file writes |
| After each write of its own, the core reads the file again. | file writes |
| The backup has the permissions of the file. | WRITE-5 |
| A backup beside no valid version: a failure with the step for the user, and no write (R-24). | file writes |
| The background of a modal overlay dims the screen. | VIEW-12, the book |
| The terminal goes back to its state after an error or a panic. | failures |
| TEA-2 as a list of rules, each with a test; checks of the documents in `cargo test`. | TEA-2, AGENTS.md |

| At the exit, a version marked not saved and the write of a choice also count. | WRITE-7 |
| A change that only fits loaded data to the screen is not saved. | WRITE-32 |
| After a first read that fails, the system writes nothing (R-36). | WRITE-33 |


## Completion record

Not completed: the user has not reviewed the specification, this milestone, or the open items.
