# Critic review 2 of issue #210, setup batch (format/batch-setup)

Reviewed: 7f8a69e4 in `.worktrees/4`, the fixes of findings 1 and 2 of
[critic-fmt2-1.md](critic-fmt2-1.md). Read-only; no cargo run.

## Verdict

**Accept.** Both fixes are right and keep the behavior. The commit changes only the two files of
the findings.

## Checks run

- **Scope.** `git show --stat 7f8a69e4`: only `src/setup/doctor/claude_task.rs` (+39 -0 net of the
  move) and `src/setup/doctor/consolidate.rs` (+5 -2). No test, baseline, graph or doc file.
- **Finding 1, `consolidate`.** Before: `notes_folder(...).filter(|_| pull_first(n, o))`. The
  closure runs only when `notes_folder` gives `Some`, and a `false` pull gives `None`. After:
  `let Some(to) = notes_folder(...) else { return false };` then `if !pull_first(n, o) { return
  false; }`. The steps keep their order: origin, folder, pull, sources. When the folder is
  missing, no pull runs, as before. A failed pull returns `false`, as before. The comment "Get the
  folders of the other machines first." now sits above the pull.
- **Finding 2, `claude_task`.** The `Event::Permission` arm moves into
  `answer_permission(event, allowed, rule, send, o)`. Checked:
  - `read`, `ok` and `pick` are the same expressions as before.
  - A read writes no line. An allowed request writes `✓ allowed: {title}`, and a refused one
    writes `✗ refused ({rule}): {title}`, with the same text as before.
  - The line still comes before `send(Cmd::Answer { request, option })`.
  - The empty `if read {}` branch is gone.
  - `answer_of` keeps its other arms unchanged.
  - `Out::more` takes `&self` (`src/setup/doctor/mod.rs:165`), so `o: &Out` is enough.
- **Format.** `rustfmt --check --edition 2024 --config-path /dev/null` on both files: clean.
- **Limits.** claude_task.rs 155 lines, consolidate.rs 174 lines. `answer_permission` has 36
  lines, `answer_of` 40 lines, and `consolidate` became 3 lines longer (66 of 70).
- **Graph.** The module graph (`tests/app-graph.md`) lists claude_task's uses: `Cmd`, `Event`,
  `Out`, `Paths`. The new function uses no new type or module. The commit message says that the
  numbers of `tests/graph-baseline.toml` stay equal, and nothing here contradicts it. Not checked
  by a run.
- **Commit.** `.githooks/commit-msg` passes. The header has 63 chars, and the message has
  `Refs #210`, no `Co-Authored-By` and no AI attribution. The version did not change.
  VERSION.md gives a version to each release tag, not to each commit, so that is right.

## Findings

| # | Fix of | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| 1 | finding 1 | src/setup/doctor/consolidate.rs | — | Fixed as suggested. | — | fixed |
| 2 | finding 2 | src/setup/doctor/claude_task.rs | — | Fixed as suggested. | — | fixed |
| 3 | new | src/setup/doctor/claude_task.rs:127-137, `answer_permission` | info | The function takes the whole `Event` and destructures it again, so it gets a `let … else { return; }` branch that cannot run, because the caller matched `Event::Permission`. The function is correct. | None needed. Another way is to bind the fields in the arm and pass them, which removes the dead branch but makes a longer signature. | no change needed |
