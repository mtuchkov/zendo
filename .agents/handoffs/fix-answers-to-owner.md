# Handoff: epic #177, structural refactor (session 4)

The work of epic #177 runs as one stack of draft pull requests. Each pull request is based on the one before it. The top of the pushed stack is `format/src-18` (#353). Above it are local branches, none of them pushed:

- `fix/answers-to-owner` (#319, #226): this handoff. `/` in the name is replaced by `-`. The notes are in [fix-answers-to-owner/](fix-answers-to-owner/).
- `fix/quit-fresh-look` (#233): it waits to be rebased onto `fix/answers-to-owner`. It still holds the older handoff `fix-quit-fresh-look.md` in commits 5fdc18bd and e5f80a95. Skip those two commits in the rebase: this file replaces them.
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

As before (see [briefs.md](fix-answers-to-owner/briefs.md)): an implementer with TDD; then my full check on the exact tree, never during another build:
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

## State of 2026-12-17, evening

Above #370 the stack holds one draft pull request per leaf ticket, each on the one before: #371 (#280, part), #372 (#217), #373 (#216, part), #374 (#250), #375 (#321), #376 (#305), #377 (#283), #378 (#275), #379 (#278, part), #380 (#287, part), #381 (#316, part), #382 (#314, part), #383 (#270), #384 (#312, part), #385 (#310, part), #386 (#268), #387 (#290, part), #388 (#215), #389 (#214, top: `fix/watch-linked-folder`). A part pull request names its ticket with `Refs`, and the ticket stays open. Each commit had a full check of its exact tree and critics until ACCEPT; the bodies are in `/data0/tmp/pr-*.md`, the running notes in `/data0/tmp/s4-plan-notes.md`, the epic table in `/data0/tmp/s4-table.md`. Rejected first forms are kept on the local branches `keep/305-v1` and `keep/270-v1`.

Open questions for the user (asked in chat, no answer yet; defaults hold):
- ADR 0044 (branch `fix/panic-stops-zendo`, 23fb21bf, local only): the honest form raises `graph_cross_edges` 979 → 982 (patch `/data0/tmp/s4-adr44-honest.patch`). Default: it waits. The move of the module of #278 (step 1b) waits for it too: it changes `src/runtime/guard.rs`, which ADR 0044 deletes.
- The rest of the part tickets (#280, #287, #314, #316) raises a key by 1 to 3 pairs each (measured in each body); the getters `Agent::cli()` (#312) and `Agent::chat()` (#310) have about 200 sites each. Default: they wait.
- #216: no requirement states the cut of the echo of a command that zendo sends. Default: none is added.

Lessons of this round: a getter read moved into a view, a 1:1 wrapper constructor, a message that only answers "open", and a change of behavior to drop a read all hide reads from the graph; critics rejected each. Every ticket of #177 left now waits: for a decision of the user (ADR 0044; the rises of the part tickets; #295, a sentence of a requirement; #320, the renamed key of `[external_programs]`; #251, #254, #307, an honest count of the graph raises numbers), for a merge (#228 needs #223 on `main`), or for the order of the epic (#191, #301, #363 after #187). The view of the editor (#290) waits for item 2 of #254 (commented there).

## What to watch

- **Graph numbers.** Splitting a core file raises `graph_*`. A number that drops only because a type name left the source is a fake drop.
- **Disk and builds.** Use CARGO_INCREMENTAL=0, and run `cargo clean` above about 60 GB. Never run two cargo builds in `.worktrees/4` at once.
- **The stall watch.** `find` here is `bfs`, which rejects `-newermt '-60 seconds'`. Use a stamp file with `-newer`. `grep` here is `ugrep`.
- **Word count of a spec.** `tests/doc_limits.rs` counts the tokens with a letter or a digit after the front matter. `wc -w` counts more.
- **The bodies of the pull requests** are drafts in `/data0/tmp/pr-*.md` and `/data0/tmp/pr210/`. They are not in git.
