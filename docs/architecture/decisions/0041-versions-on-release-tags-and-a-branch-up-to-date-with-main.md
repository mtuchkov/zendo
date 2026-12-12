---
status: "draft"
date: "2026-12-11"
note: "From issue #181 and the plan v12 of issue #177. Measured on main at 0.163.8 (31f37065). Each row of the decision table holds a default until the user chooses."
sources:
  - "VERSION.md"
  - "AGENTS.md (Commits, Boyscout review)"
  - ".githooks/version-bump.sh, .githooks/pull-versions.sh, .githooks/pre-commit, .githooks/boyscout.sh"
  - ".github/workflows/version.yml"
  - "../../milestones/structural-refactor.md (phase 5)"
---

# 0041 Versions on release tags, and a branch up to date with main

## Context

[VERSION.md](../../../VERSION.md) asks each commit to raise the version in `Cargo.toml`.
`.githooks/pre-commit`, the workflow `version.yml` and `.githooks/pull-versions.sh` check it. The
check is also a lock against a stale branch: when two pull requests raise the version to the same
number, the second fails the status `version against main`, merges `main` and runs its checks
again.

The cost is an edit of `Cargo.toml` and `Cargo.lock` in each commit, a conflict on the same line in
each pair of branches, and a workflow that only merges `main` and raises the version again (open
pull request #138). The release binaries of Refactor 5.3 need a version that names a release, not a
commit.

`.githooks/boyscout.sh` drops a review only when the pull request changes a Rust file or a file of
`docs/` after the reviewed commit. A review stays valid when `main` changes the rules after it.

The repository is public. Its rulesets allow changes of `main` only through pull requests and
forbid a force push; they require no status check.

## Measurements

The first-parent commits of `main` in the 60 days before 2026-12-11. The history starts on
2026-11-11, so this is each commit of `main`. "The rule files" are `AGENTS.md`,
`docs/zendo/internals/**` and `docs/architecture/decisions/**`.

| Measure | Commits |
| ------- | ------- |
| First-parent commits of `main` | 205 |
| Changed a rule file, also by a new file | 76 (37 %) |
| Modified, deleted or renamed an existing rule file | 57 (28 %) |
| The same, without a change of only the front matter of a decision record | 51 (25 %) |
| Modified `AGENTS.md` | 29 |
| Modified an existing decision record | 30 |
| Of these, changed only its front matter (`status`, `approved`, `note`) | 6 (20 %) |
| Changed the version in `Cargo.toml` | 192 |

## Options

| Decision | Options | Default | What the numbers say |
| -------- | ------- | ------- | -------------------- |
| When `Cargo.toml` gets a new version | In each commit; on a release tag `v*.*.*` | On a release tag `v*.*.*` | 192 of the 205 first-parent commits changed the version line, in 30 days. |
| What keeps a stale branch out of `main` | The version check; a rule of `main` | A ruleset of `main` with required status checks and "Require branches to be up to date before merging" | GitHub refuses the merge until the branch holds `main` and its checks passed on it. |
| When `.githooks/boyscout.sh` drops a review because the rules changed on `main` | Never, as today; on each change of a rule file; only when `main` modified or deleted an existing rule file | Only when `main` modified or deleted `AGENTS.md` or an existing file of `docs/zendo/internals/**` or `docs/architecture/decisions/**` since the reviewed commit; a new file does not count | 57 commits in 30 days, not 76. |
| Whether a change of only the front matter of a decision record counts | Yes; no | No | 6 of the 30 changes of a decision record touch only the front matter: 51 commits, not 57. A change of the status changes no rule. |

## Decision

Proposed, not accepted: the defaults of the table, until the user chooses one option in each row.
With the defaults:

- When the user releases zendo, one commit shall raise the version in `Cargo.toml` and
  `Cargo.lock`, and the tag `v<MAJOR.MINOR.PATCH>` of the same version shall name that commit.
- The ruleset of `main` shall require the checks of each pull request, run on a branch that holds
  the head of `main`.
- `.githooks/boyscout.sh` shall drop a review when a commit of `main` that the reviewed commit does
  not hold modified or deleted `AGENTS.md`, or a file of `docs/zendo/internals/**` or
  `docs/architecture/decisions/**` that existed at the reviewed commit.
- Where a change of a decision record lies only between the two `---` lines of its front matter,
  `.githooks/boyscout.sh` shall not count it.

## Consequences

Refactor 5.2 removes:

- `.github/workflows/version.yml`;
- `.githooks/version-bump.sh` and `.githooks/pull-versions.sh`;
- the version check of `.githooks/pre-commit`;
- the rules of `VERSION.md` and of the `Commits` section of `AGENTS.md` about a new version in
  each commit, and the check `version-bump.sh above` before a merge;
- the workflow `version-merge.yml`, if pull request #138 adds it before.

Further consequences:

- Until Refactor 5.2 is on `main`, each commit still raises the version.
- Between two releases, `zendo --version` tells two builds apart by the commit that `build.rs`
  writes into it.
- After each merge into `main`, each open pull request merges `main` and runs its checks again, as
  the version check asks today, but with no edit of `Cargo.toml`.
- A pull request whose review dropped because the rules changed runs the boyscout skill again.
- The release workflow of Refactor 5.3 builds from a tag whose version equals `Cargo.toml`.

## Verification

- Refactor 5.2: tests of `.githooks/boyscout.sh` in its suite: a modified rule file on `main` drops
  the review; a new decision record, a change of only the front matter of a decision record, and a
  change of another file of `docs/` on `main` do not.
- Refactor 5.2: the ruleset of `main`, read with `gh api repos/{owner}/{repo}/rulesets`, requires
  the status checks with a branch up to date.
- Refactor 5.3: the release workflow fails when the tag and the version of `Cargo.toml` differ.
