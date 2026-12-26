# Critic review: R1 plan, revision 2 (`/data0/tmp-s4/s6/r1-plan.md`), round 2

Reviewed in the clone `/data0/tmp-s4/s6/crit-r1plan2` at `232afa14`. One probe was built (target
`/data0/tmp-s4/s6/crit-r1plan2-target`, now deleted). It was reverted with `git checkout HEAD -- <path>`,
and the clone is clean. Probe log: `/data0/tmp-s4/s6/crit-r1plan2-door.log`.

## Verdict: revise

Most answers to round 1 hold: F1-F4, F6-F8, F11, F13-F18 and G1. The counts are true. No step raises a
number, and no step adds a door, a `testing` hook, a `cfg(test)` re-export or an exception. The kept syntax
checks are honest: they are existing checks, at 0 today except `model_cells`, which 11.1 takes to 0 by real
fixes. 12a/12b is the right split.

The new door decision (3.1, D-R1-4) fails the test of the brief. Three things are wrong with it:

- The correction is not needed for the 20 library members. A 4-line real narrowing takes `parent_doors`
  24 → 4 with the check unchanged. I measured it.
- As worded, it reverses two reviewed fixtures of #363.
- The door check lives only until 12a.3. So the only lasting effect of changing it is that the key leaves
  without a line from the user.

The other findings below are smaller. One of them (1.5) is a commit that cannot pass the full check as
written.

## The door decision, judged

| Question | Finding |
| -- | -- |
| Are the 20 library helpers doors by the rule's own definition? | No. `Doors::open` says that a `pub(super)` method "of a private part of the group of the parent stays inside it". The 20 are `pub(super)` methods of `Library` in `library/{disk,ops,new,field}.rs`. They count only because `library.rs` declares those four modules `pub(in crate::core::docs)`. Nothing outside `library` names a path through them: a grep finds no `library::{disk,ops,new,field}` path in `crates/`, `src/` or `tests/`. `new.rs` and `field.rs` have no item wider than `pub(super)`. `disk.rs` and `ops.rs` have only `pub` methods on `Library`, whose reach does not depend on the module, plus `Folders`/`complete_folder`, used only by `library.rs` |
| Measured honest fix | `mod disk; mod field; mod new; mod ops;` in `crates/zendo-core/src/core/docs/navigation/library.rs`. `cargo build -p zendo-core` passes. `the_parents_open_no_door_into_their_children` then lists **4**: `geometry_notes.rs` `reserve`, `annotate`, `comment`, and `App.keys`. This is S6 narrowing, with no change to the check. I did not build the tests or the full check |
| What D-R1-4 changes beyond the 20 | It says "`pub(super)` from a file under [the parent's component]". That covers the files of **child components** too. The reviewed fixture `only_a_private_part_of_the_group_is_home` (#363 R-1/R-2, commits `2bb2406f`, `20fc2497`) asserts that `titles.rs` `pub(super) fn x(a: &mut super::Agent)` and `impl super::Agent { pub(super) fn y(&mut self) }` are doors. Under D-R1-4 they are not. For a pillar group no other check catches them, because `neighbors()` treats groups as non-components. `a_type_of_the_same_name_in_a_sibling_is_no_door` (review F-1) also expects `pub(super) fn moved` in a `pub(crate) mod ops` to be a door. The plan names neither test change |
| The 3 editor members | `Document` is a "parent" only because it holds base `text::markdown::kept::Kept`, which has `pub fn update(&mut self, src, width, limit)`. `parent_models` takes every type with an `update` as a model. `Kept` has no `Msg` and no view, and lives in base: it is no component (COMP-1). The false positive is in the parent detection, not in the visibility rule. Visibility is the wrong argument for these 3 |

## Findings

| ID | Section | Severity | What | Fix |
| -- | -- | -- | -- | -- |
| D1 | 3.1, D-R1-4, §8 F9, §10.4 | High | The door correction lowers 23 by changing a reviewed check. It reverses R-1/R-2 of #363 for child-component files, and no other check covers that case for pillar groups. The probe shows it is not needed for the 20. Because `core_update` is removed in 12a.3, the change only serves to let `parent_doors` leave without a user line | 3.1: make `disk`, `field`, `new`, `ops` private modules of `library` (measured 24 → 4). Test first: the door test at 4 fails before the change. Regenerate the graph and lower the baseline. Leave `doors.rs` and its fixtures unchanged. Drop D-R1-4 and its Peek fallback |
| D2 | 3.1, §8 F10, D-R1-5 | Medium | The 3 `geometry_notes.rs` members are covered by an argument that is not the real one ("only the component editor sees them") | Pick one, test first, with both sides planted. (a) `parent_models` takes no model outside the components of `crate::core` of zendo-core (base `text`, `core::shared`) as a child. A base type with `fn update` held by a core model is no parent edge; a core model that holds a core model still is. `parent_models` is used only by the door check (`core_update.rs:755`, `app_graph.rs:629`), so no other key moves. Or (b) the rev-1 rename `Kept::update` → `remake`, with the F10 argument (no `Msg`, called while the view is prepared) |
| D3 | 1.5 | Medium | "Any `include!`, `include_str!`, `include_bytes!` [in base or the core] fail" breaks the build check. There are 7 production uses: `zendo-base/src/keys/mod.rs:45,51` (keymaps), `text/syntaxes.rs:42`, and the prompts in `agent/background_work/meta.rs:7`, `app/mod.rs:251`, `app/spec.rs:10`, `machine/syntax_ask.rs:15`. Test uses are in `app/msg_tests.rs:74-75`. Follow-up (c) is about Rust code, with doc comments, that the check does not read. `include_str!`/`include_bytes!` carry no tokens | Refuse only `include!` and a `#[path]` that leaves `src`. Plant each of those. State in ADR 0049 that `include_str!`/`include_bytes!` carry data, not code |
| D4 | Part 6, §3 D-R1-2, §8 F5 | Medium | The F5 test ("an item that builds a pillar message from that pillar's facts moves into the pillar") was applied to docs only. Example: `toggle_chat` (`app/chat.rs:142`) reads `agent.chat_shown()` and then sends the agent `view_hide`/`view_unpin` or opens the panel. Reading the copy instead clears the key, but the agent decision stays in the root. `attach_tree_file`, `selection::add_to_chat` and `cli::forks::fork_slot` look alike | Apply the one-pillar test to all 37 routing items, both pillars, and list each item with its verdict. Items like `toggle_chat` become a pillar message (`agent::Msg::Toggle`). The root keeps only its own focus, from `Shown`. Recount the 29 |
| D5 | 2 "Two pillars", Part 10 | Low | Part 10 names functions whose items Part 6 already clears. `paste_in`, `mouse_in`, `wheel`, `open_find_with` and the agent/docs items of `track_recent` read only routing facts, and they are absent from the planner's own `r1plan-left.txt`. So the counts per part double-count, and some other items are not counted where the plan says | Write a per-part item list (a file beside the plan), so that each part's critic can check its count. Count Part 10 from it |
| D6 | Dependencies of 12a/12b on reaching 0 | Medium | Not stated: (1) 12a.3 deletes `core-baseline.toml`. If 3.2 is dropped by its stop, `parent_doors` stays at 1 and `check_gone` fails 12a.3. (2) If Part 4 or Part 10 keeps items (no draw, or a missing pair), `tea_components_without_shape` or `graph_decisions_outside_owner` stays above 0. Each then needs its own `information.<key>` line in the gate PR, beyond the nine | Name both. A key that does not reach 0 joins the gate PR's list as a user line. 12a.3 waits for `parent_doors` 0, or the `keys` item goes to the user |
| D7 | §5 PILLAR-6 row | Low | "kept `shared_holds_no_model`" does not exist. Today it is the graph key `graph_shared_models_and_decisions` (`app_graph/pillar_keys.rs`), which also checks "no decision" in `shared`. No commit writes the new check | Write it in 12a.1 or 12b.2, test first, with a planted `fn update` in base `core/shared`. Say whether the "no decision" half is ported or dropped by decision (G4) |
| D8 | 12a.4, §8 F12 | Low | `ui::draw` is `pub fn draw<'d>(f: &mut Frame, app: &App, now: At, pass: Pass, decor: &'d Decor) -> Cache<'d>`. `let _: fn(&App, …) = ui::draw;` does not compile as written. `draw_over` (and `fit::draw` after 11.3) are view entries too | Pin a higher-ranked type, `for<'a, 'b, 'd> fn(&'a mut Frame, &'b App, At, Pass, &'d Decor) -> Cache<'d>`, for each view entry. Plant `&mut App` in each |
| D9 | §5 "decision: dropped" | Low | `the_model_holds_no_command` (MODEL-2, COMMAND-6) is dropped, while `the_model_holds_no_handle` (MODEL-2) is kept. It is a syntax check at 0 with no baseline, the same kind as F2 | Keep it in `tea_rules.rs` with its name, or record in G4 that MODEL-2 loses the "no command" guard |

## Answers of §8, checked

| ID | Result |
| -- | -- |
| F1, F2, F3, F4, F7, F8, F13, F14, F15, F16, F17, F18 | Hold |
| F5 | Partly: docs only (D4) |
| F6 | Holds. `graph_cross_edges` counts only pairs across top modules (`app_graph.rs:340`), so view records in base `core::shared` (Part 4) and `Out::Shown` (Part 6) add no cross pair. 3.2 removes 14 `core::ui → keys` pairs |
| F9 | Rejected (D1) |
| F10 | Partly (D2) |
| F11 | Holds |
| F12 | Partly (D8) |
| G1 | Holds. 12a has no line; the frozen-file loophole is rejected |

## Spot checks that hold

- `parent_doors` 24 = 20 library + 3 editor + `App.keys`. The probe shows the same 4 left.
- The 22 members of `tea_components_without_shape` (all "no view") match app-graph.md.
- The sums of Part 5 (1 + 8 + 9 + 6 + 6 = 30) and of Parts 6-10 (29 + 37 + 46 + 48 + 27 = 187) add up. D5 is about how the items are assigned, not the totals.
- The kept checks do not depend on `app_graph`, except `core_source/paths.rs` (`members`, moved in 12a.1) and the door test, which is dropped.
- The requirement IDs named only in removed files are plan IDs (B4D, S13B, S13C, S81, W52X) or draft PILLAR rows. No traceability gap rises.
- The P1 overlap in §7 is right. No `project-structure.toml` or book change is needed. G1 and G4 are named and not done.
