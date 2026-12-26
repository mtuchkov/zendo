# Critic of R1 part G, round 2 (fixes F1-F7 of critic-r1g.md)

Change: `git diff 0d3fbf0f f33812a8` (chain `172b1108..f33812a8`, autosquashed, 4 commits); gate draft
`r1g-gate` `d440d961` (`r1g-gate-pr.patch`, `r1g-gate-pr-body.md`). Clone `/data0/tmp-s4/s6/crit-r1g2`,
target `/data0/tmp-s4/s6/crit-r1g2-target` (deleted at the end).

## Verdict

**Changes requested: 1 medium, 4 low.** F2, F3, F5, F6 and F7 are fixed. F4 is fixed, but the cuts
that made room for it are not recorded (N4). F1 (a) is mostly honest now, but two places still claim
a walk measure that does not exist (N1, N2). The user items are stale in one place (N3). The medium
finding (N5) is a defect outside the change: the full check is red in this clone. A flow test passes
or fails depending on the path of the clone. The change did not cause it, but AGENTS.md (Defects)
requires a fix in the PR, in a commit of its own.

## Findings

| # | Sev | Where | Finding | Suggested fix |
| - | --- | ----- | ------- | ------------- |
| N1 | low | `tests/core-baseline.toml`, comment of `model_cells` (commit 3, `8c126f988`) | F1 incomplete. The comment still says that `WALKED` went "as a change of the items keeps the count of its walk in the list and a walk of a read gives its own count". That is the claim F1 removed from `items.rs`. A change keeps the count of the items that it *moves*, and a read through `iter`/`iter_from` gives no count; only `name_prompt::conversation` counts its own two walks. | "...as a change of the items keeps in the list the count of the items that it moves (a walk through `iter` or `iter_from` counts nothing)". |
| N2 | low | `crates/zendo-core/src/core/agent/chat_draw_probe_tests.rs:470` (column `walked`), `:547` (`thread_probe_of_a_long_turn`, BUDGET-1: "10 draws of a turn of 20,000 items: … items walked {}") | F1 incomplete. The doc of `Work` is honest now ("a draw moves none"), but the probe output still prints a walk measure. For the draw probe the number is 0 by construction, and it reads as "the draws walked no items". | Rename the label (and the field and `items_walked`) to `moved`, or drop the number from the draw probe. |
| N3 | low | `/data0/tmp-s4/s6/r1g-user-items.txt`, item 14 | (1) D-RG5 still says "the proposed retirement of PILLAR-7 is in the Retired line". After F4 it is an Open points row. (2) D-RG2 says that production "needs two small changes" for the `&mut` walk. The round-2 report and `walk-attempt.patch` show three files (`life.rs`, `events.rs`, `name_prompt.rs`). | Fix both sentences. Add the cuts of N4 to D-RG5. |
| N4 | low | `docs/zendo/internals/pillars.md` rev 8 (round-2 cuts to stay at 999 words) | Three cuts are named nowhere: not in the note, not in the round-2 report, not in D-RG5. (1) The groups paragraph lost "and asks for the rest in its outs". That design statement was kept on purpose in rev 6, and the new PILLAR-11 text does not carry it. (2) Terms lost "(layer `core` or `runtime`)", so `<layer>` in `pub(in crate::<layer>::<pillar>)` is now undefined. (3) "Seams, the flows between the pillars" lost its gloss. | Restore (1) and (2), cutting words elsewhere (for example the repeated "(PILLAR-11)" pointer). Or record all three in the note and in D-RG5. |
| N5 | medium | `tests/sessions_term/handoff.rs:63-68` (`args`), used by `claude_code_starts_if_the_turn_does_not_stop` (`:221`); not in the change | A test that passes only by chance (AGENTS.md, Defects). `args` joins the rows of the terminal with `lines().collect()`. When the 80-column screen wraps the mock output at the space of "Continue it.", the space is lost and the text reads "Continueit.". The wrap point depends on the length of the temp folder `zendo-ui-handoff-late-<tag>`. `test_folder::tag()` hashes `CARGO_MANIFEST_DIR`, the clone path. In this clone the tag has 18 digits, and "Continue" ends at column 239: the space falls on the last column of row 3. The test fails the same way on a second run, deterministically. The mock session ID (`mock-<n>`) can shift the wrap too. The file has not changed since `5b5286b83`, an ancestor of the base, so the change did not cause it. | In its own commit, which names the defect and its cause: make `args` see through a wrap. For example, compare with all whitespace removed (`args(&a).split_whitespace().collect::<String>().contains("Continueit.")`), or join the rows with the wrap flag of the screen. Then rerun the full check. |

## Fix check (F1-F7)

- F1 (a): `items.rs` (both docs), the event test (renamed `an_event_of_the_agent_moves_a_bounded_number_of_items`,
  BUDGET-1 dropped, and its comment says that no test guards against a walk of all items on each event), the rows
  test (BUDGET-1 dropped), the doc of `Work` and `items_walked`, and the message of commit 3 ("The cost: …") now
  state only what holds. N1 and N2 are left. No spec or doc names the old test name. The user item (D-RG2) is
  complete in substance: the loss, mutation M1, BUDGET-1 keeping only its timing tests, the three choices with the
  default (a), and the patch of the attempt. The claim of the attempt holds: `walk-errs.txt` lists 78 errors,
  about 62 of them in `tests/`.
- F2: the doc of `conversation` and D-RG1 say that it counts only its own walks. Fixed.
- F3: user item 15. Fixed.
- F4: PILLAR-11 has the suggested wording. The PILLAR-7 proposal is an Open points row (the word "retires" does not
  match the `etired` scan of traceability). The note of rev 8 is updated. Fixed, but see N4.
- F5: `failure_tests.rs` names only ADR 0048, #229 and D-R1-12. Fixed.
- F6: the header of `.githooks/graph-changes.sh` is updated in the gate patch, and the body and user item 17 name
  it. Fixed.
- F7: the gate body, the commit message, user item 16 and the open point name the fan-out half. Fixed.

## Evidence

- The full check on `f33812a8` (exact tree): clippy `--all-targets -D warnings` ok. nextest: 5677 passed,
  **1 failed** (N5), 14 skipped. Log: `/data0/tmp-s4/s6/crit-r1g2-full.log`. The single rerun of the failing
  test to show it is deterministic: `crit-r1g2-handoff.log`, same "Continueit." text. Doc tests, fmt `--check`,
  and `.githooks/baseline-check.sh --base 172b1108` (all five baselines) ok: `crit-r1g2-rest.log`. The tree
  stayed clean (graph current).
- The doc checks of commit 1: the docs of `49022b068` are byte-equal to the tip (`git diff 49022b068 f33812a8 --
  docs` is empty), so `doc_limits` and `traceability` at the tip cover them. pillars.md ends at 999 words.
- The four messages and the gate message pass `.githooks/commit-msg`. Author and committer are the user. No
  attribution, no version bump, no `docs/book` change.
- Gate: `git format-patch -1 d440d961` equals `r1g-gate-pr.patch`, and `git apply --check` on `f33812a8` is ok.
- I planted no mutations in this round: the fixes are text, except the test rename.
