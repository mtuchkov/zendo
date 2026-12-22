# Critic review: #301 group `code` (`codenav`), round 1

Reviewer: a critic with a fresh context that did not write the change. Read-only review of commit
fae37f2b on `refactor/group-code` (base `refactor/group-exit`). No cargo run. No file changed but
this one. Sources: `git show fae37f2b`, the items of the keys in `tests/app-graph.md` before and
after, `.skills/tea-component/SKILL.md` §8 and §11, and the reviews of `sound`, `look` and `exit`.

## Verdict

**Accept.** The group is a real component. It decides both internal edges itself, and behavior
stays the same. The keys are honest. One condition, F1: the PR body must say that the drops of
`graph_core_cross_edges` and part of `graph_foreign_reads` come from the move into `shared`. The
implementer report credits them to the group's view. F2 to F4 are small. None of them blocks.

## Answers to the questions

1. **Real component, COMP-2, internal edges, kept pairs.** `CodeNav { lsp, nav }` owns both models.
   It wraps their messages and decides inside `update` every route that the root used to make:
   - the cancel at the server (`nav_msg` `Cancelled(true)`, `hover_out`, `occ_out`);
   - the request followed by its wait (`ask`, `call`, `hover`, `comments_out`);
   - the answer of each kind (`answered`).

   `lsp → nav` and `nav → lsp` are gone from the key for that reason. The non-test code of the root
   (`src/core/app`, `src/core/ui`) names no type of `lsp` or `nav`; I grepped for it. Only
   `code_hover_tests.rs` still does (F4). The four kept pairs are honest, and each one is stated
   (the `codenav.rs` module doc, `Taken`, `app/codenav.rs`):
   - `Locate`: the hover needs the current `Here` (scroll, `fit::text_width`). Only the root
     measures it, and only on this out (BUDGET-1).
   - `Look`: the name under the cursor comes from the note pane.
   - `Hovered`: the root lays the markdown at the width of the hover and the language of the file.
     The answer must also be compared with the `Here` of now, which only the root has.
   - `Tokens`: the root adds the text that the note pane holds.

   These pairs have the same shape as `Place`/`Placed` and `Settle`/`settled` of `leaving`. The
   reason to keep `link_open` as a leaf holds: the name under the cursor and the LSP-17 follow
   before the request are root facts.

2. **The move to `shared`.** It is real shared vocabulary, not a drop that exists only because a
   type left a module. Each moved type crosses the boundary between the root and the group:
   - the root measures `Spot`, `Here`, `Name` and `At` and puts them in messages, and the group
     compares them;
   - the root draws `Shown`, `Mark` and `Shows` from the views.

   None of these types holds model state. The shape is the same as `shared::input_view`: data of a
   grandchild's view that a group passes on. `Focused` → `shared::Focus` also removes a duplicate
   enum and the `match` in `spot()`. Without the move, the root would have to name grandchild
   types (against COMP-2), or the group would need copies of them.

   What the keys would be without the move (from the item diff):
   - `graph_core_cross_edges`: 5 of the 13 removed items exist only because of the move:
     - `code_nav::hover::fn → nav::hover::Here (reads)`
     - `… → nav::hover::Shown (uses)`
     - `code_nav::occurrences::fn → nav::occ::At (reads)`
     - `app::lsp::fn → lsp::shows::Shows (uses)`
     - `ui::tab_row::fn → lsp::shows::Shows (uses)`

     So the key would stay at **808** at best. It would probably go higher, because the root's uses
     of `Spot`, `Name` and `Mark` were free only as plain data of the *direct* child.
   - `graph_foreign_reads`: 2 of the 8 removed items depend on the move (`hover::fn →
     nav::hover::Here`, `occurrences::fn → nav::occ::At`). The key would be **637** at best, not
     635.
   - `tea_edges_through_the_root`: does not depend on the move (62 either way).

   So the whole −5 of `graph_core_cross_edges` and 2 of the −3 of `graph_foreign_reads` come from
   the move. The report says that they come from "the root reads the group's view and queries in
   place of … occ::At, hover::Here, lsp::Shows". That is not exact (F1). A cost of the move to
   state: in `app-graph.md`, the cohesion of `nav` drops from 0.86 to 0.48 (`hover` from 0.95 to
   0.30). This is a metric effect, not a defect.

3. **The −2 pointer pairs.** Honest, and consistent with §11. The old `hover_msg` decided the
   pointer inside `matches!(out, Out::Closed { .. })`, a form that §11 names as hidden. The graph
   therefore credited `pointer_msg` to the outer arm of each caller (`key_seq`, `link_open`). Those
   pairs were artifacts. The real route was nav → pointer. Now `code_msg` has real arms for
   `Out::HoverClosed` and `Out::Scrolled`, so the key shows `codenav → pointer`, which is the true
   origin. The route moved out of a hidden form into a visible one, the opposite of what §11
   forbids.

4. **Behavior.** I compared each moved route with the old code. They are the same:
   - cancel, then ask, then wait;
   - `Answer` with the `Spot` of the answer;
   - `Due` → `Ask`: `Follow` keeps the rest only where `rest.at == here`, so the `Here` that
     `Out::Ask` carries is the `here(app)` that the old code computed;
   - the readiness checks;
   - `ask_calls` → `call`;
   - `occ`/`comments` asks.

   `to.here.doc` is `opening.or(current)`, where the old code used `current`. Every path that asks
   is gated by `served()`, which requires `opening.is_none()`, so the two are the same. No test was
   removed. The NAV and FILES-119/120 IDs stay. No snapshot changed. The changes to the child APIs
   are small and documented. `the_place_of_a_call_counts_for_its_name_in_its_text` lost the
   explicit `version: Some(7)`, but lines 88–95 still verify that the first text counts.

   **Cost:** `code_msg` now computes `spot(app)` for every group message: about 6–8 per step, one
   per mouse move, and one per server news. Each `spot()` reads a few borrowed fields and clones
   one `PathBuf` (about 100 ns). That is nothing against the 8 ms of BUDGET-1. The costly `here()`
   (`fit::text_width`) still runs only on `Locate`. `leaving_msg` does the same with
   `background::terminals(app)`. No change needed.

5. **`nav_msg` and limits.**
   - The `Counts`/`Call` arm is explicit but has no comment (F2).
   - `Msg::News` lost the old `debug_assert` (F3).
   - Limits: `codenav.rs` has 297 lines and `msgs.rs` 270. Every function is under 70 lines. The
     files that were over the limit before (`perform.rs`, `services.rs`, `find.rs`, `new.rs`)
     count lines of code, and the implementer's check passed.
   - The COMP-4 tests in `codenav_tests.rs` give the group a message and check its outs. Each one
     fails if the group drops its route (no cancel sent, no `Places`, no Hover/Highlights/Tokens/
     Calls request, no marks).
   - No AI attribution. The only "Claude" matches are `Focus::Claude`.
   - Docs are references only: the milestone (`Msg::Code`) and the SKILL §8 example, which is fine.
     It still names the same rule, now with the real path through a group. I found no stale
     `Msg::Lsp`, `Cmd::Lsp`, `app.lsp` or `app.nav` in `docs/`.
   - Governance: `NAMED` stays at 33 (`Lsp` → `Code`), and no exception was added.

## Findings

| # | Location | Severity | Requirement | Problem | Suggested fix | Outcome |
|---|----------|----------|-------------|---------|---------------|---------|
| F1 | PR body / implementer report, "Keys" | medium | SKILL §11 (say why a count drops) | The report credits the drops of `graph_core_cross_edges` (−5) and `graph_foreign_reads` (−3) to the root reading the group's view and queries. In fact the whole −5 and 2 of the −3 come from moving the plain types to `shared` (items listed in answer 2). Without the move the keys would be 808 (or more) and 637. The move is legitimate, but the attribution is wrong. | In the PR body, list the 5 cross edges and the 2 foreign reads that disappear because `Here`, `Shown`, `At` and `Shows` moved to `shared`. Say why they are shared vocabulary (root ↔ group boundary, input_view precedent), and say that the cohesion of `nav` drops (0.86 → 0.48) as a metric effect. | open |
| F2 | `src/core/codenav.rs:133-136` (`nav_msg`), `:160-162` (`call`) | low | SKILL §11, "no arm drops one" | `nav::Out::Counts(_)` and `nav::Out::Call(_)` are dropped in an arm with no comment. The reason is that the group sends `Answer` and `Call` itself (`answered`, `call`) and never through `nav_msg`, but a reader cannot see that. Also, `Msg::Call { call: nav::Msg, .. }` takes any `nav::Msg`, and `call` drops every out that is not `Call`. | Add a comment and a `debug_assert!` ("only `answered` and `call` send `Answer` and `Call`") to that arm. Better: make `Msg::Call` carry `(path, line, range)` and build `nav::Msg::Call` inside the group, so that the `let … else` cannot drop anything. | open |
| F3 | `src/core/codenav.rs:63` (`Msg::News`) | low | — | `drop(self.servers(..))` drops an `Asked` with no check. The old `app::lsp::lsp_news` asserted that news sends no request, as `cancel` still does here. | `let asked = self.servers(..); debug_assert!(asked.is_none(), "news of the servers sends no request");` | open |
| F4 | `src/core/app/code_hover_tests.rs:6,29-32` | low | COMP-2, COMP-4 (spirit) | A root test names the grandchild types `nav::Msg::Hover` and `hover::Msg::{Asked, Answer, Step}`, and builds `Msg::Nav(..)` by hand. The graph does not see tests, but this test now depends on the inside of the group. | Use the group's constructors where they exist (`Msg::hover_step()`, `Msg::hovered(..)`). For `Asked`, either a small test constructor of `codenav::Msg`, or accept it and say so in the PR. Optional. | open |
