# Critic of R1 part H1, round 1: 11.3, 12a.1 and the carried findings F1-F4

The change is `418b3603..e6da88ed` (6 commits) on branch `r1j`. I checked it in the clone `/data0/tmp-s4/s6/crit-r1h1` at
`e6da88ed`, with the target `crit-r1h1-target`. The inputs were `r1h-report.txt` (sections START, H1, 11.3, 12a.1 and
CARRIED FINDINGS), `r1-plan.md` rev 4 §4 11.3, 12a.1 and §5, and `critic-r1f5.md`.

## Verdict

**Not accepted in round 1. There are 4 medium findings and 2 low findings. Each one needs a fix round.**

- **11.3 is correct.** `ui::draw_screen` has the same body as `fit::draw`. MOUSE-2 holds, and `frame_reads` is strict at 0.
- **The 12a.1 move is a true move.** Every kept check is strict, and each one still names its key.
- **The full check is green.**
- **Re-plants.** D3a, D3b, D3c, S1 and S4 all fail, as the report says.
- **The weak points.** The new syn checks are tight on the forms that they list, but four nearby forms get past them:
  - Two of them (K1, S5) pass every check today.
  - Two of them (K2/K3, SH1) are caught only by the graph, which goes in 12b. K2/K3 are caught only by chance.

  By rule change 3 each of these is at least medium.

## Findings

| Id | Location | Severity | Rule | What | Fix |
| -- | -- | -- | -- | -- | -- |
| H1-1 | `crates/zendo-checks/tests/governance/shown_updates.rs` `forwards`, `a_forward` | medium | rule change 3; D-R1-2; F1 | The forward test turns every parameter that is not an identifier, and every argument that is not a bare path, into `""`. Both sides then compare equal. **K1**: in `shown_kept.rs`, `fn update(&mut self, _: docs::Msg, at: At) -> Vec<docs::Out> { self.0.update(docs::Msg::MoveRefused(if self.0.writing() { "a" } else { "b" }.into()), at) }`. This decides on the pillar and drops the message of the caller. Clippy `-p zendo-core -D warnings` exits 0, and **all 625 zendo-checks tests pass, the graph included**. The same works with any expression in any argument whose parameter is `_`. | Use `Option<String>` on both sides, with `None` for a pattern that is not a plain `Pat::Ident` (no `ref`, no subpattern) and for an argument that is not a single-segment path. Require every entry to be `Some` and the two lists to be equal. Add K1 to the fixtures. |
| H1-2 | `shown_updates.rs` `kept`, `more_than_forwards` | medium | rule change 3; F1 | The block check only looks at an impl whose self type is a plain `Type::Path` ending in `Kept`, and it allows any trait whose last segment is `Deref`. **K3**: `trait Typed { fn typed(self) -> Option<docs::Msg>; } impl Typed for &shown::Kept<docs::Docs> { fn typed(self) … if self.writing() { return None; } Some(…) }`, called as `Typed::typed(&app.docs)` in `new_loaded.rs`. Clippy exits 0 and `shown_updates` passes. Only the graph fails, and only by chance, on `graph_split_structs` 52 → 53 (the LCOM of `Kept`). This is the D3b situation of r1f5. **K2b**: a local `trait Deref { fn deref(&self) -> Option<docs::Msg>; }` implemented for `shown::Kept<docs::Docs>` with the same decision. Clippy exits 0 and `shown_updates` passes. The graph fails only because the second `Deref` breaks its see-through of `Kept` (`graph_core_cross_edges` +23 in unrelated files). Once the graph goes in 12b, both forms pass. | Flag every impl whose self type names `Kept` anywhere: walk the type, as the alias visitor already does, so `&Kept`, `Box<Kept>` and `(Kept,)` are covered. Allow `Deref` only as `impl<T> std::ops::Deref for Kept<T>` (the generic block, path `Deref` or `std::ops::Deref`, with `use std::ops::Deref` in the file), or just pin the impl blocks of `shown_kept.rs` as they are now. Add K3 and K2b to the fixtures. |
| H1-3 | `crates/zendo-core/src/core/app/shown.rs` `keep_pillar`; `shown_kept.rs` `Kept::of`; `shown_updates.rs` `builders_past_the_start` | medium | rule change 3; D-R1-2; F2 | `Kept::of` is `pub(super)`, so every function of `shown.rs` can build a `Kept` without naming `keep_pillar`. **S5**: in `shown.rs`, `pub(in crate::core::app) fn fresh_docs(d: docs::Docs) -> Kept<docs::Docs> { Kept::of(d) }`. `new_loaded.rs` then runs `let mut d = docs::Docs::default(); let _ = d.update(logs, app.now); app.docs = shown::fresh_docs(d);`. The copy `app.shown.docs` no longer follows. Clippy exits 0 and `shown_updates` passes. The only graph failure is "the section Cycles of tests/app-graph.md is not the graph of the code". That assertion comes after the number assertions, which passed, so `ZENDO_UPDATE_GRAPH=1` makes the tree pass (inferred from the panic line order; I did not commit the regenerated graph). This is the F2 claim, "only `fn model` builds a kept pillar", reached by the other constructor. | Compiler form: move `keep_pillar` into `shown_kept.rs` and make `of` private, or drop it and use `Kept(value)` inside `keep_pillar`. Then only `keep_pillar` can build a `Kept`, and the check keeps holding its names. Or count `Kept::of` and `Kept(` in the check too. Add S5 to the fixtures. |
| H1-4 | `crates/zendo-checks/tests/governance/tea_rules/shared.rs` `messages`, `Names` | medium | rule change 3; plan §5 PILLAR-6 row (the port of both halves of `graph_shared_models_and_decisions`) | The port knows a message only by the name of its enum. **SH1**: in `shared/backup_io.rs`, `use self::Cmd as Ask; pub fn plant_look(path: PathBuf, look: bool) -> Option<Ask> { look.then_some(Ask::Look { path }) }`. Clippy `-p zendo-base -D warnings` exits 0, and `shared_holds_no_model` and its fixture test pass. The graph half catches it (`graph_shared_models_and_decisions` 0 → 1, `the_graph_keeps_the_pillars`). So the port is weaker than the half that it replaces in 12b. A `type Ask = Cmd;` alias most likely gets past it the same way (not planted). | Add the `use … as` renames and the type aliases of a message in the files of `shared` to the set of messages, or flag such a rename or alias as an item. Add a fixture for each. |
| H1-5 | `tea_rules/shared.rs` `a_model_and_a_decision_of_shared_are_found` | low | AGENTS.md Tests (the fixtures hold the check) | **M3**: with the body of `visit_expr_struct` turned off, the whole zendo-checks suite still passes, because no fixture builds a struct variant. The implementer's own plant (`Cmd::Look { path }`) was of that form, but it is not in the fixtures. | Add `"pub fn tell(p: u8) -> u8 { drop(Cmd::Look { p }); p }"`, or similar, to the `one` list. |
| H1-6 | `crates/zendo-core/src/core/ui/mod.rs` `draw_screen`, the size guard | low | AGENTS.md Tests; the doc comment "a frame of another size … stays empty" | **M1**: with the guard `f.area().as_size() != query::screen(app)` disabled, all 5809 tests pass. The guard came over from `fit::draw` unchanged, so the gap predates H1. The moved function is the right place to close it. | Add a unit test: `draw_screen` on a frame of another size than `query::screen` gives no hits and leaves the buffer empty. |

## 11.3

- **Body.** `ui::draw_screen(f, app, at, decor)` is the old body line for line. The only changes are `app.screen` → `query::screen(app)` and `app.docs.float_open()` → `query::docs(app).float_open()`. Both queries return exactly those fields (`query.rs:40`, `:66`).
- **Call sites.** All 17 call sites changed only their path and the order of the arguments (D-RH1).
- **Leftovers.** No `fit::draw` is left in code or docs. The only mentions are in the fixtures of `core_source/writes.rs`, which go in 12a.3.
- **Seam.** The seam of `tea_paths.rs` names `core::ui::draw_screen`.
- **`frame_reads`.** It is 0, and its `[numbers]` item is gone. `governance_exceptions` goes 82 → 81. The test-first red log is `h1-frame-red.log` ("is 0, the code has 3").
- **M2.** With the float branch disabled (`|| true`), 24 tests fail (float, `note_to_spec`, `pane_click`, …). The body is held.

## 12a.1

- **Moved lines.** I ran `git diff --color-moved=zebra --color-moved-ws=allow-indentation-change 15b38161 9eea3d70`. It leaves 206 added and 147 removed lines that are not moved, all listed in `crit-r1h1-logs/move-plain.txt`. Every one of them is one of these:
  - an import path;
  - `pub(crate)` on a moved helper;
  - a module doc;
  - a strict assertion that replaces a baseline read;
  - the two splits.

  No moved body changed.
- **Strictness.** Every kept check is now strict, and its key stays quoted in its test:
  - `key_literals`, `component_neighbors` and `model_changers`: the old `check(...)` or `assert_eq!(total, baseline)` becomes `assert!(found.is_empty())`. For `model_changers`, the `list` is `found` after `retain(non-empty)`, so this is equivalent.
  - `model_cells`: the same change.
  - `long_queues`: the exemption table read (`queues()`) is gone, and the check is strict.
- **Test names.** There are 626 test functions in governance before the move and 628 after. The only changes are these:
  - `..._is_no_changer_and_no_door` is split into `..._is_no_changer` and `..._is_no_door`, with the same assertions;
  - `declared` moves out of `a_function_with_mut_app_is_a_root_function` into `a_model_of_the_root_is_declared_in_its_file`;
  - `the_keys_in_the_code_are_the_baseline` is renamed `the_core_names_no_key_but_esc`.
- **`shared_holds_no_model`.** The test came first (`shared-red.log`: the fixture failed). Both plants of the implementer fail it ("fn update: a model", "fn plant_look: a decision"). My own gaps are H1-4 and H1-5.

## Carried findings

| Id | Re-plant | Result |
| -- | -- | -- |
| F1 D3a | method of `impl Kept<Docs>` through `self.0.writing()` (r1f5 diff) | fails: `code_on_a_kept_pillar_past_the_forwards_is_found` and `only_the_start_builds_a_kept_pillar` |
| F1 D3b | the same through `self.writing()` | fails: the same two tests (and the graph, `graph_split_structs`) |
| F1 D3c | the same through `(**self).writing()` | fails: the same two tests and the graph |
| F2 S1 | a wrapper of `keep_pillar` in `new.rs` (r1f5 diff) | clippy 0; fails `only_the_start_builds_a_kept_pillar` |
| F3 S4 | an unsafe pointer cast in `new_loaded.rs` | clippy 101: "usage of an `unsafe` block" |
| F4 | `shown::tests` | is `mod tests;` again |

My own forms around `Kept`:

| Id | Form | Result |
| -- | -- | -- |
| K1 | a forward with `_` and an expression | **passes everything** (H1-1) |
| K2b | a local trait named `Deref` | `shown_updates` passes; only the graph fails, by chance (H1-2) |
| K3 | a trait implemented for `&Kept<Docs>` | `shown_updates` passes; only the graph fails, by chance (H1-2) |
| K4 | `impl Kept<Docs>` inside a `macro_rules!` | `shown_updates` passes (syn does not expand macros). The graph counts the call site as a decision (`state_loaded → core/docs (Docs.typed)`), so it is caught today. This is no finding, but it is a blind spot of the syn form. |
| S5 | `Kept::of` in `shown.rs` | passes after regenerating the graph (H1-3) |

## Mutations of my own

| Id | Mutation | Result |
| -- | -- | -- |
| M1 | the size guard of `draw_screen` disabled | survived (H1-6) |
| M2 | the float branch of `draw_screen` disabled | killed, 24 tests |
| M3 | `visit_expr_struct` of `shared.rs` turned off | survived (H1-5) |
| M4 | `forwards` accepts any non-empty argument list | killed: `code_on_a_kept_pillar_past_the_forwards_is_found` |

## Evidence

- **Full check** on `e6da88ed` (`crit-r1h1-logs/full.log`):
  - clippy `--all-targets -D warnings`: OK;
  - nextest: 5809 passed, 14 skipped, 0 failed, no signal;
  - `cargo test --doc`: OK;
  - `fmt --check` 1.100.1: OK;
  - `.githooks/baseline-check.sh --base 172b1108`: all five files pass, exit 0.
- **Baselines against `172b1108`.** No number rose. These fell:
  - `frame_reads` 3 → 0, `parent_doors` 24 → 0, `model_cells` 2 → 0, with their `[numbers]` items gone;
  - `graph_cross_edges` 1179 → 1167, `graph_core_cross_edges` 250 → 242, `graph_public_model_fields` 130 → 129;
  - `graph_decisions_outside_owner` 217 → 127, `tea_components_without_shape` 22 → 8;
  - `governance_exceptions` 84 → 81.
- **Cherry-picks.** `938a7f29` against `11a689b4` and `418b3603` against `abfff3b0`: the +/- lines of the diffs are identical outside `tests/app-graph.*`.
- **Graph per commit.** At each of the 7 commits from `418b3603` to `e6da88ed`, `ZENDO_UPDATE_GRAPH=1` and the graph test (rc 0) left no diff in `tests/app-graph.*` (`crit-r1h1-logs/round2.log`).
- **Snapshots, `Cargo.toml`, `docs/book`, `project-structure.toml`.** No change in `418b3603..e6da88ed`.
- **Commits.** Every message passes `.githooks/commit-msg`. The author and the committer are the user. There is no `Co-Authored-By` line and no AI attribution.
- **No new door.** The diff has no new `testing` hook, no `cfg(test)` re-export and no exception. Every `cfg(test)` line in it is in moved check code or in fixtures.
- **Plants.** Each plant is in `crit-r1h1-logs/plants/<id>.applied.diff`, with `<id>.clippy.log` and `<id>.checks.log` (M1 and M2: `<id>.nextest.log`). The generator is `crit-r1h1-tools/plant.py`. Each plant was reverted from `HEAD`, and the tree was clean after every run.
