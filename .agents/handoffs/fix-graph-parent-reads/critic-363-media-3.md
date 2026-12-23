---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-media, round 2 fixes 70017479; skim of refactor/tea-middle-way..70017479 (PR #428, #363 step 2, the Media pillar)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the round 2 fixes of the Media move (#363 step 2)

The review checks whether 70017479 fixes R2-1 to R2-6 of `critic-363-media-2.md`, compares the
specification at 8e07dad6 and at 70017479 sentence by sentence, runs the doc, traceability and
pillar checks and one mutant of the new test line, and skims the whole range of PR #428. Five of
the six findings are fixed and the word trims keep every requirement, term, acceptance test and
open point. The new open point still states an incomplete fact: the root also holds the model of
`link_open`, a module of Documents. Verdict: **REJECT** until R3-1 is fixed, a fix of one word that
fits in the budget (999 to 1,000 words).

## Scope

Reviewed: `git show 70017479`; `docs/zendo/internals/pillars.md` at 8e07dad6 and 70017479 (word
diff and full text); `tests/governance/pillars.rs` and `pillars_tests.rs`; the `App` struct
(`src/core/app/mod.rs:162`) and the group models `Docs`, `Agent`, `CodeNav`, `Look`, `Sound`
against the milestone plan of the moves; ADR 0048 rule 3; the specification template (retired
line); the `Retired` parsing of `tests/governance/traceability.rs`; the word count of
`tests/governance/doc_limits.rs`; a skim of `refactor/tea-middle-way..70017479`
(`src/core/media/mod.rs`, `src/runtime/media/mod.rs`, `src/core/mod.rs`, `src/runtime/mod.rs`,
`project-structure.toml`, the milestone, the handoff, the uses of `core::media::*` outside the
pillar, the versions of `Cargo.toml` under ADR 0041).

Not reviewed: full clippy, nextest and doc tests (the caller's full check); R-8 of round 1 (the
coordinator's gate).

## Round 2 findings

| Round 2 | State | Evidence |
| ------- | ----- | -------- |
| R2-1 | not fixed | The open point no longer names pillars wrongly and has a default, but its list of the models that the root holds omits `link_open` (Documents), which `App` holds (`src/core/app/mod.rs:31`, field `link_open: LinkOpen`, a model with `update` at `src/core/link_open.rs:158`) and `Docs` does not (R3-1). The default only partly states the conflict (R3-2). |
| R2-2 | fixed | `pillars.md:102-103`: "Retired in revision 2: PILLAR-2 (PILLAR-1 checks the folder), PILLAR-3 (CORE-1 covers it). Retired identifiers are never reused." is the template form (`specification.md:74`); the note keeps only a summary. Both IDs are on the first line, which `traceability.rs:107` reads. |
| R2-3 | fixed | `pillars.rs:9-18` states the convention `pub(in crate::core::<pillar>) mod x;` or wider where code outside the pillar names it, and that the checks keep it a component on purpose though rustc takes it as private; guard message and comments agree. `a_visible_module_of_a_pillar_is_a_component` pins `pub(in crate::core::p) mod g;`: the mutant "a restricted path of 3 or more segments is private" fails it (1 failed of 212). `pub mod attention; pub mod music;` in `src/core/media/mod.rs` fits "wider": both are named in `src/runtime` and `src/core/app`. |
| R2-4 | fixed | "the root, the common parent of the pillars (`src/core/app`, `src/core/ui`; COMP-3, COMP-7)": the parent is the one of the pillars. The new list form is open to a second reading (R3-3). |
| R2-5 | fixed | The runtime sentence is plain; "a new pillar is a new folder, so only the user adds it" keeps the reason. |
| R2-6 | fixed | `date: "2026-12-23"`; the note names the change of 2026-12-23. |

## Meaning of the word trims

Sentence by sentence, 8e07dad6 against 70017479:

- Requirement tables (PILLAR-1, 4 to 17): no row changed.
- Pillar table: only the inner articles drop ("The note, tabs, file tree, find, backups"); the same
  elements in the same pillars.
- "One page": "counted as … counts" to "as … counts"; same measure.
- Acceptance tests: "reads the items visible outside the folder" / "PILLAR-4 allows each one" /
  "reads its `AGENTS.md`, `CLAUDE.md` and interface" / "PILLAR-8, PILLAR-9 and PILLAR-10 hold": same
  Given/When/Then. The label of `the_graph_keeps_the_pillars` loses "keys of" (R3-5).
- Open point 3: the milestone link moved in from the parent line; same question.
- Parent line: the link text is "Internals", not the title "Internals of the TUI" (R3-4); same
  target.

Word count by the algorithm of `doc_limits.rs`: 998 at 8e07dad6, 999 at 70017479.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R3-1 | medium | `docs/zendo/internals/pillars.md:112`; commit message of 70017479 | The open point lists the models that the root holds as "`base_pick`, Machine setup, and Screen and input but `look`'s `fonts` and `picker`", but the root also holds the model of `link_open`, a module of Documents in the milestone (`pillars-move.md:45`), which the `Docs` group does not hold (`App.link_open`, `src/core/app/mod.rs:31`). | PILLAR-4 (open point) | |
| R3-2 | low | `docs/zendo/internals/pillars.md:112` | The default "the interface of PILLAR-4 is what the `mod.rs` of the folder makes visible" restates the term "The interface of a pillar"; the conflict it answers (PILLAR-4 "its model type" and the term "the model of each pillar in a field", one model, while the root holds several models of Screen and input, Machine setup and Documents) is no longer named in the open point. | PILLAR-4 (open point) | |
| R3-3 | low | `docs/zendo/internals/pillars.md:31-32` | "The core is the pillars, the root, the common parent of the pillars (…), and `shared`" can read as four items, with "the common parent of the pillars" apart from "the root". | - | |
| R3-4 | low | `docs/zendo/internals/pillars.md:15` | The parent link text "Internals" differs from the title of the parent, "Internals of the TUI", which every sibling uses (`components.md:17`, `core-and-runtime.md:16`, …). | - | |
| R3-5 | low | `docs/zendo/internals/pillars.md:78` | The label "(unit test, `tests/graph-baseline.toml`; …)" reads as the place of the test, where the other labels give a folder of tests; "keys of" said that the test is the keys of the baseline. | - | |
| R3-6 | low | `src/runtime/media/mod.rs:3`; `src/core/media/mod.rs:157-165`; `docs/milestones/pillars-move.md:28-33` | The moved Media pillar already shows more than PILLAR-17 and PILLAR-4 allow: `pub mod music` of the runtime gives `Speaker` to `services.rs` and `setup/doctor/checks.rs`, and `Sound::attention()` / `music()` give the child models "for the tests"; the temporary behavior of the milestone does not say that PILLAR-4 and PILLAR-17 hold only after guard 1 (step 3). | PILLAR-4, PILLAR-17 | |

### R3-1: `link_open` in the open point

Suggested fix: "…(ADR 0048 rule 3): `base_pick`, `link_open`, Machine setup, and Screen and input
but `look`'s `fonts` and `picker`." (+1 word, 1,000), or write "such as" before the list if the
list is not meant to be complete.

### R3-2: the default of the open point

Suggested fix: name the conflict in the default with the same number of words, for example
"Default: the root keeps them, and PILLAR-4 and the term name the models of the pillar; reword
after the user's review." Keep the requirement text unchanged.

### R3-3: the list of the core

Suggested fix: "**The core** is the pillars, the root (the common parent of the pillars:
`src/core/app`, `src/core/ui`; COMP-3, COMP-7) and `shared` (plain types)."

### R3-4: the parent link text

Suggested fix: restore "Internals of the TUI" when the words allow (+3 words, so with a cut
elsewhere or the split of the next open point); or no change.

### R3-5: the label of the graph test

Suggested fix: "(unit test, `tests/governance`, keys of `tests/graph-baseline.toml`; …)" when the
words allow, or no change.

### R3-6: the interface of the moved pillar before guard 1

Suggested fix: no change of the code in this move; note in the handoff for step 3 that guard 1 of
the Media pillar meets `runtime::media::music` (for `services` and `doctor`) and the test accessors
of `Sound`, so that the guard or the charter decides them.

## Checks run

In an archive of 70017479 at `/data0/tmp-s4/critic-363m3` (own target, incremental off):

- `cargo test --test governance -- pillars doc_limits traceability core_source core_update
  app_graph code_size`: 224 passed, 0 failed; the five `pillars::tests` pass.
- Mutant of `outside`: a restricted path of 3 or more segments is private: 1 failed
  (`a_visible_module_of_a_pillar_is_a_component`), restored after.
- Word count (doc_limits algorithm): spec 998 to 999; milestone unchanged.
- `Cargo.toml` has 0.165.118 in every commit of the range; ADR 0041 (AGENTS.md of the branch) asks
  for no bump per commit.

## Follow-up

None yet.
