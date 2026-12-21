# Critic review of #320, round 2: `d857274a`, `39aab91c`, `9434acd7`

Branch `refactor/music-player-in-runtime`, worktree `.worktrees/4`, head `9434acd7`. This was a
read-only review. I also probed `.githooks/baseline-check.sh` (a copy at `9434acd7`) in a scratch
repository under `/tmp`, which I removed at the end.

## Verdict: REJECT

The fixes for findings 2, 3, 4 and 7 are right. The fix for finding 1 closes the hole: a held
item can no longer gain a program without approval, whether in place, by a rename onto an existing
key, or by removing an item and adding it again. But the fix goes too far. Any change of the
`programs` text of a held item now needs the approval line and a new end. That includes removing a
program, which no rule asks the user to approve (finding N1). Fix N1, then this can be accepted.

## Round-1 findings

| # | Outcome | Notes |
|---|---|---|
| 1 | Fixed, but too broad (N1) | `changed()` now compares `value_of` with `base_of` in `[external_programs]`. Probes were refused, each with "has the programs X, and the base has Y": widening in place, a rename onto the held key `src/c/net.rs` with the programs of the moved file, and removing an item in one commit and adding it again with `wget` in the next. With blanks only (`[ "paplay","aplay" ]`) the check passes. The test fails without the code, because the widened list then passes with an empty body. |
| 2 | Fixed | `-M90%` is in `gather()`, and the header names it and git's default of 50%. The test `a_moved_file_that_git_sees_less_than_90_percent_alike_needs_its_approval` checks that git's default still pairs the files, so it fails if the code goes back to `-M`. #320 still passes: all 12 files are `R100` at `-M90%`, and the log `/tmp/s4-check-320b.log` shows the "follows the move" line and `EXIT-BASE 0`. |
| 3 | Fixed | `reasons()` blanks the strings before it matches, keeps the original text with its quotes, and drops the spaces around `=`. Probes passed: a reason with `,`, `=`, `{}` and `\"` inside, and `reason="…"` written with no spaces. A reworded reason is refused (test). One gap is left (N3). |
| 4 | Fixed | The new tests cover reordered programs, another reason, `[own_writes]` and a move under 90%. Weak spot: the `[own_writes]` test still passes when only the table guard of `moved()` is removed, because `old=external_programs.$path` refuses the item as well (N2). |
| 7 | Fixed | `.skills/tea-component/SKILL.md:184` now names `src/docs`, which exists. |
| 5, 6, 8 | Not in scope | Info items from round 1. 8 (the PR body and the handoff entry) is still open. |

## Is 90% too strict?

I copied each of the 22 files of `[external_programs]` into a scratch repository and moved it. I
also rewrote every `crate::` and `super::` path in it, which is a much bigger edit than a move
needs. Even so, 21 files stayed at 91–100%. Only `src/agent/acp.rs` (11 path lines) fell to 89%.
A move that edits only a few `use` lines stays far above 90%. #320 itself has no edit (R100). When
a file falls below 90%, the check fails closed and asks for the approval line, so nothing gets in
without approval. The cost is one question to the user in a rare case. I accept the threshold.

## Other checks

- POSIX sh holds: no `local`, no arrays, no `[[ ]]`. `\047` was already used in `ends()`. The
  return status of `changed()` comes from `admit`. The globals `now`, `before`, `path` and `old`
  do not collide with the loop variables of `check_file`.
- The header matches the code: other programs need the line and a new end, and the move rule
  needs 90%, the same programs, the same reason and the same end.
- Commits: the three messages pass `.githooks/commit-msg`, carry no attribution lines, and leave
  the version alone, as VERSION.md and ADR 0041 require.
- Copies: the same key in a second baseline file with more programs goes through `held` →
  `changed` and is refused. A key repeated in one file is invalid TOML, so `cargo test` fails it.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| N1 | `.githooks/baseline-check.sh` `changed()` (from `d857274a`) | Medium | AGENTS.md, Code: approval only for a program that the entry "does not name"; #229 | The check compares the text of the list, so any difference needs the approval line and a new end: removing a program (probe: `["paplay","aplay"]` to `["paplay"]`), reordering the same programs, or changing `"curl"` to `'curl'`. A fix that stops starting a program now needs the user's approval, and `by_design` has to change to a new date, which no longer records when the program was really approved. Before `d857274a`, a narrower list passed. The commit's own Result says only "No program comes into [external_programs] without the approval". | Let `changed()` refuse only when the checkout names a program that the base item does not: split both lists on `,`, strip the quotes, and check that the new list is a subset of the old. Add a test where a narrower list passes with no body. Optionally use the same set comparison in `moved()`, since Auto approve speaks of "the same programs". | open |
| N2 | `tests/governance/baseline_check.rs`, `a_moved_file_of_own_writes_needs_its_approval` | Low | AGENTS.md, Tests | The test still passes when only the guard `[ "${1%%.*}" = external_programs ] \|\| return 1` is removed. `old` is built as `external_programs.$path`, so an `[own_writes]` item is refused anyway. The test covers the behavior through two checks that do the same job, and does not cover the guard alone. | Accept it as a behavior test, or add a case where the base holds the same file in `[own_writes]` and in `[external_programs]` with `programs = []`. | open |
| N3 | `reasons()` | Low | — | A TOML multi-line basic string `reason = """…"""` reads as `""`, whatever its text, so a reworded reason passes a move (probe: `"""the sound"""` to `"""another reason"""` gave "follows the move"). No baseline uses `"""` today. | Let `unread()` refuse `"""` and `'''` in a baseline line, or match the triple quotes first in `reasons()`. | open |
| N4 | `moved()` with `-M90%` | Info | AGENTS.md, Auto approve | A move that has to rewrite many paths can fall under 90% (`src/agent/acp.rs` reached 89% with all 11 path lines rewritten). The check then asks for approval, although Auto approve says no question. It fails closed. | No change needed. Optionally, the header could say that a move under 90% needs the approval line. | no change needed |
