---
status: "draft"
date: "2026-12-23"
scope: "5248b09f on refactor/pillars-docs (PR #431, #363 step 2, the Documents pillar): the fixes of W-1 to W-3 of critic-363-docs-wrapup.md, and the local PR draft /tmp/pr-363-docs.md for W-4"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 5248b09f, the fixes of the wrap-up review of the Docs move

This review checks whether `5248b09f` fixes W-1 to W-3 of the wrap-up review, and whether the
local PR draft `/tmp/pr-363-docs.md` fixes W-4. W-1 to W-4 are all fixed. The new cases kill both
single-fold mutants. The new AGENTS.md text matches `changed()`, `moved()` and the header of the
script. The rewrap changes only comment text, and no word is lost. One new low finding: the
AGENTS.md gate of the PR draft does not list the two rule changes of `8a04a3da` and `5248b09f`.
Verdict: **ACCEPT**.

## Scope

Reviewed:

- `tests/governance/baseline_check.rs:1591-1621`
  (`the_commas_inside_a_string_are_its_text`), with mutants of `rests()`;
- `AGENTS.md:152-155` (the exception rules) and `:172-176` (Auto approve). I compared them with
  `changed()` (`.githooks/baseline-check.sh:624-650`), `moved()` (`:662-671`), the `rests`
  calls (`:320-321`, `:703-704`), which drop `programs|calls`, and the header (`:56-58`);
- `.githooks/baseline-check.sh:39-44` and `:205-207`;
- `/tmp/pr-363-docs.md`, for `893a80d8` and `8a04a3da`.

Not reviewed: clippy, the full nextest suite, the doc tests, and the GitHub state of the branch.
No cargo ran in the worktree.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| C6-1 | low | `/tmp/pr-363-docs.md`, "Gates for the merge review of the user", the bullet `AGENTS.md` | The bullet lists the AGENTS.md changes that the user reviews at the merge. It does not name the date rule of `8a04a3da`: a date of approval may be up to the day after the head, in UTC. It does not name the sets rule of `5248b09f` either: the place, order or quote form of `programs` and `calls`, an empty list that comes, and a whole list that leaves need no line. Both commits are named in the "What changes" bullets. The wrap-up suggested adding `8a04a3da` to this gate | - | |

### C6-1: the AGENTS.md gate omits two rule changes

Suggested fix: add two clauses to the gate bullet. First, "a date of approval may be up to the
day after the head commit, in UTC (`8a04a3da`)". Second, "`programs` and `calls` are compared as
sets: only a name that the base did not name needs the line (`5248b09f`)". Also, "Five critic
rounds and a wrap-up critic" under Checks can count this round. Only the PR body changes, not
the code.

## Wrap-up findings

| ID | Outcome | Evidence |
| -- | ------- | -------- |
| W-1 | fixed | The test loops over `,,`, `{,` and `,}` inside a reason on a move. Each case fails with "is a named exception that the base does not have". I put back `gsub(/\{,/, "{", rest)` alone in a scratch copy: it is killed (65/66, `the_commas_inside_a_string_are_its_text` fails). I put back `gsub(/,\}/, "}", rest)` alone: also killed. `gsub(/,,+/, ",", rest)` alone and all three folds together are still killed. The script was restored, and `cmp` with `git show 5248b09f:` matches |
| W-2 | fixed | `AGENTS.md:152-155` says that the lists are sets and are not among the other fields. An empty list that comes, a whole list that leaves, another place of the list, and another order or quote form of its names need no line. Only a name that the base did not name needs it. This matches the script. `rests` drops `programs\|calls` with their separators in every table, so place, presence and form do not count. `changed()` and `moved()` compare the lists only with `beyond`, so a name that leaves is free, and a new name needs `admit`, which needs a new end, as the sentence before says. Auto approve (`:172-176`) excepts the lists from "the same order and form of the fields". It points to "the rules of the exceptions in Code", which are in `## Code`. It says "names no program and no call that the old item did not name", as `moved()` checks |
| W-3 | fixed | Every changed line of `.githooks/baseline-check.sh` is a comment (`^[+-]#`). The words of the removed and the added lines, without the `#`, are the same in the same order. No comment line of the script is wider than 100 columns |
| W-4 | fixed | The draft names `893a80d8` in the defect bullet: "The comparison keeps the text of every string exactly as written". It also adds the sets clause. `8a04a3da` has a bullet of its own, with its cause f077c266 and the UTC rule of `stale_end`. The gate omission is C6-1 |

## Checks run

On `git archive 5248b09f` in `/data0/tmp-s4/critic-363d6`, with
`CARGO_TARGET_DIR=/data0/tmp-s4/critic-363d6/target`, `CARGO_INCREMENTAL=0` and `TMPDIR`
inside the copy:

- `cargo test --test governance baseline_check`: 66 passed.
- Mutants, each line inserted after the `rest` loop of `rests()`, where `893a80d8` removed the
  folds:

  | Mutant | Change | Result |
  | ------ | ------ | ------ |
  | foldbrace | `gsub(/\{,/, "{", rest)` only | killed: `the_commas_inside_a_string_are_its_text` |
  | foldend | `gsub(/,\}/, "}", rest)` only | killed: `the_commas_inside_a_string_are_its_text` |
  | fold1 | `gsub(/,,+/, ",", rest)` only | killed: `the_commas_inside_a_string_are_its_text` |
  | fold3 | all three folds | killed: `the_commas_inside_a_string_are_its_text` |

- The diff of `.githooks/baseline-check.sh`: comment lines only, and the same word sequence.
- `.githooks/commit-msg` on the message of `5248b09f`: exit 0, and it has no attribution line.
- Version: AGENTS.md (ADR 0041) changes the version only at a release, so the missing bump is
  correct.
