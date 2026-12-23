---
status: "draft"
date: "2026-12-23"
scope: "commit 54c0f12a on refactor/pillars-guards (#363 step 3 part A: PILLAR-5, PILLAR-6, PILLAR-7 as keys of tests/graph-baseline.toml)"
reviewer: "critic with a new context (round 1)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 54c0f12a, the keys of the pillars

The review checks the four new kinds of keys of `tests/graph-baseline.toml` against
`docs/zendo/internals/pillars.md` (PILLAR-5, PILLAR-6, PILLAR-7, the acceptance test
`the_graph_keeps_the_pillars`), ADR 0045 ("Guards against rot") and ADR 0048 (the middle way). The
keys `graph_platform_to_pillar`, `graph_shared_models_and_decisions` and `graph_root_fan_out` are
right in substance, and the pillars come from the folders. The LCOM4 keys are not yet an honest
form: they count the models that the root holds a second time, and only acts that ADR 0048 rule 3
forbids can lower them. Their fix sentences tell the reader to add a group, and their failure text
reports every part as new. **Verdict: REJECT** (R-1, R-2, R-3).

## Scope

Reviewed: `tests/governance/app_graph/pillar_keys.rs`, `pillar_keys_tests.rs`, `failure.rs`,
`decisions.rs` (the extracted `decisions`), `tests/governance/pillars.rs` (`pillars`, `folders`,
`pillar_of`, `in_platform`), `tests/graph-baseline.toml`, the sections of the new keys in
`tests/app-graph.md`, the `tea_tests.rs` change; the spec, the milestone `pillars-move.md`, ADR
0045, ADR 0048.

Not reviewed: part B and part C (not in the commit); the rest of the graph code, which the commit
only calls.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| R-1  | medium | `tests/governance/app_graph/pillar_keys.rs:112`, `tests/graph-baseline.toml:203-208` | The LCOM4 of a pillar is the number of models of the pillar that a model outside it holds (the root, `leaving`). So it counts the root-held models a second time (they are in `graph_root_fan_out` already). For Screen and input and Machine setup, only a group (forbidden by ADR 0048 rule 3), a COMP-2 cross edge between siblings, or a move against PILLAR-11 lowers it. Every legitimate new component of those pillars raises it. Codenav and Media get an "exception" at 1, the minimum. | PILLAR-7; ADR 0048 rule 3; #229 | |
| R-2  | medium | `tests/governance/app_graph/failure.rs:102`, `:107` | The fixes of `graph_root_fan_out` ("let a group of the pillar hold the component") and of `graph_pillar_lcom4_` ("link the part … through the group that holds it") tell the reader to add a group only for the rule, which ADR 0048 rule 3 forbids. They also go against the auto-approved milestone decision that the root keeps these models. For Machine setup and Screen and input no "group that holds it" exists. | ADR 0048 rule 3; AGENTS.md (failure sentences true) | |
| R-3  | medium | `tests/governance/app_graph/pillar_keys.rs:163` | Each item's detail is `LCOM4 <count>`, so any change of the count makes every part "New" and every old part "Removed" in the failure text. Probe: one lone struct in `src/core/machine/mod.rs` gave 5 "New" items with 5 fixes and 4 "Removed", and did not show which part is new. | #229 (the failure names the new item) | |
| R-4  | low | `tests/graph-baseline.toml:203-207` | The reasons promise "whose goal is 1" for Agent and Documents. The auto-approved milestone decision (the root keeps `base_pick` and `link_open`, `leaving` keeps `background` and `agent_log`, no group for the rules) makes that goal unreachable. For Codenav and Media, 1 is the current value. | ADR 0048 rule 3 | |
| R-5  | low | `tests/governance/app_graph/pillar_keys_tests.rs:47`, `:70`, `:23` | The small-source tests do not pin three filters. Mutants survive them and only the full-graph tests kill them: M2 counts every model, not only those of `shared`; M3 counts every decision; M5 counts the root as a target of the fan-out; M8 takes the whole runtime as the platform. | AGENTS.md Tests (TDD, tests name what they pin) | |
| R-6  | low | `tests/governance/app_graph/pillar_keys.rs:90` | The root is `component(..) == "root"`, so the decided move of `leaving` into `app` (milestone, open items) makes the root lose `leaving` (−1) and gain `agent_log` and `background` (+2). A pure move then raises `graph_root_fan_out`, and the milestone says that no move raises a number. | milestone "No move raises a number" | |
| R-7  | low | `tests/governance/app_graph/pillar_keys.rs:60-63` | PILLAR-5 counts types only (the spec text). ADR 0045 guard 2 ("one direction … counts the edges from the platform to a pillar") is wider: 16 calls from the platform into the free code of a pillar stay. When part C makes the key strict at 0, the guard looks closed but is not. | ADR 0045 guard 2; PILLAR-5 | |
| R-8  | low | `tests/governance/pillars.rs:67` vs `:231` | The rule "a pillar is a folder with a `mod.rs`, but `NO_PILLAR`" is written twice: in the new `folders` and in the old `groups`. The two can drift. | ADR 0045 "the folder is the place" | |
| R-9  | low | `tests/governance/app_graph/pillar_keys.rs:12`, `tests/graph-baseline.toml` (comment of `graph_root_fan_out`) | The definition says the root is `core::app` and `core::ui`. The code also takes `core` itself (`src/core/mod.rs`), as `component` does. | - | |
| R-10 | low | `docs/milestones/pillars-move.md:72` | "Today these modules of the platform name the types of a pillar" leaves out `exit_words`: the new key shows it reads `core::docs::Docs`, `Writes` and `writes::view::View`. | - | |
| R-11 | low | `tests/graph-baseline.toml:201` | `graph_platform_to_pillar` has `issue = 363` as its end. `baseline-check.sh` does not accept #363 as a new end (`graph_public_model_fields` uses it already). The gate can then never pass as written. | #229 | |

### R-1: an honest form of the LCOM4 of a pillar

Evidence: the parts in `tests/app-graph.md` are exactly the models that a model outside the
pillar holds: Agent {group}, {agent_log}, {background}; Documents {group}, {base_pick},
{link_open}; Machine setup 4 and Screen and input 9, one for each root-held model. Codenav and
Media are 1. The parts are linked by edges of any kind (`pillar_keys.rs:126-135`), so an edge
between two sibling components joins them. Between root-held siblings such an edge is a COMP-2
cross edge, which ADR 0048 keeps forbidden ("name a type of … a sibling"). That edge lowers LCOM4
while it raises `graph_core_cross_edges`.

Suggested fix (one honest form, auto-approvable as an open point of the spec):

1. Link the parts only by the edges inside one component (`component()` equal on both ends) and
   by the `has` edges of a group into its child components (the tree of the components). Do not
   link them by an edge between two sibling components, so that a COMP-2 violation cannot lower
   the number.
2. The gated key `graph_pillar_lcom4_<pillar>` counts only the **loose parts**: a part that holds
   no model that a model outside the pillar holds in a field. The root-held models are explained
   by ADR 0048 rule 3 and by the default of the open point of the spec, and `graph_root_fan_out`
   counts them once. Today every part holds such a model, so each of the six keys is 0 and strict.
   That needs no exception and brings `governance_exceptions` back from 93 to 87. A real grab bag
   raises the key: a module or a type of the pillar that no component of the pillar reaches.
3. Keep the classical number (parts of the pillar, 9 for Screen and input) in the report as an
   information key (`failure::INFORMATION`), so that the user still sees it.
4. Add to the open points of `pillars.md` (an open point, not requirement text): "LCOM4 of a
   pillar counts the parts that no model outside the pillar holds; the models that the root holds
   count in the fan-out of the root. Default: yes." Mark it auto-approved for the final review.

Minimal alternative if the classical count stays gated: count parts − 1, so that the goal is 0
and Codenav and Media are strict with no exception. Change the reasons (R-4) and record in the
open points that a new component of a pillar with no group raises the key by design and needs an
approved exception each time.

### R-2: fix sentences that ADR 0048 forbids

Suggested fix: `graph_root_fan_out`: "move the read or the message into the component that owns
it, or let the pillar's existing group route it; do not add a group only for this rule (ADR 0048
rule 3)". `graph_pillar_lcom4_`: "move the loose module into the component that uses it, or into
the pillar of the feature that the user sees through it (PILLAR-11); do not add a group or an edge
only to join parts (ADR 0048 rule 3)".

### R-3: every part reported as new

Suggested fix: drop the count from the detail (the head line gives it already: "is 4 … the code
has 5") and use a stable detail, such as `part` or the number of nodes of the part. Add a test
that a new lone part shows as the only "New" item.

### R-4: goals that cannot be reached

Suggested fix: state the reason as "the models that the root keeps (ADR 0048 rule 3)", with no
goal of 1. With R-1 the lines go away.

### R-5: mutants that the small-source tests miss

Suggested fix: add a model and a decision outside `shared` to the fixture of
`shared_holds_no_model_and_no_decision`, and an edge from `core::app` to `core::ui` to the fixture
of the fan-out. Add a handler of a runtime pillar that names a core pillar type, which must not
count, to the PILLAR-5 fixture.

### R-6: the move of `leaving` raises the fan-out

Suggested fix: write it in the handoff plan for the move, and decide how to count before the move:
for example, take each component in the root folder as root and its child components as targets.
Otherwise the move needs an approved rise of the number.

### R-7: calls into a pillar stay invisible

Suggested fix: count the free code of a pillar (`Kind::Free`) as a target too, as a second key or
in this one. Or add an open point to `pillars.md` that PILLAR-5 also covers calls (default: yes),
so that part C has to take the 16 calls out before the key is strict.

### R-8: two definitions of a pillar folder

Suggested fix: let `groups` start from `pillars()["core"]` (or from `folders(core, &NO_PILLAR)`).

### R-9: the definition of the root

Suggested fix: write "`core::app`, `core::ui` and `core` itself" in the module doc and in the
baseline comment.

### R-10: milestone list

Suggested fix: add `exit_words` to the list of `pillars-move.md:72`. This edit is a reference, not
requirement text.

### R-11: end of the PILLAR-5 exception

Suggested fix: use a date of approval (`by_design`), or the date that part C closes it. Or let part
C land in the same pull request before the review, so that the line goes away.

## Answers to the questions of the brief

- **Definitions and code.** `graph_platform_to_pillar`, `graph_shared_models_and_decisions` and
  `graph_root_fan_out` match their module docs, except R-9. The PILLAR-6 decision reuses
  `decisions::decisions` unchanged (a pure extraction; `outside_owner` gives the same items).
- **Sampled PILLAR-5 items** (about 20, of `exit_words`, `perform`, `sources`, `sources_polled`,
  `writer`, `driver`, `executor`, `services`, `terminal`, `tree_watch`, `tree_watching`): each is a
  real name of a pillar type in the platform, and none is a false positive. `exit_words` reads the
  `Docs` model (R-10).
- **`graph_root_fan_out` and PILLAR-7.** Counting distinct components (not 6 pillars) is the useful
  granularity. It also shows the root reaching past a group into its children (`chat_input`,
  `editor`, `tree`, …). This is the fan-out that ADR 0045 guard 3 means. Gaps: R-6, R-9.
- **The failure sentences.** The requirement sentences equal the spec, and
  `the_sentences_of_the_failures_are_those_of_the_requirements` reads `pillars.md` now. Two fix
  sentences are not true advice (R-2).
- **The acceptance test.** It matches the spec except "the count of PILLAR-5 is 0". The milestone's
  temporary behavior allows that ("The key of PILLAR-5 starts above 0 and goes down"), and the
  test comment names it. The test tightens itself: when part C removes the baseline line, a
  missing line is strict at 0.
- **Pillars from folders.** Yes: `folders` reads `src/core` and `src/runtime` and leaves out the
  non-pillar list of the spec (root, `shared`, platform). No list names a pillar. Only the test
  `each_pillar_of_the_core_has_a_key_of_its_lcom4` names the six, which is right for a pin.
  Duplicate rule: R-8.

## Checks run

Build in `/data0/tmp-s4/critic-363g` (archive of 54c0f12a), `CARGO_INCREMENTAL=0`:

- `cargo test --test governance -- pillar_keys the_graph_keeps_the_pillars the_sentences_of_the_failures`:
  8 passed.
- Mutants (`pillar_keys_tests` filter; `the_graph_keeps_the_pillars` is in it):
  - M1, drop `media` from both layers: killed (key set, PILLAR-5 fixture).
  - M1b, drop the runtime `media`: killed (PILLAR-5 fixture).
  - M1c, drop the runtime `agent`: survives `pillar_keys_tests`. The exact count of
    `the_numbers_of_the_graph_of_the_app_only_go_down` kills it.
  - M2, models of all components: killed only by the acceptance test (R-5).
  - M3, decisions of all components: killed only by the acceptance test (R-5).
  - M4, fan-out with `shared`: killed (small test and acceptance).
  - M5, fan-out with the root: killed only by the acceptance test (R-5).
  - M6, PILLAR-5 counts free code: killed.
  - M7, LCOM4 with the runtime part: killed (small test).
  - M8, the platform is the whole runtime: killed only by the acceptance test (R-5).
  - M10, no prefix rule: killed.
- Probe for R-3: one lone struct added to `src/core/machine/mod.rs`. The failure text of
  `the_numbers_of_the_graph_of_the_app_only_go_down` listed all 5 parts as New and 4 as Removed.
  The file was restored afterwards.
