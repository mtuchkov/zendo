---
status: "draft"
date: "2026-12-23"
scope: "refactor/pillars-media, round 3 fixes 86b654ef; skim of refactor/tea-middle-way..86b654ef (PR #428, #363 step 2, the Media pillar)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the round 3 fixes of the Media move (#363 step 2)

The review checks whether 86b654ef fixes R3-1 to R3-6 of `critic-363-media-3.md`. It compares the
specification at 70017479 and at 86b654ef sentence by sentence, checks the facts of the new open
point against `App` and the group models at 86b654ef and against the milestone, runs the doc,
traceability and pillar checks, and skims the whole range of PR #428. All six findings are fixed.
No requirement row, term, acceptance test or open-point question changed meaning, and the facts
of the open point are true. Four low findings remain. Verdict: **ACCEPT**.

## Scope

Reviewed: `git show 86b654ef`; `docs/zendo/internals/pillars.md` at 70017479, 8e07dad6 and
86b654ef (word diff and full text); `App` (`src/core/app/mod.rs:162-252`), `Facts`
(`src/core/app/new.rs:47-58`), and the group models `Docs` (`src/core/docs.rs:23`), `Agent`
(`src/core/agent.rs:46`), `CodeNav` (`src/core/codenav.rs:24`), `Look` (`src/core/look.rs:13`),
`Sound` (`src/core/media/mod.rs`) and `Leaving` (`src/core/leaving.rs:20`), checked against the
core table of `docs/milestones/pillars-move.md:42-52`. Also reviewed: the handoff note and the
facts it states (`src/runtime/media/mod.rs`, `src/runtime/services.rs:14`,
`src/setup/doctor/checks.rs:11`, `src/core/media/mod.rs:157-165`). The skim of
`refactor/tea-middle-way..86b654ef` covered the milestone diff, `project-structure.toml`,
`tests/governance/pillars.rs` and both media `mod.rs` files.

Not reviewed: full clippy, nextest and doc tests (the caller's full check). R-8 of round 1 (the
coordinator's gate) is not reviewed again.

## Round 3 findings

| Round 3 | State | Evidence |
| ------- | ----- | -------- |
| R3-1 | fixed | `pillars.md:112` lists `base_pick`, `link_open`, Machine setup, and Screen and input but `look`'s `fonts` and `picker`. The list is true at 86b654ef. `Docs` holds every Documents module except `base_pick` and `link_open`, and `App` holds both (`base_pick`, `link_open` fields). Machine setup: `App` holds `update` (`version::Update`), `watch_limit` and `syntaxes`, and `codex_trust` sits in `machine: Facts`. Screen and input: `App` holds `side`, `look`, `key_help`, `key_seq`, `status`, `copies`, `rekey`, `tips` and `pointer`, and `Look` holds `picker` and `fonts`. `CodeNav` holds `lsp` and `nav`. `Agent` holds its children. See R4-2 for `background` and `agent_log`. |
| R3-2 | fixed | The default now names the conflict: "though PILLAR-4 and the term name one model of each pillar". This is true: PILLAR-4 says "its model type", and the term says "The root holds the model of each pillar in a field". The default no longer gives an interim reading (R4-1). |
| R3-3 | fixed | `pillars.md:31-32`: "the pillars, the root (the common parent of the pillars: …) and `shared`" can only read as three items. |
| R3-4 | fixed | `pillars.md:15`: "Parent: [Internals of the TUI](internals.md).", the same as at `refactor/tea-middle-way` and as the siblings. |
| R3-5 | fixed | `pillars.md:78`: "(unit test, keys of `tests/graph-baseline.toml`; …)", the wording of `refactor/tea-middle-way`. |
| R3-6 | fixed | The handoff, after the "Watch" list, notes that guard 1 must narrow `pub mod music` of `src/runtime/media/mod.rs` (`Speaker` in `services.rs:14` and `setup/doctor/checks.rs:11`, both true) and `Sound::attention()` / `music()` (`media/mod.rs:157-165`, "for the tests", true). See R4-4 for its place. |

## Meaning of the edits

Sentence by sentence, 70017479 against 86b654ef:

- Requirement tables (PILLAR-1, 4 to 17), terms, retired line: unchanged.
- Pillar table: only the leading articles drop, and "The bell and the music" becomes "Bell, music".
  Each pillar keeps the same elements. Note that PILLAR-10 and the charters key on these elements.
- The core sentence: the same three parts. The parenthesis now reads as an apposition of "the
  root".
- Acceptance tests: only the label of `the_graph_keeps_the_pillars` changes, back to its earlier
  text. Given/When/Then are unchanged.
- Open points 1 to 3: unchanged. Open point 4: the question is the same ("the root holds the
  models of the modules that no group holds"), and the list gains `link_open`. The default keeps
  "the root keeps them" and "reword after the user's review". It drops the reading "the interface
  of PILLAR-4 is what the `mod.rs` of the folder makes visible" and names the conflict instead.
  R3-2 asked for that.

Word count by the algorithm of `doc_limits.rs` (after the front matter, tokens with a letter or a
digit): 999 at 70017479, 994 at 86b654ef.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R4-1 | low | `docs/zendo/internals/pillars.md:112` | The default now names the conflict ("though PILLAR-4 and the term name one model of each pillar") but gives no reading for the meantime. Guard 1 (step 3, `a_pillar_shows_only_its_interface`) must then decide alone whether Screen and input, Machine setup and Documents may show several model types. The default of R3-2 gave one ("PILLAR-4 and the term name the models of the pillar"). | PILLAR-4 (open point) | |
| R4-2 | low | `docs/zendo/internals/pillars.md:112`; `docs/milestones/pillars-move.md:88`; `src/core/leaving.rs:20-28` | The open point lists the exceptions to "one model of each pillar" but leaves out Agent. The milestone places `background` and `agent_log` in Agent and `leaving` in the root folder `app`, so the root (its `leaving` group) holds two Agent models outside the `Agent` group. The sentence is literally true, because a group holds them, but the conflict that the default names covers them too. | PILLAR-4 (open point) | |
| R4-3 | low | `docs/zendo/internals/pillars.md:112` | "the term" does not say which one of the four terms it means. Only "The interface of a pillar" names the model of each pillar, so a reader can find it, but must search for it. | - | |
| R4-4 | low | `.agents/handoffs/fix-graph-parent-reads.md:266-269` | The guard-1 note is a separate list after a blank line, below "The last commit of the work deletes this file". It reads as an afterthought outside "Watch". It also says "the moved pillars" where only Media has moved. | AGENTS.md Handoffs | |

### R4-1: no interim reading in the default

Suggested fix: "Default: the root keeps them, and PILLAR-4 and the term mean each model of the
pillar; reword after the user's review." This is one word fewer than today. Or note the reading
for guard 1 in the handoff.

### R4-2: Agent's models in the root's `leaving`

Suggested fix: add "Agent's `background` and `agent_log` (in `leaving`)" to the list. That is 6
words, and the specification would be at exactly 1,000. Or add a line to the milestone open item
on the quit saying that this exception follows from it.

### R4-3: which term

Suggested fix: "the term of the interface" (+3 words, if R4-2 does not use the budget), or no
change.

### R4-4: place of the handoff note

Suggested fix: move the note into "Remaining of the epic" under the #363 item, or join it to the
"Watch" list without the blank line, and write "the Media pillar exposes today".

## Skim of PR #428

Rounds 1 to 3 cover the code, the governance tests, the milestone, `project-structure.toml` and
the handoff. The skim finds nothing new beyond R4-1 to R4-4. Known points that stay open:

- R-8 of round 1: `project-structure.toml:193` names an `AGENTS.md` that does not exist yet in
  `src/core/media`. The change rests on an auto-approval. Both are the coordinator's gate in the
  PR body.
- `src/runtime/sink.rs:18,39`, `terminal_start.rs:8` and `terminal_tests.rs:12` name
  `core::media::music` from the platform. The milestone's temporary behavior allows this: the key
  of PILLAR-5 starts above 0.
- The example `pub(in crate::core::media) mod music;` in the module doc of
  `tests/governance/pillars.rs` differs from the actual `pub mod music;`. The doc presents it as
  an example of the convention, and "or wider" covers the actual form.

## Checks run

In an archive of 86b654ef at `/data0/tmp-s4/critic-363m4` (own target, `CARGO_INCREMENTAL=0`),
deleted after:

- `cargo test --test governance -- pillars doc_limits traceability core_source core_update
  app_graph code_size handoffs`: 227 passed, 0 failed.
- Word count (doc_limits algorithm): specification 999 to 994. The milestone is unchanged by
  86b654ef.

## Follow-up

None yet.
