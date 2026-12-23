---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-media, round 4 fixes 6830e490; skim of refactor/tea-middle-way..6830e490 (PR #428, #363 step 2, the Media pillar)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the round 4 fixes of the Media move (#363 step 2)

This review checks whether 6830e490 fixes R4-1 to R4-4 of `critic-363-media-4.md`. It checks the
new facts of the open point against the code and the milestone, counts the words of the
specification, runs the doc, traceability, pillar and handoff checks, and skims the whole range
of PR #428. R4-1, R4-2 and R4-4 are fixed. R4-3 needs no change. No requirement row, term,
acceptance test or open-point question changed meaning. The specification has exactly 1,000
words, which is the limit. Two low findings remain. Verdict: **ACCEPT**.

## Scope

Reviewed: `git show 6830e490`; `docs/zendo/internals/pillars.md` at 86b654ef and at 6830e490, and
its diff against `refactor/tea-middle-way`; `src/core/leaving.rs:1-37`;
`docs/milestones/pillars-move.md:52,88`; ADR 0048 rule 3; the handoff
`.agents/handoffs/fix-graph-parent-reads.md:195-206` and its diff over the PR. The skim of
`refactor/tea-middle-way..6830e490` covered the commit list, `project-structure.toml`, the
milestone diff, `src/core/mod.rs`, `src/runtime/mod.rs`, `src/runtime/media/mod.rs`,
`src/core/media/mod.rs`, `src/core/app/sound.rs`, the `Cargo.toml` version (VERSION.md and ADR
0041 say that only a release commit changes the version, so no bump is needed), and the reports
`critic-363-media-1.md` to `critic-363-media-4.md`.

Not reviewed: full clippy, nextest and doc tests. Those belong to the caller's full check. R-8 of
round 1 is the coordinator's gate in the PR body, so this review does not check it again.

## Round 4 findings

| Round 4 | State | Evidence |
| ------- | ----- | -------- |
| R4-1 | fixed | The default now gives the reading for the meantime: "the root keeps them, and PILLAR-4 and the term mean each model of the pillar". Guard 1 (`a_pillar_shows_only_its_interface`) can then let Screen and input, Machine setup, Documents and Agent show several model types, each with its constructor and `update` and with no visible field. The reading fits the term ("The root holds the model of each pillar in a field … the constructor of the model and `update`, which the root calls"). `leaving` goes to the root folder `app`, so for Agent's two models the caller is still the root. |
| R4-2 | fixed | The list now holds "Agent's `background` and `agent_log` (in `leaving`)". This is true: `Leaving` holds `background: Background` and `log: AgentLog` (`src/core/leaving.rs:20-28`). The milestone places `leaving` in `app` and `background` and `agent_log` in Agent (`pillars-move.md:88`). See R5-1 for the head of the sentence. |
| R4-3 | no change needed | I agree. Of the four terms, only "The interface of a pillar" speaks of a model of a pillar, and PILLAR-4 opens with that term. The word budget is used up (1,000 of 1,000), so "the term of the interface" (+3) would push the document over the limit. |
| R4-4 | fixed | The note is now the first item of "Remaining of the epic", above the "#363 steps 2–6" item, and says "the Media pillar". The separate list after "The last commit of the work deletes this file" is gone. See R5-2 for a small point about where it sits. |

## Meaning of the edits

- 6830e490 changes only the last open point (`pillars.md:112`). The requirement tables (PILLAR-1,
  4 to 17), the terms, the acceptance tests, the retired line and open points 1 to 3 are
  byte-identical to 86b654ef.
- Over the whole PR, against `refactor/tea-middle-way`: no requirement row changed. The term "One
  page" lost "counted", with the same meaning. The pillar table lost its articles, and the folder of
  Documents became `docs`, a choice the milestone records as the user's (2026-12-22). The
  acceptance-test steps were reworded with the same meaning. The default of the last open point
  changes how PILLAR-4 reads while the open point is open. The front-matter note records this as
  auto-approved for the final review of the user, which matches the session rule for #177.

Word count by the algorithm of `doc_limits.rs` (`words`, after the front matter, tokens with a
letter or a digit, `WORDS = 1000`): 994 at 86b654ef, **1000** at 6830e490. That is within the
limit, with no margin left.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R5-1 | low | `docs/zendo/internals/pillars.md:112` | The head says "the modules that no group holds", but the new item says Agent's `background` and `agent_log` are "(in `leaving`)". `leaving` is a group (`src/core/leaving.rs:1`, "The leaving group"), so the item breaks its own head. What is meant is "that no group of their pillar holds". | PILLAR-4 (open point) | |
| R5-2 | low | `.agents/handoffs/fix-graph-parent-reads.md:197-202` | The guard-1 note about step 3 is a separate item above "#363 steps 2–6: in work", so the list now has two #363 items, and the more detailed one comes before the item it belongs to. The note is easy to find and true. Only the order reads oddly. | AGENTS.md Handoffs | |

### R5-1: "no group" against `leaving`

Suggested fix: "The root holds models that no group of their pillar holds (ADR 0048 rule 3): …".
This drops "the … of the modules" (−3 words) and adds "of their pillar" (+3), with "the" before
"models" also dropped. The count goes to 999. Or make no change: the parenthesis "(in `leaving`)"
already tells the reader which group holds them.

### R5-2: order of the #363 items

Suggested fix: join the two into one item, "#363 steps 2–6: in work … (Media first,
`refactor/pillars-media`); step 3 (guard 1) must narrow …". Or make no change, because the
handoff goes away with the last commit of the work.

## Skim of PR #428

The skim finds nothing new beyond R5-1 and R5-2. These points stay open and are known:

- R-8 of round 1: `project-structure.toml:193` names an `AGENTS.md` in `src/core/media` that does
  not exist until step 4 (PILLAR-8). The entry rests on an auto-approval. Both are the
  coordinator's gate in the PR body.
- `src/runtime/media/mod.rs:3` (`pub mod music`) and `Sound::attention()` / `music()` show more
  than PILLAR-17 and PILLAR-4 allow. The handoff now records that guard 1 (step 3) closes this.
- The Outcome column of the findings in `critic-363-media-1.md` to `-4.md` is still empty, and each
  report is `draft`. That fits the template ("leave it empty until a decision exists") as long as
  the outcomes reach the boyscout report or these files before the handoff folder is deleted.
- The specification is now at exactly 1,000 words. Any later edit (step 3 and on) must save words
  first.

Commit message of 6830e490: header of 64 characters, Conventional Commit form, no period at the
end, no AI attribution line.

## Checks run

In an archive of 6830e490 at `/data0/tmp-s4/critic-363m5` (own target, `CARGO_INCREMENTAL=0`),
deleted after:

- `cargo test --test governance -- pillars doc_limits traceability handoffs project_structure`:
  17 passed, 0 failed. This covers `the_number_of_long_documents_is_the_baseline`,
  `the_number_of_wrong_patterns_is_the_baseline`, `the_specifications_and_the_tests_agree`,
  `the_baseline_holds_the_number_of_gaps_exactly` and the five pillar tests.
- Word count with the `doc_limits` algorithm: the specification went from 994 to 1000.

## Follow-up

None yet.
