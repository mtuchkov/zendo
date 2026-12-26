# Critic of R1 part G, round 1 (plan part 0, 11.1, 11.2, the 11.4 gate draft)

Change: `172b1108..0d3fbf0f` (4 commits, branch `r1g`); gate draft `r1g-gate-pr.patch` (one commit on
`0d3fbf0f`) and `r1g-gate-pr-body.md`. Clone `/data0/tmp-s4/s6/crit-r1g`, target
`/data0/tmp-s4/s6/crit-r1g-target` (deleted at the end).

## Verdict

**Changes requested: 1 medium, 6 low.** The full check is green, no number rises, the gate draft is
correct and test-first. The medium finding: 11.1 takes more of the walk measurement away than D-RG2
says. Since `iter`/`iter_from` count nothing, the event test of BUDGET-1 now sees only the moves of
`Items::insert`. A full walk of the thread on each event passes (mutation M1).

## Findings

| # | Sev | Where | Finding | Suggested fix |
| - | --- | ----- | ------- | ------------- |
| F1 | medium | `crates/zendo-base/src/core/shared/items.rs` (`iter`, `iter_from`, `walked`); `crates/zendo-core/src/core/agent/conversation/transcript_tests.rs` (`an_event_of_the_agent_walks_a_bounded_number_of_items`); `chat_draw_rows_tests.rs`; `chat_draw_probe_tests.rs`; D-RG2 | D-RG2 says that only the three reads through `&` (and the read of the rows) lose their measurement. In fact the walks of `update` itself lose it too. Before, each item that `iter`/`iter_from` visited counted, so a walk in an event handler failed the test. Now `walked` counts only the moves of `insert`. M1 adds a full walk of the 4,000 items to `transcript::update` on every event. It **passes** at `0d3fbf0f`, and the same plant **fails** at `172b1108` (40 vs 4,000 per event). Production code walks the items in `transcript/life.rs:86,94,117` and `app/events.rs:131`. The same gap applies to draws: the rows test lost its count, and the `walked` column of the probe is now always 0 for a draw. The text overclaims in three places. The test comment says "changes its item and walks no other items". The doc of `Items::walked` says "a test counts the work of an event". The rows test and the probe still name BUDGET-1. BUDGET-1 itself is still verified only by its timing acceptance tests. Their gates are in ms, and a walk of 4,000 items does not reach them. So the deterministic guard against O(n) work per event is gone, and the user is not told. | (a) Honest record: D-RG2, the user items, the commit message and the comments say that the event test measures only the moves of `insert`, not walks through `iter`/`iter_from` in `update`, and not draws. Drop BUDGET-1 from the comments of the tests that no longer measure it. (b) Where it is feasible without a cell, bring back a deterministic count of the walks. One option: the walking API takes `&mut self` and counts in `walked`. A view or a read through `&` then cannot walk the list, which the index already avoids, and the compiler holds "no read walks the items". Another option: an explicit counter passed down, as D-RG3 did for `Wanted`. If neither fits, name the loss of the event path to the user as part of D-RG2. |
| F2 | low | `crates/zendo-base/src/core/shared/agent/name_prompt.rs` (`conversation`), D-RG1 | The count of the name-prompt walk is self-reported. `conversation` counts only the walks that it wraps in `inspect`. M2 adds an uncounted `items.iter()` walk and **passes** `the_conversation_is_the_one_of_a_walk_of_all_items`. Also, a `pub fn` of production now returns a test-only count, and its only caller drops it (`.0`). That is the "count returned by each read" that D-RG2 rejects for the other reads. | Say in D-RG1 that the count covers only the walks that `conversation` counts itself. Or fold it into the fix of F1, so that one counted walk API serves both. |
| F3 | low | `docs/zendo/internals/seams.md` rev 5, seam 1 row | The row now says that the agent decides "the prompt with the note in front from docs". The code still builds the prompt in the root (`crates/zendo-core/src/core/app/chat_prompt.rs::prompt_text`, which reads `app.docs`) until R1 10.1. The rev 4 row matched the code. If 10.1 is dropped under the stops rule (§6), the row stays false after R1. | Add to the user items or the handoff: seam 1 depends on 10.1, and the row goes back if 10.1 is dropped. Or add a "Known defects" line that 10.1 removes. |
| F4 | low | `docs/zendo/internals/pillars.md` rev 8 | (1) The PILLAR-11 wording is elliptical: "…and a decision into the receiver of its message, which decides with the facts in it; for the data of two pillars, the pillar whose state changes." It is unclear whose message "its message" is, and the last clause has no verb. (2) "Proposed retired with the graph (step 12b of R1): PILLAR-7." sits in the Retired paragraph. `traceability.rs` reads every line that contains "etired" as retired IDs, so a live ID of the ASR table is now also in the retired set. That is harmless today, but a proposal that waits for the user belongs in the Open points table. | (1) For example: "…; a decision shall go into the component that receives the message that it answers, and a decision on the data of two pillars into the pillar whose state it changes." (2) Move the PILLAR-7 proposal into Open points (default: retired with 12b). |
| F5 | low | gate: `app_graph/failure_tests.rs` (`the_nine_numbers_above_0_are_information`) | The test names COMP-1, COMP-2, COMP-4, COMP-7, COMP-8 and PILLAR-7. It turns their number gates off and verifies none of them, yet traceability counts it as naming them. | Name only ADR 0048, #229 and D-R1-12. |
| F6 | low | gate: `.githooks/graph-changes.sh:13-14` (not in the patch) | The header still says that the named exceptions show "only through the key `governance_exceptions`" of `tests/graph-baseline.toml`. After the gate that key is gone. The nine numbers now sit inside `[information]`, and the script reads only the lines before the first table, so its PR comment no longer shows them either. | Update the header in the gate patch, or name the reduced comment in the body. |
| F7 | low | gate vs `pillars.md` rev 8 (PILLAR-7, `the_graph_keeps_the_pillars`) | The gate makes `graph_root_fan_out` information at 11.4. From then on, PILLAR-7's fan-out is ungated, and the acceptance text "no count is above its baseline" no longer holds for it. But rev 8 says that PILLAR-7 retires "with the graph (step 12b)". | Say in the gate body and the user items, and in the PILLAR-7 open point of F4, that the fan-out half leaves the gate at 11.4. The loose parts stay strict at 0. |

## Mutations (each reverted with `git checkout HEAD -- <literal path>`)

| # | Plant | Result |
| - | ----- | ------ |
| M1 | `transcript.rs::update`: `threads.get("k").map_or(0, \|t\| t.items.iter().filter(\|_\| true).count())` on each message | **survives** at `0d3fbf0f` (`an_event_of_the_agent_walks_a_bounded_number_of_items` passes). At `172b1108` the same plant fails: left 40-45 vs right 4,000-4,005 per event (F1) |
| M2 | `name_prompt.rs::conversation`: an extra `items.iter().filter(\|_\| true).count()` | **survives** (F2) |
| M3 | `find/list.rs::find_meta`: no insert into `Wanted` | killed: 92 find tests fail (D-RG3 keeps its behaviour) |
| M4 | `driver_steps.rs::commands_of` also sets `sent` | killed: `a_probe_of_update_leaves_nothing_to_settle` fails at line 297 (D-RG4 test bites) |
| G1 | gate: lists-baseline `governance_exceptions = 84` (base 83) | killed by `baseline-check.sh`: "84, above 83 at the base" (the count still ratchets after the move) |

## Evidence

- Full check on `0d3fbf0f` (exact tree): clippy `--all-targets -D warnings` ok; nextest 5678 passed,
  14 skipped, 0 failed; `cargo test --doc` ok; `fmt --check` ok; `.githooks/baseline-check.sh --base
  172b1108`: all five baselines ok. Log: `/data0/tmp-s4/s6/crit-r1g-full.log`.
- Numbers base → head: `model_cells` 2 → 0 (its `[numbers]` item gone, so the line is strict);
  `governance_exceptions` 84 → 83. No other baseline number changed. Snapshots: no diff.
- Commit 2 (`1612aad17`), clean checkout: `nextest -p zendo-checks` passes 594/594, so the graph and
  the baselines are current in the middle commit. Commit 3 regenerated `app-graph.md`
  (`governance_exceptions`, the LCOM4 line of `Items` with `walked`), and commit 4 needs none (tip
  green).
- The four messages pass `.githooks/commit-msg`, and so does the gate message. Author and committer
  are the user. No attribution, no version bump, no `docs/book` change. No new `testing` hook, no
  `cfg(test)` re-export, no exception or `by_design` line. `Driver::arrange` and `arranged` are gone
  everywhere but the checks' own parser and fixtures (those go in 12a).
- Docs: both files are draft; doc_limits and traceability pass (1,000 words each). PILLAR-11 was
  changed in place (no new ID), PILLAR-6 kept. The D-RG5 cuts lose nothing a reader needs: the
  "Retired identifiers are never reused" rule is in AGENTS.md, the "Root decides" column held
  "none" but in seam 1, and the open point's PILLAR-7 clause repeats the acceptance text.
  User item 13 (PILLAR-1 still allows `seams`) is properly left to the user.
- Gate draft: `git apply --check` on `0d3fbf0f` ok. Test first: with the patch but the old
  `failure.rs`, both `failure_tests` fail ("still gating: [the nine]"). With the patch:
  `nextest -p zendo-checks` 596/596, clippy `-p zendo-checks` ok, fmt ok. `baseline-check --base
  0d3fbf0f` with the draft body fails with exactly the nine "information.<key> is new" lines (the
  fenced block is inert). With the nine lines unfenced it passes, and `governance_exceptions` 83 → 74
  is accepted across files (`was` falls back to the base graph baseline). The body lists exactly
  the nine lines. The D-RG6 fixture change (`graph_decisions_outside_owner` as a stray information
  key) is sound while that key gates.
- 11.2: the old test checked the correction message of an arranged world, a feature that is now
  gone, and that no command waits after `commands_of`. The new test keeps "no command waits" and
  adds that a probe marks no `Frame` and that a later settle sends nothing (M4 shows it bites).
- Logs: `crit-r1g-m1.log`, `crit-r1g-m1base.log`, `crit-r1g-m23.log`, `crit-r1g-m4.log`,
  `crit-r1g-gate0.log`, `crit-r1g-gate1.log`, `crit-r1g-bc-draft.log`, `crit-r1g-bc-appr.log`,
  `crit-r1g-mid2.log` (all under `/data0/tmp-s4/s6/`). The first middle-commit log
  (`crit-r1g-mid.log`) is void: I checked out the tip while that run read the sources, and the
  clean rerun is `mid2`.
