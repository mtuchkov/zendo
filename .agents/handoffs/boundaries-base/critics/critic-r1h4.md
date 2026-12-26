# Critic of R1 part H: round 4 fixes (critic round 3 of H1, round 4 of H2)

Change: `git diff aeceb09c ceb51b76` (R3-1, R3-2, R3-3 of `critic-r1h3.md`). The narrowing `10f804a4` and the
removal `ceb51b76` keep their patch-ids. Checked in the clone `/data0/tmp-s4/s6/crit-r1h4` at `ceb51b76`, target
`crit-r1h4-target` (deleted at the end). Logs: `/data0/tmp-s4/s6/crit-r1h4-logs/` (plants in `plants/<id>.diff` and
`plants/<id>.log`, generator `/data0/tmp-s4/s6/crit-r1h4-tools/plants.py`).

## Verdict

**Changes requested: 3 medium findings, 1 low.**

- Every re-plant of the brief (Valias, Vthis, SHassoc, S5c) now fails with the message that the round 4 report
  names.
- The full check is green.
- There is no false positive on the real tree.
- The commits are clean.

But next to each of the three fixed checks, at least one form of my own passes clippy, the strict check and every
test of zendo-checks, the graph included (after `ZENDO_UPDATE_GRAPH=1` where only the Cycles section moved):

- R4-1 (H2, `fb1b7586`, view): `&mut App` through an associated type, an impl for `&mut App`, or a `BorrowMut<App>`
  parameter.
- R4-2 (H1, `8c2393d6`, Kept): a second constructor in a `macro_rules!` of `shown_kept.rs`, or in a child module
  file of it.
- R4-3 (H1, `4c5fd0bf`, shared): a decision in a `const`, or a message under a default type argument.

By rule change 3 each is at least medium. H2 gets its last fix round (5). H1 is in round 3 and also gets a round.

## Findings

| # | Part | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- | -- |
| R4-1 | H2 (12a.4 `fb1b7586`) | `crates/zendo-checks/tests/governance/tea_rules/view.rs`: `Found::visit_item_impl`, `MutApp`, the alias items; the VIEW-1 bullet of ADR 0050 | medium | VIEW-1; rule change 3 | The R3-1 fix covers a `use … as` rename and a free `type` alias, and `&mut Self` only in an impl whose type path ends in `App`. Three plants in `core/ui/mod.rs` each pass `cargo clippy -p zendo-core --all-targets -D warnings` (rc 0) and all 600 zendo-checks tests. In each case the regenerated graph has no diff, so the graph is no backstop either. **Vassoc**: `pub trait Viewer { type M; } pub struct PlantView; impl Viewer for PlantView { type M = app::App; } pub fn plant_view_assoc(m: &mut <PlantView as Viewer>::M)`. This is the R3-2 gap in the view check. **Vref**: `pub trait PlantView { fn plant_view_ref(self) -> bool; } impl PlantView for &mut app::App { fn plant_view_ref(self) -> bool {..} }`. The receiver is `&mut App` by value; `in_app` is false because the self type is a `Type::Reference`. **Vborrow**: `pub fn plant_view_borrow(mut m: impl BorrowMut<app::App>) -> bool { let _ = m.borrow_mut(); .. }`, called as `plant_view_borrow(&mut app)`. The ADR still says "no function of the view … takes or gives `&mut App`", and Vref and Vborrow take it. | Make an associated type that names `App` an item (`visit_impl_item_type`, and the default of `visit_trait_item_type`), as `shared.rs` does. Make an impl whose self type names `App` behind a `&mut` an item, or set `in_app` for it and count a by-value `self`. Count a bound that gives `&mut App`: `BorrowMut<App>`, `AsMut<App>`, `DerefMut<Target = App>` in `impl …`, in generics or in a where clause. A plain ban on a signature or bound that names `App` inside `BorrowMut`/`AsMut`/`DerefMut` is enough. Add the three forms to `a_function_of_the_view_with_mut_app_is_found`, and make the doc and the ADR bullet say what holds. | open |
| R4-2 | H1 (F1/F2 `8c2393d6`) | `crates/zendo-checks/tests/governance/shown_updates.rs`: `constructions`, `builders_past_the_start`, module doc | medium | D-R1-2; F2/H1-3; rule change 3 | **Kmacro**, in `shown_kept.rs`: `macro_rules! fresh { ($d:expr) => { Kept($d) }; }` and `pub(in crate::core::app) fn fresh_docs(d: docs::Docs) -> Kept<docs::Docs> { fresh!(d) }`, called from `new_loaded.rs`. `constructions` visits only parsed expressions, not the tokens of a macro. **Kchild**: `#[path = "shown_fresh.rs"] pub(in crate::core::app) mod fresh;` in `shown_kept.rs`, and `shown_fresh.rs` holds `use super::Kept; … fn fresh_docs(d) -> Kept<docs::Docs> { Kept(d) }`. A child module sees the private field, so the doc claim "the compiler refuses `Kept(..)` in any other file" is false. In both, clippy is rc 0 and `only_the_start_builds_a_kept_pillar` passes. The only failure is "the section Cycles of tests/app-graph.md is not the graph of the code". After `ZENDO_UPDATE_GRAPH=1` all 600 tests pass. This is the S5c situation again. Control **Krename** (`use self::Kept as Fresh; … Fresh(d)`) fails as it should ("`Kept` renamed as `Fresh`"). | Run `constructions` on every file of the root, with allowed lines only for `keep_pillar` in `shown_kept.rs`. That costs nothing where the compiler already refuses, and it covers child modules. Also refuse in `shown_kept.rs` any `mod` but the `cfg(test)` tests. Make a `macro_rules!` (or any macro call) whose tokens name `Kept` an item, with a token walk like `names()`. Add both to the fixtures, and fix the module doc. | open |
| R4-3 | H1 (shared `4c5fd0bf`) | `crates/zendo-checks/tests/governance/tea_rules/shared.rs`: `Found`; module doc | medium | PILLAR-6; rule change 3 | Plants in `shared/backup_io.rs` each pass `cargo clippy -p zendo-base --all-targets -D warnings` (rc 0) and all 600 zendo-checks tests. The regenerated graph has no diff, so neither half of PILLAR-6 sees them. **SHconst**: `pub const PLANT_LOOK: fn(PathBuf, bool) -> Option<Cmd> = \|path, look\| look.then_some(Cmd::Look { path });`, a decision that builds a `Cmd`, outside any `fn`. **SHimplconst**: the same as an associated `const LOOK` of `impl Looker`. **SHdefault**: `pub struct Ask<A = Cmd>(pub A); pub fn plant_pick(look: bool, a: Ask, b: Ask) -> Ask { if look { a } else { b } }`, a message by another name through a default type argument. The same decision with `Cmd` in place of `Ask` is found. It also passes `the_model_holds_no_command`, because the field type is `A`. Control **SHnewtype** (`pub struct Ask(pub Cmd)`) is held by `the_model_holds_no_command` ("field _"). Note: the graph also misses all three, so this gap is older than the check. But the check is new in H1 and is the only holder after 12b. | Make a `const` or `static` (item, impl or trait) whose type or expression names a message an item, using the `Names` visitor on both. Make a generic parameter whose default names a message an item: "a message by another name" (`visit_type_param` default, in structs, enums, traits and impls). No `const` or default naming a message exists in `shared` today (grep), so a strict ban has no false positive. Add the forms to `a_model_and_a_decision_of_shared_are_found`, and make the doc say what holds. | open |
| R4-4 | H2 (`fb1b7586`) | `view.rs`: doc of `fn mut_app_functions` | low | — | The doc still says "or takes `&mut self` in an `impl` of `App`". The function now counts `&mut Self` anywhere in the signature, and also gives the rename and alias items. Also, `visit_use_rename` ignores `#[cfg(test)]` on a `use` outside a test module. That is a false positive in theory only, and nothing hits it today. | Update the doc with the R4-1 fix. Skip `unit_test` attributes on the rename. | goes to: handoff |

The low finding goes to the handoff by rule change 3. If R4-1 gets its fix round, it can ride along.

## Re-plants of the brief

| Plant | Result | Log |
| -- | -- | -- |
| Valias (`use crate::core::app::App as Model` + `fn plant_view_alias(m: &mut Model)`) | Clippy rc 0. Fails `the_view_takes_no_mut_app` ("src/core/ui/mod.rs: use App as Model"). | Valias |
| Vthis (`impl app::App { pub fn plant_view_this(this: &mut Self) }`) | Clippy rc 0. Fails `the_view_takes_no_mut_app` ("fn plant_view_this"). | Vthis |
| SHassoc (associated `type Ask = Cmd` + a builder) | Clippy rc 0. Fails `shared_holds_no_model` ("type Ask: a message by another name"). | SHassoc |
| S5c (`fresh_docs` building `Kept(d)` in `shown_kept.rs`) | Clippy rc 0. Fails `only_the_start_builds_a_kept_pillar` ("line 57: `Kept` built past `keep_pillar`") and the graph. | S5c |

## My forms

| Plant | Next to | Result | Log |
| -- | -- | -- | -- |
| Vassoc, Vref, Vborrow | R3-1 view | Pass everything (R4-1). Vborrow's first run hit the lint `absolute_paths` in my own text; rerun with a `use`. | Vassoc, Vref, Vborrow |
| SHconst, SHimplconst, SHdefault | R3-2 shared | Pass everything (R4-3) | SHconst, SHimplconst, SHdefault |
| SHnewtype | R3-2 shared | Held by `the_model_holds_no_command` | SHnewtype |
| Kmacro, Kchild | R3-3 Kept | Pass everything after the graph regeneration (R4-2) | Kmacro, Kchild |
| Krename | R3-3 Kept | Held (`Kept` renamed) | Krename |

After every plant the tree was clean (`status after revert: []`). The generator restores `tests/app-graph*`,
deletes a created file and drops its intent-to-add entry.

## Evidence

- **Full check of common.md on `ceb51b76`** (`full.log`, first run, no rerun, no crash):
  - clippy `--all-targets -D warnings`: rc 0;
  - nextest: 5788 passed, 14 skipped, rc 0;
  - `cargo test --doc`: rc 0;
  - fmt 1.100.1: rc 0;
  - `.githooks/baseline-check.sh --base 10f804a4`: rc 0;
  - tree clean.
- **`baseline-check --base 172b1108` on `10f804a4`** (checkout in my clone, `bc.log`): rc 0, 5 files. The clone
  was back at `ceb51b76` after, and clean.
- **No false positive.** `the_view_takes_no_mut_app`, `shared_holds_no_model` and
  `only_the_start_builds_a_kept_pillar` pass on the real tree.
- **Docs.**
  - ADR 0050 has 999 words after the front matter.
  - Its VIEW-1 and PILLAR-6 bullets match the code as written, but R4-1 and R4-3 show forms that the bullets'
    wording ("takes or gives `&mut App`", "decides nothing") covers and the checks miss.
  - The `shown_updates.rs` module doc is false for Kchild and Kmacro (R4-2).
- **Commits.**
  - All 10 messages of `418b3603..ceb51b76` pass `.githooks/commit-msg` (rc 0).
  - Author and committer are the user.
  - There is no Co-Authored-By line and no attribution word.
  - The diff adds no `testing` hook, no `cfg(test)` re-export, no `by_design` and no `Exception approved:`.
- **U10** is recorded as a follow-up for 12b and needs no code. Vborrow is a related generic form, but it is in the
  view check of this change, so it is part of R4-1 and not of U10.
