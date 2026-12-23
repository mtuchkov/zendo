---
status: "draft"
date: "2026-12-23"
scope: "refactor/tea-middle-way..3514e135 (refactor/pillars-media, PR #428, #363 step 2, the Media pillar): wrap-up of critic rounds 1 to 5"
reviewer: "wrap-up critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: wrap-up of the Media move (#363 step 2)

This review checks that every finding of `critic-363-media-1.md` to `-5.md` is fixed or handled.
It also checks the last commit 3514e135 (the fixes of R5-1 and R5-2) and compares the description
of PR #428 with the code. It does not review the design again. All 28 findings of rounds 1 to 5
have a verified outcome. 3514e135 is sound: the specification has 999 words, traceability passes,
and no requirement text changed. The PR description matches the code, with two low gaps in its
wording (W-1, W-2). Verdict: **ACCEPT**.

## Scope

Reviewed: the five round reports at 3514e135; `git show` of 3514e135; the word diff of
`docs/zendo/internals/pillars.md` from `refactor/tea-middle-way` to 3514e135; the range diff of
`docs/milestones/pillars-move.md`, `pillars-structure.diff`, `project-structure.toml`, every
`*baseline*.toml`, `src/core/mod.rs`, `src/core/media/mod.rs`, `src/runtime/mod.rs` and
`src/runtime/media/mod.rs`; the module doc of `tests/governance/pillars.rs`; the handoff section
"Remaining of the epic"; the PR body (`gh pr view 428`).

Not reviewed: the design of the move (rounds 1 to 5 cover it). Full clippy, nextest and doc
tests: 3514e135 changes only documents.

## Findings of rounds 1 to 5

| ID | Severity | Fix | Outcome | Evidence at 3514e135 |
| -- | -------- | --- | ------- | -------------------- |
| R-1 | medium | 38cd5d65 | fixed | Round 2 ran the mutant "`declared` returns an empty set", and 6 tests failed. The tests are still present. |
| R-2 | medium | 8e07dad6, 70017479, 86b654ef, 6830e490, 3514e135 | fixed | The open point of PILLAR-4 is in `pillars.md:112`, and the requirement text is unchanged. The PR body lists it as a gate. Rounds R2-1, R3-1, R3-2, R4-1, R4-2 and R5-1 refined it. |
| R-3 | low | 38cd5d65, 70017479 | fixed | `pillars.rs:1-18` states the convention. `a_pillar_declares_each_component_visibly` checks it. |
| R-4 | low | 8e07dad6 | fixed | The milestone open item now says "Decided …" and names the parts that move and the parts that stay. |
| R-5 | low | 38cd5d65 | fixed | The module doc of `pillars.rs:15-18` names the path check as the only guard. |
| R-6 | low | 8e07dad6 | fixed | `pillars-structure.diff:2` says 2026-12-22. |
| R-7 | low | 8e07dad6 | fixed | The handoff says "each group follows `src/core/media/mod.rs`" and "steps 2–6: in work … applied pillar by pillar". |
| R-8 | low | - | no change needed | This is a gate in the PR body: the change of the project structure rests on the auto-approval, and the `about` names an `AGENTS.md` that step 4 adds. The copied text stays the shown diff. |
| R2-1 | medium | 70017479, 86b654ef, 6830e490, 3514e135 | fixed | The list of the root models is complete and true (round 4 checked it against `App` and the group models). |
| R2-2 | medium | 70017479 | fixed | `pillars.md:102-103` has the retired line in the template form. |
| R2-3 | medium | 70017479 | fixed | The convention is `pub(in crate::core::<pillar>)` or wider. A test pins it, and the mutant of round 3 was killed. |
| R2-4 | low | 70017479, 86b654ef | fixed | "the root (the common parent of the pillars: …)". |
| R2-5 | low | 70017479 | fixed | The runtime sentence is plain, and "so only the user adds it" is kept. |
| R2-6 | low | 70017479 | fixed | `date: "2026-12-23"`, and the note records the change. |
| R3-1 | medium | 86b654ef | fixed | `link_open` is in the list. |
| R3-2 | low | 86b654ef | fixed | The default names the conflict. |
| R3-3 | low | 86b654ef | fixed | The core sentence has three items. |
| R3-4 | low | 86b654ef | fixed | "Parent: [Internals of the TUI](internals.md)." |
| R3-5 | low | 86b654ef | fixed | "(unit test, keys of `tests/graph-baseline.toml`; …)". |
| R3-6 | low | 86b654ef, 6830e490, 3514e135 | fixed | The handoff item for #363 says that guard 1 must narrow `pub mod music` and `Sound::attention()` / `music()`. |
| R4-1 | low | 6830e490 | fixed | The default gives the reading for the meantime ("mean each model of the pillar"). |
| R4-2 | low | 6830e490 | fixed | "Agent's `background` and `agent_log` (in `leaving`)" is in the list. |
| R4-3 | low | - | no change needed | Round 5 agreed. Only one term names a model of a pillar. The fix "+3 words" would now give 1,002 words, which is over the limit. |
| R4-4 | low | 6830e490, 3514e135 | fixed | The note is inside the #363 item under "Remaining of the epic". |
| R5-1 | low | 3514e135 | fixed | The open point reads "The root holds models that no group of their pillar holds". `leaving` belongs to the root, not to Agent, so the item about Agent fits the head. |
| R5-2 | low | 3514e135 | fixed | There is one #363 item. Its first line is "#363 steps 2–6: in work …", and the guard-1 note follows it in the same bullet. |

## New findings

| ID | Severity | Location | Finding | Requirement | Outcome |
| -- | -------- | -------- | ------- | ----------- | ------- |
| W-1 | low | PR #428 body, "What changes", third item | The body says that "a module that a pillar's `mod.rs` declares with a visibility is a component". Since 70017479, `pub(self) mod x;` is not a component (`pillars.rs:3-7`). The body also does not name the guard `a_pillar_declares_each_component_visibly`, which fails on a private module that defines a model. | - | |
| W-2 | low | PR #428 body, "Gates", PILLAR-4 item | The gate says only that the spec gets an open point. The default of that open point now gives an interim reading, "PILLAR-4 and the term mean each model of the pillar", which guard 1 (step 3) will rely on. The body does not show that reading, but the user approves it at the final review. | PILLAR-4 (open point) | |

### W-1: the rule in the PR body

Suggested fix: write "a module that a pillar's `mod.rs` declares `pub` or with a restricted
visibility other than `self` is a component …; `a_pillar_declares_each_component_visibly` fails
on a private module that defines a model". This edits the PR body only, so no commit is needed.

### W-2: the default of the open point in the gate

Suggested fix: add to the gate "Default in the meantime: the root keeps those models, and
PILLAR-4 and the term mean each model of the pillar". This edits the PR body only.

## Checks of 3514e135

- Commit content: it changes the open point (one sentence head), the handoff (two items merged)
  and adds `critic-363-media-5.md`. No requirement row, term, acceptance test or retired line
  changed. Over the whole PR, the word diff of `pillars.md` changes no requirement row. "Requirement
  changes: None" in the PR body is true.
- Word count (algorithm of `tests/governance/doc_limits.rs`, after the front matter, tokens with
  a letter or a digit): `pillars.md` 1,000 at 6830e490, **999** at 3514e135. The milestone has 997.
  `documents_over_limit = 0` holds.
- The commit message passes `.githooks/commit-msg`. The header has 68 characters and no
  attribution line.
- PR body against the code: the Documents folder is `docs` in the spec, the milestone and the
  structure diff. The moves are pure renames (`src/core/{sound.rs => media/mod.rs}` changes only
  the `mod`/`use` lines and the test path). Type names are unchanged. No snapshot file changed.
  No baseline number changed: only one path moved in `tests/lists-baseline.toml`. `app::sound` and
  `app::attention` stay in the root. The two `project-structure.toml` entries match the diff. The
  gates cover R-8.

## Checks run

In an archive of 3514e135 at `/data0/tmp-s4/critic-363mw` (own target, `CARGO_INCREMENTAL=0`),
deleted after:

- `cargo test --test governance -- pillars doc_limits traceability handoffs project_structure
  core_source core_update app_graph`: 224 passed, 0 failed. This includes
  `traceability::the_specifications_and_the_tests_agree` and the doc-limit baselines.
- The word count with the `doc_limits` algorithm (above).
- `.githooks/commit-msg` on the message of 3514e135: exit 0.

## Follow-up

None. W-1 and W-2 change the PR body only.
