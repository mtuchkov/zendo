---
status: "completed"
date: "2026-12-08"
scope: "git diff 44ae58ee..3f9d860f, src/core (app, work, ui, transcript, editor, docs, tabs, shared)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the core of the branch `tea-architecture`, 44ae58ee..3f9d860f

Part 8.4a of the final review of the branch before it goes to `main` as one commit. The review
looked for defects that a review of single commits cannot see: the seams between components,
state that two components change, tests that cannot fail, requirements with no real test, and
breaks of the core rules. Each finding has a probe: a temporary test, or a hand mutant that the
whole suite does not catch. Result: one medium defect that a user meets, one medium gap between
a specification marked implemented and the code, three test gaps, and two flaky tests.

## Scope

Reviewed: the diff `44ae58ee..3f9d860f` in `src/core`, with the seams to `tests/` and to the
specifications in `docs/zendo/internals/`, `docs/zendo/panes/tabs.md` and
`docs/zendo/files/files-session-doc.md`. Six hand mutants of seams were run against the whole
suite (`cargo nextest run`): the loads before a write (`src/core/docs/loads.rs`, three mutants),
the texts that a load keeps for writes that wait (`files_state.rs`), the count of row moves of the
laid transcript (`laid.rs`), and the rows that came above a scrolled chat view (`chat_view.rs`).
Five of the six fail tests; the one that survives is B4A-5. Two more mutants were run against the
tests of the tabs (B4A-3, B4A-4).

Not reviewed: the single commits after 44ae58ee one by one (their reviews are in
`.agents/code-reviews/2026-12-0[3-8]-*.md`), and `src/runtime` except where a test of the core
fails through it (B4A-6).

## Findings

| ID    | Severity | Location                                   | Finding                                                                                                           | Requirement              | Outcome |
| ----- | -------- | ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------- | ------------------------ | ------- |
| B4A-1 | medium   | `src/core/app/version.rs:104`              | A rename in the checkout of one agent session renames the tabs and the last document of every session.            | TABS-14, FILES-53        | fixed (00f4c4ed; fix review accepted) |
| B4A-2 | medium   | `src/core/shared/latest.rs:47`             | No component sends the cancel of a replaced or closed request; the specification is marked `implemented`.         | TICKET-6, TICKET-7, TICKET-8 | fixed (00f4c4ed; fix review accepted) |
| B4A-3 | low      | `tests/doc_tabs.rs:449`                    | The test of TABS-19 does not reach the rule; a mutant that removes the rule passes every test.                    | TABS-19, FILES-51        | fixed (00f4c4ed; fix review accepted) |
| B4A-4 | low      | `src/core/app/note_tabs.rs:208`            | The check that a late answer about the file of a tab counts only while that tab is active has no test.            | TICKET-1, TABS-4         | fixed (00f4c4ed; fix review accepted) |
| B4A-5 | low      | `src/core/docs/loads.rs:77`                | The check that only the newest load marks the files of failed writes has no test.                                 | TICKET-1, WRITE-7        | fixed (00f4c4ed; fix review accepted) |
| B4A-6 | low      | `src/runtime/driver_steps.rs:17`           | Two tests of the core fail when a key and a draw take more than 10 ms of real time.                               | RESP-1                   | fixed (ace6a072; fix review accepted) |
| B4A-10 | low     | `src/core/app/link_open.rs:59`, `src/core/app/chip_keys.rs:15`, `src/core/work/mod.rs:162`, `src/core/app/find.rs:112`, `src/core/app/files_msg.rs:115-118` | The root turns the cancel of a component into `Cmd::Cancel` with its `Task` for five of the seven tasks (Link, Chip, Head, Preview, Peek) with no test: a mutant that drops all five passes every test. | TICKET-6, TICKET-7 | fixed (d1d4d310; fix review accepted) |
| B4A-11 | low     | `src/core/app/version.rs:119-120`, `tests/doc_tabs.rs:715` | The fix of B4A-1 limits the rename of the last document of a session (FILES-53) to the sessions whose checkout holds the file, with no test: a mutant that renames it in every session passes every test. | FILES-53 | fixed (d1d4d310; fix review accepted) |

### B4A-1: a rename in one checkout renames the tabs of every session

`rename_session_docs` (`src/core/app/version.rs:104`) takes the key of the document without its
worktree (`doc_key`), then renames each `session_docs` entry with that key, and sends
`Msg::TabsRenamed`, which `src/core/docs.rs:233` applies to the tabs of every session. The
document `docs/b.md` of session 1 is the file `.worktrees/1/docs/b.md`; the document `docs/b.md`
of session 0 is the file of the main checkout. A rename of the first one renames the tab of the
second one, whose file did not move.

Probe (a temporary test in `tests/doc_tabs.rs`, removed): a repository with the worktree
`.worktrees/1`. Session 0 opens `docs/b.md` in a tab. Session 1 opens its `docs/b.md` and renames
it to `z.md` in the tree. On disk, `.worktrees/1/docs/z.md` exists and the main checkout still has
`docs/b.md` and no `docs/z.md`. Back in session 0, the tabs are `["docs/a.md", "docs/z.md"]` and
the open document is `<root>/docs/z.md`, a file that does not exist. The user loses the tab of
`docs/b.md` in session 0, and the pane shows a missing document. TABS-14 and FILES-53 name "each
tab that had the file" and "each agent session that had the file": session 0 never had the
renamed file.

Suggested fix: rename the tabs and the last document only of the sessions whose checkout holds the
moved file (the session of the worktree, or each session with no worktree for a file of the main
checkout), and add the probe above as a test that names TABS-14 and FILES-53.

### B4A-2: no cancel command for a replaced or closed request

`Latest::start` gives the ticket of the request that it replaces "which the caller cancels"
(TICKET-6), and `Latest::cancel` gives the ticket of a request whose subject is gone (TICKET-7).
Every caller drops it: `files_state.rs:211`, `files_tree.rs:162`, `find_msg.rs:160`,
`peek.rs:71`, `link_open_model.rs:36`, `work.rs:67`, `chat_input/chip_view.rs:62` and
`editor/writer_notes.rs:29` take only `.0` or bind the second value to `_`. `Cmd` has no command
that cancels a ticket, and the runtime has no abort handle (TICKET-8): a search in
`src/runtime` finds none. `Peek` ends a held key with `Msg::End` and keeps its request waiting.
The plan moved this gap (R2C-16: "TICKET-6/7/8/10 ... are in no stage of the plan") to stages 7
and 8, but no stage closed it, and `docs/zendo/internals/tickets-and-cancellations.md` has the
status `implemented` since 8f73963a. The open items of `docs/milestones/tea-architecture.md` do
not name it. The screen stays correct (TICKET-3); the cost is work that runs for answers that
nobody takes, for example a preview read for each row that the user passes in find.

Suggested fix: either add a cancel command that each component sends with the ticket that
`start` and `cancel` give, with abort handles in the runtime, or record TICKET-6, TICKET-7 and
TICKET-8 as not implemented in the milestone document and in the note of the specification, with
the question to the user.

### B4A-3: the test of TABS-19 cannot fail for TABS-19

`sync_active_tab` (`src/core/app/note_tabs.rs:51`) keeps a tab whose document is missing only in
the checkout of the session, and opens the shown document in a tab of its own (TABS-19).
`a_tab_of_a_document_missing_in_the_session_stays` (`tests/doc_tabs.rs:449`) never reaches that
branch: after the session key, the pane shows the missing file itself
(`.worktrees/1/docs/b.md`), so the active tab already holds `docs/b.md`.

Probe: the mutant `&& missing_here(app, &d.path) && false` passes `--lib`, `doc_tabs`,
`tab_waits` and `core_update` (1,806 tests). A temporary test that does the same steps and then
opens `.worktrees/1/docs/c.md` from the tree passes on 3f9d860f (tabs `a.md, b.md, c.md`) and
fails with the mutant (the tab of `b.md` is replaced).

Suggested fix: add that step to the test: open another document from the tree while the active
tab is missing only in the session, and check that the tab stays and a new tab holds the other
document.

### B4A-4: the late answer about the file of a tab has no test of its guard

`tab_read` (`src/core/app/note_tabs.rs:208`) drops the answer of `Why::Tab` when the tab is no
longer the active one. `tests/core_update.rs` names this guard as the reason why
`WasRead(Why::Tab)` needs no ticket ("it counts only while the active tab is its file").
Probe: the mutant that removes the guard passes `doc_tabs`, `tab_waits` and `core_update`. Without
the guard, a user who passes over the tab of a missing file to another tab gets "… is not here"
for a tab that does not show.

Suggested fix: a test that shows a tab of a missing file, shows another tab before the answer
comes, and checks that the answer flashes nothing.

### B4A-5: only the newest load marks the files of failed writes, with no test

`seen_failed` (`src/core/docs/loads.rs:77`) returns unless the answer is of the load that waits
(S76-17, S76-22, S76-28). Probe: the mutant that removes the check (`let _ = ticket;`) passes the
whole suite (2,692 tests; the one failure is B4A-6). Without it, an older load that found the
file marks it as there, and a newer load that could not look at it keeps that mark: the text of a
failed write is then not written again at the quit as a deleted file (WRITE-7).

Suggested fix: a unit test in `src/core/docs_tests.rs`: a failed write, two loads asked, the
answer of the first with the file and of the second with no word about it, and the mark of the
second load is the one that stays.

### B4A-6: two tests fail when one step of the test is slow

`Driver::went_to` (`src/runtime/driver_steps.rs:17`) asserts that the time of each message of a
test is not before the last one. `alt_in_10_ms` (`tests/responsiveness.rs:30`) sends a key at
the time `t` with the clock of the machine, then `drawn_at(t + 10 ms)`. When the key and its
draw take more than 10 ms of real time, the draw message is earlier than the last message and the
assertion fails. Probe: on 3f9d860f with the machine loaded by other builds,
`responsiveness every_action_gets_a_time` failed in 4 of 13 runs ("a message of the test goes
before the last one: Some(306.586µs) earlier"), and `telemetry an_action_becomes_one_event`
failed in 6 of 10 runs with the same message. Both pass on an idle machine.

Suggested fix: let the tests take their times from the clock of the driver (`Driver::now` plus
an offset), or let the driver pass the time forward (`pass`) before a message with an earlier
time, so that the result does not depend on the speed of the machine.


### B4A-10: the cancels at the root have no test for five tasks

Location: `src/core/app/link_open.rs:59`, `src/core/app/chip_keys.rs:15`, `src/core/work/mod.rs:162`,
`src/core/app/find.rs:112`, `src/core/app/files_msg.rs:115-118`.

Severity: low.

Requirement: TICKET-6, TICKET-7.

Problem: the tests of 00f4c4ed check the cancel at the level of each component (`Out::Cancel` of
find, of the chip window and of the delta; the tickets of `Peek` and `LinkWait`), and at the root
only for `Task::Notes` (`docs_tests.rs`) and `Task::Marks` (`said_tests.rs`). Hand mutant, all five
at once: `ask_link` pushes no cancel, and `chip_msg`, `work_said` and `find_said` drop
`Out::Cancel`, and `Files` gives no `Effect::Cancel` for `Peek`. The whole suite passes (2715
tests). A root that sends the cancel with the wrong `Task`, or none, is not seen; with the wrong
`Task`, the abort does nothing, or aborts a task of another field that has the same ticket number.

Suggested fix: one test of the root for each of the five: a step that replaces or ends the request
gives `Cmd::Cancel` with the right `Task` and the ticket of the old request.

### B4A-11: the last document of a session in the rename has no test

Location: `src/core/app/version.rs:119-120`, `tests/doc_tabs.rs:715`.

Severity: low.

Requirement: FILES-53.

Problem: `rename_session_docs` now renames `state.session_docs` only in the sessions whose checkout
holds the file. The test `a_rename_in_a_worktree_keeps_the_tabs_of_the_main_checkout` names
FILES-53, but it checks only the tabs and the open document. Hand mutant: the filter
`sessions.contains(session) && d.path == old` changed to `d.path == old`. The whole suite passes
(2715 tests). The mutant `holds` always true fails the test, through the tabs only.

Suggested fix: in that test, check that the last document of session 0 in the state is still
`docs/b.md` after the rename in session 1.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| B4A-1 | 00f4c4ed: `rename_session_docs` renames the tabs and the last document only of the sessions whose checkout holds the file (`holds`); `Msg::TabsRenamed` names those sessions | a critic with a new context that did not write the fix | accepted | The new test `a_rename_in_a_worktree_keeps_the_tabs_of_the_main_checkout` passes, and fails with `holds` always true. A file outside the repo stays in each session; a session with no worktree holds the files of the main checkout. The half of the last document has no test (B4A-11). |
| B4A-2 | 00f4c4ed: `Cmd::Cancel(Task, Ticket)` from each field that replaces or ends a request; `runtime/abort.rs` keeps an abort flag per `(Task, Ticket)`; a cancelled task does not start, and the answer of a running one is dropped | a critic with a new context that did not write the fix | accepted | Every `Latest::start` and `Latest::cancel` of a task gives its old ticket to a cancel; the one that does not (`writer_notes.rs:29`) has no task, as its comment says. The key `(Task, Ticket)` is unique: each field is one instance for the life of the app (`Files`, `Work` in `Docs`, `Find`, `Peek`, `LinkWait`), its tickets only grow, and `Chip` carries the session; only `ComposerMsg::Load` makes a new counter, at the start. So a cancel cannot hit the new request or another field. No flag leaks: each ticketed command goes to a thread or the lane (no service and no gate takes one), and the handle leaves the table in its drop, also after a panic (`guarded`). A cancel is not a command of the lane; the lane skips only a cancelled `LoadNotes` or `FindLink`, which are reads, so no write moves or drops. A dropped answer was old for the core already (TICKET-3). Mutant: `abort` that sets no flag fails both new tests of the executor. The cancels of five tasks at the root have no test (B4A-10). |
| B4A-3 | 00f4c4ed: `a_tab_of_a_document_missing_in_the_session_stays` opens another document from the tree while the active tab is missing in the session | a critic with a new context that did not write the fix | accepted | The mutant of the finding (`&& missing_here(app, &d.path) && false`) now fails the test. |
| B4A-4 | 00f4c4ed: test `a_late_answer_about_a_tab_that_is_not_active_says_nothing` in `tests/tab_waits.rs` | a critic with a new context that did not write the fix | accepted | The mutant that removes the guard of `tab_read` fails the new test. |
| B4A-5 | 00f4c4ed: test `only_the_newest_load_marks_the_file_of_a_failed_write` in `src/core/docs_tests.rs` | a critic with a new context that did not write the fix | accepted | The mutant of the finding (`let _ = ticket;` in place of the check in `seen_failed`) fails the new test. |
| B4A-6 | ace6a072 (the same defect as B4D-1) | a critic with a new context that did not write the fix | accepted | The same defect as B4D-1, fixed in ace6a072 and accepted there. 00f4c4ed does not change it. |
| B4A-10 | - | - | - | New in the fix review of 00f4c4ed. |
| B4A-11 | - | - | - | New in the fix review of 00f4c4ed. |
| B4A-10 | d1d4d310: test `the_root_gives_each_cancel_with_its_field` (Preview, Chip, Head, Peek) in `src/core/app/task_tests.rs`, and `a_second_search_of_a_link_cancels_the_first` (Link) in `tests/tab_waits.rs` | a critic with a new context that did not write the fix | accepted | Each of the five cancels, dropped alone, fails a new test: Link fails `a_second_search_of_a_link_cancels_the_first`; Preview, Chip, Head and Peek fail `the_root_gives_each_cancel_with_its_field` at the assertion of that task. Each assertion checks the `Task` and the ticket of the old request. |
| B4A-11 | d1d4d310: `a_rename_in_a_worktree_keeps_the_tabs_of_the_main_checkout` checks the last document of session 0 and of session 1 after the rename | a critic with a new context that did not write the fix | accepted | The mutant of the finding (`d.path == old` without `sessions.contains(session)`) fails the test at the new assertion (`tests/doc_tabs.rs:751`). |

## Checks run

- Fix review of d1d4d310, in the worktree at d1d4d310: the new tests pass. Hand mutants, each
  alone and restored: the cancel of Link, Chip, Head, Preview and Peek at the root (each killed),
  the rename of the last document in each session (killed). The worktree is back at a clean
  d1d4d310.
- Fix review of 00f4c4ed, in the worktree at 00f4c4ed: `cargo nextest run -j 8 --no-fail-fast`,
  2715 passed, 8 skipped. Hand mutants against the whole suite, each restored: the five cancels at
  the root (survives, B4A-10), the rename of the last document in each session (survives, B4A-11),
  `holds` always true (killed). Against the tests named in the rows: `abort` with no flag, the
  mutants of B4A-3, B4A-4 and B4A-5 (all killed). The worktree is back at a clean 00f4c4ed.
- `cargo nextest run -j 8 --no-fail-fast` on 3f9d860f: 2,691 of 2,692 passed, 8 skipped; the
  failure is B4A-6.
- `cargo test --test traceability -- --nocapture`: passes; no gap of the internals.
- Hand mutants with the whole suite: A (`Loads::before` always false), B (`Loads::written` keeps
  every write), D (`loaded` keeps no text that waits), E (`reconcile` counts no move), F
  (`came_above` always 0) fail tests; C (`seen_failed` without its check) survives (B4A-5).
  Mutants of `note_tabs.rs:51` and `note_tabs.rs:208` survive the tests of the tabs (B4A-3,
  B4A-4).
- The worktree was restored to a clean 3f9d860f after each probe.
