---
status: "approved"
approved: "2026-12-28"
revision: "3"
date: "2026-12-11"
parent: "zendo.md"
prev: "language-server-choice.md"
next: "claude.md"
level: "visits that count as work, the delta pane, recaps"
note: "Revision 3: WORK-12 changed on 2026-12-27 (issue #102): a recap says only what the file is and what changed, without a judgement. The user approved the new text of WORK-12 on 2026-12-28 (relayed, '464 ok'). WORK-20 added on 2026-12-21 (#316), auto-approved for the final review of the user (2026-12-21). Rewrite of the reference of zendo 0.9.1. On 2026-12-01 the text of WORK-6, 8, 9 and 13 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-01 the text of WORK-11 changed to name the action of the keymap, not its key (decision of the user, 2026-11-30); the user approved the new text on 2026-12-01. On 2026-12-10 the text of WORK-6 changed to add the branch `main` as a third base (issue #104). On 2026-12-10 WORK-6 changed again and WORK-14 to WORK-17 came, from the request of the user: the worktree base is the default, and `origin/main` is a base too (issue #104). The user approved the new text of WORK-6 and WORK-14 to WORK-17 on 2026-12-10. WORK-18 (`auto_recap`) and the condition of WORK-2 were approved by the user on 2026-12-11 in chat. Revision 2 (2026-12-11): WORK-18 splits off WORK-19, the error case (the user, 2026-12-11). The user approved the text of WORK-19 on 2026-12-11 in chat. The user approved this document on 2026-12-11 in chat."
---

# Work, delta and recaps

zendo tells a short look at a file from real work on it. A visit counts as work only when the user
edits the file, or scrolls and clicks in it many times. When such a visit ends, zendo keeps the text
of the file as the last-visit base of the delta.

The delta pane shows the changes of the open file, the changed words marked. The base is the worktree base, the last visit that
counted, the git `HEAD`, or the last commit of `main` or `origin/main`. The default is the worktree
base: the merge base of `HEAD` and the base of the
[worktree changed view](files/files-worktree-base.md).

A recap is a short summary of a file by Claude. The user asks for one, or zendo writes recaps itself
while Claude and the user are idle; `auto_recap = false` turns that off. What a recap says is in
WORK-12.

A review is on request: Claude finds the lines that a reader finds confusing, as WORK-13 says.

Keys: `d` or `ctrl-d` opens the delta, `b` switches its base, `a` asks about it; `r` asks for a
recap, `R` shows or hides it; `ctrl-r` twice asks for a review.

## Architecturally significant requirements

| ID     | Pattern    | Requirement                                                                                                                                                                      | Source           |
| ------ | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| WORK-1 | Ubiquitous | The system shall count a visit to a file as work only when the user edits the file, or scrolls and clicks in it more times than a set number. A short open shall not count.     | User, 2026-11-11 |
| WORK-2 | State      | While Claude is idle and the user does not use zendo for a set time, the system shall write a recap of each file that the user worked on recently and that changed since its last recap, unless WORK-18 turns it off. | User, 2026-11-11 |
| WORK-3 | Ubiquitous | The system shall write each recap in a separate Claude session without tools and without edits, and shall not show it in the chat.                                                | Design           |

### Acceptance tests

**`brief_open_does_not_count_but_work_does`** (unit test; verifies WORK-1)

- Given a test repository with a note.
- When the user opens the note and leaves it at once, and later opens it, edits it and leaves it.
- Then only the second visit counts, and the delta base is the text of the second visit.

**`recaps_on_request_and_when_idle`** (mock agent; verifies WORK-2, WORK-3)

- Given two files that the user worked on and that changed.
- When the user asks for a recap of one file, and later Claude and the user are idle.
- Then each file gets a recap from a separate session, and the chat has no recap.

**`no_auto_recap_while_the_user_is_active`** (mock agent; verifies WORK-2)

- Given a file that the user worked on and that changed.
- When the user keeps pressing keys.
- Then zendo writes no recap.

## Detailed requirements

| ID      | Pattern    | Requirement                                                                                                                       | Source           |
| ------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| WORK-4  | Event      | When a visit that counts ends, the system shall keep the text of the file as the base for the delta.                              | User, 2026-11-11 |
| WORK-5  | Ubiquitous | The system shall show the delta with line numbers, and mark the changed words in the changed lines.                               | User, 2026-11-11 |
| WORK-6  | Event      | When the user runs the action `delta.base`, the system shall switch the base in turn to the worktree base, the last visit that counted, the git `HEAD`, the last commit of `main`, and the last commit of `origin/main`. | Issue #104; User, 2026-12-10 |
| WORK-7  | Event      | When a file changes outside zendo, the system shall show the change in the note and the delta without a restart.                   | Design           |
| WORK-8  | Event      | When the user runs the action `delta.ask` and sends an empty question, the system shall ask Claude a default question about the changes. | Design      |
| WORK-9  | Event      | When the user runs the action `read.recap` or `delta.recap`, the system shall ask Claude for a recap of the open file.                          | User, 2026-11-11 |
| WORK-10 | Ubiquitous | The system shall write the recaps of the most recently worked files first, and only a set number of recaps in each hour.          | Design           |
| WORK-11 | Event      | When the user runs the action `read.recap_toggle`, the system shall show or hide the recap above the note.                                                | Design           |
| WORK-20 | State      | While Claude writes the recap of the open file, the system shall show above the note that a new recap is on its way. | User, 2026-12-21 |
| WORK-12 | Ubiquitous | The system shall have each recap say only what the file is about, and what its changes against git `HEAD` do, or else what the last commit of the file did, without a judgement and without open questions. | User, 2026-11-12; issue #102 |
| WORK-18 | Optional   | Where the settings set `auto_recap = false`, the system shall write no recap while Claude and the user are idle (WORK-2), and shall still write a recap on request (WORK-9). | User, 2026-12-11 |
| WORK-19 | Unwanted   | If `auto_recap` has an error, then the system shall write no recap while Claude and the user are idle (PROFILE-14). | User, 2026-12-11 |
| WORK-13 | Event      | When the user runs the action `read.review` or `write.review` twice, the system shall ask Claude for the confusing lines of the file, show the summary at the top, and mark the lines until the user opens another file, without keeping the review. | User, 2026-11-12 |
| WORK-14 | Ubiquitous | The system shall open the delta with the worktree base: the merge base of `HEAD` and the base of the worktree changed view of the checkout of the file (FILES-93, FILES-97). | User, 2026-12-10 |
| WORK-15 | Ubiquitous | The system shall name the base of the delta at the top of the delta pane. | User, 2026-12-10 |
| WORK-16 | Event      | When the base of the worktree changed view of a checkout changes, the system shall compare the delta of a file of that checkout with the new worktree base. | Design |
| WORK-17 | Unwanted   | If the system cannot find the worktree base of a file, then the system shall compare the delta with the git `HEAD` and say at its top that the worktree base is missing. | Design |

Tests that verify detailed requirements: `recaps_on_request_and_when_idle`,
`the_recap_asks_what_the_file_is_and_what_changed`,
`the_recap_describes_the_changes_and_does_not_judge_them` (WORK-12),
`auto_recap_off_keeps_the_recap_on_request` (WORK-18),
`auto_recap_false_or_an_error_turns_the_idle_recaps_off` (WORK-18, WORK-19),
`ctrl_r_twice_marks_the_confusing_lines` and `a_review_has_a_summary_and_lines` (WORK-13),
`changed_words_are_marked` (WORK-5),
`the_base_goes_in_turn_to_head_and_main` and `the_delta_reads_main_for_the_main_base` (WORK-6, WORK-14),
`the_delta_compares_with_the_base_of_the_worktree` (WORK-14, WORK-15, WORK-16),
`a_new_worktree_base_reads_the_base_again` (WORK-16), `a_missing_worktree_base_compares_with_head` (WORK-17),
`counts_and_numbers` (WORK-5).
