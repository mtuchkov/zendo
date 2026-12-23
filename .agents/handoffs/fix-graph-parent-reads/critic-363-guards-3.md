---
status: "draft"
date: "2026-12-23"
scope: "commit fbb0b6c8 on refactor/pillars-guards (#363 step 3 part A, round 2 fixes), and a last look at refactor/pillars-platform..fbb0b6c8 and PR #435"
reviewer: "critic with a new context (round 3)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: fbb0b6c8, the round 2 fixes of the guards of the pillars

This review checks the fixes of N-1 to N-5 of round 2. It reads `pillars.md` before (a6c86cc7) and
after (fbb0b6c8) sentence by sentence, runs the mutants of the library news in a scratch copy, and
takes a last look at the PR range and the PR description. Each of N-1 to N-5 is fixed. No
requirement row, term, acceptance test or open-point question changed its meaning through the ten
trims. The only changes of meaning are the intended ones: the extended open point and the new
acceptance-test line. Four low findings remain. **Verdict: ACCEPT.**

## Scope

Reviewed: `git show fbb0b6c8` (each file); `git show a6c86cc7:docs/zendo/internals/pillars.md`
against `git show fbb0b6c8:docs/zendo/internals/pillars.md`; `src/core/docs/library/{news,update}.rs`;
`tests/governance/app_graph/pillar_keys_tests.rs` (`the_graph_keeps_the_pillars`);
`tests/governance/core_update.rs` (the other `leaving` name); `git log` and `git diff
refactor/pillars-platform..fbb0b6c8` for attribution and exception lines; `gh pr view 435`; the
round 1 and round 2 reviews; the report `/tmp/s4-impl-363-guards-a.md` ("Round 2 fixes").

Not reviewed: the generated graph files item by item; parts B and C.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| T-1 | low | `src/core/docs/library/news.rs:90`, `news_tests.rs` | Two mappings of the news are still not pinned by the library tests. Mutant `busy: Vec::new()` in `Msg::Loaded` (the reads that a second zendo held, which `disk.busy` keeps so that a look reads them again) survives the whole lib suite (3560 passed; the one failure is `this_checkout_is_the_zendo_repo`, from the archive). Mutant `read: None` in `News::Opened` survives the news tests (5 other lib tests kill it). The old `Docs::loaded` had the same pass, so coverage did not drop. | COMP-4 | |
| T-2 | low | `docs/zendo/internals/pillars.md:78` | Trim 9 makes the heading `(unit test, tests/graph-baseline.toml; …)`. In the other headings that slot is the place of the test (`tests/governance`). This test lives in `tests/governance/app_graph/pillar_keys_tests.rs`, so the heading now reads as if the test were in the baseline file. The meaning of the test does not change. | - | |
| T-3 | low | PR #435 description | The gate bullet "PILLAR-7 and its acceptance test name LCOM4" is stale after fbb0b6c8: the acceptance test now says that PILLAR-7 counts the loose parts, not LCOM4. "Requirement changes: None (an open point of `pillars.md`)" leaves out the new acceptance-test line. The PR head is still a6c86cc7, so fbb0b6c8 is not pushed yet. | - | |
| T-4 | low | `docs/zendo/internals/pillars.md:57`, `:83`, `:113` | The row PILLAR-7 says "(LCOM4)", while its acceptance test says "not LCOM4". The open point covers this ("reword after the user's review"), and the requirement text waits for the user, so this is the honest interim state. "(in `leaving`)" in the open point still names the group by its old module, which is now `app::leaving_group`. It is still readable. | PILLAR-7 | |

### T-1: two news mappings not pinned

Suggested fix: in `the_library_takes_a_load_with_the_paths_that_wait`, also assert the effect of
`busy` on the library. For example, a later `Msg::Seen` in which the busy file has no backup asks
for a load again (`disk.take_again`). For `read`, give the refused open a `read: Some(..)` and
compare it with the twin, as the test already does. Optional: the gap is old, and N-3 asked only
for the paths that wait.

### T-2: the place in the acceptance-test heading

Suggested fix: write `(unit test, tests/governance; verifies PILLAR-5, PILLAR-6, PILLAR-7)`. It
has the same word count (998 stays).

### T-3: the PR description

Suggested fix: after the push, change the gate bullet to "PILLAR-7 names LCOM4; the gated key is
the loose parts: an open point (auto-approved default) and one acceptance-test line record it; the
requirement text waits for the review of the user". Write "Requirement changes: none (an open point
and one acceptance-test line of `pillars.md`)".

### T-4: PILLAR-7 against its acceptance test

Suggested fix: none now. The user's review of the open point rewords PILLAR-7. Optionally write
"(the leaving group of `app`)" when the open point is next edited.

## Round 2 findings

| Round 2 | Fixed? | Evidence |
| ------- | ------ | -------- |
| N-1 spec does not record the loose parts | fixed | The open point is extended: "PILLAR-7 gates the loose parts of a pillar (no model held outside it), not LCOM4 (information), which counts these models", with Affects `PILLAR-4, PILLAR-7`. The acceptance test gets "And PILLAR-7 counts the loose parts of each pillar, not LCOM4." The front-matter `note` marks it auto-approved for the final review. "No model held outside it" matches the code (`pillar_keys.rs`: a part is loose when no struct outside the pillar holds a model of it). It is shorter than the definition that N-1 suggested, but it is not wrong. The test `the_graph_keeps_the_pillars` skips information keys (`failure::is_information`), so the line is true of the code. |
| N-2 the open test compares empty lists | fixed | Both twins ask the open (`Library::open`) first. The test asserts `Out::Unreadable { why: "locked" }` and outs equal to the plain `Msg::Opened` with `Answer::Refused`. The new `the_library_takes_the_open_of_a_large_document` asserts `Out::Large`. Mutants: refused→`Read` kills the open test (`news_tests.rs:108`); large→`Read` kills the large test (`:145`); `take_blocks`→`None` kills the open test (`:101`). |
| N-3 the load test does not pin the waits | fixed | Two loads: "old", then "new" with `b.md` busy and `w.md` waiting. The library keeps "old" for both. Mutants: drop `waiting.extend(busy…)` kills it (`:70`); pass `Vec::new()` for `waiting` kills it (`:75`). See T-1 for the `busy` field. |
| N-4 dead `leaving` names | fixed | `"leaving"` is gone from `parents` and from the `parent` closure. The doc comment says that the leaving group and the ending are root code that the check does not read. `app/ending.rs` has no `use` and no `crate::`/`super::` path (the only hit is a `pub(in crate::core)` visibility), so "the ending names no neighbour" is true. The other `"leaving"` in `core_update.rs:868` maps the live constructor `app::Msg::leaving` (`src/core/app/msg.rs:175`), so it is not dead. |
| N-5 a root holder hides a loose part | fixed | The module doc of the loose-parts key names the gap, the stray `App` field, the clippy guard and ADR 0048 rule 3, as suggested. |

## The trims, sentence by sentence

| # | Before → after | Same meaning? |
| - | -------------- | ------------- |
| 1 | heading "Layers first, then pillars" → "Layers, then pillars" | yes (`git grep layers-first`: no anchor link) |
| 2 | "Inside each layer … feature that the user sees" → "In each layer … feature the user sees" | yes |
| 3 | "the root (the common parent of the pillars: …)" → "the root (their common parent: …)" | yes ("their" follows "the pillars") |
| 4 | platform "which belongs to no pillar: the engine, terminal, test driver and file layer" → "of no pillar): engine, terminal, test driver, file layer" | yes |
| 5 | "a new pillar is a new folder, so only the user adds it" → "only the user adds a pillar folder" | yes. The lead "The folder is the place" still says that the folder makes the pillar. PILLAR-13 keeps the rule. |
| 6 | Visible outside: "outside the folder of the pillar" → "outside the pillar folder"; "`pub(in …)` or narrower (Design), with the layer `core` or `runtime`: … is visible to the whole layer" → "`pub(in …)` (layer `core` or `runtime`) or narrower (Design): … reaches the whole layer" | yes. The scope of the term is the same: who can name the item, the bound, and the `pub(super)` warning. |
| 7 | Interface: "the items that are visible outside it … the model type is in the interface with no visible field, and so are the constructor of the model and `update`, which the root calls" → "the items visible outside it … calls its constructor and `update`: these, and the model type with no visible field, are in it" | yes. The members are the same (the model type with no visible field, the constructor, `update`), and the root calls the same things. "its" refers to the model, as in PILLAR-4 ("the constructor of its model"). |
| 8 | One page: "as `doc_limits.rs` counts" → "by `doc_limits.rs`" | yes (500 words, the same counter) |
| 9 | heading "keys of `tests/graph-baseline.toml`" → "`tests/graph-baseline.toml`" | the meaning of the test is the same. The place slot is now less accurate (T-2). |
| 10 | open point "and PILLAR-4 and the term mean" → "PILLAR-4 and the term mean", with the new PILLAR-7 clause | yes. The question and the list of models are unchanged; the default grows by the intended clause. |

No requirement row (PILLAR-1 to PILLAR-17), no Retired line and no other open point changed:
`git show fbb0b6c8 -- docs/zendo/internals/pillars.md` has hunks only at the note, the lead, the
Terms, the acceptance test and the last open point.

## Other checks of the brief

- **PR range** `refactor/pillars-platform..fbb0b6c8` (6 commits, 48 files): no added
  `by_design` date, no `Exception approved:` line, no AI attribution in the commits or the files.
  The commit message passes `.githooks/commit-msg`.
- **Version:** no commit of the range changes `Cargo.toml` (0.165.118 throughout). That follows
  VERSION.md (ADR 0041: only a release commit changes the version). The "Commits" section of
  AGENTS.md still asks for a bump in each commit, which is an older rule, outside this PR.

## Checks run

The build is an archive of fbb0b6c8 in `/data0/tmp-s4/critic-363g3`, with
`CARGO_TARGET_DIR=/data0/tmp-s4/critic-363g3/target CARGO_INCREMENTAL=0`.

- `cargo test --lib -- core::docs::library::news`: 4 passed.
- `cargo test --test governance`: 524 passed (with `doc_limits` and `traceability`;
  `documents_over_limit = 0` holds; pillars.md "tests name 6 of 15 requirements", the baseline
  matches).
- Word count of `pillars.md` with the rule of `doc_limits.rs::words`: 999 (a6c86cc7) → 998
  (fbb0b6c8).
- Mutants of `news.rs` against the news tests: extend, refused, large, no-waiting and blocks are
  killed. `busy` and `read` survive (T-1). Against the whole lib: `busy` survives (3560 passed;
  `this_checkout_is_the_zendo_repo` fails from the archive), and `read` is killed by 5 tests in
  `core::ui` and `runtime::docs`.
- Each mutant was restored from a copy, and `cmp` confirmed the restore.
