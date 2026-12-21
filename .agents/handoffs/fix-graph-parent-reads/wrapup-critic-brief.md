# Wrap-up critic brief (AGENTS.md, Code review: after five critic rounds)

- **Who.** You are a critic with a fresh context. You did not write the change or its fixes.
- **Repository.** `/data0/src/zendo`, worktree `/data0/src/zendo/.worktrees/4`, branch `<branch>`.
- **Your scope, and only this.** The change has had more than five critic rounds. Check only the fixes of the findings of the last round: for each finding of `<REPORT>`, is the fix in `<COMMITS>` right, and was the finding valid. The findings `<SKIPPED>` went to the PR body or to the handoff (no new tickets): do not review them.
- **Do not.** Do not build the whole project, run clippy or the full tests (the log of the full check of this exact tree is `<CHECKLOG>`, read it), measure the key of #226, or search the change for new findings. At most one targeted mutation, in a copy (`git -C /data0/src/zendo/.worktrees/4 archive <HEAD> | tar -x -C /tmp/<name>`, its own `CARGO_TARGET_DIR`, removed with a literal path), for a fix whose test may not catch its defect.
- **Worktree.** Read-only git commands only in `.worktrees/4`; no cargo there. No `rm -rf` on a variable.
- **Report.** Per finding: the fix is right / not right (why), the finding was valid / not valid. Then separately: a regression that a fix brought, or a finding of high severity, if you saw one while you checked. A verdict, ACCEPT or REJECT (REJECT only for a wrong fix, a regression or a high finding). Write it to `<OUT>` and return it as your final answer.
