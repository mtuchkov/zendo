---
status: "draft"
date: "2026-11-30"
branch: "tea-architecture"
level: "the stages and the tasks of the work that the handoff of the branch describes"
---

# The core and the runtime for all of zendo: Implementation Plan

A task with `[x]` is done; the [handoff](tea-architecture.md) has the state and what differs from
the task as it was planned.

**Goal:** The whole TUI of zendo keeps the rules of `docs/zendo/internals` (ADR 0028, ADR 0029):
a core that does no IO, a runtime that does all of it, and `src/tea_demo` as the example of each
pattern.

**Architecture:** The move is in place, one mechanism at a time (decision of the user,
2026-11-29): messages and time, commands, subscriptions, layout with a pure view and a hit map,
components with overlays and the keymap, the document, the file writes, the frame writer. After
each stage the whole test suite passes, and a ratchet test holds the number of old patterns that
are left: it can only go down.

**Tech Stack:** Rust, ratatui 0.30, tokio, `notify` 8.2 (already a dependency of the demo), `syn`
for the source checks.

**Spec:** `docs/zendo/internals/internals.md` and its children (approved 2026-11-29), the zendo
book, `docs/milestones/tea-architecture.md`. Maps of the code before the move:
`map-state-events.md`, `map-io.md`, `map-view-input-tests.md` in the folder `tea-architecture` beside this file.

## Hand-off to the user, 2026-12-09

Done: every planned item of this branch, the short A6b (stages 1, 2, 3a, 5a, 5b and 7), and the
merge of `main` (side chats and forks ported into the core and the runtime; three rounds; the
branch ADRs of 0032 and 0033 are now 0034 and 0035). Last check: c0edda26, 0.144.6, clippy,
3263 tests and the doc tests pass; `main` has not moved since the merge, and the version is above
it. The working tree of the main checkout was set to HEAD (its old state is in
`/tmp/s0-main-wt-backup-1109.patch`).

For the user:
(1) A8R-5: the manual ctrl+click check of links with a build of this branch.
(2) A6M-1, decided by the user on 2026-12-09: the threshold stays 10 MB; the open of a note of 1
to 10 MB (about 8 ms a MB on the loop: 0.5 MB 3.7 ms, 1 MB 7.4 ms, 2 MB 14 ms, 4 MB 23.5 ms,
10 MB 80 ms) waits for stage 3b in a later branch.
(3) A6W-121 and A6W-91, decided by the user on 2026-12-09: an open note past the budget shows as
plain rows, whole and at its place (DOC-35, the smaller change); a 16 MiB reload takes 0.24 s in
place of 18.5 s.
(4) MRG-20: deferred by the user. (5) The `/tmp/zendo-*` sweep was the user. A8R-5: the user tests
the whole branch by hand before the merge.
(6) Deferred: stages 3b, 4 and 6 of A6b, with DOC-27 for the transcript, DOC-29, DOC-31 and
DOC-32 where they need those stages; 26 low findings marked "deferred" in the review reports
(copies in `.agents/handoffs/tea-architecture/review-*.md`).
(7) The last commit before the merge into `main` deletes this hand-off and its folder.

## State on 2026-12-08

Each stage and side item of this plan is done except 8.4. What is left, in this order:

1. Fix reviews of the commits that no critic has seen: `fd6885d9` (0.140.118: S81-16, S81-90,
   S75-14, S74-36) and `a61b4f9c` (0.140.119: S81-100, S81-101, S81-104).
2. The findings that a critic rejected or that are new, in `2026-12-07-tea-stage8-part1`:
   S81-74 (the reasons of `TreeScanned` and `Found`; a question to the user about TICKET-2, now in the open items),
   S81-83 (the render count also in `code::inked`, `highlight::file_pieces` and the diff),
   S81-102 (the time without news is cut after an hour with no message), S81-103 (four reasons of
   the answers with no ticket do not hold; `HashFiles` needs a ticket or the lane).
3. Set the outcomes of the findings that a critic accepted, and set each report to `completed`:
   W2R-17; S74-35; S75-12, S75-13; S76-45, S76-46, S76-50; S81-17 to S81-20, S81-60, S81-62,
   S81-63, S81-70 to S81-73, S81-75, S81-80, S81-84; S81-81 (closed by S81-100 once accepted).
4. 8.4: the review of the whole branch by a critic with a new context.
5. By the user only: the answers to the open questions (below), the push, the experiment with a
   real Claude Code (section 11 of the handoff), the squash into one commit on `main`, the version.

Open questions of the user, each with the default that holds: W2R-3 (no bound on the sum of the
texts that steps keep), S74-6, C7-1, E73-1, W20-1, C45 (four specifications stay `approved`),
C46 with S81-82 and S81-101 (a `nohup` child of a tool outlives zendo), S76-55 (the 300 ms of
"saving…" in WRITE-4), and the earlier W3 T-9, T-12, D18-7, W4.

### Answers of the user, 2026-12-08

The user answered the open questions. Each answer below replaces its default. The main session
makes the changes; a new requirement text goes to the user for review before it gets an ID.

| Item | Answer | Work |
| ---- | ------ | ---- |
| S76-55 | approved | WRITE-4 takes the proposed text: "While a write runs or waits for longer than 300 ms, or while the quit waits for writes, the status bar shall show it." |
| S74-6, C72-1 | approved | Add the proposed requirement (a quit while a text waits for the choice of a version does not quit at the first quit, names the file and the question, quits at a second quit; the exit does not wait for such a write), with a new ID in its specification. |
| S81-75, B4C-5 | remove | Remove the words "not written yet" from the acceptance tests of the specifications whose tests exist. |
| T-9 (FILES-90) | keep as is | None. |
| W4 | yes; the text needs no further review | Add the requirement that the chat transcript renders only its visible part, so the work of a frame does not grow with the length of the transcript. |
| C45 | yes | Write the four missing acceptance tests (`a_blocking_call_does_not_hold_the_executor`, `the_runtime_does_only_what_the_core_asks`, `each_event_becomes_one_message`, `a_copy_of_the_model_gives_the_same_screen`, the last by a second model built from the same messages, with no `Clone` door) and set the four specifications to `implemented`. |
| C46, S81-101 | explained (killing the program's group at the exit: no orphans, but it ends servers that a tool put out of the hang-up on purpose, and risks a reused id) | No answer after the explanation: the default holds (a `nohup` child outlives zendo). |
| B4B-1 (`index.lock`) | agreed | zendo deletes `.git/index.lock` only when zendo itself killed its git at the time limit; in every other case it only shows the lock, as NOTESREP-16 and NOTESREP-18 say. Draft the requirement text for the review of the user. |
| B4B-1 redo (the stage, a first read of every note, merge commits, the kept texts of a conflict) | accept | None. |
| S81-74 | tree and find: keep (the latest answer already wins, by their own numbers); two quick clicks on the files of two steps: the latest click shall win | Give `WasRead(Why::Step)` a ticket of a `Latest` field (TICKET-1), with a test of two quick clicks; drop the named exception. |
| B4C-10, B4C-13, B4C-21 | ok as is | None: chat fences are colored from the cache; the front matter of a chat message and the code of a recap stay plain. |
| D18-7 | either is fine | The default holds (exact at once). |
| T-12 | not answered | The default holds. |
| W2R-3 | corrected by the user (2026-12-08): the 10 MB is for the document in the main area and the chat transcript, not for step outputs | First measure (release) whether 10 MB in memory is enough for a smooth scroll, Page Up / Page Down and Home / End of the document and of the transcript; show the numbers to the user before any change. Step outputs stay as ACT-16 says (the last 1 MiB a step, no bound on the sum) unless the user asks for one. |
| C7-1 | ok | None. |
| E73-1 | use the one mechanism | Config, keymap, doctor, setup and fonts write through `zendo::atomic` (in place, lock, backup) like the notes; the command line takes the same lock folder. This also keeps a config that is a symlink. Remove the exception from the plan. |
| W20-1 | yes | Build the action "explain the lost changes" (Claude explains the changes that a choice of a version would lose); no key is bound for now; the action shows as a button in the box of the question, so that it can be used with no key. |
| Conflict of the sync | report on every attempt | Each sync interval during a conflict shows the conflict again in the status, also when the text is the same, because another message may have replaced it. |

### Work from the answers (order of 2026-12-08)

(A1) Requirement texts approved by the user: WRITE-4 with the 300 ms; the new requirement of
S74-6 with an ID in its specification; "not written yet" removed where the tests exist; the new
requirement of W4 (the chat draws only its visible part). (A2) C45: the four acceptance tests and
the four specifications `implemented`. (A3) E73-1: config, keymap, doctor, setup and fonts write
through `zendo::atomic`. (A4) The sync: `index.lock` deleted only after zendo's own git timeout
(draft text for the user), and the conflict shown at every interval. (A5) S81-74: the latest of
two clicks on the files of steps wins (a ticket). (A6) W2R-3: measure whether 10 MB in memory is enough for a smooth scroll of the document and the
transcript; numbers to the user first. (A7) W20-1: the
action "explain the lost changes" as a button in the box of the question. Each part gets a
critic review; 8.4 then closes.

(A6, decided with the user 2026-12-08 after the measurements) A6a: the read mode of a document
does the work of PgDn, Down and End in the size of the screen, not of the text (today 36 ms PgDn,
77 ms End at 10 MB; 879 ms, 1,591 ms at 200 MB; the transcript is already fast: End 67 ms at
200 MB is fine). A6b: a document, then the chat transcript, keeps in memory three windows, each
with a margin: the head (Home), the tail (End) and the place of the view; together within
10 MB; the rest stays on disk and is read by a command off the loop (a read of up to about
5 MiB fits 8 ms with a cold cache). A draft requirement goes to the user before an ID.
The user added (2026-12-08): while the user scrolls (scroll, PgDn, PgUp held or repeated), prefetch
in a streaming way: ahead of the view, as many screens as the user has scrolled so far, so the
buffers are not processed again at each move of the window; each document keeps its buffers in
a ring (circular buffer) of its own, so the buffers of one document never push out those of
another.

A6b stages (2026-12-08, defaults not yet shown to the user; each stage gets its own implementer
and critic). Today the whole text is held three times: `Note.body`, `Editor.lines` and
`Kept.src`; the transcript has no spill. (1) `Windows`: the head, tail and place windows with
margins, a line index of byte offsets built by one streaming scan at open, a ring per
document, within 10 MB in all. (2) A read of a byte range by a command off the loop with a
ticket; until it answers, the view shows what it has and a "loading" row. (3) `Kept` over
`Windows`: lines outside the windows are counted from the index; the A6a lights become sparse
checkpoints; a key never waits for the disk. (4) Streaming prefetch while the user scrolls.
(5) Writes: edits as a piece table over the file; the save takes the lock, checks that the file
did not change (WRITE-*), streams the pieces into the atomic write, else the conflict dialog
(default; the other choice, reading the whole file under the lock, holds it all in memory).
(6) The transcript: an append-only spill file of zendo with the same `Windows`. (7) Release
measurements at 10, 50, 200 and 1,000 MB: open, PgDn held, End, Home, memory held.
(A6W-41, 2026-12-09) Limit for the drafts: after a rewrite in place of a block that no window holds, the line numbers are right after at most about 2 × ceil(length / budget) scans that extend the one before (A6W-60: the spot wraps at the length at the start of its round) (each checks the next "spot" of the budget size); a file up to the budget is checked whole each time.
(A6b stage 3, default 2026-12-09, not yet shown to the user) A document larger than the budget of its windows opens in read mode from its windows; until stage 5 (writes) lands, write mode on such a document is refused with a line that says why. Stage 3 is done in parts with a critic each: 3a wires the owner into read mode (rows, loading rows, reads while scrolling, A6W-51, A6W-52); 3b makes the kept render and the geometry work over the windows with sparse checkpoints.
Draft requirements for the user (no ID): at most three windows with margins per document and
transcript, within 10 MB, the rest on disk; text not in memory is shown when its read off the
loop ends; while the user scrolls, read ahead as many screens as scrolled so far; a ring of
buffers per document; the save of a document larger than its windows writes from the file on
disk and the edits, under the lock, with the rules of the writes of user data.

(A3R-31, open choice, 2026-12-08) When the config change goes to a profile file that a second
zendo holds, the change is refused with "a second zendo holds its lock" (default); the other
choice is to apply it when the lock frees. To the user with the drafts.

(A8R-2, draft for the user, 2026-12-08) "While the transcript has the keys, the wheel shall move
the view and the cursor of the transcript together, as in read mode; a keyboard selection shall
grow with the cursor." Default: keep the behaviour of 63ab7935 until the user decides.
(A8R-2, approved by the user 2026-12-09: "оставляем так и записываем в требования": keep the behaviour of 63ab7935 and write it as a requirement of the transcript.)
(A8R-5, for the user, at the very end: the user said to do it at the hand-off) Retry ctrl+click on transcript links with a build of this branch: the
installed zendo is built from `main` and has none of the A8 fixes.

(Status reports, the user 2026-12-09) The user needs a report of the plan status every 3
minutes while the work runs: the state of each plan item one level deep, what is in work, what
waits for the user.

(A6R-41, for the user, 2026-12-09) WRITE-10 and WRITE-13 say that a save compares the hash of
the base; since 9ed51b36 the code compares the bytes of the text (stronger, no hash on the loop).
Default: keep the byte compare and change the words of WRITE-10/13 to "the text of the base" when
the user approves; until then the finding stays open.

(Decisions of the user, 2026-12-09) (1) The drafts for review are approved: the index.lock rule
(A4), the config backup message (A3R-2), the explain button (A7), and the A6b drafts (three
windows within 10 MB, reads off the loop, read ahead while scrolling, a ring per document, the
save of a large document from the file on disk and the edits under the lock). They get IDs in
their specifications. (2) WRITE-10 and WRITE-13 change "hash" to "the text of the base"
(A6R-41). (3) The save of a large document reads the whole file under the lock, applies the
edits and writes it with the rules of the writes of user data (the memory peaks during a save
only). (4) Large documents must be editable: the refusal of write mode of stage 3a is only until
stage 5 lands, and stage 5 (edits over the windows) is part of this branch before the hand-off.

(For the user, 2026-12-09) WRITE-14 and WRITE-15 and some prose of the write specs still say
"hash" of the base; the user approved the change for WRITE-10/13 only. The user approved on 2026-12-09: change them the same way.

(A6b stage 7, measured 2026-12-09 on a1db4dcc, release, notes in `.agents/handoffs/tea-architecture/a6b-stage7-measurements.md`) Large path (12 MB to 1 GB): open 9 / 31 / 104-113 / 508-519 ms at 12 / 50 / 200 / 1,000 MB; PgDn, End, Home and an edit key 0.8-1.1 ms, the longest cycle at most 1.7 ms; held RSS +6 MB at every size; save 75 ms / 0.26 s / 0.97 s / 4.4 s off the loop, peak RSS about twice the file during a save (DOC-31 allows it); CRLF costs the same. Over BUDGET-1: (A6M-1, medium, for the user) a note of 10,000,000 bytes, under the 10 MiB budget, takes the whole path: `DocumentOpened` takes 76-84 ms on the loop (about 30 ms in `fit_model.rs` `hold_document`, 44 ms in `fit.rs` `read_model`), and holds 115-178 MB RSS. Default: defer to the later branch of stages 3b and 4 (markdown over the windows), which removes the whole render of a large note; the other choice is a lower threshold for the window path, which changes the approved budget of DOC-27. (A6M-2, low, deferred) one cycle of 30.7 ms during a save of 1 GB, not seen again in 5 runs.
(Decision of the user, 2026-12-09: the short A6b) This branch finishes A6b with stage 5 (edits
and the save of large documents) and stage 7 (release measurements at 10, 50, 200 and 1,000 MB).
Stages 3b (markdown over the windows), 4 (read ahead while scrolling) and 6 (the chat transcript
over windows with a spill file) move to a later branch after the merge; their requirements
(DOC-27 for the transcript, DOC-29, DOC-31 and DOC-32 where they need those stages) stay
approved and not implemented, and the hand-off lists them.

(Decision of the user, 2026-12-09: enough review rounds) From now on: each remaining change
gets one full check and one critic; only findings of medium or high severity, and test failures
that break the full check, are fixed and reviewed again. Low findings get the outcome `skipped`
with the note "deferred: the user stopped the review rounds on 2026-12-09" and are listed in the
hand-off for a later branch.

(Decisions of the user, 2026-12-09, on APR-1 and APR-2) DOC-27: "the head, the tail and the
windows of the places viewed, in the ring of the document, together within 10 MB". The base check
before a save: "the text of the base" for documents held whole, "the length and the block sums"
for large documents (WRITE-13, DOC-31). APR-3: the user decided (2026-12-09): "do not show line numbers for large
files"; files of 10 MB and less are held whole and read again after an external write (as
today). DOC-33 (the bound) is retired; a new requirement says that the system shows no line
numbers for a document larger than the budget of its windows.

(A6W-102, 2026-12-09) Edits of a large document keep the scan they count over; a new scan of
the file while edits are unsaved makes the save a conflict, never a write.

(A6W-121, 2026-12-09: the critic measured that an open note that grows is read whole with no limit: 16 MiB took 25.8 s and 820 MB, 48 MiB 228 s and 2.4 GB; the draft below needs a limit; new default: an open note that grows past the budget moves to windows at the next safe point — at once in read mode, with a status line and the view kept at its place; in write mode after its edits are saved.) (A6W-91, for the user, 2026-12-09) Draft requirement: "An open document keeps how it is held
(whole or in windows) until it is opened again: a note that grows past the budget while open
stays a whole note, and a large file that shrinks stays in windows." Default: approve.

(A8, the user 2026-12-08) Clicks on links in the chat transcript do not work: neither a URL nor a
file that should open in a tab. Fix both, with tests that click through the hit map.

(Final phase, the user 2026-12-09: "merge main 3 rounds": the merge of `main` gets at most three rounds of check and critic.) (Final phase, the user 2026-12-08) When every change is done and every review is closed, merge
`main` into the branch (fetch first), run the full check, and hand the branch over to the user.

Drafts for the review of the user (no ID until approved):
- (A4, NOTESREP) "If the system ends its own git of the notes sync at the time limit, and the lock
  file of the index that this git left is unchanged at the next interval, then the system shall
  delete that lock file and sync. The system shall not delete a lock file of the index that any
  other process left, nor one that it cannot show to be its own (no `/proc`: the lock stays and is
  shown)."
- (A3R-2, config) "When zendo starts or `zendo doctor` runs and finds the backup `name~~` of the
  config or the keymap from a write that did not end, the system shall name the file and the
  backup and tell the user to compare them, keep the wanted text in the file, and delete the
  backup."
- (A7, W20-1) "While the question of a backup shows changes that a choice loses, the system shall
  show a button that asks the light model of the agent to explain those changes. When the user
  clicks it, the system shall send the lost changes and both versions to the light model off the
  loop and shall show its answer in the question. If the user chose a version or the versions
  changed before the answer comes, then the system shall drop the answer. If no light model is
  available, then the question shall say so and name `zendo doctor`."

## Global Constraints


- Branch `tea-architecture`; small commits, each with a patch version; one squashed commit on
  `main` at the end (decision of the user: one commit), with a version above `main` at that
  time: the plan named `0.128.0`, and `main` passed it.
- `main` stays as it is until that commit. The branch is pushed to `origin`; no pull request
  before the user asks.
- AGENTS.md: file ≤ 300 lines, function ≤ 70 lines, tests in `*_tests.rs`, tests name requirement
  IDs, TDD, user data written only through `zendo::atomic` or the writer of stage 7.
- After each task: `cargo clippy --all-targets -- -D warnings`, `cargo test --lib`, and the
  integration tests that the task touches. After each stage: `cargo test --no-fail-fast`; the
  only failures allowed are those of `main` at 50457bd (`chip_view::the_transcript_shows_chips_
  and_opens_them`; `background` and `setup::sync` fail by chance).
- The demo is not used by zendo, and zendo not by the demo (TEA-1): patterns are copied.
- What the user sees does not change, except where a requirement of the internals says so: the
  writes in place with a backup and the conflict dialog (ADR 0029), the open of a document as a
  command with the shimmer (DOC-12, DOC-13), a "loading" first frame (CORE-7).
- A stage ends with a review by a critic with a new context, and its findings get outcomes before
  the next stage starts. A large stage gets reviews of its parts too (decision of the user,
  2026-11-30: "milestone is the этап. but you should apply judgements about the size of the
  milestone"): stage 5 after S7 (`0b56fd4..870be41` and `aa04d1e`), after S8, after S9, after S11
  and after S14; each part waits for its outcomes before the next slice.
- Disk (decision of the user, 2026-12-01): check `df -h /data0` before a full build or test run,
  and run `cargo clean` before the disk is under pressure: at 85 % full or less than 150 GB
  free, not after a build fails. The `target` folder of the main checkout grows by hundreds of
  GB in a day. A critic builds in a `target` folder of its own under
  `/data0/tmp/critic-s0-*`; delete it when its review ends.
- Questions on open items go to the user through the questions feature, not only into the
  journal (decision of the user, 2026-12-01).
- The journal `tea-architecture/progress.md` gets one entry for each finished task; the handoff
  beside this plan has the state for the next agent.

## Review Focus

1. Keys typed while a command runs (a save, a tree scan, an agent turn): no key is lost and their
   order holds. Test in stage 2: `keys_keep_their_order_while_a_write_runs`.
2. An answer that comes after the user moved on (a different document, session or query): it
   does not show. Test in stage 2: `a_late_answer_of_an_old_request_does_not_show` (TICKET-1).
3. Quit while writes wait, and quit with a conflict open: nothing is lost (WRITE-7). Test in
   stage 7: `the_exit_completes_the_waiting_writes`.
4. A resize while an overlay or the float is open: the layers keep their order and no cursor is
   outside its text (LAYOUT-3, LAYOUT-6). Test in stage 4:
   `a_resize_under_an_overlay_keeps_each_cursor_visible`.
5. A PTY that prints without end: keys still change the screen within the budget (ASYNC-7,
   BUDGET-1). Test in stage 3: `keys_change_the_screen_while_a_terminal_floods`.

## Decisions made in planning

- **The driver.** `zendo::runtime::Driver` holds the model and an inline executor: it gives a
  message to `update`, does the commands at once on the calling thread, and gives their results
  back until nothing is left. `tests/common::app()` returns it; it derefs to the model, so
  `app.focus` in a test still reads, and `on_key`, `on_mouse`, `tick`, `draw` are its methods. The
  52 integration test files keep their shape. The loop of the program uses the asynchronous
  executor with the same `perform` functions.
- **The outbox.** During the move, the model has `out: Vec<Cmd>`; a handler pushes a command, and
  `update` returns the drained list. Stage 5 removes it: each component then returns its commands.
- **Names.** New code goes to `src/runtime`. `src/app` and `src/ui` keep their names until stage
  5, which regroups them by component into `src/core`. `src/tui` goes in stage 8.
- **Handles leave the model** (MODEL-2, MODEL-5): the agent handle and its channel, the PTYs, the
  find worker, the music control, the telemetry writer, the syncer, the askers move to
  `runtime::Services`; the model keeps what is known about each.
- **A terminal** is a service: its reader thread parses the PTY (ASYNC-7) and gives the core a
  snapshot of the screen as a message, at most one for each cycle; the view draws the snapshot.
- **A selection** copies text from the model where the model has the rows (reader, transcript);
  for a terminal the snapshot gives the text.
- **Tests that name internals requirements**: each acceptance test that a specification names is
  written in the stage that delivers its requirement, so that stage 8 can set `implemented`.

---

## Stage 0: the net

- [x] 0.1 Record the baseline: `cargo test --no-fail-fast` on the branch; write the failing tests
  to `progress.md`.
- [x] 0.2 `tests/core_source.rs` with `tests/core-baseline.toml`: counts, for the files of
  `src/app`, `src/ui`, `src/agent/work`, of (a) files that name an IO path outside a closed list
  (the list of `tests/tea_demo_source.rs`), (b) clock reads (`Instant::now`, `Local::now`,
  `SystemTime::now`, `elapsed()`), (c) `&mut App` or `&mut` state in a function of `src/ui`,
  (d) reads of `.frame.` in `src/app`, (e) `KeyCode::` literals except `Esc`, (f) methods of
  `impl App`. Each count must be equal to its baseline, as in `tests/traceability.rs`.
- [x] 0.3 `src/runtime/mod.rs` with `Driver { app: App }`, `Deref`/`DerefMut` to `App`, and the
  methods `on_key`, `on_paste`, `on_mouse`, `on_focus`, `on_agent`, `tick`, `draw` that call the
  app. `tests/common` (`mod.rs`, `rekey.rs`) return and take `Driver`. All tests pass with no
  other change.

## Stage 1: messages and time (MSG-1 to MSG-6, CORE-2)

- [x] 1.1 `src/app/msg.rs`: `pub enum Msg { Key(KeyEvent), Paste(String), Mouse(MouseEvent),
  Focus(bool), Agent(agent::Event), Tick, FindReady, Pulse }` and `pub struct At { instant:
  Instant, local: DateTime<Local> }`. `App::update(&mut self, msg: Msg, at: At) -> Vec<Cmd>` sets
  `self.now = at` and calls the old handlers; `Cmd` is an empty enum in `src/app/cmd.rs` with the
  outbox. Test: `each_event_goes_through_update` (MSG-2).
- [x] 1.2 The loop (`src/tui/mod.rs`) and the driver call only `update`; the old entry points
  become private. The burst of keys of one cycle goes to `update` one by one, then one draw
  (ASYNC-2, ASYNC-8).
- [x] 1.3 Time is data: each clock read of count (b) becomes `self.now`. The view gets `now` as
  an argument. Count (b) goes to 0. Test: `the_same_messages_give_the_same_screen` for a scenario
  with no IO (MSG-4): two apps, the same messages and times, equal buffers.

## Stage 2: commands (COMMAND-1 to COMMAND-6, CORE-3, CORE-6, CORE-7, ASYNC-1 to ASYNC-6, TICKET)

One task for each class of IO in `map-io.md`. In each: the handler pushes a `Cmd`, the function
`runtime::perform::<class>` does the IO and returns messages, the model keeps the answer in a
`Latest<T>` field where a later request makes the answer old (copy of
`src/tea_demo/core/latest.rs`).

- [x] 2.1 `runtime::executor` (asynchronous, `spawn_blocking`, abort handles for tickets) and the
  inline executor of the driver; `runtime::Services`. Tests with a slow fake:
  `a_key_is_handled_while_a_command_runs` (ASYNC-1),
  `keys_keep_their_order_while_a_write_runs`.
- [x] 2.2 The saved state, the config, the keymap file, the undo logs, the drafts: the model
  marks a version, the runtime writes (the 20 sites of `state.save`, `UserConfig::update`,
  `write_keys`, `Logs::save`).
- [x] 2.3 Notes and files: load, open, reload, save, new, move, delete, templates, the disk check.
- [x] 2.4 The tree scans, the structure, git (branch, `show`, `log`, `diff`), the worktree diff.
- [x] 2.5 Find: the worker becomes a service; the query number becomes a ticket.
- [x] 2.6 The agent: `Cmd::Agent(agent::Cmd)`, the start of the agent, the API askers.
- [x] 2.7 The sessions: open, write, resize, stop; the messages of Claude Code.
- [x] 2.8 The clipboard, the opener, the bell, the music, the fonts, the tips, the telemetry, the
  background processes, the board.
- [x] 2.9 The start: `init(config) -> (App, Vec<Cmd>)`; the runtime reads the config, each other
  read is a command; the first frame shows before the notes come (CORE-6, CORE-7). Test:
  `the_first_frame_does_not_wait`.
- [x] 2.10 Count (a) is 0 and the model holds no handle (MODEL-2). Tests:
  `a_late_answer_of_an_old_request_does_not_show` (TICKET-1), `a_replayed_log_gives_the_same_
  state` (MSG-4), `the_core_uses_no_io` (CORE-1, the check of 0.2 made strict).

## Stage 3: subscriptions (SUB-1 to SUB-10, ASYNC-7, VIEW-8 to VIEW-11, KEYMAP-9)

- [x] 3.1 `subscriptions(&App) -> Vec<Sub>` and `runtime::sources` (copy of the demo: start,
  keep, stop in threads of their own, a failure is a message).
- [x] 3.2 Sources in place of each item of `App::tick`: agent events, terminal snapshots, find
  results, tree results, the watch of the notes folder and of the open file, the board journal,
  the process scanner, the syncer, the version check.
- [x] 3.3 Timers as commands (`Cmd::Wait`) with a message at their end: autosave, the flash, the
  drafts, the holds, the quit prompt, the recaps, the names.
- [x] 3.4 Animations: the model keeps the start time, the view tells the time of the next frame,
  the runtime draws with no message (VIEW-8 to VIEW-10).
- [x] 3.5 `tick` and the 100 ms interval are gone. Tests:
  `nothing_runs_while_nothing_changes` (SUB-3), `keys_change_the_screen_while_a_terminal_floods`.
  The 250 ms poll of the services (`POLL` in `src/tui/mod.rs`) is left: task 8.5 (S3-2 of the
  stage 3 review).

## Stage 4: layout, the pure view, the hit map (LAYOUT, MOUSE, VIEW-1 to VIEW-7, VIEW-12)

- [x] 4.1 `Msg::Resize`; `layout(&App) -> Layout` gives each rectangle that `src/ui` calculates
  today, with the layers of the overlays.
- [x] 4.2 Each correction of the draw (the 15 rows of `map-view-input-tests.md`, section 2) moves
  to the end of `update` (LAYOUT-3). The IO of the draw (section 2, last list) is gone since
  stage 2.
- [x] 4.3 `view(&App, &Layout, &Cache, now) -> Ui<Msg>` with `Ui` and `Hit` copied from the demo;
  each button and row gives its message. `Frame` and count (d) are gone; count (c) is 0.
- [x] 4.4 The cache of the view for markdown, the highlight and the diff, filled by commands
  (VIEW-4 to VIEW-7, ASYNC-4).
  State 2026-12-08: Done through 6.4 (the caches of markdown, the highlight and the diff; VIEW-4 render counter, 0.140.116).
- [x] 4.5 Tests: `the_view_changes_no_state` (VIEW-1), `a_click_gives_the_message_of_the_
  element_on_top` (MOUSE-1), `a_resize_under_an_overlay_keeps_each_cursor_visible`. The first two
  have the names of the specifications: `the_view_does_not_change_the_model` (`tests/view.rs`)
  and the MOUSE-1 test of `src/runtime/pointer_tests.rs`.

## Stage 5: components, panels, overlays, the keymap (COMP, ACTIVE, OVERLAY, KEYMAP)

Planned 2026-11-30 from the code at `0b56fd4`. Decisions of the user, 2026-11-30:

- The editing keys (arrows, backspace, delete, enter, the page keys in the text panels) and the
  keys of the dialogs (y, n, enter, space) become actions with default keys in the keymap
  (KEYMAP-5 with no new exception).
- KEYMAP-3 changes: "keymap-3 is not realistic: alphabetic keys cannot work in every mode
  without modifier. it has to be changed." Revision 2 of `keymap.md` (approved 2026-11-30): a
  global action with `ctrl` or `alt` works in each panel, mode and overlay; one on a printable
  symbol alone works where the active panel does not take the symbol (a text panel and an overlay
  that waits for an answer take it). This changes what the user sees in S7 and S8: `ctrl-q`,
  `alt-m` and the other global keys with a modifier work over the questions, the tips and the key
  float.
- The theme picker is a side panel, not an overlay: "one side panel is shown at a time, if the
  screen is not ultrawide. ultrawide mode (new undefined category atm) needs a new subspec."
  `docs/zendo/panes/side-panels.md` (SIDE-1 to SIDE-11, approved 2026-11-30, revision 4) is that
  specification: the width of the terminal window gives the class of the screen (narrow under 120
  columns, ultrawide from 180, standard between); a narrow screen shows the side panel that opened
  last, a standard one the last of each side, an ultrawide one all, with the file tree and the chat
  next to the note; the widths of the user can only lower the number; the chat and a terminal
  share one side panel. It retires the layout presets and the hiding of panes (PANES-1, PANES-2,
  PANES-4 to PANES-9, PANES-21). Slice S14 builds it; this changes what the user sees (a minor
  version): `w` and the wide/standard choice go.

The component tree: the root holds the one active panel, the overlay stack, the pointer, the
screen size, the keymap and the build of the saved state. Two groups bring the root down from
about 22 children to about 10 (COMP-8, COMP-10): `docs` (library, tree, editor, delta; one write
for each path) and `agent` (link, threads, chat, terms, jobs, background, attention, board; the
five sessions). Leaves of the root: status, music, tips, rekey, theme, help, version. Overlays:
Help, Find, Float(Editor), Hold, Session(n), MusicQuestion, Tips, KeyFloat, ChipView,
ExternalQuestion, FilePrompt, WorktreeConfirm, BackgroundQuit. `mode` and `back` dissolve:
Read and Write go into the editor, Help and Find become overlays, `back` is a pop of the stack.

Slices, each one or a few commits with the suite green:

- [x] S1 `git mv` of `src/app`, `src/ui`, `src/agent/work` into `src/core`, behind the aliases
  `crate::app`, `crate::ui`, `crate::agent::work`; the source checks scan `src/core`.
- [x] S2 The time is a parameter of the view; `App::draw` writes nothing into the model (S4-4).
- [x] S3 Typed actions: `keys::Act` (one enum for each pane), `Keymap::resolve(panel, mode, key)
  -> Input { Act, Text(char) }`; the TOML names stay. Tests `a_changed_key_changes_no_component`,
  `a_printable_global_key_needs_ctrl_or_alt_where_text_goes`.
- [x] S4 (S4a done: the stack; S4b folded into S9; S4c done: the layers) The overlay stack, with Tips, MusicQuestion and KeyFloat as the first components; layers
  in the layout, hits with their layer, a backdrop target (MOUSE-5). Tests
  `the_top_overlay_gets_the_keys_and_is_drawn_on_top`, `a_closed_overlay_gives_the_keys_back`.
- [x] S5 Help and Find become overlays; `Mode` keeps Read and Write; `back` and `find.back` go.
  The theme picker stays a side panel.
- [x] S6 The float as a second editor. 6a done: the float has a draft and a view of its own in
  the writer. 6b done: the document of the active editor (`writer.path()` in a float), a save of the
  float leaves the open document of the screen behind as it is, and the open document, its as-is
  mark and the pinned thread leave the swap (the sites are in
  `tea-architecture/float-swap-audit.md`). 6c done: `Overlay::Float` in the stack. The mode and the
  focus leave the swap in S7, where the float is a panel; then `Behind`, `Float::swap`, the swap
  in `fit` and `draw` and `float.rect` go, and `draw` takes `&self`.
- [x] S7 The other overlays and one active panel. 7a done: the chip window, the popup of a
  worktree and the question of a file action are in the stack. 7b done: the mode is a part of the
  editor (`Writer::mode`, ACTIVE-2), test `the_mode_belongs_to_its_panel`. 7c done: the float
  swaps nothing (`Behind`, `Float::swap` gone). 7e done: `Panel` (a pane or the top
  overlay); `key_to_view` and the gates of `key_in` and `mouse_in` go: the active panel takes the
  key, else the global keymap. Test `a_key_goes_to_the_active_panel_or_to_the_global_keymap`.
  7d moves to 6.1: the view of the note pane takes its editor as a parameter (the pane or the
  float), so `App::draw` stops taking the float out of the writer and takes `&self`, and
  `float.rect` leaves the model (the layout gives it).
- [x] S8 Each key handler takes `Act`; the string shim goes; `key_literals` 0. Test
  `a_global_action_works_everywhere` (after the revision of KEYMAP-3).
- [x] S9 The leaf components: status, version, help, theme, music, attention, background, board
  (done but the board, which goes to S10 with the agent group it delivers to; tips done too).
  The pattern (music, done): a module in `src/core/<name>.rs` with `Msg`, `Out` and
  `update(&mut model, Msg) -> Vec<Out>` on the model of the part, and a test of the component
  alone (COMP-4); the app has one method `<name>_msg` that gives it a message and does its
  out-messages (COMP-3, COMP-5); keys and clicks become messages in the parent (KEYMAP-1); the
  driver step of the tests is that method. Each component lowers `app_methods`.
- [x] S10 The agent group: link, terms, threads, chat, jobs, the board, then the `agent` parent.
  Done (2026-12-02, up to 5810431): `src/core/agent.rs` holds `link`, `threads`, `view`, `cli`,
  `chat`, `board`, `hold`, `names`, `titles`, `jobs`; `Agent::update` wraps their messages and keeps
  their links (COMP-5, COMP-7, COMP-8); `App::agent_msg` does the rest. Moved to S11: the direct
  edits of the chat inputs (`composer_mut()`), which share the editor with the note pane.
- [x] S11 The docs group: library, tree, find, delta, the editor (also the chat inputs), writes and logs, then the `docs`
  Done (2026-12-02, up to b8cb34e): `src/core/docs.rs` holds `files`, `writer`, `writes`, `logs`,
  `work`; `Docs::update` wraps `Files`, `Tree`, `Find`, `Editor`, `Reader`, `Work`, `Writes`,
  `Logs` and links the loads to the writes; `apply` is gone (`docs_msg`, `files_said`); the chat
  inputs take `ComposerMsg`. Both acceptance tests exist. Moved to S12: the one-line fields
  (`field_key`/`field_action` write the `Field` of find, the tree filter and the file question).
  parent; `Effect` and `apply` become `Out` and links. Tests `a_component_runs_alone`,
  `the_parent_routes_an_out_message`.
- [x] S12 (order of the work, 2026-12-02): (1) each file of `src/core/app` and `src/core/work` turns
  its `impl App` methods into free functions `fn name(app: &mut App, ..)` (or `&App`), one file a
  commit, the callers and the tests with it (the tests call them through the driver, which derefs
  to the app until step 3); `app_methods` goes down with each file. (2) The root step returns its
  commands: `App.out` and `take_out` go, each free function that asks the runtime returns or
  pushes into the `Vec<Cmd>` of the step; the link and the terminals return their commands too.
  (3) The driver drops `DerefMut`: the tests change the model only through messages and the
  steps of `settled!`; then the `pub` mutators of the children go. (4) `App::default()` and
  `impl Default for At` go: the unit tests build the app with `App::new` and a test config.
  (5) `component_neighbors` to 0 (the models move to their components) and
  `only_update_changes_the_model`.
  State 2026-12-08: Done: `app_methods` = 0 (`tests/core-baseline.toml`).
- [x] S12 The root as free functions; `App.out`, `take_out`, `App::default()` and
  `impl Default for At` go; `Driver` drops `DerefMut`; `app_methods` 0. Tests
  `a_component_names_no_neighbor`, `only_update_changes_the_model`.
  State 2026-12-08: Done: `take_out`, `App::default()`, `impl Default for At` and the `DerefMut` of `Driver` are gone; `app_methods` = 0.
- [x] S14 The side panels (SIDE-1 to SIDE-11), after S9 (the theme becomes a leaf component) and
  before S13: the model keeps the open side panels in the order of their opening; `layout` takes
  the class of the screen from the width and picks the shown panels (SIDE-2 to SIDE-5, SIDE-10,
  SIDE-11); the theme picker leaves `Mode` and becomes a side panel on the right (`Body::Theme`
  goes); `hide_to_fit`, `state.wide()`, the layout key `w` and its keymap action go, with the tests
  of PANES-1, PANES-2, PANES-21 (`panes_hide_from_the_right_then_the_left_by_turns`,
  `the_pane_in_focus_stays`, `the_delta_closes_the_tree_when_it_does_not_fit`). Tests: the four
  acceptance tests of `side-panels.md`, and one for SIDE-10 and SIDE-11. Then `side-panels.md`
  gets `implemented`.
- [x] W1 (done; the journal, 2026-12-01/02) The worktree changed view tells the kinds of change (the user, 2026-12-01: "in this
  branch", the plan decides when: after S12, before S13, so that the stage review covers it).
  New, changed, deleted and moved files look different (today new and changed look the same,
  FILES-27, FILES-35). A moved or renamed file: its deleted row names the new place, with a
  clickable icon that opens the new place. The pairs come from git (`--name-status` with rename
  detection, also for staged moves) and from the moves that zendo made itself; a move in the OS
  that neither git nor zendo saw may stay two rows. First the requirement text in
  `docs/zendo/files/files-worktree.md` for the review of the user (new IDs only after it), then
  TDD.
- [x] W2 The text that a step read, when its line is gone (the user, 2026-12-01: "add to plan,
  idk where"; it goes after 6.1, before stage 7, so that the review of stage 6 covers it). The
  user approved these texts on 2026-12-01; they go into the specs with the work:
  - ACT-16 (planned as ACT-14, but ACT-14 and ACT-15 are taken in `checklist.md`; the id is the
    next free one, the text is the approved one) (`docs/zendo/activity.md`, Ubiquitous): "The system shall keep the whole output of each
    step, up to 1 MB; of a longer output, it shall keep the last 1 MB." Today `KEEP` in
    `src/agent/tool_events.rs` keeps the last 200 lines, with no requirement behind it, so an
    open Read of a long file shows lines from its middle, not its start.
  - INTER-15 (`docs/zendo/interactivity.md`, Unwanted), new text: "If the line of a step is past
    the end of its file, then the system shall open the file at its last line, say once "the
    file has no line N anymore: ¯\_(ツ)_/¯", and, where the step kept its output, show that
    output in the chip window (CLAUDE-49 to CLAUDE-51)." The message is in the code already
    (`place_when_open`); the window opens at once over the file; without an output (the agent
    sent none, or a restart) no window opens.
  - Watch: `activity.md` has about 30 words of room under the limit of 1,000; the chip window
    today shows the text of a chip of the chat input, so it needs a text that is no chip.
  TDD: an output of 500 lines is kept whole and one over 1 MB keeps its last 1 MB; a click on a
  step past the end opens the window with its output; a step at a line of the file opens none.
  Done 2026-12-04 (under review): `KEEP` is 1 MiB of whole lines plus the cut end of the line
  before them; `Why::Step` and `Place::Step` carry a `StepOutput`; `window::Msg::Show` puts a text
  that is no chip into the chip window with a new ticket. Defaults (W2-1..3): (W2-1) 1 MB is
  1 MiB; (W2-2) the paragraph "Open a step" of interactivity.md names INTER-2 in place of its
  list, to stay within 1,000 words; (W2-3) the label of the window is the chat mark and the
  title of the step (its file name when it has none).
  Review (2026-12-04-tea-w2.md): W2-1..3 accepted; W2R-1 (medium: the chip window wraps 1 MiB
  every frame, 25-54 ms) and W2R-2, 5, 6, 7 to fix. Open questions with defaults: (W2R-3) no
  bound on the total of kept outputs in a long session; default: none until the user decides;
  (W2R-4) `a` on a step puts the result into the question as a chip; default: the chip keeps the
  last 200 lines as before W2, the window shows the whole kept output.
  State 2026-12-08: Done: 0.140.40; review `2026-12-04-tea-w2` (W2R-3 waits for the user).
- [x] S13a The test setup past `update` (`Driver::arrange`, 126 lines; the user, 2026-12-01: "keep
  shrinking", with a plan). (1) The program and the settings that a real start reads (the
  Claude Code program, the shell, the config paths, the keymap, sound and music, offline, the
  notes off, the font folders, the light model of the key hints, the measurements; about 60
  lines) go through the config of the test, as a real start reads them. (2) What a run remembers
  (sessions, widths, recent files, the tree, recaps; about 25 lines) goes into the saved state
  file before the start. Both in S13. (3) The times of things in progress (a turn that runs, a
  blink, a flash; about 20 lines) become real messages at chosen times, with 8.5. (4) The outside
  world and screens in between (git branch, worktree, the terminal shown, the music question;
  about 20 lines) come from real repositories of the test and keys, in stage 8. `test_arrange`
  is 0 at 8.4, or each line left names its reason for the user.
  State 2026-12-08: Done: steps 1 to 4 (0.140.108, 0.140.110); `test_arrange` 126 -> 2, the two left are named (FUSE, the unfilled tree).
- [x] S13b (done 2026-12-03 at 2a3972f8, reviews `tea-s13b-part1` and `-part2` completed; left by name: the 25 public fields of `App` (a question of the user), the 7 changers of the row cache (W5), the test setup doors (S13a step 3); moved up by the user, 2026-12-03: right after R2, before 6.4, with the rest of
  `model_changers`, 5 today; `parent_doors` is 16) The root opens doors into the parents: the fields of `App` that are not private
  (`app.agent`, `app.docs` and the others) let a root function change a child past its message.
  `parent_doors` (tests/core_update.rs) counts the doors of the parents, not those of `App`; add
  `App` to it, and lower both with messages (the review of part 14, P14-4).
- [x] S13 (the aliases are gone: 745268c, 2026-12-01; left: the review of the stage, which R2
  does) The aliases go (`zendo::app::` becomes `zendo::core::app::` in the tests); the critic
  review of the stage.
  State 2026-12-08: Done: R2, the review of the whole branch of 2026-12-03, closed at 44ae58ee.

The tests keep `Driver`: an old method becomes a step of `Driver` that sends the message of the
action (the `settled!` table of `driver_steps.rs`); a field that moves gets a read accessor with
its old name; a direct write becomes a message (`a.focus = X` becomes `a.focus_on(X)`).

- [x] W3 The scroll of the file tree (the user, 2026-12-02: "make sure tree view can scroll thru
  all expanded items"). The wheel scrolls the rows alone and the selection stays on its row
  (FILES-88, FILES-89); a key of the tree or of the filter, an open document, a view switch shows
  it again, and a key that acts on it (open, preview, to the chat) first only shows it: the user,
  2026-12-02, "first show the line" (FILES-90). Commits 77449d7d, bd2d75c3, 703f972b and the one
  of FILES-90; reviewed as `2026-12-02-tea-tree-scroll`.
  Open questions for the user (the review, T-9 and T-12; defaults hold until the user answers):
  (1) FILES-90 holds two checks under one ID (what shows the selection again; which keys only
  show it): split it into two requirements in EARS form? Default: as it is. (2) `-`, `+` and `h`
  (fold, unfold, close the folder) act on a hidden selection at once, so `-` on a hidden `docs`
  folds the whole tree: should they first only show the row, like open? Default: they act at
  once.

- [x] W4 The transcript of the chat draws only the visible part (the user, 2026-12-02: "it seems
  this chat is huge so this zendo becomes not responsive at all. probably transcript needs
  similar improvements as document read mode. add to current plan"). Priority: next after 6.3
  (before 6.4). The same pattern as 6.3e for the document: the transcript keeps its items with
  rendered rows per item (keyed by the content of the item, the width and the theme), prefix
  sums of the rows of the items, and a lookup of the items of a row window; the chat pane draws
  only the window (the screen plus a margin) from them; an event of the agent (a streamed chunk,
  a tool call, a step) changes only its item and the sums from it; nothing per event, per key or
  per draw walks all items or hashes the whole transcript; the cache of styled items keeps
  earlier items within a limit of memory. Parts: (W4a) a survey: src/core/transcript*.rs,
  src/core/thread.rs, src/core/ui/chat*.rs, src/core/ui/thread.rs, src/core/ui/steps.rs, the
  memo of the rows of the chat, how a streamed delta re-renders, the search and the selection
  in the transcript, the "step at cursor" lookups, the fold of steps (INTER-*), the scroll and
  the pin (`ViewMsg::Pin`/`Unpin`/`ToEnd`); then a measurement with a transcript of the size of
  a long session (thousands of items, several MB: a probe can build one; the user's own session
  at /home/mtuchkov/.claude/projects/-data0-src-zendo/*.jsonl is about that size); (W4b) a design
  in parts with a review each; (W4c...) the parts. A requirement that the transcript renders only
  the visible part may be missing: propose its text in the plan as an open question, with the
  default to go on (the user said to follow the plan without interruptions).
  Survey (W4a, 2026-12-02): the model changes one item per streamed chunk, but every draw and
  every fit runs `panel_lines` (src/core/ui/thread.rs), which walks all items, stamps the whole text
  of each message (memo keys "user-message"/"agent-message"), clones each memoised item into one
  `Vec<Line>`, and rebuilds tool, blocked, error and question items with no memo; the memo holds
  ~512 KB or ~4096 entries over two generations, so a long transcript thrashes and re-renders its
  markdown on each walk. `fit_panes`, `Freeze::view`/`peek` clone all rows and turn them into
  `String`s; selection, `under`, `marked`, `table`, `text`, `to_last_text`, `step_at` work on all
  rows; one key in the chat input costs up to three full walks. The model walks all items on a
  tool call (the id lookup), at the end of a turn, in `asking()`, in `background` and `names`;
  `session(resumed)` and `replay` insert at the front. At the open of a chat the agent replays the
  whole history as text chunks, and each batch of 256 draws the whole transcript. BUDGET-1 (8 ms
  per cycle) covers the transcript; no requirement names its visible part (DOC-9/10/25 do it for
  the document). Default: the work goes on under BUDGET-1, VIEW-4, VIEW-6 and PANES-51..58; a
  requirement in the style of DOC-10/DOC-25 for the transcript is an open question for the user.
  Design (W4b), in parts, each with a review:
  (W4.0) A probe and counters: a transcript of 5,000 items and 5 MB (agent markdown, user text,
  tool steps, questions); measure a streamed chunk, a key in the chat input, a page up, the open
  with a replay; counters of items rendered and bytes hashed per draw.
  (W4.1) Rows per item: each item has a version (raised by its change); the view keeps, per
  thread (keyed by the app identity and the thread key), the styled rows of each item keyed by
  (item index, item version, width, theme) and prefix sums of the rows; a change re-renders its
  item and updates the sums from it; no stamp of a whole message on a draw; the cache keeps the
  items of the thread within a limit of memory (DOC-26 style).
  (W4.2) The chat pane draws the window (the screen and a margin) from the sums by a binary
  search; the blocks, the chips and the step targets of the window only; the scroll from the end
  and the pin need only the total.
  (W4.3) Selection, the cursor of the transcript, `marked`, `table`, `text`, `to_last_text`,
  `step_at`, `Freeze` (no clone of all rows: an `Rc` of the item rows and the sums) work on the
  window and the sums.
  (W4.4) The model: a map from the tool id to its item, the index of the open tools and of the
  open question, counts for `background` and `names`, no insert at the front (an offset), so an
  event costs in its item.
  (W4.5) The open with a replay: the chunks of a replay join one item each; with (W4.2) a draw
  during the replay costs the window. Also: the first draw and the first visit to a width count
  and style every item (about 390-555 ms on 5,000 items, W42-2); a count that differs from the
  render is padded or cut in release (W42-1 fallback); the copy of each item for a render again is
  bounded by items, not bytes.
  Answered by the user, 2026-12-03 ("change view - 6"): VIEW-6 now allows a number that the
  model raises with each change of the input (view.md); C1 of R1 answered too ("clear update is
  ok"); the critic clones are deleted by the user (C3, C8). The question was:
  Open question for the user (review W4 part 1, W41-5; the default holds until the user
  answers): VIEW-6 says that the view keeps each result under the hash of its input, but the rows
  of an item are keyed by a stamp that the model raises on each change of the item, so no text is
  hashed on a draw. Change the text of VIEW-6 to allow a key that the model raises with each
  change of its input, or record it as a decision? Default: the stamp key stays, and VIEW-6 is
  unchanged until the user answers.
  State 2026-12-08: Done: W4.0 to W4.5, reviewed (parts w4-1 to w4-4, R2).

- [x] R1 Review milestone (closed 2026-12-03 at 617f14c8: the reports of part 21, part 22,
  W4 part 1, part 2 and part 3 are completed; the concerns below stay for the user)
  R1 Review milestone (the user, 2026-12-03: "include into the plan a review milestone
  starting now. it should work on findings until closure. work autonomously. if any concerns
  arise - record them"). Starts now, before W4.5 and 6.4: no new feature work until it is closed.
  Scope: every review of the branch that is not `completed`, and every commit with no review.
  (R1.1, done: e1a6fa99 accepted, part 22 completed) D22-1 (part 22, rejected at 8b79cfc9: page up in write mode after a jump): fix, critic.
  (R1.2) W42-7, W42-8, W42-9 (W4 part 2, found in the fix review of 58203574): fix, critic.
  (R1.3) W4.4 (a81aeb57): review `2026-12-03-tea-w4-part3` (W44-*), then its fixes.
  (R1.4) Each fix commit goes back to a critic with a new context; a rejected fix or a new
  finding goes back to the implementer; repeat until every finding has an outcome that a critic
  accepted (`fixed`, `skipped` with the reason, or `no change needed`).
  (R1.5) Closure: the reports of part 22, W4 part 2 and W4 part 3 are `completed` and copied to
  `tea-architecture/review-*.md`; the journal has an entry; the checks of the handoff, section
  4, pass on the last commit.
  Concerns (recorded as they arise; none stops the work):
  - C1 (2026-12-03) W4.4 changed what the names see after `/clear`: a resumed line or a replay
    chunk that goes in front of the first item is no longer part of the conversation for names.
    The implementer took it as a side effect; the critic of R1.3 checks whether the user can see
    it. Default: as committed, until the critic or the user says otherwise.
  - C2 (2026-12-03) The message of 58203574 says "27 KB instead of 7.3 MB" for the rows of the
    drawn thread; the critic found that it compares two states of the fix, and the real bound is
    about 16,384 spare rows (7.3 MB) in total. The squash message must not repeat the number.
  - C3 (2026-12-03) The old critic clones `/data0/tmp/critic-s0-63d` and `-w41` are not deleted:
    the permission check refused the delete. The user deletes them, with the clones of this
    milestone at its end. `/data0` is at 77%.
  - C4 (2026-12-03) The agents stopped on 2026-12-03 at the usage limit with work in the tree
    (`fit_model.rs`, `tests/page_moves.rs`, a probe file `tests/zz_critic_probes.rs`); they are
    resumed with their context.
  - C1, answer of the critic (W44-1): yes, the user can see another name. After `/clear` with an
    empty thread the replay chunks of the new session go in front and are left out, and the name
    is asked later; with an item before, they stay in: the rule is not consistent. Default taken:
    the replayed messages of the new session count for the name in both cases, as before W4.4;
    the correction that a message from before `/clear` is not in the name prompt stays.
  - C5 (2026-12-03) After the second fix of D22-1 five probes of the fix critic
    (`probe_write_g_i_moves`, `probe_write_step_up_moves`, `probe_write_g_type_then_up`,
    `probe_write_g_up_vs_whole`, `probe_read_page_up_after_g`) fail with the same numbers as
    before the fix, and 2 of 41 page-up screens after `G` still differ (taken as the older `G`
    difference on a wrapped last line, not confirmed). The critic of the fix says for each
    whether it is a defect of the branch, an older difference, or a probe that expects too much.
    Answer of the critic (e1a6fa99 accepted): none is a defect of the branch; all five give the
    same numbers at 4b984960~1. Three expect too much (write mode shows the source of the cursor
    line, so a table changes other rows). Three show an older difference, not fixed and with no
    known cause: `G` right after an open lands one line or row away from `G` after paging down
    to the end (line 2,480 against 2,481 in write mode). Left for the user to rank; candidate
    for 6.4.
  - C6 (2026-12-03) W44-2: `running_step` walks the turn on each draw while busy (2,001 items in
    a turn of 2,000); the walk is older than W4.4. Taken into the fix of R1.3.
  - C7 (2026-12-03) The fix of W42-7 keeps the rows of the last reads over the limit, so the rows
    of a width that was left are dropped one cycle later: the first key after a width comes back
    costs about 10 ms once (0.5 ms before the fix; BUDGET-1 is 8 ms), then 0.4 ms. No item is
    rendered. The critic of the fix measures it; candidate for W4.5 with the first visit of a
    width (380 ms).
    Measured by the critic of 2d7eff36: 9.5-10.1 ms once (0.45 ms before); it is the late drop
    of about 19,000 rows of the old width, and lands on the first key after the new width if one
    comes (12.4 ms). The bound of memory is the limit plus the rows of the items of the last
    three reads (was one): at most 62,221 rows when each window holds an item of 20,000 rows
    (20,608 before). Accepted by the critic as is; left for W4.5.
  - C8 (2026-12-03) `/data0` is at 82% (172 GB free) with seven critic clones; a `cargo clean`
    of the main checkout comes at 85% or under 150 GB (the user allowed it).

- W4.5 done on 2026-12-03 (under review; W4 closes with its review). Concerns of W4.5 for the
  critic and the user:
  - C9 The counts of the rows arrive in parts, 16 KB of items a cycle from the end up: an
    ordinary key costs 2.5-3.6 ms while the counting goes on (0.4 ms before), about 170 cycles
    on 5,000 items.
  - C10 The counts arrive only with cycles: no wake asks for one (SUB-3), so an idle chat keeps
    the guesses of its rows, and the scroll bar and the row numbers are estimates until then.
  - C11 A change of behavior: a scrolled view follows its top item when rows change above it;
    before, it kept its row number. A change of the width or the thread keeps the old behavior.
    Default: as committed; the user may ask for the old one.
  - C12 The first draw and a new width still make one part per item (6.0 and 4.8 ms on 5,000
    items): under 8 ms here, over it on a larger transcript.
  - C13 The pad or cut of rows stays in `Shown::window` for a read that no settle preceded.
  - C14 Open question for the user: a requirement for the transcript in the style of DOC-25
    ("the transcript renders only its visible part, with counts that arrive in parts") is
    missing; the work stands under BUDGET-1 and VIEW-6 until the user gives a text or approves
    one. Default: no new requirement.
  - C15 (2026-12-03, R2) The fix of R2B-1/R2B-2 keeps the `Rc` of the row sums shared between
    the model and the cache of the view and makes the draw "quiet" while the model holds the
    rows; the draw after an agent event still counts in the cache, after the model released its
    rows. The rule "the draw changes nothing that `update` reads" rests on a flag, not on the
    types. The replay's worst batch measured 8.3-19.2 ms at load 74-92 (5.4 ms before, at load
    35), and the counts need 344 cycles (170): to measure again on a quiet machine.
    The critic accepted the fix (R2B-1, R2B-2) and names what no test covers: the fix rests on
    the rule "the items of a thread change only with a fit after them or `release_rows` before
    them", and `release_rows` does nothing while the transcript has the keys and is not frozen;
    if that state can hold with the focus outside the chat, a quiet draw shows no stream until
    the next fit (not produced, not disproved); the two guards have no failing test; a drag, a
    selection and a second chat pane were read, not probed. To the fix round of R2B-3..8.
  - C16 (2026-12-03, R2) `a_quote_with_a_long_url_renders_its_starts_near_the_read_time` failed
    once in ten runs of a critic under load: a test with a limit of time.
    Two more failed once under load in the fix review of 788a1f83:
    `many_open_lists_with_quotes_read_and_write_fast` and
    `worktree::a_session_opens_its_last_document_again`. Tests with a limit of wall time are
    not stable on a loaded machine: to the fix round of R2 (count work, not time).
  - C17 (2026-12-03) Session 1 relayed a task of the user: merge `main` (c3caf61c, 0.136.1,
    PR #64: `/model`, `/effort`, `/models` in `src/agent/settings.rs`, the mock agent, changes of
    `tests/acp_mock.rs` and `tests/chat_flows.rs`) into the branch. Accepted; it is done when the
    implementer of R2A leaves the checkout and its work is committed, not into a dirty tree. The
    merged code of `main` then needs a look in R2 (the chat settings against the core rules).
    Done: 06591813 (0.139.307); one test of `main` reads the composer through `core::app::info`.
  - C18 (2026-12-03, R2) The review of the runtime, the text model and the tests
    (`2026-12-03-tea-r2-runtime`, R2C-1..17) found defects that belong to stages not yet done.
    Triage, default until the user says otherwise. Fix now, in R2: R2C-1 (a document opened
    while its pane is hidden renders whole in `update`, 1.45 s), R2C-2 (the find preview renders
    the whole file in the draw, 2.1 s), R2C-4 (a panic in a command gives no message; a panic in
    the ordered lane loses every later write, silently), R2C-5 (the real TUI has no panic hook of
    its own, FAIL-8), R2C-8 in part (tests for the wakes of `next_wake`), R2C-12, R2C-13,
    R2C-14, R2C-15 (`#[serial]` has no effect under nextest; two tests failed in a full run),
    R2C-17 (dead branches, stale comments). Skipped to a stage, with the finding named in its
    entry: R2C-3 (the UI loop writes to the PTY; a paste of 480 KB into a busy shell hangs zendo;
    older than the branch) and R2C-6, R2C-7 (one lane for writes, clipboard, board and fonts;
    threads with no bound) to stage 7 with the writer; R2C-8 rest (`tui::run` has no test) to
    8.1; R2C-10, R2C-11 (the diff of the delta in the view; the open of a code file highlights
    the whole file, 25 s on 100,000 lines) to 6.4 with 4.4; R2C-16 (TICKET-6/7/8/10, SUB-6,
    WRITE-2 are in no stage of the plan) to stages 7 and 8, to be placed. R2C-9: test folders
    are named by PID and not removed, 126,366 `zendo-*` folders in `/tmp`; the user deferred the
    move of tests off system folders earlier ("skip it"); the cleanup of what exists is the
    user's (the delete is refused to the agent); default: tests remove their folder at the end,
    in R2.
  - C19 (2026-12-03, R2) Open questions for the user from the fixes of R2A-1..9 (defaults hold):
    (1) SIDE-10: a lone side panel whose width leaves the note under 50 columns now shows, and
    the note takes what is left (chat 40 + note 40 in 80 columns); SIDE-10 read by the letter
    hides the panel, which was the reported defect. Tree and delta at default widths in 120-133
    columns now both show (SIDE-3). Proposed text: "While the terminal window is narrower than
    the minimum width of the note plus the width of the one side panel that shows, the system
    shall show that side panel and give the note the columns that are left; if no column is
    left, then the system shall show the side panel without the note." Default: as committed.
    (2) New behavior with no requirement, proposed texts: "The system shall write to the
    terminal only from the UI loop, between two frames."; "If the time limit of the exit ends
    while a write still runs, then the system shall show what it waits for and shall wait for
    that write."; "When the user exits, the system shall not start a waiting command that only
    reads." Default: the behavior stays, the texts wait for the user. (3) The exit can take up
    to 4 s (2 s for the answers of documents, 2 s for the lane), and a write that hangs holds
    the exit with a notice and no limit: no user data is lost. Default: as committed.
  - C20 (2026-12-03, R2) The fixes of W45-3..5, W45-7: fit and draw now settle until the window
    stops moving, at most `3h + 3` rounds (3 and 2 before): the cost of the worst case is not
    measured; one counting cycle took 11.6 ms in one of two runs at load 120 (BUDGET-1 is 8 ms);
    a window of items with no rows could need more rounds. W45-6 is not fixed: the first draw
    and a new width make a part per item (31-44 ms and 51-55 ms at 50,002 items; under 8 ms at
    5,000): a settle in the core cannot reach an item to make its part late. Default: skipped,
    with the reason; the user may ask for it. The stream that did not show while the transcript
    had the keys and the focus was elsewhere (C15) was a real defect and is fixed.
    Answer of the critic (f5ed35e0): W45-1..5, W45-7 accepted; W45-6 skipped is acceptable (35-39
    ms and 56 ms at 50,002 items; the sums could hold a maker, no simple change). The worst
    settle measured: 69 rounds in 0.17 ms, 36 rounds in 0.80 ms with rendering; counting cycles
    1.6-1.8 ms median, 3.8 ms slowest; the 11.6 ms cycle did not come again. The counting takes
    356 cycles for 5,002 items. New W45-8 low: with the keys in the transcript and the focus on
    another pane, the counts move the live rows under the cursor and the selection (PANES-51).
  - C21 (2026-12-03, R2) The fixes of R2C-1, 2, 4, 5, 8 (wakes), 9, 13, 15, 17 and R2B-4, 5, 6,
    8 (119 files). For the critic and the user: (1) `src/tui/panic.rs` reads the environment
    variable `ZENDO_TEST_PANIC` in the product, so that a test can make the loop or a thread
    panic: a test seam in the binary of the user. Default: kept until the critic judges it.
    (2) `zendo::runtime::test_folder` is test support in the product crate (83 test sites use
    it). (3) The new test `the_preview_of_a_large_file_renders_its_window` takes 32 s.
    (4) `many_open_lists_with_quotes_read_and_write_fast` failed once in the full run at load 54
    and passed alone and in the next full run (C16). (5) Left by the implementer: the wakes of
    hold, worktree recap, recap, name (R2C-8); R2C-12 not changed (old rows by design, D22-4),
    R2C-14 does not apply, `a_busy_lock_skips_the_interval_without_an_error` cause not found
    (R2C-15); "enter sends" of the question rows (R2B-4); `worktree_mut`, `set_branch` (R2B-8);
    12 of the 18 requirements of R2B-7 have no test (VIEW-7, DOC-5, KEYMAP-7, 8, 10, MODEL-1, 4,
    6, CORE-2, CORE-5, OVERLAY-4, COMP-10). (6) Proposed requirement texts, waiting for the
    user: "If a command ends by a panic, then the runtime shall send the failure of that command
    to the core as a message, and shall do the next command of its lane."; "If a thread other
    than the UI loop panics, then the system shall leave the terminal to the loop, and shall
    print the failure after it gave the terminal back."; "While the note pane does not show, the
    model shall keep the rows of the open document for the main area, up to the screen and the
    margin."; "When the selected row of the find panel changes, the system shall render the
    preview away from the UI loop, and the view shall style only the rows of its window."
    (7) The 126,366 old `zendo-*` folders in `/tmp` stay: the delete is the user's.
  - C22 (2026-12-03, R2) From the round of W45-8, R2A-10, R2A-11, R2B-5, R2B-9 and the tests
    with a time limit: (1) the two `..._near_the_read_time` tests of markdown keep their time
    limit (the shortest of five runs) and no mutation tried makes them fail, before or after:
    they guard nothing that could be shown; to remove, or to give a counter, by the user's word.
    Default: kept. (2) `a_session_opens_its_last_document_again` has no time limit and passed 75
    runs; the cause of its one failure under load is not found. (3) The test of W45-8 sets the
    focus directly: no key or click path was found that leaves the transcript with the keys,
    moves the focus away and comes back with the cursor kept, so the defect may not be
    reachable by a user. (4) From the fix review of the runtime: new R2C-18 medium (after a
    panic of the loop the terminal is given back twice and the shell writes over the failure),
    R2C-19 (a way without the seam `ZENDO_TEST_PANIC`: a test program in `src/bin`), R2C-20 (the
    threads of `look_now` and `scan_now` have no guard; `LoadState` after a panic leaves the
    core waiting), two tests of 41 and 45 s, new lines of `fit_screen` with no test.
  - C23 (2026-12-03, R2) From the round of R2C-18..20: (1) the seam `ZENDO_TEST_PANIC` is gone
    from the product; the tests of FAIL-8 run a new program `src/bin/zendo-mock-panic`, beside
    the two mock programs that were there. Like them it is built with the crate, so an install
    of the crate gets it too: whether mock programs may ship is a question older than this
    work, for the user. (2) A failed look of the disk sends only `CommandFailed` (a default
    answer would be a false fact); `WorktreeDiff`, `LoadTips`, `LookAtFonts`, `Board` too.
    (3) The test of a new width under a full-screen terminal found a real defect (the model
    kept the rows of the old width), fixed with `fit_model::fit_hidden`. (4) Not done: the wakes
    of hold, recap and name (they need a running turn of the agent), "enter sends" of the
    question rows. (5) The disk fell to 107 GB free (89%) during this round; the critic clones
    hold most of it and only the user can delete them.
  - C24 (2026-12-03, R2) The user allowed session 0 to make worktrees in the repository for
    critics, so that it can remove them itself; they are named `.worktrees/critic-s0-<name>`
    (the numbered worktrees of other sessions stay off limits). The clones under `/data0/tmp`
    are deleted by the user; their probes went with them. R2C-22: after a board command that
    panics, the choices of the user and the landings go again once; a thread end is still lost
    (to write it twice could close what a new thread opened).

- [x] R2 (closed 2026-12-03 at 44ae58ee: the reports `tea-w4-part4` (W45-1..8), `tea-r2-commits`
  (R2A-1..11), `tea-r2-core` (R2B-1..9), `tea-r2-runtime` (R2C-1..22) are completed; each finding
  is fixed and accepted by a critic, or skipped with its stage: R2B-3 to S13b; R2C-3, 6, 7 to
  stage 7; R2C-10, 11 to 6.4; the rest of R2C-8 to 8.1; R2C-16 to stages 7 and 8; W45-6 and
  twelve requirements with no test (C21) stay open by name. The concerns C9..C24 above stay for
  the user. Next: S13b with the rest of S12.) Review of the whole branch (the user, 2026-12-03: "yes" to "wait for the implementer of
  W4.5, then review the whole branch, not at stage 8"). Starts when W4.5 is committed; it takes
  the place of 8.4 for the work so far (8.4 then covers only what comes after). Facts
  (2026-12-03): 489 commits over `main`; the 46 completed reports name or span 358; of the 131
  others, 78 change code; 39 of those came with the merges of `main`, and 39 are of the branch
  alone with no review: `tea-architecture/commits-with-no-review.txt` (20 `refactor(runtime)`,
  5 `test(core)`, the rest single). Parts, each a critic with a new context in its own clone:
  (R2.1) the 39 commits with no review, by area; (R2.2) the whole diff `main...HEAD` by area
  (core/app, core/ui, core/shared and transcript, text/markdown and editor, runtime and tui,
  tests), for what a review of parts cannot see: the seams between the document window and the
  transcript window, tests that later changes made empty, requirements of the internals with
  no test, dead code, the rules of AGENTS.md; (R2.3) fixes and fix reviews until every finding
  has an accepted outcome, as in R1.

- Order of the work from 2026-12-03 (the user: "ok. update the plan"; stage 6 and W4 started
  on 2026-12-01/02 with stage 5 open: S13a waits for 8.5 by its own entry, S13b was found late by
  the review of part 14 and deferred with no recorded decision, and the stage review was never
  run). (1) W4.5, with its review. (2) R2, the review of the whole branch, which is also the
  review of stage 5; its fixes until closure. (3) S13b and the rest of S12: `parent_doors` and
  `model_changers` to 0, `Driver` without `DerefMut`, `App::default()` gone,
  `only_update_changes_the_model`; so that 6.4 and the stages 7 and 8 are not built on the
  doors. (3b) W5, the layout of the transcript in the model (the user, 2026-12-03). (4) 6.4 with 4.4 (the cache of the view filled by commands). (5) W2. (6) Stage 7.
  (7) Stage 8 with the rest of S13a, then 8.4 for the work after R2. (8) By the user only: the
  push, the experiment with a real Claude Code, the squash, the version.

- S13b, first part, done on 2026-12-03 (under review). The counters now see the models of the
  root: the true numbers were `model_changers` 196 (baseline 5) and `parent_doors` 47 (16); they
  are 10 and 27 now; `test_arrange` 43 → 38. Left, with the reason:
  - `fit::draw` takes `&mut App` (`view_takes_mut_app` 1): with a float open the draw puts the
    float aside, draws the screen behind and puts it back; `&App` needs a parameter through
    150-250 call sites of the view. Next part of S13b.
  - `model_changers` 7: the functions of `Laid` and `Shown::push_after`, used by the cache of the
    view to build the rows of a thread: with 6.4 and 4.4. 3 more (`Threads::entry`,
    `BoardLink.turns`, `TabRun.at`) and `parent_doors` 2 (`Agent::threads_mut`, `board_mut`) are
    test setup: S13a step 3, with 8.5.
  - `parent_doors` 25: public fields of `App`. Open question for the user: `app_methods = 0`
    forbids methods on `App`, so a private field needs a free function for each reader (`docs`
    and `agent` have about 1,400). Allow `&self` read methods on `App`, or keep free functions?
    Default: the fields stay public until the user answers; no more work on these 25.
  - Concerns: (C25) `Files.branch` was never set in production and its fallback in
    `branch::main_branch` was dead; removed, three tests now send a look with the branch: the
    critic checks that no behavior of the user went with it. (C26) `main.rs` and the driver
    still write `app.machine` directly, and `main.rs` sends two messages after `init` outside a
    step. (C27) A root function in the same file as a model can reach its private fields; the
    counter does not see that.
    (C29, 2026-12-04, D28-7) An answer or a reserve of 10,000 annotations on 100,000 lines
    takes 8-11 ms (release), over the 8 ms of BUDGET-1: the geometry moves its 110,000 rows. A
    single answer is 0.2-0.5 ms. Default: accept until a real source sends that many (git
    blame of a large file); then send answers in slices or keep the geometry in pieces.
    The fix review of cb2deed2 rejected D28-14 on this ground (first answer after an open 8.2-8.7
    ms, first ask 9.3-9.9 ms, after a 25-35 % gain). Decision: outcome `skipped` for D28-14 under
    C29; to revisit with 8.2 (BUDGET-1) or with the first real source.
    8.2b (2026-12-08, release, the driver, a rust file of 100,000 lines, 120 by 40, an answer of
    10,000 annotations of one row each): `update` 7.6-12.5 ms, the draw after it 3.4-5.5 ms; an
    ask with 10,000 reserved places 1.4-2.3 ms. Of the `update`: the model (`Kept::annotate`:
    the merge, the blocks, the sums) 2.0-2.3 ms, and the geometry of read mode (`noted`) 4.5-6.9
    ms, which moves each of its 110,000 rows into new columns once more than 16 blocks changed.
    No bounded change fits the 8 ms of `update` and `view` together: the rows of the geometry are
    one flat column for the whole file. Open question: the design that fits is the geometry in
    pieces of rows (a change touches only its pieces), or an answer applied in parts over cycles,
    the lines near the screen first. Default: accept until a source answers for a whole file
    (git blame); no source runs yet.
    (C30) About 6,000 old test lock files lie loose in /tmp from before D27-8; runs of other
    worktrees may hold them, so they stay; the user may delete `/tmp/*.lock` when no test runs.
    (C31, 2026-12-04, fix review of 54bacbd3) On 100,000 lines (release, load 37-63) `esc` from
    write mode to read mode takes 82-102 ms and the second and third page down 8-12 ms, with or
    without annotations: over the 8 ms of BUDGET-1; to profile in stage 8 (8.2), or earlier if a
    step touches that path.
    8.2b (2026-12-08, release, the driver, a rust file, `update` alone): the undo diff of a save
    (`Op::diff`) took 17-29 ms of `esc` on 100,000 lines: it now scans the bytes in blocks (C31
    commit). After it: 100,000 lines `esc` 40-60 ms, `i` 20-24 ms, PgDn 0.3-2.3 ms; 30,000 lines
    `esc` 11 ms, `i` 7.6 ms; 10,000 lines `esc` 2.9 ms, `i` 2.8 ms. What is left on 100,000 lines,
    each a pass or a copy of the whole text: the start of the editor (`document`: one `String`
    for each line, 9-18 ms), the read model of `cursor_to_read` (15 ms), the copies of the text
    in the save (`Writes::ask`, the library, the loads; about 15 ms), `keep_log` (4-6 ms) and
    the steps around them (about 10 ms). Open question: the design that fits 100,000 lines is
    one shared text (`Arc<str>`) for the save path (the loglet, the writes, the library), a
    line index over one buffer in place of a `String` for each line in the editor, and the read
    model in pieces (as C29). Default: accept the budget up to about 20,000 lines of code, and do
    that design when a user works on larger files.
    (C32, 2026-12-07, found in the D28-12 fix) Enter at column 0 of an indented code line
    doubles the indent: "    fn two() {" becomes "" and "        fn two() {" (`src/text/editor/
    fence.rs`). An editor defect outside this branch's scope; to fix with a test after stage 7.
    Fixed in 127a9076: the new line gets only the indent before the cursor; S81-51 keeps a tab
    indent as tabs. Open question (S81-52): FILES-23 says only that a new line gets the indent of
    the line before it, and the rule of a code block in `text-formatting.md` has no ID; what Enter
    inside the indent does needs requirement text from the user. Default: the behavior of
    127a9076, with the tests named FILES-23 until the user words it.
    (C33, 2026-12-07, W2R-15) The first wrap of a 1 MB line of emoji with skin tones and combining
    marks in the chip window takes about 12 ms, once per line and width (cached after); over the
    8 ms of BUDGET-1; a rework of the cluster path; to look at with 8.2.
    8.2b (2026-12-08, release, width 76): the first wrap takes 18.6-19.1 ms; the split into
    clusters (`unicode-segmentation`) alone is 10.6 ms and the cells about 5 ms. One cluster
    iterator per row saves 3.5 ms on such a line but costs 4x on Latin text with a few emoji; one
    cursor per row saves 1 ms. No bounded change fits. Open question: find the row starts of a long
    line off the loop and cache them, showing the rows near the cursor at once; or a cluster split
    of its own for the common sequences with a fallback to the full rules. Default: accept; the wrap
    of such a line is done once per width and kept.
    (C34, 2026-12-07, D28-17 rejected) A change of 100,000 lines with 10,000 annotations: `update`
    28-40 ms (before D28-15: 18-21 ms; the base is over 8 ms already); `follow_all` 10-21 ms.
    Decision: D28-17 outcome `skipped` under C34; to revisit with 8.2 (a bound on the matched range
    or matching off the loop).
    8.2b (2026-12-08, release, `Kept::update` of a code file of 100,000 lines with a limit of 60
    rows, one line inserted at the top and one at the end): the longest run of the pairs took 7-9
    ms when no line moved; it is now one pass (C34 commit). `follow_all` 20-27 ms -> 12-14 ms;
    `update` with 10,000 annotations 38-44 ms -> 30 ms; with no annotation 16-20 ms. What is left:
    the map of the lines of both sides (11-13 ms, 200,000 lines hashed) and the update with no
    annotation, which compares and copies the lines of the whole change and is over the budget by
    itself. Open question: the design that fits is a line diff that finds the two small changes
    in place of one change from the first to the last changed line, so that the parse, the copy
    and the anchors see only the changed lines; or the anchors off the loop through a command. Default:
    accept until a source of annotations runs on such files (as C29).
    (C35, 2026-12-08, S81-18) `slow_cycle` and `slow_update` records have no rate limit; the spec
    limits only slow writes (FRAME-8, 10 a second). A debug run of 5 minutes gave 347 such records
    against 162 usage events, and one cycle can give 256 `slow_update` records. Default: the same
    limit as FRAME-8 (at most 10 budget records a second, a count of the dropped ones in the next
    record); a requirement for the user to add to BUDGET-3/BUDGET-6.
    (C36, 2026-12-08, S81-17) BUDGET-2 measures a cycle "from the first message to the filled
    buffer"; 8.1d summed the updates and the view, which leaves out the loop's own work (0.28 ms
    p50, 5.5 ms at most). Default: the clock starts at the first message that makes the loop draw
    and stops at the filled buffer, as the spec words it.
    (C37, 2026-12-08, ADR 0035) Two open questions in the draft ADR 0035 (the writer's own
    terminal): the stdout fallback may still put part of a frame after the way back when that
    terminal blocks at a panic (default: keep the fallback); the way back waits for a terminal that
    never reads (default: accept).
    (C38, 2026-12-08, S81-35) The test of the writer's terminal reads the writer of the ratatui
    backend, which needs ratatui's feature `unstable-backend-writer` (Cargo.lock lists termion,
    ratatui-termion and numtoa, none built). Default: accept; the other way (tty.rs returns the
    frames' output beside the terminal) lets a mutant make the two disagree.
    (C39, 2026-12-08, S81-33) The input of each terminal goes through a writer thread with a queue
    that has no limit: every typed or pasted byte stays, in order, until the program reads it.
    Default: accept; a terminal that never reads keeps its queue in memory until zendo ends or the
    program dies.
    (C42, 2026-12-08, S76-36) A delete or rename in the tree of a name that a waiting move of a
    note goes to is refused with "the move of <name> waits: try again in a moment" instead of being
    queued behind the move. Default: keep the refusal; the wait is usually milliseconds.
    (C42 extended, B4B-221/222) The same refusal now also covers a file operation of the tree on a
    name that a waiting move of the tree goes to or comes from (a second rename of the same folder,
    a new file in a folder being renamed). Default: keep the refusal.
    (C46, 2026-12-08, S81-70) What a quit stops: zendo hangs up each terminal and kills its program
    if it ignores the hang-up; a background job of a shell that ignores the hang-up, a foreground
    job that ignores it, and a child of a direct program that ignores it survive the quit.
    Default: at the end of the exit limit also kill the program while it is not reaped and the
    foreground process group of each terminal when that is not the group of the program; the group
    of the program is not killed (S81-100, S81-101), so a `nohup` child of a tool stays.
    (C43, 2026-12-08) A critic saw zendo ignore every key from 04:22 on, in tmux, with one HOME and
    repo shared by many runs, at 2d2b34d7 and at ffc703b7: the tips frame stayed, ctrl-q did
    nothing, the input thread read plain keys. Two replays of the critic's sessions on a fresh HOME
    (with and without the agent, many restarts) did not reproduce it, and the code shows no saved
    state that takes every key. The machine corrupted data in the same hour (C28). A resize redraw
    in tmux does not prove the loop runs. Default: treat it as not reproduced; the next time a start
    ignores keys, keep HOME and repo, take `top -H` and `gdb -p <pid> -batch -ex 'thread apply all
    bt'`, and relink the binary before a rerun.
    (C40, 2026-12-08, C31b; replaced by C41) The cut of a long paragraph into blocks (42c70ea7)
    changed the render: a line break at each cut in every view, and markup that spans a cut shown
    as source (S81-40, S81-41); it did not cover a paragraph that starts at a heading, item or
    quote (S81-42). Decision: the cut is reverted.
    (C41, 2026-12-08) A paragraph of thousands of lines is one block: on 10,000 lines `i` takes
    60-80 ms and a typed key about 100 ms, on 100,000 lines `i` about 2 s and page down 150-330
    ms (release). Proposed design: keep the paragraph one block for the parse and the render, and
    keep the wrap and the styles of its lines in pieces that an edit invalidates locally. Default:
    accept until a user writes such notes; such paragraphs are rare.

- Merge of `main` dbf4d821 (0.140.6; PR #65, #66: tabs of the note pane, links, jumps; the user
  through session 1, 2026-12-03), done as a port into the core (version 0.140.7; 2,059 tests).
  The implementer of S13b part 2 was stopped before it (not by this session) and wrote no code:
  S13b part 2 starts again after the review of the merge. Concerns of the port, for its critic:
  - M1 `Tabs` and `Jump` live in the saved `State` (`src/setup/doc_tabs.rs`), changed by root
    free functions (`note_tabs.rs`, `jumps.rs`, `link_open.rs`), not a component with a `Msg`
    and an `update`: the counters stay equal, the rule of COMP is not met in spirit.
  - M2 A test of `main` was dropped (`the_cross_of_a_copy_closes_the_copy`, now a unit test) and
    one was weakened (`transcript_selection.rs`: the edge timer is present or absent, not its
    direction).
  - M3 Differences from `main`: a line past the end shows the text of INTER-15, not the wording
    of `main`; "is not here" and TABS-19 use the disk facts of the last look (up to 1 s old),
    not a file check; keys typed between `enter` and the answer of the link are held, at most
    2 s.
  - M4 The port took 17 minutes for 29 conflicts and no one ran the real TUI: expect defects.
  - M5 `key-hints.md`, `side-panels.md`, `tabs.md`: the `prev`/`next` chain of the front matter
    was changed to keep one chain (a reference edit).
  - M6 `/data0` is at 94% (61 GB free); 459 GB of it is `.worktrees/1` of another session.
  - M7 The fixes of the review of the port (MRG-1..12): the tabs and the jumps are a component
    now (`src/core/tabs.rs`, a `Tabs` per session in `Docs`). New behavior with no requirement,
    for the user: at the 2 s limit of a tab change in write mode the change is dropped and the
    flash says "the document is not saved yet: the tab stays"; held keys also wait until the
    target document has opened (at most 2 s); "is not here" is said when the open answers with
    no text; a tab whose file the last look found missing reloads the notes folder. Default: as
    committed.
  - M8 The user on M7 (2026-12-03): the wait of a tab change for the write, with its drop after
    2 s, is "bizarre. just save it in background"; a write to a local disk does not fail in
    practice; keys between `enter` on a link and the open are "not possible". So: a tab change
    in write mode changes the tab at once and saves the document left by the ordinary background
    write; no hold of input around a tab change or a link; the ticket of the link search stays.
    Lesson for the next agents: do not build waits, limits and recovery for failures that the
    user does not have; the failure default covers a failed write. TABS-15 cannot hold as
    written ("keep the active tab and the text in write mode"): its new text waits for the user.
    Proposed: "If the save of TABS-11 fails, then the system shall say that the document is not
    saved."
    The user, 2026-12-03: "just remove it": TABS-15 is retired in `tabs.md`.
  - M9 The review of the merge is closed at 6e411d4e (`2026-12-03-tea-merge-tabs`, MRG-1..16:
    fourteen fixed, MRG-10 and MRG-14 need no change). Left as notes of the critics, not
    findings: `i` between a tab key and the answer of the open cancels the tab change (no input
    is held, by the user's decision); the open of a file that is not UTF-8 or cannot be read
    shows an empty pane with no message (a case for the failure default; to check on `main`).

- S13b, second part, done on 2026-12-03 (under review): `fit::draw` takes `&App`
  (`view_takes_mut_app` 0): the view gets a `Pass` (the pane or the float) in place of the swap of
  the editor in the model; the `aside` fields are gone. The findings S13B-1..6 of the review of
  the first part are closed: the doors count `&mut self` functions of a parent, only `update` is
  exempt, the root functions left the model files (`*_model.rs`), a new counter `model_cells`
  (16) names the interior mutability of the models, `init` takes the `Machine` and the keyboard
  protocol is a message in a step. Two implementers were stopped by messages of the user in the
  middle of this part; the third finished from the working tree. Note: the audit that no read of
  the front editor happens in a screen pass covers only the paths of the tests.

- How to build on this machine (2026-12-03): run every check with
  `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` in the environment (no change of the
  repository). The `target` of a full check is 7 GB in place of 30-40 GB and the suite takes
  2 minutes. With debug info the link of 70 test programs on a disk that is 97% full (btrfs)
  did not end in 30 minutes, twice, with the processors idle. Tell it to each agent.
  Made permanent by the user's word (2026-12-03): `[profile.dev] debug = 0` in `Cargo.toml` and a
  rule in AGENTS.md, "Tests"; the environment variables are no longer needed.

- [x] W5 (done 2026-12-04 at 765cde15; reviews `tea-w5-part1..4` completed; W5.5 measured: every step under BUDGET-1 except a stream into a message of 110 KB, 10.7 ms a cycle (14.5-15.7 ms before W5), a cost that grows with the message: open, for stage 8) The layout of the transcript in the model (the user, 2026-12-03: "why rendering is not
  part of the core? at least formatting and wordwrapping. keep formatting metadata outside like
  what ranges are bold"; "yes" to: a plan item before 6.4, right after the second part of S13b).
  The document has this already (`Kept`: the blocks with their wrapped rows in the model, rows
  that do not depend on the theme, `fit_model` renders the window in `update`); the transcript
  has not: W4 keeps the wrapped and styled rows of each item in the cache of the view and the
  model borrows them through a shared `Rc<RefCell<Laid>>`. From that came R2B-1, R2B-2, the flag
  of the quiet draw (C15), 7 `model_changers`, and W45-6. Goal: the model of a thread holds, for
  each item, its wrapped rows as text, the count of its rows, and the ranges of each row with
  their kind (bold, code, link, quote, heading, the chip, the step, the play button), at the
  width that `Msg::Resize` gave; `update` counts and wraps within the budget of a cycle (the
  parts of W4.5 move into the model); the view only turns kinds into the colors of the theme
  and copies the rows of the window, and changes nothing. Not in the model: the colors of the
  theme (a new theme must not rebuild the model); the highlight of code (syntect), which comes
  from a command off the loop (4.4, with 6.4) and until then from the cache of the view as
  decoration over rows whose wrap the model owns. Parts, each with a review:
  (W5.0) a survey of what `ui::thread*`, `thread_rows`, `steps`, `questions` render and which
  of it is layout and which is color; the kinds of ranges; the cost of a wrap with no style on
  the probe of 5,000 items; a design note in this entry.
  (W5.1) the rows and ranges of an item in the model (`core::transcript` or `core::app::shown`),
  built by `update`; property tests: the rows are those of today's render, cell by cell, with
  the styles applied from the ranges.
  (W5.2) the view draws from the model; `Laid` is owned by the model alone; the shared `Rc`, the
  quiet draw, `release_rows` and the 7 changers go; `model_changers` loses them.
  (W5.3) the counting in parts, the places, the freeze and the row limit of memory work on the
  model's rows; W45-6: a part per item is made within the budget.
  (W5.4) the measurements of W4 again (the probe), on a quiet machine: none slower.
  Design note (W5.0, the survey of 2026-12-03; facts with their places are in the journal entry):
  - The document does less than MODEL-7 asks: a `Block` of `Kept` keeps the wrapped text and the
    row count, no styles; the view styles each block of the window again (`BlockStore`). So the
    ranges with kinds are new for both; done well here, 6.4 takes them for the document.
  - The layout never depends on colors, with one exception to remove: `chip_places` finds the
    chips of a user message by their colors.
  - A kind is not one enum: inline styles nest. The range carries an `Ink { fg: Hue, bg: Hue,
    mods }`, with `Hue` a slot of the theme (Fg, Dim, Line, Acc, Acc2, Add, Del, Bg, Panel, Sel,
    Stripe); a row also has a fill ink (the pad of a user block, a code line on the panel).
  - Code: syntect already gives a theme-free `highlight::Kind` per piece, and the wrap of a code
    line does not depend on the pieces, so the highlight stays a decoration of the view over
    rows that the model wrapped. Exception: front matter wraps by its pieces.
  - The clock: the time of a running run is in a summary row that never wraps, so the row
    carries a place for the clock that the draw fills; the rows after the items (status,
    spinner, the handoff key) become rows with places for the spinner, the time and a key name.
  - Decision taken (default; the user may say otherwise): the renderers (`markdown::render`,
    `steps`, `questions`, the chips) give `Ink` ranges themselves, and one function turns an ink
    into a style of the theme at the draw. The survey's shortcut, to render with a theme of
    marker colors and map the colors back, is not taken: it keeps the theme in the layout.
  - Shape: `Thread` owns `laid` (items with `stamp`, `count`, `sure`, `size`, `rows:
    Option<Rc<ItemRows>>`; the sums; the fronts; a row limit with no cells); `ItemRows` has the
    text of each row, its fill, the ink ranges, the code ranges, the blocks, the steps, the
    chips, the clock place. `update` builds the changed items after each message and settles
    the window; the counting in parts runs on a timer message while guesses remain (C10). A
    freeze is a copy on write of the laid rows.
  - What goes: the shared `Rc<RefCell<Laid>>`, the quiet draw, `Release`/`release_rows`, the
    thread-local store keyed by the app, the `make` closures, the theme reset, the pad or cut
    of `window` (C13); `model_changers` 10 → 3, `model_cells` 16 → 5.
  - Order: (W5.1) `Ink`, the renderers give inks, a property test that inks with the theme give
    today's cells; (W5.2) `Laid`, the counting and the row limit move into the model, built
    beside the old path; (W5.3, the riskiest) the view draws from the model and the old path
    goes; (W5.4) the rows after the items and the clock places; (W5.5) the measurements. About
    1,000 lines change; about 600 lines of tests touch what goes.
  State (2026-12-03): W5.1 done (c4bd50c5, under review); W5.2 done (under review): the
  laying moved to `src/core/transcript/lay*.rs`, the model of a thread owns `Laid`
  (`laid.rs`, `laid_follow.rs`, `laid_memory.rs`), `Msg::Fit` and `Msg::Settle` keep it
  current, a property test compares it with the old path. Both paths run until W5.3. To watch
  in W5.3: a streamed chunk lays its message on every event (once per draw before); the window
  that `fit_panes` settles is approximate while the view holds places in the old rows; a
  background thread keeps its old width until its next event; the old test of a count that
  differs from the render was not ported (a debug assert covers it).
  Review of W5.2 (`2026-12-03-tea-w5-part2`, 26dbe15d): the rows are right (9,500 more cases),
  the cost is not: W52X-1 high, an event lays the last item of every thread (1,000 chunks to
  100 KB: 0.56 s → 33.4 s; a replay of 5,000: 0.92 s → 70.8 s) — a regression that is on the
  branch until its fix; W52X-2 high, a thread with no cycle drops no rows; W52X-3..8. Rule for
  W5.3 from it: an event lays nothing; the cycle of the thread that shows lays its window.
  Fix of W52X-1..8 (d22a0ebc), accepted: an event lays nothing; a stream of 1,000 chunks with a
  draw each 100: 0.59 s before W5.2, 33.4 s at W5.2, 0.58 s now; a replay of 5,000: 0.95 → 70.8 →
  0.46 s. Left: W52X-9 medium (after an agent event that changes no layout the fit is skipped,
  so the shown thread gets no cycle and its window holds changed items with no rows until the
  next tick or key; hidden by the old path, visible once W5.3 draws from the model): the first
  part of W5.3. 20 keys with draws while counts are left: about 235 ms before W5.2, 370 ms now
  (both paths run): to measure again after W5.3 removes the old path.
  Review of W5.1 completed (a538d776): screens equal to before W5 in all themes, also chips that
  wrap at the edge; 25 of 25 mutations caught. A flaky test seen once:
  `session::output::tests::without_marks_a_free_quiet_terminal_ends_the_command` (C16).
  W5.3 done (under review): the view draws the transcript from the model (`Shown<'a>` is a
  read-only view over `Laid`); the old path is gone (`thread_rows.rs`, `shown_part.rs`,
  `shown_laid.rs`, `shown_held.rs`, the quiet draw, `release_rows`); a freeze is
  `transcript::Frozen`; `model_changers` 10 → 3, `model_cells` 16 → 5. W52X-9 is fixed by a new
  `Msg::Frame` that the runtime sends before a draw that follows messages (the window is laid
  once per frame; laying it after each update made a replay 107 ms → 6.9 s). Release, against
  the commit before: every step as fast or faster (a key with fit and draw 5.3 → 2.7 ms, a
  streamed chunk 1.6 → 0.55 ms, an agent event 1.45 → 0.34 ms). Concerns: `Msg::Frame` is a new
  message that no specification names (MSG); the test `a_draw_leaves_the_model_of_the_chat_as_it_was`
  took 78 s in the suite. Left for W5.4: the rows after the items are still themed lines.
  W53X-5 answered: the user approved the text of `Msg::Frame` (2026-12-04): MSG-8 in
  `messages.md`; the tests of `Frame` name it. The user, 2026-12-04: "work autonomously according
  to the plan till the end".
  W5.4 done (under review): the rows after the items (status, queue, agent line, the text of an
  empty thread, "agent down", "starting") are laid by the core with no theme
  (`src/core/transcript/lay_after.rs`, `src/core/app/after.rs`), held by `ChatView`, with places
  (`Place::Spin`, `Secs`, `Quiet`, `Key`) that the draw fills from `now` and the keymap; the
  model keeps the key names for the copy. 108 screens equal to before. Concern: the test
  `update_lays_the_window_of_the_chat_in_the_model` takes 41-57 s in the suite (under review).
  Requirement: C14 asked for one in the style of DOC-25; with W5 it is needed. Proposed text,
  waiting for the user: "The model of a thread shall hold the wrapped rows of each item and the
  ranges of their kinds at the width of the chat pane, and the view shall draw the rows of its
  window from them and shall change none." Default: the work stands under VIEW-1, MODEL-2 and
  BUDGET-1 until the user approves a text.
  Approved by the user on 2026-12-03: it is MODEL-7 (`docs/zendo/internals/model.md`, a
  detailed requirement); the tests of W5 name it.

## Stage 6: the document (DOC-1 to DOC-24)

- [x] 6.1 Text, version, blocks and wrapped lines in the model of the document; the cursor is a
  position in the text; the parse is incremental (DOC-1 to DOC-8, DOC-15, DOC-16). With it, 7d:
  the view of an editor takes the editor (the note pane or the float) as a parameter; `App::draw`
  takes `&self`; `float.rect` leaves the model.
  Order of 6.1 (2026-12-01, from `tea-architecture/stage6-survey.md`): (a) a version of the text in
  the editor, bumped by each change (DOC-1, its acceptance test); (b) one text for both modes: the
  read view renders the text of the document of the writer, not `Note.body`; (c) the geometry of
  the document as data in the model (blocks, wrapped rows, the start of each row in the text),
  computed in `update` after each edit and resize, the head rows apart from it; `fit::shown` and
  `fit::written` read it (DOC-2); (d) the cursor of the reader as a position in the text; the
  messages of the reader carry no rows; `cursor_map` shrinks; `Place` and `LastDoc` in text
  positions, with the old rows of the state read once (DOC-4); (e) one geometry for both modes,
  the cursor line shown as source by the view, not by the geometry; (f) the incremental parse of
  the changed blocks (DOC-7); (g) the highlight apart, in the cache of the view (DOC-3, DOC-6).
  The latent problems of the survey (`steps.rs` line as row, `source_rows` width, the three wrap
  paths) get tests on the way.
  Done: (a) bff7313 (with D1-4: a new text goes on from the version before), the acceptance test
  of DOC-1. The test `update_moves_the_cursor_by_screen_rows` (DOC-2) exists but passes without
  the model; DOC-2 is not accepted until (c) is complete (review part 2, D2-4). (b) 660e21f was undone (38c4eba) after the review of part 1
  (`tea-architecture/review-2026-12-01-tea-stage6-part1.md`): its next try must (D1-1) map rows to source lines with
  the text that the read view renders, everywhere (`cursor_map`, `say_row_read`, `click_task`),
  safe for a shorter source; (D1-2) start write mode on the kept text with no selection, date or
  wanted column of an earlier session; (D1-3) take a change of the library in read mode as the
  new base of the history, not as an operation of the loglet; (D1-5) decide whether a failed
  write marks the read-mode pane; (D1-6) compare texts only when the library text or the path
  changed, without copies; (D1-7) have tests that fail when read mode renders `Note.body`, when
  write mode starts a new editor, and when a line write keeps the version.
  Design of (c) (2026-12-01): `ReadRows` holds the styled lines (the decoration) and the geometry
  (`text`, `rows`, `words`) together. The geometry does not depend on the theme: the widths are the
  same in each theme. So (c) adds a `Geometry { text, rows, words, head }` of the open document to
  the model of the editor, keyed by the version of the text, the width of the column and the head
  rows; the root computes the width and the head (title, date, recap, review) in `fit` and sends
  them with a message, and `update` renders the geometry with the default theme and keeps it. The
  functions of the core that read `fit::shown(app).text/rows/words` read the geometry of the model;
  only the view renders the styled lines (memo, the cache of the view) for the theme. A test pins
  that the styled lines of each theme have the rows of the geometry.
  A first step of (c) (8b82474) was undone (review part 2, `tea-architecture/review-2026-12-01-
  tea-stage6-part2.md`): a copy of the rows of the view in the model changed nothing (D2-1) and
  cost one more render of the plan in each message (D2-2). Conditions for (c): `update` builds the
  geometry from what the model has (the text or its version, the width, the head rows) with no
  call of `core::ui::read_plan`, and skips the work when the key is the same; only in read mode,
  and not for a hidden pane (D2-8); the tags of a note are not scanned in each call (D2-2); tests
  of each part of the key (D2-3) and a DOC-2 test that fails while `update` gets its rows from the
  view (D2-4); the theme test covers code files, tabs and wide tables, and `rows`/`words` (D2-6);
  the getter checks the key or is not public (D2-7); every core read of rows goes through the
  geometry (D2-10).
  Decision of the user (2026-12-01): "do as spec says": the rows live in the model of the
  document and are computed incrementally (DOC-2, DOC-7), not by the pure render of the view with
  its cache. Plan of the literal (c) and (f):
  (c1) `text::markdown::blocks(src)`: the blocks of a document (heading, paragraph, item, fence,
  table, quote, blank) with their source lines and the parse state at their start (in a fence),
  DOC-15, DOC-16. (c2) A property test (proptest): the rows of the blocks, each rendered alone and
  put together, are the rows of the whole document (text, source rows, words), for markdown and
  code. (c3) The model of the document keeps its blocks with their rows at the width: an edit
  parses again from the first changed block until the blocks meet the old ones again, and wraps
  only those (DOC-7); a resize wraps each block again with no parse; the head rows stay apart.
  (c4) The core reads its rows from the model, with no call of `core::ui::read_plan`; the view
  styles each block from its cache (DOC-3, DOC-6). (c5) The conditions of review part 2 (D2-3,
  D2-4, D2-6..D2-10) hold, and the DOC-2 and DOC-7 tests fail while `update` gets rows from the
  view.
  Done (b): a72078a with the fixes of review part 5 (81810fb, db98100, 13812ac).
  Done (d2a, d2b): f0d339c (the left place of a document as a place in its text), 4b206c4 and
  b4d5ba5 (a new text maps the place through a diff of the lines; decoration keeps its place),
  with the fixes of reviews 7 and 8 (and a linear render of a long paragraph, 3b9013a..ed5f425).
  Design of (e) (2026-12-02): today write mode renders the whole editor text again for each move
  of the cursor to another line (`ui::write::write_shown`, the cursor row in the key; NOTE-31 shows
  the cursor line as source). (e1) `Kept` renders its blocks in live mode with `raw = None` and
  keeps the start of each row in the source (`Rendered.starts`); a property test pins that these
  rows are the rows of read mode (text, rows, words), so one geometry serves both modes. (e2) Write
  mode takes the geometry of the model and renders again only the block of the cursor line with
  that line as source (`render_from` with `raw_line`), and splices its rows in: a move to another
  line renders two blocks, not the document (DOC-7, BUDGET-1). `row_spans` and `WritePlan` take
  the spliced rows. (e3) The model keeps the document in write mode too (the held editor is the
  text of write mode), `fit` sends `Document` for write mode, and `write_shown` leaves the core.
  Tests: the rows of write mode equal the old `render_live` rows (property test), and a move of
  the cursor line renders at most two blocks.
  Open for (e2), from review part 10: the cursor maps still align the rows of code, so the read
  cursor on the leading spaces of an indented code line lands a few chars off (as before this
  work); (e2) maps code rows by the starts that the render gives them, with no alignment
  (D10-10). Tests to add with (e2), from the same review: write -> read on a bar of code (C9),
  the read cursor on code after a resize (C10, C11), and the code marks of the head and the body
  in `the_geometry_has_the_start_of_each_row` (C6: marks shifted by the head rows).
  Done (e2), first part: 289e91ba and its review part 11: write mode renders block by block
  from a store of blocks of the view for each editor (`markdown::BlockStore`, it keeps the blocks
  of the last render only). Open for (e3), from review part 11 (D11-3): a message in write mode
  still puts the whole text together and makes the spans of every row (10 ms on 300 KB in
  release, above BUDGET-1): splice the rows and spans of the changed blocks in, and make spans
  only for the rows that need them; the critic suggests taking the `raw = None` blocks from
  `Kept` and rendering only the block of the cursor line. Also for (e3): a note with no blank
  line is one block, rendered whole on each line move (13-20 ms for a 100 KB list, release); and a
  round trip that hits the memo of `write-rows` (a resize and back) makes the next message render
  every block again. From review part 12 (D12-4): a block has a fixed cost, so with a block for
  each item the first render and a resize in write mode cost more (3,000 items: 15 -> 25 ms,
  release); not `code_pieces` (measured); find it with a profile when (e3) takes the blocks from
  `Kept`.
  Done (d3): 6290eb03, the messages of the reader carry no rows; the reader moves in the rows of
  the model, with the fixes of review part 9 (a key that ends a peek fits first; no rows while no
  document shows, but a waiting peek keeps them). (d) is done; `cursor_map` stays for the maps of
  the mode switch, the say mark, tasks and the selection, which take `fit::shown`. Next: (e).
  Done (d1): 753578d, the place of the read cursor in the text kept over a new wrap (DOC-4
  acceptance test), with the fixes of review part 6. Open for (d2), from review part 6: D6-2, a
  new text keeps the line numbers of the places, not their symbols (map the place through the
  change by aligning the old and the new lines; a peek moves the cursor the same way); D6-4, the
  round trip of `shown_to_source`/`source_to_shown` moves a cursor that stands on decoration (a
  bullet, a quote bar, a fence label, a table border) on the first new wrap.
  Design of the second try of (b) (2026-12-01, after c5): (b1) the note-pane draft holds the
  open document in read mode too: the root sends `editor::Msg::Hold { path, text }` when the
  open document is not the one that the draft holds (no compare in each message, D1-6); `Hold`
  makes `document(text).after(before)` with no selection and keeps the mode. (b2) A change of
  the library in read mode replaces the text of the held draft as a new base (a new version, the
  history cleared, no operation of the loglet, D1-3); `written_docs` names the held document;
  an equal text changes nothing. `not_written` keeps marking only write mode and the float
  (D1-5: a failed write in read mode marks no editor; its flash says it). (b3) One accessor of
  the lines of the open document (the held draft, else `Note.body`) for the read view, the key
  of the rows (the version in place of the hash of the body) and every map of rows to source
  lines (`cursor_map`, `say_row_read`, `click_task`), safe for a shorter source (D1-1). (b4)
  Write mode starts as today with `StartOn` on the held text (a new editor, the version goes on,
  no selection or date or wanted column of before, D1-2). Tests (D1-7): a held text that differs
  from `Note.body` shows in read mode; write mode after read mode has the version of read mode
  plus one and no selection; `esc` after an empty last line does not panic (D1-1 probe P1).
  Done: c4 (the model keeps the rows of a markdown document; D2-2, D2-4, D2-7, D2-8 hold) and c5
  (D2-3, D2-6, D2-9, D2-10). Code files are in the model too (DOC-8). The styling of the view per block
  goes to (g).
- [x] 6.2 (done; reviews part 13, 14) The open is one command; the previous document stays; the shimmer (DOC-9, DOC-12 to
  DOC-14).
  Design (2026-12-02). Today `Files::open` makes the file current at once; a note comes from the
  library in memory, a file outside the notes is read with a load. (6.2a) Each open is one
  command: `Files::open` keeps the current document and returns an effect with a ticket; the
  runtime reads the file (or takes the text of the library that the command carries), and builds
  the `Kept` blocks of its body at the width of the read view; its answer (`Opened`, with the
  ticket, the text and the blocks) makes the file current, gives the text to the library and the
  blocks to the document of the model (`fit_document` then finds them the same: no render), and
  then the place of the open (`ToTop`, `when_open`). A stale ticket is dropped. Acceptance test
  `a_document_of_each_size_opens_through_one_command` (DOC-9, DOC-12). Watch: the many tests that
  open a file and look at once (the driver runs the command in the same step), the peek, the
  float, the tree preview, `when_open`, the session switch. (6.2b) DOC-13: after 100 ms of a
  load the name of the new file shimmers in the status line (a style on the tick). (6.2c) DOC-14:
  a new width while a document loads asks for a new wrap (a new ticket with the width), and the
  read cursor moves on the rows of the screen until it comes.
  Survey for (6.2a), 2026-12-02: `info::note` (100+ readers) is both the file that the user chose
  and the document that the screen shows; DOC-12 splits them: while a file loads, `fit`, the read
  view and the keys take the shown document (the one whose rows the model has), and the chosen
  file waits for its answer. `open_file` has 14 callers (find, tree enter and preview, steps,
  spec, version and session switch, files_apply after a write); some act on the new file right
  after the call (`find_enter` sets the mode, the focus and `when_open`; the tree follows the open
  file; `track_session_doc`): their actions after the open go to the answer, or to the place of the
  open (`Files.place`, applied by `place_when_open` today after a load). Start with a test of DOC-9
  that `alone` + `asks_now` can see (the command of the open, the first note kept), then move the
  readers of `info::note` that draw or move to the shown document, in parts, with a review each.
- [x] 6.3 (done; reviews part 15 to 22, completed 2026-12-03) Only the visible part renders; the tail keeps its blocks (DOC-9, DOC-10, DOC-15 to DOC-18,
  DOC-25, DOC-26; DOC-11 retired).
  User, 2026-12-02 (texts approved the same day, document-edits.md revision 2): render
  lazily, only the screen and the margin; the rest renders when a scroll comes near it. A block
  is its text and the state at its start (no line number in its key). While the tail differs
  from the new state, its old blocks stay with their old state and rows and are not rendered; a
  parse that meets a block with the same text and state stops, and the tail is valid again with
  no render. The cache of the view keeps the blocks of earlier texts within a memory limit (not
  only the last render), so an opened and closed fence finds its blocks. Test: 10,000 lines, a
  fence opened on the fifth row of the screen and closed again: only the screen and the margin
  render, no block of the tail.
  Survey (2026-12-02): write mode changes no model rows: `fit_document` and `hold_document` run
  only outside write mode, and the view renders through `BlockStore` (`write_shown`, memo keyed by
  a hash of every line; `render_live_blocks` walks and hashes every block). `split::blocks` never
  splits in a fence, so an unclosed fence makes the rest one block, rendered whole and
  synchronously. `Parse` has no fence state. `Kept::update` compares all blocks (prefix, suffix)
  and does not stop at the first same block after the change. The runtime has no cancel (no abort
  handle, no stop flag; TICKET-6..10 ask for one). The editor has `version`. A code file renders
  each line alone in `Kept`, while the view highlights the whole file with one syntect state.
  Design (2026-12-02), in parts, each with a review:
  (6.3a) The model keeps the rows in write mode too: `fit_document` runs in both modes; in write
  mode its source is the lines of the editor and its key the version of the editor (no hash of
  each line). The view of write mode stays as it is (6.4 styles from the model).
  (6.3b) A fence is many blocks: `Parse` carries the fence (its marker and its language), and
  `split::blocks` starts a block in a fence at a blank line and after at most 32 lines, so an
  unclosed fence is a run of blocks with the fence state, and DOC-16 holds per piece. The render
  of a piece starts in the fence, with the state of the highlight carried from the piece before
  (in the identity: the language and a stamp of the fence lines before the piece).
  (6.3c), on the approved texts (document-edits.md revision 2): `Kept::update` walks from the
  first changed block and stops at the first new block whose text and state at its start are the
  ones that an old block keeps (DOC-15, DOC-16, DOC-18); the old blocks after it stay, shifted,
  with their rows. With a limit of rows (the bottom of the screen plus a margin of one screen, the
  open point of DOC-10) it stops there too, and the blocks after it are not current: they keep
  their rows and their state, and nothing renders them (DOC-17). Tests
  `an_open_fence_parses_only_the_visible_part` (first half) and
  `a_closed_fence_keeps_the_rows_of_the_tail`.
  Design of (6.3e), 2026-12-02, after a survey (the read view draws from a whole render and clones
  all rows per draw; `write_plan` runs at least three times per key and stamps every line each
  time; the geometry of write mode has no reader; a code file highlights whole), in parts:
  (e1) `Kept` exposes its blocks: for each, its first source line, its first row, its row count,
  its `at` and whether it is current or raw, with the offsets kept by `update` (a lookup of the
  blocks of a row window by binary search). The geometry of `Document` is made only when a reader
  asks (write mode asks none). `write_plan` and `write_shown` key on the version of the editor,
  not on a stamp of all lines.
  (e2) The view of write mode draws the window (the screen plus the margin) from the blocks of the
  model: each block of the window styled through `BlockStore` from its `at` (the block of the
  cursor live, its row count against the model's moves the rows after it), the cursor row and
  column from the starts of its block, the words and the word limit from the model. `BlockStore`
  keeps the blocks of earlier texts within a limit of memory (DOC-26), for the pane and the float.
  With (e2): the recap of the head stamps the whole saved text on each `write_plan` (55 µs a hit on
  326 KB when the note has a recap); the model keeps that stamp or the "changed since" flag.
  (e3) The view of read mode draws the window from the blocks of the model the same way; the
  decorations that need all rows (the red area of the word limit, the confusing rows, the gutter
  of code, the arrow of "say it here") read the model's offsets and words.
  (e4) A code file is a block per line whose `at` carries the highlight state (as a fence piece,
  6.3b), so the view highlights the lines of the window (DOC-16 for code files).
  (e5) The rest of D15-3: no copy of all lines on a key (`fit_written` passes the lines that
  changed, from the version of the editor), `Change::of` from that range. With it D17-5: the
  offsets of `Kept` are rebuilt from block 0 on each update; they go on from the first changed
  block. And a test gap of part 17: the two-app test gives each text its own tag, so the key of
  the tags of the head is pinned.
  After the fixes of parts 18-20 (2026-12-02): DOC-25 (the window renders its stale blocks before a
  draw) is done, read mode takes the limit, the margin is a quarter screen. Over the 8 ms budget:
  a `{` in a 300 KB rust file (16 ms: syntect 0.21 ms a line, one screen 10 ms: a cheaper highlight
  or an asynchronous render of the colors), `G` in read mode on a 327 KB note after the open or after an
  edit at the top (40 ms: the model keeps one stale index and walks the whole gap), the first key that opens a fence (12 ms:
  the word pass of the tail, once).
  Open question for the user (review part 18, D18-7; default until the user answers: the count is
  exact at once): the word count of the tail that is not rendered is a pass over the note on each
  key that opens or closes a fence (18-21 ms on 326 KB, 121 ms on 1.3 MB, against the budget of
  8 ms). A count that comes a moment later (after the cycle), or a count only up to the word
  limit, would keep the key fast; the status bar would show the old count for that moment.
  6.3(d) done (2026-12-02): the open renders the window (`Visible` with `lead`, `Kept::open`), a
  skim gives the state and the words of the blocks above a jump with no render (`kept_skim.rs`,
  D16-8), `G` after an open 40 → 4.6 ms. Left over the budget: the open of a 300 KB rust file
  (1.3 s in the runtime: the highlight of the whole file; a cheaper or background highlight), the
  word pass at an open (35 of 43 ms), long pasted paragraphs (`join` wraps a paragraph as one
  line: a split would change the rows). Rows above a jump are approximate until they render (one
  row a skimmed line). A seeded failure of `the_read_window_is_read_mode_of_the_whole`
  (`PROPTEST_SEED` 11 and 13: the say row is off by one for a table after 71 blank lines at width
  13) is older than 6.3(d).
  Order (2026-12-02): (6.3e) before (6.3d): the lazy model helps the user only once the views
  draw the visible part from it; the read view still renders all (D16-2).
  (6.3d) DOC-25: a scroll or a cursor move that brings the bottom of the screen within half of the
  margin of a block that is not current or not rendered renders the next blocks synchronously, up
  to the screen plus the margin (second half of the acceptance test). The rows of the blocks that
  are not rendered count as their source lines for the total; `G` renders the last screen. The
  open renders only the first screen and the margin (or the window of its place), DOC-9 revised;
  the word count goes by block without the wrap. With it D16-8: an edit far below the first
  block that is not current walks from that block (a fence opened at the top, `G`, an edit at line
  5,000: 1.1 s); the blocks between the stale start and the screen become raw blocks instead. And
  a pasted paragraph with no blank line is one block and renders whole (90 ms for 10,000 lines).
  (6.3e) User, 2026-12-02: the view of write mode renders only the blocks of the visible part and
  the margin, from the blocks of the model: no hash of each line, no walk of each block on a key.
  The cache of the view keeps the blocks of earlier texts within a limit of memory, not only the
  last render (DOC-26). This moves the write-mode part of 6.4 here. With it D15-3, the model's
  work on each key in the size of the note: the copy of the lines in `fit_written`, the walk of
  `blocks()` and `Change::of` over all lines, and the geometry of all rows (a key in a 300 KB
  prose note: 15.9 ms against 13.4 ms before 6.3a).
- [x] 6.4 The decoration from the cache; annotations (DOC-3, DOC-6, DOC-19 to DOC-24). With it,
  step (g) of 6.1 and the residuals of (e3): the view styles each block from its cache and puts
  together only the rows it shows, so a message in write mode does no work in the size of the
  note (D11-3: 10 ms on 300 KB, release), and the fixed cost of a block (D12-4) is found with a
  profile. 6.1 closed on 2026-12-02: (a)..(e) done with reviews part 1..12; (f) is the
  incremental render of `Kept` (c3); (g) moves here.
  State 2026-12-08: Done: 6.4.1 to 6.4.6 (0.140.36 and the fixes of parts 25 to 28).

## Stage 7: the file writes (WRITE-1 to WRITE-33, FAIL-2, FAIL-7, ADR 0029)

  Design note (survey of 2026-12-04; places in the journal): the blocks of `Kept` keep only the
  text of their rows and drop the inks that W5.1 gave; the view styles each block of the window
  again (`BlockStore`, thread-locals) and syntect runs on the loop (a fence, in `update`) and in
  the open of a code file (every line: R2C-11); the delta diff runs in `update` and in the draw on
  each key (R2C-10); DOC-19..24 have no code. Decision (default, by the approved texts DOC-3,
  DOC-6, TICKET-9, VIEW-7 and plan 4.4/4.3; the user may say otherwise): the geometry and the
  inks of the rows are in the model (MODEL-7 style); the decoration (the highlight kinds of
  code, later the annotations' content) is in the cache of the view, keyed by the hash of its
  input, filled by commands off the loop (`Cmd::Highlight` → the runtime fills the cache → a
  message asks a draw), with no ticket; the view shows plain code until the cache has it. Steps:
  (6.4.1) `Block` keeps theme-free rows; the view colors them for current blocks; a property
  test against `BlockStore` per theme and a golden test of inks; (6.4.2) the live block of write
  mode moves into the model; `BlockStore`, `BLOCKS`, `themed::cached` and the memo kinds of the
  windows go; (6.4.3, the riskiest) the highlight leaves the geometry (light fences; front matter
  wraps by its pieces: keep a rule for it), a command fills the cache with a checkpoint of the
  syntect state every N lines; the open of a code file highlights nothing; (6.4.4) the delta
  diff as a command into the cache; (6.4.5) the geometry made in `update`, the whole-render
  fallbacks leave the view, C5 (`fit::reach` for Top/Bottom makes the first/last screen current
  first); (6.4.6) annotations (DOC-19..24) as rows with no source in the geometry, with a fake
  source in tests. About 1,500-2,000 lines.
  6.4.6 done (under review): annotations are rows of `Kept` (`kept_notes.rs`), counted by every
  row sum; `note` flags in the geometry; `Document::ask_annotations` reserves rows at once with a
  `Latest` ticket and the text version, `annotated` applies only a current answer; the writer holds
  the top row; `off_notes` keeps the cursor off them; a click gives `Cmd::Annotation`; no real
  source yet (a fake in `tests/annotations.rs`). Open questions with defaults (A1-A6): (A1) the
  three acceptance tests are integration tests, not unit tests; (A2) the message of a click is a
  `u64` of the source, passed on as `Cmd::Annotation`; (A3) in a note an annotation shows above
  the whole block of its line; (A4) write mode shows no annotations; (A5) an answer merges, a
  reserved place keeps its size, annotations move with their lines; (A6) default to change: a
  copied selection shall not take the text of an annotation (DOC-19: it is not text).
  Open question for the user (review part 23, D23-1, D23-2; the default holds until the user
  answers): `document.md` names "the colors of inline styles" decoration, and DOC-3 puts the
  decoration in the cache of the view; since 6.4.1 the model keeps the inks of inline styles and
  the code kinds in the rows of its blocks, as the user asked for the transcript ("keep
  formatting metadata outside like what ranges are bold") and as MODEL-7 says for threads only.
  Proposed: (1) MODEL-7 for documents too: "The model of a document shall hold the wrapped rows
  of each block and the ranges of their kinds, and the view shall draw the rows of its window
  from them and shall change none."; (2) DOC-3 and the text of `document.md` keep only the
  highlight of code and the theme as decoration. Default: the code stays as in 6.4.1; the tests
  name MODEL-7 for documents with this note; the texts wait for the user.
  6.4.5 done (under review): the geometry of read mode is made in `update`, incrementally
  (`geometry_make.rs`), with no cells (`model_cells` 5 → 2); the whole-render fallbacks left the
  view (a placeholder before the first fit); `read_area` and `read_key` are cheap; C5 fixed
  (`fit::reach` makes the first or the last screen current). Release: `G` on 100,000 lines of rust
  19.5 → 0.37 ms, a page key 18.9 → 0.24 ms, `G` on the 1.2 MB note 7.9 → 6.2 ms. Screens: 310 of
  332 equal; 16 differ by the C5 fix; 6 of a fence note have the same text with row numbers 2-3
  off (to check). Concern C28: one full run had a SIGABRT "free(): invalid pointer" in
  `document_text::an_open_at_a_line_renders_no_rows_on_the_loop`; not seen again in 15 runs:
  a memory fault in safe code points to a dependency (syntect's regex engine, the pty) or to
  the RAM: the user's RAM runs an overclocked profile with no ECC (User, 2026-12-04), and a linker
  segfault and two rustc internal errors under load did not repeat either; 141 runs of the whole
  binary were clean. Default: a crash under load that does not repeat is not a code defect.
  Again on 2026-12-07 at 0.140.73: one SIGSEGV in
  `text::decor::tests::one_cache_across_edits_gives_the_colors_of_the_whole` (syntect) while a
  critic ran release probes beside it; 5 runs of the test and the next full run were clean.
  Worse on 2026-12-08 04:40-04:50 at load 34-38: a test binary on disk (chat_flows) crashed in
  every test at one code offset until it was linked again (kernel: segfault error 15 at the same
  offset in each process), a syntect test failed with "corrupt deflate stream" of its embedded
  data, and two more runs each had one unrelated crash; `git fsck` was clean and the next full
  run passed. The machine corrupts data in memory under load: the user should test or lower the
  RAM profile. Until then: a red run is repeated, a binary that crashes at once is linked again.
  6.4.4 done (under review): the diff of the delta pane is a command (`Cmd::Diff` on
  `Msg::Frame` while the pane shows, a cheap key of path, base identity, editor version and
  width; one ask in flight); the runtime computes theme-free rows (new hues `AddBg`, `AddEm`,
  `DelBg`, `DelEm`) into `Decor` (the last 4 diffs); the draw shows the old diff until the new
  one comes. Release, a key with the pane open on 20,000 lines: 13.6 → 1.3 ms (changes),
  294 → 1.5 ms (a rewrite). 48 screens equal. `map_line` stays (it maps the cursor through a
  new text in read mode, not on a key).
  6.4.3 done (under review): the geometry carries no syntect state (`Parse.colors`, light
  fences; a code file keeps its language); on `Msg::Frame` the core asks `Cmd::Highlight` per run
  of code in the window (chunks of 64 lines, a hash per chunk); the runtime fills `Decor`
  (`src/text/decor.rs`, owned by the runtime, passed to the draw by reference; no ticket,
  TICKET-9) from the nearest checkpoint; the view puts the kinds on the code rows, plain until
  the answer (DOC-6). Release: the open of a 5,000-line file 0.96 s → 6 ms, of 100,000 lines
  10.8 s → 148 ms; `{` in 300 KB rust 5.6 → 0.17 ms in `update`. 64 screens equal after the
  answers. Left: front matter keeps its highlight on the loop (its wrap needs the pieces); the
  transcript still highlights in `update`; the first jump into a big file parses from the top
  off the loop (20 s on 100,000 lines, plain meanwhile). Concern: a key shows the edited chunk
  and the code below it plain for about 10 ms until the answer — a flash on each key; VIEW-7
  allows "the old result": to the fix round (keep the old kinds of a chunk until the new come).
  6.4.2 done (under review): the live block of write mode is rendered by the model
  (`Kept::live`, `kept_live.rs`; `editor::Msg::Live` when only the cursor line changed); the
  float takes the same fit; `BlockStore`, `BLOCKS`, `themed::cached` and the memo kinds of the
  windows are gone; the draw colors only the rows it shows. 816 screens equal; a key with its
  draw unchanged. A new note with no file was taken for a code file (found and fixed). Concern
  for its critic: `Document::with_live(self)` returns a changed document by value, which the
  counter of changers does not see.
  6.4.1 done (under review): `Block.text` holds theme-free `Row`s; the read and write windows
  color the model's rows for current blocks; `BlockStore` is left for the live block and the
  whole-text fallback. 468 screens equal to before; time unchanged. Concern: the memory of the
  model grows (`Row` is 128 bytes against 24 for a `String`): the 1.2 MB note with a limit of 150
  rows 5.9 → 7.9 MB, all rendered 22.7 → 34.7 MB; DOC-26 counts rows, not bytes. To watch in
  6.4.2/6.4.3: a lighter row (the inks in one shared vector) if the bound must be in bytes.

- [x] 7.1 The writer of the runtime: a queue for each path, the write in place with the backup,
  the base hash, the lock (copy of `src/tea_demo/runtime/safe_file.rs`, `saver.rs`).
  7.1 done 2026-12-04 (under review): `atomic::lock` (flock on the file), `Locked::write` in place
  with `name~` (WRITE-5, 6, 8, 17, 26, 30, FAIL-2, FAIL-7), `BaseHash` (SHA-256) checked under the
  lock (WRITE-10, 13, 15), `runtime/writer.rs` a queue and a thread per path (WRITE-1, 2); other
  ordered commands wait for the writer. Defaults (S7-1..6): (S7-1) the lock is on the file
  itself, a new file is made empty for it; (S7-2) a `name~` that another program left (Emacs)
  blocks the save with a message, as ADR 0029 names `name~` (user may choose another name);
  (S7-3) config and setup still write by temp + rename; (S7-4) `name~` may show in the tree
  during a write (7.2); (S7-5) a file that is not UTF-8 is a conflict, not overwritten; (S7-6) the
  core hashes the base at each write (1-3 ms on 1.2 MB).
  Review (2026-12-04-tea-stage7-part1.md): S71-1 high (a non-UTF-8 file is overwritten: hash the
  bytes), S71-2..5 medium (restore then conflict merges a half file; own readers read without the
  lock; flock on a read-only fd fails on NFS/SMB; `name~` collides with Emacs and vim), S71-6..16
  low. Changed defaults: (S7-1) the lock goes to a lock file outside the user's folder (critic:
  `.zendo/locks/`), which also fixes S71-4, 6, 12; (S7-5, S7-6) the base is the hash of the bytes.
  S7-2 decided by the user (2026-12-07, "do ~~"): the backup is `name~~`, so it does not collide
  with Emacs and vim; ADR 0029 and WRITE-8, 20, 23, 24, 26, 27 and FAIL-2 change with it; the book
  (docs/book/14-file-writes.md) waits for the user's permission.
  Fix review of 3a17a028: S71-1..16 accepted; S71-17..22 fixed in 0.140.48. Limit (S71-19): the
  lock folder is per user (`~/.zendo/locks`), so two users or two HOMEs on one shared folder do
  not wait for each other; WRITE-17 holds for the processes of one user.
  For the user (fix review of 85e6d4a4): this narrows the approved WRITE-17, and the plan is not
  kept on `main`: before the merge the limit needs a lasting place (ADR 0029 or other-writers.md)
  with the user's approval. S71-18 "no fallback to a write with no lock" is also the user's call.
  Fixes (S71-1..16 but S71-5, S71-15): the lock is a lock file `<sha256 of the path>.lock` in
  `Context::locks` (`~/.zendo/locks` in the program, `<root>/.zendo/locks` by default, a folder
  of its own in each test), open read-write; the readers of zendo read under its shared lock
  (`atomic::read`); the base is the hash of the bytes; a file that is not UTF-8 is refused;
  `Cmd::WriteNote.queued` tells the writer what a request was built on.
  State 2026-12-08: Done: 7.1 and 7.1b reviewed (parts 1 to 2 of stage 7).
- [x] 7.1b COMMAND-7 (user, 2026-12-01): a question to the agent waits for the end of the write of
  the note that the same action saves. Today the executor sends the agent command at once on the
  loop thread, while the write goes to the ordered thread: the order of `Commands` only orders the
  queue. Test with a slow fake writer: the prompt goes after the write ends.
  Done 2026-12-07 (under review): the writer numbers each request of a path and answers
  `wait_for(path, n)`; `runtime/agent_gate.rs` holds a `Prompt` of a step that asked for note
  writes until they end (later agent commands queue behind it). Default (C7-1): when the write
  fails, the question does not go; `Msg::QuestionNotSent` ends the turn with "the question did
  not go: the note was not saved".
  Review (2026-12-07-tea-stage7-part2.md): S72-1 medium (a question waits only for the writes of
  its own step; an autosave that runs is not waited for), S72-2..8 low. Fix (default): the core
  names the paths the question reads; the runtime waits for the last request of each path,
  whatever step asked for it. Open for the user (S72-5): C7-1 has no requirement; proposed text
  for COMMAND (id assigned by the user): "If the write of a note that a question reads fails, then
  the system shall not send the question, shall name the note and the failure, and shall put the
  question back into the input."
  State 2026-12-08: Done: 0.140.46, review part 2 of stage 7 (S72-*); C7-1 waits for the user.
- [x] 7.2 The watch and the reload; the conflict as an overlay; the merge (WRITE-12, WRITE-20 to
  WRITE-22); the recovery at the start (WRITE-23, WRITE-27, WRITE-28, WRITE-33).
  7.2 split (survey of 2026-12-07): 7.2a WRITE-24 everywhere, WRITE-33 named (done, under review);
  7.2b recovery + conflict overlay (WRITE-18, 19, 23, 26 waits for the choice, 27, 28, 29; tests
  a_conflict_keeps_both_versions, no_write_while_a_backup_waits, a reconcile test of ADR 0029);
  7.2c watch + reload + merge (WRITE-11, 12, 16 folder watch, 25, 31; tests
  a_change_from_outside_reloads_a_saved_document, a_change_from_outside_merges_with_no_question);
  7.2d WRITE-20 (done 2026-12-07 without the explanation by Claude: the question lists every lost
  change, scrolls, fits 80x24). Open for the user (W20-1): how Claude explains (which session,
  when, what, where, with no agent); proposed default, not built: a key "explain" sends the lost
  changes and both versions as a throwaway job off the loop with the ticket of the question, the
  answer shows in the box, with no agent the box says so. Defaults (W72-1..6): (1) the line of ADR 0029 "the tree, find and git status can
  show name~~" is no longer true: a note waits for the user; (2) until 7.2b a leftover name~~
  shows only through the refused write; (3) every user file that ends in ~~ is hidden; (4) a busy
  file outside the notes reloads the notes at each look while it is busy; (5) the backup of a
  linked open document is beside its target: the look misses it, fixed in 7.2b; (6) WRITE-21 and
  22 (parked in the spec) stay out of 7.2.
  7.2b done 2026-12-07 (under review): a conflict when an outside change meets the unsaved text;
  the file keeps the outside version, `name~~` gets zendo's text; the overlay " two versions "
  (y keeps name~~, n keeps the file, esc later); writes wait while a backup waits; the look
  reconciles backups (start and each change); WRITE-18, 19, 23, 26-29, W72-5; part of WRITE-20
  (3 lost lines, no Claude). Defaults (C72-1..7): (1) a quit before the choice can lose the text
  typed after the conflict (memory and undo only): 7.3 must keep it; (2) the backup of a file
  outside the notes that is not open is found at its next write; (3) a change that does not meet
  the waiting text merges by OT; (4) y after a stopped write replaces the editor text, the edits
  of the wait stay in undo; (5) keys only, no clicks; (6) W72-1 open; (7) a failed backup step
  flashes and the question stays.
  Fixes of the review (part4) in 0.140.57: S74-1..5, 7..13; a three-way merge by lines
  (`src/text/merge3.rs`) replaces the span rule. Open for the user (S74-6, C72-1): a quit while a
  text of zendo waits for a choice drops it after up to 2 s. Proposed requirement (id by the user):
  "If the user quits while a text of zendo waits for the choice of a version and `name~~` does
  not hold that text, then the system shall not quit at the first quit, shall name the file and
  the question in the status bar, and shall quit at a second quit; the exit shall not wait for a
  write that waits for a choice." Changed default (2026-12-07, fix review of ac02922d, S74-20):
  the quit keeps zendo open once with a message whenever a text of zendo is in no file (a choice
  waits, a foreign backup waits), as 6fc01c16 does for a failed write; the second quit leaves.
  The requirement text still waits for the user. merge3 (S74-15 rejected again: 50,942 merges
  where git asks, line loss when a side adds the same line elsewhere): rebuild it as the standard
  diff3 of `git merge-file` (adjacent changes conflict), tested against git in the tests.
  State 2026-12-08: Done: 7.2a to 7.2d (0.140.53, 54, 58, 64), reviews parts 3 to 5 of stage 7.
- [x] 7.3 The exit (WRITE-7). Done 2026-12-07 (under review): `runtime/exit.rs` waits for the writes
  with the limit (2 s) and draws "saving…"; a write that never ends ends the exit at the limit
  and names it; a failed write at the exit keeps zendo open once (the second quit leaves). Open
  for the user (E73-1): config, keymap, doctor, setup and fonts keep temp + rename (they also run
  in the command line, outside the runtime and its lock folder); ADR 0029 asks one function for
  all user data: an exception in ADR 0029, or a later step. Default: keep them. (E73-2) A request
  that never started before the limit is lost, as the spec says; its message shows only in the
  last frame. Default: accept the loss; the message (S76-5) names the files and goes to stderr
  after the terminal is restored. Review (part6): E73-1 is not done until the user decides. `tests/user_data_writes.rs` names the writer. Also (S7-3, S71-15):
  the config and the setup still write by a temporary file and a rename (`atomic::write`); 7.3
  moves them to `Locked::write`, or the user excepts the config files in ADR 0029.
  State 2026-12-08: Done: 0.140.60, review part 6 of stage 7; E73-1 waits for the user.

## Stage 8: the frame writer, the budget, the end (FRAME, BUDGET, FAIL-8)

- [x] 8.1 The writer thread and the measurements (copy of `src/tea_demo/runtime/frames.rs`,
  `telemetry.rs`); `src/tui` is gone; the terminal goes back after a panic.
  State 2026-12-08: Done: 8.1a to 8.1d (0.140.77, 79, 80, 84); `src/tui` is gone.
- [x] 8.2 `keys_change_the_screen_while_services_are_slow` (BUDGET-1) with fakes that answer after
  5 s.
  State 2026-12-08: Done: 8.2a (0.140.85) and the fixes to 0.140.101.
- [x] 8.3 The specifications of the internals get the status `implemented`; `tests/traceability`
  passes with no new gap; `tests/core-baseline.toml` is gone; the milestone has its completion
  record; ADR 0009, 0017, 0024, 0026 get a note where ADR 0028 changes them.
  8.3a (2026-12-08): the doors that only tests used went (`Agent::threads_mut` and
  `Threads::entry` are of the unit tests only, `TabRun.at` is private; the counters of
  tests/core_update.rs skip a `#[cfg(test)]` item). Numbers left, each named in the file: open
  item for the user (C44). `parent_doors` 26: the 25 fields of `App` that the view, the runtime
  and the tests read (private fields need a free function for each reader) and `Agent::board_mut`
  of the fuse test; `model_changers` 1: `BoardLink.turns` of that test; `test_arrange` 2: the fuse
  of the board and a tree with no rows while its scan runs; `frame_reads` 3: `fit::draw`, the
  wrapper of the view; `model_cells` 2: the counter `WALKED` of a test and `Wanted` of the find
  list, which are no models. Default: keep the file with these reasons; it is not deleted.
  8.3b (2026-12-08): 17 of the 21 specifications of `docs/zendo/internals` are `implemented`
  (approved by the user, their acceptance tests and ASRs in tests). New tests with the names of
  the specifications: `a_decision_is_a_command`, `a_key_gives_a_new_model_and_an_order`,
  `the_result_of_a_command_comes_back_as_a_message`, `the_time_comes_in_the_message`,
  `a_field_takes_only_the_latest_answer`, `an_answer_after_a_cancellation_is_discarded`,
  `the_view_calls_no_renderer`, `a_failed_write_keeps_the_text_as_not_saved`. Four stay
  `approved`, each waiting for its scenario tests with fake services (open item C45): `async-io`
  (`a_key_is_handled_while_a_command_runs`, `a_burst_of_messages_gives_one_frame`,
  `a_blocking_call_does_not_hold_the_executor`), `core-and-runtime`
  (`the_runtime_does_only_what_the_core_asks`), `messages` (`each_event_becomes_one_message`), and
  `model` (`a_copy_of_the_model_gives_the_same_screen`: `App` has no `Clone`, and one only for a
  test is a door). Default: they stay `approved` until those tests are written.
  For the user (S81-75): about 30 acceptance tests of the implemented specifications still say
  "not written yet" in their approved text, though the tests exist now; and `internals.md` is
  `implemented` while four of its children stay `approved`. Correction (S81-75): `internals.md` has
  no requirement rows of its own, so nothing tests it; with four children `approved`, it is set back
  to `approved` until they are implemented. The words "not written yet" wait for the user. (C46, S81-70, S81-81, S81-100, S81-101) At the end of the exit limit zendo kills each program
  that its waiter has not reaped, and the group in the foreground of its terminal, read again at
  the end, only while it is in the session of the program and is not the group of the program; a
  stop whose program ended and that has no such group keeps no id. zendo does not kill the group of
  the program: a reaped pid can be given again, and the group holds what a tool keeps, such as a
  server under `nohup`. What survives the quit: a child that ignores the hang-up in the group of
  the program (`nohup cmd &` of a tool, or a command of a shell with `set +m` that ignores it), and
  a job in a group of its own. What ends: the program, and the foreground job of an interactive
  shell. Default: as now. Open for the user (S81-101): should a `nohup` child of a tool outlive
  zendo? Default: yes.
  (S76-55) WRITE-4 says "While a write runs or waits, the status bar shall show it." Outside the
  quit, "saving…" shows only after a write has run or waited 300 ms, so a short write shows no
  sign. Proposed text for the user: "While a write runs or waits for longer than 300 ms, or while
  the quit waits for writes, the status bar shall show it." Default: keep the 300 ms; the text of
  WRITE-4 waits for the user.
  (S81-74, S81-103) TICKET-2: the file tree (`TreeScanned`) and find (`Found`) drop an old answer
  by their own numbers (`pending`, `seq`), not by a shared `Latest` field. Question: is that
  enough, or should both move to `Latest`? Default: keep it; both are named exceptions in
  `each_answer_of_the_runtime_has_a_ticket_or_a_reason`, and `tickets-and-cancellations.md` stays
  as it is. Also: two quick clicks on the files of two steps (`WasRead(Why::Step)`) can open the
  earlier file last. Default: keep it (a named TICKET-1 exception).
  (B4B-1) The notes sync now stages only the changed notes, each under the shared lock of the
  writer, so git never commits a note that a write holds halfway. git can still die by a signal
  (seen as SIGBUS of `git status` on a 1 MB note under constant writes) or by the 10 s limit and
  leave `.git/index.lock`; then each later sync fails until the lock goes. Question: should zendo
  delete an `index.lock` that a git it started left behind? Default: no; NOTESREP-16 and
  NOTESREP-18 retry and report it in the status and in `zendo doctor`.
  (B4B-1 redo) The notes sync now runs git in a private stage, a second work tree of the notes repo
  in `.git/zendo/stage` that shares the index, and zendo itself writes pulled changes into the
  notes under the lock of the writer. Questions: (a) the commit hooks of the notes repo now run in
  the stage, not in the notes folder. Default: accept. (b) The first sync, and the first after
  the user runs git in the notes repo, reads every note once; each read leaves a lock file in
  `~/.zendo/locks`. Default: accept. (c) ADR 0029 and `notes-repo.md` do not describe the stage;
  a note in each waits for the user. Default: no change to the approved texts.
  Round 2 of the redo keeps no state but a mark of a pull in progress: zendo fetches, lands the
  remote changes into the notes under the lock first, and moves the branch only when every note
  has landed. Words for that note: a conflict ends when the user merges in the notes repo (for
  example `git pull`) or gives the note the text of the other machine; and while a write holds a
  note during a pull, `git status` can show the landed remote text as a local change until the
  next interval.
  (B4C-10, B4C-13) To keep the highlight out of `update`: (a) the front matter of a chat message
  shows as a rule and plain lines, not as colored YAML; (b) code in the recap of a note shows
  plain. Each could be colored from the cache, as the fences of the chat are. Default: plain.
  (B4B-50 to B4B-53, round 3 of the sync) The sync starts no rebase of its own: when this machine
  has commits that the remote lacks and the remote moved, the branch gets a merge commit ("notes:
  merge the notes of the remote") instead of a straight line. Default: accept.
  (B4C-21) The front matter of a note now gets its colors from the cache, like code: it shows
  plain until the answer, and a long line of it breaks only at spaces (before, also between the
  pieces of the YAML). Once colored, the colors are as before. Default: accept.
  State 2026-12-08: Done: 8.3a to 8.3d (0.140.111 to 0.140.114); 16 of 21 specifications `implemented` (B4D-7: 8f73963a said 17), four stay `approved` (C45).
- [x] 8.5 The services push their news, and `POLL` goes (ASYNC-1, ASYNC-3; S3-2 of the stage 3
  review): the end of a program, the hook state and the messages of Claude Code, the busy state of
  a shell, the music output, the telemetry flush and the sync label.
  For the user (S81-57): the open question of ATTN-1 in `docs/zendo/attention.md` still says
  that zendo reads the state of a terminal each 0.25 s. Since 8.5b the thread of each terminal
  reads it at most every 100 ms, and tells each change; the question and its number need the
  user's words (an open question of the user, not changed by an agent).
  State 2026-12-08: Done: 8.5a to 8.5c (0.140.104, 0.140.107); `POLL` is gone.
- [ ] 8.4 A review of the whole branch by a critic with a new context, which checks 8.5 too; then
  one commit on `main`.
  Started 2026-12-08 at 3f9d860f. R2 covered the branch up to 44ae58ee; 8.4 covers
  `44ae58ee..HEAD` (143 commits, 532 files of `src` and `tests`). Each commit of it is in a
  completed or open report, or in the review of the merge of the tabs. Parts, each a critic with a
  new context in `.worktrees/critic-s0-84<x>`, for what a review of parts cannot see (the seams,
  tests that later changes made empty, requirements of the internals with no test, dead code,
  the rules of AGENTS.md): (8.4a) the core: `src/core/app`, `core/work`, `core/ui`,
  `core/transcript`, `core/editor`, report `tea-84-core`, IDs B4A; (8.4b) the runtime and the
  services: `src/runtime`, `src/session`, `src/docs`, the writes and the exit (stage 7, 8.1, 8.5),
  report `tea-84-runtime`, IDs B4B; (8.4c) the text and the caches of the view: `src/text`, 6.4,
  W2, report `tea-84-text`, IDs B4C; (8.4d) the tests and the rules: `tests/`, traceability, the
  specifications of the internals, the ratchets, report `tea-84-tests`, IDs B4D. Then the fixes
  and fix reviews until every finding has an accepted outcome or waits for the user by name.
