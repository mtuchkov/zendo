# Critic review 2 of issue #301 step 0 (key `tea_edges_through_the_root`)

Reviewed: commit `fc3097fe` on `refactor/root-edges-key` in `.worktrees/4`, against
`critic-301k-1.md` (review of `17029008`) and the notes of the implementer (89 items). Read-only:
no build, no test run.

## Verdict

**Changes needed.** F1–F7 and F9 are fixed, and `tea_past.rs` is a clean move. Of the 23 new
items, 16 are real routes: the 11 key_seq pairs and the 5 picker pairs. 7 items do not fit the
definition of #301. `docs → pointer` is a false positive of the condition rule (N1). The 6 agent
pairs come from the tail of `step`, which runs after every message (N2). Both have small fixes,
each with a fixture test. The rule "an `update` that gives nothing decides nothing" is sound and
tested.

## Findings of review 1

| # | Fixed | Check |
| - | ----- | ----- |
| F1 | yes | `visit_expr_match` calls `decide` on the scrutinee. `outs` takes each enum that an `update` of the component gives, using the return type (`Paths` over `sig.output`). `Seq` is an out-message now. `let used = ..` is listed in the module doc and in SKILL §11. Tests: `a_match_on_the_value_of_an_update_is_a_route`, `the_out_message_of_a_child_is_what_its_update_gives`, `deeper` (helper through a helper). |
| F2 | yes | Only the arms on root `Msg` variants are set apart (`Named.root` in `branch`). `the_arms_on_the_message_of_the_root_are_not_followed` checks that `d` before the `match` still counts. §11 lists the root `Msg` that carries no message of B. Side effect: N2. |
| F3 | yes | Each rule has a test with its COMP-8/#301 comment: the rule on another child's arm, `self`/`app` only, root `Msg` arms, first place across two files (`app.rs` < `app/other.rs`, line 3 < 6, so the test tells "file first" from "line first"), the unit `update`, two holders. |
| F4 | yes | Listed under "Known limits" and in §11. `fields` now makes no entry for a field that holds no model. The behavior is the same, because `method` resolves only a path receiver. |
| F5 | yes | Listed in the module doc and in §11. |
| F6 | yes | `tea::parents` gives exactly one parent, or the root for two holders at one depth. The module doc says so, `a_component_held_by_two_at_one_depth_counts_as_a_child_of_the_root` tests it, and `ups` follows the chain with `successors`. |
| F7 | yes | `of_the_root` is defined once (`tea_root_known.rs`) and `Known::function` uses it. The first place uses `and_modify(..).or_insert(..)`. Files: `tea.rs` 259, `tea_root.rs` 282, `tea_root_scan.rs` 236, `tea_root_known.rs` 88, `tea_past.rs` 134 lines. The SKILL line is rewrapped. One nested loop is left (N5). |
| F8 | n/a | Still open for the PR: its body needs `Exception approved: numbers.tea_edges_through_the_root`, and it must not close #301. |
| F9 | yes | The commit body names the `session::echo` rows from `8dd7639e`. |

`tea_past.rs`: the code removed from `tea.rs` and `tea_past.rs` differ only in the module doc, the
`use` lines and `pub fn past_the_parent`. The call stays in the same place in `keys`, and
`graph-baseline.toml` changes only the root key. `tea_edges_past_the_parent` is unchanged.

## The 23 new items

| Items | Route | Real? |
| ----- | ----- | ----- |
| key_seq → agent, docs, lsp, nav, pointer, status (`input.rs:175`) | `Seq::Act(Pane::Code, name)` → `code_nav::run` | yes |
| key_seq → codex_trust, help, link_open, picker, version (`input.rs:176`) | `Seq::Act(_, name)` → `dispatch` → `key_panel`/`key_read`/… | yes |
| picker → agent, docs, help, music, status (`input.rs:143`) | `theme_key` → `react` → `app.picker.update` (`Vec<Out>`); `Route::Passed` → `global_key`/`quit`. The arms of `react` on `picker::Out` call `fonts_msg`, are set apart and add no fonts pair. | yes |
| docs → pointer (`mouse.rs:216`) | `click_task` → `write_doc` → `docs_msg` → `app.docs.update` | **no** (N1) |
| agent → copies, lsp, nav, side, syntax_ask, tips (`events.rs:112`) | `Dropped` → `chat::dropped` → `play_held` → `update_into` → the tail of `step` and `finish` | **not in the sense of #301** (N2) |

Key fall-through is consistent with #301. `Seq::Act` is not a fall-through: it carries the action
that key_seq resolved, and the root routes it to the pane. `Route::Passed` comes from the picker's
out-message `Out::Pass`, and the root gives the key to the global actions because of it. That is
"the root routes an out-message of one leaf to another". Note for the #301 plan: no group can
absorb picker → globals or key_seq → panes. Only a design change lowers them, for example asking
the keymap before the picker.

## Unit `update` rule

Sound. A unit `update` cannot give the condition a value. The rule is consistent with the
existing rule "a query counts not". It is tested by the `unit` case of
`the_value_of_an_update_that_decides_a_message_is_an_edge`, which fails without the rule. It is
not a loophole of its own. It does make one hidden form possible that §11 does not name (N4).

## New findings

| # | Location | Severity | Problem | Fix |
| - | -------- | -------- | ------- | --- |
| N1 | `tea_root.rs` `reach` (updates), `ends`; `tea_root_scan.rs` `decide` | medium | The condition rule follows helpers transitively through any helper, also one that gives nothing. So an `update` that a unit helper calls on the way counts as deciding the branch. `docs → pointer`: the bool of `click_task` comes from queries of `docs` (`writer().mode()`, `reader()`, `editor()`). `write_doc` and `docs_msg` return `()`, so the value of `app.docs.update` cannot reach the condition. This is the same false positive as the status pairs that the unit rule cut, one level higher. | Propagate `updates` in `reach` only through callees that give a value: record in `Touch` or `Known` whether each function returns non-unit. Add a fixture test: a `-> bool` helper calls a unit helper, which calls the valued `update` of `a`; expect no edge. Expected key: 88. Name the `&mut` out-parameter as a known limit. |
| N2 | `tea_root.rs` `scan`/`reach` via `step::update_into` (`step.rs:30-90`) | medium | Following `update_into` adds the tail of `step` and `finish`: `side::Msg::Follow`, `after_step`, `wake::after`, `clip_out`, `lsp::follow`, and others. That tail runs after every message, also after the message that carried `AgentOut::Dropped`. B does not get it *because of* A's out-message. No group under the root can lower these 6 pairs. | Set apart a call that enters the update of the root again with a root `Msg` (`update_into`; `play_held` re-dispatches held root messages). Treat it like the arms on root `Msg` variants, and test it with a fixture. Expected key: 83 with N1. If the pairs stay, state in the baseline comment and in the plan of #301 that they come from the replay of held input. |
| N3 | `tea_root_scan.rs` `visit_expr_if` | low | Only a condition that is exactly `Expr::Let` is an arm. A let-chain (`if let Out::X = o && c {..}`, which syn parses as a `Binary` around the `Let`) and `while let` on an out-message are not seen. The code uses let-chains (`input.rs:186`). None is on an out-message today, so this is a hidden form. | Treat each `Expr::Let` in a `&&` chain as a branch over the then-block, or list let-chains and `while let` in the module doc and in §11. |
| N4 | `.skills/tea-component/SKILL.md` §11 | low | With the unit rule, changing `update -> Out` to `update()` plus a query that the root reads right after (`app.b.update(m); if app.b.took() {..}`) lowers the key with no change of the design. | Add the form to §11 as a hidden route that a critic rejects. |
| N5 | `tea_root.rs` `outs` | low | `for source` → `walk` → `for (..) in functions(..)` → `if` is a nested loop (AGENTS.md: prefer iterators). | Use `functions(..).into_iter().filter(..).for_each(..)`, as `scan` does. |
