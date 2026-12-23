---
status: "draft"
date: "2026-12-23"
scope: "81793225 on refactor/pillars-codenav (fixes of round 1), and the range refactor/pillars-media..81793225 with the handoff commit 48eba74d, #363 step 2"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 2 of the move of the Code navigation pillar (#363 step 2)

The review covers commit `81793225`, which fixes R-1 to R-3 of round 1
(`critic-363-codenav-1.md`), and a new look at the range `refactor/pillars-media..81793225` (the move
`fce16688`, the fix, and the handoff commit `48eba74d`). The three fixes are correct, and each new
test fails without its rule. The range has one defect that round 1 missed: since `fce16688`, a path
into a group that two modules under it answer, both in child components, gives no type in place of
the failure "names a type in more than one module". Before the move the same case failed.
Verdict: **REJECT**. The fix is one line, and I checked it (R2-1).

## Round 1 fixes

| ID  | Round 1 finding | Fix in 81793225 | Result |
| --- | --------------- | --------------- | ------ |
| R-1 | The doc of `neighbors` lists `codenav` | `codenav` removed from the parenthesis (`core_source.rs:810`) | fixed |
| R-2 | The filter `mine` drops the one candidate (a type that a group gives on from its child, a path into `core`) | `match (own.is_empty(), under.len())`: the filter applies only for `2..` candidates. The doc comment states the rule. New test `the_one_type_under_a_path_is_its_type` | fixed |
| R-3 | The unit test reads the real `src/core` | `ticket_parts_in` and `component_of` take the map. `pillars::component_in` takes the map, and `component_in_core` delegates to it. The two pillar tests use the synthetic pillar `p` from `a_pillar()` | fixed (R2-2 is a low leftover) |

## Scope

Reviewed:

- `git show 81793225`: `core_source.rs` (doc only), `core_update.rs` (`ticket_parts`,
  `ticket_parts_in`, `component_of`, two tests), `pillars.rs` (`component_in`). `component_in` has
  the same match as the old `component_in_core`, with the closure in place of `is_child`.
  `component_in_core` gives the same result as before through `children()`.
- The callers of `ticket_parts`: `parts_of` (used by `parts_without_a_ticket`) and
  `a_path_of_the_core_names_the_type_of_its_own_module` still pass the real map through
  `pillars::children()`. Each answer of the runtime still goes through `parts_without_a_ticket`,
  and that is compared with `NAMED` by equality, so the check that every answer of the runtime
  needs a ticket or a reason is unchanged.
- `git diff refactor/pillars-media fce16688 -- tests/governance/core_update.rs`. Before the move,
  `if own.is_empty() { under } else { own }` made any two candidates under a path fail. This
  showed R2-1.
- The rest of the range: the handoff updates in `fce16688` and `48eba74d` (two review copies under
  `.agents/handoffs/fix-graph-parent-reads/`). The rename list of `fce16688` matches round 1. I did
  not repeat the graph and stale-path checks of round 1.
- Commit messages: `.githooks/commit-msg` accepts `fce16688`, `81793225` and `48eba74d`. None of
  them bumps the version, and ADR 0041 (`787744bc ci!: drop the version bump of each commit`)
  allows that.
- Sizes: `core_update.rs` has 1,329 lines, and the governance tests are exempt as test files. The
  governance suite passes, so `code_size` passes.

Not reviewed: clippy, the full nextest suite, `cargo test --doc` and fmt. The caller runs them on
the same tree. I built only the `governance` test target.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R2-1 | medium | `tests/governance/core_update.rs:980` (from `fce16688`) | With no type in its own module and two or more candidates under the path, none of them of the component of the path (`core::p::Shown` in `core::p::nav` and `core::p::lsp`), the filter leaves none: `ticket_parts` returns `None` and does not fail. Before the move this case failed with "more than one module", and the doc comment (`:949`) still says "Two candidates fail: the check does not guess". | TICKET-1 | |
| R2-2 | low | `tests/governance/core_update.rs:1122`, `:1147` | `a_path_names_its_own_module_before_a_module_under_it` and `a_path_that_two_modules_under_it_answer_fails` still call `ticket_parts` with `core::codenav::...` paths, so they read `src/core` through `pillars::children()`. Their result does not depend on the layout, because all their candidates are in one component either way. The commit's Result line ("its tests do not depend on the folders of the core") claims a little more than holds. | - | |
| R2-3 | low | `tests/governance/pillars.rs:52` | The closure `is_child` in `component_in` shadows the public function `pillars::is_child`, which takes other arguments and reads `children()`. A reader can mistake one for the other. | - | |

### R2-1: a path that only children answer gives no type

In a scratch copy I added this test to the tree of `81793225`:

```rust
#[test]
#[should_panic(expected = "more than one module")]
fn probe_two_children_answer_a_path_into_the_group() {
    let types = [
        defined("core::p::nav", "Shown", true),
        defined("core::p::lsp", "Shown", false),
    ];
    let _ = ticket_parts_in(&types, "core::p::Shown", &a_pillar());
}
```

Result: `test did not panic as expected`. A group can give on `nav::Shown` with `pub use` while `lsp`
also defines a `Shown`. The check then drops the type. When the variant has another field type with
its own parts, the parts of the dropped type that hold no ticket disappear from
`parts_without_a_ticket`, so `NAMED` does not need them and the check passes in silence.

Suggested fix: keep `under` when the filter leaves nothing, so that the assert fails as ambiguous:

```rust
(true, 2..) => {
    let of_mine: Vec<&Defined> = under.iter().copied().filter(mine).collect();
    if of_mine.is_empty() { under } else { of_mine }
}
```

Also add the probe above as a test (TICKET-1). I checked this fix in the scratch copy: the probe
panics, and `cargo test --test governance -- core_update` gives 30 passed and 0 failed.

### R2-2: two old tests still read the tree

Suggested fix: change the two tests to `ticket_parts_in(..., &a_pillar())` with `core::p::nav::...`
paths, or keep them as they are and narrow the commit's claim. No behavior changes.

### R2-3: the closure shadows `is_child`

Suggested fix: rename the closure, for example to `declares`, or write the condition inline in the
match guard.

## Checks run

In a scratch copy (`git archive 81793225`, its own `CARGO_TARGET_DIR`, `CARGO_INCREMENTAL=0`):

- `cargo test --test governance`: 481 passed, 0 failed.
- Mutant "always filter" (`(true, _) => under.into_iter().filter(mine).collect()`):
  `the_one_type_under_a_path_is_its_type` fails at `:1188` (`core::p::Shown`). With that assert
  disabled, the test fails at `:1189` (`core::Why`). So both assertions catch the mutant.
- Mutant "never filter" (the `2..` arm and `mine` removed): 3 failures at `:986` ("more than one
  module"): `a_path_into_a_pillar_names_a_type_of_its_group`,
  `a_ticket_inside_the_type_of_a_field_counts`, `each_answer_of_the_runtime_has_a_ticket_or_a_reason`.
- `a_path_that_two_modules_under_it_answer_fails` still panics on the fix tree (both candidates are
  in `nav`). The ambiguity check holds where the candidates share the component of the path. It
  does not hold where they are all in other components (R2-1).
- The probe of R2-1 and its suggested fix, as described above.
