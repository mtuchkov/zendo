---
status: "draft"
date: "2026-12-23"
scope: "d585f06b (baseline-check: a moved file keeps its item in every list), d34739e7 (Auto approve rule of AGENTS.md), da313658 (fixes of round 1 of the Docs move), and the description of PR #431, #363 step 2, the Documents pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 2 of the move of the Documents pillar (#363 step 2)

This review covers the widening of the move rule of `.githooks/baseline-check.sh` to every
baseline list, the matching Auto approve rule of `AGENTS.md`, the fixes of round 1, and the
description of PR #431. The fixes of round 1 are correct, and `group_files` takes the same
children as `pillars::declared`. The new rule keeps every tooth that the brief names. It loses one
that the brief does not name: `moved()` compares the programs, the reason and the end of an item,
but not the other data of the item. A moved file of `[system_calls]` can therefore add system
calls to its `calls` with no approval line, and before `d585f06b` the check stopped that move.
Verdict: **REJECT** for R-1 (medium). The other findings are low.

## Scope

Reviewed:

- `d585f06b`: `moved()` (`.githooks/baseline-check.sh:563-576`) and its call in `check_file`, its
  header comment (`:44-54`), and the three tests in `tests/governance/baseline_check.rs:1286-1373`.
  I checked each tooth of the brief against the code and the tests:
  - New item, no rename: `path` is empty and `admit` runs.
    `a_new_file_of_another_list_needs_its_approval`.
  - Changed reason: the reason is compared with its quotes. Killed by mutant M1.
  - Changed end: killed by mutant M2.
  - Rename below 90 %: `git diff -M90% -l0 --diff-filter=R`.
    `a_moved_file_that_git_sees_less_than_90_percent_alike_needs_its_approval`.
  - Old item left in the checkout: killed by mutant M3.
  - New program: `beyond` on the programs. Killed by mutant M4.
  - Another table: `old=${1%%.*}.$path` needs an item of the same table at the base, so a file
    that moves from one list into another is a new exception. No test pins this (R-4).
  - A held item goes through `changed()` before `moved()` runs, and `moved()` only turns a "new
    exception" verdict into a pass. So the widening touches no other path of the script.
  - A moved item replaces its old item, so `governance_exceptions` does not grow.
  - The keys of `[numbers]` and the test names of `[alone_programs]` are no file paths, so git
    never reports them as renamed. `[information]` is skipped by `ITEM`.
- `d34739e7`: `AGENTS.md:164-166` against `moved()`. The added review file of the Agent move
  (`critic-363-agent-4.md`) is a handoff file, so I raise no finding on it.
- `da313658`:
  - R-2: the fixtures of `short_paths/rewrite_tests.rs` now name `crate::core::docs::library`
    and `crate::core::docs::tree`, and the second test runs with the module
    `crate::core::docs::tree`. The 9 tests pass.
  - R-3: the note of ADR 0017 now says "(since #363: `src/runtime/docs/find/`)". That is a
    reference-only edit, and the path exists.
  - R-4: `group_files` (`src/core/docs/library_tests.rs:1940-1973`) parses `docs/mod.rs` with
    `syn` and takes `Public`, plus `Restricted` whose path is not `self`. That is
    `pillars::outside` (`tests/governance/pillars.rs:117-123`). A `syn` probe gave these results:
    - children: `pub`, `pub(in crate::core::docs)`, `pub(crate)` and `pub(super)`;
    - parts: `pub(self)`, `pub(in self)` and no visibility.
    The one difference: `pillars::declared` also drops a module of the unit tests. A
    `#[cfg(test)] pub mod x_tests` would count as a child here. It has no effect, because
    `getters_of` drops every `_tests.rs` file and `mod.rs` declares its tests privately. No
    finding. Every folder of `src/core/docs/` belongs to a child, so the scan of only the top
    `.rs` files misses no private part. `syn` is a dev-dependency, which a unit test can use.
- `gh pr view 431`: title, body, head and draft state.

Not reviewed: clippy, the full nextest suite and the doc tests. My brief keeps cargo out of the
worktree, and the implementer's check is the gate there.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `.githooks/baseline-check.sh:569-576` | `moved()` compares the programs, the reason and the end, but no other data of the item. A moved `[system_calls]` item can add `calls` and still pass with no approval line, which the check refused before `d585f06b`. | AGENTS.md, Code (no widened list of a governance check); #229 | |
| R-2 | low | `.githooks/baseline-check.sh:544-560` (`changed`), outside the change | A held item of any list other than `[external_programs]` can change its reason or widen its `calls` in place, with no approval line. Because of this, R-1 can also be reached in two steps. | #229 | |
| R-3 | low | `AGENTS.md:164-166` | The text does not match the script exactly. It asks for "the same programs", but the script also accepts fewer. It does not name the 90 % threshold, under which a move with edits needs its line. It does not say that the item stays in its list and that the old item leaves. | - | |
| R-4 | low | `tests/governance/baseline_check.rs:1356-1358` | The comment of `a_new_file_of_another_list_needs_its_approval` says "also beside a moved one", but the test moves no file. No test covers a file whose item moves from one list into another. | - | |
| R-5 | low | PR #431 description | The head of the PR is `d34739e7`: `da313658` and `26927bdf` are not pushed, and the body does not mention the round 1 fixes (rule of `group_files`, fixtures, ADR 0017 note). "Three tests" is two new tests and one rewritten test. The baseline-check bullet does not say that only the reason and the end are compared, so it hides R-1. | - | |

### R-1: a moved item can widen its other data

Evidence: a scratch repository with `tests/governance/exceptions.rs` and
`[system_calls] "src/a/out.rs" = { calls = ["rustix::fs::OFlags"], reason = ..., by_design = ... }`.
In it, `git mv src/a/out.rs src/b/out.rs`, and the item becomes `"src/b/out.rs"` with
`calls = ["rustix::fs::OFlags", "rustix::fs::open", "rustix::fs::renameat"]` and the same reason
and end. The script of `da313658` prints "follows the move of src/a/out.rs" and exits 0. The
script of `d585f06b~1` fails with "system_calls.src/b/out.rs ... is a named exception that the
base does not have". `system_calls_name_only_their_items` then accepts the new calls, because it
reads them from the list. The header comment says "only its key follows the file", and that does
not hold.

Suggested fix: in `moved()`, require that the whole item, after its key, is the same as the old
item. Read the text of the inline table, and treat `programs` (and `calls`) as sets that may only
shrink, as `beyond` already does. At the least, compare `calls` with `beyond`, as for programs.
Add a test: a moved `[system_calls]` item with a new call needs its approval. Then any field that
a future list adds is covered too.

### R-2: `changed()` compares no reason and no `calls`

Evidence: in the same setup with no move, the item changes its reason to "another" and adds
`rustix::fs::open`. The check prints "no named exception is new" and exits 0. This was so before
the PR.

Suggested fix: in `changed()`, treat `calls` as the programs are treated, for every table, and
decide whether a changed reason needs the line. This is a defect outside the change. Fix it in a
commit of its own, or record it in the handoff plan (no new ticket in the epic).

### R-3: the Auto approve text against the script

Suggested fix: "a rename or a move of a file that an item of a baseline list names, which git sees
at least 90 % alike, when the item keeps its list, its reason and its end, names no new program
(or call), and no item is left at the old path: its key in the list follows the file". Match it
to the fix of R-1.

### R-4: test comment and the cross-list case

Suggested fix: drop "also beside a moved one", or add a moved item to the test. Add a case: the
file of an `[own_writes]` item moves, and the new path appears in `[rename_writes]`. That case
needs its approval.

### R-5: PR description

Suggested fix: push the branch, add a line for the round 1 fixes, and say "two new tests and one
rewritten test". Add what the move rule compares, after the fix of R-1.

## Round 1 findings (critic-363-docs-1)

| ID | Severity | Finding | Outcome | Evidence |
| -- | -------- | ------- | ------- | -------- |
| R-1 | low | Cause in the commit message of `124bf809` (`attention.md` became stale in b87e748f) | handled | The PR body says it in the bullet "A defect older than the move". The commit is pushed, so the PR body is the place for it |
| R-2 | low | Synthetic fixtures with the old paths | fixed | `da313658`; `short_paths` passes 9 of 9 |
| R-3 | low | The note of ADR 0017 named `src/runtime/find/` | fixed | `da313658` adds "(since #363: `src/runtime/docs/find/`)" |
| R-4 | low | `group_files` read only `pub mod` | fixed | `da313658`: `syn` with the rule of `pillars::outside`. The probe gives the same results for `pub(self)` and `pub(in self)` (part) and for `pub(in crate::core::docs)`, `pub(crate)` and `pub(super)` (child). `no_getter_hands_the_root_a_note` passes |
| R-5 | low | `652540a6` failed baseline-check on the renamed `rename_writes` key | handled | `d585f06b`. The PR body names the cause. See R-1 of this round for the gap that the widened rule opens |

## Checks run

On a `git archive da313658` copy in `/data0/tmp-s4/critic-363d2`, made a git repository with one
commit, with `CARGO_INCREMENTAL=0` and `TMPDIR` inside the copy:

- `cargo test --test governance baseline_check`: 54 passed.
- Mutants of `moved()`, each run against `baseline_check`:

  | Mutant | Change | Result | Tests that failed |
  | ------ | ------ | ------ | ----------------- |
  | M1 | no reason comparison | killed | `a_moved_file_of_another_list_with_another_reason_or_end_needs_its_approval`, `a_moved_file_of_external_programs_with_another_reason_needs_its_approval` |
  | M2 | no end comparison | killed | `..._another_reason_or_end_...`, `a_moved_file_whose_old_item_stays_or_whose_end_changes_needs_its_approval` |
  | M3 | no check for an old item left | killed | `a_moved_file_whose_old_item_stays_...` |
  | M4 | no programs check | killed | `a_moved_file_of_external_programs_with_a_new_program_needs_its_approval`, `a_program_with_a_blank_a_quote_or_a_comma_in_its_name_is_new` |

  After the mutants, I restored the script.
- `cargo test --test governance short_paths`: 9 passed.
- `cargo test --lib no_getter_hands_the_root_a_note`: 1 passed.
- Scratch probes of the script for R-1 and R-2, with the script of `da313658` and the script of
  `d585f06b~1`.
- A standalone `syn` 2 probe of the visibility rule of `group_files`.
- `.githooks/commit-msg` on the three messages: they pass. No added line of code is over 100
  columns. The long lines are string fixtures, YAML front matter and a table of a handoff report.
