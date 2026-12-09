---
status: "completed"
date: "2026-12-07"
scope: "branch tea-architecture, plan item 7.3 (the exit, WRITE-7): 6fc01c16 (parent a42a9cc2)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 7.3, the exit waits for the writes within a limit

The review covers 6fc01c16. The commit moves the wait of the exit into `runtime/exit.rs`: `leave`
takes the answers of the writes of documents and draws after each one, up to `EXIT_LIMIT` (2 s);
`end` gives the commands in order the rest of the limit, names on the screen a command that did
not end and calls `Executor::give_up`, so that the drop of the executor does not wait for it. A
write that fails while the quit is asked keeps zendo open once (`Writes::exit_stopped`), and the
status bar shows "saving…" while writes wait. The checks pass. Many writes, a slow disk, a write
that never ends and a failed write in the note pane behave as the plan says. The review found
these problems:

- Medium: with the float open, the quit closes the float before its write answers. A write that
  fails at the exit keeps zendo open and asks the user to copy a text that no editor holds (S76-1).
- Low: the exit with a write that never ends takes 4 s, twice the limit (S76-2). The stop holds
  once in a run, not once for a quit (S76-3). "saving…" does not show behind a message, a loading
  document, the question of a file, the full-screen terminal and the hold screen (S76-4). The
  message at the limit names no file and goes with the alternate screen (S76-5). The stay comes
  after the steps of the quit (S76-6). A write that the exit gave up runs beside the last sync of
  the notes (S76-7). The wiring in `tui::leaves` and the message have no test (S76-8).

## Scope

Reviewed: the whole diff of 6fc01c16: `src/runtime/{exit,executor}.rs`, `src/runtime/exit_tests.rs`,
`src/tui/mod.rs`, `src/core/app/{files,writes,writes_msg}.rs`, `src/core/ui/status.rs`,
`tests/user_data_writes.rs`, the edit of `file-writes.md` and the plan entry 7.3 with E73-1 and
E73-2. To follow the paths, also read: `src/runtime/{lane,writer}.rs`, `src/main.rs` (the order of
the end), `src/tui/panic.rs`, `src/core/app/{cli,input,float,background}.rs`,
`src/core/ui/mod.rs`, `src/core/status.rs`, `src/setup/sync/git.rs`, ADR 0029, `failures.md`, the
part4 finding S74-6.

Not reviewed: the book; `src/tea_demo`; a run in a real terminal (the probes drive `leave` and
`end` with the executor and a fake or slow disk, and draw with `TestBackend`).

Probes, all outside the commit and removed after the review (`src/runtime/exit_probe_tests.rs`, an
executor with a fake disk; `tests/probe_c27.rs`, the driver on real files):

- A write that never ends, the exit as `tui::leaves` runs it: `leave` 2.00 s, `end` 2 ms, the drop
  of the executor 2.00 s, 4.00 s in all (S76-2). The first frame shows "saving…"; the last one
  "zendo ends before the write of a document ended".
- 200 writes of 200 paths, each 50 ms on the disk: the exit ends after 376 ms with 201 frames; no
  write waits.
- A held write (a backup waits, then a save of the same note): see "The quit with a held write".
- A failed write at the exit, then a good write, then a later quit with a failed write: the first
  exit stays, the later one ends with "not saved: no room" in its last frame (S76-3).
- The float open with text, the quit key of the float, a disk that fails: zendo stays, the float is
  closed, the pane is empty, the screen does not show the text, and the status bar says "copy the
  text" (S76-1). The same with the driver on real files (`tests/probe_c27.rs`): `n`, a title and a
  line, a notes folder with the mode 0555, `ctrl-q`: "not saved: 2026-12-07-float-title.md:
  Permission denied (os error 13) · zendo stays open: copy th…", the float closed, the text on no
  part of the screen, and no file made.
- A message flashed before the quit: the first frame of the exit shows the message, not "saving…"
  (S76-4).

Checked with no finding:

- A failed write in the note pane in write mode: the text stays in the editor, marked as not
  saved; the status bar says why; the second quit saves again (WRITE-7, "one more try") and leaves
  when that write fails too, or when it passes.
- The quit paths: `input::quit`, the quit of an overlay, of the theme picker, of read mode, of the
  upgrade and of the background question all reach `settle_quit`, whose `quit_now` saves the
  document in write mode. The quit of the float saves the float in `close_float`.
- Many writes: the writer has one queue for each path and keeps only the last request (WRITE-2),
  so the exit waits for the slowest path, not for the sum.
- The terminal: the normal end returns from `run`, the executor drops, and `main` drops `Restore`;
  the stay path does not leave the loop. A panic of the loop gives the terminal back in the hook
  (FAIL-8). `kill -9` during a write in place leaves `name~~` (FAIL-7), which the next start
  reconciles (WRITE-23). zendo has no handler for `SIGTERM` or `SIGHUP`, before and after the
  commit: such a signal ends the process with no wait and no restore (FAIL-8 names an error or a
  panic only).
- No hang in the normal path: `leave` ends at the limit, `end` gives up; for the extra time of the
  drop see S76-2.
- `tests/user_data_writes.rs`: the comment names the writer of the runtime; `OWN` keeps 19
  entries, and the check still passes.
- Code limits: `exit.rs` 53 lines, `executor.rs` 234, `tui/mod.rs` 268, `files.rs` 290; clippy
  is clean. The tests name WRITE-7, WRITE-3 and FAIL-1; all are in tables.

### The quit with a held write (S74-6, unchanged)

The user's open item S74-6 stays as it was; this commit only adds the frame. A backup waits for the
choice, and the user saved text after the conflict. The quit saves again, and the writes hold that
text too. `leave` draws one frame with "saving…" and then waits the whole 2.0 s, because a held
text gets no answer. At the limit the exit ends. `end` says nothing, because no command runs in the
lane or the writer. The file keeps the version from outside, and `name~~` keeps the text of zendo
from the time of the conflict. The text typed after the conflict is in no file, and no message says
so. The next start finds `name~~` and asks the question again with those two versions.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| S76-1 | medium   | `src/core/app/float.rs:80-83`, `src/core/app/files.rs:130-138` | With the float open, the quit closes the float before its write answers: a write that fails at the exit keeps zendo open with "copy the text", but no editor and no part of the screen holds the text, and the second quit loses it. | WRITE-7, WRITE-3 | fixed (e2a9ab22; fix review accepted) |
| S76-2 | low      | `src/runtime/executor.rs:218-220` | The drop of the executor calls `finish(EXIT_LIMIT)` before it reads `given_up`: an exit with a write that never ends takes 4.0 s, twice the limit, with the last frame frozen; the test bound (5 s) does not see it. | WRITE-7 | fixed (7635fbfd; fix review accepted) |
| S76-3 | low      | `src/core/app/writes.rs:59-61`, `src/core/app/files.rs:134` | `exit_stopped` is never cleared: after one stop, every later exit of the run ends at a failed write with no stop, and its text is lost. | WRITE-7, WRITE-3 | fixed (f9063226; fix review accepted) |
| S76-4 | low      | `src/core/ui/status.rs:38-41`, `:205-208`, `src/core/ui/mod.rs:131-140` | "saving…" shows only on the right side of the status bar with no message: a message of the last 4 s, a loading document, the question of a file, the full-screen terminal and the hold screen hide it for the whole exit. | WRITE-7 | fixed (e2a9ab22; fix review accepted) |
| S76-5 | low      | `src/runtime/exit.rs:43-49` | The message at the limit names no file and shows only in the last frame of the alternate screen, which the restore of the terminal clears. | FAIL-6, WRITE-7 | fixed (e2a9ab22; fix review accepted) |
| S76-6 | low      | `src/tui/mod.rs:254-263`, `src/core/app/cli.rs:152-161`, `:207-216` | zendo stays open after `settle_quit` already did the quit: the sessions and the background processes got their stop, the board its unbeat, the visit and the counts their end. | FAIL-1 | fixed (e2a9ab22; fix review accepted) |
| S76-7 | low      | `src/main.rs:181-186`, `src/runtime/executor.rs:202-206` | A write that the exit gave up still runs while `main` does the last sync of the notes, whose `git add -A` can take the note half written. | WRITE-7, FAIL-7 | fixed (e2a9ab22; fix review accepted) |
| S76-8 | low      | `src/tui/mod.rs:258-266`, `src/runtime/exit_tests.rs` | The wiring of `tui::leaves` (the stay, the rest of the limit) and the message at the limit have no test: three mutants survive. | WRITE-7 | fixed (e2a9ab22; fix review accepted) |
| S76-9 | low      | `src/runtime/exit.rs:35-42`, `src/core/app/cli.rs:207-210` | The steps of the quit run after `leave` now, and `quit_now` saves the editor again: each quit in write mode writes the text twice, the second write gets only the rest of the limit, and nobody reads its answer. A slow write turns a finished exit into a give-up; a failure of that write is lost with no message. New in the fix review of e2a9ab22. | WRITE-7, FAIL-1 | fixed (f9063226; fix review accepted) |
| S76-10 | low     | `src/runtime/executor.rs:217-225`, `src/main.rs:186-191` | The drop of the executor now gives up at the limit on a way out with no exit (an error of the draw), but `given_up` stays empty: the last sync of the notes runs beside a write that may still run (S76-7 on that path). New in the fix review of e2a9ab22. | WRITE-7, FAIL-7 | fixed (7635fbfd; fix review accepted) |
| S76-11 | low     | `src/runtime/executor.rs:186-212`, `src/runtime/lane.rs:1-4`, `:112-145` | `Executor::wait` and `Lane::wait` have no caller now, and the docs of `finish`, `Lane::close` and the lane module still say that no change is lost for the limit and that the caller calls `wait`. New in the fix review of e2a9ab22. | - | fixed (7635fbfd; fix review accepted) |
| S76-12 | medium  | `src/core/app/conflict.rs:93-95`, `src/core/app/files.rs:156`, `src/core/editor/writer_active.rs:145-147` | A write that fails after the user left write mode is not tried again at the exit: the quit saves only in write mode, `NotWritten` marks no editor in read mode (`dirty` stays false), and the next quit ends with `Ends(None)`, no write and no stop: the text is lost. Not brought by f9063226 (the same at b7566102), found while checking its claim "no failed write is lost at an exit". | WRITE-7, WRITE-3, FAIL-1 | fixed (5ea955dd; fix review accepted) |
| S76-13 | low     | `src/runtime/exit_tests.rs:13`, `:289` | `the_quit_saves_once_before_the_wait` counts the writes in the static `WRITES`, which each test of the module that uses `disk` also counts: under `cargo test` (threads in one process) it fails each time (5 of 5 runs). New in the fix review of f9063226. | - (AGENTS.md: tests run in parallel) | fixed (7635fbfd; fix review accepted) |
| S76-14 | medium  | `src/core/app/writes.rs:164-169`, `src/core/app/conflict.rs:105-107` | A failed text in `Writes::unsaved` is no waiting write: a change of the file from outside after the failure loads into the library and the editor, and the quit then writes the stale failed text over it, with no merge, no backup and no question. The version from outside, which the screen shows, is lost. Brought by 7635fbfd. | WRITE-12, WRITE-18, WRITE-10 | fixed (5ea955dd; fix review accepted) |
| S76-15 | high    | `src/core/docs.rs:171-175`, `src/core/app/writes.rs:164-169` | The retry of a failed write of a file that exists writes on the wrong base: the library took the failed text as the text of the file (`HasText`), and `failed` drops `waiting.disk`. The runtime then sees a change from outside, and the merge with the failed text as its base gives the old file: the editor takes the old text, the user's words go with no message, and the quit ends. The same for a second save in write mode. Not brought by 7635fbfd, but its retry at the quit does not work because of it. | WRITE-3, WRITE-7, FAIL-1 | fixed (5ea955dd; fix review accepted) |
| S76-16 | low     | `src/core/app/conflict.rs:105-106`, `src/core/app/writes.rs:89-91`, `src/runtime/exit_tests.rs:389-420` | The claims of the fix of S76-12 have no test: mutants Q3 (a deleted document is written again) and Q4 (a rename does not move the failed text) pass the whole suite, and the test of the retry uses the fake disk, which writes with no check of the base, so it does not see S76-15. New in the fix review of 7635fbfd. | WRITE-7 | fixed (5ea955dd; fix review accepted) |
| S76-17 | low     | `src/runtime/perform_files.rs:8-10`, `:58`, `src/core/app/conflict.rs:107-108` | The open default of 5ea955dd is not what the code does: a document that another program deletes (or whose folder it moves) after a failed write is created again at the quit, at its old path, with no question and no message. The base check lets a missing file through. No text is lost, but the delete is undone and, after a move of the folder, the user's words land in a folder that is not there any more, beside a copy with the old text. New in the fix review of 5ea955dd. | WRITE-7, WRITE-10, FAIL-1 | fixed (33e4d2cb; fix review accepted) |
| S76-18 | low     | `src/core/app/conflict.rs:107-108`, `src/core/app/files.rs:87-88` | The retry of a failed new note at the quit goes with `new: false`: when a file of that name came meanwhile, the note goes into `name~~` beside the file of another writer with the question of a conflict, not to the next free name. Nothing is lost. Not brought by 5ea955dd (7635fbfd lost the text there). | NOTE-35 | fixed (20e48b11; fix review accepted) |
| S76-19 | low     | `src/core/app/writes.rs:76-79`, `:167-171`, `:117-133`, `:149-161`, `:187-193` | `failed` takes "no write of the path is out", but a queued request can still run after the failure, and `release`, `unknown` and `outside` start writes while the flag stays set. On a missing file (a new note, or a file deleted outside) a queued write that runs after the failure writes its text, the next save, built on `disk` and not queued, meets it, and `outside` answers None: the path waits for ever, the user's last text is never written, and the exit gives it up at the limit. A write started by a release or a merge on a failed path is not waited for, gets no step, and draws no "saving…". New in the fix review of 5ea955dd. | WRITE-2, WRITE-3, WRITE-7 | fixed (33e4d2cb; fix review accepted) |
| S76-20 | low     | `src/core/app/writes.rs:167-171`, `src/core/ui/mod.rs:115`, `src/runtime/exit.rs:83`, `src/core/app/writes_tests.rs:49-63` | The claims of 5ea955dd that no test holds: mutants M11 (a failed write keeps its steps, so an undo pressed before a failed save runs at a later save), M7 ("saving…" with only failed writes), M8 (the give-up message names failed paths) and M2 (loads take the change of a failed path) pass the related tests. New in the fix review of 5ea955dd. | WRITE-7, UNDO-12 | fixed (20e48b11; fix review accepted) |
| S76-21 | medium  | `src/core/app/writes.rs:76-83`, `:132-147`, `:182-190`, `src/runtime/writer.rs:88-93`, `:190-198`, `src/runtime/perform_files.rs:31` | `out` counts one answer for each request, but the writer gives one answer for two requests when a later request takes the place of the one that waits (WRITE-2), and a request that meets a backup gets `Backup`, which lowers nothing. `out` then never comes back to 0: a write that fails does not mark the path, the quit writes nothing again, "saving…" shows, the exit waits the whole limit, gives up naming a write that does not run, and the text of the editor is lost. The parent wrote the text at the quit. Brought by 20e48b11. | WRITE-2, WRITE-3, WRITE-7, FAIL-1 | fixed (33e4d2cb; fix review accepted) |
| S76-22 | low     | `src/core/docs/loads.rs:54-64`, `src/core/app/writes.rs:211-216`, `src/core/app/conflict.rs:107-113` | The message of S76-17 is wrong or not seen: a new note whose first write failed has no file, so a load marks it "deleted outside" and the quit says "written again: <note>, deleted outside" for a file that never was; a file that the load lists as busy or cannot read counts as gone too; and the message is a flash in the frames of the exit, which ends when the write ends, so the restore of the terminal takes it away (as S76-5). New in the fix review of 20e48b11. | WRITE-7, FAIL-6 | fixed (0a345e43; fix review accepted) |
| S76-23 | low     | `src/core/app/writes.rs:138-139`, `src/core/docs.rs:199-211` | The rule "an answer that the model knows writes the text that waits" does not look at `held`: after a change that meets the text (a backup and its question), a second answer of the same file from the request that was queued gives `Ok(latest)`. The library then takes as the text of the file a text that no file holds, a write goes to a file whose backup waits, and its answer (`Backup`) raises `out` for good (S76-21). Brought by 20e48b11. | WRITE-26, WRITE-10 | fixed (33e4d2cb; fix review accepted) |
| S76-24 | low     | `src/core/app/conflict.rs:116-117`, `src/main.rs:192-194` | The words "written again: <name>, deleted outside" are set at the quit, before the write of the quit answers, and `main` prints them at each end. When the retry fails again (the second quit, after the stop of the first), zendo ends with the text in no file, and the terminal says that it was written again. The words also print beside the message of a write that the exit gave up. New in the fix review of 33e4d2cb (brought by it). | WRITE-7, FAIL-6 | fixed (b4c6124c, 0a345e43; fix review accepted) |
| S76-25 | low     | `src/core/docs/backups.rs:144-147`, `src/core/app/writes.rs:108-112`, `:139-158`, `src/core/app/writes_ends.rs:364-376` | The count of the requests that the core sent is not the count of the writes that go: `write_on` with no write that waits (a choice on a recovered file with words typed and not saved) sends a write that `release` does not count, and a rename or a placed new note moves the text that waits but not its counts. On such a path `none_out` is true while a request is out: a failure marks the path failed while a later request runs, the exit does not wait for that write, and `settle` or a merge then starts a write with `failed` still set, which the quit writes a second time. No text was lost in the probes. Mutants K7, K14, K15, K16 and K17 survive. New in the fix review of 33e4d2cb (brought by it). | WRITE-2, WRITE-7 | fixed (b4c6124c; fix review accepted) |
| S76-26 | low     | `src/core/app/files_apply.rs:56-66` (`move_file`), `src/core/app/files_msg.rs:131-134` (`Effect::Followed`), `src/core/work/title.rs:113-133` | A move that the core asks for by itself (`move_file`: the title of a closed float renames its note, FLOAT-20) moves the library at once, but neither the writes nor the editors, and its answer (`Followed`) moves them neither. A text that waits under the old name stays there for good: when the write of the title fails, the quit writes the title to the old name, so a file of the old name comes back beside the renamed note, which has no title. A write of the old name that goes after the move and fails answers under the new name, where no text waits: the text under the old name never settles, so the exit waits the whole limit and the text is in no file. Not brought by b4c6124c (S11-21 made `move_file` move neither). New in the fix review of b4c6124c. | WRITE-7, FILES-13, FLOAT-20 | fixed (0a345e43; fix review accepted) |
| S76-27 | low     | `src/core/app/files_apply.rs:56-65` (`move_file`), `src/core/docs.rs:173-179` (`Docs::write`) | A save of the note in the editor between `move_file` and the answer of its move, while no write of the note is out, goes on no base: the library moved the text to the new name at once, so `known` of the old name is none, and `HasText` puts a second entry of the old name into the library. The runtime does the write on the renamed file (FILES-13), meets the text of zendo there as a change from outside, and keeps both: `name~~` gets the user's own words, and the question of a conflict asks about them. Nothing is lost. The open default of 0a345e43 says that such a save goes to the new file. Not brought by 0a345e43 (the same since S11-21). New in the fix review of 0a345e43. | WRITE-10, WRITE-18, FLOAT-20 | fixed (78ba6065, 8a639ebb: the rest became S76-30, whose fix review accepted 8a639ebb) |
| S76-28 | low     | `src/runtime/perform_files.rs:209`, `src/core/docs/loads.rs:56-65`, `src/core/app/writes_ends.rs:118-123` | A load that cannot look at the file of a failed write (its folder at 0o000) counts the file as there: `seen` clears the mark of a file that another program deleted, and the quit writes the file again with no words on the terminal. An error of the look is no news; it should keep the mark. Brought by 0a345e43 (before it, the error counted as gone). New in the fix review of 0a345e43. | WRITE-7, FAIL-6 | fixed (78ba6065; fix review accepted) |
| S76-29 | low     | `src/core/docs.rs:223`, `:240-244`, `src/runtime/perform_tests.rs:152-166` | The claims of 0a345e43 that no test holds, and a test that a stopped run breaks: mutant M4b (`Followed` renames the writes and not the editor) passes the whole suite, so the editor half of the fix of S76-26 has no test. `a_file_that_cannot_be_looked_at_is_not_gone` puts a file into a folder at 0o000; a run that stops between the two `set_permissions` leaves a folder that the setup of the next run cannot remove, and each later run fails at its first write. New in the fix review of 0a345e43. | FLOAT-20, - (AGENTS.md: the setup removes what an interrupted run left) | fixed (78ba6065; fix review accepted) |
| S76-30 | medium  | `src/core/docs/loads.rs:98-110` (`save`), `src/core/app/version.rs:30-40` (`new_note_path`, `name_known`) | While a move that the core asked for waits, any write of the old name takes its base from the moved note, not only the save of the note's editor. The old name is free in the library then, so a new note of the same date and title gets it. Its write takes the base of the moved note, and the runtime (FILES-13) writes it over the renamed file, whose base fits: the text of the moved note is lost from the disk with no question. Before 78ba6065 the write had no base, so the runtime placed the new note at a free name. Brought by 78ba6065. New in the fix review of 78ba6065. | WRITE-10, WRITE-18, NOTE-35, FLOAT-20 | fixed (8a639ebb; fix review accepted) |
| S76-31 | low     | `src/runtime/perform.rs:37-39,73-75` (`Context::real`, `placed`), `src/core/docs.rs:244-249` (`moving`) | Two moves of one note that the core asks for before the first answer (a second rename by title, or a rename back) send a save of the window to a wrong file. `placed` maps one step and keeps `a → b` after `b → c` or `b → a`, and `moving` maps one step too. The save of `a` lands in a new file `b` beside the note, which keeps its old text: no loss, no question, and the library does not list `b` until the next load. Not brought by 78ba6065 (the same with the lookup of before). New in the fix review of 78ba6065. | FILES-13, FLOAT-20 | fixed (8a639ebb, 72b3a714: the rest became S76-32 and S76-33, whose fix review accepted 72b3a714) |
| S76-32 | low     | `src/runtime/perform.rs:35-48` (`Context::real`), `:76-84` (each move adds `old → target`) | `real` now follows `placed` from name to name, also from a step of one file to a step of another file. While the move `a → t` that the core asked for waits, the tree renames another file `c` to the free name `a`: `placed` has `c → a` and still `a → t`. A save of `c` asked before the answers goes to `t`, the file of the moved note. Its base does not fit, so nothing is written over, but `NoteOutside` answers under `t`, where no write of `c` waits. After all answers the text of `c` still waits under `a` with no request out, and `a` keeps the old text of `c`. The next save merges it in; a quit in read mode leaves the text in no file. With the one-step lookup of before, the save lands in `a`. Brought by 8a639ebb. New in the fix review of 8a639ebb. | FILES-13, WRITE-7, WRITE-10 | fixed (72b3a714; fix review accepted) |
| S76-33 | low     | `src/core/docs.rs:249-257` (`Msg::Moved` with `editors: false`), `:207-209` (`Followed` removes only `old`) | The chain of `moving` outlives refused moves. Two moves of one note that the core asks for before the answers, `a → b` and `b → c`, both refused (a folder at 0o555): each undo of a refusal reads as a new move, so after both answers `moving` holds `a → b`, `b → a` and `c → b` until zendo ends. The three names stay taken for new notes. After the next load, a save of the note takes its base under `b`, where the library has nothing: the runtime meets the note's own file as a change from outside and keeps both (`a.md~~`, the question of a conflict). With no chain line, `moving` is empty after the answers. Brought by 8a639ebb. New in the fix review of 8a639ebb. | WRITE-10, WRITE-18, NOTE-35 | fixed (72b3a714; fix review accepted) |
| S76-34 | low     | `src/core/app/files_apply.rs:181-187` (`undo_move`: `keys_moved(target, old)`), `:66` (`move_file` moves the keys at the ask) | After two moves of one note that the core asks for before the answers, `a → b` and `b → c`, both refused, the keys of the note end under the middle name `b`: its recent place and its facts (by reading also its thread, its undo history and its transcript). The undo of the first refusal moves the keys from `b`, where none are, and the undo of the second moves them from `c` to `b`. The state is saved; the next load lists `a.md` again, and the keys stay under `b.md`, which has no file and stays taken for new notes. Not brought by 72b3a714. New in the fix review of 72b3a714. | NOTE-35, FILES-13 | fixed (b913c022; fix review accepted) |
| S76-35 | low     | `src/core/app/files_apply.rs:56-70` (`move_file` asks a move from the target of a waiting move), `src/runtime/perform_files.rs:82-86` (`in_place`: no step for a refused move) | When the first move of a chain is refused because a file that the library does not know is at its target, the second move renames that file. Probe P4: `a.md` in the library, `b.md` of another program on the disk; `move_file(a, b)` and `move_file(b, c)` before the answers. The runtime refuses `a → b` (`Exists`) and moves the other program's `b.md` to `c.md`. The library lists `c.md`, with the other text, as the note; a later save of the note gives `a.md~~` and the question of a conflict. No text is lost. Not brought by 72b3a714. New in the fix review of 72b3a714. | FILES-13, NOTE-35, WRITE-10 | fixed (b913c022; fix review accepted) |
| S76-36 | low     | `src/core/docs/moves.rs` (`Moves::asked`, `release`), `src/core/app/files_apply.rs:66-71` (`move_file`), `src/core/app/cli.rs:138` (`writes_done`) | A move that waits for the answer of the move before it lives only in the core. A quit while it waits leaves it out: `leave` waits only for the writes, and the executor ends with the first move only. Critic probe (the executor on real files): `move_file(a, b)`, `move_file(b, c)` and the quit in one step: the disk has `b.md`, the recent place of the saved state names `c.md`. Before b913c022 both moves ran, and the disk had `c.md`. A delete of the note (at `c` in the model) before the release goes to the runtime at once: "delete failed: No such file or directory", and the note comes back at `c.md`. New in the fix review of b913c022 (brought by it). | NOTE-35, FILES-13, WRITE-7 | fixed (2d2b34d7; fix review accepted) |
| S76-37 | low     | `src/core/app/files_apply.rs:212-215` (`files_said`: the check names the old name only), `src/core/app/files_apply.rs:185-201` (`undo_move`, `take_back`) | A tree rename of another file into the name that a held move goes to reaches the runtime before the held move, as the name is free on the disk. The held move is then refused ("a file with that name exists"), and its take-back moves the keys of the other file with the note. Probe P3b (the executor on real files): the note at `b.md`, the other text at `c.md`, nothing lost; the recent places of both files name `b.md`. Before b913c022 the rename was refused. New in the fix review of 2d2b34d7 (brought by b913c022). | NOTE-35, FILES-13 | fixed (ffc703b7; fix review accepted) |
| S76-38 | low     | `src/core/ui/mod.rs:114-117` (`draw_saving`), `src/runtime/exit.rs:77-84` (`end`), `src/runtime/lane.rs:27` (`change_of`) | The exit now waits for a move, but "saving…" shows only while a write waits, and at the limit the message is "zendo ended before a file operation ended: a file written in place keeps its backup name~~ for the next start". It does not name the note or the moves, and the words about the backup do not fit a move. Probe P2 (a fake disk whose move takes 30 s, two moves and the quit, a limit of 800 ms): the exit ends at 804 ms, no frame shows "saving…", and the recent place names `c.md` while the file stays at `a.md`. New in the fix review of 2d2b34d7 (the message for a single move was there before). | WRITE-7, FAIL-6 | fixed (ffc703b7; fix review accepted) |
| S76-39 | low     | `src/core/app/files_apply_tests.rs` (`a_delete_of_a_note_whose_move_waits_waits_for_it`) | No test asks a rename of the note while its move waits. A guard that matches `FileOp::Delete` only passes all tests of `files_apply` and `runtime::exit`; probe P3a then gives "renamed failed: No such file or directory" and loses the rename, as before the fix. New in the fix review of 2d2b34d7. | FILES-13 | fixed (ffc703b7; fix review accepted) |
| S76-40 | low     | `src/core/app/files_apply.rs` (`waits_for_a_move`: `MakeFolder` goes, and each name is compared as a whole) | The guard of ffc703b7 compares whole names. A new folder at the target of a held move goes: the held move is then refused ("a file with that name exists"), and the note stays at the middle name. A rename of the folder that holds the chain goes too: the held move then fails ("rename failed: No such file or directory"). In both, the second rename of the note is lost with a message; no text and no key of another file moves. Before b913c022 both moves went first, and the folder operation was the one that failed or followed. New in the fix review of ffc703b7 (brought by b913c022). | FILES-13 | fixed (ed5948c3; fix review accepted) |
| S76-41 | low     | `src/core/docs/moves.rs` (`Moves::goes_under`), `src/core/app/files_apply.rs` (`waits_for_a_move`) | The guard of ed5948c3 refuses a path that holds a waiting target, not a path inside one. `MakeFolder { c.md/sub }`, `Make { c.md/x.md }` and a move to `c.md/y.md` go while the move to `c.md` is held. The runtime makes `c.md` a folder, and the held move is refused (`Exists`). New in the fix review of ed5948c3 (brought by b913c022). | FILES-13 | fixed (6b81deb9; fix review accepted) |
| S76-45 | low     | `src/core/ui/status.rs:221-231`, `src/core/ui/mod.rs:111-117` (`draw_saving`), `tests/write_conflicts.rs` (`a_failed_write_keeps_the_text_as_not_saved`) | Outside the exit, the status bar does not show a write of a note that runs: after `esc` in write mode, with its `WriteNote` not answered, the bottom row shows `READ … 1 / 1000 words` (probe). Only the exit shows "saving…"; write mode shows "editing" for each text that is not saved. The new test names WRITE-4 and checks only the text and its mark after the failure. `file-writes.md` is now `implemented`. New in the review of 8f73963a (the behavior is older). | WRITE-4 | fixed (b7802096; fix review accepted) |
| S76-46 | low     | `tests/core_messages.rs` (`a_decision_is_a_command`, `a_key_gives_a_new_model_and_an_order`, `the_result_of_a_command_comes_back_as_a_message`) | A core that takes a delete as done when it decides it passes the three new tests: a mutant that calls `file_deleted` in `file_op` before the command forgets the note, says "deleted …" and removes its transcript before the answer. "The tree still shows the file" cannot fail there: the rows of the tree come only from a scan of the disk. New in the review of 8f73963a. | COMMAND-1, COMMAND-2, CORE-2 | fixed (b7802096; fix review accepted) |
| S76-50 | low     | `src/core/ui/mod.rs` (`draw_saving`) | "saving…" comes for one frame at each save and goes in the next. In tmux, the raw output of the pane over three saves (two autosaves after a pause, then `esc`) and the title write of the mock had `saving…` 4 times, each over the right end of the status bar (` saving… ` over `saved 07:09`), and the next frame drew `d 07:09` again. With a local disk a write takes milliseconds: a flicker at each pause of the typing, over the word count at a narrow width. New in the fix review of b7802096. | WRITE-4 | fixed (ba21fe80; fix review accepted) |
| S76-55 | low     | `src/core/app/wake.rs` (`SAVING_AFTER`, `saving_shows`), `docs/zendo/internals/file-writes/file-writes.md` (WRITE-4) | WRITE-4 says "While a write runs or waits, the status bar shall show it." Outside the quit, the status bar now shows a write only after it has run 300 ms. The delay is not in the specification, and the plan has no item for the user about it. New in the fix review of ba21fe80. | WRITE-4 | no change needed (WRITE-4 now states the 300 ms; the user approved its text on 2026-12-08) |

### S76-1: the quit from the float loses a text that fails to save

Location: `src/core/app/float.rs:80-83` (the quit key of the float: `close_float`, then the global
quit), `src/core/app/files.rs:130-138` (`note_written`).

Severity: medium. Requirement: WRITE-7 ("a version that is not saved, also after a write that
failed, which gets one more try"), WRITE-3.

Problem: the quit key in the float calls `close_float`, which saves the note and closes the float,
and then quits. When that write fails at the exit, `note_written` sends `NotWritten(path)`, but no
editor holds the path any more (`writer_active.rs:99-103`), so the text is in no draft. zendo stays
open and says "zendo stays open: copy the text, or quit again to leave without it". The probe shows
the float closed, the pane empty, and the text not on the screen. The second quit has nothing to
save. The float is the main way to write a new note, and its note has no file before this write,
so this text has no other copy.

Suggested fix: at the quit, save the float and keep it open until the writes end (close it only
when the exit ends), or, when a write fails at the exit and no editor holds its path, open the float
again with the body of the failed write. A test with the float, the quit key and a failing disk.

### S76-2: the exit takes twice the limit

Location: `src/runtime/executor.rs:218-220`.

Severity: low. Requirement: WRITE-7 (the time limit).

Problem: `Drop` runs `self.finish(EXIT_LIMIT).is_some() && !self.given_up`. The call to `finish`
comes first, and `Writer::settle` waits up to 2 s again for the write that `end` gave up. The probe
measured 2.00 s in `leave`, 2 ms in `end` and 2.00 s in the drop. The drop happens inside
`tui::run`, before `main` gives the terminal back, so the last frame stays for 2 s more. The test
`the_exit_waits_for_the_writes` gives `end` 100 ms and accepts 5 s, so it passes with the extra
2 s. Two more paths go past the limit: an error of the draw leaves `run` with `given_up` false, so
the drop waits with no limit (`wait`) when a change still runs, before the terminal comes back; and
`Lane::close` does the commands behind a read on the loop thread with no limit (`lane.rs:150-155`).

Suggested fix: read `given_up` first (`if !self.given_up && self.finish(..)`), and assert in the
test that the drop after `end` takes less than about 200 ms. Decide whether the error path gives
up at the limit too.

### S76-3: the stop holds once in a run

Location: `src/core/app/writes.rs:59-61`, `src/core/app/files.rs:134`.

Severity: low. Requirement: WRITE-7, WRITE-3.

Problem: `ExitStopped` sets the flag, and nothing clears it. The intent is "the second quit leaves".
In fact, after one stop each later exit of the run ignores a failed write: the user frees space,
goes on for an hour, quits, and when that write fails, zendo ends. The probe shows `Ends` and
"not saved: no room" in the last frame only, which the restore clears.

Suggested fix: clear the flag when a write of that path passes, or at the next edit; or keep the
text of the failed write and let only a quit with that same text unsaved leave. A test with two
exits.

### S76-4: "saving…" is often not on the screen

Location: `src/core/ui/status.rs:38-41`, `:205-208`, `src/core/ui/mod.rs:131-140`.

Severity: low. Requirement: WRITE-7 ("the screen shows 'saving…'" in the text over the table and in
the acceptance test `the_exit_waits_for_the_writes`).

Problem: `status_right` is drawn only when no message shows, and the message of the status bar
ends only at a tick (`status.rs:44`), which the exit does not send. A message from the last 4 s
before the quit therefore hides "saving…" for the whole exit (probe). The name of a loading
document takes the right side too. The question of a file replaces the status bar. The full-screen
terminal (`Base::Terminal`) and the hold screen have no status bar.

Suggested fix: give "saving…" the first place on the right side, before a message and the loading
name, and draw it on each base, for example as one line over the bottom row.

### S76-5: the message at the limit names no file and goes away

Location: `src/runtime/exit.rs:43-49`.

Severity: low. Requirement: FAIL-6 (the message names the dependency), WRITE-7. This is E73-2.

Problem: `end` flashes "zendo ends before the write of a document ended". The message names no
file. It shows only in the last frame of the alternate screen: `main` leaves that screen right
after the exit, so the user sees the message only while the drop waits (S76-2), and the shell gets
no line. A request that never started leaves no backup, so after the exit nothing says which note
lost its text.

Suggested fix: name the paths (`Writes::waiting_paths` in the core, or the busy paths of the
writer), and print the line on stderr after the restore of the terminal, as `main` does with the
label of the sync.

### S76-6: zendo stays open after the steps of the quit

Location: `src/tui/mod.rs:254-263`, `src/core/app/cli.rs:152-161`, `:207-216`.

Severity: low. Requirement: FAIL-1 (keep working).

Problem: `leaves` runs `settle_quit` and then `exit::leave`. When a write fails during `leave`,
zendo stays open, but the quit has already happened. At a confirmed quit the Claude Code sessions
and terminal commands got `StopAll`, and the background processes got their signal. The board got
`Unbeat`, the visit and the action counts ended, and the drafts were saved. The user keeps a zendo
whose sessions are gone and that the board counts as ended. The message says only that zendo
stays open.

Suggested fix: wait for the writes of documents before the steps of `quit_now` and the stops, and
stay at a failure before them. Or say in the message what the quit already stopped.

### S76-7: a given-up write runs beside the last sync

Location: `src/main.rs:181-186`, `src/runtime/executor.rs:202-206`.

Severity: low. Requirement: WRITE-7, FAIL-7.

Problem: after `give_up`, the thread of the writer goes on. `main` gives the terminal back and then
calls `Syncer::finish`, which commits and pushes the notes folder (`git add -A`). A slow write in
place is then half done: the file is cut or partly written, and its backup `name~~` stays out of the
commit (WRITE-24). The commit can take the cut file and push it to the other machines. Before the
commit, the exit waited for the write with no limit, so this could not happen. Found by reading the
code. The case needs a write that takes more than the limit.

Suggested fix: `run` tells `main` that the exit gave up a write, and the last sync then does not
commit (the next start syncs after the reconcile of the backup).

### S76-8: the wiring of the exit has no test

Location: `src/tui/mod.rs:258-266`, `src/runtime/exit_tests.rs`.

Severity: low. Requirement: WRITE-7.

Problem: `exit_tests.rs` tests `leave` and `end` alone. The loop of `tui::run` has no test, so the
mutants that ignore `Left::Stays` in `leaves` (zendo ends after a failed write) and that give `end`
the whole limit survive. No test reads the message of `end`. See Mutations.

Suggested fix: move the order of `leaves` (the stay, the rest of the limit) into `exit.rs` as one
function that takes the terminal draw as a closure, and test it there; assert the message of
`end`.

### S76-9: the save of the quit comes after the wait for the writes

Location: `src/runtime/exit.rs:35-42` (`exit`: `leave`, then `settle`, then `end`),
`src/core/app/cli.rs:207-210` (`quit_now` saves in write mode).

Severity: low. Requirement: WRITE-7 ("a version that is not saved, also after a write that
failed"), FAIL-1. New in the fix review of e2a9ab22.

Problem: for S76-6, `exit` runs `settle_quit` after `leave`. `quit_now` saves the editor in write
mode, so its write now starts after `leave`. `write_note` has no dirty check, so a quit in write
mode writes the text twice: `input::quit` saves first, and `leave` waits for that write; then
`quit_now` saves again, and only `end` waits for that write, with the rest of the limit. Nobody
reads the answer of the second write. Critic probe (an executor with a fake disk, the real
`settle_quit`): the float, text, `ctrl-q`, writes of 300 ms, limit 500 ms. The exit did 2 writes
and ended with `Ends(Some("zendo ended before the write of 2026-12-07-slow-note.md ended: …"))`,
although the first write had saved the text. On a slow disk the user then reads a false give-up,
and the last sync is skipped (S76-7). A failure of the second write is lost with no message. Some
quit paths do not save first: the quit key of the find panel (`input.rs:127-130`) and of the theme
picker (`input.rs:206-209`) when the keymap binds the quit to a key with no `ctrl` or `alt`. On
those paths the only save of the text goes this way. Probe: the float with text, `app.quit = true`
with no save, a disk that fails: `Ends(None)`, no message, and the text is lost.

Suggested fix: save in each quit path before `leave` and take the save out of `quit_now`, or let
`exit` run `leave` again for the writes that `settle` asked, within the rest of the limit. A test
with the real `settle_quit`, a failing disk and a quit that did not save.

### S76-10: the drop gives up a write and the last sync still runs

Location: `src/runtime/executor.rs:217-225`, `src/main.rs:186-191`.

Severity: low. Requirement: WRITE-7, FAIL-7. New in the fix review of e2a9ab22.

Problem: since e2a9ab22, the drop of the executor waits only to the time limit when the loop ends
with no exit, as on an error of the draw (S76-2). Before, it waited with no limit. On that path
`run` returns the error, and `start.given_up` stays `None`. `main` then gives the terminal back and
runs `Syncer::finish` (`git add -A`, commit, push) while the write that the drop gave up may still
run. This is the case of S76-7 on another path. Found by reading the code.

Suggested fix: let the drop record that it gave up (for example in a shared flag that `Start` or
`main` reads), and skip the last sync then, as on the exit path.

### S76-11: dead `wait` and stale words about the limit

Location: `src/runtime/executor.rs:186-212`, `src/runtime/lane.rs:1-4`, `:112-145`.

Severity: low. Requirement: -. New in the fix review of e2a9ab22.

Problem: the drop no longer calls `Executor::wait`, so `Executor::wait` and `Lane::wait` have no
caller. Both are `pub`, so the compiler gives no warning. The doc of `finish` still says "No
command that changes something is lost for the limit … the caller tells the user and calls
`wait`". The doc of `Lane::close` and the module doc of the lane say the same, but the exit now
gives such a command up. Also, `take_until` names the first change of the rest, not the one that
still runs at the limit.

Suggested fix: remove the two `wait` functions, or use them, and write the docs for the new
behavior; name the change that runs at the limit.

### S76-12: a write that failed in read mode is lost at the quit

Location: `src/core/app/conflict.rs:93-95` (`quit` saves only in write mode),
`src/core/app/files.rs:156` (`finish_write` leaves write mode before the answer of its write),
`src/core/editor/writer_active.rs:145-147` (`not_written` marks only an editor that holds a draft).

Severity: medium. Requirement: WRITE-7 ("a version that is not saved, also after a write that
failed, which gets one more try"), WRITE-3, FAIL-1. Not brought by f9063226: the quit paths saved
only in write mode before it too.

Problem: the user writes a note and leaves write mode; the write fails (a full disk). The flash says
"not saved", the editor holds the text, but in read mode `NotWritten` finds no draft, so the text is
not marked as not saved. The quit then saves nothing (the mode is read), `leave` has no write to wait
for, and zendo ends. Critic probe (an executor with the fake disk of `exit_tests`, the real
`settle_quit`): `start_write`, the text "fails", `finish_write`, the failed answer, then the quit:
mode `Read`, `dirty` false, `Exit::Ends(None)`, no write at the exit. The text is lost with no stop
and no message at the end.

Suggested fix: keep the text of a failed write as a waiting write in `Writes` (or mark the document
not saved in read mode too), and let the quit write each not saved version, not only the editor in
write mode; a test with a failed write in read mode and a quit that stays or writes again.

### S76-13: a shared counter in the exit tests

Location: `src/runtime/exit_tests.rs:13`, `:289`.

Severity: low. Requirement: none; the rule of AGENTS.md that each test can run in parallel with
every other test. New in the fix review of f9063226.

Problem: `WRITES` is one static for the module, and `disk` counts each write of a document of each
test. `the_quit_saves_once_before_the_wait` asserts that it is 1. nextest runs each test in a process
of its own, so the check passes there; `cargo test --lib runtime::exit::tests` failed it in 5 of 5
runs.

Suggested fix: count the writes of the test's own path (for example a map from the path to a count,
read for `/exit/notes/...` of that test), or give the fake disk a counter through the closure.

### S76-14: the quit writes a failed text over a version from outside

Location: `src/core/app/writes.rs:164-169` (`failed` moves the text out of `waiting`),
`src/core/app/conflict.rs:105-107` (the quit writes each text of `unsaved` with `write_doc`).

Severity: medium. Requirement: WRITE-12, WRITE-18, WRITE-10. Brought by 7635fbfd.

Problem: a failed write leaves `waiting`, so the library treats the path as a file whose write does
not wait. When another program changes the file after the failure, the next load takes the
version from outside into the library and into the editor, and the screen shows it. `unsaved` keeps
the old failed text. At the quit, `write_doc` asks for that text with `known` = the version from
outside, the base fits the file, and the runtime writes the failed text over it. Nothing merges,
no `name~~` keeps the version from outside, and no question shows. Critic probe (`Driver`, real
files, the notes folder 0o555 for the first write): "# A mine" fails; the disk is fine again;
another program writes "# A\n\nfirst\ntheirs\n"; `reload` shows "theirs" in the editor; the quit
leaves the file "# A mine\n\nfirst\n", with no backup. The line "theirs" is lost. Before the fix,
the failed text was lost here, and the version from outside stayed. The same happens when the
document was deleted and a file of that name comes back from outside.

Suggested fix: keep a failed write in `waiting`, marked as failed and not running (`none_runs` and
`writes_done` skip it), so that a change from outside goes through `outside`: a merge, or a backup
and the question. Or drop the failed text when a load gives the path a version that differs from
the base of the failed write. A driver test with real files: a failure, a change from outside, and
a quit that keeps both versions.

### S76-15: the retry of a failed write gives the user's text up for the old file

Location: `src/core/docs.rs:171-175` (`known` is the text of the library, which `HasText` set to the
body of the write that failed), `src/core/app/writes.rs:164-169` (`failed` drops `waiting.disk`).

Severity: high. Requirement: WRITE-3, WRITE-7, FAIL-1. Not brought by 7635fbfd: the second save in
write mode behaves the same at its parent. The retry of 7635fbfd does not work because of it.

Problem: the first write of a file that holds O asks for F with base O, and the library takes F at
once. The write fails; the file still holds O. Each later write of F, the save in write mode and
the retry at the quit, has `known` = F, so its base is the hash of F. The runtime finds O, which is
not the base (WRITE-10), and answers `NoteOutside(O)`. `Writes::outside` merges with base F, mine
F, theirs O, and gets O: the editor takes O as a change from outside, the write of O ends, and the
quit ends. The user's words are gone, and the only message on the screen is the old "not saved".
Critic probes (`Driver`, real files, the notes folder 0o555 for the first write, 0o755 after it):
" mine" typed into "# A", `Esc` (read mode), the quit: the file stays "# A\n\nfirst\n", the editor
shows "# A\n\nfirst", `quit` is set. In write mode, a failed save and a second save: the same. A
new note, whose file is not there, is written by the retry (no base to check).

Suggested fix: keep the text that the file holds with the failed text (for example `unsaved` as
path → (disk, text), or the failed write kept in `waiting` as for S76-14), and let the next `ask`
of the path take that disk text as `known`; or set the library back to the disk text at the
failure. Test with real files: a failed write, the disk fine again, and the quit (and a second
save) that put F in the file.

### S76-16: the claims of the retry have no test

Location: `src/core/app/conflict.rs:105-106`, `src/core/app/writes.rs:89-91`,
`src/runtime/exit_tests.rs:389-420`.

Severity: low. Requirement: WRITE-7. New in the fix review of 7635fbfd.

Problem: the fix says that a deleted document is not created again and that a rename moves the
failed text. Mutant Q3 (no filter by `body_of`: each failed text is written, also of a deleted
document) and mutant Q4 (`renamed` does not move `unsaved`: the text of a renamed document is
skipped at the quit and lost) pass the whole suite. The test of the retry uses the fake disk of
`exit_tests`, which writes with no check of the base, so it passes while the retry on real files
gives the text up (S76-15).

Suggested fix: a test of each claim, and the test of the retry on real files (`Driver`, as
`a_failed_keep_is_told_and_the_next_save_keeps_both`).

### S76-17: a document deleted outside after a failed write comes back at the quit

Location: `src/runtime/perform_files.rs:8-10`, `:58` (`over` writes in place when there is no
file), `src/core/app/conflict.rs:107-108` (the quit writes each failed text).

Severity: low. Requirement: WRITE-7, WRITE-10, FAIL-1. New in the fix review of 5ea955dd: its open
default says that the quit's write "meets the missing file through the base check instead of
creating it silently".

Problem: the base check stops a write only when a file is there with another hash; a missing file
is written in place (WRITE-15, `over`). A failed path counts as waiting, so the load that sees the
file gone changes nothing in the model, and the quit writes the failed text to the old path.
Critic probes (`Driver`, real files, the notes folder 0o555 for the first write): another program
deletes A, `reload`, quit: A is there again with "# A mine", no question, no message. Another
program moves the folder `docs/plans` to `docs/plans2` (zendo cannot rename a folder): the quit
makes `docs/plans/p.md` with the user's text, and `docs/plans2/p.md` keeps the old text. No text is
lost, so the default is fine as a result, but the reason it states is wrong, and the user finds the
words in a folder that another program moved away.

Suggested fix: write the default as the code does it (the text goes to its path again, as a running
write does) and pin it in a test; better, when the last load saw the file gone, tell it at the
retry ("written again: a.md, deleted outside") or keep the text with a question.

### S76-18: the retry of a failed new note takes a file that came meanwhile

Location: `src/core/app/conflict.rs:107-108` (`write_doc` sends `new: false`),
`src/core/app/files.rs:87-88` (only the first command of `write_note` gets `new`).

Severity: low. Requirement: NOTE-35. Not brought by 5ea955dd: at 7635fbfd the retry merged the note
away.

Problem: a new note whose first write fails waits with `disk` none. When a file of that name comes
from outside before the quit (another worktree, another program), the retry goes with `new: false`;
the runtime answers with that file, and the merge with an empty base meets it: the note goes into
`name~~` beside the other file, and the next start asks to reconcile two notes that have nothing to
do with each other. Critic probe: a new note "Fresh", the first write fails, another program writes
`2026-12-07-fresh.md`, the quit: the file keeps "# Other", `2026-12-07-fresh.md~~` has the note, no
`-2` file.

Suggested fix: when the base of a write is none (no file known), send it with `new: true`, also at
the retry and at the save after a failure.

### S76-19: a request that is still out while the path is marked failed

Location: `src/core/app/writes.rs:76-79` (`ask` after a failure builds on `disk`, not queued),
`:167-171` (`failed`), `:117-133` (`outside` gives None when `disk` is the file), `:149-161`,
`:187-193` (`release` and `unknown` start writes and leave `failed` set).

Severity: low (a race). Requirement: WRITE-2, WRITE-3, WRITE-7. New in the fix review of 5ea955dd.

Problem: the runtime keeps one request queued per path (WRITE-2). Write 1 (F1) runs, write 2 (F2) is
queued on it. Write 1 fails, so the path is marked failed, and write 2 runs. The user saves F3
while write 2 runs: the base is `disk`, not queued. On a file that is not there (a new note, or a
file deleted outside), write 2 finds no file and writes F2; write 3 (base none) finds F2 and
answers with it; `written(F2)` set `disk` to F2, so `outside(F2)` gives None. Critic probe (the
model alone): after these answers `running_paths` holds the path, `unsaved` is empty, no write is
out. Each later save is queued on F3 and meets F2 again. The exit waits to the limit, names the file,
and F3 is lost. With a file that is there, write 2 meets the file and the next write goes, so only
the missing file breaks. Besides, a write that `release`, `unknown` or a merge in `outside` starts on
a failed path keeps the flag: the exit does not wait for it, `then` runs a step before it, and
"saving…" does not show.

Suggested fix: count the requests of each path that are out (asked, not yet answered); `failed`
marks the path only when none is out, and `ask` after a failure is queued on the last body while
one is. Clear `failed` wherever a write starts (`release` with `write`, `unknown`, a merge).

### S76-20: claims of 5ea955dd with no test

Location: `src/core/app/writes.rs:167-171`, `src/core/ui/mod.rs:115`, `src/runtime/exit.rs:83`,
`src/core/app/writes_tests.rs:49-63`.

Severity: low. Requirement: WRITE-7, UNDO-12. New in the fix review of 5ea955dd.

Problem: mutants that pass the 240 tests whose names match
`exit|quit|writes|saving|failed|not_saved|stop|load|deadline|then|undo` and all of
`write_conflicts`: M11 (`failed` keeps the steps: an undo pressed before a save that fails runs at
a later save of the path), M7 (`draw_saving` counts failed writes), M8 (`end` names failed paths)
and M2 (`waiting_paths` leaves failed paths out, so loads take their changes; a probe saw no loss
under it, so the claim that the count is needed has no test either). The changed test
`a_step_goes_on_after_the_last_write` asserts `none_runs`, which no longer shows that the steps went.

Suggested fix: assert in that test that a later `written` gives no step; a test of "saving…" and of
the message at the limit with one failed and one running write.

### S76-21: the count of the writes that are out does not come back to 0

Location: `src/core/app/writes.rs:76-83` (`ask` raises `out` for each request), `:182-190`
(`failed` marks the path only at `out == 0`), `:132-147` (`outside` gives None while `out > 0`);
`src/runtime/writer.rs:88-93`, `:190-198` (a request takes the place of the one that waits, and
one answer comes for both); `src/runtime/perform_files.rs:31` and `src/core/docs/backups.rs:37-38`
(a write that meets a backup gets `Backup`, and `hold` lowers nothing).

Severity: medium (the text of the user is lost at the exit). Requirement: WRITE-2, WRITE-3,
WRITE-7, FAIL-1. Brought by 20e48b11.

Problem: `out` assumes one answer for each request. The writer keeps only the last request that
waits (WRITE-2): with a write that runs, a second and a third save give one command and one answer.
A request that meets a backup that waits gets `Msg::Backup`, not an answer of a write. In both cases
`out` stays at 1 or more for good. When a write of that path then fails, `failed` lowers `out` to 1,
not 0, and does not mark the path: `unsaved` is empty, so the quit writes nothing again;
`running_paths` keeps the path, so "saving…" shows and the exit waits the whole limit and then names
the path as a write that still runs. A save of the editor at the quit is queued on the last text
(`queued: true`); the runtime answers with the file, and `outside` gives None because `out > 0`.
Critic probes:

- The executor with the real writer and a fake disk that fails, the first write slow: three writes
  of a path while the first runs give two answers; after them `unsaved` is empty and
  `running_paths` holds the path. A quit with a good disk writes nothing, and the exit ends after
  the whole limit (1.0 s) with "zendo ended before the write of …probe-co.md ended".
- `Driver` on real files, write mode, the replace of the writer done by hand (three saves of
  " mine", "x", "y" while the first runs, the folder 0o555 for the writes): after the quit the
  file has the old text, "saving…" shows, and the editor is no longer marked not saved; the real
  exit gives up at the limit, and the words are in no file. At the parent 2bd166bf the same probe
  writes "# A minexy".
- `Driver` on real files: a `name~~` of another program is there, a save meets it (question), `n`,
  the write on the file fails (the file 0o444), then the quit with a good disk: the file keeps the
  old text and "saving…" shows. The parent writes "# A mine".

Mutant O11 (`written` does not lower `out`) passes the 518 related tests too: no test checks the
count across answers of the real writer.

Suggested fix: count what the runtime answers, not what the model asks: let the answer of a write
say how many requests it stands for (the writer knows `stands`), and lower `out` for a request
that the runtime answers with `Backup`; or keep no count and mark a failed path only when the
answer is of the last request (a number of the request in the command and its answer). Test with
the real writer: three saves while one runs, the disk fails, the quit writes the last text.

### S76-22: the message "written again, deleted outside" is wrong or not seen

Location: `src/core/docs/loads.rs:54-64` (`seen_failed`: a failed path that the notes of the load
do not list is gone), `src/core/app/writes.rs:211-216` (`seen`), `src/core/app/conflict.rs:107-113`
(the flash of the quit).

Severity: low. Requirement: WRITE-7, FAIL-6. New in the fix review of 20e48b11.

Problem: `seen` marks every failed path that the newest load does not list. A new note whose first
write failed has no file (`disk` none), so the next load marks it gone. Critic probe (`Driver`, real
files): a new note "Fresh", its write fails (folder 0o555), a reload, the quit: the note is written,
and the message says "written again: 2026-12-07-fresh.md, deleted outside", for a file that no
program deleted. A file that the load lists as busy (another zendo writes it) or cannot read is not
in `notes` either, and counts as gone. The message also is a flash: when the write of the quit ends,
the exit ends, and the restore of the terminal clears the screen, so in practice the user does not
see it (the same as S76-5). Mutant O9 (`seen_failed` takes any load, not only the newest) passes the
related tests.

Suggested fix: mark a path gone only when `disk` is some (the model knew a file) and the load lists
it neither in `notes` nor in `busy`; put the words into the message that `main` prints after the
restore (as `given_up`), or keep zendo open once with the message.

### S76-23: the known answer writes on a path whose backup waits

Location: `src/core/app/writes.rs:138-139` (`outside` with no request out gives `Ok(latest)`),
`src/core/docs.rs:199-211` (`Docs::outside` writes it and sets the text of the library).

Severity: low. Requirement: WRITE-26, WRITE-10. Brought by 20e48b11.

Problem: write 1 runs and write 2 waits; a change from outside meets write 1, so the model keeps
both (`keep_both`, a hold, the reconcile after write 2 in the queue of the path). Write 2 then meets
the same file, and `outside` now gives `Ok(write 2)` where it gave None: the library takes write 2 as
the text of the file, which holds the version from outside, and a write goes to the runtime while
the backup waits. Its answer is `Backup`, so `out` stays at 1 for good (S76-21). Critic probe (the
model alone): `ask` F1, `ask` F2, `outside(D)` gives `Err(F2)`, `hold`, `outside(D)` gives
`Ok(F2)`. The file is not written over (the runtime checks the backup), but the model is wrong
until the choice.

Suggested fix: give None for a held path in `outside` (no write starts while a backup waits,
WRITE-26), and test it.

### S76-24: the words "written again" print when the write failed again

Location: `src/core/app/conflict.rs:116-117` (`quit` sets `exit_words` before the write of the quit
answers), `src/main.rs:192-194` (prints `exit_words` at each end).

Severity: low. Requirement: WRITE-7, FAIL-6. New in the fix review of 33e4d2cb (brought by it: the
flash of 20e48b11 was not seen, the line on the terminal is).

Problem: the quit computes the words from the failed paths whose file the last load did not find,
and sets them before any write runs. Nothing clears them when the write of the quit fails. Critic
probe (`Driver`, real files): a failed save of A (folder 0o555), another program deletes A, a
reload, the folder 0o555 again, the quit: zendo stays (the stop of WRITE-7), and the words are set;
the second quit: the write fails again, zendo ends (`quit` true), A is in no file, and
`exit_words` is "written again: 2026-11-20-a.md, deleted outside". `main` prints that line; no
line says that the text is lost. When the exit gives the retry up at the limit, the terminal gets
both "zendo ended before the write of … ended" and "written again: …".

Suggested fix: set the words when the write of a gone path answers with the text (`written`), not
at the quit, or let `main` print them only for paths that are not in `unsaved()` and not given up;
test the second quit with a write that fails again.

### S76-25: the count of the sent requests misses some writes

Location: `src/core/docs/backups.rs:144-147` (`write_on`), `src/core/app/writes.rs:179-195`
(`release` returns at `?` before `ends.send` when no text waits), `:108-112` (`renamed` moves the
entry, not the counts), `:139-158` and `src/core/app/writes_ends.rs:364-376` (`outside` and
`settle` start a write and leave `failed` as it is).

Severity: low (no loss found). Requirement: WRITE-2, WRITE-7. New in the fix review of 33e4d2cb.

Problem: the core counts a request at five places in `Writes` (`ask`, `outside`, `release`,
`unknown`, `settle`), but the writes go out at other places (`Docs::write`, `Docs::outside`,
`write_on`, `went`, `loads::ended`). `write_on` sends a write also when no text waits: `release`
then counts nothing. Critic probe (`Driver`, real files, the setup of
`words_typed_on_a_recovered_file_stay_at_a_choice`, a temporary accessor of the counts): (sent,
ended) of A is (0, 1) after `y`, and (1, 2) after the next save; the gap stays for the run. After a
rename (FILES-13) or a placed new note (NOTE-35) the answers of the requests sent under the old
name come under the new name, the ends under the old name, and the new name counts 0. On such a
path `none_out` is true while one request is out, so the race of S76-19 comes back: a failure
marks the path failed while a later request runs; that write is not waited for at the exit and
draws no "saving…"; when it meets the file that the model knows, `settle` starts the write of the
text with `failed` still set (`outside` no longer clears it either), and the quit writes the same
text again. In the probes the `known` rule then wrote the last text, so nothing was lost. The tests
do not hold the counts at four of the five places: mutants K14 (`release` counts nothing), K15
(`unknown`), K16 (a merge in `outside`) and K17 (`settle`) pass the 631 related tests; so does K7
(`written` keeps `last_failed`).

Suggested fix: count where the command is made, once for each `Out::Write` (one function of
`Docs` that counts and builds the write), and move the counts with a rename, or key the counts by
the path of the command and name it in the answer; clear `failed` wherever a write starts. Test
each place that starts a write against the real writer, and the choice on a recovered file.

### S76-26: a move that the core asks for leaves the writes under the old name

Location: `src/core/app/files_apply.rs:56-66` (`move_file` sends `docs::Msg::Moved` with
`editors: false`), `src/core/app/files_msg.rs:131-134` (its answer gives only `Effect::Followed`,
which sends `NoteFollowed`), `src/core/work/title.rs:113-133` (the title of a closed float: the
write of the title, then `move_file`).

Severity: low. Requirement: WRITE-7, FILES-13, FLOAT-20. Not brought by b4c6124c: S11-21 made
`move_file` move neither the editors nor the writes, and nothing moves them when the move is done.
New in the fix review of b4c6124c.

Problem: the runtime maps the old name to the new one only until `NoteFollowed`, but the waiting
entry of `Writes` keeps the old name for good. Critic probe E4 (the executor with the real writer
and the real `perform` on real files, the write of a body with "fail" fails): `change_doc` writes
"# Title fail" to `a.md`, `move_file` moves `a.md` to `b.md`; the write fails, the path `a.md` is
failed; at the quit `a.md` is made again with the title, and `b.md` keeps "# A" with no title. With
a write of the old name asked after `move_file` and before its answer (probe E1 with `move_file`),
the write runs on `b.md`, fails, and answers under `b.md`, where no text waits: the entry under
`a.md` stays not failed with no request out, `runs()` is true, the exit waits the whole limit, the
quit writes nothing, and the text is in no file. The moves of the tree (`done: Some`) are fine:
`Effect::Moved` renames the entry (probes E1 to E3).

Suggested fix: when the move of `move_file` is done (`Followed`), move the writes and the editors
of the old name to the new one (`WritesMsg::Renamed`, `editor::Msg::Moved`), or move the writes in
`move_file` at once, as the library, since the runtime sends the commands of the old name to the
new file until `NoteFollowed`. Test: the write of the title fails, and the quit writes the renamed
note, not the old name.

### S76-27: a save between the ask of a move and its answer meets its own text

Location: `src/core/app/files_apply.rs:56-65` (`move_file` moves the library at once and the
editors and the writes at the answer), `src/core/docs.rs:173-179` (`Docs::write` takes `known`
from the library under the path of the editor and sets `HasText` of that path).

Severity: low (no loss; a false question). Requirement: WRITE-10, WRITE-18, FLOAT-20. Not brought
by 0a345e43. New in the fix review of 0a345e43.

Problem: between `move_file` and `Effect::Followed` the editor holds the old name, and the library
holds the text under the new name. A save of the editor then has no known text: when no write of
the note is out, the base is none. Critic probe P2 (`Driver`, real files, the answers in the order
of the real lane, which probe E1 with the executor and the real writer confirms: the move, its
answer, then the write of the save on the new file, answered under the new name, its end under the
old name): `a.md` open in write mode with " mine" typed, `move_file` to `b.md`, the save, the
answers. The runtime meets the text of the editor in `b.md` as a change from outside, and the
model keeps both: `b.md` holds "# A", `b.md~~` holds "# A mine", and the question of a conflict
shows. Until the next load, the library also lists `a.md` again (`HasText` of the old name). With
a write of the title still out at the save (probe P3), the base is that write, and the save lands
in `b.md` once; a save that fails there (P7) is written at the quit under `b.md`.

Suggested fix: move the editors and the writes in `move_file` at once, as the library (the runtime
sends a write of either name to the new file until `NoteFollowed`), or let `Docs::write` take the
known text of a path that waits for its move from the new name and not set `HasText` of the old
name. Test the save between the ask and the answer with no write out.

### S76-28: a load that cannot look clears the mark of a deleted file

Location: `src/runtime/perform_files.rs:209` (`gone` holds only `Ok(false)`),
`src/core/docs/loads.rs:56-65` (`seen_failed`: a path that is not in `gone` is there),
`src/core/app/writes_ends.rs:118-123` (`seen` sets `gone = !there`).

Severity: low (words only). Requirement: WRITE-7, FAIL-6. Brought by 0a345e43.

Problem: `try_exists` gives an error when the load may not look at the file; 0a345e43 counts that
as "there", not as "not known". Critic probe P5 (`Driver`, real files): a failed save of
`docs/other/c.md` (folder 0o555), another program deletes `c.md`, a reload marks it gone; the
folder 0o000 during a second reload, then 0o755 again; the quit writes `c.md` again, and
`exit_words` is none: the terminal does not say that a file deleted outside came back. Probe P6
(no delete, the same 0o000 reload) shows no false words, as the fix claims.

Suggested fix: let the load name the files that it could not look at (or let `seen_failed` take
only the paths that the load names as there or gone), and leave the mark of the others as it was.
Test a reload with the folder at 0o000 after a reload that found the file gone.

### S76-29: the editor half of the move asked by the core has no test

Location: `src/core/docs.rs:223` (the `Followed` arm of `Docs::moved`), `:240-244`
(`follow_writes`), `src/runtime/perform_tests.rs:152-166`.

Severity: low. Requirement: FLOAT-20; AGENTS.md (tests).

Problem: mutant M4b, `Followed` renames the writes and does not move the editor, passes the whole
suite (2581 tests); the probes show that the editor follows (P2, P7). Without it, the editor keeps
the old name after `NoteFollowed`, and its next save makes the old file again. The test of S76-22
(a) sets a folder that holds a file to 0o000 and back; a run stopped between the two calls leaves
the folder, `remove_dir_all` of the next setup cannot remove it, and the write of `c.md` fails at
each later run.

Suggested fix: assert in `a_move_that_the_core_asks_for_takes_its_failed_write`, or in a test of
the `Driver`, that an editor of the old name holds the new name after the answer of the move; give
the folder back its mode in the setup before the remove (or keep the file outside the shut folder
and shut an empty folder).

### S76-30: a new note at the old name of a waiting move overwrites the moved note

Location: `src/core/docs/loads.rs:98-110` (`save` takes `known` under `moving[path]` for any
write of `path`), `src/core/app/version.rs:30-40` (`new_note_path`: `free_path` asks the library
and `name_known`, and `move_file` moved both the library and the keys to the new name).

Severity: medium (a silent loss of a note on the disk). The window is short: from `move_file` to
the answer of its move, which waits for the writes of documents before it in the lane. Requirement:
WRITE-10, WRITE-18, NOTE-35, FLOAT-20. Brought by 78ba6065.

Problem: `moving` is keyed by the path alone, so it cannot tell the editor of the moved note from
another document that takes the free name. Critic probe P5c (`Driver`, real files): the note
`<today>-note.md` with "my words", `move_file` to `<today>-title.md`, then
`new_note_path(app, "note")` gives the old name, and the write of a new note there
(`new: true`). Critic probe E2 (the executor with the real writer and `perform`, the same steps):
the log is the move, `FileDone`, `NoteFollowed`, the load, then `NoteWritten` of `title.md` with
the new note. After it, `title.md` holds only the new note, "my words" is in no file, no `name~~`,
no question, and the library lists `title.md` with the text of the new note. P5 (a `write_doc` of
the old name with no `new`) gives the same. With the lookup of before (mutant `named = path`), the
same steps keep `title.md` and put the new note at `title-2.md` (P5c), or keep both with
`title.md~~` and the question (P5).

Suggested fix: while a move waits, the old name is not free: `name_known`, or `free_path` through
it, counts the keys of `moving`, so no new note takes it. Or take the base under the new name only
for the editor and the writes that the move will follow, not for every write of the old name. Test:
`new_note_path` of the old name while the move waits, and a write of a new note there that leaves
the moved file as it was.

### S76-31: a second move before the first answer sends the save to a wrong file

Location: `src/runtime/perform.rs:37-39` (`Context::real` looks up `placed` once),
`:73-75` (each move adds `old → target`; only `NoteFollowed` removes it), `src/core/docs.rs:244-249`
(`moving` keeps one step; a move back reads as the undo of a refusal).

Severity: low (no loss, rare). Requirement: FILES-13, FLOAT-20. Not brought by 78ba6065.

Problem: critic probes on real files (`Driver`, the commands in the order of the lane). P6 is
`move_file(a, b)`, then `move_file(b, c)`, then a save of the editor of `a`, all before the
answers. The save has no base (`moving[a]` is `b`, and the library has `c`), and `real(a)` is `b`.
So `b` is made again with the user's text, and `c` keeps the old text. P4 is `move_file(a, b)`,
then `move_file(b, a)`, then the save: `real(a)` is `b`, so `b` gets the user's text beside `a`.
No question shows, and the library lists only `c` or `a`. The editor holds the text, so its next
save writes the right file. A quit with no further edit leaves the words only in the stray file.

Suggested fix: `Context::real` follows `placed` to its end and drops a step that comes back to its
start; `moving` follows the chain the same way. Or `move_file` refuses a second move of a name whose
move waits.

### S76-32: a save of another file follows the move of the note into its name

Location: `src/runtime/perform.rs:35-48` (`Context::real` follows `placed` from name to name),
`:76-84` (each move that is done adds `old → target`; only `NoteFollowed` removes it).

Severity: low (rare; the text is not written, and a quit in read mode loses it). Requirement:
FILES-13, WRITE-7, WRITE-10. Brought by 8a639ebb. New in the fix review of 8a639ebb.

Problem: `placed` maps the names of the core. A step `x → y` is for the commands that named `x`
before the move. The step after it in the chain belongs to the same file only when it was made
later. Critic probe P1 (the executor with the real writer and `perform`, real files): the notes
`note.md` ("# A") and `c.md` ("# C"). In one step, `move_file(note.md, title.md)`, the rename of
`c.md` to `note.md` in the tree (`FileOp::Move { done: Some("renamed") }`, allowed: the library
does not have the old name), and a save of `c.md` ("# C mine"). The lane moves `note.md` to
`title.md`, then `c.md` to `note.md`, and then the save goes to `real(c.md)`, which is
`c.md → note.md → title.md`. The base of `c.md` does not fit `title.md`, so the runtime answers
`NoteOutside` under `title.md`, where no write waits. Then `WritesEnded` comes under `c.md`. After
all answers, `note.md` holds "# C", `title.md` holds "# A", and the text "# C mine" waits under
`note.md` (`waiting_paths`) with no request out. A second save of the editor merges and writes it
(P1b). A quit in read mode saves nothing: the exit waits for the write and gives the text up, as in
S76-26. Control: with the one-step `real` of before, the same probe writes "# C mine" to `note.md`
and nothing waits.

Suggested fix: give each step of `placed` the number of its move, and let `real` follow a step only
to a step with a higher number. That also ends a cycle at the right name: after `a → b`, `b → a`
and `a → b`, the file is at `b`, while the guard of today gives `a`. Test: P1 with the executor on
real files.

### S76-33: the chain of the waiting moves outlives refused moves

Location: `src/core/docs.rs:249-257` (`Msg::Moved` with `editors: false`: the chain line and the
insert), `:207-209` (`Effect::Followed` removes only the entry of `old`).

Severity: low (a false question; no loss). Requirement: WRITE-10, WRITE-18, NOTE-35. Brought by
8a639ebb. New in the fix review of 8a639ebb.

Problem: the undo of a refused move sends `Moved { old: target, new: old }`. That ends the entry
only when the entry is the one step `old → target`. After a chain it is a new move. Critic probe
P2 (the executor with the real writer and `perform`, real files): `note.md` in a folder at 0o555,
then `move_file(note, title)` and `move_file(title, other)` in one step. The chain makes
`moving` `{note: other, title: other}`. Both moves fail. The first undo adds `title → note`, and
the second turns the entries into `note → title`, `title → note` and `other → title`. After all
answers `moves_from` is true for the three names, and nothing removes them. `name_known` keeps
the three names from new notes. After a load (the library has `note.md`), a save of the note takes
its base under `title.md`: none. The runtime finds the note's own file and keeps both: `note.md`
keeps "# A mine", `note.md~~` gets "# A mine two", and the question of a conflict holds the
document. By reading, each later save does the same while the entry lives. Control: without the
chain line, `moving` is empty after the answers. Two failed moves leave the library with
`title.md` and no file until the next load also with the code of before (not brought by it).

Suggested fix: keep for each waiting move its first name and its last name, and end the entry at
the answer of the move that made it (done or refused). Or let `move_file` refuse a second move of a
name whose move waits, as S76-31 suggested. Test: P2.

### S76-34: the keys of a note stay under a middle name after two refused moves

Location: `src/core/app/files_apply.rs:181-187` (`undo_move` moves the keys from the target of the
refused move back to its old name), `:66` (`move_file` moves the keys at the ask).

Severity: low (rare; no text is lost). Requirement: NOTE-35, FILES-13. Not brought by 72b3a714:
`keys_moved` in `move_file` and `undo_move` is the same at 8a639ebb.

Problem: the asks move the keys `a → b → c`. The answers come in the order of the asks, and each
undo moves the keys back by its own step: first `b → a`, where `b` has no keys, then `c → b`. Critic
probe P2 (the executor with the real writer and `perform`, real files, `a.md` in a folder at
0o555, the recent place and the facts of `a.md` set): after both refusals, `moves_from` is false
for the three names (S76-33 holds), but the library, the recent place and the facts are under
`b.md`. The probe skipped the loads; by reading, in the program the load that `move_file` asks
runs after the second move and lists `a.md`, which is the default of the plan for the library. The keys do not
come back with a load: the thread and the undo history of the note (`LogsMsg::Rename`) stay under
`b.md`, the state is saved, and `name_known(b)` keeps the name from new notes.

Suggested fix: the undo of a refused move takes the keys and the library entry back from where the
waiting moves took the name (`Moves::to(old)` before the answer), not from the target of the one
move. Or `move_file` does not ask a second move of a name whose move waits, as S76-31 suggested.
Test: P2 with the recent place and the facts after the answers.

### S76-35: the second move of a chain renames a file of another program

Location: `src/core/app/files_apply.rs:56-70` (`move_file` asks `b → c` while `a → b` waits),
`src/runtime/perform_files.rs:82-86` (`in_place` follows only moves that were done).

Severity: low (rare; a file that the user did not name is renamed, no text is lost). Requirement:
FILES-13, NOTE-35, WRITE-10. Not brought by 72b3a714: the `real` of 8a639ebb has no step for a
refused move either.

Problem: the core asks `b → c` for its note, which it takes to be at `b`. When `a → b` is refused
because a file is at `b` that the library does not know yet (another program made it after the
last load), the runtime runs `b → c` on that file. Critic probe P4 (the executor with the real
writer and `perform`, real files): `a.md` with "# A" in the library, `b.md` with "# Foreign" only
on the disk; `move_file(a, b)` and `move_file(b, c)` in one step. After the answers, `a.md` keeps
"# A", `c.md` holds "# Foreign", `b.md` is gone, and the library lists `c.md` as the note. A save
of the note (its editor still has `a`) gave `a.md~~` with the save and the question of a conflict.

Suggested fix: `move_file` does not ask a move from a name whose own move waits; the title waits
for the answer, or the core asks one move from the first name. Or the runtime refuses each later
move of a chain whose earlier move it refused. Test: P4.

### S76-36: a held move is lost at the quit

Location: `src/core/docs/moves.rs` (`Moves::asked` marks a move from the target of a waiting move
as not sent; `release` sends it at the answer), `src/core/app/files_apply.rs:66-71` (`move_file`
does not send it), `src/core/app/cli.rs:138` (`writes_done`), `src/runtime/exit.rs` (`leave`).

Severity: low (a narrow window: the first move waits for milliseconds unless writes of the note
wait before it; no text is lost). Requirement: NOTE-35, FILES-13, WRITE-7. Brought by b913c022:
before it, `move_file` sent each move at once, and the executor ran them in order at the exit.

Problem: since b913c022 the second move of a chain lives only in the core until the answer of the
first. Two paths reach the runtime before that answer and see a name with no file:

- The quit: `leave` waits only while a write of a document runs (`writes_done`), then `end` gives
  the executor the commands that it has, which hold only the first move. Critic probe (the
  executor with the real writer and `perform` on real files, `a.md` in the library and in the
  recent place): `move_file(a, b)`, `move_file(b, c)` and `conflict::quit` in one step, the
  commands to the executor, `finish`. The disk has `b.md`; the saved recent place names `c.md`,
  and so do the other keys that `keys_moved` moved at the ask (the thread, the undo history, the
  session). The same probe with the moves sent at once (the code before b913c022): `c.md`.
- A delete or a rename of the note from the tree: the model shows the note at `c`, and
  `Effect::Do` sends the operation at once. Critic probe: the two moves, then `Delete { c }` in
  the next step, and the answers pumped: "delete failed: No such file or directory", and the
  release moves the note to `c.md`, which stays. With the moves sent at once the delete removes
  it.

Suggested fix: the exit waits for the moves that wait too (`writes_done` and no move in
`Docs::moving`), so that the answer of the first sends the second before `end`. A delete or a
move of a name that a held move goes to waits with it, or the status bar says that the move of the
note waits. Test: the quit probe, and a delete of the target of a held move.

The default of the fix (a released move does not go through `holds_op`) is accepted: `move_file`
checked the backup of the middle name at the ask, as the code before b913c022 did when it sent the
move at once; a backup can come between the ask and the answer only from a look of the disk, and
that window was there before too.

### S76-37: a rename into the name of a held move moves the keys of another file

Location: `src/core/app/files_apply.rs:212-215` (`files_said` refuses an operation whose old name
a waiting move goes to, not one whose target it is), `src/core/app/files_apply.rs:185-201`
(`undo_move`, `take_back`).

Severity: low (the window is the time to the answer of the first move; no text is lost).
Requirement: NOTE-35, FILES-13. Brought by b913c022; 2d2b34d7 does not cover it.

Problem: probe P3b (the executor with the real writer and `perform` on real files): `a.md` is the
note and `x.md` another file, each with a recent place. `move_file(a, b)` and `move_file(b, c)`,
then a tree rename of `x.md` to `c.md` before the answers. The runtime does `a → b`, then
`x → c`, as `c.md` is not on the disk yet; the held `b → c` is then refused for `Exists`, and the
screen says "a file with that name exists". The disk has the note in `b.md` and the other text in
`c.md`. But `file_moved` gave the keys of `x` to `c`, and the take-back of `b → c` moved the keys
of `c` to `b`: both recent places name `b.md`. The thread, the session, the undo history and the
facts of `x` go the same way (`keys_moved`), so `c.md` has none, and the note has those of `x`.
Before b913c022 the second move went at once and the rename was refused.

Suggested fix: refuse also an `Effect::Do(FileOp::Move { target, .. })` whose target a waiting
move goes to (`moves_into(target)`), with the same message. Test: P3b.

### S76-38: the exit waits for a move with no word on the screen, and names no move at its limit

Location: `src/core/ui/mod.rs:114-117` (`draw_saving` asks `writes().none_runs()`),
`src/runtime/exit.rs:77-84` (`end`), `src/runtime/lane.rs:27` (`change_of`).

Severity: low (a move waits for milliseconds unless the lane is slow). Requirement: WRITE-7,
FAIL-6.

Problem: 2d2b34d7 makes `leave` wait while a move waits (`writes_done`), but the screen shows
"saving…" only while a write waits. Probe P2 (an executor with a fake disk whose move takes
30 s; two moves and the quit; a limit of 800 ms): the exit ends at 804 ms, so the limit holds;
3 frames, none with "saving…". The message is "zendo ended before a file operation ended: a file
written in place keeps its backup name~~ for the next start". It names no file, says nothing of
the held move that never went, and its second half is about writes. The recent place names
`c.md`, the file stays at `a.md`. The message for a single move at the limit was the same before.

Suggested fix: `draw_saving` asks `!writes_done(app)`; `end` names the waiting moves of the docs
group ("the move of a.md to c.md") as it names the writes, and the words of the backup only when a
write did not end.

### S76-39: the refusal of a rename of the note is not tested

Location: `src/core/app/files_apply_tests.rs` (`a_delete_of_a_note_whose_move_waits_waits_for_it`).

Severity: low (a gap of the tests; the code is right). Requirement: FILES-13.

Problem: the guard of 2d2b34d7 covers a delete and a rename of the name that a waiting move goes
to, and the test asks only a delete. Hand mutant: the guard matches `FileOp::Delete` only. The
54 tests of `files_apply` and `runtime::exit` pass. Probe P3a then sends the rename `c → d` before
the held move: "renamed failed: No such file or directory", the note stays at `c.md`.

Suggested fix: the test also asks `Move { old: c, target: d, done: Some("renamed") }` before the
answers (no command, the message) and after them (one move).

### S76-40: a folder operation passes the guard of a held move

Location: `src/core/app/files_apply.rs` (`waits_for_a_move`), `src/core/docs/moves.rs`
(`Moves::goes_to` compares whole names).

Severity: low (the window is the time to the answer of the first move; no text is lost, and no key
of another file moves). Requirement: FILES-13. Brought by b913c022; ffc703b7 does not cover it.

Problem: probes in `files_apply_tests.rs` with the executor, the real writer and `perform` on real
files: `a.md` the note, `x.md` another file, each with facts in the state; `move_file(a, b)` and
`move_file(b, c)`, then a tree operation before the answers, then the answers pumped.

- `MakeFolder { c.md }`: the operation goes (the guard returns `None` for it). The runtime makes
  the folder, the held `b → c` is refused for `Exists`, and the take-back moves the keys of the
  note to `b.md`. The disk has the note in `b.md` and an empty folder `c.md`; the screen says "a
  file with that name exists". Before b913c022 the move went first and the folder was refused.
- A rename of the folder `docs/notes` to `docs/notes2`: the operation goes, as no move goes to
  the name of the folder. The runtime does `a → b`, then the folder; the held `b → c` fails with
  "rename failed: No such file or directory", and the take-back moves the keys of the note back
  to `docs/notes/b.md`. The disk has `docs/notes2/b.md`. Before b913c022 the disk had
  `docs/notes2/c.md`. The keys under the old folder name are the same in both: a folder rename
  moves no key of the files in it (not brought by this chain).
- A delete of the folder fails on its own ("Is a directory"), and the moves end at `c.md`.

Suggested fix: refuse `MakeFolder` at a name that a waiting move goes to, and refuse a move or a
delete whose path is a parent folder of the old name or the target of a waiting move
(`Path::starts_with`), with the same message. Test: the two probes above.

### S76-41: an operation under the target of a held move makes the target a folder

Location: `src/core/docs/moves.rs` (`Moves::goes_under`), `src/core/app/files_apply.rs`
(`waits_for_a_move`), `src/runtime/perform_files.rs` (`file_op`: `folder_of` and
`create_dir_all`).

Severity: low (the user must type a name inside the target of a move in the short time before
its answer; no text is lost). Requirement: FILES-13. Not brought by ed5948c3, which covers the
other direction.

Problem: `goes_under(path)` asks whether a waiting target lies under `path`. It does not ask
whether `path` lies under a waiting target. Probe in `files_apply_tests.rs` with
`moving_twice(a, b, c)`: `MakeFolder { c.md/sub }`, `Make { c.md/x.md }` and `Move { other.md →
c.md/y.md }` all go. The runtime makes the parent folders (`create_dir_all`), so `c.md` becomes a
folder, and the held move `b → c.md` is refused with `Exists`. The note stays at `b.md`, as in
S76-40.

Suggested fix: refuse an operation whose path starts with a waiting target as well
(`path.starts_with(&ask.new) || ask.new.starts_with(path)`). Test: the three operations above.

### S76-45: a write that runs does not show

Location: `src/core/ui/status.rs:221-231` (the word of write mode), `src/core/ui/mod.rs:111-117`
(`draw_saving`), `tests/write_conflicts.rs` (`a_failed_write_keeps_the_text_as_not_saved`),
`docs/zendo/internals/file-writes/file-writes.md`.

Severity: low (a write of a note on a local disk takes milliseconds; on a slow or hung disk the
screen shows nothing until the failure). Requirement: WRITE-4. Brought by 8f73963a (the status
and the test; the behavior is older).

Problem: probe in `tests/write_conflicts.rs` (a repository with `project-structure.toml`, so that
no notice covers the bar): `writes_first_line`, a resize to 120 by 20, then `commands_of(esc)`.
The commands are the write of the logs and `WriteNote`; with no answer, `draw_alone` shows the
bottom row `READ   alt-? keys … 1 / 1000 words`. Before the `esc`, write mode shows
`1 words · editing`. `status.rs` shows "editing" for each text that is not saved, whether a write
runs or not, and "saving…" stands only while the exit waits (`draw_saving` returns while
`!app.quit`). The test names WRITE-3 and WRITE-4 and asserts the text of the editor and `dirty`
after the failure; the spec of the test asks for a fake disk that holds the write and for the
status bar while it runs. A failed write marked as saved fails the test (hand mutant).

Suggested fix: a word in the status bar while a write of the shown note runs or waits (as
"saving…" at the exit), and the test with a write that the test holds (`commands_of`, a draw,
then the answer); or ask the user whether "editing" meets WRITE-4. Until then `file-writes.md`
goes back to `approved`.

### S76-46: the delete tests pass when the core takes the delete as done

Location: `tests/core_messages.rs` (`a_decision_is_a_command`,
`a_key_gives_a_new_model_and_an_order`, `the_result_of_a_command_comes_back_as_a_message`),
`src/core/app/files_apply.rs` (`file_op`, `file_deleted`).

Severity: low (test gap; the code waits for the answer). Requirement: COMMAND-1, COMMAND-2,
CORE-2. Brought by 8f73963a.

Problem: hand mutants after a control run of the three tests (3 passed). A `remove_file` in
`Files::delete`: killed by the second and the third. The answer of a done delete dropped in
`files_msg.rs`: killed by the third. The failure text dropped: killed by the third. A `file_op`
that calls `file_deleted` for a `Delete` before it pushes the command survives all three: before
the runtime answers, the state forgets the note, the status says "deleted docs/notes/…", the
transcript of the file goes and a scan is asked. The tree check passes, as the scan is a command
that `commands_of` does not do. The third test uses the real disk with a folder made read-only,
not a fake disk, and does not check that the failure shows once, as its spec says.

Suggested fix: in `a_decision_is_a_command`, assert that the model did not take the delete, for
example that the status does not say "deleted", the saved state still names the file and no scan
is among the commands; check that the mutant fails. In the third test, count the failure texts.

### S76-50: "saving…" flickers at each save

Location: `src/core/ui/mod.rs` (`draw_saving`), `src/core/ui/status.rs` (the word of write mode).

Severity: low (the look; the write itself is right). Requirement: WRITE-4. Brought by b7802096.

Problem: `draw_saving` now draws " saving… " at the right of the bottom row whenever a write runs
or waits. The real binary in tmux (120 by 30, `--mock`): typing in write mode, two autosaves after
a pause of 1.5 s, then `esc`. The raw output of the pane holds `saving…` 4 times; each time the
frame wrote `6 words · ` and then ` saving… ` over the place of `saved 07:09`, and the frame of the
answer, a few milliseconds later, wrote `d 07:09` back. So each save shows as a flash of one frame
at the right of the status bar, over the word count at a narrow width, and a write that hangs
shows "saving…" until it ends, as it should. A write held by a backup question, or failed, shows
no "saving…"; the question and the mark "not saved" show it there.

Suggested fix: draw "saving…" only after a write has run for some time (for example 300 ms, with
a wake then), so that a write of a local disk shows only "saved"; or show it in the place of the
word of write mode ("editing", "saved"). Test: a write held for less than the time shows no
"saving…", and one held longer does.

### S76-55: the delay of "saving…" is not in WRITE-4

Location: `src/core/app/wake.rs` (`SAVING_AFTER`, `saving_shows`), `src/core/ui/mod.rs`
(`draw_saving`), `docs/zendo/internals/file-writes/file-writes.md` (WRITE-4).

Severity: low (documentation; the behavior is what S76-50 suggested). Requirement: WRITE-4.
Brought by ba21fe80.

Problem: WRITE-4 says "While a write runs or waits, the status bar shall show it." The fix of S76-50
shows a write only after it has run or waited 300 ms, except while the quit waits. A write of
200 ms runs with no sign in the status bar. The specification is `implemented` and approved by the
user, and the plan has no open item about the delay.

Suggested fix: an open item for the user in the plan, with the default of 300 ms and the words for
WRITE-4 (for example "While a write runs or waits for longer than a moment, ..."). Change the
specification only after the user approves it.

## Answer to the defaults of the plan

- **E73-1** (the config, the keymap, the doctor, the setup and the fonts keep the temporary file and
  the rename): not a default that the plan can take. ADR 0029 is approved and says that one
  function writes user data and stays the only way. `AGENTS.md` counts the config as user data.
  The reasons are sound: these writes also run in the command line, outside the runtime and its
  lock folder. But `Locked::write` needs only a lock folder, which the command line can name too.
  `tests/user_data_writes.rs` now says in its comment that the config writes through
  `atomic::write`, so the check accepts the exception that the ADR does not have. Ask the user:
  either an exception in ADR 0029 for the files of zendo's own setup, or a later step that moves
  them. Until the user answers, keep today's code, and do not count the item as done.
- **E73-2** (a request that never started before the limit is lost; its message shows only in the
  last frame): the loss is what WRITE-7 allows ("with a time limit"). Accept it. The message does
  not hold: it names no file and goes away with the alternate screen (S76-5).

## Mutations

Each mutant ran with the tests whose names match `exit|quit|writes|saving|not_saved|failed_write`
(71 tests). No mutant ran with the whole suite.

| Mutant | Change | Result |
| ------ | ------ | ------ |
| X1 | `leave`: no draw after an answer | killed by `the_exit_waits_for_the_writes` |
| X2 | `leave`: no check of `app.quit` (no stay) | killed by `a_write_that_fails_at_the_exit_keeps_zendo_open` |
| X3 | `note_written`: the quit stays asked after a failure | killed by `a_write_that_fails_at_the_exit_keeps_zendo_open` |
| X4 | `note_written`: each failure at the exit stops it (no `exit_stopped`) | killed by `a_write_that_fails_at_the_exit_keeps_zendo_open` |
| X5 | `end`: no `give_up` | killed by `the_exit_waits_for_the_writes` |
| X6 | `status_right`: no "saving…" | killed by `the_exit_waits_for_the_writes` |
| X7 | `Drop`: waits with no limit also after `give_up` | killed by `the_exit_waits_for_the_writes` |
| X8 | `tui::leaves`: `end` gets the whole limit, not the rest | survives (S76-8) |
| X9 | `tui::leaves`: `Left::Stays` ends zendo | survives (S76-8) |
| X10 | `end`: no message | survives (S76-8) |
| X11 | `leave`: the limit times 20 | killed by `the_exit_waits_for_the_writes` |
| X12 | `Writes`: `ExitStopped` sets no flag | killed by `a_write_that_fails_at_the_exit_keeps_zendo_open` |

3 of 12 mutants survive.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S76-1 | e2a9ab22: the quit key of the float quits with no `close_float`, so the float stays open until the exit ends; test `a_failed_write_of_the_float_at_the_exit_keeps_its_text` | a critic with a new context that did not write the fix | accepted | The test passes; mutant N6 (`close_float` before the quit again) fails it. A failed write leaves the float open with its text, marked not saved; the second quit saves the same text, does not stop, and leaves. With the notes off (`float.rs:66-69`) the float still closes first, but it writes no note there. Mutant N8 (no "saving…" in the pass of the float) survives (see S76-4). |
| S76-2 | e2a9ab22: `exit` keeps one limit for `leave` and `end`; the drop calls `finish` only when the exit did not give up, and waits only to the limit; `Lane::close` runs the rest behind a read on a thread of its own until the limit; tests `the_exit_keeps_one_limit_and_names_what_it_gave_up`, `a_drop_with_no_exit_waits_only_to_the_limit`, `the_close_of_the_lane_keeps_its_limit` | a critic with a new context that did not write the fix | rejected | The drop, the lane and one call of `exit` keep the limit: mutants N2 (whole limit for `end`), N9 (the old drop), N10 (a drop that waits with no limit) and N11 (`take` in place of `take_until`) are killed. But the limit starts again at each call of `exit`. When a terminal pane or a Claude Code session has a slot, the first `settle_quit` asks the service for the facts and returns false with `quit` still set (`cli.rs:146-151`, `terminals_shells.rs:54-63`). The loop then calls `exit` again, and `leave` waits a second whole limit. Critic probe (fake disk, a write that never ends, a shell in a terminal slot, the real `settle_quit`, the answer of the service between the calls): 2 calls, 1.00 s for a limit of 500 ms, as before the fix. Keep the start of the exit across the calls while `quit` stays set, or ask the facts before `leave`. The test's `settle` always returns true, so it does not see this. Also S76-10 and S76-11. |
| S76-3 | e2a9ab22: `exit_stopped` holds the path and the text of the failed write; a new text of that path or any write that ends clears it; test `a_later_exit_stops_again_for_a_new_failure` | a critic with a new context that did not write the fix | rejected | The case of the test works; mutants N3 (no clear at a new text), N5 (no text kept) and N15 (the stop after `Failed`) are killed. But the stop is one value for all documents. After a stop for `a.md`, while the disk is still full (no write ends, so nothing clears it), a later exit whose write of another document fails ends zendo, and that text is lost. Critic probe: a failed write of `a.md` at the exit gives `Stays`; then a new text of `b.md` that fails, and a quit, give `Ends(None)`. Stop for each path and text that did not stop yet. Mutant N4 (a write that ends does not clear the stop) survives. |
| S76-4 | e2a9ab22: `draw_saving` draws " saving… " at the right of the bottom row after everything else, in the pass of the screen and in the pass of the float; the status bar no longer draws it; test `saving_shows_over_a_message` | a critic with a new context that did not write the fix | accepted | The test passes; mutant N7 (no `draw_saving` in `draw`) fails it and `the_exit_waits_for_the_writes`. The draw comes last in `ui::draw` and `draw_over`, so it covers the message, the loading name, the question of a file, the full-screen terminal and the hold screen. This was checked by reading the code: `fit::draw` calls only these two, and `tui::frame` draws nothing after them. Mutants N8 (no "saving…" with the float open) and N16 ("saving…" also when no write waits) survive: no test has the float or the end of the writes. |
| S76-5 | e2a9ab22: `end` names the documents of `Writes::waiting_paths` and returns the message; `tui::leaves` puts it into `Start.given_up`; `main` prints it on stderr after `drop(restore)`; test `the_exit_keeps_one_limit_and_names_what_it_gave_up` | a critic with a new context that did not write the fix | accepted | Mutant N12 (no names) fails the test. The line goes out after the restore of the terminal: `zendo: zendo ended before the write of <path> ended: a file written in place keeps its backup name~~ for the next start; the notes sync at the next start`. The end "the notes sync at the next start" is printed also when no notes repository is set (`syncer` is `None`). A write that waits for a choice (S74-6, open for the user) runs no command, so `end` still names nothing for it. The wiring into `given_up` has no test. |
| S76-6 | e2a9ab22: `runtime::exit::exit` runs `leave` first and `settle` (the steps of the quit) only when no write failed; test `the_exit_stays_before_the_steps_of_the_quit` | a critic with a new context that did not write the fix | accepted | Mutant N1 (`settle` also after a stay) fails the test: a failed write keeps zendo open before the stops, the unbeat and the end of the visit. The new order moves the save of `quit_now` after `leave`: S76-9. The restart of the limit at a second call is under S76-2. |
| S76-7 | e2a9ab22: `main` skips the last sync when `Start.given_up` is set | a critic with a new context that did not write the fix | accepted | By reading the code: on the exit path the sync does not run after a give-up. No test covers `main`. On a way out with no exit, the drop now gives up at the limit with `given_up` empty, and the sync runs: S76-10. |
| S76-8 | e2a9ab22: the order of the exit moved into `exit::exit`, with the quit steps and the draw as closures; tests `the_exit_stays_before_the_steps_of_the_quit`, `the_exit_keeps_one_limit_and_names_what_it_gave_up` | a critic with a new context that did not write the fix | accepted | The three survivors of the review are killed again in their new form: N1 (X9), N2 (X8), N12 (X10). `tui::leaves` still has no test of `given_up`, and `exit_now` uses a `settle` that is always true (see S76-2). |
| S76-9 | - | - | - | New in the fix review of e2a9ab22. |
| S76-10 | - | - | - | New in the fix review of e2a9ab22. |
| S76-11 | - | - | - | New in the fix review of e2a9ab22. |
| S76-2 | f9063226: `exit` takes a deadline; `tui::leaves` keeps it in `exit_deadline` while `app.quit` stays set and clears it when the quit is off; test `one_limit_holds_across_the_calls_of_the_exit` | a critic with a new context that did not write the fix | rejected | fix review of f9063226: rejected (test gap only; the code is correct by reading). The deadline holds across the calls of one quit and starts again after a stay or a question that clears the quit. But the test passes the same deadline to `exit` by hand, so it checks only that `exit` keeps a deadline that it gets: mutant E3 (`tui::leaves` makes a new deadline at each call, the code before the fix) passes the whole suite (2,505 tests). Move the keeping of the deadline out of `tui` into a function of `runtime::exit` that a test calls twice with a `settle` that is false first, or test `leaves` with a fake terminal. Note: when the steps of the quit wait for the service past the deadline, the second call gives `end` no time, and the writes of `quit_now` (state, drafts, the end of the visit) are given up with a message; that is the one limit of WRITE-7. |
| S76-3 | f9063226: `exit_stopped` is a list of (path, text); `stopped_for` and `note_written` look for the path; a write that ends clears only its path; test `the_stop_of_the_exit_is_for_each_document` | a critic with a new context that did not write the fix | accepted | fix review of f9063226: accepted. Mutants E1 (`stopped_for` true for any stop, the code before the fix) and E2 (a write that ends clears every stop) fail the test. The probe of the review (a.md stays, then b.md fails) now stays for b.md. A write of a path that ends still clears the stop of that path, which loses nothing: the file holds that text. |
| S76-9 | f9063226: `quit_now` saves no more; `input::quit` (= `conflict::quit`) saves and is called by the quit key of the find panel, of the theme picker, of the reader and of the upgrade; tests `the_quit_saves_once_before_the_wait`, `the_quit_key_with_no_modifier_in_the_theme_picker_saves_first`, `the_quit_from_the_find_panel_saves_first` | a critic with a new context that did not write the fix | accepted | fix review of f9063226: accepted. Mutant E5 (the save in `quit_now` again) fails `the_quit_saves_once_before_the_wait` (2 writes); E7 (the picker sets `app.quit` with no save) fails the picker test. E6 (the find panel sets `app.quit` with no save) and E12 (the upgrade sets `app.quit` with no save) pass the whole suite: the open of the find panel saves already and the panel takes the keys of the text, so that path lost nothing before; the upgrade path saved itself before. The quit from `BgOut::Quit` (the answer to the question of the background processes) saves nothing, but it comes only from the next key after a quit that saved. The test with the static counter fails under `cargo test`: S76-13. A failed write in read mode is still not tried again: S76-12 (not of this fix). |
| S76-10 | f9063226: `exit::way_out` ends the executor within the limit on an error of the draw and fills `given_up`; `tui::run` wraps the draw of the loop with it; tests `a_way_out_with_no_exit_names_what_it_gave_up`, `a_way_out_with_no_error_changes_nothing` | a critic with a new context that did not write the fix | rejected | fix review of f9063226: rejected (test gap only; the code is correct by reading). Mutant E8 (`way_out` does not end the executor) fails the test. But mutant E9 (`tui::run` calls `draw(..)?` as before the fix) passes the whole suite: no test sees that the loop uses `way_out`, so the sync beside a given-up write comes back with no failing test. `main` reads `given_up` before `result?`, so the sync is skipped on that path. Same remedy as S76-2: a seam of the loop that a test drives, or a test of `run` with a backend whose draw fails. |
| S76-11 | f9063226: `Executor::wait` and `Lane::wait` removed; the docs of `finish` and `Lane::close` say that the exit gives up at the limit; `take_until` names the command that still runs; test `the_close_names_the_write_that_still_runs` | a critic with a new context that did not write the fix | rejected | fix review of f9063226: rejected. The dead code is gone and mutant E10 (the name of the first command again) fails the test. But the module doc of the lane (`src/runtime/lane.rs:1-3`), which the finding names, still says "no command that changes something is lost for the limit (WRITE-7)"; the exit now gives such a command up. Write it for the new behavior. |
| S76-12 | - | - | - | New in the fix review of f9063226 (not brought by it). |
| S76-13 | - | - | - | New in the fix review of f9063226. |
| S76-2 | 7635fbfd: the deadline of the loop moved into `runtime::exit::leaving`; tests `the_loop_keeps_one_deadline_for_one_quit` (two calls, the first with a `settle` that is false) and `the_loop_draws_and_leaves_through_the_exit` (reads `tui/mod.rs`) | a critic with a new context that did not write the fix | accepted | fix review of 7635fbfd: accepted. Mutant Q1 (`leaving` makes a new deadline at each call) fails `the_loop_keeps_one_deadline_for_one_quit`; E3 in its new form (`leaves` calls `exit` with no `leaving`) fails the reading test. The default "covered by reading the source" is accepted: `tui::run` takes the terminal of the user. The reading test checks lines of text only: mutant Q2 (`let mut exit_deadline = exit_deadline.take();` at the top of the loop, a new deadline at each turn) passes it and all 19 tests of `runtime::exit::tests`. |
| S76-10 | 7635fbfd: test `the_loop_draws_and_leaves_through_the_exit` checks that each draw of `tui::run` goes through `exit::way_out` | a critic with a new context that did not write the fix | accepted | fix review of 7635fbfd: accepted. Mutant E9 (`draw(..)?` with no `way_out`, the code before f9063226) fails the test. The test reads the source (default 1, accepted as for S76-2). |
| S76-11 | 7635fbfd: the module doc of the lane says that a command that changes something and still runs at the limit is given up, named for the message, and that a file written in place keeps its backup | a critic with a new context that did not write the fix | accepted | fix review of 7635fbfd: accepted. No doc of `src/runtime` says any more that no change is lost for the limit or that the caller calls `wait`. |
| S76-12 | 7635fbfd: `Writes::unsaved` keeps the text of each path whose last write failed; a new write takes its place, a rename moves it; `conflict::quit` writes each one again with `write_doc` while its document is in the library; test `a_write_that_failed_in_read_mode_is_written_again_at_the_quit` | a critic with a new context that did not write the fix | rejected | fix review of 7635fbfd: rejected. On real files the retry does not put the text in the file: the library holds the failed text as the text of the file, so the retry has a wrong base, the runtime answers with the old file, and the merge gives the user's words up with no message; the quit then ends (S76-15; probe with `Driver` and a notes folder 0o555 for the first write). The test passes only because its fake disk ignores the base. The retry also writes a stale failed text over a version from outside that came after the failure (S76-14). Mutants Q3 (no filter of deleted documents) and Q4 (no move at a rename) pass the whole suite (S76-16); mutant Q5 (`ask` keeps the old failed text) fails `the_stop_of_the_exit_is_for_each_document`. By reading, the order is right: the save of write mode comes first, so a path in write mode is written once; two failed documents are each written again and stop the exit once each. Default 2 (one more try only at the quit) fits WRITE-7, once the retry writes the text. |
| S76-13 | 7635fbfd: `WRITES` records the paths; each test counts the writes of a name of its own | a critic with a new context that did not write the fix | accepted | fix review of 7635fbfd: accepted. `cargo test -q --lib runtime::exit::tests` passed 5 of 5 runs (19 tests). The names "once-saved" and "fails-in-read" are in no other test of the module. |
| S76-14 | - | - | - | New in the fix review of 7635fbfd (brought by it). |
| S76-15 | - | - | - | New in the fix review of 7635fbfd (not brought by it). |
| S76-16 | - | - | - | New in the fix review of 7635fbfd. |
| S76-12 | 5ea955dd: a failed write stays in `Writes.waiting`, marked failed, with its text and `disk`; `unsaved()` lists the failed entries and `conflict::quit` writes each again; tests `a_failed_write_is_written_at_the_quit` (real files) and `a_write_that_failed_in_read_mode_is_written_again_at_the_quit` | a critic with a new context that did not write the fix | accepted | fix review of 5ea955dd: accepted. On real files the text that failed in read mode is in the file after the quit. Probes: the retry at the quit fails again: zendo stays with the message, the file is unchanged; the next quit with a fine disk writes it. Two failed documents are both written at one quit. Mutant M12 (`ask` does not clear the mark) fails two exit tests. |
| S76-14 | 5ea955dd: a failed path counts as waiting for loads; the next write goes on `disk`, so a change from outside meets it through `outside`; test `a_change_from_outside_after_a_failed_write_merges_at_the_quit` | a critic with a new context that did not write the fix | accepted | fix review of 5ea955dd: accepted. A change that merges: the file gets both (test; in write mode the next save gives the editor the merged text too). A change that meets the failed text (probe: "# A theirs" against "# A mine"): the file keeps the version from outside, `name~~` the failed text, the question shows, no line is lost. Until the next write the screen shows the failed text, not the version from outside, which is the right side of WRITE-3. Mutant M2 (loads take the change of a failed path) passes the tests, but a probe under it lost nothing either (S76-20). An outside delete: S76-17. |
| S76-15 | 5ea955dd: `ask` of a failed path builds on `waiting.disk` and clears the mark; tests `the_save_after_a_failed_save_writes_the_text`, `a_failed_write_is_written_at_the_quit` | a critic with a new context that did not write the fix | accepted | fix review of 5ea955dd: accepted. Mutant M1 (the base from `known`, the code before the fix) fails three `write_conflicts` tests. Probes on real files: a second failure and then a save, an undo and a redo after a failed save, an undo whose save fails again and then the quit: the file always ends with the text of the editor. A request still queued at the failure breaks this on a missing file: S76-19. |
| S76-16 | 5ea955dd: `WritesMsg::Deleted` from `file_deleted`; the rename moves the whole waiting entry; tests `a_deleted_document_is_not_written_at_the_quit`, `a_renamed_document_gets_its_failed_text_at_the_quit` on real files | a critic with a new context that did not write the fix | accepted | fix review of 5ea955dd: accepted. Q3 in its new form (M13: `file_deleted` sends no `Deleted`) fails the delete test; Q4 (`renamed` moves nothing) fails the rename test and two others. The retry tests now run on real files, so the base is checked. Claims that still have no test: S76-20. |
| Q2 (S76-2) | 5ea955dd: `the_loop_draws_and_leaves_through_the_exit` counts the lines of `run` that name `exit_deadline` (2) | a critic with a new context that did not write the fix | accepted | fix review of 5ea955dd: accepted. Mutant Q2 (`let mut exit_deadline = exit_deadline.take();` at the top of the loop) fails the test. A variant, Q2c (`&mut exit_deadline.take()` in the call of `leaves`, a new deadline at each turn), passes it: a test that reads the source catches only the forms that it names, as accepted before. |
| S76-17 | - | - | - | New in the fix review of 5ea955dd (the open default). |
| S76-18 | - | - | - | New in the fix review of 5ea955dd (not brought by it). |
| S76-19 | - | - | - | New in the fix review of 5ea955dd. |
| S76-20 | - | - | - | New in the fix review of 5ea955dd. |
| S76-17 | 20e48b11: `Writes::seen` from the newest load (`loads::seen_failed`) marks a failed path whose file is gone; the quit writes it again and flashes "written again: <name>, deleted outside"; test `a_document_deleted_outside_after_a_failed_write_is_written_again_and_told` | a critic with a new context that did not write the fix | rejected | fix review of 20e48b11: rejected. The write again works as the open default says (no text lost, and the default is fine: it is the one more try of WRITE-7), and mutant O12 (no flash) fails the test. But the message is wrong for a new note whose first write failed (it never had a file: probe, "written again: 2026-12-07-fresh.md, deleted outside") and for a file that the load lists as busy or cannot read, and it is a flash in the frames of an exit that ends when the write ends, so the user does not see it: S76-22. Mutant O9 (any load, not only the newest) survives. |
| S76-18 | 20e48b11: `Writes::new_again` (failed, no file known) makes `Docs::write` send the retry as a new note; `write_note` ORs its flag; test `a_new_note_written_again_takes_a_free_name` | a critic with a new context that did not write the fix | accepted | fix review of 20e48b11: accepted. Mutants O7 (`new_again` false) and O8 (`write_note` sets the flag with `=` again) fail the test. On real files the note gets `-2`, the other file stays, no backup. |
| S76-19 | 20e48b11: `Waiting.out` counts the requests that the runtime did not answer; `failed` marks the path only at 0; `outside` with no request out writes the text that waits; `release`, `unknown` and a merge clear `failed` and raise the count; tests `a_failure_while_a_request_is_out_marks_nothing`, `an_answer_that_the_model_knows_writes_the_text_that_waits`, `a_write_that_starts_on_a_failed_path_runs` | a critic with a new context that did not write the fix | rejected | fix review of 20e48b11: rejected. The race of the finding (one request queued, no replace) is fixed: mutants O1 (`failed` ignores `out`), O2 (the known answer gives None), O3 (`release` keeps `failed`), O4 (`unknown` keeps it) and O6 (a merge raises no count) are killed. But the count is one answer for each request, which the runtime does not keep: a request that takes the place of another (WRITE-2) and a request answered with `Backup` leave `out` above 0 for good. A failure then marks nothing, the quit writes nothing again, the exit waits the whole limit, and the text is lost; at the parent the same probes wrote it (S76-21, medium, executor and real-file probes). The known answer also starts a write on a held path (S76-23). Mutants O5 (a merge leaves `failed` set), O10 (a held request counts) and O11 (`written` lowers nothing) pass the 518 related tests. |
| S76-20 | 20e48b11: `a_step_goes_on_after_the_last_write` asserts that a later `written` gives no step; `a_failed_write_is_no_write_that_runs` (exit, a failed and a running write); `a_change_from_outside_after_a_failed_write_merges_at_the_quit` asserts the text of the library after the load | a critic with a new context that did not write the fix | accepted | fix review of 20e48b11: accepted. M11 fails `a_step_goes_on_after_the_last_write`; M7 and M8 fail `a_failed_write_is_no_write_that_runs`; M2 fails `a_change_from_outside_after_a_failed_write_merges_at_the_quit`. The count of S76-19 still lacks tests (S76-21). |
| S76-21 | - | - | - | New in the fix review of 20e48b11 (brought by it). |
| S76-22 | - | - | - | New in the fix review of 20e48b11. |
| S76-23 | - | - | - | New in the fix review of 20e48b11 (brought by it). |
| S76-17 | 33e4d2cb: the words of a file deleted outside go into `App.exit_words`, and `main` prints them after the restore; test `a_document_deleted_outside_after_a_failed_write_is_written_again_and_told` | a critic with a new context that did not write the fix | accepted | fix review of 33e4d2cb: accepted. The write again is the default of WRITE-7, and the words now reach the terminal after the restore: mutant K18 (no words) fails the test. The cases where the words are wrong stay under S76-22 (a file that the load cannot read) and S76-24 (the write of the quit fails again). |
| S76-19 | 33e4d2cb: the writer counts the requests of a path that it ended, also the ones that a later request replaced, and sends `Msg::WritesEnded`; the core counts what it sends (`Ends`) and marks a path failed only when none is out; the known answer writes the text that waits when none is out | a critic with a new context that did not write the fix | accepted | fix review of 33e4d2cb: accepted. The race of the finding is fixed with the real writer on real files (probe r5: write 1 fails, write 2 queued runs on a missing file, a save while it runs: the file gets the last text, no backup, nothing waits). Mutants K3 (`none_out` always true) and K13 (a held request counts, O10) are killed; O11 in its new form (K1: no `WritesEnded`) is killed. O5 has no form any more: with exact counts no answer comes to a failed path. The counts are not exact at some places, which brings the race back there: S76-25. |
| S76-21 | 33e4d2cb: `Msg::WritesEnded { path, done }` from the writer after each write of a document, and from `Driver::ended_of`; `Ends` in the core; `last_failed` and `known` act when none is out; test `writes_that_replace_each_other_and_fail_wait_for_the_quit` | a critic with a new context that did not write the fix | accepted | fix review of 33e4d2cb: accepted. Probes with the executor, the real writer and the real `perform` on real files (the folder 0o555 for a body with "fail", the first write slow): three saves that replace each other and all fail, the quit writes the last text; the first fails and the other two write; the first writes and the other two fail, the quit writes the last text over it; `Driver` with a backup of another program, `n`, and a write that fails (the file 0o444): the quit writes "# A mine". `WritesEnded` goes under the lock after the answers of its command, so it never comes before them; `done` lives in the queue of the path, which the writer never removes, so it does not start at 0 again. Mutants K1 (no `WritesEnded`), K2 (one end for each command, not for each request) and K11 (`Driver` sends none) are killed. The open default is not what the code does, and the code is better: the failure of a new note at a free name comes under the new name, where nothing was counted, so the path is failed at once and the quit writes the note there (probe: `…-fresh-2.md` gets the note, `…-fresh.md` keeps the other file). Counts that miss some writes: S76-25. |
| S76-22 | 33e4d2cb: `seen` marks a path gone only when `disk` is some; `seen_failed` counts a busy file as there; the words go to the terminal after the restore; tests `a_busy_file_of_a_failed_write_is_not_gone`, `a_new_note_of_a_failed_write_is_not_gone`, the assert in `a_new_note_written_again_takes_a_free_name` | a critic with a new context that did not write the fix | rejected | fix review of 33e4d2cb: rejected. The new note, the busy file and the words that nobody saw are fixed: mutants K9 (no check of `disk`), K10 (busy not counted) and K18 (no words) are killed. But a file that the load cannot read is still gone, though the comment of `seen_failed` says the opposite. Critic probe (`Driver`, real files): a failed save of A, A 0o000, a reload, A 0o644, the quit: A gets the text, and the terminal says "written again: 2026-11-20-a.md, deleted outside" for a file that no program deleted. Count a path as gone only when the load names it in `gone` or does not find the file (`!path.exists()` in the runtime), not when it is not in `notes`. The words also print when the write of the quit fails again: S76-24. |
| S76-23 | 33e4d2cb: `outside` gives None on a held path; `settle` starts no write while a backup waits; `hold` clears `last_failed`; tests `no_write_starts_while_a_backup_waits`, `no_write_starts_on_a_held_path_at_any_answer`, `a_failure_before_a_backup_waits_is_no_failed_path` | a critic with a new context that did not write the fix | accepted | fix review of 33e4d2cb: accepted. Mutants K4 (`outside` ignores `held`), K5 (`settle` ignores it) and K6 (`hold` keeps `last_failed`) are killed. |
| S76-24 | - | - | - | New in the fix review of 33e4d2cb (brought by it). |
| S76-25 | - | - | - | New in the fix review of 33e4d2cb (brought by it). |
| S76-22 | b4c6124c: every load also looks at the files of failed writes (`loads::said` adds them to `extra`); `seen_failed` counts a file gone only when the load names it in `gone`; tests `an_unreadable_file_after_a_failed_write_is_not_deleted`, `a_load_looks_at_the_files_of_failed_writes`, the new asserts of `a_busy_file_of_a_failed_write_is_not_gone` | a critic with a new context that did not write the fix | rejected | fix review of b4c6124c: rejected. The file 0o000 of the finding is fixed, and mutants M6 (no failed paths in the load) and M7 (every failed file there) are killed. Two cases remain. (a) A file whose folder the load cannot read still counts as gone: `load_notes` names a path gone when `!path.exists()`, and `exists` is false for a permission error. Probe P7 (`Driver`, real files): a failed save of `docs/other/c.md`, its folder 0o000 during a reload, 0o755 again, the quit: `c.md` gets the text, and the terminal says "written again: c.md, deleted outside" for a file that no program deleted. (b) Not every load looks at the failed files: the reloads of `went` and `no_text_chosen` (`src/core/docs/backups.rs:90`, `:153`) go through `files_said`, not `loads::said`. Probe P6: a failed save of A, another program deletes A, a reload marks it gone; then the orphan backup of B is deleted by hand, `went` reloads, and that load clears the mark: the quit writes A again and says nothing. Suggested fix: name a path gone only when `try_exists` gives `Ok(false)` (a read error is no delete); build every load of the docs group in one place that adds the failed paths, and test (a) and (b). |
| S76-24 | b4c6124c: `Writes::written` records a file deleted outside when its write succeeds (`written_again`); `conflict::exit_words` reads it; test `a_deleted_file_whose_write_fails_again_is_not_written_again` | a critic with a new context that did not write the fix | accepted | fix review of b4c6124c: accepted. The words come only from a write that answered with the text: the test of the second quit passes, a write that the exit gives up records nothing, and probe P7 shows the words after a success. Mutant M5 (record without `latest == disk`) survives, but it is harmless: a write with an older text of zendo also made the file again. Nit: `again` is never cleared and keeps the name of that moment, so a file written again and later deleted in zendo or renamed is still named. |
| S76-25 | b4c6124c: `loads::write` builds each `Out::Write` of the docs group and counts it (`WritesMsg::Sent`); `sent` clears `failed`; each text keeps the paths its requests went under (`via`), and `WritesEnded` of a path settles every text that sent under it; `settle` gives `Resend`; tests `each_write_that_starts_is_counted`, `each_write_is_built_in_one_place`, `a_renamed_text_settles_under_its_old_name` | a critic with a new context that did not write the fix | accepted | fix review of b4c6124c: accepted. `Cmd::WriteNote` is built only in `files_apply::docs_msg` from `Out::Write`, which only `loads::write` builds, and `Ends::send` is called only from `sent`; outside the docs group (float, quit, notes in no file, `change_doc`) every write goes through `write_doc`. Probes with the executor, the real writer and the real `perform` on real files: E1 (a slow write, a rename of the tree, a write of the old name that fails after the move: the text is failed under the new name, and the quit writes it there), E2 (the same, and a new document takes the old name while the old request runs: the renamed text settles only when the request of the new document ends too, a delay with no wrong state; both files end right), E3 (three requests that replace each other, a rename, a failure: the quit writes the last text); `Driver` probes P3 (a placed new note whose write fails: counts 1 and 1 under each name, the note goes to the free name, the other file stays) and P4 (the recovered file with typed words of the finding: 1 sent and 1 ended after `y`, 2 and 2 after a save). `via` grows only by the names of one waiting text and goes with it. Mutants M1 (`sent` keeps `failed`), M2 (no `via`), M3 (an end settles only its own path), M4 (`settle` ignores `via`), M8 (`loads::write` counts nothing), M9 and M15 (the merge or the save not built in `loads::write`) and M14 (`any` for `all`) are killed. M10, M11 and M12 (`write_on`, `went`, the resend not built in `loads::write`) are killed only by `each_write_is_built_in_one_place`, a test that reads the source. K7 (`written` keeps `last_failed`) survives; the argument holds: a `Written` with a body other than the text that waits comes only while a later request is out, whose answer sets or clears the mark, or after the text changed under a hold, which clears it; no path to it was found. The open default is fine: a failed file is in the load as `extra`, and the library keeps the text of zendo for it while it waits; a file outside the notes was in the library already (it was written as a document, `has_text`), so no other file shows (probe P8: the file comes back from another program, the library keeps the failed text, the quit merges and keeps both, `c.md~~`). A move that `move_file` asks for leaves the writes under the old name: S76-26. |
| S76-26 | - | - | - | New in the fix review of b4c6124c (not brought by it). |
| S76-22 | 0a345e43: `load_notes` names a path gone only when `try_exists` gives `Ok(false)`; every load of the docs group is built in `loads::said`, which adds the failed paths (`files_said` removed), also the reloads of `went` and `no_text_chosen`; tests `a_file_that_cannot_be_looked_at_is_not_gone`, `every_load_looks_at_the_files_of_failed_writes`, the count of `Cmd::LoadNotes {` in `each_write_is_built_in_one_place` | a critic with a new context that did not write the fix | accepted | fix review of 0a345e43: accepted. Both cases of the last rejection are fixed. (a) Probe P6 (`Driver`, real files): a failed save of `docs/other/c.md`, its folder 0o000 during a reload, 0o755 again, the quit: `c.md` gets the text and no words go to the terminal. (b) `Cmd::LoadNotes` is built only in `loads::said`, and every `FilesMsg::Reload` of the docs group goes through it; the app drops `Effect::Load`. Mutants M1 (`!path.exists()` back), M2 (the reload of `went` with no failed paths) and M7 (the same in `no_text_chosen`) are killed. An error of the look now counts as "there", so a load that cannot look clears the mark of a file that another program deleted, and the words of S76-17 are lost: S76-28. |
| S76-24 | 0a345e43 (the nit): `Writes::renamed` renames a path of the list of files written again, `Writes::deleted` drops it; test `a_file_written_again_follows_its_rename_and_its_delete` | a critic with a new context that did not write the fix | accepted | fix review of 0a345e43: accepted. Mutants M5 (no rename of the list) and M6 (no drop) are killed by the test. The rename of `Followed` goes through the same `renamed`. |
| S76-26 | 0a345e43: `Effect::Followed { old, target }`; at the answer of the move of `move_file`, `Docs::moved` moves the editors and the waiting writes (`follow_writes`: editor `Moved`, `WritesMsg::Renamed`); test `a_move_that_the_core_asks_for_takes_its_failed_write` | a critic with a new context that did not write the fix | accepted | fix review of 0a345e43: accepted. Probe P1 (`Driver`, real files, the answers in the order of the lane): the write of the title fails, the move is done, the quit: `b.md` gets the title, `a.md` does not come back. Probe E1 (the executor with the real writer and `perform`): a write of `a.md`, the move, a write of `a.md` asked after it: the answers come as the write of the title, its end, the move, then the second write under the new name (`NoteWritten` of `b.md`) with its end under the old name (`WritesEnded` of `a.md`); `via` settles it. A save asked between the move and its answer that fails (P7) is failed under `b.md` and written there at the quit. A refused move (P4, the name exists) keeps the editor and the failed title under `a.md`; the quit writes `a.md`, and the other file stays. Mutant M3 (no `Followed` arm) is killed; M4b (the writes follow, the editor does not) passes the whole suite: S76-29. The comment of `move_file` says that the runtime answers the writes of the old name under that name; a write asked after the ask runs after the move and answers under the new name. A save between the ask and the answer with no write out meets its own text: S76-27 (not brought by it). |
| S76-27 | - | - | - | New in the fix review of 0a345e43 (not brought by it). |
| S76-28 | - | - | - | New in the fix review of 0a345e43 (brought by it). |
| S76-29 | - | - | - | New in the fix review of 0a345e43. |
| S76-27 | 78ba6065: `Docs.moving` (old → new) is set by `Msg::Moved { editors: false }` and removed by the undo of a refused move and by `Effect::Followed`; `loads::save` takes `known` under the new name while a move of the path waits and sets `HasText` under that name; tests `a_save_while_a_move_waits_has_the_base_of_the_moved_note`, `a_save_after_a_refused_move_has_the_base_of_the_note` | a critic with a new context that did not write the fix | rejected | Fix review of 78ba6065: rejected. The case of the finding is fixed. Probe P1 (`Driver`, real files, the commands in the order of the lane) and probe E1 (the executor with the real writer and `perform`) both have a save during the move. It lands once in `title.md`, with no `title.md~~`, no `a.md` and no question, and the library lists only the new name. A second save and the quit land there too. With the lookup of before (mutant `named = path`), P1 gives `title.md~~` and the question again. A refused move (P2, the name exists on the disk) and a failed move (P3, a folder at 0o555, "rename failed: Permission denied") with a save in the window now land in `a.md` with no question; before 78ba6065 they made `a.md~~`. The next saves, the quit, and a second move of the same note (to `c.md` after P2, to `title.md` after P3) all land once. The open default of the progress line (a `Refusal::Failed` move stays in `moving`) does not hold. `file_refused` calls `undo_move` for `Failed` as for `Exists` (`files_apply.rs:168-178`), so the entry ends, as P3 shows. Mutants M1 (`named = path`), M2 (`HasText` under the old name) and M3 (no undo of `moving`) each fail one new test. But the lookup gives the base of the moved note to every write of the old name. A new note that takes the free old name while the move waits overwrites the moved note with no question (P5c, E2): S76-30, brought by this fix. Two moves before the first answer still send the save to a wrong file, as before the fix: S76-31. |
| S76-28 | 78ba6065: `loads::seen_failed` takes the notes, the gone and the busy files of the load: a file read or busy is there, a file named gone is gone, any other keeps its mark; test `a_load_that_cannot_look_keeps_the_mark_of_a_failed_write` | a critic with a new context that did not write the fix | accepted | Fix review of 78ba6065: accepted. Probes on real files (`Driver`, a failed save of `docs/other/c.md` with its folder at 0o555): P7 deletes `c.md` outside, then reloads with the folder at 0o000 and at 0o755. The mark is gone after each load, and the quit writes "# C mine" with the words "written again: c.md, deleted outside". P8 makes no delete and the same reloads: the mark stays "there", and the quit writes `c.md` with no words. P9 deletes the file, reloads with the folder shut, and then another program writes `c.md` again: the mark becomes "there", and the quit keeps both (`c.md~~`, S76-14), with no words. Mutants M5 (an unknown file counts as there, as before), M6 (busy does not count) and M7 (a read file does not count) fail the new test. |
| S76-29 | 78ba6065: test `the_editor_follows_a_move_that_the_core_asks_for` (the editor holds the old name while the move waits and the new name after it; a new file of the old name after the move has no base); the setup of `a_file_that_cannot_be_looked_at_is_not_gone` opens `files/shut` before the clean folder; the comment of `move_file` | a critic with a new context that did not write the fix | accepted | Fix review of 78ba6065: accepted. Mutant M8 (`follow_writes` does not move the editor, M4b of the last review) and M4 (`Followed` keeps the entry of `moving`) fail the new test. A run of the shut-folder test stopped by a probe panic after the 0o000 leaves `files/shut` at `d---------`. The next run passes, and a run with the setup of before fails at its first write. The comment of `move_file` holds: in E1 the write asked after the move runs on the new file, `NoteWritten` comes under the new name, and `WritesEnded` under the old name. The last check of the new test (no base after the move) does not cover the time while the move waits: S76-30. |
| S76-30 | - | - | - | New in the fix review of 78ba6065 (brought by it). |
| S76-31 | - | - | - | New in the fix review of 78ba6065 (not brought by it). |
| S76-30 | 8a639ebb: `name_known` asks `Docs::moves_from`, so `new_note_path` and `name_by_title` skip the old name of a waiting move; `docs::Msg::Write` has `new` (the first save of a new note, set by `write_note`), and `loads::save` takes the base of the moved note only when `new` is false; tests `a_new_note_at_the_name_of_a_waiting_move_loses_nothing` (`Driver`, `move_asked`), `a_new_note_at_the_old_name_does_not_write_over_the_moved_note` (executor), `a_new_note_does_not_take_the_name_of_a_waiting_move` | a critic with a new context that did not write the fix | accepted | Fix review of 8a639ebb: accepted. Mutant M1 (no `moves_from`) fails `a_new_note_does_not_take_the_name_of_a_waiting_move`. M2 (the base of the moved note also for `new`) fails the executor test. M1 and M2 together, the code of 78ba6065, also fail the `Driver` test. M5 (`write_note` sends `new: false`) and M7 (`save` drops the `new` that it gets) fail `a_new_note_does_not_go_into_a_file_that_is_there`. The identity default holds by the order of the lane. From `move_file` to its `FileDone` in the core, a write of the old name with `new` false comes only from the moved note: its editor, also at the quit; its failed text that the quit writes again; the title (`change_doc` before `move_file`); a task box of the read view, which has the new name. The other ways to a document of the old name run in the lane after the move: the tree "new file" (`MadeFile`), a tree rename into the name (its editor follows at the answer), a file of another program (the load after the move). So their answers come after `FileDone`, which ends `moving` and puts `NoteFollowed` before any later write. An open of a link to the old name that runs before the move reads the moved note itself. A new note cannot take the name (`name_known`). If it did, `new` would take no base (M1 alone passes the `Driver` test for this reason). The title of another note asks `name_known` too. No loss was found. Each answer of a single move (done, `Exists`, `Failed`) ends its entry, and the exit does not depend on it. A chain whose moves are refused keeps the entries for good: S76-33. |
| S76-31 | 8a639ebb: `Docs::moving` follows the chain (a second move of the target carries the first on; a move back ends it); `Context::real` follows `placed` from name to name with a cycle guard; tests `a_second_move_while_the_first_waits_keeps_the_base`, `a_rename_back_while_the_move_waits_keeps_the_base`, `a_command_follows_the_moves_that_the_core_has_not_followed` | a critic with a new context that did not write the fix | rejected | Fix review of 8a639ebb: rejected. The case of the finding is fixed. Probe P3 (the executor with the real writer and `perform`, real files): `move_file(a, b)`, `move_file(b, c)` and a save of `a` before the answers. `c.md` gets the save, `a.md` and `b.md` are not there, and `moving` is empty after the answers. Mutant M4 (no chain line in `moving`) fails `a_second_move_while_the_first_waits_keeps_the_base`. M3 (the one-step `real` of before) fails only `a_command_follows_the_moves_that_the_core_has_not_followed`, a test of the map that touches no file. But `real` also follows a step of one file to a step of another file. A tree rename of another file into the old name sends that file's save to the moved note, where it waits for good with no request out: S76-32, brought by this fix. And the chain of `moving` outlives refused moves: S76-33, brought by this fix. The rename back of the test no longer comes from the title: `name_by_title` asks `name_known`, which now counts the old name, so a second title gives `a-2`, not `a`. Only the undo of a refusal moves back. |
| S76-32 | - | - | - | New in the fix review of 8a639ebb (brought by it). |
| S76-33 | - | - | - | New in the fix review of 8a639ebb (brought by it). |
| S76-32 | 72b3a714: `runtime::perform_files::Placed` numbers each step, and `real` follows a step only to a later one; tests `a_save_of_another_file_does_not_follow_an_older_move` (`perform` on real files), `a_command_follows_the_moves_that_the_core_has_not_followed` (a cycle `a, b, a, b` ends at `b`) | a critic with a new context that did not write the fix | accepted | Fix review of 72b3a714: accepted. Probe P1 with the core and the executor on real files (the shape of the finding, and also a save of the note during the move): `note.md` gets "# C mine", `title.md` gets "# A mine", no write waits, no move waits. P1b: later saves under the names that the core has then go to the same files. 30 chained moves in one step and a save of the first name: only `m30.md` is there, with the save. Mutant C1 (the `real` of 8a639ebb over the new map) fails both tests. A step of one name that another number replaces, or that `NoteFollowed` removes, belongs to the same file in each order of the lane that the probes and the reading found, as the core gets the answers in the order of the lane. `made` is a `u64` that grows by one for each move and placed note: no overflow. The map has one step for each name, and each step ends at `NoteFollowed`. Nit: `perform.rs:42-43` has two empty lines (`rustfmt` would join them; CI does not run it). |
| S76-33 | 72b3a714: `core::docs::moves::Moves`, a list of the asks, each ended by its own answer (`Followed`, or the undo of a refusal with `Follow::Back`); `docs::Msg::Moved { follow: Now \| Asked \| Back }`; test `two_refused_moves_leave_no_move_waiting` | a critic with a new context that did not write the fix | accepted | Fix review of 72b3a714: accepted. Probe P2 (the executor on real files, a folder at 0o555, two chained moves, both refused): `moves_from` is false for the three names. P3: a move refused for `Exists`, then a move to a free name with a save: the save is in `c.md`, nothing waits. Mutants: C2 (`Back` ends nothing) fails two tests, C3 (`Followed` ends nothing) fails `the_editor_follows_a_move_that_the_core_asks_for`, C4 (`to` follows one step) and C6 (a new ask goes first) fail `a_second_move_while_the_first_waits_keeps_the_base`. C5 (`answered` matches the old name only) survives; it is the same while one name has one waiting ask, which `name_known` keeps. Each ask ends at its `FileDone`: a move that is done, refused, or stopped by a waiting backup (`file_op_waits` answers with a refusal); a held move asks nothing. So the list grows only while answers do not come, one entry for each ask. In P2 the library, the recent place and the facts end under the middle name: S76-34. By reading, the load that `move_file` asks runs after the second move and brings the library back (the default of the plan); the keys stay. A refused first move can make the second one rename a file of another program: S76-35. |
| S76-34 | - | - | - | New in the fix review of 72b3a714 (not brought by it). |
| S76-35 | - | - | - | New in the fix review of 72b3a714 (not brought by it). |
| S76-34 | b913c022: `undo_move` takes back the held moves after the refused one, the last first (`Docs::held_after`, `take_back`), then the refused one; tests `a_second_move_waits_for_the_answer_of_the_first` (`Exists`), `two_refused_moves_leave_no_move_waiting` (`Failed`) | a critic with a new context that did not write the fix | accepted | Fix review of b913c022: accepted. Probes (removed) with three moves `a → b → c → d`: the first refused (`Exists`): nothing is sent, the recent place is at `a`, no name waits; the first done and the second refused (`Failed`): `c → d` and `b → c` go back, the recent place is at `b`, no name waits; all done: each answer sends the next move only, and the keys end at `d`. A move back `a → b → a` with the first refused leaves no name waiting. |
| S76-35 | b913c022: `move_file` does not send a move from a name that a waiting move goes to (`Docs::moves_into`); `Moves::release` sends it at the answer `Followed` of the move before it; test `a_refused_move_takes_its_second_move_back_with_it` (`Driver`, a file of another program at the middle name) | a critic with a new context that did not write the fix | accepted, with S76-36 | Fix review of b913c022: accepted. Mutant: `move_file` sends each move at once; `a_refused_move_takes_its_second_move_back_with_it` and `a_second_move_waits_for_the_answer_of_the_first` fail. The file of the other program is never moved, as the held move never reaches the runtime. The default (a released move skips `holds_op`) is accepted, see S76-36. The held move is lost at the quit, and a delete before its release fails: S76-36. |
| S76-36 | - | - | - | New in the fix review of b913c022 (brought by it). |
| S76-36 | 2d2b34d7: `cli::writes_done` also waits while a move of a note waits (`Docs::moves_wait`, `Moves::any`); `files_said` refuses a tree delete or rename of a name that a waiting move goes to with "the move of <name> waits: try again in a moment" (default of C42: refuse, not queue); tests `the_exit_waits_for_a_held_move` (the executor on real files), `a_delete_of_a_note_whose_move_waits_waits_for_it` | a critic with a new context that did not write the fix | accepted, with S76-37, S76-38, S76-39 | Fix review of 2d2b34d7: accepted. Both paths of the finding are fixed. Mutants: `writes_done` without `moves_wait` fails `the_exit_waits_for_a_held_move`; no guard fails `a_delete_of_a_note_whose_move_waits_waits_for_it`; a guard for the delete only passes (S76-39). Probes on real files (the executor with the real writer and `perform`): P1, two moves with a file of another program at `b.md` and the quit: the exit ends in 8 ms with `Ends(None)`, `a.md` has "# A", `b.md` the other text, no `c.md`, the recent place names `a.md`, no move waits, and the screen says "a file with that name exists". P3a, a tree rename of the note `c → d` before the answers: no command, the message; after the answers `c.md`; the rename again goes once, to `d.md`, with the recent place. P3c, a delete before the answers: only `a → b` sent, the message; after the answers `c.md`; the delete again sends one `Delete`, the file is gone, "deleted …". The refused intent stays as a message until it times out; the user does it again, and no text is lost (the C42 default, accepted: the wait is the time to one answer). The exit limit holds with a move that does not end (P2), but the screen and the message do not name the move: S76-38. A rename of another file into the target of the held move: S76-37. |
| S76-37 | - | - | - | New in the fix review of 2d2b34d7 (brought by b913c022). |
| S76-38 | - | - | - | New in the fix review of 2d2b34d7. |
| S76-39 | - | - | - | New in the fix review of 2d2b34d7. |
| S76-37 | ffc703b7: `file_op` with `waits_for_a_move` refuses a `Delete` or `Make` at a name that a waiting move goes to, and a `Move` whose old name or target is such a name, with "the move of <name> waits: try again in a moment"; test `a_rename_onto_the_name_of_a_waiting_move_waits_for_it` | a critic with a new context that did not write the fix | accepted, with S76-40 | Fix review of ffc703b7: accepted. Probes with the executor, the real writer and `perform` on real files, the answers pumped: a tree rename of `x.md` onto `c.md` (the target of the held move) before the answers sends nothing and shows the message; after the answers the disk has the note in `c.md` and `x.md` as it was, and the facts of each file stay with it. A rename of `x.md` onto `b.md` (the middle name) is refused the same way; after the answers the rename goes once and `b.md` has the text of `x.md` with its facts. Hand mutants: the `Move` arm checks only the old name, and `Make` goes: each fails the new test. A new folder at the target, or a rename of the folder that holds the chain, passes the guard: S76-40. |
| S76-38 | ffc703b7: `draw_saving` asks `!cli::writes_done(app)`; `exit::given_up` names the running writes and the waiting moves ("the move of <old> to <new>"), all waiting moves while the lane runs and only the held ones after it, and says the backup words only when a write is named or the change is the write of a document; tests `the_exit_that_waits_for_a_move_shows_it_and_names_it`, `a_held_move_is_named_when_the_move_before_it_ended` | a critic with a new context that did not write the fix | accepted | Fix review of ffc703b7: accepted. Hand mutants after a control run of the 23 tests of `runtime::exit`: `draw_saving` with `none_runs` (killed), `moves_waiting(true)` always (killed), `moves_waiting(false)` always (killed), the backup words always (killed by both new tests). The backup words for a write only when its path is named (no second half) survive, the gap that the fix names; the second half matters only when the change of the lane is `NoteFollowed` or the writer did not settle while the docs group has no running write, so the gap is low. The default (while the lane runs every waiting move is named) also names a sent move that the lane ended during the wait of `end`, whose answer nobody reads then; the window is the time between the limit of `leave` and the close of the lane, so the default is accepted. A held move that never went now gives a message where there was none: right, as its file stays at the middle name. |
| S76-39 | ffc703b7: test `a_rename_of_a_note_whose_move_waits_waits_for_it` (a rename of the note at its last name before the answers) | a critic with a new context that did not write the fix | accepted | Fix review of ffc703b7: accepted. Hand mutant: the `Move` arm checks only the target: the new test fails. The guard for the delete only, the mutant of S76-39, leaves every `Move` unchecked, so it fails the same assert (not run). |
| S76-40 | - | - | - | New in the fix review of ffc703b7 (brought by b913c022). |
| S76-40 | ed5948c3: `Docs::moves_under` (`Path::starts_with`, by components) guards `Delete`, `Make`, `MakeFolder` and both names of a `Move`; test `a_folder_operation_on_the_names_of_a_waiting_move_waits_for_it` (a folder at the target, a rename and a delete of the folder of the chain, a folder with a longer name goes) | a critic with a new context that did not write the fix | accepted, with S76-41 | Fix review of ed5948c3: accepted. `starts_with` compares components, so `notes-old` does not match `notes`. Hand mutant: `goes_under` as an equal name fails the new test. A path inside a waiting target still goes, and the runtime then makes the target a folder: S76-41. |
| S76-41 | - | - | - | New in the fix review of ed5948c3 (brought by b913c022). |
| S76-41 | 6b81deb9: `Moves::goes_under` also matches a path inside a waiting target (`path.starts_with(&ask.new)`); test `a_name_inside_the_target_of_a_waiting_move_waits_for_it` (a folder, a file and a move inside the target wait; `c.md.old` beside it goes) | a critic with a new context that did not write the fix | accepted | Fix review of 6b81deb9: accepted. `starts_with` compares components. Hand mutant: `goes_under` without the new clause fails the new test. |
| S76-45 | - | - | - | New in the review of 8f73963a (the behavior is older). |
| S76-46 | - | - | - | New in the review of 8f73963a. |
| S76-45 | b7802096: `draw_saving` shows " saving… " whenever `cli::writes_done` is false, also with no quit; test `a_write_that_runs_shows_in_the_status_bar` (holds the `WriteNote` of `esc` with `commands_of`, draws, then does it) | a critic with a new context that did not write the fix | accepted, with S76-50 | Fix review of b7802096: accepted. Hand mutant after a control run: `draw_saving` only at a quit fails the new test. It does not stick: a write that ends, fails (`failed`) or waits for the choice of a backup (`held`) leaves `running_paths`, and a waiting move ends with its answer; a write that never answers shows "saving…" while it waits, which is what WRITE-4 asks. The text stands over the right end of the status bar, as at the exit; in the real binary it flickers for one frame at each save (S76-50). |
| S76-46 | b7802096: `has_note` (the notes of the library hold the note, and no flash says "deleted"); the three tests check the model before the answer, the third with `commands_of` and `perform_now` | a critic with a new context that did not write the fix | accepted | Fix review of b7802096: accepted. Hand mutant after a control run: `file_op` calls `file_deleted` before it pushes the `Delete`: all three tests fail, at their new checks. The third test still does not count the failure texts, which S76-46 also suggests; one flash replaces the other, so the gap is small. |
| S76-50 | - | - | - | New in the fix review of b7802096. |
| S76-50 | ba21fe80: `wake::follow_writes` at the end of each step keeps the time since writes run or wait; `SAVING_AFTER` (300 ms) and the timer `saving`; `draw_saving` shows the text after that time, or at once while the quit waits; tests `a_write_that_runs_shows_in_the_status_bar`, `a_fast_write_does_not_cover_the_status_bar` | a critic with a new context that did not write the fix | accepted, with S76-55 | Fix review of ba21fe80: accepted. A write that ends within 300 ms shows nothing. A held write shows after the timer, and the end of the write clears the time and the timer at the end of its step. The quit shows the write at once: hand mutant after a control run, `saving_shows` with no quit, fails four tests of `runtime::exit`. The delay is not in WRITE-4 (S76-55). |
| S76-55 | - | - | - | New in the fix review of ba21fe80. |

## Checks run

In the worktree `critic-s0-s73x` (detached at 6fc01c16):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  is clean; 2,437 tests passed, 7 skipped; the doc tests pass. 122 s.
- The probes above, with an executor and a fake disk, and the driver probe on real files: they show
  S76-1, S76-2, S76-3, S76-4 and the quit with a held write.
- 12 manual mutants (see Mutations).
- All probes were removed after the review; `cargo clean` of the review target.

Fix review of e2a9ab22, in the worktree `critic-s0-s76f` (detached at 0835cb86, whose parent is
e2a9ab22), while other agents used the machine:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  is clean; 2,470 tests passed, 7 skipped; the doc tests pass. 122 s.
- Exit probes (`src/runtime/exit_probe_tests.rs`, an executor with a fake disk and the real
  `settle_quit`): a write that never ends with a shell in a terminal slot (2 calls of `exit`, 1.00 s
  for a limit of 500 ms: S76-2); a failed write of `a.md` and then of `b.md` (`Stays`, then
  `Ends(None)`: S76-3); the float with writes of 300 ms and a limit of 500 ms (2 writes, a give-up
  named: S76-9); the float with a quit that did not save and a failing disk (`Ends(None)`, no
  message: S76-9).
- 16 manual mutants N1-N16 of `exit.rs`, `writes.rs`, `float.rs`, `ui/mod.rs`, `executor.rs`,
  `lane.rs`, `files_apply.rs` and `files.rs`, each with the 197 tests whose names match
  `exit|quit|writes|saving|not_saved|failed_write|lane|orphan|float|stop`: 13 killed; N4 (a write
  that ends does not clear the stop), N8 (no "saving…" in the pass of the float) and N16
  ("saving…" with no write that waits) survive.
- All probes were removed after the review; `cargo clean` of the review target.

Fix review of f9063226, in the worktree `critic-s0-x6` (detached at 00732c50, whose parent is
f9063226), while other agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,505 tests passed, 7 skipped; the doc tests pass.
- `cargo test --lib runtime::exit::tests` 5 times: `the_quit_saves_once_before_the_wait` fails each
  time (S76-13).
- Probe (`exit_tests.rs`, the fake disk, the real `settle_quit`): a failed write after
  `finish_write` and then a quit: mode `Read`, `dirty` false, `Ends(None)`, no write (S76-12).
- 12 manual mutants E1-E12 of `writes.rs`, `tui/mod.rs`, `cli.rs`, `input.rs`, `exit.rs`, `lane.rs`
  and `upgrade.rs`, each with the 236 tests whose names match
  `exit|quit|stop|way_out|last_words|lane|close|writes|saving|not_saved|failed_write|float`: E1,
  E2, E5, E7, E8, E10, E11 killed; E3, E6, E9, E12 survive, also with the whole suite.
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 7635fbfd, in the worktree `critic-s0-q9` (detached at 7635fbfd), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,515 tests passed, 7 skipped; the doc tests pass.
- `cargo test -q --lib runtime::exit::tests` 5 times: 19 passed each time (S76-13).
- Driver probes on real files (`tests/q9_probe.rs`, the notes folder 0o555 for the first write):
  a failed write in read mode and the quit with a fine disk: the file keeps the old text, the
  editor takes it (S76-15); the same with a change from outside before the quit: the failed text
  goes over it (S76-14); a failed save and a second save in write mode: the old text (S76-15, at the
  parent too); a new note: the retry writes it.
- 6 manual mutants: Q1 (`leaving` makes a new deadline at each call), E9 (no `way_out`), Q5 (`ask`
  keeps the failed text) killed; Q2 (a new deadline at each turn of the loop), Q3 (no filter of
  deleted documents), Q4 (no move at a rename) survive, Q3 and Q4 with the whole suite.
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 5ea955dd, in the worktree `critic-s0-f5` (detached at 5ea955dd), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,526 tests passed, 7 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests` 3 times: 19 passed each time.
- Driver probes on real files (`tests/f5_probe.rs`, the folder of the note 0o555 for the failed
  write): a change from outside that meets the failed text (backup and question, S76-14); the retry
  at the quit fails again, then a second quit; a merge in write mode after a change from outside; an
  outside delete and an outside move of the folder (the file comes back, S76-17); two documents;
  undo and redo after a failed save, and an undo whose save fails; a second failure and then a save;
  a failed new note and a file of its name from outside (S76-18); write mode again after a change
  from outside, also under M2.
- A probe of the model alone (`writes_tests.rs`): a queued request that runs after the failure on a
  missing file leaves the path waiting for ever (S76-19).
- 13 manual mutants, each with the 240 tests whose names match
  `exit|quit|writes|saving|failed|not_saved|stop|load|deadline|then|undo` and all of
  `write_conflicts`: Q2, Q4, M1, M5, M9, M12, M13, M14 killed; Q2c, M2, M7, M8, M11 survive (S76-20).
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 20e48b11, in the worktree `critic-s0-f6` (detached at 20e48b11), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc` (with `CARGO_INCREMENTAL=0` after a crash of rustc and of the linker): clippy is clean;
  2,538 tests passed, 7 skipped; the doc tests pass. `cargo test -q --lib runtime::exit::tests` 3
  times: 20 passed each time.
- Probes: the executor with the real writer and a failing fake disk (three writes while one runs,
  S76-21); `Driver` on real files with the replace of the writer done by hand, and with a backup of
  another program and a failed write after `n` (S76-21; both also at the parent 2bd166bf, which
  wrote the text); a failed new note, a load and the quit (S76-22); the model alone with a held
  path (S76-23).
- 16 manual mutants, each with the 518 tests whose names match
  `writes|exit|quit|fail|saving|stop|load|undo|conflict|backup|note|then|deadline|outside|merge` and
  all of `write_conflicts` and `new_note`: M2, M7, M8, M11, O1, O2, O3, O4, O6, O7, O8, O12 killed;
  O5, O9, O10, O11 survive.
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 33e4d2cb, in the worktree `critic-s0-f7` (detached at 33e4d2cb), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,547 tests passed, 8 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests` 3 times: 21 passed each time.
- Probes with the executor, the real writer and the real `perform` on real files (a body with
  "fail" runs with its folder 0o555, a body with "slow" waits 300 ms first): r1 to r4 (three or two
  saves that replace each other, with failures at each place, then the quit) and r5 (S76-19 on a
  missing file): the file always ends with the last text (S76-21, S76-19).
- `Driver` probes on real files: a backup of another program, `n`, a failed write and the quit
  (S76-21); a new note at a free name whose write fails (the open default); the retry of a file
  deleted outside fails twice (S76-24); a file that the load cannot read (S76-22); the choice on a
  recovered file with typed words, with a temporary accessor of the counts (S76-25).
- 18 manual mutants K1 to K18 and a control run, each with the 631 tests whose names match
  `writes|exit|quit|fail|saving|stop|load|conflict|backup|note|then|outside|merge|writer|ended|held|known|gone|words|replace|undo|placed|free`
  and all of `write_conflicts` and `new_note`: K1 to K6, K8 to K13 and K18 killed; K7, K14, K15,
  K16 and K17 survive (S76-25).
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of b4c6124c, in the worktree `critic-s0-f8` (detached at b4c6124c), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,555 tests passed, 8 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests` 3 times: 21 passed each time.
- Probes with the executor, the real writer and the real `perform` on real files (a body with
  "slow" waits 300 ms, a body with "fail" fails while the probe says so): E1 to E3 (renames of the
  tree with requests out, S76-25) and E4 (the title of a closed float, `move_file`, S76-26).
- `Driver` probes on real files, with a temporary accessor of `Writes`: P3 (a placed new note
  whose write fails), P4 (the choice on a recovered file with typed words, S76-25), P6 (the load of
  `went` clears the mark of a deleted file, S76-22), P7 (a folder 0o000 during a load, S76-22), P8
  (a failed file outside the notes that comes back, the open default).
- 15 manual mutants and a control run, each with the 665 tests whose names match
  `writes|exit|quit|fail|saving|stop|load|conflict|backup|note|then|outside|merge|writer|ended|held|known|gone|words|replace|undo|placed|free|counted|built|renamed|again`
  and all of `write_conflicts` and `new_note`: M1 to M4, M6 to M12, M14 and M15 killed (M10 to
  M12 only by the test that reads the source); K7 and M5 survive.
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 78ba6065, in the worktree `critic-s0-f10` (detached at 78ba6065), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,597 tests passed, 8 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests` 3 times: 20 passed each time.
- `Driver` probes on real files, with the commands of the core held (`alone`) and then done in the
  order of the lane: P1 (a save while the move waits), P2 (a refused move, the name on the disk),
  P3 (a failed move, a folder at 0o555), P4 (a move and a move back), P5 and P5c (a write and a new
  note at the old name), P6 (two moves), P7 to P9 (loads that cannot look). Each probe ran also
  with the lookup of before (`named = path`) as a control.
- Executor probes with the real writer and `perform` on real files: E1 (P1), E2 (P5c).
- 8 manual mutants M1 to M8 of `loads.rs` and `docs.rs` after a control run (79 tests of
  `core::app::files_apply`, `core::docs`, `runtime::perform`, `core::app::writes`): all killed.
  The setup of the shut-folder test was checked with a run stopped after the 0o000.
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 8a639ebb, in the worktree `critic-s0-f11` (detached at 8a639ebb), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,609 tests passed, 8 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests`: 20 passed.
- Executor probes with the real writer and `perform` on real files, the commands of one step run
  in the order of the lane: P1 and P1b (a tree rename into the old name and a save, S76-32), P2 (two
  moves that fail, a save, a load and a save, S76-33), P3 (two moves and a save, S76-31). Controls:
  P1 with the one-step `real`, P2 with no chain line.
- 8 manual mutants after a control run, each with the whole suite: M1 (no `moves_from`), M2 (no
  `!new` filter), M3 (one-step `real`), M4 (no chain line), M5 (`write_note` sends `new: false`), M7
  (`save` drops `new`), M8 (M1 on the tests of new notes and moves), M9 (M1 and M2): all killed.
  Under M1, `driver_draw::a_step_alone_gets_the_full_fit_before_the_draw` failed once and passed 3
  of 3 runs on the clean tree (load).
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of 72b3a714, in the worktree `critic-s0-f12` (detached at 72b3a714), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,611 tests passed, 8 skipped; the doc tests pass.
- Executor probes with the real writer and `perform` on real files, the commands of one step run
  in the order of the lane (`pump`, no loads): P1 and P1b (a tree rename into the old name of a
  waiting move, saves of both notes before and after the answers), P2 (two chained moves refused
  in a folder at 0o555; the recent place and the facts, S76-34), P3 (a move refused for `Exists`,
  then a move with a save; then 30 chained moves and a save), P4 (a file of another program at the
  first target, S76-35).
- 6 manual mutants after a control run of 199 tests (`files_apply`, `core::docs`,
  `runtime::perform`, `core::app::writes`, `new_note`, `moves`, and the binaries `rename`,
  `new_note`, `write_conflicts`, `old_name`, `worktree_moves`): C1 to C4 and C6 killed; C5
  survives (the same behavior).
- All probes and mutants were removed after the review; `cargo clean` of the review target.

Fix review of b913c022, in the worktree `critic-s0-f13` (detached at 901af552), while other agents
used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,620 tests passed, 8 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests`: 20 passed.
- Core probes in `files_apply_tests.rs`: three chained moves (all done; the first refused with
  `Exists`; the second refused with `Failed`), a move back to the first name. Executor probes with
  the real writer and `perform` on real files: two moves and the quit in one step, then `finish`
  (S76-36); two moves and a delete of the target before the answers (S76-36).
- Hand mutant after the control run: `move_file` sends each move at once. It fails the two tests of
  S76-35 and makes both probes of S76-36 end with the file at `c.md` or deleted. The files were
  restored with `git checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Fix review of 2d2b34d7, in the worktree `critic-s0-f14` (detached at 2d2b34d7), while other
agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,623 tests passed, 8 skipped; the doc tests pass. `cargo test -q --lib
  runtime::exit::tests`: 21 passed.
- Exit probes in `exit_tests.rs` (`exit` with `settle_quit`): P1 on real files (the first move
  refused), P2 with a fake disk whose move takes 30 s (S76-38). Probes in `files_apply_tests.rs`
  with the executor, the real writer and `perform` on real files, the answers pumped: P3a (a
  rename of the note while its move waits, then again), P3b (a rename of another file into the
  target, S76-37), P3c (a delete before and after the answers).
- Hand mutants after the control run: `writes_done` without `moves_wait` (killed), no guard
  (killed), a guard for the delete only (survives: S76-39). The files were restored with `git
  checkout`; the probes were removed, and `cargo clean` ran in the worktree.

Fix review of ffc703b7, in the worktree `critic-s0-f15` (detached at ffc703b7), while other
agents used the machine:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy is clean; 2,631 of 2,632 tests passed, 8 skipped; `page_up_from_the_end_shows_every_line`
  aborted once with "free(): invalid size" (the known fault of the machine under load) and passed
  alone. The doc tests pass. `cargo test -q --lib runtime::exit::tests`: 23 passed.
- Probes in `files_apply_tests.rs` with the executor, the real writer and `perform` on real files,
  the answers pumped: a rename of another file onto the target and onto the middle name of a held
  move (S76-37), a new folder at the target, a rename and a delete of the folder of the chain
  (S76-40).
- Hand mutants after the control runs: the `Move` arm with the old name only, with the target
  only, `Make` unchecked, `draw_saving` with `none_runs`, `moves_waiting(true)` and
  `moves_waiting(false)` always, the backup words always (all killed), the backup words without
  the change of the lane (survives, the named gap). The files were restored with `git checkout`;
  the probes were removed, and `cargo clean` ran in the worktree.

Fix review of ed5948c3 (S76-40), in the worktree `critic-s0-g1` (detached at 90cdaa97), with the
review of 8.5b (the checks are in `2026-12-07-tea-stage8-part1.md`):

- Probe in `files_apply_tests.rs` with `moving_twice`: `MakeFolder`, `Make` and a `Move` to a
  path inside the held target all go (S76-41).
- Hand mutant after the control run: `goes_under` as an equal name, killed by the new test. The
  files were restored with `git checkout`, and the probe was removed.

Fix review of 6b81deb9 (S76-41) and review of 8f73963a (S76-45, S76-46), in the worktree
`critic-s0-g3` (detached at 8f73963a); the full checks are in `2026-12-07-tea-stage8-part1.md`:

- Hand mutants after the control runs: `goes_under` without the clause of 6b81deb9 (killed by
  `a_name_inside_the_target_of_a_waiting_move_waits_for_it`); a failed write marked as saved
  (killed by `a_failed_write_keeps_the_text_as_not_saved`); a delete in `update`, a dropped
  answer, a dropped failure (killed); the delete taken as done at the decision (survives, S76-46).
- Probe in `tests/write_conflicts.rs`: the screen while `WriteNote` of `esc` has no answer
  (S76-45). The files were restored with `git checkout`; the probe was removed, and `cargo clean`
  ran in the worktree.

Fix review of b7802096 (S76-45, S76-46), in the worktree `critic-s0-g4` (detached at b7802096);
the full checks are in `2026-12-07-tea-stage8-part1.md`:

- Hand mutants after the control runs: `draw_saving` only at a quit (killed by
  `a_write_that_runs_shows_in_the_status_bar`); the delete taken as done at the decision (killed
  by the three tests of `core_messages`). The files were restored with `git checkout`.
- Real binary in tmux with the raw output of the pane: typing, two autosaves and `esc` (S76-50).

Fix review of ba21fe80 (S76-50), in the worktree `critic-s0-g6` (detached at ba21fe80):

- `cargo clippy --all-targets -q -- -D warnings`: no warning. `cargo nextest run --no-fail-fast
  -j 16`: 2,681 passed, 8 skipped. `cargo test --doc`: passed.
- Hand mutant after a control run: `saving_shows` with no quit (killed by four tests of
  `runtime::exit`). The file was restored from its copy.
