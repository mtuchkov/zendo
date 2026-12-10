# GitHub automation

The workflows in `.github/workflows` move issues and pull requests through a few states. Labels hold
the state; each workflow reads and changes them. This file describes the whole machine. The comment at
the top of each workflow describes its details.

## Workflows

| Workflow | File | Starts on | Does | Token |
|---|---|---|---|---|
| Triage | `triage.yml` | an issue is opened | sets the type and the priority, adds `triage: auto`; for an issue of the owner adds `queued` | workflow; owner for `queued` |
| Investigation queue | `investigate-queue.yml` | label `queued`, end of Investigate, every 30 minutes, by hand | moves `queued` to `investigate` by priority, at most two at a time | owner |
| Investigate | `investigate.yml` | label `investigate` | finds the root cause; a Bug or a Task gets a draft pull request, one to five rounds of a critic, and a fix of its checks until they pass; a Feature gets a comment | owner |
| Version merge | `version-merge.yml` | end of Version | merges `main` into a pull request whose version is not above `main` or that conflicts with `main` | owner |
| Checks approval | `checks-approval.yml` | label `approved` on a pull request, from the owner | approves the waiting runs and resumes the fix of the checks | owner |
| Lock | `lock.yml` | an issue or a pull request is opened, by hand | locks the conversation of one opened by the owner, a member or a collaborator; by hand, of every open one of them | workflow |
| Rust | `rust.yml` | pull request, push to `main` | build, clippy, tests in four parts, doctests | workflow |
| Version | `version.yml` | pull request, push to `main` | the version rises with every commit and is above `main`; after a push to `main`, sets the status `version against main` on each open pull request | workflow |
| Commit messages | `commit-messages.yml` | pull request, push to `main` | commit messages and the title of the pull request | workflow |
| Requirement changes | `pr-requirements.yml` | pull request | the section `## Requirement changes` for a Feature or a Task | workflow |
| Workflows | `workflows.yml` | a change of `.github/workflows` | `actionlint` | workflow |
| Deploy Pages | `pages.yml` | push to `main`, by hand | publishes the site | workflow |

The automation acts with the token of the owner (`ZENDO_AUTOMATION_PAT`): an event of the token of
the workflow starts no other workflow, and the owner is the author of the commits and pull requests.
The agents only commit; the jobs check the version with `.githooks/version-bump.sh` and push.
`.githooks/critic.sh` runs the critic: it reviews the pull request and posts its findings, a fixer
addresses them, and so on until the critic passes, at least one and at most five rounds.
`.githooks/fix-checks.sh` holds the loop that fixes the checks of a pull request; Investigate and
Checks approval run it. For a Bug or a Task every agent runs Claude Opus 5.5 with the effort high.

## Issue

```mermaid
stateDiagram-v2
    direction TB
    [*] --> New: opened
    New --> Triaged: Triage<br/>type, priority: Pn, triage: auto
    Triaged --> Queued: Triage, issue of the owner<br/>or the owner adds queued
    Queued --> Investigating: Investigation queue<br/>queued → investigate<br/>(P0 first, at most two)
    Triaged --> Investigating: the owner adds investigate

    state Investigating {
        direction TB
        [*] --> RootCause
        RootCause --> Suggested: Feature, comment posted
        RootCause --> Critic: Bug or Task, draft PR opened
        Critic --> Critic: VERDICT FIX, agent fixes, job pushes<br/>(at most five rounds)
        Critic --> FixingChecks: VERDICT PASS, fifth round,<br/>or a fix without commit
        RootCause --> NoFix: Bug or Task, cause not settled, comment posted
        FixingChecks --> FixingChecks: a check fails or PR conflicts with main<br/>agent fixes, job pushes
        FixingChecks --> ChecksPass: every check passes
        FixingChecks --> WaitsApproval: a run waits for an approval
    }

    Investigating --> Investigated: Suggested, NoFix or ChecksPass<br/>investigate → investigated
    Investigating --> AwaitingApproval: WaitsApproval<br/>investigate → awaiting approval
    Investigating --> Failed: no comment, fix without commit,<br/>no check started, timeout<br/>investigate → queued + investigation failed

    AwaitingApproval --> ResumingFix: the owner adds approved to the PR<br/>(Checks approval)
    ResumingFix --> Investigated: every check passes<br/>awaiting approval → investigated
    ResumingFix --> AwaitingApproval: a run waits for an approval again
    ResumingFix --> Failed: awaiting approval → queued + investigation failed

    Failed --> Queued: the owner removes investigation failed
    Investigated --> [*]: the owner merges the PR (Closes #N)
```

- The queue skips an issue with `investigation failed`, and starts nothing while two or more issues
  have it: a failure of every run (a token, a limit) stops the queue in place of using it up.
- An issue with `awaiting approval` holds no place in the queue.

## Pull request

```mermaid
stateDiagram-v2
    direction TB
    [*] --> Checking: opened, or a push
    Checking --> Green: every check passes
    Checking --> Red: a check fails
    Green --> Behind: push to main<br/>version against main fails,<br/>or a conflict with main
    Green --> [*]: the owner merges
    Red --> Checking: the author pushes a fix

    state "Fixing checks" as Fixing
    Red --> Fixing: fix/issue-N while issue N has investigate
    Behind --> Fixing: fix/issue-N while issue N has investigate
    Fixing --> Checking: agent fixes or merges main, job pushes
    Fixing --> Waiting: a run waits for an approval<br/>label awaiting approval, comment
    Fixing --> Red: the fix stops, comment
    Waiting --> Fixing: the owner adds approved<br/>Checks approval approves the runs<br/>label fixing checks

    state "Version merge" as VersionMerge
    Red --> VersionMerge: other branch, Version failed
    Behind --> VersionMerge: other branch
    VersionMerge --> Checking: agent merges main with a version above it,<br/>job pushes
    VersionMerge --> MergeFailed: label version merge failed, comment
    MergeFailed --> Checking: the owner merges main by hand<br/>and removes the label
```

- Version merge skips a pull request from a fork, and one with `version merge failed`,
  `awaiting approval` or `fixing checks`, and the branch `fix/issue-N` while issue N has
  `investigate`: one workflow at a time works on a branch.
- GitHub runs no `pull_request` check on a pull request that conflicts with `main`: only a merge of
  `main` makes the checks run again.
- A run that waits for an approval counts before the checks that passed: `gh pr checks` lists only
  the runs that started. The checks of Checks approval itself do not count.
- The label `approved` holds for the head that the owner labeled. When the branch moved since,
  Checks approval approves nothing, and the pull request asks for the label again.
- Version merge asks GitHub again while the mergeability is `UNKNOWN`, and each merge job checks
  the labels again when it starts: a job may wait for another on the same pull request.

## Trust

Anyone can comment on a public issue or pull request, and a comment can carry instructions for an
agent. So:

- Lock locks each issue and pull request of the collaborators: only people with write access can
  comment on it.
- The agents never read GitHub themselves. `.githooks/context.sh` writes the issue or the pull request
  for them with only the comments of the owner, the members and the collaborators; the body of an
  issue of anyone else is marked as an untrusted report.
- Triage gives its model no token to act on the repository, and reads only a type and a priority
  from its answer.

The jobs that fix a branch run its code (hooks, build scripts, tests) with the token of the owner.
They trust every person who can push a branch of this repository, as GitHub does: such a person can
already run a workflow with the secrets. They never run on a branch of a fork.

## Labels

| Label | On | Set by | Means |
|---|---|---|---|
| `triage: auto` | issue | Triage | no person has checked the type and the priority yet |
| `priority: P0` … `priority: P3` | issue | Triage, the owner | the priority |
| `queued` | issue | Triage, the owner, Investigate after a failure | waits in the investigation queue |
| `investigate` | issue | Investigation queue, the owner | an investigation runs; its branch belongs to it |
| `investigated` | issue | Investigate, Checks approval | the investigation ended: a comment, and for a fix a pull request with every check green |
| `investigation failed` | issue | Investigate, Checks approval | the queue skips the issue until the owner removes the label |
| `awaiting approval` | issue, pull request | `.githooks/fix-checks.sh`, Investigate | the checks wait for an approval of the owner |
| `approved` | pull request | the owner | approves the waiting runs and resumes the fix of the checks |
| `fixing checks` | pull request | Checks approval | the fix of the checks runs on the pull request |
| `version merge failed` | pull request | Version merge | the automatic merge of `main` failed; the owner merges by hand and removes the label |
