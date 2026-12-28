---
status: "draft"
revision: "1"
date: "2026-12-28"
parent: "file-writes.md"
prev: "quit-waits.md"
level: "the stop of the services at the quit: the notice once the writes ended, the wait while the services stop, the kill after its limit, and the limit of the end of the exit"
note: "A draft for issue #73, split from The quit waits, which has no room for it. The quit in three classes of work is the draft decision record ADR 0056 and waits for the review of the user, as do all rows."
---
# The stop of the services

Parent: [File writes](file-writes.md). Previous: [The quit waits](quit-waits.md).
Decision: [ADR 0056](../../../architecture/decisions/0056-the-quit-in-three-classes-of-work.md).

## The notice to the services

Once the steps of the quit decided it and the writes ended, the core gives every service one notice
(WRITE-46): the programs of the terminals get their hang-up, the journal of the board takes no new
ask and no new journal starts, and the core ends its subscriptions, so the watches of the disk, the
tree and the terminals and the language servers stop. The agent of the chat, the network and the
notes sync are not waited for.

The quit waits while the services finish what they hold, and the status bar says how many programs
still stop (WRITE-48). Two seconds after the notice the core asks the runtime to kill a program of a
terminal that still runs (WRITE-47) and to wait no longer for an ask of the board (WRITE-50). Programs
that still stop with no answer for 10 s show in the window of the quit, under the title `Programs do
not stop` (WRITE-51). After the notice the window offers only force close, because the
services that ended do not come back (WRITE-52).

## The end of the exit

The end of the exit keeps one limit of 2 s for what still runs when zendo ends (WRITE-53): after
the wait, for the commands that the quit does not wait for; after the forced close; when the loop
ends with no quit, as at an error of the draw or a lost terminal; and at the drop of the executor. A write that the limit cuts off keeps its
backup, which the next start reconciles (FAIL-7).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-46 | Event | When the steps of the quit decided the quit and no write waits or failed, the system shall give each service the notice of the quit and shall wait while the services stop. | Issue #73 |

### Acceptance tests

**`back_in_the_window_of_the_quit_keeps_the_services`** (unit test; verifies WRITE-46, WRITE-49)

- Given a quit whose write of a note fails.
- When the window of the quit shows and the user presses `esc`, and the board gets an ask.
- Then zendo takes input again, and the ask of the board gets its answer: no service had the notice.

**`the_notice_and_the_kill_are_commands_of_the_core`** (unit test; verifies WRITE-46, WRITE-47,
WRITE-50)

- Given a quit that the steps decided, and then the fact that a change in order runs.
- When the change ends, and the time goes on 2 s.
- Then the core gives no notice before the fact that the change ended; then it gives the notice once
  and ends its subscriptions, and 2 s later asks once for the kill.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-47 | Unwanted | If a program of a terminal does not end within 2 s of the notice of the quit, then the system shall kill it. | Issue #73 |
| WRITE-50 | Unwanted | If an ask of the board still runs 2 s after the notice of the quit, then the system shall wait for it no longer. | Issue #73 |
| WRITE-48 | State | While the quit waits only for programs that stop and its window does not show, the status bar shall show one line that says how many programs stop. | Issue #73 |
| WRITE-51 | Unwanted | If the programs that stop have given no answer for 10 s, then the system shall show them in the window of the quit. | Issue #73 |
| WRITE-52 | State | While the services have the notice of the quit, the window of the quit shall offer only the key to force the close. | Issue #73 |
| WRITE-53 | Event | When zendo ends, the system shall give the commands that still run at most 2 s (FAIL-7). | Issue #73 |

The unit tests name the requirements that they verify.
