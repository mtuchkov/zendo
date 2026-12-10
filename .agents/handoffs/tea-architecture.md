---
status: "draft"
date: "2026-12-03"
branch: "tea-architecture"
level: "the state of unfinished work for the next agent: what is done, what is next, what to watch"
---

# Handoff: the move of zendo to the core and the runtime (TEA)

This file is a working note of the branch, not project documentation: the last commit of the work
deletes it (AGENTS.md, "Handoffs"). It was brought up to date on 2026-12-02 for a new session: the
session before it grew so long that the chat of zendo, which shows its transcript, stopped
answering (plan W4).

Read this file first. Then read the plan, [tea-architecture-plan.md](tea-architecture-plan.md).

## 0. The next session: acceptance testing (2026-12-09)

The work of the branch is done and checked; the next session guides the user through the manual
acceptance test. Read, in this order:

1. [tea-architecture/acceptance-plan.md](tea-architecture/acceptance-plan.md): the steps, and how
   to guide the user (one step at a time, expected result, requirement).
2. [tea-architecture/acceptance-findings.md](tea-architecture/acceptance-findings.md): the findings
   so far (AT-1 is open). Record each new difference there; fix nothing until the user says so.
3. The section "Hand-off to the user, 2026-12-09" of the plan: what is done, what is deferred
   (stages 3b, 4 and 6 of A6b; the low findings marked "deferred" in the review copies
   `tea-architecture/review-*.md`; MRG-20), and the user's decisions.

State: HEAD a15ff54a, version 0.144.12; `main` (4127f02c) is merged; clippy, 3271 tests and the
doc tests pass. The working tree of the main checkout equals HEAD; the old working tree is saved in
`/tmp/s0-main-wt-backup-1109.patch`. The user builds with `./install-dev.sh` and runs
`./run-dev.sh` (`zendo-dev`, CMD-29: it never upgrades).

Watch:

- Work in the main checkout, on this branch; never `git stash`, `restore`, `reset` or
  `checkout --` in it; never `pkill -f`.
- When the user asks for a fix: a failing test first, then the code; one full check
  (`cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`), one
  critic with a new context; fix only medium and high findings of the critic (the user's rule of
  2026-12-09); bump the version in `Cargo.toml` and `Cargo.lock` for each commit.
- A new requirement needs the user's approval of its text and ID.
- Merging into `main` needs the user. The last commit before it deletes this file, the plan and
  the folder `tea-architecture/` (`tests/handoffs.rs`).
- Answer the user in Russian; files, code and commits in English; no AI attribution.

## 1. The task

The user wants the whole TUI of zendo to keep the rules of `docs/zendo/internals` (ADR 0028,
ADR 0029). The zendo book (`docs/book`) is the architecture. `src/tea_demo` is the example of
each pattern.

The decisions of the user, in the user's words:

- "taking zendo book as architecture and tea-demo as an example i wan to do full zendo
  architecture change to TEA architecture"
- "should be done as one long task with milistones as needed. main must remain stable. but
  entire work is one long session. until done."
- Approach: rework in place, one mechanism at a time. "how - plan it first. it will be one giant
  commit". The end result is one squashed commit on `main`. The plan named version `0.128.0`;
  `main` is at `0.132.0` now, so the commit takes a version above `main` (VERSION.md).
- "work autonomously"
- 2026-11-30, about the remote: "push to public one. to a branch. no prs yet."
- 2026-11-30: "work in the repo checkout", and "start from rebase to main".
- 2026-11-30: the push of the rebased branch (`git push --force-with-lease=tea-architecture:e385989
  origin tea-architecture`; the push needs the user), the experiment with a real Claude Code for
  the bug of section 11, and the version of the last commit come "only after everything else is
  done".

ADR 0028, ADR 0029 and all specifications in `docs/zendo/internals` have the status `approved`.

## 2. Where the work is

| Item | Value |
| ---- | ----- |
| Checkout | the main checkout of the repository, on the branch `tea-architecture` (decision of the user, 2026-11-30); zendo session 0 |
| Branch | `tea-architecture`; `main` merged last by `693cbacd` (2026-12-01) |
| Version | `0.139.290` and up in `Cargo.toml` (each commit raises the patch) |
| Remote | `origin` = `github.com/mtuchkov/zendo` (public). `origin/tea-architecture` is at `e385989c`, about 500 commits behind: the user pushes, not the agent (section 3) |
| Working tree | see "Work in flight" below: run `git status` first |

**Work in flight when this note was written (2026-12-03, about 00:30).** Three agents of the old
session were running. They belong to that session and end with it (a restart of a session stops
them with no notice):

- An implementer of W4.2 and W4.3 (the chat pane draws only the window of the transcript; its
  cursor, selection and `Freeze` work on the window). It works in the main checkout and commits
  nothing. If `git status` shows changes in `src/core/ui/thread*.rs`, `chat_plan.rs`,
  `src/core/app/transcript*.rs`, `chat_view.rs`, `frozen.rs`, `fit.rs` or new tests, they are its
  work: run the checks of section 4; if they pass, read the diff against W4.2/W4.3 of the plan,
  finish it, commit it and send it to a critic; if they fail, finish them. Do not throw them away
  with git (section 3).
- A critic of W4.0/W4.1 (commit `e6fa13df`), writing `.agents/code-reviews/2026-12-03-tea-w4-part1.md`.
- A critic of 6.3(d) and of the fixes of part 21 (commit `4b984960`), writing
  `.agents/code-reviews/2026-12-02-tea-stage6-part22.md` and a "Fix review" section in
  `2026-12-02-tea-stage6-part21.md`; its clone is `/data0/tmp/critic-s0-63d`.

If a report is there and complete, take its findings; if not, spawn a new critic for the same
commit with the request of section 8. Delete a leftover `/data0/tmp/critic-s0-*` clone of this
session (63d, w41, 63e5) when no critic uses it.

zendo runs each agent session with a session number. Session 0 is the session of the main
checkout; another session changes code only in `.worktrees/<number>`. The worktrees of the other
sessions hold other branches: do not touch them, nor their `/data0/tmp/critic-*` folders.

WHEN `main` moves, merge `main` into the branch before more work (the last merge: `693cbacd`).

The notes of the work are in git beside this file:

- [tea-architecture-plan.md](tea-architecture-plan.md): the stages 0 to 8, the side items W1 to
  W4, the design of each step, and the open questions of the user with their defaults.
- [tea-architecture/progress.md](tea-architecture/progress.md): the journal, one entry for each
  finished piece. Its tail is the newest state. Add an entry for each piece that you finish.
- `tea-architecture/review-*.md`: copies of the completed review reports. The folder of the
  reports, `.agents/code-reviews`, is not in git (`.gitignore` covers `.agents/*`): copy a report
  here when it is completed, and add it with the commit.
- `map-*.md`, `float-swap-audit.md`: maps of the code before the move (old).

## 3. Rules that bind you

Read `AGENTS.md` at the root of the repository, and the memory of the user's preferences that
your tool loads. The rules that matter most here, as the user set them by 2026-12-02:

- **Autonomous, no interruptions.** The user's last words on it (2026-12-02): "first include it
  to the plan. then just follow the plan without interruptions and autonomously". Do not stop
  to report or to ask. A question that only the user can answer goes into the plan as an open
  question, with the default that holds until the user answers, and you go on. Status lines
  between steps are fine.
- **Push only by the user.** Do not push. The push of the branch, the experiment with a real
  Claude Code (section 11) and the version of the last commit come after everything else; the
  end result is one squashed commit on `main`, which only the user approves.
- **Zero AI attribution.** No commit message, document, comment or code names an AI agent, a
  model or an AI tool. No `Co-Authored-By` line, also when your tool asks for one.
- **Language.** Talk to the user in Russian. Documents, code and commit messages in English:
  standard technical English, EARS for requirements.
- **Requirements.** A new requirement ID, or a change of the text of a requirement, needs the
  approval of the user (put the proposed text in the plan as an open question). A change of a
  reference only (a test name, a link) needs none.
- **Code.** A source file has at most 300 lines, a function at most 70 (clippy checks length
  and cognitive complexity). Unit tests in `*_tests.rs` beside the code. Tests name the
  requirement IDs. Test-driven: a test that fails first. No new dependency, no new external
  program without the user.
- **Commits.** Follow `.skills/git-commit/SKILL.md`; headers at most 72 characters; check each
  message with `.githooks/commit-msg <file>`. Each commit raises the patch version in
  `Cargo.toml` and runs `cargo update --package zendo -q` (the pre-commit hook checks that
  `Cargo.lock` follows). Give a commit hash to anyone only after you saw it in the output of
  the commit: a hash written before the commit was wrong three times.
- **Git safety.** In the main checkout never run `git stash`, `git restore`, `git reset`,
  `git checkout -- <file>`, nor restore a file with `git show <rev>:<file> > <file>`. To try an
  old version of a file, copy the current one to `/tmp` first and copy it back after.
- **Project structure.** Do not change top-level folders, the folders of `docs/`, or
  `project-structure.toml` unless the user asks.
- **Processes.** Never `pkill -f` with a pattern that also appears in your own command line (it
  kills your shell).
- **Disk.** Check `df -h /data0` before a long build. The `target` folder grew to 465 GB in one
  day; run `cargo clean` at 85% use or when less than 150 GB is free (the user allowed it). An
  agent that builds at that moment builds again.

## 4. How to verify

```sh
cargo clippy --all-targets -- -D warnings
cargo nextest run --no-fail-fast
cargo test --doc
```

- The full suite: about 1,790 tests, 30 to 50 seconds with nextest on a quiet machine after the
  build; the build itself takes minutes after a `cargo clean`. Run long runs in the background
  and wait for their notice; do not build in another shell while they run.
- `tests/core_source.rs` holds the source checks of the core (no IO, no clock, no handle such as
  an atomic in `src/core`, the core does not name the runtime); its ratchets have their numbers
  in `tests/core-baseline.toml`: lower a number in the commit that removes an old pattern.
- `tests/code_size.rs`, `tests/traceability.rs`, `tests/doc_limits.rs` (a document of
  `docs/zendo` has at most 1,000 words) and `tests/user_data_writes.rs` also run in the suite.
- A check of a test: break the code that the test is about (copy the file to `/tmp`, change it,
  run the test, copy it back) and see the test fail. The critics do this for each new test.
- Timing: release builds (`cargo test --release` with a temporary test), the median of many
  keys; the machine is often loaded (load average up to 90), so compare before and after in the
  same run.

## 5. The architecture as it is now

`src/core` is the core: `src/core/app`, `src/core/ui`, `src/core/work` (stage 5, S1). The
notes before S1 name the old paths `src/app`, `src/ui`, `src/agent/work`; the module paths
`crate::app`, `crate::ui` and `crate::agent::work` still work until S13. `src/runtime` and
`src/tui` are the runtime.

### The core

- `App::init(cfg, &UserConfig, at, connect) -> (App, Vec<Cmd>)` (`src/app/new.rs`): no IO.
- `App::update(msg, at) -> Vec<Cmd>` (`src/app/step.rs`): the one input. It sets `self.now`,
  dispatches through `on_input`, `on_disk`, `on_service`, runs `after(timer)`, runs `fit()`, and
  returns `step::finish(app, cmds)`.
- `App::subscriptions() -> Vec<Sub>` (`src/app/sub.rs`): `Disk(Look)`, `Procs(groups)`, `Pty(n)`,
  `Board(BoardWatch)`, `Tree(Scan)`.
- `App::next_wake()` and `App::frame_wait()` (`src/app/wake.rs`): the time of the next timed
  change, and the wait before the next frame of an animation. The core reads no clock.
- `App::draw(f, at) -> Vec<(Rect, Target)>` (`src/app/fit.rs`): the wrapper around the view.
- `Msg` (`src/app/msg.rs`), `Cmd` (`src/app/cmd.rs`): data only.
- The commands of a step live in `Commands` (`src/core/app/commands.rs`), not in the model (S12
  step 2): `update` makes it and passes `cmds: &mut Commands` to each function that asks the
  runtime; the children give their commands as outs (`docs::Out::Cmd`, `agent::Out::LinkAsk`
  and `TermsAsk`, `music::Out::Ask`). `step::finish` joins the parts in the order root, library,
  link, terminals, music, then the send of the board. `step::run` is a step outside a message;
  the driver has `step` (a function with the commands of a step, then settle) and `alone`.
  `the_model_holds_no_command` (tests/core_source.rs) checks it.

### Geometry and the view (stage 4)

- `ui::layout(&App) -> ScreenLayout` (`src/ui/screen.rs`): the root rows, what fills the screen
  (`Base::Hold`, `Base::Terminal(n)`, `Base::Rows`), the panes with their areas, the float.
  Helpers: `panes()`, `pane(Focus)`, `note_area()`, `editor_area()`, `main()`,
  `terminal_size()`.
- Each pane has a pure plan that `update` and the view both call:
  `read_plan` (`src/ui/read_plan.rs`), `write_plan` (`src/ui/write.rs`), `tree_plan`
  (`src/ui/tree.rs`), `delta_plan` (`src/ui/delta_pane.rs`), `chat_places` and `transcript_plan`
  (`src/ui/chat_plan.rs`).
- `App::fit()` (`src/app/fit.rs`) runs at the end of each `update` and corrects the model with
  the same layout and plans: the focus stays on a pane that shows, the terminals get their
  sizes, the reader and the editor keep their cursor in view, the tree, the delta and the
  transcript keep their selection and scroll.
  - No scroll and no terminal size is corrected before the first `Msg::Resize` (`app.sized`).
  - An event of the agent that leaves `layout(self)` equal skips `fit` and sets `unfit`. A key,
    a paste or a mouse message runs `fit` first when `unfit` is set. The transcript keeps a view
    away from its end by itself (`Threads::start`).
- `src/ui/memo.rs`: the cache of the view. `memo(kind, stamp, make) -> Rc<V>` keeps a result
  under the hash of its input in a thread-local store of two generations. The rows of the
  reader, the rows of write mode, the diff of the delta and each message of the transcript use
  it. It makes the double use (update and draw) cheap.
- Each function of `src/ui` takes `&App`. `ui::draw(f, &App) -> Frame` builds a new frame each
  time. `ui::draw_over` draws the float layer.
- Accessors of the core that replace reads of the old frame: `shown()`, `written()`,
  `text_width()`, `words()`, `view_height()`, `visible()`, `input_width()` (all in
  `src/app/fit.rs`).

### The mouse (stage 4)

- `src/app/target.rs`: `Target` names each element that the mouse can use. `Pointed` is a mouse
  event for the core: the kind, the modifiers, the elements under the pointer (`Under`: the
  target, the position inside it, its size), and for a drag or a release the way from the press.
- `src/ui/hits.rs`: `Frame::hits()` turns the places that the view recorded into targets, the
  lower ones first.
- `src/runtime/pointer.rs`: `Mouse` keeps the hits of the last frame and turns a terminal mouse
  event into `Msg::Pointer`. `screen_text` reads the text of a selection from the last frame.
- The core gets no coordinate of the screen. A `Selection` is in the cells of its region
  (`Selection::at(origin)` places it in a frame). A pane edge drag changes the width that the
  pane had at the press.
- The copy of a mouse selection: the release gives `Cmd::ReadScreen(Selection)`, the runtime
  answers `Msg::ScreenText`, and `App::clip_out()` gives `Cmd::Copy` at the end of `update`.

### The runtime

- `src/runtime/executor.rs`: a lane thread for the commands in order (`Cmd::in_order()`), a plain
  thread for each other command. Results come as `Msg` through an unbounded channel.
- `src/runtime/perform.rs` and `perform_files.rs`: the IO of each command. `Context` holds the
  root, the opener and the map of new notes that got a different file name.
- `src/runtime/services.rs`: the find worker, the agent process, the terminals, telemetry, the
  music player.
- `src/runtime/sources.rs`: one thread for each subscription; a source tells only a change.
- `src/tui/mod.rs`: the loop. It draws only when something changed, sends `Msg::Resize` before
  a draw when the size differs, keeps the last frame and its hits (`Shown`), sends `Msg::Drawn`
  after a draw, and sleeps until `next_wake()`.
- `src/runtime/driver.rs`, `driver_steps.rs`, `driver_screen.rs`: `Driver`, the runtime of the
  tests. It does commands inline and has no source threads. Helpers that tests use: `send`,
  `send_at`, `tick()`, `look()`, `draw`, `settle_quit()`, `terminal_text(n)`, `clip()`,
  `take_clip()`, `screen()` (the places of the last frame by kind), `place_of(&Target)`.

## 6. Status of the stages

| Stage | Content | Status |
| ----- | ------- | ------ |
| 0-4 | The net, messages and time, commands, subscriptions, layout | done; reviews completed |
| 5 | Components, overlays, keymap, `src/core` | done except S13b (the doors of `App`, large, deferred), the rest of the S13a `arrange` lines, the `model_changers` residue, and the stage review |
| 6 | The document (DOC-1 to DOC-26) | 6.1, 6.2, 6.3 done (6.3(d) `4b984960` under review, part 22); 6.4 (decoration from the cache, annotations) not started |
| W1 | Moves of zendo's worktree | done |
| W2 | The text of a step whose line is gone (ACT-14, INTER-15) | not started; texts approved (plan) |
| W3 | The scroll of the file tree (FILES-88..90) | done; open questions T-9, T-12 of the user |
| W4 | The transcript draws only the visible part | W4.0, W4.1 done (`e6fa13df`, under review); W4.2, W4.3 in flight; W4.4, W4.5 left |
| 7 | File writes in place with a backup (ADR 0029) | not started |
| 8 | Frame writer, budget, the end | not started |

What the user gets from stage 6 so far: a key in write mode costs 0.2 ms on a note of 326 KB
and of 1.3 MB alike (it was 7-20 ms), a typed key with its draw about 1 ms; read mode draws the
window of the model (the first draw of a large note 1-2 ms, was 28-40 ms); a code file keeps a
highlight state per line (a key on 300 KB of rust about 1-4 ms, was seconds); the open is one
command off the loop with a shimmer.

Over the budget of 8 ms, recorded in the plan (6.3, "After the fixes of parts 18-20"): a `{` in
a 300 KB rust file (about 13 ms: syntect parses one screen of lines), `G` in read mode on a
327 KB note after the open or after an edit at the top (40 ms: the gap walk; 6.3(d) part 2), the
first key that opens a fence (12 ms: the word pass of the tail; open question D18-7), and the
open of a 300 KB rust file (1.3 s in the runtime; 6.3(d) part 1).

## 7. What to do next, in this order

**2026-12-08:** the order of now is the section "State on 2026-12-08" of the plan; the text
below is of 2026-12-03 and kept for its notes.

**Changed on 2026-12-03** (the plan, "Order of the work from 2026-12-03", and the entries R1,
R2): W4.0 to W4.4 and the review milestone R1 are done; the order is now W4.5, R2 (the review of
the whole branch, also the review of stage 5), S13b with the rest of S12, 6.4 with 4.4, W2,
stage 7, stage 8. The list below is the order of before, kept for its notes.

1. **Settle the work in flight** (section 2): the W4.2/W4.3 changes in the working tree, the
   reviews of `e6fa13df` (W4 part 1) and of `4b984960` (part 22 and the fix review of part 21).
   Fix their findings (TDD), commit, and send each fix to a critic until every finding has an
   outcome that a critic accepted; then set the outcomes, copy the reports here, commit.
2. **W4, the transcript** (plan W4, the design W4.0..W4.5): after W4.2/W4.3, W4.4 (the model:
   a map from the tool id to its item, the indexes of the open tools and the open question,
   counts for `background` and `names`, no insert at the front) and W4.5 (the chunks of a replay
   join one item each). Measure with the ignored probe
   (`cargo test --release --lib thread_probe -- --ignored --nocapture`): the goal is 8 ms a cycle
   on 5,000 items / 5 MB. Numbers so far (release): a streamed chunk with its draw 846 → 203 ms
   after W4.1, a key in the chat input 2,704 → 499 ms; the first draw renders all items (8 s).
3. **6.4**, the decoration from the cache and the annotations (DOC-3, DOC-6, DOC-19 to DOC-24),
   with the over-budget notes of section 6.
4. **W2** (ACT-14, INTER-15: the text of a step whose line is gone; approved texts in the plan).
5. **Stage 5 remainders** (S13b, S13a, `model_changers`) and the stage 5 review.
6. **Stages 7 and 8** (plan; notes below).
7. Then, by the user only: the push, the experiment with a real Claude Code (section 11), the
   squash and the version.

**Open questions of the user** (in the plan, with the defaults that hold): W3 T-9 (the form of
FILES-90) and T-12 (`-`, `+`, `h` on a hidden tree row act at once); 6.3 D18-7 (the word count of
the tail is exact at once); W4 (a requirement that the transcript renders only its visible part;
the work goes on under BUDGET-1).

**Watch the agents.** When you wait for background agents, arm a Monitor that fires when no file
of `src`, `tests`, `.agents/code-reviews` or the critic's clone changed for 20 minutes and no
`cargo|rustc|nextest` runs. Their output files are not updated while they work: do not watch
those. A restart of the session stops them with no notice.

**How the work was run (worked well; keep it).** The main session plans, writes the plan
entries and the journal, commits, and keeps the reviews. Each part goes to an implementer agent
with a brief: the goal, the plan entry and the requirement IDs to read, the commits to read with
`git show`, the facts of a survey, the rules (no commit, TDD, the full checks, no questions:
keep today's behavior where a choice is the user's), and a report of at most 600 words with
measurements. Then the main session runs the checks itself, bumps the version, commits, and
spawns a critic with a new context (a clone under `/data0/tmp/critic-s0-<name>` with its own
`CARGO_TARGET_DIR`, deleted after; the commit and the places to look at, not your conclusions;
"reproduce each defect with a failing probe"; the report in `.agents/code-reviews/`). The fixes
of a review go back to an implementer (the same one, with `SendMessage`, keeps its context), and
each fix goes back to the same critic until it accepts. Two implementers never work in the main
checkout at once on overlapping files; a critic in its clone does not disturb them. A survey of
code that you do not know goes to an Explore agent first.

Notes for stages 7 and 8 (unchanged): stage 7 copies `src/tea_demo/runtime/safe_file.rs` and
`saver.rs` (today `Cmd::WriteNote { path, body, base, new }`, a change from outside comes back as
`Msg::NoteOutside`); stage 8 replaces the 250 ms poll of the services with pushed events (S3-2 of
the stage 3 review) and copies `src/tea_demo/runtime/frames.rs`. Set a specification to
`implemented` only when its acceptance tests exist; `docs/milestones/tea-architecture.md` is a
draft for the user.

The acceptance tests that the specifications of `docs/zendo/internals` name and that do not exist
yet: run `cargo test --test traceability -- --nocapture` for the list. Of
`document/document-edits.md` (revision 2): `a_document_of_each_size_opens_through_one_command`,
`an_open_fence_parses_only_the_visible_part` and `a_closed_fence_keeps_the_rows_of_the_tail` are
in `tests/document_text.rs` (the second half of the second, DOC-25, with 6.3(d)).

## 8. The reviews

All reviews up to stage 6 part 20, W3 (`tree-scroll`) and the merge of `main` are `completed`;
their copies are in `tea-architecture/review-*.md`. The last ones of stage 6:

| Part | Plan step | Commits | Outcome |
| ---- | --------- | ------- | ------- |
| 13, 14 | 6.2 a, b, c | 91d75606 .. daa0c6e7 | completed |
| 15, 16 | 6.3 a, b, c | 29b76910 .. c080e66f | completed; D15-3, D16-8, D17-5 skipped to 6.3 e5/d |
| 17 | 6.3 e1 | 507639db, b807acc5 | completed |
| 18, 19, 20 | 6.3 e2, e3, e4 | 309f897e .. 55d668b3 | completed; D18-7 open question; D20-2 skipped (over budget) |
| 21 | 6.3 e5 | d05a6196 | findings D21-1..4 fixed in 4b984960; the fix review in flight |
| 22 | 6.3 d | 4b984960 | in flight |
| W4 part 1 | W4.0, W4.1 | e6fa13df | in flight |
| tree | W3 | 77449d7d .. e6ae85c4 | completed; T-9, T-12 open questions |

Expect each re-check to find a defect near the fix: most parts needed two or three rounds. Ask
the critic to say at the end whether every finding has an accepted outcome; then set the
outcomes and the status `completed`, copy the report here, and commit.

## 9. Lessons from the work

- **A test that changes the model with no message.** Many tests change a field of the model
  directly and then draw. `Driver::draw_at` therefore sends `Msg::Resize` when the size differs,
  calls `fit()`, and settles the commands before the draw.
- **A returned command list must not be dropped.** `core().update(..)` returns the commands. A
  test that ignores them loses a scan or a write that the model then waits for.
- **The model knows no terminal size before the first `Msg::Resize`.** Correcting scroll or
  terminal sizes for the default 80 by 24 broke the place where the user left a document and the
  output capture of a shell. Keep new corrections behind `app.sized`.
- **Facts of the disk are up to one second old.** The model learns of files through looks
  (`Msg::DiskSeen`) and loads. A test calls `a.look()` after it changes a file. A new note whose
  name a file has gets a free name from the runtime (`Msg::NotePlaced`).
- **Looks have numbers.** `Look.number` and `Seen.number` let the model ignore an older answer
  and follow a session only at the answer of the look that asked about its paths.
- **Input waits for the clipboard.** After the paste key, keys, pastes and mouse events are kept
  (`src/app/held.rs`) and play after the answer, or after two seconds.
- **The reader thread of a terminal gives way to the loop** on the lock of its screen
  (`src/session/screen.rs`); without it a flooding program starved the loop.
- **A file of 300 lines is close.** `mouse.rs`, `driver.rs`, `tui/mod.rs`, `chat.rs`,
  `perform.rs` and `thread.rs` are near the limit. Split by topic when you add code.
- **Clippy is strict.** It fails on a large enum variant, a large `Err`, `Some(x).filter(..)`,
  `&*x`, `chunks_exact` with a constant, and `drop` of a reference.
- **The machine can be loaded.** Builds and tests ran five times slower when other programs used
  the CPU. A slow test is not a regression by itself; time one test alone before you conclude.
- **The views draw from the model now.** `Kept` (src/text/markdown/kept*.rs) holds the blocks of
  a document with the state at each block start; a block is current only when its state chain
  is current and it was wrapped at the current width; past a limit the blocks are stale (old
  rows) or raw (one row a source line). `fit_model` renders the stale blocks of the window
  before a draw (DOC-25) and `fit::reach` renders the rows a move reaches before it moves; the
  write and read windows (`ui::write_window`, `ui::read_window`) style blocks through
  `BlockStore` (thread-local, one for the pane, one for the float). A bug in this area usually
  shows as rows that are never shown, a cursor that lands on another line, or a word count that
  differs from the whole render: the critics compare screens with the commit before the windows.
- **Keys of a cache must name one text.** The memo of the view is thread-local and tests run
  several apps in one thread: a key of the version alone collided (part 17). Keys use the app's
  identity (`App.identity`, from `runtime::app_identity`), the float number, the path and the
  version.
- **An interruption of the user stops the background agents** of the session; they cannot be
  resumed. Spawn them again with the same brief.

## 10. Files to read first

1. `AGENTS.md`
2. `tea-architecture-plan.md` beside this file (the entry of the step you work on and the open
   questions), then the tail of `tea-architecture/progress.md`
3. `docs/zendo/internals/internals.md` and the child for your step; for stage 6
   `docs/zendo/internals/document/document-edits.md` (revision 2)
4. `docs/architecture/decisions/0028-a-core-that-decides-and-a-runtime-that-does.md`
5. The core: `src/core/app/step.rs`, `fit.rs`, `fit_model.rs`, `msg.rs`, `cmd.rs`; the document:
   `src/core/editor/geometry.rs`, `src/text/markdown/kept.rs` and its siblings; the views:
   `src/core/ui/write_window.rs`, `read_window.rs`, `read_plan.rs`, `write_shown.rs`
6. The runtime: `src/runtime/perform.rs`, `perform_files.rs`, `driver*.rs`
7. Tests: `tests/core_source.rs`, `tests/document_text.rs`, `tests/page_moves.rs`
8. `src/tea_demo` for the pattern of the stage that you work on

## 11. Open bug: a message from the chat did not reach a Claude Code session in a terminal

Reported by the user on 2026-11-30. Not investigated and not fixed.

**What the user saw.** The user sent a message from the chat input of zendo to an agent session
whose Claude Code runs in a terminal of zendo ("pty mode", not the native agent session). The
Claude Code session did not see the message. The message was dropped with no sign of a failure.

**The message.** It was one chip of the kind "Text from this chat": a quote of three lines, each
with `> ` at its start, in the marks `⟦` and `⟧`:

```text
⟦Text from this chat:
> I need it to be part of the repo. maybe create handoffs in the
>    project structure. add a check that in main it is always empty.⟧
```

**The build.** The installed zendo of the user: `zendo 0.126.15 (0e516e2, local)`. It is older
than this branch, so the bug is not from the move. The code path is nearly the same on the
branch, so the bug is most likely on the branch too.

**The code path.**

- `App::send_to_cli` (`src/app/cli.rs`): takes the message of the chat input, puts each chip at
  its place (a text chip as `⟦` its text `⟧`; CLAUDE-57, CLAUDE-59, CLAUDE-60), and calls
  `self.cli.paste(n, &text, true, true)`.
- `Terminals::paste` (`src/app/terms.rs`) gives `Cmd::Term(TermCmd::Paste { n, text, soft,
  submit })`; `Services` (`src/runtime/services.rs`) calls `Sessions::paste`
  (`src/session/mod.rs`), which writes to the PTY of the session.
- The chat then shows the question and the line "sent to Claude Code; it queues the message
  while it works", and adds the text to `Thread.sent_to_cli`. Nothing checks that Claude Code
  got it.
- The hook of Claude Code reports each prompt (`Message::Prompt`, `src/app/cli.rs`), and the
  entry leaves `sent_to_cli` when the prompt comes back (CLIMSG-4).

**Not known.** Whether Claude Code worked or waited at that time; whether the session was on the
full screen or in the chat pane; whether a message of plain text is dropped too; whether the
text reached the input of Claude Code and only the submit was lost.

**Ideas to check, none verified.**

- A message that is only a chip with new lines: `soft` makes each new line an `alt-enter`, and
  the submit `enter` can come before Claude Code took the paste.
- The first character `⟦`, or a line that starts with `>`, in the input of Claude Code.
- Claude Code in a state that takes no prompt (a permission question, a menu).

**What a fix needs.**

1. A test that fails first: `tests/cli_messages.rs` and `tests/handoff.rs` run a mock of Claude
   Code in a PTY; send a message of one multi-line text chip from the chat, and check that the
   session gets the prompt.
2. A sign for the user when a message does not arrive. Today the model says "sent" at once. An
   entry that stays in `sent_to_cli` with no prompt from the hook after a time limit is a
   message that did not arrive: the chat can say so and keep the text. No requirement covers
   this, so the fix adds one to `docs/zendo/cli-messages.md` (AGENTS.md, "Failure
   requirements").
