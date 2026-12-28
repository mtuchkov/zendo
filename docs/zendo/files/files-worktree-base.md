---
status: "draft"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "files.md"
prev: "files-worktree-changes.md"
next: "files-worktree-submodules.md"
level: "the base branch of the worktree changed view: how the user chooses it, and the fetch of a branch that is not local"
note: "From the request of the user on 2026-12-10, as a part of issue #104. The user approved the requirements FILES-91 to FILES-100 on 2026-12-10. Implemented in zendo 0.149.3. Issue #89: the new text of FILES-97 (`origin/main` for a worktree of a repository with no local `main`) and the new FILES-128 wait for the review of the user."
---

# File tree: the base of the worktree changed view

Parent: [File tree](files.md). Previous: [Kinds of change](files-worktree-changes.md). Next:
[Submodules in the changed view](files-worktree-submodules.md).

The worktree changed view lists the files that differ from the merge base of `HEAD` and a base
branch (FILES-27, FILES-81). The user chooses that branch.

**Where the base shows.** The head of the tree names the base after the name of the view, for
example `worktree Δ vs main · v`.

**How the user chooses it.** The user clicks the name of the view in the head of the tree twice, as
for a change of a key (REKEY-1): the first click makes the name a button, and the second opens the
base window. The window has a field and a list of the local branches. While the user types, the
list keeps only the branches whose names contain the typed text. `tab` copies the selected branch
into the field. `enter` takes the typed name when it is a branch, the selected branch when the user
moved the selection or typed nothing, and else the typed name, so that the user can type a name
that does not exist locally. A base is a local branch, a branch of a remote such as
`origin/main`, or a tag; zendo does not take a revision such as `HEAD~1`, which moves under the
user.

**A branch that is not local.** zendo asks in a popup whether to fetch the branch from `origin`.
`y` fetches it into a local branch of the same name, and the branch becomes the base. The fetch
adds only that branch: it does not change a file of the worktree, the index, or another branch. If
the fetch fails, the base stays as it was and the popup shows the error of git.

**One base for each checkout.** Each worktree and the main checkout keep their own base while zendo
runs. Without a choice of the user, the base is `main` (else `origin/main`) for a worktree and
`origin/main` (else `main`) for the main checkout. A chosen base takes the place of the base of FILES-27 and
FILES-81 for that checkout, also in the worktree recap (FILES-28). The delta of a file uses the same
base by default (WORK-14 in [Work, delta and recaps](../work.md)).

## Architecturally significant requirements

| ID       | Pattern  | Requirement | Source |
| -------- | -------- | ----------- | ------ |
| FILES-91 | Event    | When the user clicks the name of the worktree changed view in the head of the tree twice, the system shall open the base window with a field and the list of the local branches. | User, 2026-12-10 |
| FILES-93 | Event    | When the user enters a branch or a tag that exists locally in the base window, the system shall make that branch the base of the worktree changed view of the checkout and list again the files that differ from the merge base of `HEAD` and that branch. | User, 2026-12-10 |
| FILES-94 | Unwanted | If the user enters a branch that does not exist locally, then the system shall ask in a popup whether to fetch the branch from `origin`, and, when the user confirms, fetch it into a local branch of that name and make it the base. | User, 2026-12-10 |

### Acceptance tests

The tests are in `tests/tree_worktrees/worktree_base.rs`.

**`a_chosen_branch_becomes_the_base_of_the_changed_view`** (unit test; verifies FILES-91, FILES-92,
FILES-93)

- Given a worktree whose branch starts from a local branch with one commit more than `main`.
- When the user clicks the name of the worktree changed view twice, types a part of the name of
  that branch, and presses `enter`.
- Then the window lists the local branches and after the typing only the matching ones, the view
  lists only the files that the branch of the worktree changed after the chosen branch, and the
  head of the tree names the chosen branch.

**`a_branch_of_origin_is_fetched_and_a_failed_fetch_keeps_the_base`** (unit test; verifies
FILES-94, FILES-95)

- Given a repository whose remote `origin` has a branch that is not local.
- When the user enters that branch and answers `y`, and then enters a branch that `origin` does
  not have and answers `y`.
- Then the repository has the first branch as a local branch and it is the base; after the second
  fetch the base stays, and the window shows the whole error of git.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| FILES-92 | Event      | When the user types in the field of the base window, the system shall list only the local branches whose names contain the typed text. | User, 2026-12-10 |
| FILES-95 | Unwanted   | If the fetch of a branch fails, then the system shall keep the base and show the error of git in the popup. | Design |
| FILES-96 | Ubiquitous | The system shall show the base of the worktree changed view in the head of the tree. | User, 2026-12-10 |
| FILES-97 | State      | While the user has not chosen a base for a checkout, the system shall use `main`, or `origin/main` without a local `main`, as the base of a worktree, and the base of FILES-81 for the main checkout. | Design |
| FILES-98 | Ubiquitous | The system shall fetch only the chosen branch into a local branch of the same name, and shall not change a file of the worktree, the index, or another branch. | Design |
| FILES-99 | Unwanted   | If the typed name is not a valid name of a branch, or is a revision that is not a branch or a tag, then the system shall show that in the base window and shall not run the fetch. | Design |
| FILES-128 | Unwanted | If no base is chosen and the repository has neither `main` nor `origin/main`, then the system shall say in the worktree changed view and the delta that both are missing and that the user can choose a base. | Design |
| FILES-100 | Ubiquitous | The system shall use the chosen base of a checkout in place of the base of FILES-27 and FILES-81, in the worktree changed view and in the worktree recap of FILES-28. | Design |

Tests that verify detailed requirements, in `tests/tree_worktrees/tree_git_base.rs`:
`a_branch_of_origin_is_fetched_into_a_local_branch` (FILES-95, FILES-98),
`no_choice_counts_from_main_or_origin_main` (FILES-97),
`no_local_main_counts_from_origin_main_and_none_says_what_is_missing` (FILES-97, FILES-128),
`a_failure_of_git_is_no_missing_default_base` (FILES-128),
`a_rev_expression_or_an_invalid_name_is_no_branch` (FILES-99), and
`the_recap_diff_counts_from_the_chosen_branch` (FILES-100); in `crates/zendo-base/src/core/shared/tree/base_tests.rs`:
`the_tree_keeps_a_base_for_each_checkout` (FILES-96, FILES-97); in
`crates/zendo-core/src/core/docs/navigation/base_pick_tests.rs`: `typing_filters_the_branches` (FILES-92) and
`an_invalid_name_says_so_and_fetches_nothing` (FILES-99).
