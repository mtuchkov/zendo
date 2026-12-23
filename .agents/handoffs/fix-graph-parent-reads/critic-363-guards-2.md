---
status: "draft"
date: "2026-12-23"
scope: "commits 2adfda38, 6422bab4, 2f9c1b35 on refactor/pillars-guards (#363 step 3 part A, round 1 fixes and round 1b)"
reviewer: "critic with a new context (round 2)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2adfda38..2f9c1b35, the round 1 fixes of the keys of the pillars

This review checks three things. The first is the move of `leaving` and `ending` into the root
folder. The second is the new gated cohesion key `graph_pillar_loose_parts_<pillar>`, with the
classic LCOM4 now kept as information. The third is the PILLAR-5 key, which now counts calls, and
the change of the library news. It also checks each finding of round 1.

The move is pure. The loose-parts rule is sound: four probes on the real graph showed that a new
loose part shows as the one new item, and that a fake holder or a group raises another gated key.
The library news change keeps the behaviour in each case. The tests of it do not pin two of its
mappings, but the driver tests cover one of them.

One medium gap is left. PILLAR-7 still says that LCOM4 is the gated number, and the spec does not
record the new form. **Verdict: REJECT** (N-1). The fix is a change to the spec only.

## Scope

Reviewed: `git show -M 2adfda38` (each file); `tests/governance/app_graph/pillar_keys.rs`,
`pillar_keys_tests.rs`, `failure.rs`, `report.rs`, `pillars.rs`, `tests/graph-baseline.toml`;
`src/core/docs/library/{msg,news,news_tests,update}.rs`, `src/core/docs/library_feed.rs`;
`docs/zendo/internals/pillars.md`, `docs/milestones/pillars-move.md`; the round 1 review and the
report `/tmp/s4-impl-363-guards-a.md`.

Not reviewed: `tests/app-graph.md` and the `.dot` files item by item (they are generated, and the
summary test checks them); part B and part C.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| N-1 | medium | `docs/zendo/internals/pillars.md:59`, `:78-82`, open points `:107-112` | PILLAR-7 and its acceptance test say: "the cohesion number (LCOM4) of each pillar shall not rise", and "no count is above its baseline". The code now gates `graph_pillar_loose_parts_<pillar>`. It shows LCOM4 only as information, which may rise with no failure: a probe raised `graph_pillar_lcom4_screen` from 9 to 10, and only the generated summary changed. Neither the spec nor an open point records this new form. Fix item 4 of round 1 R-1 asked for that open point, and the report says "There is no spec edit". | PILLAR-7; AGENTS.md (one authoritative spec) | |
| N-2 | low | `src/core/docs/library/news_tests.rs:64-92` | `the_library_takes_an_open_and_gives_back_its_blocks` sends ticket 7 to a blank library that has no open, so `answer_of_open` returns `[]` on both twins, and the compare is empty against empty. Mutant: `refused` mapped always to `Answer::Read`. It survived all the tests of `core::docs`, and only the driver tests `a_busy_open_waits_for_the_lock_once` and `a_file_refused_as_busy_at_its_open_is_read_after_the_write` killed it. The library tests do not cover `LargeOpened` at all. | COMP-4 | |
| N-3 | low | `src/core/docs/library/news_tests.rs:30-58` | The load test has no notes, so the paths that wait do not change the outs or `waiting_load`. Mutant: drop `waiting.extend(busy…)` in `news::loaded`. It survived all the lib tests. The old code had the same line in `Docs::loaded`, so coverage did not drop, but the test name claims what it does not pin. | COMP-4 | |
| N-4 | low | `tests/governance/core_source.rs:813`, `:856`, `:925` | The list of non-components (`parents = ["mod", "jobs", "leaving", "shared"]`), the `parent` closure (`["app", "jobs", "leaving"]`) and the doc comment still name `leaving`, and no `src/core/leaving.rs` exists. These entries are dead and can hide a future top-level module named `leaving`. Also, `ending` was a checked component before, and now, as root code, it is outside the COMP-2 neighbour check. It names no neighbour today. | - | |
| N-5 | low | `tests/governance/app_graph/pillar_keys.rs` (`loose_parts`, `held`) | A struct in the root that holds a model of a loose part makes the part not loose. When the root already names that component, no gated key rises. Probe: add `ProbeLone` (with an `update`) to `screen::tips`, and the key goes to 1. Add a field `probe: Option<ProbeLone>` to `App`, and the key goes back to 0. No gated key changed (only `graph_pillar_lcom4_screen`, which is information, went 9 → 10). In real code, clippy flags the dead field, and a root that runs the model is ADR 0048 rule 3. So this is a residual gap of the rule, not a way to cheat. | PILLAR-7 | |

### N-1: the spec does not record the new form of the cohesion key

Suggested fix: add this open point to `pillars.md`, marked auto-approved for the final review of
the user (the requirement text does not change): "The cohesion number of PILLAR-7 is the count of
the loose parts of each pillar: the parts of the tree of its components (the edges inside a
component and the delegations of a parent) that no struct outside the pillar holds. The classic
LCOM4 counts each model that the root keeps (see the open point above), so the report shows it as
information. Default: yes." Also add one sentence to the acceptance test: "the LCOM4 of a pillar is
information". Optionally, update "(in `leaving`)" in the open point at `:112` to "(in `leaving`, in
`app`)".

### N-2: the open test compares two empty lists

Suggested fix: let both twins ask the open first (`Msg::Open` or the helper that `opening_tests`
uses), so that the answer gets to `answer_of_open`. Then assert that the outs are not empty and
equal. Add a `LargeOpened` case.

### N-3: the load test does not pin the paths that wait

Suggested fix: give the load one note at the busy path and one at the waiting path, and assert
that the library leaves both out (or that `outs` differ from a load with no `waiting`).

### N-4: dead `leaving` entries

Suggested fix: remove `"leaving"` from both lists and from the comment of `neighbors`. If a check
of the root folder covers `app/ending.rs`, name it; otherwise, write in the handoff that `ending`
left the COMP-2 neighbour check with the move.

### N-5: a holder in the root makes a part not loose

Suggested fix: no code change needed now. Add one sentence to the module doc (or to the open point
of N-1): "a model of a part that the root holds counts as held; the root holds only the models
that it runs (ADR 0048 rule 3)".

## Round 1 findings

| Round 1 | Fixed? | Evidence |
| ------- | ------ | -------- |
| R-1 LCOM4 counts root-held models | fixed in code; spec gap → N-1 | `loose_parts` links parts by edges inside a component plus `Graph::delegations`, so a sibling edge links nothing. A part is loose when no outside struct holds a model of it. All six are 0 and strict. Delegations are the right choice over `has` from the declaring group: `parents()` comes from the real holder, so `meta`, `recaps` and `reviews` (held by `jobs`) join the tree of `jobs`. Probes: a lone model gives exactly 1 new item. A runtime holder raises `graph_cross_edges` and `tea_runtime_past_update` (strict). An existing group (`Look`) that holds it raises `graph_core_cross_edges` 594 → 605. A new group that the root holds raises the fan-out. So no group alone lowers the key. |
| R-2 fix sentences advise a group | fixed | `failure.rs` RULES: fan-out, loose parts and LCOM4 each say "add no group … only for this rule", and the tests assert it. |
| R-3 every part reported new | fixed | The detail is `part` or `loose part`. `a_new_loose_part_is_the_only_new_item` passes, and the probe output listed one "New" item with no "Removed". |
| R-4 unreachable goals | fixed | The LCOM4 `[numbers]` lines are gone. The reasons promise no goal of 1. |
| R-5 mutants M2, M3, M5, M8 | fixed | The new fixtures cover each filter (a model and a decision of `core::docs`; `core::ui::View` and the `core` root; `runtime::docs::run`). |
| R-6 move raises fan-out | resolved by decision | 41 → 42 is accepted as honest (main session, auto-approved). The commit states the cause (`background` and `agent_log` are now held by root code). |
| R-7 calls invisible | fixed | `platform_to_pillar` drops the `Kind::Free` filter. 135 → 151, and the fixture pins a call. The baseline comment names the two blind spots that remain (`Stamp`, `owned!`). |
| R-8 two folder rules | fixed | `groups` starts from `folders(core, &NO_PILLAR)`. |
| R-9 root definition | fixed | The module doc and the baseline say "`core::app`, `core::ui` and `core` itself", and the fixture pins `core`. |
| R-10 milestone list | fixed | `exit_words` is added, and the wording is "name a pillar". |
| R-11 end of PILLAR-5 exception | fixed honestly as a gate | `issue = 363` (PILLAR-5) and `issue = 301` (fan-out), with no date. `baseline-check` refuses a shared end, so the gate stays open for the user, and the report says so. |

## Other checks of the brief

- **The move is pure.** `git show -M`: `ending.rs`, `ending_tests.rs` and `leaving_group_tests.rs`
  are 100% renames. `leaving_group.rs` is 94%: the import paths and the `#[path]` change, and
  `Leaving::draw` is removed. Each other hunk only renames a path. `ui::background::draw` now calls
  `query::leaving(app).background().draw(..)` with the same arguments, and `background()` already
  existed (`leaving_group.rs:162`). No test called `Leaving::draw`. No stale `core::leaving` or
  `core::ending` path is left in `src`, `docs`, `tests` or `project-structure.toml` (but see N-4).
- **Naming.** `app/leaving_group.rs` (the group model) next to `app/leaving.rs` (the root's
  handling of its outs) is clear, and the commit explains it. Accepted.
- **Library news, case by case.** On a load, `seen_failed` runs first, then `writes.waiting_paths()`,
  then `waiting.extend(busy)`. Then the same `Msg::Loaded` goes to the library, and the same
  `loaded` routing follows (the old order kept). On an open, `take_blocks` takes `(path, kept)`
  before the update. The library gets the same `Msg::Opened`, and the editor gets `Blocks` on
  `Shown` as before. Each other news becomes the same message and goes through `library_told`, the
  old `library_update` routing. The recursion in `update` happens once, because `message` never
  returns `News`. The `Msg::News` arm in the "done before" list cannot be reached, and that is
  right. No behaviour change. The COMP-4 tests use only `Library`, but see N-2 and N-3.
- **`update.rs` line count.** The change folds a multi-line `Peek::Read` call into one line, and
  `.map(Box::new)` moves before the call. The meaning is the same, and nothing is hidden (about 297
  lines of code).
- **Information mechanism.** `is_information` takes `INFORMATION` plus the prefixes in
  `INFORMATION_STARTS`. `check`, `report::summary` and the acceptance test skip information keys.
  `ungated_problems` requires each information key of the code in `[information]`, with no number
  line. The six `[information]` lines exist with reasons.
- **No `by_design` date and no `Exception approved:` line.** `git diff refactor/pillars-platform
  2f9c1b35`: there is no added line with either.
- Low format note: none. The overlong baseline comment of 6422bab4 is rewrapped in 2f9c1b35.

## Checks run

The build is an archive of 2f9c1b35 in `/data0/tmp-s4/critic-363g2`, with `CARGO_INCREMENTAL=0`.

- `cargo test --test governance`: 524 passed.
- `cargo test --lib -- core::docs core::app`: 894 passed.
- Mutant N-2 (the open always answers `Read`): `core::docs` 539 passed (survives); the full lib
  run killed it through 2 driver tests.
- Mutant N-3 (no busy in the paths that wait): survives the full lib run. The one other failure,
  `setup::doctor::tests::this_checkout_is_the_zendo_repo`, comes from the environment (the archive
  is not a git checkout).
- Probes A to D on the graph (a lone model; a runtime holder; `Look` holds it; `App` holds it):
  the results are under R-1 and N-5.
- Each mutated file was restored, and `diff -r` against a fresh archive of 2f9c1b35 `src` showed
  no difference.
