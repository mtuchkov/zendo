---
status: "draft"
date: "2026-12-23"
scope: "refactor/tea-middle-way, the fixes of round 4: 6a7dece2 (against critic-mw-4.md); a skim of PR #427, refactor/editor-draws..6a7dece2"
reviewer: "critic-mw-5, a critic with a new context that did not write the change or its fixes"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: round 5 of the middle way (ADR 0048), the fixes of L-5 to L-9

The review checks that 6a7dece2 fixes L-5 to L-9 of critic-mw-4, that each new test fails without
its rule, and skims the whole PR #427 for what four rounds missed and for the agreement of the PR
description with the code. All five findings are fixed. Both new tests fail under their mutation.
Neither mutation changes the real graph: `tests/app-graph.md` is unchanged, so 141 and 261 are
right. `baseline-check.sh` against the base fails on exactly the four gates that the PR names. The
skim finds five low items: the `shared` exclusion is wider than the board record; the skill's
§4 no longer forbids a sibling's type; one module-doc line is broken in the middle; the ADR
Verification lost two words; and the PR description lags the code. Verdict: **ACCEPT**.

## Scope

Reviewed: `git show 6a7dece2`; `critic-mw-4.md`, with `critic-mw-1.md` to `critic-mw-3.md` for
context; the plan `this-is-a-side-tingly-frog.md`; `gh pr view 427`. In an archive of 6a7dece2
(`/data0/tmp-s4/critic-mw-5`, since deleted): `decisions.rs`, `decision_parts.rs`,
`public_fields.rs`, `decisions_tests.rs`, ADR 0048, the skill, AGENTS.md (Architecture),
`graph-baseline.toml`, and the shared types named `Cmd`, `Msg`, `Out` in `src/core/shared`. I read
the PR diff of the skill, ADR 0028 and `components.md`.

Not reviewed: the full suite, clippy and fmt (the caller runs its own check of the tree);
`baseline-check.sh` and `baseline_check.rs` beyond the run below (rounds 1 to 3 covered them).

### The findings of round 4

| Finding | State | Evidence |
| ------- | ----- | -------- |
| L-5 the skill's rule 2 | fixed | `SKILL.md:190-194` now says "wrapped in a result enum of the module, or as a message of any component given to an `update`". |
| L-6 a read of shared state names no component | fixed | ADR `:96-100` (Limitations), `SKILL.md:185-186`, `graph-baseline.toml:74-75` and the module doc `decisions.rs:28-29` all say that a `shared` struct is state of its holder for rule 1 and names no component for rule 2. |
| L-7 a wrapper as a forward | fixed | `decisions.rs:143` tests forwards with `message` only. The new case `w`/`R { Done(bool), Asked(Out) }` in `a_forward_gives_only_the_message` fails when the line reverts to `&gives`. With that mutation `tests/app-graph.md` stays the same, so no real item hid behind a wrapper forward, as round 4 found. |
| L-8 the board's `Msg` makes false wrappers | fixed (wider than suggested, see P-1) | `message` requires `owner(..).is_some()` (`decisions.rs:54`), so no `shared` type is a message, and `wrappers` follows. The new test `a_record_of_shared_named_like_a_message_is_no_message` fails when the clause goes. With that mutation `tests/app-graph.md` stays the same. `held` in `state` is not changed in effect: the board `Msg` has all fields public and no `&mut self` method, so it is still no state. |
| L-9 line width | fixed | No prose line of ADR 0048 exceeds 100 columns. Only the front matter (`:4`, `:6`) and two table rows (`:36-37`) are wider. The ADR has 996 words after the front matter. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| P-1 | low | `tests/governance/app_graph/decisions.rs:47-55`; ADR 0048 `:47-49`, `:81-86`; `src/core/shared/agent.rs:17`, `src/core/shared/lsp/client.rs:62`, `src/core/shared/find_grep.rs:106` | The fix for L-8 drops every type of `shared` from the messages. That includes the real commands `shared::agent::Cmd` and `shared::lsp::client::Cmd`, and the worker `find_grep::Out`, not only the board record. A function that gives one of them from another component's state is no decision now. The ADR's rule 2 and Consequences still say "a `Cmd`", and so does the skill. Only the baseline comment and the module doc state the exclusion. The doc comment "`shared` holds no decision" is a claim that nothing checks. No item changes today: the mutation leaves the graph the same, and these commands travel wrapped in a component's `Cmd`/`Out`. | ADR 0048 rule 2 | |
| P-2 | low | `.skills/tea-component/SKILL.md:52` | §4 now says "The component names no type of its parent or the root". The base said "of its parent, a sibling or the root". ADR 0048 (COMP-2 supersession), AGENTS.md and the gate `component_neighbors = 0` still forbid a sibling's type. The skill leaves the sibling out, which round 3's N-3 fixed only in the ADR and AGENTS.md. | ADR 0048 (COMP-2) | |
| P-3 | low | `tests/governance/app_graph/decisions.rs:31` | The module doc breaks a sentence at "; a", then starts the next line with "read moved into…". The line is 54 columns, left over from the L-4 edit of 09843282. | - | |
| P-4 | low | ADR 0048 `:104-106` | To save words, Verification now says "a decision through a query … counts" without "outside its owner", and "a view" for "a read for the view". As written, a decision that reads its own component's state through a query would count. The list also lost "an enum payload", which `public_fields_tests.rs` still tests. | - | |
| P-5 | low | PR #427 description | (a) It describes the key as counting a message that the function "builds and hands to an `update`". The code and the ADR count any message of a component that the body builds. (b) The limitations do not name the round 4 rules: a read of a `shared` struct names no component, and no type of `shared` is a message. (c) "the skill (§4, §10)": the PR also changes the rule section, §7 and §8. (d) The PR head is still 7cb1ad9b. The numbers 141 and 261 and the four gates match the code. | - | |

### P-1: the `shared` exclusion is wider than the board record

Suggested fix: name the exclusion in the ADR Limitations and in the skill's rule 2 ("a type of
`shared`, also `shared::agent::Cmd`, is no message; it counts once a component wraps it"), and
drop the claim "`shared` holds no decision". Or narrow the clause to what L-8 needed: skip a
`shared` struct in `message`, or skip `shared` enums in `wrappers`, and keep the `shared`
command enums as messages. Then check that 261 holds.

### P-2: the skill forgets the sibling

Suggested fix: write "names no type of its parent, a sibling or the root" in `SKILL.md:52`.

### P-3: the broken doc line

Suggested fix: rewrap `decisions.rs:26-33` at 100 columns.

### P-4: the ADR Verification

Suggested fix: write "a decision outside its owner through a query, …" and "a read for the view".
Trim elsewhere if the 1,000 words need it.

### P-5: the PR description

Suggested fix: write "or builds a message of any component (also to hand it to an `update`)". Add
the `shared` limitation to the limitations line. Write "the rule section, §4, §7, §8 and §10" for
the skill. Push 6a7dece2 (and the handoff commit) before the next check of CI.

## Checks run

In `/data0/tmp-s4/critic-mw-5` (archive of 6a7dece2, `CARGO_TARGET_DIR` of its own,
`CARGO_INCREMENTAL=0`), since deleted:

- `cargo test --test governance -- app_graph`: 143 passed, also
  `the_numbers_of_the_graph_of_the_app_only_go_down`.
- Mutation A, `forwards(f, &gives)` at `decisions.rs:143`, with `ZENDO_UPDATE_GRAPH=1`:
  `a_forward_gives_only_the_message` fails at `decisions_tests.rs:157`, and no other test fails.
  `tests/app-graph.md` is unchanged.
- Mutation B, `typed && named` at `decisions.rs:54`, with `ZENDO_UPDATE_GRAPH=1`:
  `a_record_of_shared_named_like_a_message_is_no_message` fails at `decisions_tests.rs:197`, and
  the other decision and public-field tests pass. `tests/app-graph.md` is unchanged.
- In the worktree (read-only git), `.githooks/baseline-check.sh --base refactor/editor-draws` fails
  on exactly `numbers.graph_public_model_fields`, `numbers.graph_decisions_outside_owner`,
  `information.tea_edges_past_the_parent` and `information.graph_foreign_reads`.
  All other baselines pass.
- `git diff --stat 6a7dece2 HEAD` outside `.agents`: empty (95dd2b8d adds only the handoff).

Version: no commit of the PR raises `Cargo.toml`. Rounds 2 to 4 noted this as the practice of the
stack, and I do not repeat it as a finding.

## Verdict

ACCEPT. L-5 to L-9 are fixed. Each new test fails without its rule, and the real graph and the
numbers 141 and 261 do not move. P-1 to P-5 are low.
