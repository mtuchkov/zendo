# Critic review: #301 group `sound` (commit 5eb38e30), round 1

Reviewer: a critic with a fresh context that did not write the change. Read-only review; no build
was run (a build ran at the same time).

## Verdict

**Accept.** The design is sound. Four low findings follow; all are comment or wording fixes and
none blocks.

## Answers to the questions of the brief

1. **A real component, and the root names no leaf type: yes.** `src/core/sound.rs` has a model
   (`Sound { attention, music }`, private fields, data only, MODEL-2), a `Msg` that wraps both
   children (COMP-5), its own `Out`, `Cmd` and `SafeCmd`, an `update` that only hands the content to
   the child and maps the outs (COMP-5, COMP-11), and a view (`Shown`, plain data, VIEW-1). Both
   internal edges are decided in `attention_msg` / `music_msg` (`Out::Call → music::Msg::Call`,
   `Out::Ring → attention::Msg::Ring`), so COMP-8 holds and COMP-10 justifies the group. No
   production file of `src/core/app` or `src/core/ui` names `core::attention` or `core::music` any
   more (grep is empty). Only the two root unit tests name `attention::SafeCmd` (F4).
2. **The forwarders: acceptable, not a §11 hidden read.** The constructors on `sound::Msg` are the
   group's own interface: they build its own `Msg`, and without them the root would have to name
   `attention::Msg` (COMP-2). The queries on `Sound` (`focused`, `since`, `blinking`, `fork_since`,
   `forks_since`) take `&self` and give std facts, so they are queries of the direct child (skill
   §4). Before, they were queries of the direct child `Attention`, which were already free, so no
   count drops through them. The iterator reads (`blinks()`, `forks()`) still count, now as
   `core::sound::Sound → core::attention::Attention (reads)`, and `graph_foreign_reads` stays 641.
   `Sound::attention()` / `music()` give `&Attention` / `&Music`, which is a read door. Only tests
   use them (unit tests and integration tests; the crate has no test feature that could gate them).
   The same pattern exists before: `query::attention` gave `&Attention`, and `docs.writer()` gives
   `&Writer`. This is not a regression, so I record it as no change needed.
3. **The leaf files stay at `core::attention` / `core::music`: right call.** The graph takes the
   component from the second path segment. Moving the files would fold the leaves into `sound` and
   drop numbers only because a type moved (skill §11). The component tree in `tests/app-graph.md`
   already shows `attention` and `music` with the parent `sound`.
4. **Behavior is unchanged.** The order of the focus messages stays (attention first, then music).
   The bell, the chime and the save paths map one to one onto the old root arms (`app/sound.rs` is
   the old `app/music.rs` arms plus the old `attention_msg` arms). The ATTN-* and LOFI-* tests keep
   their names and IDs and change only paths. `tests/snapshots/` has no change.
5. **Governance edits: no hidden lowering.** `core_source.rs` adds `sound` to `parents` and to the
   parent names in `names_a_neighbor`. This matches the precedent of agent, docs and jobs:
   `component_neighbors` is a hard 0, so no number goes down. The second list is even stricter: a
   leaf that names `core::sound` now counts. The exemption covers all of `sound.rs` by name, as it
   does for the other parents; this is acceptable here. `core_update.rs` only merges the reasons
   "Attention" and "Music" into "Sound", and removes the now-unused `WHY_EVENT`. `NAMED` is an array
   length, not a baseline number. `graph-baseline.toml` changes only the reason text of
   `Msg::Focus` (`attention` → `sound`), which is accurate, and lowers
   `tea_edges_through_the_root` from 82 to 80 for the two real internal edges.
6. **Limits, tests and attribution.** `sound.rs` has 255 lines, `sound_tests.rs` 197 and
   `app/sound.rs` 51. Each function has well under 70 lines. The tests of the group follow COMP-4
   (model plus message → model, commands through `Out::Ask`, out-messages), and each internal edge
   has a test that names COMP-8 and the behavior IDs. I cannot check from one commit that the tests
   came first; the implementer reports that both arms were broken on purpose and the edge tests
   failed. The commit names no AI tool and has no `Co-Authored-By` line.
7. **Docs.** No spec or internals doc names the root as the router of these leaves, so no
   reference update is required. ADR 0042 (approved) names `SafeCmd::Attention(Ring)` and
   `app/attention.rs`. It records the decision of its time, and its rule does not change, so no
   change is needed. `docs/milestones/legacy-io-and-seam.md` (`attention_msg` in
   `perform_tests.rs`) is the history of a past milestone, so no change is needed.
   `docs/zendo/internals/layout-and-mouse.md:44` has `Msg::Music(Toggle)` as pseudocode that
   mirrors the book chapter. Leave it, so that it stays the same as
   `docs/book/06-layout-and-mouse.md`, which changes only with the permission of the user.

## Findings

| # | Location | Severity | Requirement | Problem | Suggested fix | Outcome |
|---|----------|----------|-------------|---------|---------------|---------|
| F1 | `src/core/music_tests.rs:161-162` | low | — | The comment says "which the root wraps in its `Cmd::Music`". The root has no `Cmd::Music` any more: the group wraps the command in `sound::Cmd::Music`, and the root wraps that in `Cmd::Sound`. | Write: "which its group, the sound, wraps in its `Cmd::Music`, and the root in `Cmd::Sound`". | open |
| F2 | `src/core/music.rs:4` | low | — | The new doc line has 141 characters, so the module comment is no longer wrapped at 100 like its neighbors. rustfmt does not reflow comments, so the format check passes anyway. | Re-wrap lines 3-5 at 100 columns. | open |
| F3 | `src/core/app/step.rs:165-167` | low | — | The comment above `Msg::Version` still lists "the music" among the services whose messages follow. `Msg::Music` is gone, and the music now arrives through `Msg::Sound`, a few lines above. | Remove "the music," from that list, or move the mention to the `Msg::Sound` arm. | open |
| F4 | `src/core/sound.rs:21-22`; `src/core/app/cmd_order_tests.rs:186,202`, `src/core/app/task_tests.rs:6,25` | low | COMP-2 (wording, tests) | The doc of `sound::Msg` says that the root "names no type of a child". The root names `sound::Msg`, which belongs to its child; the type it does not name belongs to a grandchild. Also, the two root unit tests build `attention::SafeCmd::Ring` and so still name a type of a grandchild (this is the item that `tea_components_without_alone_test` now lists for `core/root`; the count does not change). | Change the doc to "names no type of a child of the group (COMP-2)". Optionally, take the bell command from the group in those tests, for example from `Sound::update(Msg::Music(music::Msg::Call))` or a small `sound::SafeCmd::ring()` helper, so that root tests name no grandchild. | open |
| F5 | `src/core/sound.rs:154-162` (`attention()`, `music()`) | info | MODEL-2, skill §4 | These public accessors give the child models. Only tests use them, but nothing enforces that. | No change needed (precedent `query::attention`, `docs.writer()`; integration tests need them, and there is no test feature). If a later pass adds a check, a production caller of either accessor should fail it. | no change needed |
