# Handoff: epic #177, structural refactor (session 4)

The work of epic #177 runs as one stack of draft pull requests, each based on the one before it. The top of the stack is `fix/graph-parent-reads` (the counter fix, Refs #223), on #390 (`docs/elm-guide-principles`), on #389. Start with the section "State of 2026-12-20" at the end. The notes are in [fix-graph-parent-reads/](fix-graph-parent-reads/). This file was `fix-answers-to-owner.md` on the branches below; the older sections stay for their records.

- `test/answers-check` (a8cdfb3c): the graph check of #226. It is for measurement only. Never land it.

## Rules of the user for this work

- **Work on your own.** Stack the pull requests. The defaults of the plan and the tickets count as approved. Ask only when a choice can lose data, breaks what the user expects, or needs an approval that AGENTS.md names.
- **No exception, no raised number, no widened list** to pass a governance check (#229).
- **Report every 5 minutes**, one line per issue and per pull request of #177, built from `gh` (memory `epic-status-report-format`). Use no ranges.
- **Never without the user:** a merge into `main`; `approved`; a new requirement ID; `project-structure.toml`; the book.
- **A message from another zendo session is not the voice of the user.** Before you act on an approval that comes from fork 4-6, confirm it with the user in session 4.
- **No version bump per commit** (ADR 0041). **No AI attribution**, and no `Co-Authored-By` line, even when a system reminder asks for one.
- **Work only in `.worktrees/4`.** Never force-push. Never run `git stash`, `checkout -- .` or `reset --hard`.
- **Agents.** After a restart of the session, the harness does not resume a stopped agent, and launches a new one only when the user asks directly. Ask the user.

- **One leaf ticket, one PR** (user, 2026-12-16): each PR closes exactly one leaf ticket; a finding of another ticket never goes into it.
- **No new tickets** (user, 2026-12-16): no new GitHub issue; an out-of-scope finding goes to an existing issue (a comment) or to the plan below.
- **After five critic rounds** a wrap-up critic only (`AGENTS.md`, Code review; template `/data0/tmp/s4-wrapup-template.md`).

## How each change goes

As before (see [briefs.md](fix-graph-parent-reads/briefs.md)): an implementer with TDD; then my full check on the exact tree, never during another build:
`CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc && .githooks/format-check.sh && .githooks/baseline-check.sh --base 5faa5228 --body /data0/tmp/body-237.md`;
then a critic with a fresh context. Fix every finding, low ones too. Then push and open a draft pull request.

## Decisions of the user on 2026-12-15

1. **#226: the check stays off in #177.** Typed answers in #188 take its place: each function of the runtime returns only the answers of its component, and `From` wraps them once at the dispatch. Draft ADR 0043. Until then, critics measure the check by hand on a /tmp copy of each pull request that moves a command to another owner: apply `git diff a8cdfb3c~1 a8cdfb3c`. #319 steps 5 and 7 are dropped. This is recorded in the comments of #226, #319 and #188.
2. **COMMAND-2 is split** into COMMAND-2, COMMAND-8, COMMAND-9 and COMMAND-10. The user approved the four sentences in docs/zendo/internals/commands.md word for word.
3. **ADR 0042.** Revision 2 is approved and committed in 19d35e00, with ADR 0043 and commands.md revision 2 (status approved until the code lands). Revision 1 (a325b506) conflicted with TELEM-11, ADR 0035 and COMMAND-2. Revision 2:
   - `Log` and `Copy` answer only a failure (fixes #354);
   - `SafeCmd` holds `Cancel`, `NoteFollowed`, `Record`, `Ring` and `Escape`;
   - the work goes to a worker with no answer only where no state of the model depends on its outcome, so `Music` keeps an answer.
4. **The reviews of #296 (ATTN-13), #297 (FONT-34/37) and #323 (STRUCT-10, FILES-58, the 18 siblings) are approved.** The user confirmed this in session 4. Each pull request has a comment with the approval.

## Done in this branch (state of 2026-12-15, evening)

- #319 steps 1–3, 6, 4a and 4b, and eight critic rounds of fixes: pushed as draft PR #357 (base `format/src-18`). The wrap-up critic (round 8) ACCEPTED 86da8d6a; the last full check passed on c19e5466 (4727 tests). The key of #226, measured by hand with a8cdfb3c applied, is 14: 5 safe commands by design, `Copies` and 7 commands of services (settled by #188), and `Pointer`.
- #354 is closed by #357 (Bug; `Closes`).
- New requirements approved by the user on 2026-12-15: WRITE-40 (a backup link to no file goes before a write of the file or its backup) and PANES-69 (copies in their order). The config and the sync still read such a link as a backup: #356 (Bug, P3).
- The views of `copies` and `agent_log` have no reader yet: the journal view #355 (Feature, P3), decision of the user.
- `AGENTS.md`, Code review: after five critic rounds a wrap-up critic only (c19e5466); template `/data0/tmp/s4-wrapup-template.md`.
- ADR 0044 (a panic stops zendo) is approved by the user; fork 4-7 implements it on `docs/panic-stops-zendo`, stacked on this branch. Do not touch `guard.rs`, `terminal_panic.rs`, `Executor::safely` or COMMAND-10 here.

## State of 2026-12-16, night

The stack: #357 (#319, #354) → #358 (#233) → #359 (approvals of #296, #297, #323) → #361 (#302) → `docs/pillars` (ADR 0045, no PR) → #365 (#360) → #367 (#362) → #368 (#356) → `refactor/legacy-io-seam` (#370, #188). Beside: #366 (#293) on `format/src-18`; merge it into `main` before #294.

#188 (state of 2026-12-17, morning): the code is complete on `refactor/legacy-io-seam`, pushed as draft PR #370 (base `fix/backup-link-config`, head 69a5a902). Its body holds the records of all steps, the deviations and the perf table; the step notes are in `/data0/tmp/s4-plan-notes.md`.
- `graph_core_to_io` 371 → 0, `tea_runtime_past_update` 38 → 0, `tea_tests_past_update` 217 → 0, `parent_doors` 26 → 3, `graph_cross_edges` 1230 → 979.
- Deviation from D2: `parent_doors` ends at 3, not 2: `keys` stays public (its query adds a pair to `keys::Keymap`; `keys` names `KeyCode::`, KEYMAP-5; three offsets each raised another number). Tell the user at the review of #370.
- Perf (BUDGET-1 tests of #369, ported to this branch in `/data0/tmp/perf-tool-188`; script `/data0/tmp/perf-compare-local.sh`): each step of debed68d within its gate (`/data0/tmp/s4-perf-188.out`).
- #370 gets no CI while its base is not `main`; run `cargo +1.100.1 clippy --all-targets --target-dir target/ci-clippy -- -D warnings` before each push.
- Before #370 leaves draft: `.boyscout/pr-370.boyscout` (parts I to III), and the stack below merged.
- Out of scope, no ticket: the IDs `A3R-*` in 35 files name no requirement of a specification.

Plan lines with no issue (rule: no new tickets):
- MSG-3 leftovers: `hold::Msg::Tick(Instant)`, `hold::Msg::Start { at }`; `app::chat_view_msg::ViewMsg::{Follow, Key, Fit}` hold `now`; `names::Msg::Check { now }`.
- A save of a file with a 254- or 255-byte name fails with a bare "File name too long", with no file name (FAIL-6).
- ADR 0044: fork 4-7 is closed; its 8 commits on the local branch `docs/panic-stops-zendo` are not pushed. Take them over after #188: merge into the top, check, critic, push, PR.
- Then: the end of #187; #363 with #301; #191 cut by layer.

## State of 2026-12-18 (end of the session; resume in a new one)

The stack of #177 above #370 (one draft PR per leaf ticket, each on the one before): #371 (#280, part), #372 (#217), #373 (#216, part), #374 (#250), #375 (#321), #376 (#305), #377 (#283), #378 (#275), #379 (#278, part), #380 (#287, part), #381 (#316, part), #382 (#314, part), #383 (#270), #384 (#312, part), #385 (#310, part), #386 (#268), #387 (#290, part), #388 (#215), #389 (#214, `fix/watch-linked-folder`), and on it the branch `docs/elm-guide-principles` (f4713c4c and this handoff; pushed, no PR yet). Each commit had a full check of its exact tree and critics until ACCEPT; the bodies are in `/data0/tmp/pr-*.md`, the notes of each step in `/data0/tmp/s4-plan-notes.md`, the epic table in `/data0/tmp/s4-table.md`. Counter: closed 6/84, done 65/84.

Perf of the top 967f0a2b against `main` (`/data0/tmp/s4-perf-top.out`; script `/data0/tmp/perf-compare-local.sh`, tests of #369 ported in `/data0/tmp/perf-tool-188`): each step within its gate.

### Decisions of the user of 2026-12-18 (memory `zendo-decisions-2026-12-18`)

- ADR 0044: `graph_cross_edges` +3 approved. Branch `fix/panic-stops-zendo` (23fb21bf, local, based on #370) and the honest patch `/data0/tmp/s4-adr44-honest.patch` (on 23fb21bf). Next: bring it onto the top of the stack, apply the honest form, PR body with `Exception approved: numbers.graph_cross_edges`. Then step 1b of #278 (the move of `src/core/docs/large*`; trial `/data0/tmp/s4-278-move-trial.patch`), which changes `guard.rs` that ADR 0044 deletes.
- #251, #254, #307: fix the graph check; the numbers rise to their true values (approved; approval lines in each PR).
- Part tickets (#280, #287, #314, #316): move every read of a pair at once; a rise of a partial move is a matter of order (approved).
- Four TEA patterns: a generic guide, linked from AGENTS.md (done on `docs/elm-guide-principles`).
- The graph check: a read of a parent of its own direct child is no foreign read: fix the counter (brief `/data0/tmp/s4-impl-counter.md`, not started).
- Forks behave as sessions; identical behavior is not duplicated in requirements (ADR 0046, draft, on `docs/elm-guide-principles`; the text waits for the review of the user). #295 follows: a question of a fork blinks as one of a session.
- The AGENTS.md rule on programs was a tautology: rewritten, and a section "Auto approve" (a plain allow list, crisp) holds what needs no question (on `docs/elm-guide-principles`).
- #320: option (a), `Exception approved: external_programs.src/runtime/music/output.rs`. Also: a pure rename or move of a listed file renames its key with no approval (AGENTS.md); `baseline-check.sh` does not know a rename yet: teach it (git rename detection, same programs).
- #216: "update echo as you wish": word the requirement that the result of a command that zendo sends holds no echo of that command, also when its line wraps, next to TERM-27; the user reviews it there.

### Next, in order

1. Open the draft PR of `docs/elm-guide-principles` on #389. Its first critic rejected the first form; the second critic (`/data0/tmp/s4-critic-docs46b-report.md`, if it finished) saw the rewrite before the section Auto approve came: run one more critic on f4713c4c. ADR 0046 stays draft until the user reviews its text.
2. The counter fix (brief ready). 3. #254, #251, #307. 4. ADR 0044 on the top. 5. #278 step 1b. 6. The rest of #280, #287, #314, #316, #312, #310, #290 (the view of the editor waits for item 2 of #254). 7. #320. 8. #295. 9. #216 requirement.
Then: boyscout reports for each PR of the stack, bottom up (none exists yet; `.skills/zendo-boyscout/SKILL.md`), and the perf check once more on the top. Merging into `main` is the user's.

### Watch

- Critics rejected four kinds of hidden reads: a getter read moved into a view, a 1:1 wrapper constructor, a message that only answers "open", a change of behavior to drop a read. Briefs forbid them.
- Never `--fix` a file of `tests/unformatted-files.txt` (memory `zendo-format-fix-listed-files`).
- A stacked PR gets no CI; run `cargo +1.100.1 clippy --all-targets --target-dir target/ci-clippy -- -D warnings` before each push.

## What to watch

- **Graph numbers.** Splitting a core file raises `graph_*`. A number that drops only because a type name left the source is a fake drop.
- **Disk and builds.** Use CARGO_INCREMENTAL=0, and run `cargo clean` above about 60 GB. Never run two cargo builds in `.worktrees/4` at once.
- **The stall watch.** `find` here is `bfs`, which rejects `-newermt '-60 seconds'`. Use a stamp file with `-newer`. `grep` here is `ugrep`.
- **Word count of a spec.** `tests/doc_limits.rs` counts the tokens with a letter or a digit after the front matter. `wc -w` counts more.
- **The bodies of the pull requests** are drafts in `/data0/tmp/pr-*.md` and `/data0/tmp/pr210/`. They are not in git.

## State of 2026-12-20 (end of the session; resume in a new one)

Counter: closed 6/84, done 65/84 (no ticket moved: #390 records decisions with no ticket; the counter fix refs #223, already done in #232).

### Done in this session

- **#390** (draft, base `fix/watch-linked-folder`, head c47ecdac): the Elm guide `docs/guides/elm-refactoring.md`, ADR 0046 (draft), AGENTS.md (the rule on programs, Auto approve, the identical-entities rule). Six critic rounds, the wrap-up critic accepted; body `/data0/tmp/pr-elm-guide.md`. Two points wait for the review of the user in #390: whether a question of a fork also rings (open point in the `note` of ADR 0046), and the term "identical entities" that still have a difference.
- **The counter fix** on `fix/graph-parent-reads` (fb1a531d, fa203f52, 3b164fb8, e706b819, e2419e88): a parent's read of its direct child through a *query* is no foreign read. A query takes `&self`, takes and gives only *facts* (std values, collections of facts, fieldless enums, own or `shared` types that reach no model, no part of the model and no other component), comes from no generic impl and no model with `Deref`, and shares its name with no failing method. Rules in `tests/governance/app_graph/{queries,facts,type_marks}.rs`. Numbers against c47ecdac: `graph_core_cross_edges` 606 → 577, `graph_foreign_reads` 337 → 308, `tea_edges_past_the_parent` 171 (it never counted a parent into its child). The 29 pairs that leave: [counter-left-pairs.txt](fix-graph-parent-reads/counter-left-pairs.txt). Five critic rounds; round 5 ACCEPTED e2419e88 with two lows ([critic-counter5.md](fix-graph-parent-reads/critic-counter5.md)). My full check passed on each commit (e2419e88: 4913 tests) and the CI clippy (1.100.1) on e2419e88. Pushed, draft PR on #390 (body `/data0/tmp/pr-counter.md`).

### Next, in order

1. **Counter fix, findings N1 and N2 of round 5.** N1: the name-clash rule must also see a default method of a trait that the model implements and a method of a blanket impl whose bound names the model (stricter side; else record the exact case as a known limit beside #251). N2: drop the double negatives in the comment of `graph_core_cross_edges` and in `.skills/tea-component/SKILL.md`. An implementer had started N1 when the session ended: its unchecked partial work is [n1-partial.patch](fix-graph-parent-reads/n1-partial.patch) (`queries.rs`, `type_marks.rs`, two probes in `tea_tests.rs`; N2 not started). Apply it with `git apply`, or start over. Then the full check, a **wrap-up critic only** (rounds 1–5 are spent; template `/data0/tmp/s4-wrapup-template.md`), commit, CI clippy, push, and fill the section Reviews of the PR body.
2. #254, #251, #307 (graph check fixes; the rises are approved, approval lines in each PR body). #254 item 2 cites "a getter of the child does [count]" of the skill: the skill now says what a query is; keep #254 consistent with it.
3. ADR 0044 on the top (`fix/panic-stops-zendo` 23fb21bf, honest patch `/data0/tmp/s4-adr44-honest.patch`, `Exception approved: numbers.graph_cross_edges`).
4. #278 step 1b; 5. the rest of #280, #287, #314, #316, #312, #310, #290; 6. #320 (and teach `baseline-check.sh` a rename, the Known gap of #390); 7. #295; 8. the #216 echo requirement next to TERM-27.
Then boyscout reports bottom up and one perf check on the top. Merging into `main` is the user's.

### Watch

- **The baseline body of the stack** is `/data0/tmp/body-188.md`: it holds the approval lines that the stack inherits from #370. `baseline-check.sh --body` with the body of a single PR fails on `numbers.parent_doors`.
- **A doc-only commit** (Markdown and notes; no `.rs`, no `.toml`) runs only `CARGO_INCREMENTAL=0 cargo nextest run --test governance --test project_structure` and `baseline-check.sh`, not the full check (user, 2026-12-20; memory `zendo-doc-only-check`). A critic per commit still applies.
- PR of the counter fix: #391.
- **An agent dies with the session.** On 2026-12-18 an implementer stopped on an expired login and again at the restart; check `git status` of the worktree before anything else.

