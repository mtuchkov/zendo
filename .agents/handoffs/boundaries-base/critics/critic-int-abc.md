# Integration critic of parts A, C, B on boundaries/base (229dfba52..a8a318211)

Clone `/data0/tmp-s4/s6/crit-int-abc` at `a8a318211` (read-only, clean). Scratch files
`/data0/tmp-s4/s6/crit-int-abc-tools/`. No build, no commit, no push.

## Verdict

**Changes needed: 2 medium, 3 low.** The trees, the squash messages, the gate lines, the
architecture note and the row-20 guide all hold. The two medium findings are in
`review-of-the-user.md`: the part C decisions are missing (the file says that part C has none), and
one known limit of critic-b is missing. This limit is a bypass against `main`. The low findings go
to the handoff.

## Findings

| # | Location | Severity | Finding | Suggested fix | Outcome |
| - | -------- | -------- | ------- | ------------- | ------- |
| M1 | `.agents/handoffs/boundaries-base/review-of-the-user.md`, "Decisions of the parts", last bullet ("Part C has no decision of its own"); "The decisions of the user", bullet 3 | medium | This is false to its source. Brief impl-c step 5 asks for the hook rule as "auto-approved for the final review of the user (`D-C1..`)". `orchestrator-state.md` (19:2x) records "impl-c DONE: … D-C1..D-C8". `c-report.txt` has no D-C list, and no file under `/data0/tmp-s4/s6/` holds one (`grep -r 'D-C[0-9]'` finds only the orchestrator line and the brief). So the eight decisions exist only in the handback of impl-c. The handoff then lists choices of the agent under "The decisions of the user": the hook checks every pull request to `main`, not only a Feature or a Task. It also leaves out a stricter change to an existing check: since 1a87459c, an item of `## Requirement changes` inside an HTML comment no longer counts (hook header; test `a_requirement_item_in_a_comment_is_no_item`; critic-c). The user said only "make the rules to publish arch notes in every PR". | Get D-C1..D-C8 from the handback of impl-c (orchestrator transcript, or SendMessage to impl-c). If it is lost, rebuild the list from the message of `1a87459c` and the hook header. Add a "D-C*" block next to D-A*/D-B*, auto-approved. Move the enforcement by the hook out of "The decisions of the user". Name the stricter comment rule. | open |
| M2 | `review-of-the-user.md`, "Known limits", item "critic-b, KL1–KL3" | medium | One known limit of critic-b is missing: "Not part B, recorded only: against main (`31f37065`), P8b and P10 pass. Main has no `lists-baseline.toml`, so its tables are new …, and main's `documents_over_limit` is 16." So `baseline-check.sh` against `main`, the base of the pull request that G1 is about, lets through a new named exception, and a rise of `documents_over_limit` up to 16. This is a gap that lets a guarded rule be bypassed. The orchestrator recorded it ("vs main a new exception in lists-baseline passes"), but the handoff did not. The user decides G1 against `main` without it. Smaller gap: the list "Review holds …" leaves out critic-b's "the public `step::update` and the testing hooks (MSG-2 row)". | Add both, quoted from `critics/critic-b.md` ("Known limits"), to the critic-b item, and point to it from "G1 against `main`". | open |
| L1 | `review-of-the-user.md`, G-C1 ("Claude Code reads AGENTS.md only through it") | low | This reason is not borne out. The repository has no `CLAUDE.md` (also none in `/data0/src/zendo`). Yet this critic session got `/data0/src/zendo/AGENTS.md` as project instructions. The gate itself still stands: the words of the user name `CLAUDE.md`. | Drop "only through it". Keep "the words of the user name `CLAUDE.md`; the repository has none". | open |
| L2 | `review-of-the-user.md`, D-B4; same wording in the message of `01dc207a` | low | "name no removed file (`keys-baseline.toml`, `counts-baseline.toml`, `code_size/`)" reads as if these were the removed files. They are the new fixture names (b-report D-B4: renamed from `graph-baseline.toml`, `core-baseline.toml`, `core_source/`). | "the fixtures are renamed to `keys-baseline.toml`, `counts-baseline.toml` and `code_size/`". | open |
| L3 | `.agents/handoffs/boundaries-base.md`: head line, §3 "Parts A, C and B", the note under the table of saved branches, §4 step 1 | low | These are stale since the push of 20:2x. The file says "not pushed (origin `1a87459c` until the push)", `ci/chain-tip` at `d0b2b75a` (now `dac06a6a`), "B and the docs commit not pushed", and that the parts are "not on origin" (now `wip/part-a` `d708af53`, `wip/part-b` `5d4d9da7`, `wip/part-c` `94298069`). Step 1 "Push …" is done. Each line is phrased as a snapshot, so nothing in it is false at the time of writing. | Update in the next docs commit (with M1 and M2). | open |

## Evidence

1. **Trees.** `git diff d708af531 678a7b9b9`, `git diff ec2fdbd0c 1a87459c6` and
   `git diff 5d4d9da7a 01dc207a2` are empty. The part sources descend from `229dfba52`. The diff of
   C alone equals its reviewed tip: `diff <(git diff 229dfba52 942980694) <(git diff 678a7b9b9 1a87459c6)`
   gives no output. `git diff --name-only 01dc207a2 a8a318211` lists only `.agents/handoffs/` (9 files).
   The diff of `229dfba52..a8a318211` leaves these unchanged: traceability baseline, doc-limits
   baseline, snapshots, `project-structure.toml`, `docs/book`. `Cargo.toml` changes one comment;
   there is no version bump.
2. **Messages.** `.githooks/commit-msg` exits 0 for all 4 commits. The author is the user. There is
   no Co-Authored-By or tool line, and "CLAUDE.md" appears only as a file name. The claims were
   checked against the diffs:
   - A: `Task` is in `zendo-base` `shared/task.rs` and re-exported from `app`. `docs_said` is
     `pub(in crate::core::app)`. `HeldWrite`/`Move` replace `Out::Cmd`. Baseline 5→0, 241→236,
     80→79.
   - C: 11 files, as the message says. Workflow job `description` of "Requirement changes".
   - B: 118 files, −36,717/+358. The 9 `[numbers]` items: 79−9=70 ✓. Three baselines remain.
     `assert!(!listed.is_empty())` is removed, as recorded.
   - Docs: as its message says.
3. **review-of-the-user.md.**
   - Checked against `a-report.txt`, `b-report.txt`, the critics and `int-abc-logs/b-bc-{base,main}.log`:
     D-A1, D-A2 (including `tea_edges_past_the_parent` 85→80, seen in `tests/app-graph.md`), D-B1..D-B7,
     D-O9..D-O11 (PR #436 body has `## Architecture`, checked with `gh pr view`), and the G1 lines.
     The 9 keys and numbers and the two tables match. Against `31f37065` there are 5 core keys and
     numbers.
   - G-C1 and G-C2 match `c-logs/gates.diff`. The 7 status changes match b-report items 1–7.
   - LA-1, LA-2, critic-c's limits, KL1–KL3, critic-a #1, critic-c #1, N1, N2 and the CI fact are
     true to their sources. The 8 `information.*` lines are the same in the CI logs
     `d0b2b75a`, `6bd95266`, `db95bf0a` and `19e350e8`.
   - No gate is called approved. The text says "auto-approved …, but the gates". The new text adds no
     `Exception approved:` line. The old "G1, open" section carries a superseded note.
   - Gaps: M1, M2.
4. **Other documents.**
   - `boundaries-base.md`: row 17 range `36bcd19a..3e16bfcc` is ancestral; all named commits exist.
     Staleness: L3.
   - `s6-state.md`: the counts match `git show --stat`. 4,328→4,106 matches critic-b
     (−223 +1).
   - `architecture-note.md`: `sh .githooks/pr-requirements.sh --body` exits 0 on the file and on
     the `## Architecture` section alone. 815 words.
   - `row20-guide.md`: all 32 test names have one `fn <name>` (`git grep`). The other backticked
     tokens are keys and shell words. The named paths are files of the scratch repository.
   - The live files (AGENTS.md, `.github`, `.githooks`, `.skills`, `crates`, `src`, `tests`,
     `project-structure.toml`) name no deleted check.
