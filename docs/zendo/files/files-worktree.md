---
status: "implemented"
approved: "2026-12-28"
revision: "1"
date: "2026-11-14"
parent: "files.md"
prev: "files-code-comments.md"
next: "files-worktree-changes.md"
level: "the two views of the worktree of the agent session: what they list, how they follow the session, what opening a file does"
note: "Draft from the requests of the user on 2026-11-14. Approved by the user on 2026-11-14. Implemented in zendo 0.62.0. The recap is in files-worktree-recap.md (split by the user, 2026-11-14). Depends on Sessions (../sessions.md, draft). On 2026-12-01 the user approved the new text of FILES-31 and 82: a requirement names the action of the keymap, not its key. Issue #89: the new text of FILES-27 (the local branch `main`; decision of the user, relayed, 2026-12-27) was accepted by the user (relayed): \"455 ok\" (2026-12-28); approved on 2026-11-14 before."
---

# File tree: worktree views

Parent: [File tree](files.md).

Each agent session of zendo from session 1 on changes code only in its own worktree,
`.worktrees/<id>` (SESSIONS-21 in [Sessions](../sessions.md)); session 0 works in the main checkout
(SESSIONS-23 in [zendo session](../zendo-session.md)). Session 0 has the worktree changed view of
the main checkout, against `origin/main` (FILES-81), and no worktree view (FILES-82). The other views of the tree show the main checkout,
so the user does not see what the agent session in the chat does. Two more views show it:

- **worktree**: every text file of the worktree of the active agent session, as the text view
  shows the main checkout;
- **worktree changed** (`worktree Δ` in the head of the tree): only the files of that worktree that
  differ from the local branch `main`, which zendo makes from `origin/main` when it is missing
  ([Base of the changed view](files-worktree-base.md)).

At the bottom, both views show a recap of the changes of the worktree; see
[Worktree recap](files-worktree-recap.md).

`v` shows the two views after the text view (FILES-4 in [Views](files-views.md)). Both views follow the chat: when the user chooses
another agent session, the tree shows the worktree of that session. A session has no worktree until
its agent changes code the first time; then `v` skips the two views.

**What "changed" means.** A file is changed when it differs from the merge base of the branch of
the worktree and `main`: a changed file, a new file (also one that git does not track yet), or a
deleted file. The merge base is the commit of `main` that the branch started from, or the last
commit of `main` that was merged into the branch. The user can choose another base than `main` or
`origin/main` ([Base of the changed view](files-worktree-base.md)). The agent commits in its worktree, so a comparison with the `HEAD` of the worktree
would show an empty list after each commit (Design). A deleted file shows as a struck row and does
not open.

**Opening a file.** `enter` opens the file of the worktree in the note pane, with read, write, delta
and Claude (FILES-3). The same path can exist in the main checkout, so the head of the note names
the worktree at the right end of the title, `worktree 1`; the top line shows the path in the
worktree (the user, 2026-11-18).

**Actions on files.** In both views, the user can rename, move, delete and make files as in the
other views ([Actions](files-actions.md)). While the agent of the session answers, it can change
the same files, so a popup asks the user to confirm each action first.

## Architecturally significant requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| FILES-26 | State      | While the active agent session has a worktree, the system shall have a worktree view that lists every text file of that worktree. | User, 2026-11-14 |
| FILES-27 | State      | While the active agent session has a worktree, the system shall have a worktree changed view that lists only the files of that worktree that differ from the merge base of its branch and the local branch `main`: changed, new and deleted files. | User, 2026-11-14; Design (the merge base) |

### Acceptance tests

The tests are in `tests/tree_worktrees/worktree.rs`.

**`the_worktree_view_lists_the_files_of_the_session_worktree`** (unit test; verifies FILES-26)

- Given a test repository with `a.md`, and a worktree `.worktrees/1` that also has `src/new.rs`.
- When agent session 1 is active and the user presses `v` until the worktree view shows.
- Then the tree lists `a.md` and `src/new.rs` of `.worktrees/1`, and no file of the main checkout.

**`the_changed_view_lists_what_differs_from_main`** (unit test; verifies FILES-27)

- Given a worktree whose branch has one commit that changes `a.md`, one new file that git does not
  track, one deleted file, and one file that did not change.
- When the worktree changed view shows.
- Then the view lists the changed file, the new file and the deleted file, and not the fourth file.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| FILES-31 | Unwanted   | If the active agent session has no worktree, then the system shall skip both worktree views on the action `tree.view`, and shall show one line that says so in a worktree view that is open. | Design |
| FILES-32 | Event      | When the user chooses another agent session, the system shall show the worktree of that session in both worktree views. | User, 2026-11-14 |
| FILES-33 | Event      | When a file or the branch of the worktree changes, the system shall show the change in both worktree views without a restart. | Design |
| FILES-34 | Event      | When the user opens a file from a worktree view, the system shall open the file of the worktree like a note, and name the worktree in the head of the note. | Design |
| FILES-35 | Ubiquitous | The system shall show a deleted file in the worktree changed view as a struck row that does not open. | Design |
| FILES-81 | State      | While agent session 0 is active, the system shall have a worktree changed view of the main checkout that lists the files that differ from the merge base of `HEAD` and `origin/main`, or of `main` when the repository has no `origin/main`. | User, 2026-11-18 |
| FILES-82 | State      | While agent session 0 is active, the system shall show `W` in the strip in the dim color, and a click on it, the action `tree.view` and the hint shall not choose the worktree view. | User, 2026-11-18 |
| FILES-37 | State      | While the agent of the session of the worktree answers, the system shall ask the user in a popup to confirm a rename, a move, a delete or a new file or folder in a worktree view, and do it only after the confirmation. | User, 2026-11-14 |

Tests that verify detailed requirements, in `tests/tree_worktrees/worktree.rs`:
`the_worktree_views_follow_the_agent_session` (FILES-31, FILES-32),
`the_changed_view_lists_what_differs_from_main` (FILES-33, FILES-35),
`a_file_of_the_worktree_opens_with_the_worktree_in_its_head` and
`the_last_commit_of_a_worktree_file_comes_from_the_worktree` (FILES-34),
`file_actions_in_a_worktree_ask_first_while_the_agent_works` (FILES-37),
`session_0_shows_the_changes_against_origin_main` (FILES-81),
`session_0_cannot_choose_the_worktree_view` (FILES-82), and
`the_worktree_views_follow_folders_only_with_a_worktree` in `src/docs/tree/mod_tests.rs` (FILES-31).

Not used: FILES-30 (a proposal for the `v` cycle), because FILES-4 holds the cycle (User,
2026-11-14). Identifiers that were not used are never reused.
