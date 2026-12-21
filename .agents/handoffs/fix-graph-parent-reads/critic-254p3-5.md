# Critic review of 82665aa6 (#254, part 3, round 5: fix of N1 of round 4)

Commit: `82665aa6` "docs(graph): say that no type that a parameter reaches is held". It fixes N1
of `critic-254p3-4.md` on `387c08ba`.

## Verdict

ACCEPT. N1 is fixed. The new clause matches the code, the rewrap changed no other word, no added
line is longer than 100 columns, and the commit message is valid. No new finding.

## Round-4 finding

| # | Outcome | Evidence |
|---|---------|----------|
| N1 | fixed | Both places now free "a parameter that is a fact (below) and where no type that it reaches is held by a model of the child, but an enum with no field" (`tests/graph-baseline.toml:19-20`, `.skills/tea-component/SKILL.md:60-61`). This is the code. `parameters` (`delegations.rs:92-140`) builds `part = parts(graph, types.has, model)`, the reach of every model of the component of the model (`owner(..) == of`, lines 159-164). It frees a parameter type only if `facts.fact(ty, false)` holds. For a path that resolves to a node, `Facts::path` needs `self.value(node)` (`facts.rs:84`), and `Facts::value` walks `reach(types.has, node)`. It rejects any reached `n` that is in `part` and is not in `types.fieldless` (`facts.rs:96-101`). So the rule is "no reached type is held by any model of the child, except a fieldless enum". The `Box2 { h: Held }` case of round 4, with `Held` held by `C2`, now counts under the docs too, as it does in the code. `reach` is reflexive (`type_marks.rs:16-23`), so "a type that it reaches" includes the parameter type itself. That is the convention that the fact definition of the same comment already uses ("reaches no model" excludes a model itself). The direct case `Held` of the negative test is therefore still covered. "And what it holds" / "with what they hold" matches `found.extend(named.flat_map(\|node\| reach(types.has, node)))` (line 136). |

## Word-by-word check

I split the old and the new text of both paragraphs into words (the baseline with its `# `
markers removed) and compared them with `diff`. In each file, the only difference is the intended
one:

- old: `… is a fact (below) and that no model of the child holds but an enum …`
- new: `… is a fact (below) and where no type that it reaches is held by a model of the child, but an enum …`

The skill paragraph has no "(below)". Apart from that, the same words changed in both files. No
other word was lost, added or moved by the rewrap, and the punctuation of every other word is the
same.

## Other checks

- Widths: the longest added line has 100 columns (three lines). None is over 100.
- Commit message: header `docs(graph): say that no type that a parameter reaches is held`
  (63 characters, no period). `.githooks/commit-msg` accepts it (rc 0). The commit is small, so it
  needs no body. It has no `Co-Authored-By` line and names no tool. The author is the user.
- Scope: the commit changes only `.skills/tea-component/SKILL.md` and comment lines of
  `tests/graph-baseline.toml`. No number, no `Cargo.toml` version (VERSION.md, ADR 0041: a commit
  that is not a release keeps the version), and no graph file.
- Full check: `/tmp/s4-check-254p3e.log` ends with `EXIT-CORE 0`: 4942 tests run, 4942 passed
  (15 skipped), the doc tests passed and the format check passed. Its time matches the time of the
  commit. The worktree is at `82665aa6` with only untracked handoff files.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|

None.

## Method

I read the diff of `82665aa6`, the round-4 report, and at that commit `parameters`, `parts`,
`plain_values` and `delegations` in `delegations.rs`, `Facts::fact`, `Facts::path` and
`Facts::value` in `facts.rs`, and `reach` in `type_marks.rs`. I compared both paragraphs word by
word against the parent commit, measured the added lines, ran `.githooks/commit-msg` on the
message, and read the end of the full-check log. I made no copy of the code and ran no build.
