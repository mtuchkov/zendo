# Version

The version of zendo is the package version in `Cargo.toml`, in the format `MAJOR.MINOR.PATCH`.
`zendo --version` shows it, with the commit of the build: between two releases, the commit tells
two builds apart.

## When the version changes

zendo has a version for each release tag, not for each commit
([ADR 0041](docs/architecture/decisions/0041-versions-on-release-tags-and-a-branch-up-to-date-with-main.md)).

- WHEN the user releases zendo, one commit shall raise the version in `Cargo.toml` and
  `Cargo.lock`, and the tag `v<MAJOR.MINOR.PATCH>` of the same version shall name that commit of
  `main`.
- A commit that is not the commit of a release shall not change the version.
- Only the user shall create a release tag.

## How to choose the new version

- WHEN the release adds, changes or removes a behavior that a user can see, the author shall
  increase MINOR by 1 and set PATCH to 0.
- WHEN the release does not change what a user can see or do (documentation, tests, CI,
  refactoring, a small fix), the author shall increase PATCH by 1.
- The author shall increase MAJOR only when the user asks for it.

## How to release

1. On a branch, change `version` in the `[package]` section of `Cargo.toml`.
2. Run `cargo update --package zendo`. `Cargo.lock` gets the same version.
3. Commit `Cargo.toml` and `Cargo.lock`, and merge the pull request into `main`.
4. Tag the commit of `main` that holds the new version: `git tag v<version> <commit>`, and push the
   tag.

## Checks

- The first job of the workflow `.github/workflows/release.yml` runs `.githooks/release-check.sh`:
  the tag is `vX.Y.Z`, it names a commit of `main`, and the `Cargo.toml` of that commit holds the
  version `X.Y.Z`. Else the release builds nothing.
- No hook and no workflow checks the version of a commit.
- The ruleset of `main` shall require the checks of each pull request, run on a branch that holds
  the head of `main` (ADR 0041), so that a stale branch does not merge.
