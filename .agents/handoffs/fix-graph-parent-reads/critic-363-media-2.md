---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-media, round 1 fixes 38cd5d65 and 8e07dad6; skim of refactor/tea-middle-way..8e07dad6 (#363 step 2, the Media pillar)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the round 1 fixes of the Media move (#363 step 2)

The review checks whether 38cd5d65 (tests and guard of the pillar rule) and 8e07dad6 (doc edits)
fix R-1 to R-7 of `critic-363-media-1.md`, runs the mutants of the new tests, and checks the doc
edits against AGENTS.md (Documentation), the specification template and `tests/traceability.rs`.
The code fix is sound: every mutant is killed. The doc fix of R-2 states a wrong fact, and the
edit that made room for it moved the retired-ID reasons out of the format that the template
prescribes. Verdict: **REJECT** until R2-1 and R2-2 are fixed; R2-3 should go in the same round.

## Scope

Reviewed: `git show` of 38cd5d65 and 8e07dad6; `tests/governance/pillars.rs`,
`pillars_tests.rs`, the new tests in `app_graph.rs`, `core_source.rs`, `core_update.rs`;
`core_update::Models`, `test_folder::own`; `docs/zendo/internals/pillars.md` and
`docs/milestones/pillars-move.md` before and after, word counts by the algorithm of
`doc_limits.rs`; `docs/guides/templates/specification.md`; the `Retired` parsing of
`traceability.rs`; the handoff and the structure diff; a skim of the whole range
`refactor/tea-middle-way..8e07dad6` (`core_source` `owner`/`component_files`/`names_a_neighbor`,
`tea::enum_of`, stale paths in the handoff and the specs).

Not reviewed: full clippy, nextest and doc tests (the caller's full check). R-8 of round 1 (the
coordinator's).

## Round 1 findings

| Round 1 | State | Evidence |
| ------- | ----- | -------- |
| R-1 | fixed | Mutant `declared` returns an empty set: 6 tests fail (`the_groups_are_the_module_…`, `the_media_pillar_has_the_attention_and_the_music`, `a_visible_module_of_a_pillar_is_a_component`, `the_children_of_a_pillar_are_components_of_their_own`, `the_neighbors_of_a_child_of_a_pillar_are_checked`, `the_numbers_of_the_graph_…`). |
| R-2 | not fixed | The open point exists and no requirement or term text changed, but it says Screen and input gets no group; the milestone (`pillars-move.md:47`) gives Screen the group `look`, and the root also holds `base_pick` of Documents (R2-1). |
| R-3 | fixed | `pub(self)`/`pub(in self)` are private; mutant "`Restricted` always visible" fails `a_visible_module_of_a_pillar_is_a_component`; mutant "guard returns nothing" fails `a_private_module_with_a_model_fails_the_guard`; on the real tree `mod music;`, `pub(self) mod music;` and `mod attention;` each fail `a_pillar_declares_each_component_visibly`, naming the module. The stated convention has a gap (R2-3). |
| R-4 | fixed | The item now states the decided rule and drops the old default; milestone 997 words. |
| R-5 | fixed | Module doc of `pillars.rs:11-13`. |
| R-6 | fixed | `pillars-structure.diff:2` says 2026-12-22. |
| R-7 | fixed | Handoff lines 186 and 197; no other stale `core/sound` or `runtime/music` path in the handoff body that describes the current state. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R2-1 | medium | `docs/zendo/internals/pillars.md:112` | The new open point says "Screen and input and Machine setup get no group", but the milestone gives Screen and input the group `look` and keeps the root as the parent of `base_pick` (Documents), `copies`, `status` and the rest; its "Default: reword after the user's review" is no default answer. | PILLAR-4 | |
| R2-2 | medium | `docs/zendo/internals/pillars.md:103`, `:8` | To stay at 1,000 words, the reasons of the retired IDs and "Retired identifiers are never reused." moved from the body into the front-matter `note`, which `doc_limits` does not count; the template prescribes `Retired in revision [N]: [IDs, with the reason]. Retired identifiers are never reused.` in the body. Traceability still passes. | AGENTS.md Documentation (template format, word limit) | |
| R2-3 | medium | `tests/governance/pillars.rs:3-10`, `pillars_tests.rs:49-51` | The doc says the criterion is "visible outside it ... as rustc takes it" and the convention is "`pub(super)` or wider", but `outside` counts `pub(in crate::core::<pillar>) mod x;` as a component though rustc takes it as private there; the Terms of the spec make exactly that visibility the target for items only the pillar uses (guard 1), and `pub(super)` is "visible to the whole layer", so the stated convention steers step 3 against PILLAR-4. | PILLAR-4, COMP-2 | |
| R2-4 | low | `docs/zendo/internals/pillars.md:32-33` | "the root, `src/core/app` and `src/core/ui`, their common parent" now reads as the common parent of the pillars and `shared`; the old text said of the pillars. | - | |
| R2-5 | low | `docs/zendo/internals/pillars.md:35-39` | "the platform, `src/runtime/platform`, of no pillar: the engine, …" is hard to parse, and "only the user adds a pillar, as a new folder" drops the reason ("a new pillar is a new folder, so only the user adds it"). Meaning is kept, readability is lower. | - | |
| R2-6 | low | `docs/zendo/internals/pillars.md:4`, `:8` | The front matter keeps `date: "2026-12-22"` and the note records no change of 2026-12-23 (the new open point). | - | |

### R2-1: the open point names the wrong pillars

Suggested fix: state the fact without naming pillars wrongly, for example "The root holds the
model of each module of a pillar that has no group parent, such as `base_pick`, `copies`,
`status` and the modules of Machine setup (ADR 0048 rule 3, the milestone), unlike PILLAR-4 and
the term of the interface. Default: PILLAR-4 and the term name the models of the pillar, not one
model." Keep the requirement text unchanged and list it as a gate of the final review.

### R2-2: the retired line

Suggested fix: restore the template line in the body (reasons and the sentence) and find the 12
words elsewhere: shorten the new open point (R2-1 rewrite), or split per the Keep the Altitude
rule (the spec is at 998 words and every next open point will meet the same wall). Do not use the
front matter as overflow for body content.

### R2-3: the convention of the visibility

Suggested fix: state the convention as "a child component is declared with a restricted or public
visibility other than `pub(self)`: `pub(in crate::core::<pillar>) mod` (what guard 1 asks) or
wider"; say that `outside` keeps `pub(in crate::core::<pillar>)` a component on purpose though
rustc takes it as private in that `mod.rs`; change the guard message the same way; add
`pub(in crate::core::p) mod g;` to `a_visible_module_of_a_pillar_is_a_component` to pin it.

### R2-4: the common parent

Suggested fix: "…and the root, `src/core/app` and `src/core/ui`, the common parent of the
pillars (COMP-3, COMP-7)."

### R2-5: the runtime and folder sentences

Suggested fix: "The runtime is a thin handler for each pillar and the platform,
`src/runtime/platform`, which belongs to no pillar: …"; keep "so only the user adds it" if the
words allow.

### R2-6: the date of the change

Suggested fix: set `date` to 2026-12-23, or add the open point to the note.

## Checks run

In an archive of 8e07dad6 at `/data0/tmp-s4/critic-363m2` (own target, incremental off):

- `cargo test --test governance -- pillars core_source core_update app_graph doc_limits
  traceability code_size handoffs`: all pass on the tree as committed.
- Mutant `declared` returns an empty set: 6 fail (list in R-1 above).
- Mutant `hidden_components` returns nothing: `a_private_module_with_a_model_fails_the_guard`
  fails.
- Mutant `outside` takes every `pub(in …)` as visible: `a_visible_module_of_a_pillar_is_a_component`
  fails.
- Real tree `mod music;` / `pub(self) mod music;`: the guard, `the_media_pillar_…`, the graph
  test, `core_update` and `core_source` tests and the graph baseline fail (6). `mod attention;`:
  the guard fails naming `src/core/media/mod.rs: mod attention`.
- Real tree `pub(in crate::core::media) mod music;`: all pass (basis of R2-3).
- Word counts (doc_limits algorithm): spec 997 → 998, milestone 994 → 997.

## Follow-up

None yet.
