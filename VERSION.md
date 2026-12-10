# Version

The version of zendo is the package version in `Cargo.toml`, in the format `MAJOR.MINOR.PATCH`.
`zendo --version` shows it.

## How to choose the new version

- Each commit shall increase the version.
- WHEN a commit does not change what a user can see or do (documentation, tests, CI, refactoring,
  a small fix), the author shall increase PATCH by 1.
- WHEN a commit adds, changes or removes a behavior that a user can see, the author shall increase
  MINOR by 1 and set PATCH to 0.
- The author shall increase MAJOR only when the user asks for it.
- IF two branches use the same version, THEN the branch that merges second shall increase its
  version again, above the version of `main`.

## How to set it

1. Change `version` in the `[package]` section of `Cargo.toml`.
2. Run `cargo update --package zendo`. `Cargo.lock` gets the same version.
3. Stage `Cargo.toml` and `Cargo.lock` with the commit.

## Checks

- `.githooks/pre-commit` runs `.githooks/version-bump.sh staged`: the staged version is above the
  version of the parent commit, and `Cargo.lock` holds the same version. `git commit --amend`
  compares with the parent of the amended commit. A rebase and a cherry-pick are not checked.
- The workflow `.github/workflows/version.yml` runs `.githooks/version-bump.sh <base> <head>`: it
  checks every commit of a push and of a pull request, and the head of a pull request against its
  base. Merge commits are not checked.
- In a pull request, the same workflow also checks the head against `main` as it is at the time of
  the run (`.githooks/version-bump.sh above <head> origin/main`).
- After each push to `main`, the job `open-pulls` runs `.githooks/pull-versions.sh`: it checks each
  open pull request against the new `main` and sets the commit status `version against main` on its
  head. Two branches can raise the version to the same number; git merges the equal lines without a
  conflict, and this status fails before the second branch merges.
- WHEN the workflow `version.yml` fails on a pull request from a branch of this repository, or
  after a push to `main` a pull request fails the status `version against main` or conflicts with
  `main`, the workflow `.github/workflows/version-merge.yml` starts an agent that merges `main` into
  the branch and sets a version above `main` in the merge commit. The job pushes only when
  `.githooks/version-bump.sh` passes; else the pull request gets the label `version merge failed`
  and a comment, and the workflow skips it until the owner removes the label. It skips the branch
  `fix/issue-N` while issue N has the label `investigate`: the workflow Investigate waits for the
  checks of its pull request and fixes them itself, the version included, until they all pass.
