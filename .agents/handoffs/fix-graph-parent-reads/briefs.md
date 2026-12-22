# Brief templates

## Implementer

- **Where.** Work ONLY in `/data0/src/zendo/.worktrees/4`, on branch `<branch>`, which is already checked out. Do not touch any other worktree or the main checkout.
- **Read first:** AGENTS.md (the sections that apply); `.skills/tea-component/SKILL.md` steps 10–11; the issue (`gh issue view <n>`).
- **TDD.** Write a test that fails first, then the code.
- **Rules:**
  - No exception, no raised number, and no new entry in a list or a baseline (#229). If a check cannot pass honestly, stop and report.
  - No IO in the core (CORE-1). No hidden reads, and no getter that returns a model.
  - No version bump. Do not push. Do not change `project-structure.toml`.
  - Tests: no sleep and no dependence on time. Each test names its requirement. Unit tests go in `*_tests.rs`.
  - Limits: 300 code lines per file and 70 lines per function.
- **Builds.** Use CARGO_INCREMENTAL=0, and run one cargo build at a time.
- **Safety.** No `rm -rf` on a variable. No `git checkout -- .`, `git stash` or `git reset --hard`. No stress loops, and no `pgrep -f` waits.
- **Full check before each commit:** `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc && cargo +1.100.1 fmt --all -- --check`.
- **Commit.** Use a Conventional Commit, checked with `.githooks/commit-msg`, with no Co-Authored-By line and no AI tool named.
- **Report:** the hash, what changed, each baseline number before → after, and anything not done.

## Critic

- **Who.** You are a critic with a fresh context. You did not write the change or its fixes.
- **What to review.** Review `<commit or range>` (`git show`) against AGENTS.md, the skill and the issue. Give the critic the diff and the rules, not my conclusions.
- **Worktree.** Use only read-only git commands in the worktree. Do NOT switch or check out, and do NOT run cargo there. If you must build, use `git archive <rev> | tar -x -C /tmp/<name>` with its own target, and delete it with a literal path.
- **Report:** a verdict, ACCEPT or REJECT, and a findings table with the location, the severity, the rule and a suggested fix. Report low findings too.
