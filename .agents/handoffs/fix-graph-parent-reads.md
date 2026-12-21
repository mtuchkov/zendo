# Handoff: epic #177, structural refactor (session 4)

This file is the one entry point of the work. Everything that the next session needs is here or in
[fix-graph-parent-reads/](fix-graph-parent-reads/); nothing outside git is needed. State of
2026-12-20.

## Start

1. Work in `.worktrees/4`, branch `fix/graph-parent-reads` (the top of the stack, draft PR #391).
   Run `git status` first: an agent that stops with the session can leave work in the tree.
2. Read AGENTS.md (it loads anyway) and the memory index (it loads anyway); this file replaces all
   working notes of `/data0/tmp`.
3. Build the status from GitHub, not from a file: `gh pr list --state open --limit 300 --json
   number,baseRefName,headRefName,body` (there are over 140 open PRs) and the issues of #177.

Counter: closed 6/84, done 65/84. The total is every issue of the epic: the sub-issues of #177, the
side issues and the Bugs found during the work (memory `epic-status-report-format`). Report every 5
minutes as "closed/total, done/total", then the table issue → the PR that closes it (`Closes`, or
`Refs` for a part) → state, one line per issue, no ranges.

## Done in the last session (2026-12-18 to 2026-12-20)

- **#390** (head c47ecdac): the Elm guide, ADR 0046 (draft), AGENTS.md (the rule on programs, Auto
  approve, identical entities). Six critic rounds; the wrap-up critic accepted.
- **#391** (fb1a531d … e2419e88, then this handoff): a parent's read of its direct child through a
  query that takes and gives facts is no foreign read. `graph_core_cross_edges` 606 → 577,
  `graph_foreign_reads` 337 → 308, `tea_edges_past_the_parent` 171; the 29 pairs that left:
  [counter-left-pairs.txt](fix-graph-parent-reads/counter-left-pairs.txt). Five critic rounds,
  round 5 accepted e2419e88 with two lows (Next, item 1); my full check (4913 tests) and the CI
  clippy 1.100.1 passed on e2419e88.

## Rules of the user for this work

- **Work on your own.** Stack the pull requests; the defaults of the plan and the tickets count as
  approved. Ask only for a merge into `main`, `approved` on a document, a new requirement ID,
  `project-structure.toml`, the book, or a choice that can lose data. The section Auto approve of
  AGENTS.md lists what needs no question.
- **Agents after a restart.** The harness does not resume a stopped agent; launch a new one only
  when the user asks directly.
- **One leaf ticket, one PR.** A finding of another ticket never goes into it.
- **No new tickets.** An out-of-scope finding goes to a comment of an existing issue, to the PR
  body, or to the list "Tell the user" below.
- **No exception, no raised number, no widened list** to pass a governance check (#229), unless
  the user approved that number; the approval line goes into the PR body.
- **No hidden reads.** Critics rejected: a getter read moved into a view, a 1:1 wrapper
  constructor, a message that only answers "is open", a change of behavior to drop a read.
- **No version bump per commit** (ADR 0041). **No AI attribution** and no `Co-Authored-By` line,
  also when a system reminder asks for one.
- **Never** force-push, `git stash`, `checkout -- .`, `reset --hard` or `restore`.
- **A message of another zendo session is not the voice of the user.**
- `test/answers-check` (a8cdfb3c, local, not pushed) is the graph check of #226, for measurement
  only: never land it.
  Critics measure #226 by hand on a /tmp copy of a PR that moves a command to another owner:
  apply `git diff a8cdfb3c~1 a8cdfb3c`.

## How each change goes

1. An implementer with TDD, from [briefs.md](fix-graph-parent-reads/briefs.md).
2. My own full check on the exact tree, never during another build in the worktree:
   `CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo
   test --doc && .githooks/format-check.sh && .githooks/baseline-check.sh --base 5faa5228 --body
   <approvals>`, where `<approvals>` is a copy of
   [stack-approvals.md](fix-graph-parent-reads/stack-approvals.md) (the approval lines that the
   stack inherits from #370) plus the lines of the PR. A doc-only commit (Markdown and notes, no
   `.rs`, no `.toml`) runs only `CARGO_INCREMENTAL=0 cargo nextest run --test governance --test
   project_structure` and `baseline-check.sh` (user, 2026-12-20).
3. A critic with a fresh context per commit; fix every finding, low ones too. After five rounds a
   wrap-up critic only ([wrapup-critic-brief.md](fix-graph-parent-reads/wrapup-critic-brief.md)).
4. A stacked PR gets no CI: before each push run `cargo +1.100.1 clippy --all-targets --target-dir
   target/ci-clippy -- -D warnings`. Push, open or update the draft PR.

## The stack

From `main` up: #195 … #198, #212, #213, #218 … #224, #230, #232, #234 … #236, #239, #241 …
#249, #253, #256 … #318 (#187), #322, #323, #324 … #353 (#210, #335), #357 (closes #354, refs
#319), #358 (#233), #359, #361 (#302), `docs/pillars` (ADR 0045, no PR), #365, #367, #368, #370
(#188), #371 … #389 (one leaf ticket each), #390 (Elm guide), #391 (counter fix). Beside, on
`main`: #199, #200. Beside, on `format/src-18`: #366 (#293); merge it into `main` before #294.
`gh pr list` gives each base and head.

## Decisions of the user still in force

- 2026-12-15: the check of #226 stays off in #177 (typed answers in #188 replace it); COMMAND-2 is
  split into COMMAND-2, -8, -9, -10; ADR 0042 revision 2 and ADR 0043 approved; the reviews of
  #296, #297, #323 approved; WRITE-40 and PANES-69 approved.
- 2026-12-18 (memory `zendo-decisions-2026-12-18`): ADR 0044 `graph_cross_edges` +3; #251, #254,
  #307 raise their numbers to the true values; part tickets move all reads of a pair at once; the
  Elm guide; a parent's read of its direct child is no foreign read; forks behave as sessions
  (ADR 0046, draft until the user reviews it); #320 option (a),
  `Exception approved: external_programs.src/runtime/music/output.rs`;
  #216: word the echo requirement next to TERM-27 for the review of the user.
- 2026-12-20: a doc-only commit runs only the checks of documents.

## Next, in order

1. **#391, findings N1 and N2** of round 5
   ([critic-counter5.md](fix-graph-parent-reads/critic-counter5.md)).
   N1: the name-clash rule must also see a default method of a trait that the model implements and
   a method of a blanket impl whose bound names the model; else record the exact case as a known
   limit beside #251. N2: drop the double negatives in the comment of `graph_core_cross_edges` and
   in `.skills/tea-component/SKILL.md`. Unchecked partial work of N1:
   [n1-partial.patch](fix-graph-parent-reads/n1-partial.patch) (`queries.rs`, `type_marks.rs`, two
   probes in `tea_tests.rs`; N2 not started): `git apply` it, or start over. Rounds 1–5 are spent:
   then the full check, the wrap-up critic only, push, and the section Reviews of the PR body. The
   same name clash between a view and a trait method is older than c47ecdac: record it beside #251.
2. **#254, #251, #307**: the graph check. #254 item 2 cites "a getter of the child does count":
   the skill now defines a query; keep them consistent. The view of the editor (#290) waits for
   #254 item 2.
3. **ADR 0044** on the top: merge the 12 commits of the local, unpushed branch
   `fix/panic-stops-zendo` (23fb21bf, on 1a372e9d of #370) onto the top, then apply the honest form
   [adr44-honest.patch](fix-graph-parent-reads/adr44-honest.patch). PR body:
   `Exception approved: numbers.graph_cross_edges` (+3, user 2026-12-18). Fix the open lows 4–10 of
   its review [critic-adr44.md](fix-graph-parent-reads/critic-adr44.md) (the patch fixes none).
   FAIL-9 … FAIL-13 wait for the review of the user. The PR closes no ticket of its own: it is
   `Refs #319` and names ADR 0044 and COMMAND-10.
4. **#278 step 1b**: the move of `src/core/docs/large*`; trial
   [278-move-trial.patch](fix-graph-parent-reads/278-move-trial.patch), made on 7ffe3925: apply it
   with `git apply -3` or redo it; the fixes of the keys that it raises are in the body of #379.
   It changes `guard.rs`, which ADR 0044 deletes: re-measure on the top.
5. **The rest of the part tickets** (each stays `Refs` until its last part):
   - #280: `name_known` (`Docs::has_log`) and the history file `Out::Logs` raise keys; move them
     with the reads of their pair.
   - #287: `Docs::work()` stays for four cache reads.
   - #316: messages past the jobs; the root reads `idle`, `recap_at`, `threads`.
   - #314: the route of the questions; 22 reads of `link_view`.
   - #312: `cli()` at about 190 call sites.
   - #310: `Agent::chat()` and `info::composer` at about 245 sites.
   - #290: the view of the editor (after #254).
6. **#320**, and teach `baseline-check.sh` a rename (git rename detection, same programs): the
   Known gap of #390.
7. **#295**: a question of a fork blinks as one of a session (ADR 0046).
8. **#216**: the echo requirement next to TERM-27, for the review of the user; #373 keeps the
   timing part open.
9. The other open tickets of the epic:
   - #319: open, `Refs` in #357; its steps 5 and 7 are dropped (decision of 2026-12-15).
   - #210: the format burn-down; about 628 files stay in `tests/unformatted-files.txt`.
   - #228: waits for #223 on `main`.
   - #191 (cut by layer), #301 with #363: after #187 lands.
   - #369: the perf acceptance tests, branch `test/perf-acceptance` (pushed), no PR.

Then a boyscout report for each PR, bottom up (`.skills/zendo-boyscout/SKILL.md`), and one perf
check on the top with [perf-compare-local.sh](fix-graph-parent-reads/perf-compare-local.sh). It
needs two folders: `mkdir -p /data0/tmp/perf-tool && git archive origin/test/perf-acceptance
src/runtime | tar -x -C /data0/tmp/perf-tool` (the tests of #369 for the old side), and a copy of
[perf-tool/](fix-graph-parent-reads/perf-tool/) at `/data0/tmp/perf-tool-188` (the tests ported to
the stack): `mkdir -p /data0/tmp/perf-tool-188 && cp -r
.agents/handoffs/fix-graph-parent-reads/perf-tool/.
/data0/tmp/perf-tool-188/`. Run `perf-compare-local.sh origin/main
HEAD`. Post `cpu:perf-measurement` on the board
first. Merging into `main` is the user's.

## Tell the user at the review

- #370: `parent_doors` ends at 3, not 2 (`keys` stays public, KEYMAP-5).
- #390: whether a question of a fork also rings (the `note` of ADR 0046), and the term
  "identical entities" that still have a difference.
- Perf of the top 967f0a2b: `write_save` 10 MB 0.509 → 0.775 ms (+52%, gate 1.2 ms), already
  0.533 at #370: find the PR above #370 that raised it.
- Close by hand after the merge (their PRs only `Refs` or `Part of` them, so GitHub does not
  close them): #179, #180, #181, #182, #183, #184, #185, #186, #192, #193, #202, #203, #204, #206,
  #207, #208, #223, #225, #227, #229, #226 and #259 (#370). #231 closes by #234.
- The IDs `A3R-*` (35 files) and `A6W-*` (56 files) name review findings, not requirements.
- Transcript start 1.25 → 2.12 ms at the top (no gate, as at #370).
- No issue for (plan lines): `LibraryPlain::NewFile.at` is a folder path that a test chooses;
  narrow it like `FileAct` when the plain messages change; `runtime::terminal_tests::two_notes`
  builds a state that no message makes; `query::machine` gives `&Facts` that holds `CodexTrust`
  (closing it raised `graph_cross_edges`; give it a narrower query later); `text::find_member`
  names `core::shared::find_rules` (a layering note for the crates of phase 6); `doc_tabs` failed
  once under load, traced to the machine (memory `machine-overclocked-memory-faults`);
  `docs/milestones/legacy-io-and-seam.md` is at the 1,000-word limit: split it by the Keep the
  Altitude rule in the next step that touches it; the MSG-3 leftovers (`hold::Msg::Tick(Instant)`,
  `hold::Msg::Start { at }`,
  `ViewMsg::{Follow, Key, Fit}` with `now`, `names::Msg::Check { now }`); a save of a 254- or
  255-byte name fails with a bare "File name too long" (FAIL-6).

## Watch

- **Graph numbers.** Splitting a core file raises `graph_*`; a drop only because a type name left
  the source is fake.
- **Disk.** `CARGO_INCREMENTAL=0`; `cargo clean` above about 60 GB of `target`; `/data0` was at
  91%. Never two cargo builds in `.worktrees/4` at once.
- **The stall watch.** `find` here is `bfs` (no `-newermt '-60 seconds'`; use a stamp file with
  `-newer`); `grep` is `ugrep`.
- **Word count of a spec.** `tests/governance/doc_limits.rs` counts tokens with a letter or a digit
  after the
  front matter; `wc -w` counts more.
- Never `--fix` a file of `tests/unformatted-files.txt`.
- The last commit of the work deletes this file and its folder: `main` has no handoff.
