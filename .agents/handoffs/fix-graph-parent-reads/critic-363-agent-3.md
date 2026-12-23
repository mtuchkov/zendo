---
status: "draft"
date: "2026-12-23"
scope: "20fc2497 (fixes R-1 to R-4 of critic-363-agent-2), and a skim of refactor/pillars-codenav..20fc2497 and the description of PR #430, #363 step 2, the Agent pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the fixes of round 2 of the Agent move (#363 step 2)

This review covers commit `20fc2497`, which fixes the four low findings of round 2. All four are
handled: R-1 to R-3 are fixed, and R-4 is deferred to guard 1 (step 3) with an accurate handoff
line. The new fixture line `pub(super) fn free_in_mod(a: &mut Agent) {}` kills a precise mutant
that exempts only the group's own `mod.rs` for free functions, a mutant that the fixture of
`2bb2406f` let through. Verdict: **ACCEPT**. Two new findings, both low: the PR description does
not mention the change to the door rule, and three comments leave out `pub(self)` from the
definition of a private part.

## Scope

Reviewed:

- `git show 20fc2497`: `tests/governance/core_update/doors.rs` (docs of `of_in` and
  `Doors::open`, the fixture of `only_a_private_part_of_the_group_is_home`),
  `docs/zendo/chat-tools.md:58-59`, and `.agents/handoffs/fix-graph-parent-reads.md:208-210`.
- The R-4 handoff line against the tree. The list at `tests/governance/core_update.rs:550` is
  `["App", "Agent", "Docs", "Jobs", "ChatPane"]`. `Sound` (`src/core/media/mod.rs:16`),
  `CodeNav` (`src/core/codenav/mod.rs:27`) and `Leaving` (`src/core/leaving.rs:20`) are missing
  from it. In `src/core`, `pub struct Look ` also matches `rekey/view.rs:22` and
  `shared/disk.rs:13`, so "two other structs" is correct (`src/session/watch.rs` is outside the
  scan).
- The PR range `refactor/pillars-codenav..20fc2497` (5 commits): the governance diff
  (`core_source.rs`, `core_update.rs`, `doors.rs`, `pillars.rs`), the new test functions, added
  `.md`/`.rs` lines over 100 columns (only tables, front matter and graph lists in critic
  reports), and the description of `gh pr view 430`.

Not reviewed: the full nextest suite, the doc tests, fmt of the whole tree. Rounds 1 and 2
already covered the rename mapping, the visibility, the graph diff and the parts rule against
each real parent, and I did not redo them.

## Fixes of round 2

| Finding | Status | Evidence |
| ------- | ------ | -------- |
| R-1 | fixed | `of_in` (`doors.rs:71-72`) now reads "`home` when the file is a private part of the group of the parent", and `Doors::open` (`:182-184`) reads "a `pub(super)` function or method of a private part of the group of the parent stays inside it; one of a child component or of the file of the parent does not". Both match `at_home` and `open`. See R-2 below for a small gap about `pub(self)`. |
| R-2 | fixed | The fixture's `agent/mod.rs` has `pub(super) fn free_in_mod(a: &mut Agent) {}`, and the expected list has `mod.rs: fn free_in_mod`. Mutant A (free functions use the old folder rule, methods use the parts rule): the test fails, with `free_in_mod` and `titles.rs: fn x` missing. Mutant B (free functions exempt only in the group's `mod.rs`, `at_home(file) \|\| stem == "mod"` in the folder): the test fails, with only `free_in_mod` missing. The fixture of `2bb2406f` passes mutant B, so the new line is what kills it. Every other door test, and the real tree, stays green under both mutants. |
| R-3 | fixed | The `Tests:` line is wrapped at `chat-tools.md:58-59`. Both lines are under 100 columns, and `doc_limits` passes. |
| R-4 | deferred | The handoff (`fix-graph-parent-reads.md:208-210`) names the test, the missing parents (`Sound`, `CodeNav`, `Leaving`, 0 doors), the `Look` name collision, and the fix for guard 1 (derive the list from the groups). The facts hold (see Scope). Deferring is right: the list existed before this PR. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | PR #430 description, "What changes" | The bullet "A governance fix the move needed" covers only the parents of `core_source`/`core_update`, and it says "two new tests". It does not mention the change to the door rule of COMP-11 in `2bb2406f`/`20fc2497`. That change narrows `home` to the private parts (`pillars::parts`), which is stricter for a free `pub(super)` function in the group's `mod.rs` and in a child component. It also exempts a `pub(super)` method in a private part, which is looser than before, when a method counted at every visibility. The range has three new tests: `a_parent_in_a_pillar_is_no_component`, `a_parent_in_a_pillar_stays_out_of_the_components` and `only_a_private_part_of_the_group_is_home`. | COMP-11 | |
| R-2 | low | `tests/governance/core_update/doors.rs:22-23`, `:40-41`, `:71-72` | The `home` field doc, the comment in `of_the_files` and the doc of `of_in` define a private part as a module "declared with no visibility". `pillars::parts` (`tests/governance/pillars.rs:93`, `outside` at `:112`) also counts `pub(self) mod`, and the doc of `hidden_components` says "no visibility or `pub(self)`". | COMP-11 | |

### R-1: the PR description does not mention the door rule change

Suggested fix: add one sentence to the governance bullet. For example: "the door check of COMP-11
treats only a private part of a group (`mod x;`, `pub(self) mod x;`) as inside the parent, for
methods and free functions alike; the group's `mod.rs` and its child components are not (round
1, R-1/R-2)". Change "two new tests" to three, or list them. The "Checks" line refers to the
head `973eb5e3`. Run it again on the pushed head.

### R-2: `pub(self)` is missing from the definition of a private part

Suggested fix: write "with no visibility or `pub(self)`" in the three comments, or point to
`pillars::parts` as the definition.

## Checks run

In an archive copy of `20fc2497` (`/data0/tmp-s4/critic-363a3`), with `CARGO_INCREMENTAL=0`:

- Mutant A (above): `cargo nextest run --test governance door`, 8 passed, 1 failed
  (`only_a_private_part_of_the_group_is_home`: left lacks `mod.rs: fn free_in_mod` and
  `titles.rs: fn x`).
- Mutant B (above): 8 passed, 1 failed (left lacks only `mod.rs: fn free_in_mod`).
  `the_parents_open_no_door_into_their_children` passes under both mutants.
- Original restored: `cargo nextest run --test governance` on
  `code_size|doc_limits|traceability|core_source|core_update|pillars|project_structure|handoff`:
  89 passed.
- `cargo clippy --test governance -- -D warnings`: clean.
- `rustfmt --check --edition 2024 tests/governance/core_update/doors.rs`: clean.
- `.githooks/commit-msg` on the message of `20fc2497`: passes. It has no AI attribution.
- `doors.rs` has 401 lines. This is a test file under `tests/`, and `code_size` passes.
