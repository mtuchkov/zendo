# Critic of R1 part H2, round 2 (fixes 1-6 of `critic-r1h2.md`)

Change `git diff 7dbf64f9 2f1a0f26` (H2 rewritten: `20071d24`, `6ddf304f`, `2f1a0f26` on `e6da88ed`), checked in
the clone `/data0/tmp-s4/s6/crit-r1h2b` at `2f1a0f26`. Logs: `/data0/tmp-s4/s6/crit-r1h2b-logs/`.

## Verdict

**Changes requested: 4 medium findings, 0 low.** The full check is green, and fixes 3 to 6 hold. Fix 1 and fix 2
are right in their direction: the narrowed handlers do give E0603, and `plant_view_pub` fails the new view check.
Both fixes are still incomplete:

- The new view check misses three planted forms of VIEW-1 (findings 1 to 3). The retired check caught two of them.
  None is named in G4.
- Six handlers of `core::app` with `&mut App` are still public and callable from `tests/` and the runtime. The ADR,
  the commit message and U8 list the public rest without them (finding 4).

D-RH11 (`step::run` as `#[cfg(test)]`) is accepted (see Evidence).

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix |
| -- | -- | -- | -- | -- | -- |
| 1 | `tea_rules/view.rs` (`mut_app_functions`, `MutApp`); doc of `view.rs`; ADR 0050 VIEW-1 bullet | medium | VIEW-1 | A method of `impl App` in `core/ui` whose receiver is `&mut self` changes the model from the view, and no check finds it. `MutApp` matches a reference whose last path segment is `App`, but the receiver type is `&mut Self`. Plant in `ui/mod.rs`: `impl app::App { pub fn plant_view_self(&mut self) -> bool { .. } }`. Clippy passes with no error from it. `the_view_takes_no_mut_app` lists only `plant_view_pub`. `only_update_changes_the_model` passes, and so does the graph (`plant-view.log`, `plant-e.log`). The retired `app_methods` count caught it, but G4 dropped that count for COMP-1, not for VIEW-1. The doc says "no function of `core/ui` ... takes or gives `&mut App`", and the fixture claims "a method". | Count a `&mut self` or `self: &mut Self` receiver when the `self_ty` of the impl ends in `App`. Add the form to the fixture. |
| 2 | `tea_rules/view.rs` with `of_tests` (`tea_rules.rs:130-138`) | medium | VIEW-1; S6 rule (no `testing` hook) | `of_tests` also treats `#[cfg(any(test, feature = "testing"))]` as test-only. A function of the view with `&mut App` under that cfg is therefore skipped, and such a function is a hook in the library for the tests of the root package. Plant: `#[cfg(any(test, feature = "testing"))] pub fn plant_view_hook(app: &mut app::App) -> bool` in `ui/mod.rs`. Clippy passes. The view check, the other checks and the graph all pass. The retired check caught it: its `&mut App` line count read every line of the non-test files of `core/ui`. | In the view check, skip only items under `cfg(test)`. Add a fixture for the `testing` form. |
| 3 | `tea_rules/view.rs` (scope `src/core/ui`); ADR 0050; message of `2f1a0f26` (VIEW-1 row); U3/G4 | medium | VIEW-1 | The retired check `the_draw_functions_that_change_state_are_the_baseline` had a second half, `wrapped::draws_with_mut_app`. It counted each `draw`/`draw_*` function of the core outside `core/ui` that takes or gives `&mut App`. The new check reads only `core/ui`. The ADR and G4 do not name this half. Plant: `pub fn draw_plant(app: &mut App) -> bool` in `core/app/info.rs` (a `pub` module, so no dead code). Clippy passes. `zendo-checks` and the graph pass (`plant-e.log`: only the planted test calls fail). A plant in a pillar (`agent/view_draw.rs`) is caught, but only incidentally: dead code and the graph keys `graph_core_cross_edges` and `graph_component_cycle_cut` (`plant-view.log`). For the root `core/app` nothing catches it. | Extend the view check to the `draw`/`draw_*` functions of all of `src/core`, as the retired half did, and add a fixture. Or name the half in G4 and in the ADR as dropped by decision. |
| 4 | `chat.rs:195,205` (`pub use asks::ask`, `pub use inputs::{attach, attach_pasted_image}`); `work.rs:12-14,25` (`pub mod recap`, `pub mod review`, `pub use review::{drop_old_review, review_key, ..}`); ADR 0050 l. 64-69 and Consequences; message of `2f1a0f26`; U8 | medium | MSG-2, CORE-3; ADR true to the code | Fix 2 says "its handlers are `pub(in crate::core)`" and lists as left public only `step::update`, the `testing` hooks, `flash_red` and `flash_each`. Six more handlers with `&mut App` are still public: `chat::ask`, `chat::attach`, `chat::attach_pasted_image`, `work::recap::recap_now`, `work::review_key` and `work::drop_old_review`. No code outside the core calls any of them (grep of `src`, `tests`, `crates/zendo-runtime`, `crates/zendo-test-support`). The scan for candidates missed the `pub use` re-exports and the `pub mod` under `#[path]`. Plant in `tests/sessions_term/core_messages.rs` with `fn plant_past_update(app: &mut zendo::core::app::App)`: calls of `recap_now`, `attach_pasted_image`, `review_key` and `drop_old_review` type-check, with only the style lint `absolute_paths` (`plant-e3.log`). In the same plant, `files::save` and `float::close_float` give E0603 and `step::run` gives E0425 (`plant-e4.log`). Only `tea_tests_past_update` catches the call (4 items, `plant-e.log`). The precondition of 12b names "the public rest of the root named above", which leaves these six out. | Narrow the six to `pub(in crate::core)`: the re-exports, and `recap`/`review` or their fns. Or name them among the public rest. Correct the ADR, the message of `2f1a0f26` and U8 so that they match the code. |

## Evidence

**Full check of common.md, run once on `2f1a0f26` (`full.log`).**

- clippy: rc 0.
- nextest: 5787 passed, 14 skipped, rc 0. It was the first run, with no crash.
- Doc tests: rc 0.
- fmt 1.100.1: rc 0.
- `baseline-check.sh --base 4743107c`: rc 0.
- Tree: clean after the run.

**Plants.** I made all plants in my clone and reverted them by copying back the originals saved in
`crit-r1h2b-logs/orig/`. `git status` was empty at the end, and HEAD is still `2f1a0f26`.

- A, the re-planted `plant_view_pub` in `ui/mod.rs`: `the_view_takes_no_mut_app` fails with
  "src/core/ui/mod.rs: fn plant_view_pub". Fix 1 holds for this form.
- B, an `impl App` method with `&mut self` in ui: missed (finding 1).
- C, a `cfg(any(test, feature = "testing"))` fn in ui: missed (finding 2).
- D1, a `draw_plant` in `core/app/info.rs`: missed (finding 3).
- D2, a `draw_plant_agent` in `agent/view_draw.rs`: caught by dead code and the graph.
- E, the public rest called from `tests/`: it type-checks (finding 4). In the same plant, the narrowed `files::save`
  and `float::close_float` give E0603 and `step::run` gives E0425. That confirms the part of fix 2 that was made.

**D-RH11, `step::run` as `#[cfg(test)] pub(in crate::core)`.** It is a narrowing, not a new item:

- the fn existed as `pub` before;
- about 60 calls in unit tests of the core use it (`agent/chat_draw_*_tests.rs`, `app/*_tests.rs`,
  `ui/read_plan_tests.rs`);
- no program code calls it.

It is no re-export, no door and no hook of feature `testing`. It widens nothing and removes the item from the
program. It complies with the S6 rules. The ADR text ("in the unit tests of the core only ... E0425") is exactly
what the compiler holds; plant E confirms the E0425. The count of 42 is correct: there are 43 `+pub(in crate::core) fn` lines, and one of them is
`step::run`.

**Fixes 3 to 6.**

- 3: AGENTS.md now says "The compiler, the graph of the app and review hold the rest". The ratchet sentence moved into
  the item of `app_graph.rs`, and U1 records the move.
- 4: The Verification section of the ADR is reworded so that it no longer names fixtures that do not exist.
- 5: Cells are in the MODEL-2 bullet, and the call-item check is named by what it checks.
- 6: The doc of `baseline_check.rs` is generic now.
- ADR 0050 has 988 words after the front matter, and its status is still `draft`.

**Commits.**

- The three messages pass `.githooks/commit-msg`, rc 0 each.
- Author and committer: Mikhail Tuchkov.
- No attribution and no Co-Authored-By line. The only "Claude" in the diff is product text in the context lines
  (`split_document`).
- No change of `Cargo.toml`, `project-structure.toml`, `docs/book`, the snapshots, `tests/app-graph.*` or
  `tests/graph-baseline.toml` against `4743107c`.
- The only baseline file that changes is `tests/core-baseline.toml`, which is deleted, and no baseline number rises.
- D-RH12 (the view check in the 12a.4 commit, its doc line in 12a.3) is fine. `6ddf304f` holds both `mod view` and
  `view.rs`.

My target dir `/data0/tmp-s4/s6/crit-r1h2b-target` was deleted at the end.
