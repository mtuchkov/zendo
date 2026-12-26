# Critic of R1 part H: H1 round 2 and H2 round 3 (critic round 2 of H1, round 3 of H2)

Change: H1 `git diff e6da88ed 58ec51f3` (H1-1..H1-6 of `critic-r1h1.md`), H2 `git diff 2f1a0f26 aeceb09c`
(findings 1-4 of `critic-r1h2b.md`), and the split `99462ade` (the narrowing) before `aeceb09c` (the
removal). Checked in the clone `/data0/tmp-s4/s6/crit-r1h3` at `aeceb09c`, target `crit-r1h3-target`
(deleted at the end). Logs: `/data0/tmp-s4/s6/crit-r1h3-logs/` (plants in `plants/<id>.diff` and
`plants/<id>.log`, generator `/data0/tmp-s4/s6/crit-r1h3-tools/plants.py`).

## Verdict

**Changes requested: 3 medium findings, 0 low.** Every re-plant that the brief names fails as
claimed. The full check is green. The split is clean, and each commit up to `99462ade` passes on
its own. But three new forms of my own, one next to each of three new checks, pass the strict
check and every number of the graph:

- R3-1 (H2, the view check): `&mut App` under a rename, or as `this: &mut Self` of an `impl App`.
- R3-2 (H1-4, the shared check): a message under an associated type.
- R3-3 (H1-3, the one constructor): a second constructor inside `shown_kept.rs`.

By the rules each one is at least medium, so each gets a fix round. H1 is in round 2 and H2 is in
round 3, so both still allow a round.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- | -- |
| R3-1 | `crates/zendo-checks/tests/governance/tea_rules/view.rs`: `MutApp`, `Found::signature`; the doc of `view.rs`; the VIEW-1 bullet of ADR 0050 | medium | VIEW-1; rule change 3 | `MutApp` knows `App` only by the last segment of a path, and `Self` counts only as a receiver. Two plants in `ui/mod.rs` each pass `cargo clippy -p zendo-core --all-targets -D warnings` (rc 0) and **all 600 zendo-checks tests, the graph included**. **Valias**: `use crate::core::app::App as Model; pub fn plant_view_alias(m: &mut Model) -> bool` (`plants/Valias.log`). **Vthis**: `impl app::App { pub fn plant_view_this(this: &mut Self) -> bool }` (`plants/Vthis.log`). This is the same gap as H1-4 in `shared`. The doc says "no function of `core/ui` … takes or gives `&mut App`, also as `&mut self` of an `impl App`". No rename or alias of `App` exists today in `core/ui`, or as `App as` anywhere in the core (grep), so a strict ban has no false positive. | In an `impl App`, count a `Self` behind `&mut` anywhere in the signature, not only as the receiver. Make a `use … App as X` rename, and a `type X = …` alias that names `App`, an item in each file that the check reads (as `shared.rs` does). Add both forms to `a_function_of_the_view_with_mut_app_is_found`. | open |
| R3-2 | `tea_rules/shared.rs`: `Found` (`visit_item_type`, `visit_use_rename`) | medium | PILLAR-6; rule change 3; H1-4 | The H1-4 fix covers a `use … as` rename and a free `type` alias, but not an associated type. **SHassoc**, in `shared/backup_io.rs`: `pub trait Asker { type Ask; fn plant_look(&self, path: PathBuf, look: bool) -> Option<Self::Ask>; } pub struct Looker; impl Asker for Looker { type Ask = Cmd; fn plant_look(..) -> Option<Self::Ask> { look.then_some(Self::Ask::Look { path }) } }`. It builds and gives a `Cmd`, which is a decision. `cargo clippy -p zendo-base --all-targets -D warnings` gives rc 0. **All 600 zendo-checks tests pass**: `shared_holds_no_model`, and also the graph half (`shared_holds_no_model_and_no_decision`, `the_graph_keeps_the_pillars`, the numbers) (`plants/SHassoc.log`). Both halves miss it, so nothing is left to hold it after 12b. | Make an associated type that names a message an item, "a message by another name": `visit_impl_item_type`, and the default of `visit_trait_item_type`. Add `impl T for X { type A = Cmd; }` to the fixture. | open |
| R3-3 | `crates/zendo-core/src/core/app/shown_kept.rs`; `crates/zendo-checks/tests/governance/shown_updates.rs` `builders_past_the_start` and the module doc | medium | D-R1-2; F2/H1-3; rule change 3 | The fix makes the tuple field private to `shown_kept.rs`. The doc then claims that `keep_pillar` is "its one constructor … the compiler refuses any other way". That holds outside the file, but any function in `shown_kept.rs` can still write `Kept(value)`, and the check counts only the name `keep_pillar`. **S5c**: in `shown_kept.rs`, `pub(in crate::core::app) fn fresh_docs(d: docs::Docs) -> Kept<docs::Docs> { Kept(d) }`; in `new_loaded.rs`, `app.docs = shown::kept::fresh_docs(docs::Docs::default());`. Clippy rc 0. `shown_updates` passes. The only failure is "the section Cycles of tests/app-graph.md is not the graph of the code" (`plants/S5c.log`). With `ZENDO_UPDATE_GRAPH=1` all 600 zendo-checks tests pass (`plants/S5cRegen.log`). This is the S5 situation of H1-3, moved one file down. | In `shown_kept.rs`, make each tuple-constructor call `Kept(..)` outside `fn keep_pillar` an item. Or let the file hold no free function but `keep_pillar`. Add S5c to the fixtures, and make the doc say what the check holds. | open |

### Outside the change (no finding of this round; for the open follow-ups of 12b)

I tried a blanket impl as a control. In `new_loaded.rs`:
`impl<T: Deref<Target = docs::Docs>> Typed for T { fn typed(&self) -> Option<docs::Msg> { if self.writing() … } }`,
called as `app.docs.typed()`. `shown_updates` passes, every graph number passes, and only the Cycles
section of the report differs (`plants/Kblanket2.log`).

The same decision as a plain root function, `fn typed(d: &docs::Docs)`, raises
`graph_decisions_outside_owner` 127 → 128 (`plants/Kfree.log`). As a generic free function,
`fn typed<D: Deref<Target = docs::Docs>>(d: &D)`, it passes everything, Cycles included
(`plants/Kgeneric.log`).

So the graph does not type a decision made through a generic parameter. That gap is older than this
change and has nothing to do with `Kept`. The `Kept` check holds what it claims: a block whose type
names `Kept`. I record it for the open follow-ups of 12b, where the graph goes. It is not a finding
on H1.

## Re-plants of the brief

| Plant | Result | Log |
| -- | -- | -- |
| K1 (`_` parameter, an expression forwarded) in `shown_kept.rs` | Clippy rc 0. Fails `only_the_start_builds_a_kept_pillar` ("fn update on a kept pillar") and `code_on_a_kept_pillar_past_the_forwards_is_found`. | K1 |
| K3 (`impl Typed for &shown::Kept<docs::Docs>`) | Clippy rc 0. Fails `only_the_start_builds_a_kept_pillar` ("fn typed on a kept pillar") and the graph. | K3 |
| K2b (a local trait `Deref` for `Kept<docs::Docs>`) | Fails `only_the_start_builds_a_kept_pillar` ("fn deref on a kept pillar"). Clippy failed only on `absolute_paths` in my plant's own text. | K2b |
| S5 `Kept(d)` in `shown.rs` | E0423 "cannot initialize a tuple struct which contains private fields". | S5a |
| S5 `Kept::of(d)` in `shown.rs` | E0599, no `of`. | S5b |
| SH1 (`use self::Cmd as Ask` + a builder) | Clippy rc 0. Fails `shared_holds_no_model` ("use Cmd as Ask: a message by another name") and the graph. | SH1 |
| SH1 with `pub type Asked = Cmd;` | Clippy rc 0. Fails `shared_holds_no_model` ("type Asked: a message by another name"). | SHalias |
| M3 (`visit_expr_struct` off) | Fails `a_model_and_a_decision_of_shared_are_found`. | M3 |
| M1 (size guard of `draw_screen` off) | Fails `a_frame_of_another_size_than_the_model_stays_empty`. | M1 |
| `plant_view_self` (`&mut self` of `impl app::App`) in ui | Clippy rc 0. Fails `the_view_takes_no_mut_app`. | Vself |
| `plant_view_hook` (`cfg(any(test, feature = "testing"))`) in ui | Clippy rc 0. Fails `the_view_takes_no_mut_app`. | Vhook |
| `draw_plant(app: &mut App)` in `core/app/info.rs` | Clippy rc 0. Fails `the_view_takes_no_mut_app` ("src/core/app/info.rs: fn draw_plant"). | Vdraw |
| From `tests/sessions_term`: `recap_now`, `attach_pasted_image`, `drop_old_review`, `chat::ask`, `work::review_key` | E0603 ×4, E0425 for `review_key`. | Handlers |

My own forms: Valias and Vthis (R3-1), SHassoc (R3-2), S5c (R3-3), and the control plants
Kblanket2, Kfree and Kgeneric (outside the change). After every plant the tree was clean
(`status after revert: []`). The graph regeneration of S5cRegen also wrote `tests/app-graph-top.dot`.
I restored that file from `HEAD` with `git show HEAD:… > file`, and the tree was clean after.

## The narrowing and the split

- **Scan of the public rest.** I listed every unrestricted `pub fn` of `core/app` whose signature has
  `&mut App`, `Commands` or `&mut self`, and checked the visibility of each module. All of them sit in
  `pub(in crate::core)` or private modules, or are model `update`s, `Commands::push`/`copy`,
  `step::update`, `testing.rs`, `flash_red` or `flash_each`. The `chat` re-exports are
  `pub(in crate::core)`, `chat::{asks, inputs}` are private, and `work` gives on only `review_of`.
  The claim of `99462ade`, the ADR and U8 matches the code.
- **The split.** `99462ade` holds only visibility changes and `#[cfg(test)]` on `step::run`, which
  D-RH11 accepted earlier. `aeceb09c` holds only the removal. The tree of `aeceb09c` equals that of the
  intermediate tip `2c8e139a`: `git diff 2c8e139a aeceb09c` is empty in my clone.
- **ADR at `a723abea` ahead of `99462ade`.** Acceptable as the next commit, not a finding. The message
  of `a723abea` says "The documents describe the state after the removal of 12a.3". That state comes
  after `99462ade`, and the same commit already names `tea_rules` in place of files that exist until
  `aeceb09c`. The docs commit describes the end of the part throughout. The message of `99462ade`
  ("ADR 0050 says that the compiler holds … but many handlers … were `pub`") also states the order
  correctly.
- **A message nit (no finding).** The message of `aeceb09c` says that `baseline-check` passes
  "against the 12a.4 commit". That is still true, and I also ran it against `99462ade` and it passes.

## Evidence

- **Full check of common.md on `aeceb09c`** (`full.log`, first run, no rerun, no crash):
  - clippy `--all-targets -D warnings`: rc 0;
  - nextest: 5788 passed, 14 skipped, rc 0;
  - `cargo test --doc`: rc 0;
  - fmt 1.100.1: rc 0;
  - `.githooks/baseline-check.sh --base 99462ade`: rc 0 (4 files);
  - tree clean.
- **`99462ade` on its own** (`cheap-99462ade.log`):
  - `cargo check --all-targets`: rc 0;
  - fmt: rc 0;
  - nextest `-p zendo-core`: 1711 passed;
  - nextest `-p zendo-checks`: 627 passed, so the graph matches the code and the claim "no graph
    change" holds;
  - `baseline-check --base 172b1108`: rc 0 (5 files).
- **The other middle commits** (`percommit.log`). Each of `380e0b43`, `d51f3c32`, `42aa3544`,
  `6f12af58`, `b26051fb`, `58ec51f3`, `a723abea` and `2d005e5e` passes all of these:
  - `cargo check --all-targets`: rc 0;
  - fmt: rc 0;
  - nextest `-p zendo-checks`: 620 / 620 / 620 / 621 / 623 / 625 / 625 / 627 passed;
  - `baseline-check --base 172b1108`: rc 0.

  At `380e0b43`, `6f12af58` and `2d005e5e`, nextest `-p zendo-core` also passes (1708 / 1708 /
  1711). The graph test passes at each commit, so the graph is regenerated wherever the code
  changed it.
- **Read-only look at `r1j`.** To find the object `2c8e139a` I ran `git cat-file -t` and
  `git diff --stat` in `/data0/tmp-s4/s6/r1j`. Both only read; nothing there changed. The comparison
  above was then made in my clone.
- **Commits.**
  - All 10 messages of `418b3603..aeceb09c` pass `.githooks/commit-msg` (rc 0).
  - Author and committer are the user.
  - There is no Co-Authored-By line and no attribution word.
- **No new door.** The diff `418b3603..aeceb09c` adds:
  - no `testing` hook;
  - no `cfg(test)` re-export, and its only new `#[cfg(test)]` in code is `step::run`
    (D-RH11, accepted);
  - no exception, no `by_design` and no `Exception approved:`.

  `governance_exceptions` goes 82 → 81 and `graph_cross_edges` 1168 → 1167. No baseline number
  rises. There is no change of `Cargo.toml`, `docs/book`, `project-structure.toml`,
  `tests/snapshots` or `.agents`.
