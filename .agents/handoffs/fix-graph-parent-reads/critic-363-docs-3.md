---
status: "draft"
date: "2026-12-23"
scope: "3f305c94 (baseline-check: only the key of a moved item follows its file), 73745ce1 (baseline-check: a held item needs its approval for a changed reason or new calls), and the matching rules of AGENTS.md, PR #431, #363 step 2"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 3 of the move of the Documents pillar (#363 step 2)

This review covers the fixes of R-1 to R-4 of round 2 (`critic-363-docs-2.md`). The move rule is
now strict. `moved()` compares the whole item after its key, with only the blanks outside strings
dropped. `programs` and `calls` are sets that may only shrink. Every mutant that I tried is
killed, and every probe that tries to fool the comparison fails. The in-place rule of
`73745ce1` closes R-2, but it goes wrong in a new place. A held item whose reason changes now
needs an approval line and also a new end, through `admit` → `stale_end`. For a `[numbers]` item,
the reason is reworded routinely as its number goes down. Such an item can then pass only with a
new issue or with a false `by_design` date. History shows this: `4758d02c` (parent_doors 4 → 3,
a burn-down) fails with the script of `73745ce1`, also with the line
`Exception approved: numbers.parent_doors`, because "its end, by_design 2026-12-16, is not new".
AGENTS.md does not state this rule. Verdict: **REJECT** for F-1 (medium). The other findings are
low.

## Scope

Reviewed:

- `3f305c94`: `listed()`, `calls()`, `rests()` (`.githooks/baseline-check.sh:174-227`), the new
  `moved()` (`:622-629`), the header comment (`:44-55`), and the Auto approve item of `AGENTS.md`
  (`:164-167`). Tests: `a_moved_item_with_a_new_call_needs_its_approval`,
  `a_moved_item_with_fewer_calls_keeps_its_item_with_no_approval`,
  `a_moved_item_with_another_field_needs_its_approval`, and
  `a_moved_file_whose_item_changes_its_list_needs_its_approval`.
- `73745ce1`: `changed()` (`:585-610`), the header comment (`:32-38`), the two exception rules of
  `AGENTS.md` (`:146-156`), `a_held_item_with_another_reason_needs_its_approval`,
  `a_held_item_with_a_new_call_needs_its_approval_and_one_with_fewer_passes`, and the extended
  `a_changed_end_of_an_exception_of_the_base_needs_its_approval`.
- The robustness of the parsing against the real baselines. `unread()` refuses each item that is
  not one line `{...}`: multi-line items, triple quotes, quoted inner keys, and nested or repeated
  braces. Multi-line lists therefore fail closed (probe `held-calls-multiline`). The real
  baselines use only `programs`, `calls`, `reason`, `issue` and `by_design`. `blank()` keeps the
  length of the line, so the positions of `rests()` on `b` and on `line` agree.
- PR #431: its body and head (`26927bdf`, draft).

Not reviewed: clippy, the full nextest suite and the doc tests. Cargo stays out of the worktree,
and the implementer's full check is the gate.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| F-1 | medium | `.githooks/baseline-check.sh:596-600` (`changed` → `admit:551` → `stale_end`); `AGENTS.md:146-156` | An approved changed reason also needs a new end. An `issue = N` item whose reason is reworded (the usual burn-down of `[numbers]`) can pass only with a new issue or a false `by_design` date. AGENTS.md does not say that a reason change needs a new end. | #229; AGENTS.md, Code (exception rules) | |
| F-2 | low | `AGENTS.md:149` | "whose programs or calls grow" understates the script. A swap (one program out, another in, the same count) also needs the line. Line 153 ("a new program or call") is exact. | - | |
| F-3 | low | `AGENTS.md:165-167` | The Auto approve text does not match the script exactly. The script also counts the order of the fields and the kind of the quotes of a string. A reorder, or `'...'` in place of `"..."`, is "the rest of its fields" unchanged by the text, but the script asks for the line. The script is the stricter side, so nothing passes wrongly. | - | |
| F-4 | low | `.githooks/baseline-check.sh:589-610` | `changed()` compares the end, the reason, the programs and the calls of a held item, but not its rest. A held item can gain a field in place (`scope = "all"`: exit 0), while the same field on a move needs the line. No field of a check is affected today. A list field that a check adds later would be open in place. | #229 | |
| F-5 | low | `.githooks/baseline-check.sh:250-263` (`unread`) | A repeated field (`calls = ["x::a"], ..., calls = ["x::z"]`) passes the script in place and on a move. `listed` reads the first list, and `rests` drops both. `cargo test` catches it, because `exceptions.rs` parses each baseline with `toml`, which rejects a duplicate key. So the script alone does not fail closed on it. | - | |
| F-6 | low | commit `3f305c94` | The header `test(governance): ...` names a change of the CI check `.githooks/baseline-check.sh` and of `AGENTS.md` as a test change. `fix(baselines)` (as in `73745ce1`) would say what it does. The commit is not pushed. | - | |
| F-7 | low | PR #431 description | R-5 of round 2 is still open. The head is `26927bdf`, so `3f305c94` and `73745ce1` are not pushed. The body still says "the same reason and end ... Three tests". It has no line for the round 1 fixes. Its gates do not list the new in-place rule of `73745ce1` (a reason or calls change of any held exception needs the line), which is a rule change of AGENTS.md as auto-approved as the Auto approve change. | - | |

### F-1: a reworded reason needs a new end

Evidence:

- `a_changed_end_of_an_exception_of_the_base_needs_its_approval` now passes the reworded reason
  only after it also changes `issue = 187` to `issue = 241`. So the design is deliberate.
- Since `73745ce1`, the reasons of `[numbers]` items with an end of their own have to be
  reworded through this path when their numbers go down. The last 300 commits that touch the
  graph and core baselines show about ten such rewordings:
  - `parent_doors`: `1550b80b`, `a8903621`, `b8ed6d70`, `81647511`, `0f613634`, `4758d02c`,
    `debed68d`;
  - `graph_public_model_fields`: `3a924925`;
  - `graph_top_cycle_cut`: `c1b3b01e`.
- The script of `73745ce1`, run in a scratch clone:
  - on `4758d02c` against its parent (a burn-down, 4 → 3), it fails on `numbers.parent_doors`;
  - with the body `Exception approved: numbers.parent_doors`, it still fails: "its end,
    by_design 2026-12-16, is not new".
- For an `issue = N` item, the only ends that pass are:
  - a new issue: a reword is no new work, and the epic forbids new tickets;
  - `by_design = <today>`: the exception no longer has the issue that removes it.

  Both make the data wrong in order to pass the check. That works against "the number of
  exceptions shall only go down", because the improvement gets the friction.
- AGENTS.md (`:146-156`) asks for the line on a changed reason. It names "an end that is not new"
  only among the CI failures, and "record the date" only for a new exception. A reader cannot
  learn from it that a reworded reason needs a new end.

Suggested fix: in `changed()`, let a reason change with the same end pass on the approval line
alone. That is an `admit` variant that skips `stale_end` when `end_of` equals `base_end`. Add the
case to the test: the same end with the line passes, and no line fails. State it in AGENTS.md:
"for a changed reason, the line; the end stays". If the main session wants the strict form
instead, write it into AGENTS.md and into the gates of the PR body, with its cost for the
burn-down of `[numbers]`.

### F-2: "grow"

Suggested fix: "... whose end or reason changes, or that names a program or a call that the base
did not name".

### F-3: order and quotes on a move

Suggested fix: add "in the same order and the same form" after "the rest of its fields", or make
`rests()` order-free (sort the fields). The first is one phrase and keeps the script strict.

### F-4: the rest of a held item

Suggested fix: in `changed()`, also compare `rests` (the base's against the checkout's) and
require the line when they differ. Or record in the header comment that only the four named
fields are compared in place.

### F-5: repeated field

Suggested fix: no change is needed while `exceptions.rs` parses every baseline with `toml`. If
the script should fail closed by itself, `unread()` can refuse a line whose blanked text holds a
field name twice.

### F-6: commit type

Suggested fix: when the branch is rebased before the push, retype the header as
`fix(baselines): let only the key of a moved item follow its file`. Otherwise leave it.

### F-7: PR description

Suggested fix: on the push, replace the baseline-check bullet with what the move rule now
compares (the whole item but its key; programs and calls only shrink). Add a bullet for the
in-place rule and a gate line for it. Say "two new tests and one rewritten test" for `d585f06b`
and list the new tests of round 2. Add a line for the round 1 fixes.

## Round 2 findings (critic-363-docs-2)

| ID  | Severity | Finding | Outcome | Evidence |
| --- | -------- | ------- | ------- | -------- |
| R-1 | medium | `moved()` compared no data but programs, reason and end | fixed | `3f305c94`. The rest of the item is compared, and `calls` goes through `beyond`. Mutants M1 (no rest), M2 (no `beyond` on calls) and M5/M6/M8/M9 (parts of `rests`) are killed. The probes for inner spaces, reorder, quote kind, swapped calls, a comma or `]` in a call, an escaped quote, a fake `calls = [...]` inside the reason, and a comment that holds `}` are all refused. Outer blanks and a moved `calls` field pass, as intended |
| R-2 | low | `changed()` compared no reason and no calls in place | fixed, with F-1 | `73745ce1`. Mutants M3 (held reason passes), M4 (no calls in place) and M7 (no programs in place) are killed. The approval path for a reason is wrong for `issue` items (F-1) |
| R-3 | low | Auto approve text against the script | fixed, with F-3 | `AGENTS.md:164-167` now names the 90 %, the rest of the fields, "or fewer", and no item left. Order and quote kind are not named (F-3) |
| R-4 | low | Test comment, and no case of a file whose item changes its list | fixed | The comment is fixed. `a_moved_file_whose_item_changes_its_list_needs_its_approval` covers `[own_writes]` → `[rename_writes]` |
| R-5 | low | PR description | open | Not pushed, and the body is unchanged (F-7) |

## Checks run

On a `git archive 73745ce1` copy in `/data0/tmp-s4/critic-363d3`, with `CARGO_INCREMENTAL=0` and
`TMPDIR` inside the copy (the tests make their own temp git repositories under
`env::temp_dir()`):

- `cargo test --test governance baseline_check`: 60 passed.
- Mutants of the script, each run against the `baseline_check` tests (the tests read the script
  at run time). The script was restored after each one.

  | Mutant | Change | Result | Tests that failed |
  | ------ | ------ | ------ | ----------------- |
  | M1 | `moved()` without the rest comparison | killed | 4: `..._another_reason_or_end_...`, `..._external_programs_with_another_reason_...`, `a_moved_item_with_another_field_...`, `..._old_item_stays_or_whose_end_changes_...` |
  | M2 | `moved()` without `beyond` on calls | killed | `a_moved_item_with_a_new_call_needs_its_approval` |
  | M3 | `changed()` lets a held reason change pass | killed | `a_held_item_with_another_reason_...`, `a_changed_end_of_an_exception_of_the_base_...` |
  | M4 | `changed()` checks programs only | killed | `a_held_item_with_a_new_call_...` |
  | M5 | `rests()` keeps both lists | killed | `..._keeps_its_item_with_the_same_or_fewer_programs`, `a_moved_item_with_fewer_calls_...` |
  | M6 | `rests()` keeps the blanks | killed | `a_moved_item_with_another_field_...` (its blanks case) |
  | M7 | `changed()` checks calls only | killed | 3 tests of programs in place |
  | M8 | `rests()` drops `calls` only | killed | `..._same_or_fewer_programs` |
  | M9 | `rests()` drops `programs` only | killed | `a_moved_item_with_fewer_calls_...` |
  | M10 | `moved()` without the old-item-left check | killed | `..._old_item_stays_...` |

- 18 scratch-repository probes of the script, in place and on a move (results above, R-1 row,
  and F-4, F-5).
- The script of `73745ce1`, in a scratch `--shared` clone:
  - on the PR head against its base `067d882e`: exit 0, and `perform_files` follows its move;
  - against `main`: only the two `information.*` items that the PR bodies of the stack approve;
  - on `3a924925`, `debed68d` and `4758d02c` against their parents: each fails on its reworded
    reason. `4758d02c` also fails with the approval line (F-1).
- `.githooks/commit-msg` on both messages: pass.
