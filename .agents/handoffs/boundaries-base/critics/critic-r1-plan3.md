# Critic review: R1 plan, revision 3 (`/data0/tmp-s4/s6/r1-plan.md`), round 3

I reviewed the plan in the clone `/data0/tmp-s4/s6/crit-r1plan3` at `232afa14`. I built one probe in the target
`/data0/tmp-s4/s6/crit-r1plan3-target`, which is now deleted. The probe was the four-line change of 3.1. I
reverted it with `git checkout HEAD -- <path>`, and the clone is clean. Logs:
`/data0/tmp-s4/s6/crit-r1plan3-clippy.log` and `/data0/tmp-s4/s6/crit-r1plan3-gov.log`.

## Verdict: sound

The MUST CHECK holds: none of `disk`, `field`, `new`, `ops` is a component, and I measured that the drop of
`parent_doors` from 24 to 4 is true. Every answer of §8 and §9 holds. No step raises a number or adds a door,
a `testing` hook, a `cfg(test)` re-export or an exception. The kept checks exist today as syntax checks at 0,
or they reach 0 by real fixes. The findings below are two Medium and five Low. Each can be fixed in the plan
text or in the commit that it names. None of them blocks the start of R1.

## MUST CHECK: the four library modules (D1)

| Module | Own model (a type with `update`) | `Msg` | `update` | view | Other types |
| -- | -- | -- | -- | -- | -- |
| `disk` (277 lines) | none | none | none | none | `Watch`: 3 private fields; methods `seen`, `again`, `take_again`, `busy`; only `library.rs:81` names it |
| `field` (19) | none | none | none | none | none: 2 methods of `Library` |
| `new` (85) | none | none | none | none | none: 4 methods of `Library`, free `inside` and `title_of_name` |
| `ops` (290) | none | none | none | none | `type Folders`; only `library.rs:46` names it |

What I did to check it:

- I read the code of each module. Each one only extends `impl Library`, returns `super::Out`, and uses
  `super::Cmd`. None defines a type with an `update`, a message or a view.
- `pillars.rs` `kids_of` takes a module as a child only when it defines a model. `Watch` is no model, so the
  four were never components, also while they were `pub(in crate::core::docs)`.
- **Measured.** I changed the four lines to `mod disk; mod field; mod new; mod ops;`.
  - `cargo clippy -p zendo-core --all-targets -- -D warnings` exits 0.
  - Then I ran `ZENDO_UPDATE_GRAPH=1` with `app_graph`, `core_update`, `core_source` and `pillars`
    (244 tests). 243 pass. The one failure is the expected one: `parent_doors` is 24 in the baseline, and
    the code has 4 (`geometry_notes.rs` `reserve`, `annotate`, `comment`, and `App.keys`).
  - **`tests/app-graph.*` stays byte-equal.** So the component tree, every graph key and `Watch` in
    `graph_split_structs` do not change.
  - The S6-trap guard `a_pillar_declares_each_component_visibly` passes. `hidden_components` also scans
    `library`, because it is a group with the child `peek`.
  - The door fixtures of #363 pass unchanged.
- No path outside `library` goes through the four modules.

So the bare `mod` hides no component, and the drop 24 → 4 is real.

## Answers of §8 and §9, checked

| ID | Result |
| -- | -- |
| D1 | Holds (above) |
| D2 | Holds. `parent_models` is read only by the door test (`core_update.rs:755`) and by its own test (`app_graph.rs:629`). `Document` holds only base `Kept` and its own `Live`/`Geometry`, so the fix through `tea::owner` takes 4 → 1. The rename fallback has its argument |
| D3 | Holds (1.5 refuses only `include!` and a `#[path]` out of `src`) |
| D4 | Holds. Each of the 23 items of 6.2 reads only `chat_shown`, `full_screen`, `hold`, `pane_slot`, `writing`, `float_open`, `Look.open` or `Sound.focused` (checked in the item file) |
| D5 | Holds. The 217 items of the item file equal the 217 of `app-graph.md` line for line. The parts sum to 30 + 23 + 37 + 45 + 52 + 30, and each running count of §4 agrees (one text slip: N3) |
| D6 | Holds |
| D7 | Holds |
| D8 | Holds. `ui::draw<'d>` and `draw_over<'d>` have only late-bound lifetimes, so the higher-ranked pins coerce |
| D9 | Holds |
| F1-F18, G1 | Hold as answered. F18 is open in one detail: N7 |

## Other spot checks that hold

- `tea_components_without_shape`: the 22 members match `app-graph.md`.
- `parent_doors`: 20 library doors = `disk` 7, `ops` 7, `new` 4, `field` 2.
- 3.3: the 14 `core::ui::*::fn → keys::Keymap` pairs exist.
- 2.1: the names of `CodeNav` are 13 (11 `pub use` + `CodeNav` + `View`).
- Part 2 covers every runtime unit test that starts a program. The two `tree_git*` tests are left to P1
  commit 19, as §7 says.
- Part 10 uses only pairs that exist today: agent↔docs, codenav→docs, docs→codenav, codenav→agent.
- `governance_exceptions`: −5 strict items (3.4, 4.6, 10.5, 11.1, 11.3) and −9 in the gate PR.
- No acceptance test that a non-draft specification names is removed. The removed tests that specifications
  name are `a_component_names_no_neighbor`, `only_update_changes_the_model` and
  `the_model_holds_no_handle`, which are kept, and `the_graph_keeps_the_pillars`, which only the draft
  `pillars.md` names. TICKET-2 and VIEW-4 stay named in other tests.
- `baseline-check.sh` reads `tests/*-baseline.toml` by glob, so the deletion of `core-baseline.toml` needs
  no script change.
- `project-structure.toml` and `docs/book` name none of the removed files.

## Findings

| ID | Section | Severity | What | Fix |
| -- | -- | -- | -- | -- |
| N1 | §5; 12a.1, 12a.3 | Medium | 12a.3 deletes `pillars.rs` and `core_source.rs`. Two real-code checks in them have no row in §5. (1) The S6-trap guard `a_pillar_declares_each_component_visibly` (`hidden_components`, with its fixtures `a_private_module_with_a_model_*_fails_the_guard`). The graph keeps running between 12a and 12b, so in that window a bare `mod` could again lower graph numbers falsely, which is exactly what the guard prevents. "The group scan stays" does not say the guard stays. (2) `the_shared_types_name_no_component` (COMP-2) | Name both in §5. Keep `a_pillar_declares_each_component_visibly` in `tea_rules.rs` as a strict check (it is at 0) at least until 12b deletes the graph, or retire it in 12b with G4. Put `the_shared_types_name_no_component` under the PILLAR-6 row, with the proof that a core path in base fails with E0433 |
| N2 | 12a.3 vs 12b.3; §6 user items | Medium | AGENTS.md:226-227 says that `core_source.rs`, `core_update.rs` and `tests/core-baseline.toml` check the rules and that no baseline number may rise. AGENTS.md:398 names `core-baseline.toml` as the example of a baseline. `.skills/tea-component`, `.skills/zendo-boyscout`, `model.md` and `components.md` name them too, and so do doc comments in `zendo-test-support/src/testing.rs`, `testing/waits.rs` and `zendo-base/.../latest_tests.rs`. The plan changes AGENTS.md and the skills only in 12b.3, so after 12a lands they name files that no longer exist | Move the AGENTS.md lines and skill lines about the core checks into 12a (12a.2 or 12a.3), and list that AGENTS.md change among the user items for 12a. Point the doc comments to `tea_rules.rs` in 12a.1. Leave the graph lines for 12b.3 |
| N3 | §4 Part 7 header | Low | "With 8 of the 9 docs items of §2; `fit::fit` is in 8.1" is wrong. Part 7 holds 7 of them. `find::open_find_with → core/docs` is in 10.4, which both the item file and the 10.4 text say | Write "7 of the 9; `fit::fit` in 8.1, `open_find_with` in 10.4". The counts do not change |
| N4 | §2, evidence table | Low | The method counts are off. `disk` has 24 methods on `Library`, not 29. `ops` has 15 (12 + 3), not 13. The conclusion does not change, but 3.1 quotes this table in its commit message | Fix the two figures |
| N5 | §5 | Low | The graph key `graph_core_to_io` (at 0, CORE-1) is removed in 12b with no row | Add a row: the compiler holds it, since zendo-core has no dependency on zendo-runtime. Proof: a planted `crate::runtime` path in the core fails with E0433 |
| N6 | 3.3 | Low | The rule "an existing root module whose free code already reads `keys::Keymap`" covers only the Keymap pair. Label code moved out of `ui::rekey` or `ui::overlay_keys` can also name `keys::seq`, `keys::actions::fn` or `KeyCode`. If the host module has no pair to those, `graph_cross_edges` rises (a stop) | Require that the host module already holds each `keys::` pair of the moved code, or keep the non-Keymap computation in `ui` and give it only the labels |
| N7 | Part 2, last paragraph | Low | "Where one must, the commit names it and the critic judges it" still lets an item become public for a test, which acts as a door into the narrowed runtime | Make "the test stays, recorded" the only fallback, and widen nothing for a test |

## Not found

- No door, `testing` hook, `cfg(test)` re-export, baseline rise, exception, `by_design` date or renaming to
  dodge a key. The rename fallback of 3.2 is argued and gated by a critic.
- No step that must change `project-structure.toml` or the book. G1, G4 and the user items are named and not
  done.
