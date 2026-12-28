---
status: "implemented"
approved: "2026-12-28"
revision: "1"
date: "2026-12-27"
parent: "files.md"
prev: "files-worktree-base.md"
next: "files-worktree-submodules.md"
level: "the local branch `main` that the base of a worktree needs: what zendo does when the repository has only `origin/main`, or neither"
note: "From issue #89 and the decision of the user, relayed, 2026-12-27: the base of a worktree is always the local `main`; zendo makes it from `origin/main` when it is missing, and never takes `master` or another branch. FILES-128, FILES-147 and FILES-148 were accepted by the user (relayed): \"455 ok\" (2026-12-28), with the main checkout that keeps `origin/main` and the recap that never creates `main`."
---

# File tree: the base `main` of a worktree

Parent: [File tree](files.md). Previous: [Base of the changed view](files-worktree-base.md). Next:
[Submodules in the changed view](files-worktree-submodules.md).

Without a choice of the user, a worktree counts its changes from the local branch `main` (FILES-27,
FILES-97 in [Base of the changed view](files-worktree-base.md)). zendo never compares a worktree
with `origin/main` in its place. A clone can have `origin/main` and no local `main`, for example
after a clone of another branch.

**zendo makes `main`.** The first time the worktree changed view or the delta of a file of a
worktree needs `main`, and the repository has `origin/main` but no local `main`, zendo creates the
local branch `main` at the commit of `origin/main`, with `origin/main` as its upstream. It does not
fetch and does not check out: `HEAD`, the index, the files of each checkout and the other branches
stay. The status bar says `created main from origin/main`, and the view and the delta then count
from that `main`. zendo does not make `main` at the start of a run, only when a view needs it. The
worktree recap (FILES-28) does not ask for `main`: it waits for the first need of the view or the
delta.

**A `main` that is there.** zendo never moves or overwrites a branch `main`. When another program
or another run of zendo creates `main` first, git refuses the creation, and zendo uses that `main`
with no word.

**When git refuses.** The status bar and the worktree changed view say in one line why git did not
create `main`, for example when `origin` is no remote of the repository. zendo does not create
`main` while a checkout is on the unborn branch `main`, as in a new repository that fetched
`origin`: that checkout would get each file as a staged deletion. zendo does not try again
while it runs.

**Neither `main` nor `origin/main`.** zendo takes no other branch, such as `master`. The view and
the delta say `no main and no origin/main: create main or choose a base in the tree head`. A base
that the user chooses in the head of the tree takes the place of `main` (FILES-100), and then zendo
needs no `main`. The main checkout keeps its own base (FILES-81).

## Architecturally significant requirements

| ID        | Pattern | Requirement | Source |
| --------- | ------- | ----------- | ------ |
| FILES-147 | Event   | When the worktree changed view or the delta first needs the base of a worktree of FILES-97 and the repository has `origin/main` but no local branch `main`, the system shall create the local branch `main` at the commit of `origin/main`, with `origin/main` as its upstream, without a fetch or a checkout, shall say `created main from origin/main` in the status line, and shall then compare with that `main`. | User, 2026-12-27 (relayed) |

### Acceptance tests

The tests are in `tests/tree_worktrees/worktree_base.rs`.

**`the_changed_view_makes_main_from_origin_main`** (unit test; verifies FILES-147)

- Given a clone with `origin/main` and no local `main`, and a worktree for agent session 1.
- When the user opens the worktree changed view.
- Then the repository has the branch `main` at `origin/main` with `origin/main` as its upstream, the
  status bar says `created main from origin/main`, and the view lists the changes against `main`.

**`the_delta_makes_main_from_origin_main`** (unit test; verifies FILES-147)

- Given the same clone, with no tree open.
- When the user opens the delta of a file of the worktree.
- Then the delta names the base `main` and shows the text of the file at that base.

## Detailed requirements

| ID        | Pattern  | Requirement | Source |
| --------- | -------- | ----------- | ------ |
| FILES-128 | Unwanted | If no base is chosen for a worktree and the repository has neither a local branch `main` nor `origin/main`, then the system shall say `no main and no origin/main: create main or choose a base in the tree head` in the worktree changed view and in the delta, and shall take no other branch, such as `master`, as the base. | User, 2026-12-27 (relayed) |
| FILES-148 | Unwanted | If git does not create the branch `main` of FILES-147, then the system shall use the branch `main` that exists then, such as one that another run of zendo created, and else show the cause of git in one line of the status line and in the worktree changed view; it shall keep each branch, `HEAD`, the index and the files of the checkout as they were. | User, 2026-12-27 (relayed) |
