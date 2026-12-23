---
status: "draft"
date: "2026-12-23"
scope: "commits 318b8779 and 1ac2fdb2 (and the patch commit a1a7612a) on refactor/pillars-guards (PR #435; #363 step 3), and the outcome of every finding of rounds 1 to 5"
reviewer: "wrap-up critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: wrap-up of the guards of the pillars, rounds 1 to 5

This review checks that each finding of the five critic rounds of the guards of the pillars has an
outcome, that 1ac2fdb2 (the core calls no function of `docs`) changes no behaviour, and that the
description of PR #435 matches the code. Every finding of rounds 1 to 5 is fixed, resolved by a
recorded decision, or (G-3) deferred to the user with a committed patch. 1ac2fdb2 changes no
behaviour: `blend` is the text of `docs::delta::mix`, the recap prompt gets the same diff from the
same call, and the moved assertion checks the same string. One low finding (the handoff) and one
PR-description gap remain; neither blocks. **Verdict: ACCEPT.**

## Scope

Reviewed: `git show 318b8779 1ac2fdb2 a1a7612a`; the five round reports
`.agents/handoffs/fix-graph-parent-reads/critic-363-guards-{1..5}.md`; the report
`/tmp/s4-impl-363-guards-b.md`; `src/docs/delta.rs` (`rgb`, `mix`), `src/core/shared/theme.rs`
(`mix`, `blend`), `src/docs/disk.rs` (`recap_input`), `src/core/app/work_recap.rs`
(`recap_prompt`), each `RecapInput` literal of `src`, `tests/chat/chat_flows.rs`,
`chips_tests.rs`, `tests/governance/core_update.rs` (`a_child_has_the_files_that_it_includes`);
the diff of the baselines against `refactor/pillars-platform`; the handoff
`.agents/handoffs/fix-graph-parent-reads.md`; `gh pr view 435`.

Not reviewed: the design of the keys and of the group rule (rounds 1 to 5 did); the G-3 and the
door-parents patches as code (they wait for the user).

## Findings of rounds 1 to 5

| Round | ID | Severity | Outcome | Evidence |
| ----- | -- | -------- | ------- | -------- |
| 1 | R-1 | medium | fixed | round 2: `loose_parts` gated, LCOM4 information; spec gap became N-1 |
| 1 | R-2 | medium | fixed | round 2: failure texts advise no group |
| 1 | R-3 | medium | fixed | round 2: one "New" item for one loose part |
| 1 | R-4 | low | fixed | round 2: no goal of 1 promised |
| 1 | R-5 | low | fixed | round 2: fixtures kill M2, M3, M5, M8 |
| 1 | R-6 | low | no change needed | round 2: 41 → 42 accepted as honest by decision, cause in the commit |
| 1 | R-7 | low | fixed | round 2: calls counted, 135 → 151 |
| 1 | R-8 | low | fixed | round 2: `groups` starts from `folders` |
| 1 | R-9 | low | fixed | round 2: root definition names `core` |
| 1 | R-10 | low | fixed | round 2: `exit_words` in the milestone |
| 1 | R-11 | low | fixed as a gate | round 2: the end stays a gate for the user, named in the PR |
| 2 | N-1 | medium | fixed | round 3: open point and acceptance-test line |
| 2 | N-2 | low | fixed | round 3: mutants killed |
| 2 | N-3 | low | fixed | round 3: mutants killed |
| 2 | N-4 | low | fixed | round 3: dead `leaving` names gone |
| 2 | N-5 | low | fixed | round 3: the gap is documented |
| 3 | T-1 | low | fixed | round 4: both mutants fail (9d9d1cf5) |
| 3 | T-2 | low | fixed | round 4: heading names `tests/governance` |
| 3 | T-3 | low | fixed | the PR body now says PILLAR-7 counts the loose parts and lists the acceptance-test line |
| 3 | T-4 | low | no change needed | interim state, covered by the open point that waits for the user |
| 4 | F-1 | high | fixed | round 5: composer owns its model; `model_changers` 1 is real |
| 4 | F-2 | medium | fixed | code in 69d426fd; its test in 318b8779 (G-2) |
| 4 | F-3 | medium | fixed | round 5: both mutants fail |
| 4 | F-4 | low | fixed | round 5: `component_neighbors` 8 |
| 4 | F-5 | low | fixed | round 5 |
| 4 | F-6 | low | fixed | round 5 |
| 5 | G-1 | high | fixed | 318b8779: no `pub use composer::window`; `git grep chat_input::window` finds nothing; `graph_core_cross_edges = 639` |
| 5 | G-2 | medium | fixed | 318b8779: `a_child_has_the_files_that_it_includes` checks `included` on a small source (`part.rs`, `deep.rs`, not `c_tests.rs`) and the files of `composer`; the report records the mutant "`included` returns nothing" failing it |
| 5 | G-3 | medium | deferred to the user | the fix waits as `.agents/handoffs/fix-graph-parent-reads/363-reexported-module.patch` (committed in a1a7612a); the rises it needs were refused by the permission system; the CORE-1 and CORE-3 gaps that it showed are fixed code-first in 1ac2fdb2, so with the patch `graph_core_to_io` and `tea_tests_past_update` stay 0 |
| 5 | G-4 | low | fixed | report section "G-4, the true cause of each number of round 4"; 318b8779 "Result" gives 630 → 639 as the true value |

The door-parents patch (`parent_doors` 3 → 66), which no round reported as a finding, also waits
for the user as `363-door-parents.patch` (a1a7612a).

## 1ac2fdb2: no behaviour change

- **`blend` equals `docs::delta::mix` for every colour.** `docs::delta::mix` is
  `rgb(a), rgb(b)` with `rgb` = RGB channels as `f32`, any other colour `(0, 0, 0)`, then
  `(x + (y - x) * t).round().clamp(0.0, 255.0) as u8` per channel. `blend` is the same text,
  with `f32::from(r)` in place of `r as f32`, which is the same value for a `u8`. No clamping of
  `t` in either. The four call sites pass the same arguments as before (`chip_view` `CHIP_DIM`,
  `find` 0.42, `paint` 0.10, `thread` 0.42). The unit test values check out:
  (0,100,200)↔(255,0,100) at 0.5 is (128, 50, 150); `Reset`↔(255,0,100) at 0.4 is (102, 0, 40).
- **The recap prompt is the same text.** Before: `input.head.as_deref().map(|h|
  delta::unified(h, &input.text, &input.rel)).unwrap_or_default()` in the core. Now `docs::disk::
  recap_input` computes `head.as_deref().map(|h| delta::unified(h, &text, &rel))
  .unwrap_or_default()` from the same `head`, `text` and `rel` that it puts into the same
  `RecapInput`, and nothing between the runtime and `start_recap` changes these fields. The only
  other builders of `RecapInput` are unit tests with `..Default::default()`, which had no `head`,
  so they gave an empty diff before too.
- **CORE-1 holds.** `diff` is built in `docs::disk`, which the runtime calls
  (`runtime/docs/perform_docs.rs:170`); the core only reads a `String`. `core::ui/mod.rs` and
  `core::app::work` no longer `use crate::docs::delta`.
- **The moved test checks the same thing.** The integration test asserted
  `chip_ranges(text).is_empty()` for the text that the line above pins as `"a \\⟦b\\⟧"`; the unit
  test asserts `chip_ranges("a \\⟦b\\⟧").is_empty()`, the same function
  (`core::shared::chip_text::chip_ranges`, through the imports of `chips`) on the same string. The
  integration test keeps the query-level check `common::input::chips(&a).is_empty()`.
- **The duplicated colour function is acceptable.** `docs::delta::mix` now has no caller in `src`;
  it stays only so that `tests/chat/chip_view.rs` and `tests/code_nav/code_search.rs` take their
  expected colours outside the core (a call of `blend` would count in `tea_tests_past_update`).
  One function would need `docs::delta::mix` to call `blend` (a new docs → core edge) or the tests
  to call the core; both raise a gated number for six lines of pure code. A drift between the twins
  shows: the two integration tests compare what the views draw with `blend` against `mix`, and the
  doc comment of `mix` names its twin. No change needed.

## New findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| W-1 | low | `.agents/handoffs/fix-graph-parent-reads.md` | The handoff does not name the two patches that wait for the user (`363-reexported-module.patch`, `363-door-parents.patch`), the rises that each needs, nor the state of step 3 (part A done, part B group rule done, interface test not started). Its last commit is from step 2. | AGENTS.md Handoffs | |
| W-2 | low | PR #435 description | The description covers part A only, and GitHub still has head 063cf07d (round 2): the commits from 9d9d1cf5 on are not pushed. See W-2 below. | - | |

### W-1: the handoff does not name the waiting patches

Suggested fix: add to "Remaining of the epic", #363 step 3: the two patches, the rises that each
needs (G-3: `graph_cross_edges` 1054 → 1093, `graph_core_cross_edges` 639 → 644,
`graph_top_cycle_cut` 32 → 33; door parents: `parent_doors` 3 → 66), and that the interface test
`a_pillar_shows_only_its_interface` is not started.

### W-2: what the PR description must add

- **What changes, part B:**
  - the group rule of a pillar, the same in both layouts (a visibly declared module that defines a
    model is a child component; one re-exported group model allowed, and only with no model in the
    main file), with its tests; eight new components (`composer`, `tools`, `comments`, `hover`,
    `occ`, `peek`, `sessions`, `whose`);
  - the checker defect fixed on the way: a visibility `pub(in …)` named a neighbour;
  - the composer owns its messages, edits and window (`composer_msg.rs`, `composer_edit.rs`,
    `window.rs` are its modules; its mutators are `pub(in …::composer)`); the users name
    `chat_input::composer::window`;
  - the MODEL-3 check follows `#[path]` files (`included`);
  - the defect fix 1ac2fdb2 (CORE-1, CORE-3): the core called `docs::delta::mix` and
    `docs::delta::unified`; `core::shared::theme::blend`, `RecapInput.diff`, the chip check of
    `chat_flows.rs` through the query; no behaviour change;
  - the round 3 test fix 9d9d1cf5 (the news of the library).
- **Gates, updated:** `graph_root_fan_out` is 45 now, not 42 (the root names composer, tools and
  whose); `governance_exceptions` 88 > 85, not 87; new gates `graph_core_cross_edges` 639 (base
  597), `graph_decisions_outside_owner` 263 (261), `tea_components_without_shape` 26 (18),
  `tea_components_without_alone_test` 5 (3), `component_neighbors` 8 (0) with its `[numbers]` item
  `issue = 363` (the same end as `graph_platform_to_pillar`, so baseline-check refuses one of the
  two as written). Downs: `graph_public_model_fields` 141 → 139, `tea_edges_through_the_root`
  62 → 60. The decision "a child component defines a model", auto-approved for the final review.
- **Waiting for the user:** the G-3 patch and the door-parents patch, with their rises (as in W-1).
- **Not started:** the acceptance test `a_pillar_shows_only_its_interface` (PILLAR-4, PILLAR-17).
- **Checks:** the head and its full check, once the branch is pushed.

## Checks run

- `.githooks/commit-msg` on the messages of 318b8779, 1ac2fdb2 and a1a7612a: pass. Author is the
  user; no AI attribution.
- In an archive of 1ac2fdb2 (`/data0/tmp-s4/critic-363gw`, own target), `cargo nextest run` of
  the whole `governance` binary: 561 passed (528 governance tests and the lib tests the filter
  matched). Then the lib tests of `core::shared::theme` (with
  `blend_mixes_rgb_and_takes_a_colour_with_no_rgb_as_black`), `chips_are_found_by_their_marks`,
  `the_input_of_a_recap_is_of_the_first_file_that_needs_one` and the `chat` test
  `marks_in_a_pasted_or_added_text_are_escaped`: 12 passed.
- Mutant `diff: String::new()` in `docs::disk::recap_input`: the whole lib passes (3562; the one
  failure is `this_checkout_is_the_zendo_repo`, from the archive with no `.git`);
  `recaps_on_request_and_when_idle` fails at `work.rs:177`. Restored (`cmp` with the commit); the
  test passes again.
- The G-3 patch (`363-reexported-module.patch` of a1a7612a) applied on the archive: its new test
  passes; the graph test reports only `graph_cross_edges` 1054 → 1093, `graph_core_cross_edges`
  639 → 644, `graph_top_cycle_cut` 32 → 33. `graph_core_to_io` and `tea_tests_past_update` stay
  0, as the report says.
- The archive and the scratch files are deleted.
- `git grep` for `chat_input::window`, `delta::mix`, `RecapInput {`: as stated above.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| G-1 | 318b8779 | wrap-up critic, new context | accepted | no module re-export left; 639 is the value round 5 measured |
| G-2 | 318b8779 | wrap-up critic, new context | accepted | the test pins `included` and the files of `composer` |
| G-4 | `/tmp/s4-impl-363-guards-b.md`, 318b8779 | wrap-up critic, new context | accepted | causes match round 5 |
| G-3 | patch, deferred | wrap-up critic, new context | accepted as deferred | the CORE-1/CORE-3 gaps it exposed are fixed in code, so the patch needs only the three cross-key rises |
