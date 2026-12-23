---
status: "draft"
date: "2026-12-23"
scope: "2bb2406f (fixes R-1 to R-5 of critic-363-agent-1), and a skim of refactor/pillars-codenav..2bb2406f, #363 step 2, the Agent pillar"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the fixes of round 1 of the Agent move (#363 step 2)

This review covers commit `2bb2406f`, which fixes the five findings of round 1. The door check of
COMP-11 now exempts a `pub(super)` function on the parent only in a private part of the group, the
modules that the parent's file declares with no visibility or with `pub(self)`
(`pillars::parts`). The rule is the same for methods and free functions. The rule is implemented
as stated, and it works the same way for a pillar group (`agent/mod.rs`) and a plain group
(`docs.rs`, `agent/jobs.rs`, `pane.rs`). The new test kills both mutants. `parent_doors` stays 3
with the same entries. R-3 to R-5 are fixed. Verdict: **ACCEPT**. Four new findings, all low:
two stale doc comments, one gap in the test fixture, and one hard-coded parent list that existed
before this PR.

## Scope

Reviewed:

- `git show 2bb2406f`: `tests/governance/core_update/doors.rs` (`of_the_files`, `at_home`,
  `visit_impl_item_fn`, `Doors::open`, the new test, the changed fixture),
  `tests/governance/pillars.rs` (`parts`, `modules`, `outside`), and the text fixes in `said.rs`,
  `threads.rs`, `work_title.rs`, `nodes.rs` and `ink_source.rs`.
- The rule against each parent of `the_parents_open_no_door_into_their_children`. `App` is in
  `app/mod.rs`, and its modules mix `mod`, `pub(crate) mod` and `pub mod`. `Agent` is in
  `agent/mod.rs`, with 14 private parts and 16 children, and all of its folders are children.
  `Docs` is in `docs.rs`, with only private `mod` parts. `Jobs` is in `agent/jobs.rs`, with
  `mod job;`. `ChatPane` is in `agent/chat_input/pane.rs`, which has no part.
  - No private part of these parents uses the `x/mod.rs` form or `#[path]`, so matching the file
    stem is enough today.
  - For `App`, free functions are out of the check (`takes_the_parent`). Methods used to count at
    every visibility, so nothing gets stricter for `App`. Only `pub(super)` methods in its private
    `mod` files are now exempt.
  - The rule is one level deep: a file in a subfolder of a part is not home. The check was the
    same before.
- The PR range `refactor/pillars-codenav..2bb2406f` beyond round 1:
  - the non-rename diffs of `docs/`, `.agents/handoffs`, `src/runtime/{mod,agent/mod}.rs` and
    `tests/governance/*`;
  - added lines over 100 columns;
  - commit-message lint;
  - the version rule. The repository's `AGENTS.md`/`VERSION.md` (ADR 0041) say that only a
    release commit changes the version, and the range keeps `0.165.118`, which is correct.
  - The R-3 claim in `said.rs`: `said::fn` already has an edge to `images::Msg`, so `IMAGE_PROMPT`
    would add a new target node, `images::fn`. The claim holds.

Not reviewed: the full nextest suite, the doc tests, and fmt of the whole tree. I ran the
governance subsets and clippy below. Round 1 already covered the rename mapping, the visibility
and the graph diff, and I did not redo them.

## Fixes of round 1

| Finding | Fixed | Evidence |
| ------- | ----- | -------- |
| R-1 | fixed | `visit_impl_item_fn` uses `self.open(&function.vis)`. With the old method rule restored (mutant M2), `only_a_private_part_of_the_group_is_home` fails: `said.rs: fn method` counts. |
| R-2 | fixed | `at_home` needs `file.parent() == folder` and a stem in `pillars::parts(main)`. With the old folder rule restored (mutant M1), the test fails: `mod.rs: fn in_mod`, `titles.rs: fn x` and `fn y` do not count. The group's own `mod.rs` is not exempt (its stem `mod` is not a part). |
| R-3 | fixed | The module doc of `said.rs` says why `image_said` stays in `mod.rs`. The graph backs the claim (see Scope). |
| R-4 | fixed | `nodes.rs:190` names `crate::core::agent::chat_input::composer`. |
| R-5 | fixed | The three lines are rewrapped. No added `.rs` line in the range is over 100 columns. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | low | `tests/governance/core_update/doors.rs:71`, `:181-182` | The docs of `of_in` and `Doors::open` still say "a module right under the module of the parent", which is the old rule. `home` now means a private part of the group. | COMP-11 | |
| R-2 | low | `tests/governance/core_update/doors.rs:362-366` (`only_a_private_part_of_the_group_is_home`) | The comment says "a method and a free function alike" and names `mod.rs` as a door. The `mod.rs` of the fixture has only a method (`in_mod`), so nothing tests a `pub(super)` free function in the group's own `mod.rs`. That free-function case is the one this commit makes stricter, because before it was home. | COMP-11 | |
| R-3 | low | `docs/zendo/chat-tools.md:58` | The path rewrite left this line at 107 columns. The other lines of the document wrap at 100. | - | |
| R-4 | low | `tests/governance/core_update.rs:551` | The parents of the door check are a hard-coded list, `["App", "Agent", "Docs", "Jobs", "ChatPane"]`. The pillar groups `Sound` and `CodeNav` and the parent `Leaving` are not in it. I probed: they have 0 doors today. Adding `Look` would also catch two other structs named `Look` (`rekey/view.rs`, `shared/disk.rs`), because `declares` and `visit_item_struct` match by name. This existed before this PR. | COMP-11 | |

### R-1: stale doc comments of the door check

Suggested fix: at `of_in`, write "in a private part of the group of the parent when `home`". At
`open`, write "a `pub(super)` function of a private part of the group of the parent stays inside
it".

### R-2: no `pub(super)` free function in the fixture's `mod.rs`

Suggested fix: add `pub(super) fn free_in_mod(a: &mut Agent) {}` to `agent/mod.rs` of the fixture,
and expect `mod.rs: fn free_in_mod`. That pins the case that the old folder rule exempted.

### R-3: one doc line over 100 columns

Suggested fix: wrap the `Tests:` line of `chat-tools.md` at 100 columns.

### R-4: the parent list of the door check is hard-coded

Suggested fix: no change in this PR. In step 3 (guard 1), take the parents from
`pillars::children()` plus `NOT_COMPONENTS`, and match a parent by its file, not by its name.

## Checks run

In an archive copy of `2bb2406f` (`/data0/tmp-s4/critic-363a2`, deleted afterwards), with
`CARGO_INCREMENTAL=0`:

- `cargo nextest run --test governance` on the door tests and
  `the_parents_open_no_door_into_their_children`: 9 passed.
- `parent_doors` with the baseline set to 0 lists exactly 3: `src/core/app/mod.rs: field agent`,
  `src/core/app/mod.rs: field keys` and `src/core/agent/mod.rs: fn board_mut`.
- Mutant M1 (old folder rule in `at_home`): `only_a_private_part_of_the_group_is_home` fails,
  left `[]`, right `[mod.rs: fn in_mod, titles.rs: fn x, titles.rs: fn y]`. Every other test
  passes, and the real tree stays at 3.
- Mutant M2 (old method rule, any visibility but private): the new test fails with the extra
  entry `said.rs: fn method`. The real tree stays at 3.
- The changed fixture (`mod loads;` in `docs.rs`) still checks the same three cases. A
  `pub(super)` function in a part (`save`) stays in, a `pub(crate)` function there (`b4d`) is a
  door, and a `pub(super)` function in the parent's own file (`out`) is a door. Without
  `mod loads;`, the new code would count `save`. So the fixture now also pins the parts rule.
- Probe: the door list with `Leaving`, `Look`, `Sound` and `CodeNav` added gives 0 doors for
  `Leaving`, `Sound` and `CodeNav`. For `Look`, it finds the name collision of R-4.
- `cargo nextest run --test governance` on
  `code_size|doc_limits|traceability|core_source|core_update|pillars|project_structure`: 86 passed.
- `cargo clippy --test governance -- -D warnings`: clean.
- `rustfmt --check --edition 2024` on `doors.rs`, `pillars.rs` and `said.rs`: clean.
- `.githooks/commit-msg` on the message of `2bb2406f`: passes. It has no AI attribution.
