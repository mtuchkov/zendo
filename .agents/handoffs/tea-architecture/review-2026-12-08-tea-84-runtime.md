---
status: "completed"
date: "2026-12-08"
scope: "git diff 44ae58ee..3f9d860f on the branch tea-architecture: src/runtime, src/session, src/docs, src/atomic and the other services outside src/core and src/text"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the runtime and the services of the TEA move (part 8.4b)

This review is part 8.4b of the final review of the branch before it becomes one commit on
`main`. It looks at the seams that a review of single commits cannot see: between the writer of the
documents, the watch, the exit and the model, and between the threads of the runtime and the
services. The reviews of single commits in `2026-12-0[3-7]-*.md` were not done again. Result: one
high finding, where the sync of the notes commits a note that a write in place has half written,
and five lower findings.

## Scope

Reviewed: the writer (`runtime/writer.rs`), the lane and the executor, the exit
(`runtime/exit.rs`, `runtime/terminal.rs`), the frame writer and the way back (`frames.rs`,
`tty.rs`, `terminal_panic.rs`, `terminal_frame.rs`), the sources and the folder watch, the write in
place and its lock (`src/atomic`), the terminals (`session/pty_io.rs`, `stops.rs`, `teller.rs`,
`watch.rs`, `mod.rs`), the sync of the notes, the music tell and the telemetry flush.

Not reviewed: `src/core` and `src/text` (parts 8.4a and 8.4c), and the findings that the earlier
reviews already hold (for example S71-3, S76-7, S76-10, S81-1, S81-12, S81-53, S81-81, S81-100).

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| B4B-1 | high     | `src/setup/sync/git.rs:58`, `src/setup/sync/syncer.rs:61`, `src/atomic/in_place.rs:47` | The periodic sync of the notes runs `git add -A` without the locks of the writes: it commits and pushes a note that a write in place has truncated, and a `git` that dies by `SIGBUS` on a note that shrinks under it leaves `.git/index.lock`, which stops every later sync. | NOTESREP-2, NOTESREP-16, WRITE-17, FAIL-1 | fixed (fa126108, 77df779d, 9eed8204, 01a9dc12, f733060a, b7ac3315, ae9f0136; fix review accepted) |
| B4B-2 | medium   | `src/runtime/exit.rs:111`, `src/runtime/terminal.rs:74` | A way out of the loop with no exit (the writer of the frames stopped, an error of the draw) does not save the text that waits for the autosave: up to 1.5 s of typing, or a version whose write failed, is lost. A panic of the loop loses it too. | WRITE-7, FAIL-1 | fixed (00f4c4ed, d1d4d310, 9b778114, 24b7bedc, d02ee04c; fix review accepted) |
| B4B-3 | low      | `src/runtime/executor.rs:243-245`, `src/telemetry/mod.rs:190` | `Executor::finish` gives the lane a full `limit` again after the terminals and the telemetry took their time: the exit is longer than its one limit. | WRITE-7 (S76-2), TELEM-9 | fixed (00f4c4ed; fix review accepted) |
| B4B-4 | low      | `tests/responsiveness.rs:30-35`, `src/runtime/driver_steps.rs:16-19` | `every_action_gets_a_time` fails on a loaded machine: it failed in the full run of the base, and in 2 of 6 runs alone. | RESP-1 | fixed (ace6a072; fix review accepted) |
| B4B-5 | low      | `src/session/stops.rs:56`, `src/session/mod_tests.rs:175` | No test holds the guard that `Stopped::kill` sends no `SIGKILL` to the pid of a program that its waiter reaped. | SESSIONS-19 | fixed (00f4c4ed; fix review accepted) |
| B4B-6 | low      | `src/runtime/executor.rs:167-171` | `Executor::term_news` has no caller: the driver of the tests asks `Services` directly, and the loop gets the news with the messages of the services. | - | fixed (00f4c4ed; fix review accepted) |
| B4B-10 | medium  | `src/setup/sync/stage.rs:29-41`, `src/atomic/lock.rs:17-18` | The sync holds the shared locks of the changed notes for the whole `git commit`, which runs the hooks and the signing of the user. When the commit takes more than the 1 s of tries of a write, a save of such a note fails with "a second zendo holds its lock", and during the exit zendo stays open. | WRITE-17, NOTESREP-2, FAIL-6 | fixed (77df779d; fix review accepted) |
| B4B-11 | low     | `src/setup/sync/stage.rs:62-69`, `src/runtime/perform_files.rs:93-95` | A new note that goes away between its hold and `git add` (a delete or a move of zendo, which take no lock, or a change of another program) makes `git add` fail with "pathspec ... did not match any files": the sync shows a failure, and at the exit it does not push. | NOTESREP-2, NOTESREP-8, FAIL-1 | fixed (77df779d; fix review accepted) |
| B4B-12 | low     | `src/setup/sync/stage.rs:36-40` | Each changed path goes on the command line of `git add`, `git diff` and `git commit`. With about 2 MB of changed names, git does not start ("Argument list too long") in each interval, and the sync never commits again. | NOTESREP-2 | fixed (77df779d; fix review accepted) |
| B4B-20 | medium  | `src/runtime/exit.rs:114-120`, `src/runtime/exit.rs:96-105` | After the fix of B4B-2, a way out that writes the text that waits always says that zendo ended before that write ended, though the write ended. The terminal then shows a false message about a backup, and the last sync of the notes does not run. | WRITE-7 (S76-5, S76-10), FAIL-1 | fixed (d1d4d310, 9b778114, 24b7bedc, d02ee04c; fix review accepted) |
| B4B-21 | low     | `src/runtime/exit.rs:117-118`, `src/core/app/conflict.rs:110-124` | When the draw fails after a quit already ran its save step, `way_out` runs the save step again: the same text goes to the disk twice, and a failed write gets two more tries, not one. | WRITE-7 (S76-12) | fixed (d1d4d310; fix review accepted) |
| B4B-30 | high    | `src/setup/sync/settle.rs:16-34`, `src/setup/sync/land.rs:163-171`, `src/setup/sync/git.rs:146-152` | The sync writes into the notes each change from `base` to `HEAD`, also when no pull moved `HEAD`. After `git reset HEAD~1` of the user, or after a rebase of the stage that stopped halfway and that the sync then aborts, it writes the older text over the notes, and the typed text is only in the reflog. | NOTESREP-3, FAIL-1, FAIL-2, WRITE-17 | fixed (9eed8204; fix review accepted) |
| B4B-31 | low     | `src/setup/sync/settle.rs:16-34`, `src/setup/sync/land.rs:163-171` | A commit of the user in the notes folder, followed by a save of zendo of a committed note, stops the sync with a false conflict, and no note syncs until the user commits again. | NOTESREP-3, FAIL-1 | fixed (9eed8204; fix review accepted) |
| B4B-32 | medium  | `src/setup/sync/settle.rs:16-34`, `src/setup/sync/git.rs:142-155` | While a pulled note waits, `HEAD` and the shared index hold the remote text and the notes the old one: `git status` shows a change that nobody made, and a commit of the user with `-a` drops the remote edit with no conflict. | NOTESREP-3, FAIL-1 | fixed (9eed8204, 01a9dc12; fix review accepted) |
| B4B-33 | medium  | `src/setup/sync/mirror.rs:87-110` | The sync copies and commits a note whose backup `name~~` waits: a note that a crash of zendo left half written goes into a commit and to the other machines. | NOTESREP-2, WRITE-17, WRITE-23, FAIL-2 | fixed (9eed8204; fix review accepted) |
| B4B-40 | medium  | `src/runtime/exit.rs:127-130`, `src/core/app/files.rs:131-143` | After the fix of B4B-20, a write of a way out that fails leaves no word on the terminal: the text that waited is not saved, and zendo ends with only the error of the draw. | FAIL-2, WRITE-7, FAIL-6 | fixed (9b778114; fix review accepted) |
| B4B-41 | low     | `src/runtime/exit.rs:129`, `src/core/docs/moves.rs:46-53`, `src/runtime/exit.rs:105` | After the fix of B4B-20, a move held behind another move does not happen in a way out and is not named: the drain sends it, its command is dropped, and `given_up` counts a sent move as done. | WRITE-7 (S76-38), FAIL-6 | fixed (9b778114, 24b7bedc, d02ee04c; fix review accepted) |
| B4B-50 | medium  | `src/setup/sync/pull.rs:24-25`, `src/setup/sync/pull.rs:38-54` | When a pull lands some notes and the branch stays (a held note, a waiting backup, a kill or a failed rebase), the landed notes show in `git status` as changes of this machine, and the next commit takes them as such. A later edit of such a note on the other machine then stops the sync with a false conflict. | NOTESREP-3, FAIL-1 | fixed (01a9dc12; fix review accepted) |
| B4B-51 | medium  | `src/setup/sync/land.rs:158-166` | A link of the notes repo that another machine made a file lands as a link whose target is the text of the note, and the next commit pushes that link. A note of more than 4 KB is deleted from the notes folder, and the next commit deletes it. | NOTESREP-2, FAIL-2 | fixed (01a9dc12; fix review accepted) |
| B4B-52 | low     | `src/setup/sync/stage.rs:94-103`, `src/setup/sync/pull.rs:27-30` | After `git reset HEAD~1` of the user over a pulled note of another folder, the stage keeps that note as an untracked file, and each later pull fails with "untracked working tree files would be overwritten by checkout", a line that names no file. | NOTESREP-2, FAIL-1, FAIL-6 | fixed (01a9dc12; fix review accepted) |
| B4B-53 | low     | `src/setup/sync/pull.rs:112-117` | A `pulling` mark that a kill left with no rebase of the sync makes the next interval abort a rebase of the user, and the sync then commits the conflict markers of that rebase on the branch. | NOTESREP-3, FAIL-1 | fixed (01a9dc12; fix review accepted) |
| B4B-60 | low     | `src/runtime/exit.rs:155-156`, `src/runtime/perform_files.rs:24-31` | After the fix of B4B-41, the drain of a way out gives the model only `NoteWritten`, `WritesEnded` and `NoteOutside`. A new note whose name a file holds is written under the next free name: with `NotePlaced` dropped, the way out says that zendo ended before that write ended, though it ended, and the last sync does not run. A write that a waiting backup stops (`Backup`) is named as a write that did not end, not as a text that is not saved. | WRITE-7 (S76-5, S76-10), FAIL-2, NOTE-35 | fixed (24b7bedc, d02ee04c; fix review accepted) |
| B4B-70 | low     | `src/setup/sync/pull.rs` (`merge`, `brought`), `src/setup/sync/land.rs` (`Change::kept`, `diff`) | New in 01a9dc12. The merge commit of a pull is the tree of the remote with the changes of this branch, but those changes leave out what the sync keeps (`kept`): a backup `name~~` and a repository inside (a gitlink) that the user committed by hand. The merge commit drops that entry of this side, and the push gives the drop to every machine. | NOTESREP-2, NOTESREP-3, FAIL-1 | fixed (f733060a; fix review accepted) |
| B4B-71 | low     | `src/setup/sync/land.rs` (`settle`), `src/setup/sync/pull.rs` (`integrate`) | Older (also in 9eed8204). When a pull stops after notes landed (a kill, or a later git step fails), and the user then edits a landed note on top of the text of the other machine, the next interval stops the sync with a conflict that names that note. The `git pull` that the message asks for fails, because the landed notes show as local changes. | NOTESREP-3, FAIL-1, FAIL-6 | fixed (f733060a, b7ac3315; fix review accepted) |
| B4B-72 | medium  | `src/setup/sync/stage.rs` (`commit_stage`), `src/setup/sync/stage.rs` (`follow`) | Older. `git add -A` in the stage obeys the ignore rules of the user. A global ignore of `*~` (in the common templates for Linux, Emacs and Vim) matches the scratchpad folder `<machine>/~`: a new note there is never committed, the commit says there is nothing new, and the status shows no problem. | NOTESREP-2, FAIL-1, FAIL-6 | fixed (f733060a; fix review accepted) |
| B4B-73 | low     | `src/setup/sync/mirror.rs` (`put`, `RECENT`) | Older (since 77df779d). A recent copy in the stage gets the time 0. Git compares times in whole seconds and trusts no entry with a time older than the index, so a save of the same size in the same second as the last commit is not committed. At the exit, that save stays out of the last push until the next start. | NOTESREP-2, NOTESREP-8 | fixed (f733060a; fix review accepted) |
| B4B-80 | low     | `src/runtime/exit.rs:159` (`way_out`), `src/runtime/exit.rs:121-124` (`moves_of`) | When a command did not end in the limit, a way out reads all waiting moves before the drain, also a move that ended and whose answer waits in the channel. The message then names a move that ended as a move that did not end. | WRITE-7 (S76-38), FAIL-6 | fixed (d02ee04c; fix review accepted) |
| B4B-81 | low     | `src/runtime/exit.rs:129` (`way_out_words`), `src/core/docs.rs:138-141` (`text_in_no_file`) | A way out names only the first text that a waiting backup stopped. When two writes are stopped, the text of the second is lost with no word. The words also say that the write failed, though it waits for the choice of a version. | FAIL-2, WRITE-7, WRITE-26 | fixed (d02ee04c; fix review accepted) |
| B4B-82 | low     | `src/core/app/files_apply.rs:66-71` (`move_file`), `src/core/app/files.rs` (`write_doc`) | A save of a note under the name of a held move (the second of two chained moves) goes to the runtime at once. The runtime writes a new file under that name before the held move goes, so the held move is refused, and the note is in two files. At the exit, no word names it. Not brought by 24b7bedc. | FILES-13, WRITE-7, NOTE-35 | fixed (d02ee04c, 7b47ff3f; fix review accepted) |
| B4B-90 | medium  | `src/core/docs/loads.rs:144-149` (`save`), `src/core/docs/moves.rs:93-97` (`writes_into`), `src/core/app/files_apply.rs:185-191` (`undo_move`) | New in d02ee04c. When the disk refuses the first of two chained moves (a file has its name), the held move goes back, but the write that waits for it stays in `Moves` and never goes to the runtime. The text of the save is in no file. The write counts as running, so the exit waits the whole limit and then says that a backup keeps the text, which is false; the last sync does not run. Before d02ee04c, the text was saved in a second file. | FAIL-2, WRITE-7, FAIL-6 | fixed (7b47ff3f; fix review accepted) |
| B4B-91 | low     | `src/runtime/exit.rs:109-118` (`given_up`), `src/core/docs/loads.rs:144-149` (`save`) | New in d02ee04c. A held write that the exit gives up (a way out after two chained moves and a save, or a first move that does not answer) is named as a write that keeps its backup `name~~`. No write ran, and no file or backup holds the text: the text is lost, and the words say that it is kept. | FAIL-2, WRITE-7, FAIL-6 | fixed (7b47ff3f, 5eeb313b; fix review accepted) |
| B4B-92 | low     | `src/core/docs/moves.rs:83-85` (`held_into`), `src/core/docs/moves.rs:93-97` (`writes_into`) | Older (the same result at 24b7bedc). `held_into` compares whole names only. A save of `h/a.md` while the held rename of the folder `g` to `h` waits goes at once: the runtime makes `h/`, and the held rename is refused. The note is in `g/a.md` and in `h/a.md`, and the exit ends with no word. | FILES-13, WRITE-7, NOTE-35 | fixed (7b47ff3f; fix review accepted) |
| B4B-93 | low     | `src/core/docs/moves.rs:166-184` (`files_said`), `src/core/app/files_apply.rs:185-191` (`undo_move`) | Older (the same result at 24b7bedc). A held write goes out right after its held move, before the answer of that move. When the disk refuses the held move (another program made `c.md`), the move goes back to `b.md`, but the text of the save goes against the file of the other program: `c.md` keeps that text, `c.md~~` holds the text of the note, and `b.md` holds the older text. The exit ends with no word. | FILES-13, WRITE-23, FAIL-6 | fixed (7b47ff3f; fix review accepted) |
| B4B-94 | low     | `src/core/app/conflict.rs:117-121` (`quit`), `src/core/docs.rs:138-140` (`text_in_no_file`) | Older. A quit with two texts that waiting backups stopped keeps zendo open once, for the first text only. The second quit ends with `Exit::Ends(None)`, and no word names the second text, which is in no file. This is B4B-81 on the path of the quit, which still takes only the first path. | FAIL-2, WRITE-7, WRITE-26 | fixed (7b47ff3f; fix review accepted) |
| B4B-95 | low     | `src/runtime/exit.rs:166-168` (`way_out`), `src/core/app/files_apply.rs:185-191` (`undo_move`) | Older (since 9b778114). When the disk refuses the first of two chained moves and its answer comes in the drain of a way out, the terminal says only "zendo ended before the move of b.md to c.md ended". The refusal of the move of `a.md` to `b.md` is not named, and the named move went back and never runs; the note is still `a.md`. | FAIL-6, WRITE-7 (S76-38) | fixed (7b47ff3f; fix review accepted) |
| B4B-96 | low     | `src/runtime/exit.rs:168` (`way_out`), `src/runtime/exit_tests.rs` | New in d02ee04c. No test holds the second half of the fix of B4B-80: with `moves_of(app, None)` after the drain, in place of `moves_of(app, change)`, the 33 tests of `runtime::exit` pass. | WRITE-7 (S76-38) | fixed (7b47ff3f; fix review accepted) |
| B4B-100 | medium  | `src/setup/sync/land.rs` (`land`), `src/setup/sync/pull.rs` (`integrate`, `pulling`) | New in f733060a. The mark of a pull lists each note that the pull is to write, before the first write. After a kill during the writes, the list names notes that still hold the old text. When the user edits one of them, the next interval takes the edit as a change on top of the pull: no conflict, and the push puts the edit over the text of the other machine. | NOTESREP-3, FAIL-1 | fixed (b7ac3315; fix review accepted) |
| B4B-101 | low     | `src/setup/sync/pull.rs` (`conflict`) | New in f733060a. The git step of the conflict message fails for a note name with a space or a quote, and for a note that the other machine deleted. When the user does both parts of the message in one interval, or after a commit by hand while a stopped pull waits, the conflict stays. | NOTESREP-3, FAIL-6 | fixed (b7ac3315, ae9f0136; fix review accepted) |
| B4B-102 | low     | `src/setup/sync/syncer.rs` (`step`, `last`), `src/setup/sync/land_tests.rs` (`a_note_changed_here_and_there_stops_the_sync`) | New in f733060a. During a conflict, each interval now commits the notes of this machine; only the pull and the push stop. NOTESREP-3 says that the system stops the sync. The exit still commits nothing during a conflict. | NOTESREP-3, NOTESREP-8 | fixed (b7ac3315, ae9f0136; fix review accepted) |
| B4B-103 | low     | `src/setup/sync/land_tests.rs` (`a_save_of_the_same_size_in_the_same_second_is_committed`) | New in f733060a. The check `assert_eq!(now().as_secs(), now().as_secs())` compares two reads of the clock, not the times of the two saves. When the commits take more than one second, the test passes on the old code too. | NOTESREP-2 | fixed (b7ac3315; fix review accepted) |
| B4B-104 | low     | `src/setup/sync/land.rs` (`settle`) | Older (also in 01a9dc12). A note that a stopped pull wrote, and that the user then sets back to its old text (an undo), gets the text of the other machine again at the next interval. The undo is lost. | FAIL-1, NOTESREP-3 | fixed (b7ac3315; fix review accepted) |
| B4B-110 | medium  | `src/setup/sync/syncer.rs` (`step`), `src/setup/sync/meet.rs` (`conflict`) | New in b7ac3315. When a conflict comes from an edit that is not committed yet, no commit takes the edit, and the step of the message overwrites the only copy of it. The message tells the user to keep the text only for a note that the other machine deleted. | FAIL-1, NOTESREP-3, FAIL-6 | fixed (ae9f0136; fix review accepted) |
| B4B-111 | low     | `src/setup/sync/syncer.rs` (`step`) | Older (also in 01a9dc12). The conflict stops the commits only while the state of the worker is `Conflict`. An offline interval, a failure, or a restart of zendo ends that state, and the next interval commits during the open conflict. While offline, the status shows "offline" and not the conflict. | NOTESREP-3 | fixed (ae9f0136; fix review accepted) |
| B4B-112 | low     | `src/setup/sync/land_tests.rs` (`a_note_that_did_not_land_is_not_taken_as_landed`) | New in b7ac3315. The test of B4B-100 passes on the sync code of f733060a: a write that fails is not a kill. | NOTESREP-3, FAIL-1 | fixed (ae9f0136; fix review accepted) |
| B4B-120 | low     | `src/runtime/exit.rs` (`way_out`, `given_up`), `src/core/docs/moves.rs` (`files_said`, `send_back`) | New in 7b47ff3f. A save held behind a move goes to the runtime only at the answer of that move. When that answer comes in the drain of a way out, the write goes to no executor, and no file holds its text. The words say that the write did not end and that a backup `name~~` keeps the text; no backup is there. Before 7b47ff3f, the same steps with the move done saved the text. | FAIL-2, WRITE-7, FAIL-6 | fixed (5eeb313b; fix review accepted) |
| B4B-121 | low     | `src/core/app/conflict.rs:18` (`backup_found`) | New in 7b47ff3f. The quit now stays open for each text that a backup stopped (B4B-94). A failed keep adds "zendo stays open: quit again to leave without it" only for the first of these texts (`text_in_no_file`). | WRITE-7, FAIL-6 (S74-26) | fixed (5eeb313b; fix review accepted) |
| B4B-122 | low     | `src/core/docs.rs:139-149` | New in 7b47ff3f. The new functions sit between the doc comment of `text_in_no_file` and the function: `writes_held_by_moves` has two doc comments, and the first one is about another function; `text_in_no_file` has none. | - | fixed (5eeb313b; fix review accepted) |
| B4B-130 | low     | `src/setup/sync/conflict.rs` (`save`) | New in ae9f0136. `save` takes a failed `rev-parse` of `refs/zendo/conflicts` as no ref. It then sets the ref to a commit with no parent, so the texts of the earlier conflicts are in no commit of a ref: `git gc` deletes them, and the steps of their messages fail. The message of the new conflict says that the texts are kept. | FAIL-1, NOTESREP-3 | fixed (0e182f71; fix review accepted) |
| B4B-131 | low     | `src/setup/sync/syncer.rs` (`step`), `src/setup/sync/pull.rs` (`integrate`) | New in ae9f0136. Only a pull that ends removes `.git/zendo/conflict`. When the notes repo has no remote, no pull runs: the conflict stays open for good, and no note is committed again. The status says that the sync goes on when each note holds the text of the other machine; that step changes nothing. | NOTESREP-3, NOTESREP-2 | fixed (0e182f71, 0ac2c112; fix review accepted) |
| B4B-140 | low     | `src/runtime/exit.rs` (`way_out`, `late_writes`), `src/runtime/exit_tests.rs` | New in 5eeb313b. No test covers a save that the drain releases when the limit is spent. With the paths that did not go left out of the words, or with no check of the time in `late_writes`, all 43 tests of `runtime::exit` pass, and a probe gives the false words of B4B-120 again: a backup `name~~` for texts that no write had. | FAIL-2, WRITE-7 | fixed (a8a17e64; fix review accepted) |
| B4B-141 | low     | `src/runtime/exit.rs` (`late_writes`), `src/core/docs/moves.rs` (`files_said`) | Older (B4B-41). A way out does not do a move that an answer in its drain releases, though the limit has time left. The save held behind that move is lost. The words name the move and the text as not saved, which is true. | WRITE-7, FAIL-2 | fixed (a8a17e64, 13558c32; fix review accepted) |
| B4B-150 | low     | `src/runtime/executor_late.rs` (`do_late`) | New in a8a17e64. `do_late` does a released move on the thread of the way out, with no limit: the time is checked only before each command. A move that does not answer holds the way out, and the terminal, past the one limit of 2 s, for as long as the rename blocks (a mount that does not answer). The lane runs the same move with the limit and gives it up. | WRITE-7 | fixed (13558c32; fix review accepted) |
| B4B-151 | low     | `src/runtime/exit.rs` (`late_writes`) | New in a8a17e64. When the limit ends inside a round of `do_late`, the answers of the commands that the round did are not given to the model. The words then name a move that was done as a move that did not end. | WRITE-7, FAIL-6 (S76-38) | fixed (13558c32; fix review accepted) |
| B4B-152 | low     | `src/runtime/exit_tests.rs` | New in a8a17e64. The guard of B4B-41 (the held moves read before the drain) has no test any more: a8a17e64 changed the test that held it. With the read moved after the drain, all 46 tests of `runtime::exit` pass, but a released move that the limit leaves out is then not named. | WRITE-7, FAIL-6 (S76-38) | fixed (13558c32; fix review accepted) |
| B4B-153 | medium   | `src/core/docs/moves.rs`, `src/core/docs/loads.rs` (saves of the old and the new name during a move) | Outside the exit, saves of the old name and of the new name while a move runs race on one file: in 2 of 7 runs the older text stayed in the file and the newest text was left in the `c.md~~` backup. Seen by the critic of a8a17e64, not yet confirmed as a test. | WRITE-*, S76-38 | fixed (13558c32, 7187e731; fix review accepted) |
| B4B-160 | low     | `src/setup/sync/conflict.rs` (`recheck`, `no_remote`), `src/setup/sync/syncer.rs` (`step`) | New in 0e182f71. The two new ends of a conflict do not use the mark of a pull that a kill stopped. Offline, `recheck` runs the pull with an empty list of written notes: a landed note that the user changed back to its old text gets the text of the remote again, and the mark goes. With no remote, the conflict ends, and the next interval ends the marked pull, which opens the same conflict again: the status changes between "no remote" and the conflict at each interval, and nothing commits. | FAIL-1, NOTESREP-3, NOTESREP-2 | fixed (0ac2c112, 859e0c7a; fix review accepted) |
| B4B-161 | low      | `src/setup/sync/*_tests.rs` | Under plain `cargo test`, where the tests share one process, tests of `setup::sync`, older ones too, fail at random; under nextest they pass. AGENTS.md asks that each test can run in parallel with every other test. Seen in the fix review of 0e182f71. | AGENTS.md (Tests) | fixed (0ac2c112, 859e0c7a; fix review accepted) |
| B4B-170 | medium  | `src/core/docs/loads.rs` (`save`), `src/core/docs/moves.rs` (`sent_source`), `src/runtime/perform_files.rs` (`Placed::real`) | New in 13558c32. During the rename of a folder, a save of a note under its new name now goes under its old name. The runtime follows a moved file, but not a file in a moved folder: the write makes the old folder again and a second file in it. `f/a.md` holds the newest text, and `g/a.md` keeps the text from before the save. On a8a17e64 the same save wrote `g/a.md`. | FILES-13, WRITE-1, FAIL-2 | fixed (7187e731; fix review accepted) |
| B4B-171 | medium  | `src/runtime/perform_files.rs` (`Placed::real`), `src/runtime/perform.rs` (`writes`) | Older (the same result on a8a17e64). During the rename of a folder, a save of a note under its old name makes the old folder again and a second file in it: `f/a.md` holds the newest text, and `g/a.md` keeps the old text. `Placed::real` maps only whole names, so a write in the old folder does not follow the move of the folder. | FILES-13, WRITE-1, FAIL-2 | fixed (7187e731; fix review accepted) |
| B4B-172 | medium  | `src/core/docs/loads.rs` (`save`), `src/core/docs/moves.rs` (`hold`, `writes_after`) | Older (the same result on a8a17e64). Two chained moves, `a.md` to `b.md` to `c.md`, a save of `c.md` that waits for the second move, and then a save of `a.md` or `b.md`: `c.md` ends with the text from before both saves, and the newest text is only in the backup `c.md~~`. The exit ends with no words. | WRITE-18, FAIL-2, S76-27 | fixed (7187e731; fix review accepted) |
| B4B-173 | low     | `src/runtime/exit.rs` (`given_up`, `ended_before`) | Older (the same words on a8a17e64). A way out names a save that waits in the lane behind a move that never answers as a write that ran and keeps its backup `name~~`. No write ran, and no backup is there. The text is not saved, and the words do not say so. | FAIL-6, FAIL-2, WRITE-7 | fixed (7187e731; fix review accepted) |
| B4B-180 | low     | `src/setup/sync/conflict.rs` (`no_remote`) | New in 0ac2c112. With no remote, the end of a conflict removes the mark of a pull that a kill stopped. The notes that this pull wrote then go into the next commit as changes of this machine. When the remote comes back with a newer text of such a note from the other machine, the sync stops with a false conflict on a note that the user never edited, and the rest of the pull does not land. On 0e182f71 the same steps end `Synced`. | NOTESREP-3, NOTESREP-2, FAIL-1 | fixed (0ac2c112, 859e0c7a, 483a5072; fix review accepted) |
| B4B-190 | medium  | `src/runtime/perform_files.rs` (`Placed::real`, `in_place`), `src/runtime/perform.rs` (`writes`) | New in 7187e731 (the same steps made three files on 13558c32 too). While the rename of a folder from the tree waits in the lane, a rename of a note in it by its title moves the note out of the new folder into the old folder, which comes back. A save of the note then makes a second file in the new folder, and the next save leaves the newest text only in the backup `name~~`. The exit has no words. | FILES-13, WRITE-1, FAIL-2 | fixed (3a2bfc2b, 758d3a99; fix review accepted) |
| B4B-191 | low     | `src/runtime/exit.rs` (`given_up`), `src/core/docs/loads.rs` (`save`) | New in 7187e731. While a held move waits, each save of any name of the note waits under the last name, and the words of the exit name each held save again: three saves give the same sentence three times, at the quit and at a way out. | FAIL-6, S76-38 | fixed (3a2bfc2b; fix review accepted) |
| B4B-192 | low     | `src/runtime/exit.rs` (`ended`), `src/core/docs/loads.rs` (`save`, `in_folder`) | New in 7187e731. Two changes of the fix have no test that fails without them: the words of the normal quit for the writes that the lane held, and the base of a save through the move of a folder. Without either change, the whole suite passes, and a probe on real files shows the defect. | AGENTS.md "Tests", FAIL-2 | fixed (3a2bfc2b; fix review accepted) |
| B4B-200 | low     | `src/setup/sync/conflict.rs` (`no_remote`), `src/setup/sync/pull.rs` (`end_pull_here`), `src/setup/sync/meet.rs` (`meet`) | New in 859e0c7a. With no remote, a pull that a kill stopped ends with the text here of each note that changed here and on the other machine, in a merge commit with the commit of the pull. When the remote comes back, the edit here goes to the remote over the text of the other machine, and a delete of the other machine is undone, with no conflict. With no stopped pull, and on 0ac2c112, the same steps give the conflict. | NOTESREP-3, FAIL-1 | fixed (483a5072; fix review accepted) |
| B4B-201 | medium  | `src/setup/sync/killed.rs` (`killed`), `src/setup/sync/git.rs` (`with_env`) | New in 859e0c7a. zendo takes each `.git/index.lock` that comes while any of its gits runs as its own lock when it ends that git at the limit, also a `fetch` or a `push`, which never take the lock. The next interval deletes the lock of a git of the user that still runs, against the answer of the user of 2026-12-08. | NOTESREP-16, NOTESREP-18, FAIL-1 | fixed (483a5072; fix review accepted) |
| B4B-210 | low     | `src/setup/sync/killed.rs` (`free`) | New in 483a5072. With no `/proc`, as on macOS, the check of the processes is false, so the lock that a git of zendo left when zendo ended it never goes, and each interval fails until the user deletes it. | NOTESREP-16, FAIL-1 | fixed (e11f4342; fix review accepted) |
| B4B-211 | low     | `src/setup/sync/killed.rs` (`killed`), `src/setup/sync/git.rs` (`with_env`) | New in 483a5072. A commit of zendo that ends at its limit in its hook `post-commit` or in its auto maintenance holds no lock any more; a lock that came is the lock of the user, and the record takes it. Only the check for a live `git` in the repo keeps that lock, and no test fails without that check. | NOTESREP-16, NOTESREP-18, FAIL-1 | fixed (e11f4342; fix review accepted) |
| B4B-220 | medium  | `src/core/docs/moves.rs` (`Docs::moved`, the arm of `Followed`), `src/core/docs/move_names.rs` (`Moves::rebase`) | New in 3a2bfc2b. The answer of a move of the core also rebases the waiting moves of the core, which have the new names already. After the title moves `a.md` to `b.md`, `b.md` to `a.md` and `a.md` to `b.md` before the first answer, the third move never goes to the runtime. The note stays `a.md`, the core shows `b.md`, and each later save waits until the exit, which names the text as not saved. | FILES-13, WRITE-1, FAIL-2 | fixed (758d3a99; fix review accepted) |
| B4B-221 | low     | `src/runtime/perform_files.rs` (`in_place`), `src/core/docs/move_names.rs` (`Docs::as_now`) | New in 3a2bfc2b. A new file that the tree makes in a folder while the rename of that folder waits goes into the new folder, but the core does not follow it: it opens the old name, where no file is, and the save makes the old folder again with a second file. | FILES-13, NOTE-35, FAIL-2 | fixed (758d3a99; fix review accepted) |
| B4B-222 | medium  | `src/runtime/perform_files.rs` (`Placed::remove`), `src/core/app/files_msg.rs` (the answer of a move with `done`) | Older. Two renames of one folder from the tree before the first answer (`f` to `g`, then `f` to `h`, while the tree still shows `f`), with a title move of a note in it: the note ends in two files, `h/b.md` with an older text and `g/b.md`, in a folder `g` made again, with the newest text. The exit has no words. | FILES-13, WRITE-1, FAIL-2 | fixed (758d3a99; fix review accepted) |
| B4B-223 | low     | `src/core/tabs.rs` (`rename`), `src/core/app/find.rs` (`rename_recent`), `src/core/app/version.rs` (`rename_session_docs`) | Older. A rename of a folder from the tree leaves the tabs, the recent files and the last documents of the sessions at the old paths of its files, which are gone. Since 3a2bfc2b the editor follows the folder, so the active tab and the note pane name different files. | TABS-14, FILES-53 | fixed (758d3a99; fix review accepted) |
| B4B-224 | medium  | `src/core/app/files_ops.rs` (`moved`), `src/docs/notes.rs` (`load_all_busy`) | Older. A note moved from the notes folder into a folder in it leaves the library at the next load. The next save has no base, and its text goes only to the backup `name~~`. The exit has no words. | WRITE-1, FAIL-2, FILES-40 | fixed (758d3a99; fix review accepted) |
| B4B-230 | low     | `src/setup/sync/killed.rs` (`with_step`) | New in e11f4342. The step is added to each failure that contains the words `index.lock`. A failure on the lock of an index of zendo's own, such as `.git/zendo/merge-index.lock`, then tells the user to delete `.git/index.lock`. No test fails when either condition of `with_step` is taken out. | NOTESREP-16, FAIL-6 | fixed (10d6a39c with B4B-240: the step only for the path of `<repo>/.git/index.lock`; fix reviews of 10d6a39c and 5d78a372 accepted) |
| B4B-240 | medium  | `src/setup/sync/killed.rs:96` (`with_step`) | New in be56e79c. `with_step` finds the lock in the English words `Unable to create '…'`. zendo runs git in the language of the user, so with a German, French or Russian locale the step never comes, also for `.git/index.lock`. At e11f4342 it came in each language. | NOTESREP-16, FAIL-6 | fixed |
| B4B-241 | low     | `src/setup/sync/killed.rs:97`, `src/setup/sync/git_tests.rs` | New in be56e79c. No test fails when the check that the named lock exists is taken out: the step then also comes when the lock is gone. | NOTESREP-16, FAIL-6 | fixed |
| B4B-242 | low     | `src/core/docs/moves.rs` (`Moves::release`) | Older (`release` since b913c022). The answer of a move releases every held move that leaves its target, also one that waits for a later move back to that name. After the title moves `a.md` to `b.md`, back, there again and back again before the first answer, the fourth move goes with the second and is refused. The note stays whole as `b.md`, not at its last name `a.md`, and the status bar says "a file with that name exists", which is not true. | FLOAT-20, FILES-13 | fixed |
| B4B-243 | low     | `src/core/app/files_ops.rs` (`moved_inside`) | Older (since 3a2bfc2b; 758d3a99 did not change it). The open document of the library (`Files::current`) does not follow a renamed folder, but the editor does. After the tree renames the folder of the open note, the library has no open note until the next load: read mode shows no document, and the write key starts a new note in place of the open one. | FILES-13, TABS-14 | fixed |
| B4B-244 | low     | `src/core/app/files_ops.rs` (`moved_inside`), `src/core/docs/move_names.rs` (`Moves::tree_under`), `src/core/tabs.rs` (`Tabs::rename`) | New in 758d3a99. Three parts of the fix have no test: the extra files of the loads follow a renamed folder; a tree operation on a folder that holds a name of a waiting tree move waits; the jumps of the files of a renamed folder follow it. With each part taken out, all tests pass. Without the first, a note moved into a folder leaves the library at the first load after a rename of that folder. | WRITE-1, FILES-40, TABS-14; AGENTS.md "Tests" | fixed |
| B4B-245 | low     | `src/core/app/files_ops.rs` (`Files::key_prompt`), `src/core/app/files_apply.rs` (`file_op`) | Older (the refusal of S76-36, C42). A file operation of the tree that waits for a move closes its question: the name that the user typed is gone, and the user must type it again after the move. No text of a note is lost. | FILES-16, S76-36 |  fixed (906f601d; fix review accepted) |
| B4B-250 | low     | `src/setup/sync/killed.rs` (`lock_of`) | Older (since e11f4342). In a notes repo whose `.git` is a file (a submodule, a linked worktree, `--separate-git-dir`), the failure on the lock of its index gets no step, and a lock that a killed git of zendo left is not recorded or removed. | NOTESREP-16, FAIL-6 | fixed (5d78a372; fix review accepted) |
| B4B-251 | low     | `src/setup/sync/killed.rs` (`with_step`), `src/setup/sync/git_tests.rs` | New in 10d6a39c. No test tells the path as given from the path with the links resolved: with only one of the two in `with_step`, all tests of `setup::sync` pass. Without the resolved path, a repo reached through a link gets no step. | NOTESREP-16; AGENTS.md "Tests" | fixed (5d78a372; fix review accepted) |
| B4B-260 | medium  | `src/core/docs/moves.rs` (`Moves::held_after`), `src/core/app/files_apply.rs` (`undo_move`) | Older (`held_after` stops at a name that the chain left before; d38b4204 did not change it). When the runtime refuses the first of four title moves of one note there and back (`a.md` to `b.md`, back, there and back again), the take-back leaves the fourth move held for good. Each later save of the note waits for it, and the quit says that the text is not saved: the text of the rest of the session is lost. | FILES-13, WRITE-1, FAIL-2 |  fixed (906f601d; fix review accepted) |
| B4B-261 | low     | `src/core/ui/status.rs` (`draw_bottom`), `src/core/app/files_apply.rs` (`file_op`) | New in d38b4204. The question that opens again takes the place of the status bar, so the words "the move of … waits: try again in a moment" do not show. To the user, `enter` does nothing. The test checks the words in the model, not on the screen. | FILES-16, S76-36 |  fixed (906f601d; fix review accepted) |
| B4B-262 | low     | `src/core/app/files_ops.rs` (`Files::moved_inside`) | New in d38b4204. An open that waits under a renamed folder is dropped with no words: the user chose `f/b.md`, and the screen keeps the earlier document. No test fails when the drop is taken out, or when `as_is` does not follow the folder. | DOC-12, FILES-13; AGENTS.md "Tests" |  fixed (906f601d; fix review accepted) |
| B4B-270 | low     | `src/setup/sync/git_tests.rs` (`the_step_finds_the_lock_where_the_git_file_points`), `src/setup/sync/killed.rs` (`lock_of`) | New in 5d78a372. No test holds a relative `gitdir:` path, which a submodule and a worktree made with `worktree.useRelativePaths` write: with the path of the line taken as it is, relative to the folder of the process, all tests of `setup::` pass, and such a repo gets no step again. | NOTESREP-16; AGENTS.md "Tests" | fixed (d67bdb3c; fix review accepted) |
| B4B-280 | low     | `src/core/ui/status.rs` (`draw_file_prompt`) | New in 906f601d. The words of the wait go after the field of the question, and nothing is cut first. On a screen of 80 columns the line ends in "try again in", and "esc cancel" does not show; at 60 columns it ends in "the move of …/f". | FILES-16, S76-36 | fixed (90e8fc1e; fix review accepted) |
| B4B-281 | low     | `src/core/app/files_msg.rs` (`Files::prompt_waits`), `src/core/app/files_ops.rs` (`Files::key_prompt`) | New in 906f601d. After the answer of the move, the line of the question still says "the move of … waits: try again in a moment" until the next key. The typed path does not follow the rename: `enter` then makes `f/n.md` in a new folder `f`, while the folder that the user chose is `g` now. | FILES-16, S76-36, FILES-13 | fixed (e2bab4d4; fix review accepted) |
| B4B-282 | low     | `src/core/app/files_ops.rs` (`Files::moved`) | Older (DOC-12); named in B4B-262, which the fix does not reach. An open whose file the tree renames before the answer of the open is dropped with no words: the screen keeps the earlier document and says only "renamed to …". | DOC-12, FILES-13 | fixed (e2bab4d4; fix review accepted) |
| B4B-283 | low     | `src/core/app/files_opening.rs` (`Files::open_moved`) | New in 906f601d. The open that follows a renamed folder loses its place: `drop_open` clears it, and the document opens at its top, not at the line of the link, the find hit or the step. | DOC-9, DOC-12 | fixed (90e8fc1e; fix review accepted) |
| B4B-284 | low     | `src/core/app/files_open.rs` (`open_refused`) | New in 906f601d. The refusal of an open counts by its path, not by its ticket. After renames of the folder there and back while the open waits, the late refusal of the first open shows "b.md: No such file or directory (os error 2)", while the open under the same name goes on and its file is there. | DOC-12, TICKET-1, FAIL-1 | fixed (90e8fc1e; fix review accepted) |
| B4B-285 | low     | `src/core/app/files_apply_tests.rs` (`an_open_under_a_renamed_folder_goes_on_under_the_new_name`, `a_question_whose_operation_waits_stays_open_with_its_name`) | New in 906f601d. No test holds three stated parts of the fix: write mode that the open keeps, the start time that it keeps, and the end of the words at the next key. With each taken out, all 1,978 tests of the library pass. | FILES-19, DOC-13; AGENTS.md "Tests" | fixed (90e8fc1e; fix review accepted) |
| B4B-290 | low | `tests/doc_tabs.rs` (`saved_tabs`) | New in d67bdb3c. The first assertion of the helper says that the write of the state failed (FAIL-1), "such as on a full disk", whenever the state file and the model differ. A missing save gives the same result: with `keep_tabs` taken out of `rename_session_docs`, `a_rename_in_zendo_changes_the_path_of_its_tab` fails there with that message, while the status bar says "renamed to docs/z.md" and no write failed. The helper hides no path bug, but it names a cause that it does not know. | AGENTS.md "Tests" | fixed (67f6dde7; fix review accepted) |
| B4B-310 | low | `src/core/app/file_prompt.rs` (`FilePrompt::moved`) | New in 90e8fc1e. The typed path follows a move also when it is the moved path itself, not a path in it. The question of a new folder `docs/notes/f` waits for the rename of `f` to `g`; at the answer the text becomes `docs/notes/g`, and `enter` sends `MakeFolder` of `g`, a folder that exists. A new file typed as `docs/notes/a.md` while `a.md` is renamed to `b.md` becomes `Make` of `b.md`, which the runtime refuses as "a file with that name exists". Before the fix, `enter` made `f` and `a.md`. The rename question keeps its filled name: after the rename of its file `a.md` to `b.md`, `enter` with no edit moves `b.md` back to `a.md`. | FILES-13, FILES-16, FAIL-1 | fixed (e2bab4d4; fix review accepted) |
| B4B-311 | low | `src/core/app/file_prompt.rs` (`FilePrompt::moved`), `src/text/field.rs` (`Field::set`) | New in 90e8fc1e. The follow puts the cursor at the end of the typed path and drops the undo of the field. With the cursor after `docs/notes/f` (column 12), the answer of the rename moves it to column 14, and the next `x` gives `docs/notes/g/nx`, not `docs/notes/gx/n`. | TEXT-1, FILES-16 | fixed (e2bab4d4; fix review accepted) |
| B4B-312 | low | `src/core/app/files_msg.rs` (`Files::done`), `src/core/app/files_opening.rs` (`Files::open`) | New in 90e8fc1e. The open of a single renamed file loses the note of a spec task. `done` calls `open_moved` before `moved`; `open` drops `as_is` for each other path, so `moved` finds no `as_is` to follow. The note `f/b.md` with `KeepAsIs` and an open that waits; after the answer of the rename to `f/c.md`, the open goes on as `f/c.md`, and `as_is` is false for `c.md` and for `b.md`. Before the fix, the open was dropped and `as_is` followed. | SPEC-11, DOC-12 | fixed (e2bab4d4; fix review accepted) |
| B4B-313 | low | `src/core/app/files_apply_tests.rs` | New in 90e8fc1e. Three stated parts of the fix have no test. With "esc cancel" after the words again, all tests of the library pass: the test at 80 columns holds only the short words. With the file of a delete, rename or move question not followed, or with the end `/` of the typed path dropped, all tests of the library pass. | FILES-16, FILES-13; AGENTS.md "Tests" | fixed (e2bab4d4; fix review accepted) |
| B4B-320 | low | `src/core/app/file_prompt.rs` (`set_at`), `src/text/field.rs` | New in e2bab4d4. `set_at` puts the cursor with one `home` and one `right` for each char before it, through `Field::key`. The actions go by name to `Editor::line_move`, so a rebind of the keymap does not change them; the doc comment says that the moves of `[textbox]` do it, which is not true. The `KeyEvent` of `home` from `Key::parse` is used only when an action is unknown, and then a `right` would move the cursor home. Each step runs `Editor::commit`, which builds the text again. A cursor setter of `Field` is simpler. | AGENTS.md "Code" || fixed (0ea60a98; fix review accepted) |
| B4B-321 | low | `src/core/app/file_prompt.rs` (`FilePrompt::moved`, the name of a rename question) | New in e2bab4d4. The name of a rename question that follows its file gets the cursor at its end. With the cursor at column 0 of `a.md`, after the rename of the file to `bb.md` the cursor is at column 5, and the next key lands at the end of the name. | TEXT-1, FILES-16 || fixed (0ea60a98; fix review accepted) |
| B4B-322 | low | `src/core/app/file_prompt.rs` (`set_at`), `src/text/field.rs` (`Field::set`) | Older (90e8fc1e; named in the row of B4B-311, not in its suggested fix). The follow still makes a new editor for the field, so `undo` after the follow does nothing: the typing of the user before the follow can no longer be undone. Without a follow, `undo` takes back the typing. | UNDO-1 | fixed (850dfa0d; fix review accepted) |
| B4B-323 | low | `src/core/app/files_apply_tests.rs` | New in e2bab4d4. Four stated parts of the fix have no test. With each of these hand mutants, all 2,045 tests of the library and of `tests/ui_flows.rs` pass: the name of a rename question follows also when the user changed it; it follows also on the move of a folder above its file; the folder field of a move question does not follow when it is the moved folder itself; the cursor inside the moved part goes to column 0. | FILES-13, FILES-16, TEXT-1; AGENTS.md "Tests" || fixed (0ea60a98; fix review accepted) |
| B4B-330 | low | `src/text/field.rs` (`Field::replace_at`) | New in 0ea60a98. The follow ends the group of the typing before it, but not the group after it. A follow that adds or deletes one char leaves the group open, and the next typed char or delete at the cursor joins it: one `undo` takes back the follow and the key of the user together. | UNDO-1, UNDO-7 | fixed (850dfa0d; fix review accepted) |
| B4B-331 | low | `src/text/field.rs` (`Field::replace_at`) | New in 0ea60a98. `replace_at` types the new text with `Editor::type_str`, which turns each tab into four spaces; `Field::set` kept the tab. The name of a rename question of a file whose new name has a tab gets spaces, and `enter` renames the file to a name that is not the one shown in the tree. | FILES-16, TEXT-1 | fixed (850dfa0d; fix review accepted) |

### B4B-1: the sync commits a half written note, or stops for good

The write in place of ADR 0029 truncates the note and then writes it (`Step::Put`). The readers of
zendo read under the lock of the file (WRITE-17, S71-3), but the sync of the notes does not: each
interval it runs `git add -A` on the notes folder, while the writer of the runtime may write a
note of that folder. `git` reads a note with `read` up to 32 KB and maps it with `mmap` above. S76-7
covers only the last sync at the exit. The ADR names "a reader can see a partial file" as a cost.
It does not name that the reader is zendo itself, or that the partial file is then committed and
pushed.

Probe 1 (zendo code, temporary test in `src/setup/sync/mod_tests.rs`): a thread writes an 8 KB note
with `atomic::in_place` in a loop, and the test calls `sync::git::commit` in a loop for 11 s. Result:
64 commits during 991 writes. One commit holds the note with size 0, and other runs of `commit`
fail with `short read while indexing a/src/x/idea.md` and `unable to stat 'a/src/x/idea.md~~'`. The
push then gives the empty note to the other machines. There, a zendo with unsaved text merges it
with the deletion of the whole note (WRITE-12).

Probe 2 (the same test with a note of 1 MB): the first failed `git add` has no message, and each
later commit fails with `Unable to create '.../.git/index.lock': File exists`: 0 commits in 15 s. The
same loop in a shell gives exit code 135 (`SIGBUS`) for 75 of 300 runs of `git add -A`, each with a
stale `index.lock`. NOTESREP-16 then shows the failure after three intervals, and the sync never
works again until the user deletes the lock by hand.

Suggested fix: let the commit of the sync exclude the writes of the notes. For example, the sync
takes the lock of each changed note of the folder (`atomic::lock`, shared) during `git add`, or one
lock of the folder that the writer also takes. Where `git` dies by a signal, the sync removes the
`index.lock` that this `git` made. Add a test with a write in place and a commit at the same time.
Note in ADR 0029 that a `git` of the user (a commit of Claude Code during a save) can commit the
partial note or die by `SIGBUS` too.

### B4B-2: a way out with no exit loses the text that waits for the autosave

`way_out` ends the executor (`exit::end`) on an error of the draw. Since S81-12, a writer of the
frames that stops (a panic, a terminal that fails) ends the loop this way. The quit path saves the
versions that are not saved before it waits (WRITE-7, S76-9), but `way_out` and the unwind of a
panic do only the commands that were already asked. The text of the autosave (1.5 s,
`core/app/wake.rs:10`) and a version whose write failed never go to the writer.

Probe (temporary tests in `src/runtime/exit_tests.rs`): open the float and type "typed before",
then `way_out(Err(..))` and drop the executor. Result: 0 writes of `typed-before`. Control: the same
keys and then the quit key with `exit_settled` give 1 write.

Suggested fix: on a way out with no exit, run the save step of the quit in the core (the step that
`input::quit` runs for the documents that are not saved) and give its commands to the executor
before `end`. Do the same in the drop of a panic where the model is still there. Add the probe as a
test.

### B4B-3: the exit is longer than its one limit

`Executor::finish(limit)` sets `end = now + limit`, and `services.finish(end)` waits for the
programs of the terminals until `end` (S81-53). After that, `telemetry.finish` waits up to 1 s more
(`LAST_WRITE`), and then `self.lane.close(limit)` gets the whole `limit` again, not the rest until
`end`.

Probe (temporary test in `src/runtime/executor_tests.rs`): a telemetry whose append takes 3 s, one
record, and a state write of 5 s in the lane; `finish(300 ms)` took 1.30 s (1 s for the telemetry,
then 300 ms for the lane). With the real limit of 2 s, a quit can take 2 s for the documents, the
time of the terminals, 1 s of telemetry, and then 2 s more for the lane.

Suggested fix: give `lane.close` the rest until `end`
(`end.saturating_duration_since(Instant::now())`), and give `telemetry.finish` the smaller of its 1 s
and that rest.

### B4B-4: a test of RESP-1 fails under load

`alt_in_10_ms` sends the key at `t`, draws at the time of now, and then sends `drawn_at(t + 10 ms)`.
When the key and the draw take more than 10 ms, `drawn_at` goes before the last message, and the
`debug_assert` of `went_to` (S81-84) stops the test with "a message of the test goes before the
last one". It failed in the full run of the base (`2692 tests run: 2691 passed, 1 failed`) and in
2 of 6 runs alone.

Suggested fix: let the test take `t` after the draw of the key, or give the write a time that is
not before the last message, for example `drawn_at(max(t + 10 ms, now))`, with the expected wait
read from that time.

### B4B-5: the guard of a reaped pid has no test

`Stopped::kill` sends `SIGKILL` to the pid only while the waiter has not reaped it, so that a pid
that the system gave again is never killed. Hand mutant: `self.pid().filter(|_| !self.ended())`
changed to `self.pid()`. All 1749 tests of `--lib` pass. `the_end_kills_no_group_of_a_reaped_program`
does not reach `kill`: with no foreground group, `left` drops the stop first.

Suggested fix: a test with a stop that is reaped, whose terminal still has a job in the foreground
(so `left` keeps it), and whose pid is the pid of a stranger process; the stranger survives
`finish`.

### B4B-6: dead method

`Executor::term_news` says "for the driver of the tests, which asks", but the driver calls
`Services::term_news`. No code calls the method of the executor.

Suggested fix: remove it.

### B4B-10: a slow commit of the sync makes a save fail

Location: `src/setup/sync/stage.rs:29-41`, `src/atomic/lock.rs:17-18`.

Severity: medium.

Requirement: WRITE-17, NOTESREP-2, FAIL-6.

Problem: since fa126108, `commit_in` keeps the shared lock of each changed note from the first
hold to the end of `git commit`. The lock of a write tries for 1 s (`LOCK_TRIES`, `LOCK_PAUSE`) and
then fails. `git commit` runs the hooks of the user (also a global `core.hooksPath`) and signs when
`commit.gpgsign` is set, so its time has no bound under 1 s. The holds also wait up to 1 s for each
other note that a write holds, while the earlier holds stay. A save in that time fails with
"not saved: idea.md: a second zendo holds its lock", which names a second zendo that is not there.
During the exit the failed write keeps zendo open (S76-3), because the syncer still runs its
intervals until `finish`. Probe (temporary test in `src/setup/sync/git_tests.rs`): a `pre-commit`
hook with `sleep 2` in the notes repo, a changed note, and `atomic::in_place` on that note 400 ms
after `commit_in` starts. Result: the write fails after 0.98 s with "a second zendo holds its
lock"; the commit works. Before the fix the sync held no lock.

Suggested fix: hold the locks only while git reads the notes, and commit what is staged without
a new read of the working tree (for example `git write-tree`, `git commit-tree` and `git update-ref`,
or a temporary index). `git commit -- <paths>` reads the paths from the working tree again, so in
the code now the locks must stay to its end. Also give the write a message that names the sync when
the sync holds the lock.

### B4B-11: a new note that goes away fails the sync

Location: `src/setup/sync/stage.rs:62-69`, `src/runtime/perform_files.rs:93-95`.

Severity: low.

Requirement: NOTESREP-2, NOTESREP-8, FAIL-1.

Problem: `hold` checks that a new (untracked) note is still there when it takes its lock, and
then the sync takes the locks of the other notes, which can wait 1 s for each busy one. The delete
and the move of a note in zendo (`fs::remove_file`, `fs::rename`) take no lock, and other programs
take none either. A new note that goes away in that time makes `git add -A -- <paths>` fail with
"fatal: pathspec 'a/~/0-new.md' did not match any files". `step` then shows the failure until the
next interval, and `last` at the exit returns the failure with no push. `git add -A -- <folder>`
before the fix had no such failure. Probe (temporary test): a new note `0-new.md`, a new note
`1-busy.md` that a write holds, and a thread that deletes `0-new.md` after 300 ms. Result:
`commit_in` returns that error.

Suggested fix: stage with a command that takes a path that is gone as a removal or skips it (for
example `git update-index --add --remove -z --stdin`), or drop the paths that are gone and try once
more. Add the probe as a test.

### B4B-12: many changed notes stop the sync for good

Location: `src/setup/sync/stage.rs:36-40`.

Severity: low.

Requirement: NOTESREP-2.

Problem: `commit_in` puts every changed path on the command line of three git commands. Linux
limits the arguments of a program to about 2 MB (`ARG_MAX` 2097152 here). Probe (temporary test):
12,000 new notes with names of about 200 bytes. Result: `commit_in` returns "git: Argument list too
long (os error 7)", and again in the next run: the set does not get smaller, so no interval commits
again. Before the fix `git add -A -- <folder>` had no such limit. A first sync of a large notes
folder or a large rename can reach it.

Suggested fix: give the paths to git on its standard input (`--pathspec-from-file=-
--pathspec-file-nul` of `git add` and `git commit`, or `git update-index -z --stdin`), and check
for staged changes without the paths, or in parts.


### B4B-20: a way out says that a write that ended did not end

Location: `src/runtime/exit.rs:114-120` (`way_out`), `src/runtime/exit.rs:96-105` (`given_up`).

Severity: medium.

Requirement: WRITE-7 (S76-5, S76-10), FAIL-1.

Problem: since 00f4c4ed, `way_out` runs the save step of the quit and gives its commands to the
executor, then calls `end`. `end` waits for the lane and the writer, and then `given_up` names each
path that `app.docs.writes().running_paths()` lists. No step of the model takes the answers of the
writes in between: `way_out` has no receiver of the results. So the model still counts the write
that the way out asked for as running, also when it ended. Probe (a temporary test in
`src/runtime/exit_tests.rs`, removed): the test of the fix (`a_way_out_with_no_exit_writes_the_text_that_waits`)
with an assertion on the result. The fake disk got the write once, and `given_up` is
`Some("zendo ended before the write of 2026-12-08-probe-given-up.md ended: a file written in place
keeps its backup name~~ for the next start")`. In `main.rs:186`, this result prints that message on
the terminal and skips the last sync of the notes. A failure shows that did not happen, and each
way out with typed text now skips the last sync. Before the fix, only a write that was in flight
at the draw error gave the message.

Suggested fix: let `given_up` in `way_out` trust only what the executor reports (the result of
`finish`), or give `way_out` the receiver of the results and step the model with the answers of the
writes before `given_up`, as `leave` does. Add the assertion `given == None` to the test of the
fix.

### B4B-21: a way out after a quit saves again

Location: `src/runtime/exit.rs:117-118`, `src/core/app/conflict.rs:110-124`.

Severity: low.

Requirement: WRITE-7 (S76-12).

Problem: the loop draws at the top of each turn before `leaves`. When a key asked for the quit, its
step already ran `conflict::quit`: the save of the editor and one more try of each failed write. If
that draw then fails, `way_out` runs `input::quit` again. `files::save` writes the text of the
editor in write mode with no check for a change, and `unsaved()` still lists the failed writes,
because no step took their answers. Probe (a temporary test in `src/runtime/exit_tests.rs`,
removed): the float with typed text, `input::quit` with its commands done, then `way_out` with an
error. The fake disk got two writes of the same text (expected one). The second write waits on the
first (`queued`), so the file keeps the right text, but a failed write gets two more tries at the
exit, not one.

Suggested fix: in `way_out`, skip the save step when `app.quit` is already true: the quit asked for
its writes before.

### B4B-30: a move of HEAD with no pull writes older text over the notes

Location: `src/setup/sync/settle.rs:16-34` (`Stage::settle`), `src/setup/sync/land.rs:163-171`
(`compare`), `src/setup/sync/git.rs:146-152` (`rebase --abort`).

Severity: high.

Requirement: NOTESREP-3, FAIL-1, FAIL-2, WRITE-17.

Problem: `settle` takes each change from `base` to `HEAD` as text that a pull brought, and writes
`new` into each note that holds `old`. It does not check that a pull of the stage moved `HEAD`, or
that `base` is an ancestor of `HEAD`. Probe 1 (a temporary test in `land_tests.rs`, removed): the
note holds "# x v2 typed", `commit_in` commits it, and the user runs `git reset HEAD~1` in the
notes folder to redo the commit. The next `commit_in` returns `Ok(false)`, and the note holds
"# x" again: the typed text is only in the reflog. Probe 2: a rebase of the stage stopped after its
picks (what a kill of zendo or of git during `pull --rebase` leaves; also a rebase that the user
started by hand). The user types "# y v2" in `y.md`. Step 0 commits it on the detached `HEAD`, marks
that commit as `base`, and the pull then runs `rebase --abort`: `HEAD` goes back to the branch.
Step 1 lands the change from that commit back to the branch, and `y.md` holds "# y v1". The commit
with the typed text is on no branch.

Suggested fix: land only what a pull of the stage brought: write the `HEAD` before and after each
pull into `.git/zendo`, and land that range only while `HEAD` is still the one after the pull. When
`HEAD` moved in another way, the notes are the truth: set `base` to `HEAD` and land nothing. Before
the commit of an interval, stop with a message while a rebase is in progress, and never commit on a
detached `HEAD`. Add the two probes as tests.

### B4B-31: a commit of the user and a later save stop the sync

Location: `src/setup/sync/settle.rs:16-34`, `src/setup/sync/land.rs:163-171`.

Severity: low.

Requirement: NOTESREP-3, FAIL-1.

Problem: after a commit of the user in the notes folder, `settle` takes the commit as a pull. When
zendo saved a committed note after the commit and before the next interval, the note holds neither
`old` nor `new`, and the sync stops with "a/~/x.md changed here and on another machine". Probe (a
temporary test, removed): `git commit -qam` by hand, then `atomic::in_place` of "# x v3 saved";
`commit_in` returns that conflict, and again in the next run. No other machine changed the note. No
note syncs, and the exit does not push, until the user commits again.

Suggested fix: the fix of B4B-30 removes it: a move of `HEAD` that no pull made lands nothing.

### B4B-32: a note that waits shows as a change of the user

Location: `src/setup/sync/settle.rs:16-34`, `src/setup/sync/git.rs:142-155`.

Severity: medium.

Requirement: NOTESREP-3, FAIL-1.

Problem: the pull moves `HEAD` and the shared index to the remote text before the notes get it.
While a note waits (a write held it longer than the tries of the lock, or zendo ended between the
pull and the landing), the notes folder holds the old text. Probe (a temporary test, removed): the
other machine changed `x.md`, a lock of the writer is held during `pull_push_in`, then released.
`git status --porcelain` in the notes folder shows ` M a/~/x.md`, and `git diff` shows a revert of
the remote edit that nobody made. The user commits with `-a`; the next `commit_in` returns
`Ok(false)`, the note waits no more, and `HEAD` holds "# x": the remote edit is gone from the
branch, with no conflict.

Suggested fix: keep in `waiting` the blob that the pull brought, and when `HEAD` no longer holds
that blob for a note that waits, stop with a conflict that names the note. Or keep the index entry
of a note that waits at its old blob until it lands. State in `notes-repo.md` what `git status`
shows while a note waits.

### B4B-33: a note that a crash left half written is committed

Location: `src/setup/sync/mirror.rs:87-110` (`copy`).

Severity: medium.

Requirement: NOTESREP-2, WRITE-17, WRITE-23, FAIL-2.

Problem: a write in place that does not end (a kill, a power loss) leaves the note half written
and its backup `name~~` beside it. `copy` takes the shared lock, which no write holds after the
crash, and copies the note. `land` treats a waiting backup as busy, but `mirror` does not. Probe (a
temporary test, removed): a committed note of 12,000 bytes, then `x.md~~` with that text and
`x.md` with "# new te". `commit_in` returns `Ok(true)`, and `HEAD:a/~/x.md` has 8 bytes. The push
gives the cut note to the other machines before the user chooses a version (WRITE-23). The code
before the fix committed it too, but the commit says that the stage holds whole notes only.

Suggested fix: in `copy`, keep the copy of the stage as it is while `atomic::backup_for(real)`
exists, as `land` does. Add the probe as a test.

### B4B-40: a failed write of a way out is not named

Location: `src/runtime/exit.rs:127-130` (`way_out`), `src/core/app/files.rs:131-143`
(`note_written`).

Severity: medium.

Requirement: FAIL-2, WRITE-7, FAIL-6.

Problem: since d1d4d310, `way_out` gives the answers of the writes to the model before `given_up`.
The answer of a failed write clears `app.quit`, marks the text as not saved, and flashes
"zendo stays open". No screen shows the flash, and zendo does not stay open. `given_up` sees no
running write and returns none, and `exit_words` names only files that were written again. So the
terminal shows only the error of the draw, the last sync runs, and the text is lost with no word.
FAIL-2 asks that the system show a failed write. Probe (a temporary test in
`src/runtime/exit_tests.rs`, removed): `typed("way out fails")`, then `way_out` with an error.
Result: one write, `given_up` is `None`, `exit_words` is `None`, and `unsaved()` still holds the
text. With the drain taken out (the code of 00f4c4ed), the same probe gives a message that names
the file.

Suggested fix: after the drain, name the texts that are not saved (`writes().unsaved()`) in the
message of the way out, for example "the write of X failed: its text is not saved". Add the probe
as a test.

### B4B-41: a held move of a way out is lost with no word

Location: `src/runtime/exit.rs:129`, `src/core/docs/moves.rs:46-53` (`release`),
`src/runtime/exit.rs:105` (`moves_waiting`).

Severity: low.

Requirement: WRITE-7 (S76-38), FAIL-6.

Problem: the drain of `way_out` steps the model with every message, not only the answers of the
writes, and drops the commands of the steps. When the first of two chained moves ended, its answer
releases the held move: the model marks it as sent, and its command is dropped. `given_up` then
asks `moves_waiting(false)`, which counts a sent move as done (S76-38). The move never happens,
and no message names it. Probe (a temporary test in `src/runtime/exit_tests.rs`, removed): real
files, the moves `a.md` to `b.md` and `b.md` to `c.md`, then `way_out` with an error. Result: the
note is in `b.md`, not in `c.md`, and `given_up` is `None`. With the drain taken out, `given_up`
names "the move of .../b.md to .../c.md".

Suggested fix: take the moves that wait from the model before the drain, or give only the answers
of the writes (`Msg::NoteWritten`) to the model, and name a command that a drained step asked for
as given up. Add the probe as a test.

### B4B-50: notes that landed while the branch waits give a false conflict

Location: `src/setup/sync/pull.rs:24-25` (`land`, then `verdict`), `src/setup/sync/pull.rs:38-54`
(`brought`).

Severity: medium.

Requirement: NOTESREP-3, FAIL-1.

Problem: `land` writes each note that it can, and `verdict` then keeps the branch where it is when
one note is held (`State::Behind`) or failed (a waiting backup). A kill or a failed rebase after
`land` leaves the same state. The landed notes hold the text of the other machine, and `HEAD` and
the index hold the old text: `git status` shows them as changes of this machine, and the commit of
the next interval takes the landed notes of the folder of this machine as its own change. The next
pull compares from the common commit, which is still the old one. When the other machine has
edited a landed note again, this side holds neither the old text nor the new one, and the sync
stops with a conflict that nobody here made. Probe 1 (a temporary test in `land_tests.rs`,
removed): `b` changes `x.md`, deletes `gone.md` and adds `b/new/y.md`; a lock on `x.md` is held
during the pull of `a` (`Behind`; `y.md` lands, and `git status` shows `?? b/` and ` D
a/~/gone.md`). `b` then edits `y.md` again. The next `step` of `a` gives "b/new/y.md changed here
and on another machine". Probe 2: the same with the landed note in `a/~`: the commit of the
interval commits it, and a second edit on `b` gives "a/~/x.md changed here and on another
machine". With no second edit, the next interval syncs. The user has to merge a conflict with
an older text of the other machine, and can drop the newer edit there.

Suggested fix: land into the notes and move the branch as one step. When a note does not land,
move the branch only past the notes that landed, for example with a commit of the stage on the
fetched commit for the landed paths, or record the fetched commit and land from it at the next
interval while the notes still hold what landed. Add the two probes as tests.

### B4B-51: a link that became a file lands as a link

Location: `src/setup/sync/land.rs:158-166` (`settle_link`).

Severity: medium.

Requirement: NOTESREP-2, FAIL-2.

Problem: `settle_link` serves each change where either side is a link. When the other machine
replaced a link by a file, the note here holds the old target, which is the old content of the
change, so `settle_link` removes the link and makes a new link with the text of the file as its
target. Probe 1 (a temporary test, removed): `a/~/l.md` is a link to `x.md` on both machines; `b`
makes it a file "# l is a note now". After the pull of `a`, `l.md` is a link to "# l is a note
now\n", and the next commit of `a` has `l.md` with mode `120000`: the push gives the broken link
to every machine. Probe 2: the same file with 8,800 bytes. `symlink` fails with "File name too
long" after the link is gone: the note is missing from the notes folder, the next commit deletes
it, and the sync then stops with a false conflict. The opposite change (a file that became a
link) gives a false conflict, and the sync stops. The same code is in 77df779d.

Suggested fix: choose the kind of each side by its mode: compare the note with the old side as a
link or a file, and write the new side as a file with the lock of the writer, or as a link. Make
the new link or file beside the note and rename it over the note, so that a failure leaves the old
note. Add the probes as tests.

### B4B-52: a reset of the user stops the pull for good

Location: `src/setup/sync/stage.rs:94-103` (`follow`), `src/setup/sync/pull.rs:27-30` (the
rebase).

Severity: low.

Requirement: NOTESREP-2, FAIL-1, FAIL-6.

Problem: `follow` writes the files of the index into the stage, but does not remove a file of the
stage that left the index. After the user runs `git reset HEAD~1` in the notes folder over a pull
that added `b/new/y.md`, the stage keeps `y.md` as an untracked file. The mirror covers only the
folder of this machine, so nothing removes it. Each later pull lands nothing and then fails in the
rebase. Probe (a temporary test, removed): the status is `Failed("error: The following untracked
working tree files would be overwritten by checkout:")` at two intervals in a row. The line names
no file, and the file is in `.git/zendo/stage`, which the user does not know. The pull of 77df779d
fails the same way.

Suggested fix: in `follow`, remove each file of the stage that the index does not have, outside
the folder that the mirror fills (for example `git clean` in the stage, or a walk of the stage),
and name the files when git refuses. Add the probe as a test.

### B4B-53: a mark with no rebase of the sync aborts a rebase of the user

Location: `src/setup/sync/pull.rs:112-117` (`Stage::ready`).

Severity: low.

Requirement: NOTESREP-3, FAIL-1.

Problem: a kill after the end of the rebase of the sync and before the removal of `pulling`, or
before the rebase starts, leaves the mark with no rebase. When the user then starts a rebase in the
notes folder and it stops on a conflict, `ready` takes it as the rebase of the sync and aborts it.
The notes folder keeps the conflict markers, and the mirror commits them on the branch. Probe (a
temporary test, removed): `rebase_halfway` in the notes folder, then the mark, then `step`. The
rebase of the user is gone, `HEAD:a/~/x.md` holds `<<<<<<< HEAD`, and the status is a conflict.

Suggested fix: write in the mark the commit that the rebase of the sync goes onto, and abort only a
rebase whose `onto` is that commit. Never commit a note with conflict markers while a rebase of the
user is open. Add the probe as a test.

### B4B-60: the drain of a way out drops two answers of a write

Location: `src/runtime/exit.rs:155-156` (`way_out`), `src/runtime/perform_files.rs:24-31`
(`write_note`).

Severity: low (a way out with a new note on a taken name, or with a waiting backup).

Requirement: WRITE-7 (S76-5, S76-10), FAIL-2, NOTE-35.

Problem: since 9b778114, the drain of `way_out` passes only `NoteWritten`, `WritesEnded` and
`NoteOutside` to the model. `write_note` gives two other answers to a write:

- A new note whose name a file holds gets the next free name: `NotePlaced { asked, at }`, then
  `NoteWritten` under `at`. With `NotePlaced` dropped, the model does not follow the note to `at`
  and still counts the write of `asked` as running. Probe (a temporary test in
  `src/runtime/exit_tests.rs`, removed; a fake disk that answers as `write_note` does): text typed
  in the float, then `way_out` with an error. `given_up` is "zendo ended before the write of
  2026-12-08-probe-placed.md ended: a file written in place keeps its backup name~~ for the next
  start", though the write ended; `main.rs` prints it and skips the last sync, the defect of
  B4B-20. With `NotePlaced` in the filter, `given_up` is `None`, as at d1d4d310.
- A write that a waiting backup stops answers `Backup` and writes nothing. With `Backup` dropped,
  the message says that the write did not end. With `Backup` in the filter, `given_up` is `None`
  and `unsaved()` is empty, so the text is lost with no word, as at d1d4d310.

Suggested fix: give `NotePlaced` to the model in the drain; the moves are read before it, so it
releases nothing that is lost. Name a write that a waiting backup stopped as a text that is not
saved. Add both probes as tests.

### B4B-70: the merge commit drops an entry that the user committed by hand

Location: `src/setup/sync/pull.rs` (`merge`, `brought`), `src/setup/sync/land.rs`
(`Change::kept`, `diff`).

Severity: low (only entries that the user commits by hand). New in 01a9dc12.

Requirement: NOTESREP-2, NOTESREP-3, FAIL-1.

Problem: `merge` reads the tree of the remote and applies `ours`, the changes of this branch
since the common commit. `diff` leaves out each change that `kept` names: a backup `name~~` and a
gitlink. So a change of that kind on this side is not in the merge commit. Probe 1 (a temporary
test, removed): on `a`, `git add a/~/x.md~~` and `git commit` by hand; `b` pushes a new note;
`pull_push_in(a)` is `Synced`, and `git show HEAD:a/~/x.md~~` fails: the merge commit has no
backup, and `git status` shows `?? a/~/x.md~~`. Probe 2: the same with a repository inside,
`a/~/sub`, committed by hand as a gitlink: `git ls-tree HEAD a/~/sub` is empty after the merge. The
push gives the merge to the remote, so the entry is gone on the branch of every machine. Both
probes pass on the sync code of 9eed8204, where a rebase kept the commit.

Suggested fix: build the merge from the full diff of this branch (no `kept` filter), or start the
temporary index from `HEAD` and apply the changes of the remote that landed. Add both probes as
tests.

### B4B-71: an edit of a landed note while a stopped pull waits gives a false conflict

Location: `src/setup/sync/land.rs` (`settle`), `src/setup/sync/pull.rs` (`integrate`).

Severity: low. Older: the same steps give the same conflict on the sync code of 9eed8204.

Requirement: NOTESREP-3, FAIL-1, FAIL-6.

Problem: a pull stops after its notes landed and before the branch moved: a kill, or a git step
that fails (for example `read-tree` while another git holds `.git/index.lock`). The mark waits
for the next interval. When the user edits a landed note in that time, the note holds neither
the old text nor the text of the remote, and `settle` takes it as a conflict. Probe (a temporary
test, removed; a `git` on the `PATH` of the test fails `read-tree -m` once): `b` changes `x.md`,
the pull of `a` lands it and fails; `a` saves "# x from b\nand a line of a"; each later `step`
gives "a/~/x.md changed here and on another machine". Nobody here changed the old text. The
`git pull` that the message asks for fails with "Your local changes to the following files would
be overwritten by merge", and it also names the landed notes that the user did not change.

Suggested fix: write in the mark the paths that the pull wrote. While the mark waits, take a
written note that changed again as a change of this machine on top of the remote, not as a
conflict. Name in the message what the user can do while the notes have local changes.

### B4B-72: a global ignore of `*~` stops the sync of the scratchpad

Location: `src/setup/sync/stage.rs` (`commit_stage`, `follow`).

Severity: medium. Older: the commit has used `git add -A` with the ignore rules of the user since
before 77df779d.

Requirement: NOTESREP-2, FAIL-1, FAIL-6.

Problem: the stage runs `git add -A -- <folder>`, which skips each file that an ignore rule of the
user matches. The ignore templates of GitHub for Linux, Emacs and Vim have `*~`, and that pattern
matches the folder `~` of the scratchpad of each machine. Probe (a temporary test, removed):
`core.excludesFile` of `a` names a file with `*~`; a new note `a/~/new.md`; `commit_in` returns
`Ok(false)`, and `git ls-files` does not have the note. No interval commits it, and the status
shows no problem. A note that is already tracked still syncs, so the user sees only some notes
missing on the other machines.

Suggested fix: run the git of the stage with no ignore rules of the user (for example
`-c core.excludesFile=` and `add --force`, with the backups of zendo kept out as now), or say in
the status which notes an ignore rule keeps out. Add the probe as a test.

### B4B-73: a save of the same size in the same second is not committed

Location: `src/setup/sync/mirror.rs` (`put`, `RECENT`).

Severity: low (the save is late, not lost). Older: `mirror.rs` is the same in 9eed8204.

Requirement: NOTESREP-2, NOTESREP-8.

Problem: `put` gives a copy of a note that changed in the last 2 s the time 0. Git compares the
times of a file in whole seconds and checks the content of an entry only when its time is not
older than the index. With the time 0, a second copy of the same size in the same second as the
last `git add` has the same size, time and second of `ctime` as the entry, so git does not read
it. Probe (a temporary test, removed): ten times, at the start of a second, a note is written and
committed, then written again with the same size and committed: each second `commit_in` returns
`Ok(false)`, and `HEAD` holds the first text (10 of 10). A later interval in another second
commits it. At the exit, `last` can run in the same second as the last interval: the last save
then stays out of the exit push until the next start. A probe with two workers in one repo met it
too.

Suggested fix: give a recent copy the time of its own write, which git checks, and keep the time
of the note only for a copy that is not recent; or run `git add` with the copies refreshed
(`update-index --really-refresh` on the changed paths). Add the probe as a test.

### B4B-80: a way out names a move that ended

Location: `src/runtime/exit.rs:159` (`way_out`), `src/runtime/exit.rs:121-124` (`moves_of`).

Severity: low (the message is false; the last sync waits for the next start for a true reason).

Requirement: WRITE-7 (S76-38), FAIL-6.

Problem: since 9b778114, `way_out` reads the waiting moves before the drain. When a command did
not end in the limit, `moves_of` takes `moves_waiting(true)`: also each sent move whose answer
waits in the channel. The drain then takes the answer, and the move is done, but the message
still names it. Probe (a temporary test in `src/runtime/exit_tests.rs`, removed; a fake disk that
answers a move as done and never ends the write "never"): the move of `pm.md` to `pn.md`, a write
of `probe-pw.md`, then `way_out` with an error. Result: "zendo ended before the write of
/exit/probe-pw.md and the move of /exit/pm.md to /exit/pn.md ended", and after the drain
`moves_waiting(true)` is empty.

Suggested fix: before the drain, read only the held moves (`moves_waiting(false)`), which no
executor takes. After the drain, add the sent moves that still wait, when a command did not end.
Add the probe as a test.

### B4B-81: a way out names only one text that a backup stopped

Location: `src/runtime/exit.rs:129` (`way_out_words`), `src/core/docs.rs:138-141`
(`text_in_no_file`).

Severity: low (a way out with two writes that waiting backups stop).

Requirement: FAIL-2, WRITE-7, WRITE-26.

Problem: `text_in_no_file` gives the first held path whose text no file holds (`find`). Probe (a
temporary test in `src/runtime/exit_tests.rs`, removed; the fake disk of the tests): writes of
`probe-bk-1.md` and `probe-bk-2.md`, each stopped by a waiting backup, then `way_out` with an
error. Result: "zendo ended, and the write of /exit/probe-bk-1.md failed: its text is not saved".
The text of `probe-bk-2.md` is in no file, and no word names it. The words "failed" are not true
for either path: no write failed; each text waits for the choice of a version.

Suggested fix: name each held path whose text no file holds, with words that say that the text
waits for the choice of a version and is not saved. Add the probe as a test.

### B4B-82: a save under the name of a held move makes a second file

Location: `src/core/app/files_apply.rs:66-71` (`move_file`), `src/core/app/files.rs`
(`write_doc`).

Severity: low (two chained moves and a save before the answer of the first).

Requirement: FILES-13, WRITE-7, NOTE-35.

Problem: the moves `a.md` to `b.md` and `b.md` to `c.md` are asked; the second is held. A save of
the note then asks a write of `c.md`, which goes to the runtime at once. The runtime moves
`a.md` to `b.md`, then writes `c.md` as a new file. When the held move goes, `c.md` exists, and the
move is refused. Probe (a temporary test in `src/runtime/exit_tests.rs`, removed; real files, the
two moves, the save and the quit, then `exit`): the exit is `Ends(None)`; `b.md` holds "# A",
`c.md` holds "# A\nmore". In a way out the result on disk is the same, and the message names only
the held move. Not brought by 24b7bedc: the drain is not in this path.

Suggested fix: hold a write of a document whose name a held move goes to until that move is done,
or send it under the name where the file is. Add the probe as a test.

### B4B-90: a held write stays forever when its move goes back

Location: `src/core/docs/loads.rs:144-149` (`save`), `src/core/docs/moves.rs:93-97`
(`writes_into`), `src/core/app/files_apply.rs:185-191` (`undo_move`). New in d02ee04c.

Severity: medium (the text of a save is lost; each later exit waits the whole limit).

Requirement: FAIL-2, WRITE-7, FAIL-6.

Problem: `save` puts a write in `Moves` while a held move goes to its name. Only `files_said`
takes it out, at the answer `Followed` of the move before. When the disk refuses that move,
`undo_move` takes the held move back, and nothing takes the write out. Probe (a temporary test in
`src/runtime/exit_tests.rs`, removed; real files): `b.md` is there, the moves `a.md` to `b.md` and
`b.md` to `c.md`, a save of `c.md` with "# A\nmore", the answers, the quit, `exit`. Result: the
files are `a.md` ("# A") and `b.md` (the other file); no file holds "more". `running_paths` keeps
`c.md`, so the exit takes 5.003 s, the whole limit, and gives "zendo ended before the write of
.../c.md ended: a file written in place keeps its backup name~~ for the next start". No backup is
there. A way out gives the same words. With the hold taken out (the code of 24b7bedc), the same
probe ends at once with "# A\nmore" in `c.md`.

Suggested fix: when a held move goes back, send its held writes under the name where the file is
now, or give them back to the model as texts that are not saved. Add the probe as a test.

### B4B-91: a held write that the exit gives up is named as kept in a backup

Location: `src/runtime/exit.rs:109-118` (`given_up`), `src/core/docs/loads.rs:144-149` (`save`).
New in d02ee04c.

Severity: low.

Requirement: FAIL-2, WRITE-7, FAIL-6.

Problem: `given_up` adds the words about the backup `name~~` to each write of `running_paths`. A
held write is in `running_paths`, but it never went to the runtime, so no backup holds its text.
Probe (a temporary test, removed; real files): the moves `a.md` to `b.md` and `b.md` to `c.md`, a
save of `c.md`, then `way_out` with an error. Result: "zendo ended before the write of .../c.md and
the move of .../b.md to .../c.md ended: a file written in place keeps its backup name~~ for the
next start"; the only file is `b.md` with "# A". The text of the save is in no file.

Suggested fix: name a write that waits in `Moves` as a text that is not saved, with no words
about a backup.

### B4B-92: a save in a folder of a held rename makes a second file

Location: `src/core/docs/moves.rs:83-85` (`held_into`), `src/core/docs/moves.rs:93-97`
(`writes_into`). Older: the same result at 24b7bedc.

Severity: low.

Requirement: FILES-13, WRITE-7, NOTE-35.

Problem: `held_into` and `writes_into` compare whole names. Probe (a temporary test, removed; real
files): the note `f/a.md`, the renames of the folder `f` to `g` and of `g` to `h`, a save of
`h/a.md`, the quit, `exit`. Result: `Ends(None)`; `g/a.md` holds "# A", and `h/a.md` holds
"# A\nmore". The write made `h/`, and the held rename was refused.

Suggested fix: hold a write whose path is inside the name that a held move goes to
(`starts_with`, as `goes_under` does), and release it with that move. Add the probe as a test.

### B4B-93: the text of a save goes against another file when its held move is refused

Location: `src/core/docs/moves.rs:166-184` (`files_said`), `src/core/app/files_apply.rs:185-191`
(`undo_move`). Older: the same result at 24b7bedc.

Severity: low.

Requirement: FILES-13, WRITE-23, FAIL-6.

Problem: the held write goes out right after its held move, before the answer of the move.
Probe (a temporary test, removed; real files): another program makes `c.md` with "foreign" after
the load; the moves `a.md` to `b.md` and `b.md` to `c.md`, a save of `c.md`, the quit, `exit`.
Result: `Ends(None)`, no word; `b.md` holds "# A", `c.md` holds "foreign", and `c.md~~` holds
"# A\nmore". The text of the note is now a version of the file of the other program.

Suggested fix: send a held write only at the answer of its move: under the new name when the move
is done, under the old name when it goes back. Add the probe as a test.

### B4B-94: a quit names only one text that a backup stopped

Location: `src/core/app/conflict.rs:117-121` (`quit`), `src/core/docs.rs:138-140`
(`text_in_no_file`). Older.

Severity: low.

Requirement: FAIL-2, WRITE-7, WRITE-26.

Problem: the fix of B4B-81 changed only the way out. The quit still asks `text_in_no_file`, the
first path. Probe (a temporary test, removed; the fake disk of the tests): writes of
`probe-q-bk-1.md` and `probe-q-bk-2.md`, each stopped by a waiting backup, their answers, then the
quit twice and `exit`. Result: `texts_in_no_file` names both; the first quit stays for the first
text; the second quit leaves, and `exit` gives `Ends(None)`. No word names `probe-q-bk-2.md`.

Suggested fix: keep zendo open once for each text of `texts_in_no_file`, or name them all in one
message. Add the probe as a test.

### B4B-95: a way out names a move that went back and not the refusal

Location: `src/runtime/exit.rs:166-168` (`way_out`), `src/core/app/files_apply.rs:185-191`
(`undo_move`). Older: since 9b778114.

Severity: low.

Requirement: FAIL-6, WRITE-7 (S76-38).

Problem: the held moves are read before the drain. When the answer in the drain is a refusal,
`undo_move` takes the held move back and shows the refusal in a flash, which no screen shows any
more. Probe (a temporary test, removed; real files): `b.md` is there, the moves `a.md` to `b.md`
and `b.md` to `c.md`, then `way_out` with an error. Result: "zendo ended before the move of
.../b.md to .../c.md ended"; the files are `a.md` and `b.md` (the other file). The message tells of
a rename that went halfway; the rename was refused.

Suggested fix: after the drain, drop the moves that went back and name each move that the disk
refused, with its reason.

### B4B-96: no test holds the sent moves that a way out names

Location: `src/runtime/exit.rs:168` (`way_out`), `src/runtime/exit_tests.rs`. New in d02ee04c.

Severity: low.

Requirement: WRITE-7 (S76-38).

Problem: hand mutant: `moves.extend(moves_of(app, None)...)` in place of
`moves.extend(moves_of(app, change)...)`. All 33 tests of `runtime::exit` pass. The code is right
today: a probe with a move that never ends gives "zendo ended before the move of /exit/q1.md to
/exit/q-never.md ended".

Suggested fix: add the probe as a test.

### B4B-100: an edit after a kill during the writes of a pull replaces the remote text

Location: `src/setup/sync/land.rs` (`land`), `src/setup/sync/pull.rs` (`integrate`, `pulling`).

Severity: medium (a text of the other machine goes from the branch with no message; the history of
git keeps it). New in f733060a.

Requirement: NOTESREP-3, FAIL-1.

Problem: `land` calls `begin` with each note that the check found `Ready`, and `begin` writes the
mark with all of them before the first write. Only after the second pass does `integrate` write
the mark again with the notes that were written. A kill, a crash or a loss of power during the
second pass leaves a mark that names notes that still hold the old text. When the user edits such
a note (in another editor, or in a second zendo of the same notes repo), `settle` finds a changed
note of the list and returns `Done`. The merge takes the text of the remote, and the next commit
puts the edit of this machine over it. Probe (a temporary test, removed): `b` changes `a/~/x.md`
to "# x from b" and pushes; `a` fetches; the mark names the fetched commit and `a/~/x.md`,
`a/~/gone.md` and `b/new/y.md`, as `begin` writes it; no note is written; `a` writes
"# x\nand a line of a"; `step`. Result: `Synced`, and `main:a/~/x.md` of the remote is
"# x\nand a line of a". "# x from b" is gone from the branch. On the sync code of 01a9dc12 (a mark
with no list), the same steps give a conflict on `x.md`, and the remote keeps "# x from b".

Suggested fix: add a note to the list of the mark only after its write ends: first the note, then
the mark with it. A kill between the two leaves at most one written note out of the list, and
that note gives a false conflict, which is the safe side. Add the probe as a test.

### B4B-101: the git step of the conflict message does not always work

Location: `src/setup/sync/pull.rs` (`conflict`).

Severity: low. New in f733060a (the message is new).

Requirement: NOTESREP-3, FAIL-6.

Problem: the message names `git -C <repo> show <commit>:<path>` with no quotes. Probes (temporary
tests, removed; the command of the message run with `sh -c`, as a user pastes it):

1. A note `a/~/it's my note.md` changed on both machines: `sh` fails with "unexpected EOF while
   looking for matching `''". A name with a space gives git two arguments.
2. `b` deletes `a/~/gone.md`, and `a` edits it: git fails with "path 'a/~/gone.md' exists on
   disk, but not in '<commit>'". The message does not say that the other machine deleted the note.
3. The user gives `x.md` the text of the other machine and adds the edit of this machine at once,
   before the next interval: the conflict stays (three more intervals). The two parts work only
   with an interval between them, and the message does not say so.
4. A stopped pull waits; the user edits a landed note and commits by hand (`git add -A`,
   `git commit`). Each interval gives a conflict on that note. When the user gives the note the
   text of the other machine, the conflict stays (four intervals): `end_pull` stops the interval
   before the commit. Items 3 and 4 give the same result on the sync code of 01a9dc12.

Suggested fix: quote the folder and the path for a shell, or name the note and the commit in
words. For a note that the other machine deleted, tell the user to delete the note. Tell the user
to wait until the status shows the sync again before the edit goes back on top. Add the probes as
tests.

### B4B-102: a conflict no longer stops the commits

Location: `src/setup/sync/syncer.rs` (`step`, `last`), `src/setup/sync/land_tests.rs`
(`a_note_changed_here_and_there_stops_the_sync`).

Severity: low (no text is lost, but the code and the requirement do not agree). New in f733060a.

Requirement: NOTESREP-3, NOTESREP-8.

Problem: NOTESREP-3 says: "If the pull of the notes repo has a conflict, then the system shall
stop the sync, keep the files as they are, and show the problem." The same page says that the
sync commits and pushes. f733060a removes the early return of `step` during a conflict: each
interval commits the folder and then pulls, and only the push stops. The test lost its check that
no commit takes the text of this machine. The probes found no loss: the commits hold only the
notes of this machine, nothing lands, the remote keeps its text, and after the two parts of the
message the merge holds both texts. The commit is what makes the step of the message work: with
no commit, the text of this machine that an earlier interval committed stays on the branch, and
`brought` gives the conflict for ever (the same probe on the sync code of 01a9dc12). The exit
(`last`) still returns during a conflict with no commit, so the last edits wait for the next
start, unlike an interval.

Suggested fix: one of two. (a) The user approves a new text of NOTESREP-3, for example "stop the
pull and the push, keep the files as they are, and show the problem", and `last` commits during a
conflict as `step` does. (b) To keep NOTESREP-3 as it is: no commit during a conflict. `brought`
takes a note that changed on both sides as resolved when the note in the folder, read under the
lock of the writer, holds the text of the remote, and the merge takes the remote entry for that
path. The next commit after the merge adds the edit. The step of the message then works with no
commit.

### B4B-103: the test of B4B-73 does not check the same second

Location: `src/setup/sync/land_tests.rs` (`a_save_of_the_same_size_in_the_same_second_is_committed`).

Severity: low (a test only). New in f733060a.

Requirement: NOTESREP-2.

Problem: the line `assert_eq!(now().as_secs(), now().as_secs())` compares two reads of the clock,
one right after the other. It does not compare the second of the first commit with the second of
the second save. The test waits for the start of a second, so on a quick machine both saves fall
in one second, and the test failed on the sync code of 01a9dc12. Under load, the two commits take
more than one second, and the test then passes on the old code with no message.

Suggested fix: keep the second before the first write, compare it with the second after the
second commit, and run the round again when they differ.

### B4B-104: an undo of a landed note while a stopped pull waits is lost

Location: `src/setup/sync/land.rs` (`settle`).

Severity: low. Older: the same steps give the same result on the sync code of 01a9dc12.

Requirement: FAIL-1, NOTESREP-3.

Problem: `settle` compares the note with the old text before it looks at the list of the mark. A
note of the list that the user set back to the old text is `Ready`, and the second pass writes the
text of the other machine again. Probe (a temporary test, removed): the mark names the fetched
commit and `x.md`; `x.md` holds "# x", the old text, as after an undo of the landed "# x from b";
`step`. Result: `Synced`, and `x.md` holds "# x from b" again.

Suggested fix: for a note of the list, each text other than the new text is a change of this
machine (`Done`), also the old text. This is safe only with the fix of B4B-100, where the list
holds only notes that were written. Add the probe as a test.

### B4B-110: the step of the conflict message overwrites an edit that no commit has

Location: `src/setup/sync/syncer.rs` (`step`), `src/setup/sync/meet.rs` (`conflict`).

Severity: medium (a text of this machine is lost when the user follows the message; git has no
copy). New in b7ac3315: on the sync code of f733060a, the next interval committed the edit.

Requirement: FAIL-1, NOTESREP-3, FAIL-6.

Problem: a conflict can come from an edit that is not committed: an edit of a note that a stopped
pull did not write yet (B4B-100), or an edit between the commit and the pull of one interval.
During the conflict, b7ac3315 commits nothing, so the edit is only in the note. The message says
"give a/~/x.md the text of the other machine, which `git -C '...' show '...'` shows". A user who
runs that command into the note loses the edit. Only the message for a deleted note says "to keep
its text, save it under another name first". Probes (temporary tests, removed): a mark that names
`gone.md` only, then an edit of `x.md`, then two `step`s: `Conflict` on `x.md`, and no blob of the
repo (`cat-file --batch-all-objects`) holds the edit. The same check after an edit that is not
committed and a pull: no blob on b7ac3315, a blob on f733060a.

Suggested fix: name the step to keep the text in the message for each changed note too, for
example "save the text of this machine under another name first". Or copy the text of this
machine into a commit that no branch takes, and name it in the message. Add the probe as a test.

### B4B-111: the conflict ends with an offline interval or a restart

Location: `src/setup/sync/syncer.rs` (`step`).

Severity: low (no text is lost: the conflict comes back at the next pull, and the step of the
message ends it). Older: the state of 01a9dc12 also held the conflict only in memory.

Requirement: NOTESREP-3.

Problem: `step` skips the commit only while the state is `Conflict`. Probes (temporary tests,
removed): during a conflict, the remote URL is made wrong; two `step`s give `Offline`, and the
second commits the notes. A new worker (a restart) during a conflict commits the notes in its
first `step`, then shows the conflict again. While offline, the status shows "offline", not the
conflict.

Suggested fix: decide the conflict from the repo, not from the state of the worker: for example,
a mark in `.git/zendo` that the pull writes with the conflict and removes when it ends.

### B4B-112: the test of B4B-100 does not fail on the old code

Location: `src/setup/sync/land_tests.rs` (`a_note_that_did_not_land_is_not_taken_as_landed`).

Severity: low (a test only). New in b7ac3315.

Requirement: NOTESREP-3, FAIL-1.

Problem: the test stops the land with a folder that git cannot write, not with a kill. On the sync
code of f733060a, `integrate` wrote the mark again with the written notes before the verdict, so
the test passes there. Only `the_mark_names_a_note_only_after_its_write` holds the order of B4B-100.

Suggested fix: name the test for what it checks, or make it stop the land between two writes with
the mark of the first only, as a kill leaves it.

### B4B-120: a held save that the drain of a way out sends is lost and named as kept in a backup

Location: `src/runtime/exit.rs` (`way_out`, `given_up`), `src/core/docs/moves.rs` (`files_said`,
`send_back`). New in 7b47ff3f.

Severity: low (a way out during two chained renames and a save before the answer of the first;
the last text of the note is lost, and the words are false).

Requirement: FAIL-2, WRITE-7, FAIL-6.

Problem: a held save now goes to the runtime at the answer of its move, done or refused. A way out
calls `executor.finish` first, and the drain then gives the answers to the model. A write that an
answer in the drain releases goes to no executor, but `Sent` counts it as a write that runs.
Probe 1 (a temporary test in `src/runtime/exit_tests.rs`, removed; real files): the moves `a.md`
to `b.md` and `b.md` to `c.md`, a save of `c.md` with "# A\nmore\n", the answer of the first move,
then `way_out` with an error; the answer of the second move comes in the drain. Result: `c.md`
holds "# A\n", no file holds "more", and the words are "zendo ended before the write of .../c.md
ended: a file written in place keeps its backup name~~ for the next start". No backup is there. On
the code of b7ac3315, the same probe saves "# A\nmore\n" in `c.md`. Probe 2: `b.md` is there, the
same moves and save, then `way_out` with an error; the first move is refused in the drain. Result:
`a.md` holds "# A\n", and the words name a write of `a.md` with a backup. On b7ac3315 the text was
lost too, with the words of B4B-91.

Suggested fix: in a way out, name each write that the drain sends as a text that is not saved,
with no words about a backup, as `given_up` does for a held write. Add both probes as tests.

### B4B-121: a failed keep of the second stopped text has no words of the quit

Location: `src/core/app/conflict.rs:18` (`backup_found`). New in 7b47ff3f: the check is older,
but before the fix of B4B-94 the quit stayed open only for the first text.

Severity: low (words only).

Requirement: WRITE-7, FAIL-6 (S74-26).

Problem: `backup_found` adds "zendo stays open: quit again to leave without it" only when
`text_in_no_file()` is the path, and that is the first path. Probe (a temporary test, removed; the
fake disk): writes of `p15-bk-1.md` and `p15-bk-2.md`, each stopped by a waiting backup, then the
quit, which stays open and names both, then `Backup { found: Failed("no room") }` for one path.
For the first path the flash is "p15-bk-1.md: no room · zendo stays open: quit again to leave
without it". For the second path it is only "p15-bk-2.md: no room".

Suggested fix: test `texts_in_no_file().contains(&path)` in place of the first path. Add the probe
as a test.

### B4B-122: a doc comment describes another function

Location: `src/core/docs.rs:139-149`. New in 7b47ff3f.

Severity: low (documentation).

Requirement: none.

Problem: `writes_held_by_moves` and `moves_refused` were put between the doc comment of
`text_in_no_file` ("A text of zendo that waits for the choice of a version and that no file
holds: its path (S74-20).") and the function. `writes_held_by_moves` has that comment and its own
comment, and `text_in_no_file` has none.

Suggested fix: move the two lines back above `text_in_no_file`.

### B4B-130: a failed read of the conflict ref drops the earlier texts of this machine

Location: `src/setup/sync/conflict.rs` (`save`). New in ae9f0136.

Severity: low (a text of this machine is lost only after a failed `git rev-parse` and a later
`git gc`; the note still holds the text of the open conflict).

Requirement: FAIL-1, NOTESREP-3.

Problem: `save` reads the last commit of `refs/zendo/conflicts` with `git(..).ok()`. Each failure
of that git (the time limit, a git that fails) gives `None`, the same as no ref. The new commit then
has no parent, and `update-ref` replaces the ref with no check of its old value. The texts of all
earlier conflicts are then in no commit that a ref holds. Probe (a temporary test, removed; a `git`
on the `PATH` of the test that fails one command once): a conflict on an edit that is not committed
("# mine 1"), ended by the user; a second conflict on the same note ("# mine 2"), with the
`rev-parse` of the ref failed once. The ref has one commit, and the message of the second conflict
does not say that a text is not kept. After `git reflog expire --expire=now --all` and
`git gc --prune=now`, the command of the first message for the text here fails ("bad file"). With
no failure, the same steps keep both texts.

Suggested fix: tell no ref (`rev-parse -q --verify` ends with 1 and no message) from a failure. On
a failure, keep the texts out of the ref and say so in the message, as for a failed `write-tree`.
Give `update-ref` the old value (the last commit, or zeros), so that it never replaces a ref that it
did not read. Add the probe as a test.

### B4B-131: with no remote, a conflict stays open and stops the commits for good

Location: `src/setup/sync/syncer.rs` (`step`), `src/setup/sync/pull.rs` (`integrate`). New in
ae9f0136: on b7ac3315 the state `Local` ended the conflict, and the next interval committed.

Severity: low (no text is lost; the notes are not committed until the user adds the remote again or
deletes `.git/zendo/conflict`, which no message names).

Requirement: NOTESREP-3, NOTESREP-2.

Problem: only `integrate` removes `.git/zendo/conflict`. `pull_push_in` returns `Local` with no
pull when the repo has no remote. A user who removes the remote during a conflict, to keep the notes
on this machine only, gets the conflict at each interval and no commit. The status keeps the
message "The sync goes on when each note holds the text of the other machine"; the note holds that
text, and nothing changes. Probe (a temporary test, removed): a conflict on an edit that is not
committed; `git remote remove origin`; the note gets the text of the other machine, and a new note
`other.md` comes; four `step`s and then a new worker: each gives `Conflict`, and `HEAD` does not
move.

Suggested fix: end the conflict when the repo has no remote (`Local`), or name in the message how
to end it then. Add the probe as a test.

### B4B-140: no test covers a released save that the limit leaves out

Location: `src/runtime/exit.rs` (`way_out`, `late_writes`), `src/runtime/exit_tests.rs`. New in
5eeb313b.

Severity: low (a gap of the tests; the code is right now).

Requirement: FAIL-2, WRITE-7.

Problem: when the drain releases a save after the limit is spent, `late_writes` does not send it,
and `given_up` names it as "not saved: zendo ended before its write". No test reaches this branch.
Hand mutants, each restored, each passes all 43 tests of `runtime::exit`: `way_out_words` with
`&[]` in place of `&unsent`; `late_writes` with no check of `end`; one round in place of four.
Probe (a temporary test, removed; real files, a write of `n-never.md` that never ends): the moves
`a.md` to `b.md`, `b.md` to `c.md`, `x.md` to `y.md` and `y.md` to `z.md`, saves of `c.md` and
`z.md`, the answers of the first moves, then the write of `n-never.md` and `way_out` with an error.
On 5eeb313b the way out takes 2.0 s and names `c.md` and `z.md` as not saved, with no backup. With
either of the first two mutants, the words are "zendo ended before the write of c.md, n-never.md,
z.md ended: a file written in place keeps its backup name~~ for the next start": no backup of
`c.md` or `z.md` is there.

Suggested fix: add the probe as a test, with a check that the words name `c.md` and `z.md` as not
saved and with no backup.

### B4B-141: a way out does not do a move that its drain releases

Location: `src/runtime/exit.rs` (`late_writes`), `src/core/docs/moves.rs` (`files_said`). Older:
the drain dropped a released move before 5eeb313b too (B4B-41).

Severity: low (a way out during three chained moves and a save of the last name; the last text of
the note is lost, and the words say so).

Requirement: WRITE-7, FAIL-2.

Problem: `late_writes` gives only `Cmd::WriteNote` to the writer and drops a released move. A save
held behind that move stays held, and its text is lost, though the limit has time left. Probe (a
temporary test, removed; real files): the moves `a.md` to `b.md`, `b.md` to `c.md` and `c.md` to
`d.md`, a save of `d.md` with "# A\nmore\n", the answer of the first move, then `way_out` with an
error. The way out takes 1.1 ms of its 2 s. `c.md` holds "# A\n", and no file holds "more". The
words are "zendo ended before the move of c.md to d.md ended; the text of d.md is not saved: it
waited for the move of c.md to d.md".

Suggested fix: in `late_writes`, do the released commands in order until `end`: a move, then the
`NoteFollowed` of its step, then the writes that its answer releases. Else keep the words as they
are and record the loss as accepted for a way out.

### B4B-150: a late move holds the way out past its limit

Location: `src/runtime/executor_late.rs` (`do_late`). New in a8a17e64.

Severity: low (a way out, a chain of moves, and a mount that does not answer; zendo then does not
end and does not give the terminal back while the rename blocks).

Requirement: WRITE-7.

Problem: `do_late` calls `guarded(self.perform, ..)` for a move on the thread of `way_out`. It
checks the time only before each command, so a move that started before `until` runs to its end.
Before a8a17e64 such a move went only to the lane, whose `close` waits up to the limit and then
gives the move up. Probe (a temporary test, removed; real files, `real_but_never`, whose move to a
name with "never" sleeps 30 s): the moves `a.md` to `b.md` and `b.md` to `never.md`, a save of
`never.md`, no answer before `way_out` with an error. The drain releases the second move, and
`do_late` does it: the way out takes 30.0 s, not 2 s. With a rename that never returns, the way
out never ends.

Suggested fix: give a late move to a thread and wait for its answer only until `until`, as the
lane does; when the time ends, leave the move with the commands that did not go. A test: the probe,
with a check that the way out ends within the limit.

### B4B-151: a late move that was done is named as not ended

Location: `src/runtime/exit.rs` (`late_writes`). New in a8a17e64.

Severity: low (only the words after a way out are wrong; no text is lost by it).

Requirement: WRITE-7, FAIL-6 (S76-38).

Problem: when `do_late` returns commands that did not go, `late_writes` breaks out of its loop
with no `drained`. The answers of the commands that the round did stay in the channel, so the
model still has their moves as sent and not answered. Probe (a temporary test, removed; real
files; a write with "slow" in its text sleeps 30 s): the notes `o.md`, `a.md` and `x.md`; the moves
`a.md` to `a1.md` and `a1.md` to `b.md` with a save of `b.md` ("slow"), `o.md` to `p.md` and
`p.md` to `q.md`; the answer of the first move; then `x.md` to `y.md` and `y.md` to `z.md`, and
`way_out` with an error. In one round `do_late` does the move of `p.md` to `q.md`, gives the slow
write to the writer, and then the limit ends. `q.md` holds the note and `p.md` is gone, but the
words are "zendo ended before the write of b.md and the move of p.md to q.md and the move of y.md
to z.md ended".

Suggested fix: give the answers to the model (`drained`) also after a round that the limit
stopped, before the moves are named. A test: the probe, with a check that the words do not name
the move of `p.md` to `q.md`.

### B4B-152: the guard of B4B-41 has no test

Location: `src/runtime/exit_tests.rs`. New in a8a17e64.

Severity: low (a gap of the tests; the code is right now).

Requirement: WRITE-7, FAIL-6 (S76-38).

Problem: a8a17e64 turned `a_way_out_names_a_held_move_that_it_did_not_do`, which held the guard of
B4B-41, into a test of a move that is done. A hand mutant, restored, passes all 46 tests of
`runtime::exit`: `held = moves_of(app, None)` after `drained` in `way_out`. The guard can be
pinned. Probe (a temporary test, removed; real files; a write with "slow" in its text sleeps
30 s): the notes `a.md` and `x.md`; the moves `a.md` to `a1.md` and `a1.md` to `b.md` with a save
of `b.md` ("slow"); the answer of the first move; then `x.md` to `y.md` and `y.md` to `z.md`, and
`way_out` with an error. The drain releases the save
and the move of `y.md` to `z.md` in one round; the move waits for the slow write until the limit.
On a8a17e64 the words name "the move of y.md to z.md"; with the mutant they do not, though `y.md`
stays and `z.md` is not there.

Suggested fix: add the probe as a test, with a check that the words name the move of `y.md` to
`z.md` and that `z.md` is not there.

### B4B-160: the new ends of a conflict do not use the mark of a stopped pull

Location: `src/setup/sync/conflict.rs` (`recheck`, `no_remote`), `src/setup/sync/syncer.rs`
(`step`). New in 0e182f71.

Severity: low (it needs a pull that a kill stopped after it wrote a note, and then a conflict on
another note of that pull. Offline, an undo of the landed note is lost; the old text is still in
the history of the branch. With no remote, no text is lost, and the commits stop as in B4B-131.)

Requirement: FAIL-1, NOTESREP-3, NOTESREP-2.

Problem: a pull that a kill stopped leaves `.git/zendo/pulling` with the fetched commit and the
notes that it wrote. `end_pull` gives that list to `integrate`, so a written note that changed
since is a change of this machine (B4B-71, B4B-104). The two new ends of a conflict skip the list.
Probes (temporary tests, removed):

- Offline, `step` calls `recheck`, which calls `integrate` with an empty list. The other machine
  changes `x.md`, deletes `gone.md` and adds `y.md`; on this machine a mark names `x.md` as
  written, the user changes `x.md` back to "# x", and edits `gone.md`. The first `step` opens a
  conflict on `gone.md`. Offline, the user deletes `gone.md`; the next `step` ends the conflict
  and writes "# x from b" over the undo, and the mark goes. When the remote comes back, the remote
  keeps "# x from b". The same steps online keep "# x", and so do the same steps on ae9f0136. An
  edit of the landed note on top of the pulled text gets a false conflict offline for the same
  reason.
- With no remote, `pull_push_in` removes the conflict file and gives `Local`. The next
  `commit_step` runs `end_pull` first; the marked pull meets the edit of `x.md` again and opens
  the conflict again. The same mark, an edit of `x.md` that did not land, a conflict, then
  `git remote remove origin`, a new note, and six `step`s: the states are `Local`, `Conflict`,
  `Local`, `Conflict`, `Local`, `Conflict`, and `HEAD` does not move. On ae9f0136 the six states
  are `Conflict`.

Suggested fix: in `recheck`, end the marked pull (`end_pull`) when a mark is there, and run the
pull against the commit of the conflict file only when no mark is there. With no remote, remove
the mark with the conflict file, so that the notes stay as they are and go into the next commit,
or keep the conflict and name in the message how it ends. Add both probes as tests.

### B4B-153: saves of the old and the new name during a move race on one file

Location: `src/core/docs/moves.rs`, `src/core/docs/loads.rs`.

Severity: medium (the newest text can end in a backup, not in the note). Requirement: WRITE-*,
S76-38. Older; seen in the fix review of a8a17e64, outside its scope.

Problem: on the normal path, a save under the old name and a save under the new name while the
move runs went to one file in an order that left the older text in the note and the newest text in
`c.md~~`, in 2 of 7 runs.

Suggested fix: reproduce it as a test; the saves of both names of a moving note must go out in the
order of the edits, after the move, to its new name.

### B4B-161: the sync tests fail at random in one process

Location: `src/setup/sync/*_tests.rs`.

Severity: low (tests). Requirement: AGENTS.md, "Tests". Older; seen in the fix review of 0e182f71.

Problem: under `cargo test`, where tests share one process, tests of `setup::sync` fail at random.
Under nextest, each test runs in a process of its own and they pass. A test that shares state of
the process (the environment, the current folder, a shared path or lock folder) breaks the rule.

Suggested fix: find the shared state (run `cargo test --lib setup::sync` many times), give each
test its own, or mark the test `#[serial]` with the reason.

### B4B-170: a save of the new name during a folder rename makes a second file

Location: `src/core/docs/loads.rs` (`save`), `src/core/docs/moves.rs` (`sent_source`),
`src/runtime/perform_files.rs` (`Placed::real`). New in 13558c32.

Severity: medium (the note is in two files: the newest text is in a file in a folder that the user
renamed away, and the note keeps the older text).

Requirement: FILES-13, WRITE-1, FAIL-2.

Problem: `sent_source` maps a name in the new folder to the same name in the old folder, through the
prefix of the folder. The runtime then writes that old name. `Placed::real` follows only a whole
name that a move took (`steps.get(&path)`), so a write of `f/a.md` after the move of the folder `f`
to `g` is not taken to `g/a.md`: `over` makes the folder `f` again and writes a new file. Probe (a
temporary test, removed; real files, 20 rounds): the note `f/a.md`, the rename of `f` to `g`, a
save of `g/a.md` with "# A\n2\n", and the quit. At 13558c32, `f/a.md` holds "# A\n2\n" and
`g/a.md` holds "# A\n" in each round. On the docs code of a8a17e64, `g/a.md` holds "# A\n2\n" in
each round. With an earlier save of `f/a.md` too, the result at 13558c32 is the same.

Suggested fix: make `Placed::real` follow a move of a folder that holds the path (the longest
moved prefix), as `sent_source` does; that also fixes B4B-171. Else map only whole names in
`sent_source`. Add the probe as a test, for both names.

### B4B-171: a save of the old name during a folder rename makes a second file

Location: `src/runtime/perform_files.rs` (`Placed::real`), `src/runtime/perform.rs` (`writes`).
Older: the same result on the code of a8a17e64.

Severity: medium (the note is in two files, as in B4B-170; it needs a save in the short time
between the rename of the folder and its answer).

Requirement: FILES-13, WRITE-1, FAIL-2.

Problem: while the rename of a folder waits for its answer, the editor holds the old name of the
note, and its save goes under that name. The lane does the rename first, and then the write.
`Placed::real` does not take the old name to the new folder, so the write makes `f/a.md` again.
Probe (a temporary test, removed; real files, 20 rounds): the note `f/a.md`, the rename of `f` to
`g`, a save of `f/a.md` with "# A\n2\n", and the quit: `f/a.md` holds "# A\n2\n" and `g/a.md`
holds "# A\n", at 13558c32 and on a8a17e64.

Suggested fix: as in B4B-170.

### B4B-172: a held save, then a save of another name, leaves the newest text in a backup

Location: `src/core/docs/loads.rs` (`save`), `src/core/docs/moves.rs` (`hold`, `writes_after`).
Older: the same result on the docs code of a8a17e64.

Severity: medium (the note shows an old text, and the newest text is only in a backup; the exit
says nothing).

Requirement: WRITE-18, FAIL-2, S76-27.

Problem: probe (a temporary test, removed; real files, 20 rounds): the note `a.md`, the moves
`a.md` to `b.md` and `b.md` to `c.md`, a save of `c.md` with "# A\n1\n" (it waits for the second
move), then a save of `a.md` with "# A\n2\n", and the quit. `c.md` holds "# A\n", the text from
before both saves, and `c.md~~` holds "# A\n2\n"; the exit gives `Ends(None)` and no words. The
same with the second save under `b.md`. A likely cause: the later save takes its base from the text
that the library has under `c.md`, the held text, which no write put on the disk, so the runtime
takes the file as changed outside.

Suggested fix: give a save of any name of the moving note the base of the text on the disk, not of
a held text; or hold a later save of the same note behind the held one, so that the saves go in the
order of the edits. Add the probe as a test.

### B4B-173: a save behind a move that never answers is named as a write with a backup

Location: `src/runtime/exit.rs` (`given_up`, `ended_before`). Older: the same words on a8a17e64.

Severity: low (only the words are wrong; the text is lost because the rename does not answer).

Requirement: FAIL-6, FAIL-2, WRITE-7.

Problem: probe (a temporary test, removed; real files; a move to a name with "never" sleeps 30 s):
the move of `a.md` to `never.md`, saves of `a.md` and `never.md`, and `way_out` with an error.
Both saves wait in the lane behind the move, and no write runs. The way out ends at 2.0 s. `a.md`
keeps "# A\n", and no backup is there. The words are "zendo ended before the write of a.md and the
move of a.md to never.md ended: a file written in place keeps its backup name~~ for the next
start". They do not say that the text is not saved.

Suggested fix: name a write that did not leave the lane as not saved, with no words about a
backup, as `given_up` does for a held write (B4B-91).

### B4B-180: with no remote, the landed notes of a stopped pull go into a commit as changes here

Location: `src/setup/sync/conflict.rs` (`no_remote`). New in 0ac2c112.

Severity: low (it needs a kill during a pull, a conflict, a removed remote, and later the remote
again. No text is lost, but the sync stops on a note that the user never edited, and the message
asks the user to "add the edit of this machine again" for an edit that does not exist.)

Requirement: NOTESREP-3, NOTESREP-2, FAIL-1 (B4B-50: no landed note goes into a commit as a change
of this machine).

Problem: `no_remote` removes `.git/zendo/pulling` with the conflict file. The branch did not move
to the commit of the stopped pull, so each note that the pull wrote differs from `HEAD`, and the
next commit takes it as a change of this machine. When the remote comes back, the merge base is the
commit before the stopped pull, and a newer text of the other machine of such a note is a conflict.
Probe (a temporary test, removed): the mark names `x.md`, and `x.md` holds the landed "# x from b";
`gone.md` is edited here and deleted there, so the first `step` opens a conflict on `gone.md`.
`git remote remove origin`; three `step`s give `Local`, and `HEAD:a/~/x.md` is "# x from b". The
user deletes `gone.md`. The other machine changes `x.md` to "# x from b 2" and pushes. The user adds
the remote again and writes a new note. Three `step`s give a conflict on `x.md`; `y.md` of the other
machine does not land, and the new note is not pushed. On 0e182f71 the same steps end `Synced`,
with "# x from b 2" and `y.md` here.

Suggested fix: with no remote, end the stopped pull with no network first, as `recheck` does: its
commit is in the repo. When that pull still conflicts, make the merge commit of the stopped pull
with the text here of each conflicting note, so that the branch has the commit of the remote and a
later pull starts from it. Add the probe as a test.

### B4B-190: a title rename during a folder rename of the tree moves the note back and leaves the newest text in a backup

Location: `src/runtime/perform_files.rs` (`Placed::real`, `in_place`), `src/runtime/perform.rs`
(`writes`). New in 7187e731; the same steps made three files on 13558c32 too.

Severity: medium (the note shows an old text, the newest text is only in a backup, a second file
holds an older text, and the exit says nothing. It needs a rename of a note by its title while the
rename of its folder from the tree waits in the lane, for example behind a load of the notes or a
long write.)

Requirement: FILES-13, WRITE-1, FAIL-2.

Problem: the core does not know a rename of the tree (`done: Some`) before its answer, so it asks
the title move of `f/a.md` to `f/b.md` in the old folder. The lane renames `f` to `g` first.
`in_place` takes only the old name of the next move through `Placed::real`, not its target: it
renames `g/a.md` to `f/b.md` and makes the folder `f` again. `Placed` keeps the step of that move
under the name of the core, `f/a.md`. `real` takes the earliest step first: the folder step takes
`f/a.md` to `g/a.md`, where no step matches, so the writes of `f/a.md` make a second file
`g/a.md`. Probe (a temporary test, removed; real files, 20 rounds): the note `f/a.md`; the rename
of `f` to `g` as the tree asks it, not answered yet; the move of `f/a.md` to `f/b.md`; saves of
`f/b.md` ("1") and `f/a.md` ("2"); all answers; a save of `f/b.md` ("3"); the quit. At 7187e731, in
each round: `f/b.md` holds "# f/a.md", the text from before all saves; `f/b.md~~` holds "3";
`g/a.md` holds "2"; the exit gives `Ends(None)` and no words. At 13558c32: `f/a.md` "2", `f/b.md`
"3", `g/a.md` "# f/a.md". With no saves, the note ends as `f/b.md` in the old folder at 7187e731,
and as `g/a.md` at 13558c32, where the title move failed.

Suggested fix: keep each step under the real name that the move left (the old name after
`in_place`), and remove it under that name at `NoteFollowed`, so that `real` goes on from it. Take
the target of a move through the steps of its folders too, or hold a title move while a file
operation of the tree on its folder waits, as S76-36 holds file operations behind the moves of the
core. Add the probe as a test.

### B4B-191: the words of the exit repeat a held save for each save

Location: `src/runtime/exit.rs` (`given_up`), `src/core/docs/loads.rs` (`save`). New in 7187e731.

Severity: low (only the words; each sentence is true).

Requirement: FAIL-6, S76-38.

Problem: since the fix of B4B-172, each save of any name of a note waits under its last name while
a held move goes there, and `given_up` names each held write. The fix sorts and dedups only the
writes that the lane held. Probe (a temporary test, removed; real files): the move of `a.md` to
`never.md`, which never answers; the held move of `never.md` to `c.md`; saves of `a.md`, `c.md` and
`never.md`; the quit, and a way out. Both words hold "the text of c.md is not saved: it waited for
the move of never.md to c.md" three times. At 13558c32 the sentence came once, beside the false
backup words of B4B-173.

Suggested fix: name each path of a held write once.

### B4B-192: two changes of the fix of 7187e731 have no test

Location: `src/runtime/exit.rs` (`ended`), `src/core/docs/loads.rs` (`save`, `in_folder`). New in
7187e731.

Severity: low (the code is right now; a later change can break it with no failing test).

Requirement: AGENTS.md "Tests" (a test that fails first), FAIL-2.

Problem: with `ended` back to no writes held by the lane, all 2,810 tests pass. A probe (a
temporary test, removed; real files): the move of `a.md` to `never.md`, which never answers, saves
of both names, and the quit. At 7187e731 the words are "zendo ended before the move of a.md to
never.md ended; the text of a.md is not saved: zendo ended before its write", which is true; at
13558c32 they claim a backup. With `in_folder` taken out of the base in `save`, the tests of
the commit pass. A probe (real files, 20 rounds): the note `f/a.md`, the rename of `f` to `g`, a save
of `g/a.md` ("1"), all answers, the rename of `g` to `f`, saves of `g/a.md` ("2") and `f/a.md`
("3"), and the quit. At 7187e731 `f/a.md` holds "3"; without `in_folder`, `f/a.md` holds "1" and
the newest text is only in `f/a.md~~`.

Suggested fix: add the two probes as tests that name B4B-173 and B4B-172.

### B4B-200: with no remote, the end of a stopped pull puts an edit here over the other machine

Location: `src/setup/sync/conflict.rs` (`no_remote`), `src/setup/sync/pull.rs` (`end_pull_here`),
`src/setup/sync/meet.rs` (`meet`). New in 859e0c7a.

Severity: low (it needs a kill during a pull, an edit here of a note that the pull changes, and a
removed remote that comes back. The text of the other machine stays in the history, but it goes
from the notes of both machines with no word.)

Requirement: NOTESREP-3, FAIL-1.

Problem: with `here`, `meet` opens no conflict and `settle` gives `Done` for a note that changed
here. The merge commit then has the commit of the pull as a parent, so git takes the change of the
other machine as merged. When the remote comes back, the merge base is the commit of the pull, and
the edit here is a change of this machine only. The fix review of 0e182f71 found for the same
steps with no stopped pull: "the end with no remote commits no text over a text of the other
machine". Probes (temporary tests, removed):

- The other machine changes `x.md` to "# x from b". A mark names its commit with no written note,
  and the user changes `x.md` to "# x edited here". `git remote remove origin`; three `step`s give
  a conflict on `x.md`, `Local`, `Local`. The remote comes back with a new note here: three
  `step`s give `Synced`, and the remote has "# x edited here". With no mark, and on 0ac2c112 with
  the mark, the same steps give the conflict on `x.md`, and the remote keeps "# x from b".
- The steps of `a_stopped_pull_ends_with_no_remote_and_the_remote_comes_back` without the delete of
  `gone.md` here: the remote gets "# gone, edited here" back, which the other machine deleted, with
  no conflict. On 0ac2c112 the same steps give the conflict on `gone.md`.

Suggested fix: with no remote, keep the record of each note that kept its text here over the
commit of the stopped pull (the path and that commit), and when the remote comes back, open the
conflict on each such note that does not hold the text of the remote. Or take the commit of the
pull into the branch only when no note changed here, and else end the pull as 0ac2c112 did with
the notes that it wrote out of the next commit. Add both probes as tests.

### B4B-201: zendo deletes the index.lock of a git of the user

Location: `src/setup/sync/killed.rs` (`killed`), `src/setup/sync/git.rs` (`with_env`). New in
859e0c7a.

Severity: medium (the commit of the user fails, and zendo commits its staged notes under another
message. It needs a `fetch` or a `push` of zendo that hangs until its limit of 30 s while a git of
the user holds the lock, for example `git commit -a` with an editor or `git add -p`.)

Requirement: NOTESREP-16, NOTESREP-18, FAIL-1 (answer of the user of 2026-12-08: zendo deletes
`.git/index.lock` only when zendo itself ended its own git at the time limit).

Problem: `with_env` calls `killed` for each git with no environment of its own that it ends at the
limit, and `killed` records any lock whose time is after the start of that git. A `fetch` or a
`push` takes no lock of the index, so a lock that comes while it runs is the lock of another
program. Probe (a temporary test, removed): the notes repo with a remote whose
`remote.origin.uploadpack` is `sleep 5; git-upload-pack`. zendo runs `fetch` with a limit of
1.5 s; 0.3 s later the user runs `git commit -a` with an editor that takes 6 s, which holds
`.git/index.lock`. The fetch ends with "took more than 1 s", and `.git/zendo/killed-lock` records
the lock of the user. The next `commit_in` deletes that lock and commits the edit of the user as
"notes". The git of the user then fails: "cannot lock ref 'HEAD': is at ... but expected ...". On
0ac2c112 no code of zendo deletes the lock. Checked with no defect: the lock of a git that zendo
ended goes at the next interval also after a restart (the record is in `.git/zendo`); a lock that
changed, was made again, or got a new time stays, and the commit says why; the pid in the record
is not used, so a reuse of the pid changes nothing.

Suggested fix: record a lock only for a git of zendo that takes the lock of the index (`add`,
`commit`, `update-index`, `read-tree`, `checkout-index`), and only when no lock was there when it
started. Add the probe as a test.

### B4B-210: with no `/proc`, the lock that zendo's own git left never goes

Location: `src/setup/sync/killed.rs` (`free`). New in 483a5072.

Severity: low (it needs a git of zendo that ends at its limit. Then each interval fails, as before
859e0c7a, until the user deletes the lock. No text is lost.)

Requirement: NOTESREP-16, FAIL-1 (answer of the user of 2026-12-08: zendo deletes the lock that its
own git left when it ended that git at the time limit).

Problem: `free` gives false when `/proc` does not read, so `clear_killed` keeps the lock and the
record. zendo runs on macOS (ATTN-12, `src/procs/macos.rs`), which has no `/proc`. There the
lock of a git that zendo ended never goes. Probe (a temporary change, removed): with `/proc` in
`free` changed to a folder that does not exist, as on macOS,
`the_lock_of_a_git_that_zendo_ends_goes_at_the_next_interval` fails: the lock stays and the
commit fails. On 859e0c7a the lock went on each system.

Suggested fix: read the processes on macOS with libproc, as `src/procs/macos.rs` does: the open
files of each process and the folder of each `git`. Add a test that runs the check through the
module of the system.

### B4B-211: the record takes the lock of a git of the user after the commit of zendo

Location: `src/setup/sync/killed.rs` (`killed`), `src/setup/sync/git.rs` (`with_env`). New in
483a5072.

Severity: low (it needs a hook `post-commit` or an auto maintenance of git that holds the commit
of zendo until its limit, and a git of the user that the check of `/proc` does not see. Only that
check keeps the lock of the user now, and no test fails without it.)

Requirement: NOTESREP-16, NOTESREP-18, FAIL-1 (answer of the user of 2026-12-08); AGENTS.md
"Tests".

Problem: `git commit` lets go of the lock of the index when it moves the branch, before it runs
the hook `post-commit` and the auto maintenance. When zendo ends its commit at the limit in that
part, a lock that came is the lock of another git, but `killed` records it as zendo's. Probe (a
temporary test, removed): the notes repo with a hook `post-commit` that sleeps 3 s. zendo runs
`commit -q -a` with a limit of 1.5 s; 0.5 s later the user runs `git commit -a` with an editor
that takes 4 s. The commit of zendo ends with "took more than 1 s", and `.git/zendo/killed-lock`
records the lock of the user. `commit_in` keeps the lock only because a live `git` runs in the
repo. With that check taken out of `free`, `commit_in` deletes the lock and commits the edit of
the user as "notes", and the commit of the user fails. With that check taken out, all 72 tests of
`setup::sync` pass: no test of the fix needs it.

Suggested fix: for `commit`, record the lock only when `HEAD` did not move while the commit ran:
after the move of the branch the commit holds no lock. Add the probe as a test.

### B4B-220: a title move there, back and there again never goes to the runtime

Location: `src/core/docs/moves.rs` (`Docs::moved`, the arm of `Effect::Followed`),
`src/core/docs/move_names.rs` (`Moves::rebase`). New in 3a2bfc2b.

Severity: medium (each save after the answers waits for a move that never goes, until the exit;
the exit names the text as not saved, so the text of the whole rest of the session is lost. It
needs three title moves of one note before the first answer, for example a title typed, undone and
typed again while the lane is busy.)

Requirement: FILES-13, WRITE-1, FAIL-2.

Problem: the fix calls `rebase` also at the answer of a move of the core (`Followed`). The core
follows its own moves at the ask, so the waiting moves have the new names already. Probe (a
temporary test, removed; real files, 20 rounds): the note `a.md`; the title moves `a.md` to
`b.md`, `b.md` to `a.md` and `a.md` to `b.md`; a save of `b.md` ("1"); all answers; a save of
`b.md` ("2"); the quit. The answer of the first move rewrites the third move to `b.md` to `b.md`
after `release` ran, and the answer of the second rewrites it to `a.md` to `b.md` after `release`
ran, so no answer releases it. In each round: `a.md` holds "1", `b.md` is not there, the move of
`a.md` to `b.md` waits, and the words are "the text of b.md is not saved: it waited for the move
of a.md to b.md". On 7187e731, `b.md` held "1" and `b.md~~` held "2". With the call of `rebase` in
the arm of `Followed` taken out, the probe passes, and all tests of the commit and all probes of
the fix review pass.

Suggested fix: rebase the waiting moves only at the answer of a move that the core did not follow
at its ask (`Effect::Moved`). Add the probe as a test.

### B4B-221: a new file in a folder that is being renamed is in two places

Location: `src/runtime/perform_files.rs` (`in_place`), `src/core/docs/move_names.rs`
(`Docs::as_now`). New in 3a2bfc2b.

Severity: low (the new file holds only its title; the text that the user types goes to a second
file in the old folder, which comes back).

Requirement: FILES-13, NOTE-35, FAIL-2.

Problem: `in_place` now takes the path of `FileOp::Make` and `FileOp::MakeFolder` into the new
folder, but `as_now` maps only the answer of a move, so the core gets `Make` under the old name
and opens it. Probe (a temporary test, removed; real files, 20 rounds): the document `f/a.md`
open; the tree asks the rename of `f` to `g` and then a new file `f/n.md` with the title "N"; all
answers; the quit. In each round: `g/n.md` holds "# N", the editor holds `f/n.md`, and the save of
the quit makes the folder `f` again with `f/n.md`. On 7187e731 the new file was `f/n.md` in a
folder `f` made again, and the core held the same name.

Suggested fix: give the core the path that the runtime made (for example in the answer of `Make`),
or hold a file operation of the tree in a folder while a rename of the tree on that folder waits.
Add the probe as a test.

### B4B-222: two renames of one folder before the first answer split a note

Location: `src/runtime/perform_files.rs` (`Placed::remove`), `src/core/app/files_msg.rs` (the
answer of a move with `done`). Older.

Severity: medium (the note is in two files; the newest text is in a folder that the user renamed
away, which comes back. It needs a second rename of the folder before the answer of the first.)

Requirement: FILES-13, WRITE-1, FAIL-2.

Problem: the tree shows `f` until the answer, so a second rename names `f` again. The runtime
moves `g` to `h`, and keeps that step under the name `g` with the name `f` of the core. The
`NoteFollowed` of `f` at the first answer removes both steps. The core follows `f` to `g`, and then
`f` to `h`, where it has nothing. Probe (a temporary test, removed; real files, 20 rounds): the
document `f/a.md` open; the tree renames `f` to `g` and `f` to `h`; the title moves `f/a.md` to
`f/b.md`; saves of `f/b.md` ("1") and `f/a.md` ("2"); all answers; a save of the name that the
core has, `g/b.md` ("3"); the quit. In each round: `h/b.md` holds "2", `g/b.md` holds "3", and the
exit gives `Ends(None)`. On 7187e731 the same steps also split the note.

Suggested fix: hold a file operation of the tree on a path while a rename of the tree on that
path or a folder of it waits, as S76-36 holds the operations behind the moves of the core. Add the
probe as a test.

### B4B-223: the tabs do not follow a renamed folder

Location: `src/core/tabs.rs` (`rename`), `src/core/app/find.rs` (`rename_recent`),
`src/core/app/version.rs` (`rename_session_docs`). Older.

Severity: low (no text is lost; a tab or a recent file opens a path that is gone).

Requirement: TABS-14, FILES-53.

Problem: these functions compare whole names, and a rename of a folder names only the folder.
Probe (a temporary unit test, removed): the document `f/a.md` open in write mode, tabs of `f/a.md`
and `f/c.md`, and the answer of the rename of `f` to `g` from the tree. After it, the editor holds
`g/a.md`, but both tabs and the recent file stay at `f/a.md` and `f/c.md`.

Suggested fix: change each path under the old folder to the same path under the new folder, as
`Writer::moved` does since 3a2bfc2b. Add the probe as a test.

### B4B-224: a note moved into a folder leaves the library and its next save goes to a backup

Location: `src/core/app/files_ops.rs` (`moved`), `src/docs/notes.rs` (`load_all_busy`). Older;
3a2bfc2b did not change this code.

Severity: medium (the note keeps an older text, the newest text is only in `name~~`, and the exit
says nothing).

Requirement: WRITE-1, FAIL-2, FILES-40.

Problem: the load reads only the top of the notes folder. `moved` adds the target to the extra
files of the loads only when it is outside the notes folder. So a note moved into `f/` is in no
load, and the next load takes it out of the library; the next save gets no base, and the runtime
takes the file as changed outside. Probe (a temporary test, removed; real files, 20 rounds): the
note `a.md` open, with `f/other.md`; the move of `a.md` to `f/a.md`; saves of `f/a.md` ("1") and
`a.md` ("2"); all answers, with loads that read the real notes folder; a save of `f/a.md` ("3");
the quit. In each round: `f/a.md` holds "2" and `f/a.md~~` holds "3". With the loads not answered,
the probe passes.

Suggested fix: keep a moved document in the extra files when the load does not read its folder.
Add the probe as a test.

### B4B-230: the step names `.git/index.lock` for the lock of another index

Location: `src/setup/sync/killed.rs` (`with_step`). New in e11f4342.

Severity: low (it needs a lock of an index of zendo's own and `.git/index.lock` at the same time.
The step then names the wrong file, and the lock that fails the sync stays.)

Requirement: NOTESREP-16, FAIL-6; AGENTS.md "Tests".

Problem: `with_step` adds the step when the failure contains `index.lock` and `.git/index.lock`
exists. The pull and the conflicts run git with an index of their own in `.git/zendo`
(`merge-index`, `conflict-index`), and the name of its lock also contains `index.lock`. Probe (a
temporary test, removed): the notes repo with `.git/index.lock` and
`.git/zendo/merge-index.lock`; `with_env` runs `read-tree HEAD` with `GIT_INDEX_FILE` set to
`.git/zendo/merge-index`. The failure is "fatal: Unable to create '.../.git/zendo/merge-index.lock':
File exists. If it stays when no git runs in .../notes, delete .../notes/.git/index.lock by hand."
Hand mutants, each restored: `with_step` with no check of the words `index.lock`, and with no
check that the lock exists. All 74 tests of `setup::sync` pass with each of them.

Suggested fix: add the step only when the failure names the path of `.git/index.lock`, or only for
a git with no environment of its own. Add the probe as a test, and a test where another failure
of git comes while `.git/index.lock` exists and gets no step.

### B4B-240: the step for the lock of the index comes only in English

Location: `src/setup/sync/killed.rs:96` (`with_step`). New in be56e79c.

Severity: medium (for each user whose git speaks another language, the step for a left
`.git/index.lock` never comes, and each interval of the sync fails with no step, until the user
finds the lock.)

Requirement: NOTESREP-16, FAIL-6.

Problem: `with_step` takes the path of the lock from the words `Unable to create '`. `with_env`
does not set the language of git, and git translates this message. With `LC_ALL=de_DE.UTF-8`, git
says "Schwerwiegend: Konnte '…/.git/index.lock' nicht erstellen"; in French "Impossible de créer
'…'"; in Russian the path is in «…». Probe: `the_step_is_only_for_the_lock_of_the_index_that_fails`
run with `LC_ALL=de_DE.UTF-8` on the test process fails at its last assertion: the failure on
`.git/index.lock` has no step. With `LC_ALL=en_US.UTF-8` it passes. The check of e11f4342 looked
for `index.lock` in the path, which git does not translate.

Suggested fix: add the step when the failure contains the full path of `<repo>/.git/index.lock`
(the path of a lock in `.git/zendo` does not contain it), with and without the links resolved; or
run git with `LC_ALL=C`. Add a test with a translated message.

### B4B-241: no test holds the check that the lock exists

Location: `src/setup/sync/killed.rs:97`. New in be56e79c.

Severity: low.

Requirement: NOTESREP-16, FAIL-6; AGENTS.md "Tests".

Problem: the step needs the named lock to exist, through `canonicalize`. A hand mutant,
`let real = |p: &Path| Some(p.to_path_buf());`, passes
`the_step_is_only_for_the_lock_of_the_index_that_fails` and the other tests of `setup::sync`. With
it, a failure on `.git/index.lock` that ends after the lock is gone tells the user to delete a file
that is not there.

Suggested fix: add a test where git names `.git/index.lock` in its failure and the lock is gone
before `with_step`, and the failure has no step.

### B4B-242: a held move back to a name goes before the move to that name

Location: `src/core/docs/moves.rs` (`Moves::release`). Older: `release` is from b913c022.

Severity: low (the note stays whole with the newest text, but under a name that is not its last
one, and the words on the screen are wrong. It needs four title moves of one note before the
first answer, for example a title typed, undone, typed and undone again while the lane is busy.)

Requirement: FLOAT-20, FILES-13.

Problem: the moves `a.md` to `b.md`, `b.md` to `a.md`, `a.md` to `b.md` and `b.md` to `a.md` are
asked before the first answer. The first goes; the other three wait. The answer of the first calls
`release` with `b.md`, which releases both moves that leave `b.md`: the second and the fourth. The
fourth must wait for the third. Probe (a temporary test, removed; real files, 20 rounds): the
note `a.md` on a real load, opened in write mode; the four moves; a save of the editor; all
answers; a save; the quit. In each round: the fourth move is refused with "a file with that name
exists", the editor and the file are `b.md` with the newest text, no backup, and `Ends(None)`.
With three moves, the note ends at its last name.

Suggested fix: release only the first held move that leaves the target, in the order of the asks;
the next one goes at the answer of the move before it. Add the probe as a test.

### B4B-243: the library does not follow a renamed folder of the open note

Location: `src/core/app/files_ops.rs` (`Files::moved_inside`). Older: since 3a2bfc2b the editor
follows a renamed folder, but `Files::current` does not; 758d3a99 did not change it.

Severity: low (no text is lost; the note pane loses its document until the next load).

Requirement: FILES-13, TABS-14. No requirement states what the note pane shows after the rename
of the folder of its document.

Problem: `moved` changes `current` only when it is the moved name, and `moved_inside` changes the
notes and the extra files of the folder, not `current`. Probe (a temporary test, removed; real
files): `f/a.md` and `top.md` on a real load; `f/a.md` opened in write mode; the tree renames `f`
to `g`; all answers. The editor holds `g/a.md`, `current` is still `f/a.md`, and `info::note` is
none. Read mode, then the write key: the editor starts a new note (no path) in place of `g/a.md`.
With a title move of `f/a.md` to `f/b.md` before the answer, the same: `current` is `f/b.md`.

Suggested fix: in `moved_inside`, change `current`, `opening` and `as_is` under the old folder to
the same name under the new folder. Add the probe as a test.

### B4B-244: three parts of the fix of 758d3a99 have no test

Location: `src/core/app/files_ops.rs` (`Files::moved_inside`, the loop over `extra`),
`src/core/docs/move_names.rs` (`Moves::tree_under`, `name.starts_with(path)`), `src/core/tabs.rs`
(`Tabs::rename`, the jumps). New in 758d3a99.

Severity: low (the code is right now; no test holds it).

Requirement: WRITE-1, FILES-40, TABS-14; AGENTS.md "Tests".

Problem: hand mutants, each restored; all tests of the commit and all older tests pass with each:
the loop over `extra` in `moved_inside` taken out; `meets` with only `path.starts_with(name)`;
the jumps moved only for the whole name. The first matters: a probe (a temporary test, removed;
real files, 20 rounds) moves `a.md` to `f/a.md` from the tree, saves both names, loads the real
notes folder, renames `f` to `g` from the tree and loads again. With the fix the library keeps
`g/a.md` with its text; with the mutant it drops it. Without the second, a rename of `p` while
the rename of `p/f` waits goes, and the note still ends whole as `q/g/b.md`.

Suggested fix: add the probe of the first part as a test; add a test where the tree renames a
folder that holds the name of a waiting tree move and the screen says why; add a jump in the
folder to `a_rename_of_a_folder_changes_the_paths_of_its_tabs`.

### B4B-245: a refused file operation of the tree loses the typed name

Location: `src/core/app/files_ops.rs` (`Files::key_prompt`), `src/core/app/files_apply.rs`
(`file_op`). Older: the refusal of S76-36 (C42) did this for the moves of the core; 758d3a99
extends it to the moves of the tree.

Severity: low (only the typed name is lost; no file is made and no note changes).

Requirement: FILES-16, S76-36.

Problem: `key_prompt` takes the question and gives the operation; `file_op` then refuses it with
"the move of docs/notes/f waits: try again in a moment" and does not show the question again.
Probe (a temporary test, removed; real files): the tree renames `f` to `g`; before the answer, the
question of a new file, the name `f/n` typed, `Enter`. The question is closed, no file command
goes, and the status bar shows the words. The words are clear; the user types the name again
after the move.

Suggested fix: keep the question open with its text when the operation waits, as the hold of
WRITE-26 shows its question again. Add the probe as a test.

### B4B-250: a repo whose `.git` is a file gets no step for its lock

Location: `src/setup/sync/killed.rs` (`lock_of`). Older (since e11f4342).

Severity: low (it needs a notes repo with a `.git` file, such as a submodule of the project, and
a left lock. Each interval of the sync then fails with the bare first line of git.)

Requirement: NOTESREP-16, FAIL-6.

Problem: `lock_of` needs `<repo>/.git` to be a folder. Where `.git` is a file with a `gitdir:`
line, the lock of the index is `<gitdir>/index.lock`. `with_step` then returns the failure with no
step, and `may_leave_lock`, `killed` and `clear_killed` do nothing. `first_line` keeps only the
first line of git, so the lines of git that say to remove the file are gone too. Probe (a
temporary test, removed): a linked worktree `wt` of the notes repo, with
`.git/worktrees/wt/index.lock`, gives "fatal: Unable to create '…/notes/.git/worktrees/wt/index.lock':
File exists." with no step; a repo made with `git init --separate-git-dir` gives "fatal: Unable to
create '…/sep.git/index.lock': File exists." with no step.

Suggested fix: take the path of the lock from `git rev-parse --git-path index.lock`, or from the
`gitdir:` line of the `.git` file, as `agent_env::common_dir` reads it. Add a test with a linked
worktree.

### B4B-251: no test holds the two paths of the lock

Location: `src/setup/sync/killed.rs` (`with_step`), `src/setup/sync/git_tests.rs`. New in
10d6a39c.

Severity: low.

Requirement: NOTESREP-16; AGENTS.md "Tests".

Problem: the test folders are in `/tmp`, with no link on the path, so the path of the lock as
given and with the links resolved are the same. Hand mutants, each restored: `[&real]` only and
`[&lock]` only in `with_step`; each passes the 77 tests of `setup::sync`. Probe (a temporary test,
removed): with the repo reached through a link, git names the resolved path, so the mutant with
`[&lock]` only gives no step for that repo.

Suggested fix: add a test that runs git in the notes repo through a link and checks the step, and
a test with a failure that names the path as given.

### B4B-260: a refused title move leaves a later move held for good

Location: `src/core/docs/moves.rs` (`Moves::held_after`), `src/core/app/files_apply.rs`
(`undo_move`). Older: `held_after` is from the fix of S76-34; d38b4204 did not change it.

Severity: medium (each save after the refusal waits until the exit, which names the text as not
saved, so the text of the rest of the session is lost. It needs four title moves of one note there
and back before the first answer, and a refusal of the first, for example a file `b.md` that another
program made.)

Requirement: FILES-13, WRITE-1, FAIL-2.

Problem: at the refusal of `a.md` to `b.md`, `undo_move` takes back the moves of
`held_after(b.md)`. The chain ends at the first ask whose old name is in the chain already, so it
has `b.md` to `a.md` and `a.md` to `b.md`, not the fourth move `b.md` to `a.md`. That move stays
held, and no answer ever sends it. Probe (a temporary test, removed; real files, 5 rounds): `b.md`
holds "other"; the note `a.md`; the four moves and a save of `a.md` ("1"); all answers; a save of
`a.md` ("2"); all answers; a save ("3") and the quit. In each round: the status bar says "a file
with that name exists"; the move of `b.md` to `a.md` still waits; `a.md` holds "# A" with none of
the three texts; and the exit says "zendo ended before the move of b.md to a.md ended; the text of
a.md is not saved". With three moves, or with a failure of the second move after the first is
done, all held moves go back and nothing waits.

Suggested fix: take back the held moves by their place in the order of the asks, not by their
names: each held move after the refused one goes back while it follows the move before it. Add
the probe as a test.

### B4B-261: the question that opens again hides why it waits

Location: `src/core/ui/status.rs` (`draw_bottom`, `draw_file_prompt`),
`src/core/app/files_apply.rs` (`file_op`). New in d38b4204.

Severity: low (no file changes; the user does not see why `enter` did nothing, and may press it
again until the move ends).

Requirement: FILES-16, S76-36.

Problem: `draw_bottom` draws the question in place of the status bar while a question is open,
and `draw_file_prompt` does not draw the flash. Before d38b4204 the question closed, and the
words showed. Probe (a temporary test, removed): the tree renames `f` to `g`; before the answer,
the question of a new file, `docs/notes/f/n` typed, `enter`; the screen of 160 × 30. The flash
holds "the move of /r/docs/notes/f waits: try again in a moment", but the last row is
"NEW FILE   docs/notes/f/n    enter ok   esc cancel", with no "waits". After `esc`, the words show
in the status bar. `a_question_whose_operation_waits_stays_open_with_its_name` checks
`app.status.flash()`, not the screen.

Suggested fix: show the words in the line of the question while it waits (for example after the
field, in place of the hints), and check the drawn line in the test.

### B4B-262: an open under a renamed folder is dropped with no words and no test

Location: `src/core/app/files_ops.rs` (`Files::moved_inside`). New in d38b4204.

Severity: low (no text is lost; the choice of the user is lost, and the screen keeps the earlier
document).

Requirement: DOC-12, FILES-13; AGENTS.md "Tests". No requirement states what happens to an open
whose folder is renamed before its answer.

Problem: the user opens `f/b.md` while `f/a.md` shows; the answer of the rename of `f` to `g`
comes before the answer of the open. `moved_inside` drops the open: the read of `f/b.md` gives
nothing, the screen keeps `g/a.md`, and the status bar says only "renamed to …/g". The file
`g/b.md` is there, so the open could go on under its new name. Probe (a temporary unit test,
removed): `opening` is `f/b.md` before the answer and none after it; no `Open` command for
`g/b.md` goes. `moved` does the same for a single file since DOC-12, also with no words. Hand
mutants, each restored: the drop taken out of `moved_inside`; `as_is` taken out of the paths that
follow the folder. With each, all 1,947 tests of the library pass.

Suggested fix: ask for the open again under the new name (`Effect::Open` of `g/b.md` with a new
ticket), or say in the status bar that the open stopped. Add a test for the open and one for
`as_is`.

### B4B-270: no test holds a relative `gitdir:` path

Location: `src/setup/sync/git_tests.rs` (`the_step_finds_the_lock_where_the_git_file_points`),
`src/setup/sync/killed.rs` (`lock_of`). New in 5d78a372.

Severity: low (the code is right today; no test keeps it right.)

Requirement: NOTESREP-16; AGENTS.md "Tests".

Problem: `git worktree add` and `git init --separate-git-dir` write an absolute path in the
`.git` file, so the test does not need `repo.join`. A hand mutant with
`.map(|d| PathBuf::from(d.trim()))` passes all 326 tests of `setup::`. With it, a submodule
(`gitdir: ../.git/modules/sub`) and a worktree made with `worktree.useRelativePaths` (`gitdir:
../notes/.git/worktrees/wtrel`) get no step: the relative path is read from the folder of the
process. Probe (a temporary test, removed): on the fixed code each of these gets the step with the
resolved lock.

Suggested fix: add a case to the test with a `.git` file that names the git folder by a relative
path, such as `gitdir: ../sep.git`.

### B4B-280: the words of the wait push "esc cancel" off a screen of 80 columns

Location: `src/core/ui/status.rs` (`draw_file_prompt`). New in 906f601d.

Severity: low (the typed name stays visible; the words and the way out are cut).

Requirement: FILES-16, S76-36.

Problem: the line is the label, the field, then "   <why>   esc cancel", in one `Paragraph`
with no cut of its own. Probe (a temporary test, removed): the question of B4B-261, drawn at
several widths. At 160 and 100 columns the line holds all of it (100 cuts "esc cance"). At 80
columns it is "NEW FILE   docs/notes/f/n    the move of /r/docs/notes/f waits: try again in"; at
60 columns "… the move of /r/docs/notes/f"; at 40 columns "… the move". With the relative path
of a real repository the line is about 98 columns, so 80 columns still cut it.

Suggested fix: shorter words on the line, such as "waits for docs/notes/f", with "esc cancel"
before them, or cut the words first and keep "esc cancel". Add a draw at 80 columns to the test.

### B4B-281: the reopened question still says that it waits after the move ends

Location: `src/core/app/files_msg.rs` (`Files::prompt_waits`), `src/core/app/files_ops.rs`
(`Files::key_prompt`). New in 906f601d.

Severity: low (no text is lost; the user may make a folder that the rename just took away).

Requirement: FILES-16, S76-36, FILES-13.

Problem: `prompt_why` ends only at the next key. Probe (a temporary test, removed): the tree
renames `f` to `g`; the question of a new file, `docs/notes/f/n`, `enter`; the answer of the
rename comes. The line still says "the move of /r/docs/notes/f waits: try again in a moment".
`enter` then sends `Make` of `/r/docs/notes/f/n.md`: the folder `f` comes back, and the new file
is not in `g`, where the folder that the user typed is now. Before the answer, a second `enter`
keeps the question and its words, and sends no file command; `left` shows "enter ok" again.

Suggested fix: end the words at the answer of the move that the question waits for, and take the
typed path to the new name of its folder, as the opens and the lists follow it. Add both to the
test.

### B4B-282: an open whose file the tree renames is dropped with no words

Location: `src/core/app/files_ops.rs` (`Files::moved`). Older (DOC-12); B4B-262 named it, and
the fix changed only `moved_inside`.

Severity: low (no text is lost; the choice of the user is lost).

Requirement: DOC-12, FILES-13.

Problem: `moved` calls `drop_open` when the file that opens is the one that moved. Probe (a
temporary test, removed): `f/a.md` shows; the user opens `f/b.md` (ticket 1); the answer of the
rename of `f/b.md` to `f/c.md` from the tree comes first. `opening` is none, no `OpenDocument`
goes, and the status bar says only "renamed to /r/docs/notes/f/c.md".

Suggested fix: in `moved`, call `open_moved` with the new name of the file, as `moved_inside`
does, and add a test.

### B4B-283: an open that follows a renamed folder loses its place

Location: `src/core/app/files_opening.rs` (`Files::open_moved`). New in 906f601d.

Severity: low (the document opens at its top; the user scrolls to the line).

Requirement: DOC-9, DOC-12.

Problem: `open_moved` calls `drop_open`, which sets `place` to none, and `open` does not set it
again. Probe (a temporary test, removed): the open of `f/b.md` with `when_open(Place::Line(7))`
and write mode; after the answer of the rename of `f` to `g`, `opening` is `g/b.md`, write mode
is kept, and `place` is none. The `OpenDocument` of `g/b.md` is asked with no place, so a link, a
find hit or a step that opened the file shows its top.

Suggested fix: keep the place in `open_moved` (take it before `drop_open` and set it again before
the effect goes out), and check it in the test.

### B4B-284: a late refusal of an earlier open shows false words

Location: `src/core/app/files_open.rs` (`open_refused`). New in 906f601d: before it, the open was
dropped at the rename, so the late answer found no open.

Severity: low (it needs renames there and back while the open waits, and the first read between
them; the document then opens with no fault).

Requirement: DOC-12, TICKET-1, FAIL-1.

Problem: `open_refused` checks only that the path is the path of the open, then flashes the
reason. Probe (a temporary test, removed): the open of `f/b.md` (ticket 1); the tree renames `f`
to `g`, `g` to `h` and `h` back to `f`, each answer before the answer of the open: the open goes
on as tickets 2, 3 and 4. The refusal of ticket 1 ("No such file or directory (os error 2)")
then comes: `Opened` does not take it and the open of ticket 4 still waits, but the status bar
says "b.md: No such file or directory (os error 2)".

Suggested fix: flash and record the refusal only when the open takes its ticket; add the probe as
a test.

### B4B-285: no test holds the write mode, the start time or the end of the words

Location: `src/core/app/files_apply_tests.rs`. New in 906f601d.

Severity: low.

Requirement: FILES-19, DOC-13; AGENTS.md "Tests".

Problem: hand mutants, each restored: `o.write` set to false in `open_moved`; the start time of
the open moved by five seconds; no clear of `prompt_why` in `key_prompt`. With each, all 1,978
tests of the library pass. The commit states all three.

Suggested fix: in `an_open_under_a_renamed_folder_goes_on_under_the_new_name`, start write mode
before the rename and check `writes_when_open` and `loading` after it; in
`a_question_whose_operation_waits_stays_open_with_its_name`, draw the line after a key that does
not change the text and check that "waits" is gone.

### B4B-290: the helper of the tab tests names a failed write for each difference

Location: `tests/doc_tabs.rs` (`saved_tabs`). New in d67bdb3c.

Severity: low (the tests still fail on a path bug; only the message of the failure is wrong.)

Requirement: AGENTS.md "Tests".

Problem: `saved_tabs` compares the tabs of session 0 in the model with the tabs in
`.zendo/db.json`, and its message says "the last save is not in the state file: its write failed
(FAIL-1), such as on a full disk". The driver runs each command at once, so the claim of the doc
comment holds: a difference comes only from a failed write or from no save of the last change. A
hand mutant without `keep_tabs` in `version::rename_session_docs` (restored) fails
`a_rename_in_zendo_changes_the_path_of_its_tab` at this assertion, with the status bar "renamed to
docs/z.md": no write failed, and the message points at the disk. A path bug that the model and the
file share is still caught by the comparison after the restart.

Suggested fix: name a failed write only when the status bar shows the failure of the write of the
state (`Msg::Wrote` of `Own::State` with a failure); else say that the last change was not saved.

### B4B-310: the typed name of a new file or folder becomes the name that the move took

Location: `src/core/app/file_prompt.rs` (`FilePrompt::moved`). New in 90e8fc1e.

Severity: low (no text is lost; the new file or folder is not made, or a refusal shows).

Requirement: FILES-13, FILES-16, FAIL-1.

Problem: `follow` also takes a path equal to `old` to `new`. For a new file or a new folder, a
typed path equal to the moved path names the free place that the move leaves, not the moved file.
Probes (temporary tests, removed):

- The tree renames `f` to `g`; the user makes a new folder `docs/notes/f`; `enter` waits. At the
  answer the text is `docs/notes/g`, and `enter` sends `MakeFolder` of `/r/docs/notes/g`.
- The tree renames `a.md` to `b.md`; the user makes a new file `docs/notes/a.md`; `enter` waits.
  At the answer the text is `docs/notes/b.md`, and `enter` sends `Make` of `b.md`, which the
  runtime refuses with `Refusal::Exists`.
- The rename question of `f/a.md` opens with the name `a.md` while the rename of `a.md` to `b.md`
  waits. At the answer the question is about `b.md` with the name `a.md`, and `enter` with no edit
  sends the move of `b.md` back to `a.md`.

Suggested fix: for the field of a new file or folder, follow only when `old` is a folder above
the typed path (`rest` not empty). For a rename, take the filled name to the new name while the
user has not changed it, or close the question. Add the three cases to the tests.

### B4B-311: the follow moves the cursor of the typed path to its end

Location: `src/core/app/file_prompt.rs` (`FilePrompt::moved`), `src/text/field.rs`
(`Field::set`). New in 90e8fc1e.

Severity: low (the user sees the cursor jump and types again).

Requirement: TEXT-1, FILES-16.

Problem: `moved` calls `Field::set`, which makes a new editor with the cursor at the end, no
selection and no undo. Probe (a temporary test, removed): the question of `docs/notes/f/n` waits
for the rename of `f` to `g`; two `left` keys put the cursor at column 12, after `f`. At the
answer the text is `docs/notes/g/n` with the cursor at column 14; `x` then gives
`docs/notes/g/nx`. The user typed in the middle of the path, and the key lands at its end.

Suggested fix: keep the cursor at the same place relative to the end of the moved part (column
plus the change of length when the cursor is after the moved part, else the same column), and add
a check of the cursor to `a_question_that_waits_follows_the_rename_that_it_waits_for`.

### B4B-312: the open that follows a renamed file loses the note of a spec task

Location: `src/core/app/files_msg.rs` (`Files::done`), `src/core/app/files_opening.rs`
(`Files::open`). New in 90e8fc1e.

Severity: low (it needs a rename of the note of a spec task from the tree while its open waits).

Requirement: SPEC-11, DOC-12.

Problem: `done` calls `open_moved` before `moved`. `open_moved` calls `open` with the new name,
and `open` keeps `as_is` only when it is the new name, so the `as_is` of the old name goes. `moved`
then finds no `as_is` of the old name to follow. Probe (a temporary test, removed): `f/a.md`
shows; `KeepAsIs(f/b.md)`, then the open of `f/b.md` waits. After the answer of the rename of
`f/b.md` to `f/c.md`, `opening` is `f/c.md`, and `as_is` is false for both names; a later rename
of `f` to `g` leaves it false. In an agent session with a checkout of its own, the pane then shows
the file of that checkout, not the note where the user wrote it. The folder case keeps `as_is`:
`moved_inside` follows it before `open_moved`.

Suggested fix: in `done`, call `moved` (with its follow of `as_is`) before `open_moved`, and keep
`moved` from dropping the open that `open_moved` then takes; or take `as_is` along in
`open_moved`, as `place`. Add the single-file case to `the_note_of_a_spec_task_follows_a_renamed_folder`.

### B4B-313: three parts of the fix of the question have no test

Location: `src/core/app/files_apply_tests.rs`. New in 90e8fc1e.

Severity: low.

Requirement: FILES-16, FILES-13; AGENTS.md "Tests".

Problem: hand mutants, each restored, with all tests of the library passing:

- `draw_file_prompt` with the words before "esc cancel" again. With the short words the line
  fits 80 columns, so the test at 80 columns holds the short words, not the order. At 60 columns
  this mutant cuts "esc cancel"; the fix cuts only the words ("esc cancel   waits for docs/").
- `FilePrompt::moved` without the follow of the file of a delete, rename or move question.
- `FilePrompt::moved` without the end `/` of the typed path.

Suggested fix: draw the line at 60 columns and check "esc cancel"; add a move question whose file
and folder follow a rename of a parent folder (`docs/notes` to `docs/n2` gives `docs/n2/f/a.md`
and `docs/n2/f`), and a typed path with an end `/`.

### B4B-320: the cursor of the follow goes there by one key for each char

Location: `src/core/app/file_prompt.rs` (`set_at`), `src/text/field.rs`. New in e2bab4d4.

Severity: low (the result is right; the code is longer and less clear than it needs to be).

Requirement: AGENTS.md "Code".

Problem: `set_at` calls `Field::set`, then `Field::key(Some("home"), …)` once and
`Field::key(Some("right"), …)` once for each char before the place of the cursor.

- The keymap is not read. `Field::key` gives the name of the action to `Field::action`, and
  `Editor::line_move` knows `home` and `right` by name. A user who binds other keys to `home` and
  `right` in `[textbox]` gets the same result. The doc comment says that "the moves `home` and
  `right` of `[textbox]`" do it, which tells a reader that the keymap is used.
- `Key::parse("home")` and the `KeyEvent` that it gives are used only by `Field::plain`, when
  `line_move` does not know the action. That never happens for these two names; if it did, each
  `right` would move the cursor home. If `Key::parse` failed, the cursor would stay at the end
  with no sign.
- Each step runs `Editor::commit`, which builds the text again: O(n²) chars for a path of n
  chars. For a path this is small, but it has no reason.

Suggested fix: add `Field::set_at(text, at)` (or `Field::set_cursor(at)`) to `src/text/field.rs`,
which puts the cursor at the char `at`, at most the length of the text, with no selection; test it
in `src/text/field_tests.rs`, use it in `follow_text` and for the name of a rename question
(B4B-321), and remove `Key::parse` and the key event from `file_prompt.rs`.

### B4B-321: the name of a rename question gets the cursor at its end when it follows

Location: `src/core/app/file_prompt.rs` (`FilePrompt::moved`). New in e2bab4d4.

Severity: low (the user sees the cursor move and moves it back).

Requirement: TEXT-1, FILES-16.

Problem: the name of a rename question that the user has not changed follows the rename of its
file with `Field::set`, which puts the cursor at the end. Probe (a temporary test, removed): the
rename question of `docs/notes/f/a.md`, with the cursor moved to column 0 by four `left` keys,
then the rename of the file to `docs/notes/f/bb.md`. The name is `bb.md`, and the cursor is at
column 5. The fix of B4B-311 keeps the cursor of a typed path, but not of this name.

Suggested fix: keep the column of the cursor, at most the length of the new name, with the
setter of B4B-320. Add the case to `the_file_of_a_question_follows_a_move`.

### B4B-322: the follow of a typed path drops the undo of the field

Location: `src/core/app/file_prompt.rs` (`set_at`), `src/text/field.rs` (`Field::set`). Older
(90e8fc1e); named in the row of B4B-311, not in its suggested fix, and e2bab4d4 does not change
it.

Severity: low (the text of the field is short; no note is changed).

Requirement: UNDO-1.

Problem: `Field::set` makes a new editor, with an empty loglet. Probe (a temporary test,
removed): the question of a new file with `docs/notes/f/n` typed, then the rename of `f` to `g`.
The field is `docs/notes/g/n`, and `undo` gives `Typed::Moved` with the text unchanged. A field
with `abc` typed and no follow gives `Typed::Changed` and an empty text on `undo`.

Suggested fix: change the text in the editor of the field as one change of its loglet (select the
text, type the new text, commit), so that `undo` first takes back the follow and then the typing;
or state in FILES-16 or in UNDO that a follow starts a new loglet, with the approval of the user.

### B4B-323: four parts of the follow have no test

Location: `src/core/app/files_apply_tests.rs`. New in e2bab4d4.

Severity: low.

Requirement: FILES-13, FILES-16, TEXT-1; AGENTS.md "Tests".

Problem: hand mutants of `src/core/app/file_prompt.rs`, all four at once and then restored. All
2,045 tests of the library and of `tests/ui_flows.rs` pass:

- the check that the name of a rename question is the name of its file taken out: a name that the
  user changed is overwritten by the new name;
- the check `rel == old` taken out: on the rename of `docs/notes` to `docs/n2`, the rename question
  of `docs/notes/f/a.md` gets the name `n2`;
- `whole` false for the folder field of a move question: the folder `docs/notes/h` stays after the
  rename of `h` to `k`, and `enter` moves the file to the old name `h`, where no folder is now;
- the cursor inside the moved part set to column 0.

The new tests have a cursor only after the moved part, a rename question only of the moved file
with its name unchanged, and a move question only with a folder below the moved one.

Suggested fix: add these four cases to `the_file_of_a_question_follows_a_move` and to
`the_cursor_keeps_its_place_in_the_typed_path` (for the cursor: `docs/notes/folder/n` with the
cursor after `docs/notes/fold`, and the rename of `folder` to `f`, gives column 12).

### B4B-330: the typing after a follow joins the follow in one undo step

Location: `src/text/field.rs` (`Field::replace_at`). New in 0ea60a98.

Severity: low (the field is short; no note is changed).

Requirement: UNDO-1, UNDO-7.

Problem: `replace_at` moves the cursor to the other end of the text and commits, so that
`Editor::commit` sees a move and ends the typing group (`open = false`). That rule of `commit`
holds only when the text is unchanged; a commit with a changed text checks `open` and the places
of the two operations, not the cursor. After the follow, `open` is true when the follow adds or
deletes one char, and the cursor `at` can be right after that char. Probes (temporary tests in
`src/text/field_tests.rs`, removed):

- `docs/f/n` typed, the cursor after `docs/f`, then `replace_at("docs/ff/n", 7)` (the rename of
  `f` to `ff`) and `x`: the text is `docs/ffx/n`, and one `undo` gives `docs/f/n`. The `x` and
  the follow are one step.
- `docs/ff/n` typed, the cursor after `docs/ff`, then `replace_at("docs/f/n", 6)` and
  `backspace`: the text is `docs//n`, and one `undo` gives `docs/ff/n`.

The follow is not a typed word, so UNDO-7 does not group it with a key of the user. The doc of
`replace_at` and the message of the commit say that the follow is one change of its own. The
trick also hides the intent: a reader must know a side rule of `commit` to see why the cursor
goes to the other end.

Suggested fix: add to `History` a method that ends the open group (`open = false`), such as
`Editor::end_group`, and call it in `replace_at` before and after the new text, in place of the
move of the cursor. Add the case of a one-char follow and a key after it to
`a_replaced_text_never_joins_the_typing_before_it`, or to a new test.

### B4B-331: a tab of a followed name becomes four spaces

Location: `src/text/field.rs` (`Field::replace_at`). New in 0ea60a98.

Severity: low (a name with a tab is rare).

Requirement: FILES-16, TEXT-1.

Problem: `replace_at` selects the text and calls `Editor::type_str`, which goes through
`insert_str`: each `\t` becomes four spaces. `Field::set`, used before, keeps the text as it is.
Probe (a temporary test, removed): `Field::new("a\tb").replace_at("x\ty", 1)` gives `x    y`.
The name of a rename question follows the new name of its file from the tree; a name with a tab
becomes a name with spaces, and `enter` then renames the file to that other name. The same holds
for a moved folder with a tab in a typed path.

Suggested fix: put the new text in with `Editor::set_text`, which keeps the loglet and the text as
it is, then commit; the group ends with the method of B4B-330. Add a name with a tab to
`a_replaced_text_is_one_undo_step_with_its_cursor`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| B4B-1 | fa126108: `atomic::hold` takes the shared lock of the writer; `sync::stage::commit_in` lists the changes with `git status --porcelain -z`, holds each changed note, and adds and commits only those paths with `--literal-pathspecs` | a critic with a new context that did not write the fix | rejected | The half of the empty note is fixed: in two runs of 25 s of a probe (a thread writes a 1 MB note in place without a pause, `commit_in` in a loop), 139 commits all hold a whole note, and both new tests of `git_tests.rs` fail with the old `commit` in place of `commit_in`. The half of the stale `.git/index.lock` is not fixed, and the doc comment of `commit_in` says that no git dies with `index.lock` left behind. In the same probe, `git commit` died by `SIGBUS` in 7 of 76 runs and in 11 of 86 runs, each time with `.git/index.lock` left; `git status` died by `SIGBUS` 5 times (no lock left, but a failure shows). Cause: `git commit -- <paths>` refreshes the whole index, so it reads with `mmap` each tracked note whose stat changed, also a note that is not held, while a write truncates it. The first failure says "git commit ended with signal: 7 (SIGBUS) (core dumped)", with no fix (FAIL-6); each later interval fails on the lock (NOTESREP-16), and the failure stays until the user deletes the lock, against the failure default. The plan moved the removal of the lock to a question; the finding asked for it. New in this review: B4B-10, B4B-11, B4B-12. Checked with no defect: names with a space, `*`, `[`, a newline or bytes that are not UTF-8 (`-z`, `--literal-pathspecs`, `OsStr`); a leading `-` (after `--`); backups `name~~` stay out, `name~` goes in; no deadlock (all locks are tries with a bound); the lock files of `hold` stay, one for each path that ever changed. |
| B4B-10 | - | - | - | New in the fix review of fa126108. |
| B4B-11 | - | - | - | New in the fix review of fa126108. |
| B4B-12 | - | - | - | New in the fix review of fa126108. |
| B4B-2 | 00f4c4ed: `way_out` runs the save step of the quit (`input::quit`) and gives its commands to the executor before `end`; a panic does no step of the model | a critic with a new context that did not write the fix | rejected | The text that waits is written: the new test passes, and fails with the two added lines removed. The choice for a panic is sound: no requirement asks for a save after a panic (WRITE-7 starts "When the user exits"; FAIL-1 is about a failed dependency; FAIL-8 asks only for the terminal), and a model step on a model that a panic left half changed could write a broken text over user data, which FAIL-1 forbids. A panic of the loop still writes the commands asked before it, in the drop of the executor (`finish`, `EXIT_LIMIT`), after the hook gave the terminal back; that is as before. `way_out` does not write after the terminal is restored: `Restore` drops in `main.rs` after `run` returns. Rejected for two defects that the fix adds: each way out with text now reports a false give-up and skips the last sync (B4B-20), and a way out after a quit saves a second time (B4B-21). |
| B4B-3 | 00f4c4ed: `Executor::finish` gives the lane the rest of the one limit; `Services::finish` passes the end to `Telemetry::finish_until` | a critic with a new context that did not write the fix | accepted | `the_whole_exit_keeps_one_limit` passes; with `telemetry.finish()` back in `Services::finish` it fails ("the exit took 1.000142442s"). The terminals, the telemetry, the lane and the writer all end by `end`. |
| B4B-4 | ace6a072 (the same defect as B4D-1) | a critic with a new context that did not write the fix | accepted | The same defect as B4D-1, fixed in ace6a072 and accepted there. 00f4c4ed does not change it. |
| B4B-5 | 00f4c4ed: test `the_end_kills_no_reaped_pid` in `src/session/mod_tests.rs` | a critic with a new context that did not write the fix | accepted | The hand mutant of the finding (`self.pid().filter(\|_\| !self.ended())` to `self.pid()` in `src/session/stops.rs:56`) fails the new test and passes `the_end_kills_no_group_of_a_reaped_program`. |
| B4B-6 | 00f4c4ed: `Executor::term_news` removed | a critic with a new context that did not write the fix | accepted | The method is gone, the build and the whole suite pass, and the driver still asks `Services::term_news`. |
| B4B-20 | - | - | - | New in the fix review of 00f4c4ed. |
| B4B-21 | - | - | - | New in the fix review of 00f4c4ed. |
| B4B-1 | 77df779d: git works only in a private work tree `.git/zendo/stage` that shares the index; `mirror` copies each changed note into it under the shared lock of the writer for the read only; the pull runs in the stage, and `land` writes the pulled notes in place under the lock of the writer; a note changed on both sides stops the sync, a held note waits (`.git/zendo/waiting`, `.git/zendo/base`) | a critic with a new context that did not write the fix | rejected | The race of the finding is fixed. `the_sync_never_meets_a_write_in_place_of_a_large_note` run for 25 s twice (93 runs and 49 commits, 168 runs and 70 commits): no run failed, each commit holds a whole 1 MB text, and no `.git/index.lock` stays. The four new tests of `git_tests.rs` fail on the code of 30c2747b (fa126108): the loop test, `a_slow_hook_of_the_commit_does_not_stop_a_save` ("a second zendo holds its lock"), `a_new_note_that_goes_away_during_the_sync_does_not_fail_it`, and `many_long_names_do_not_stop_the_sync` ("Argument list too long"). Checked with no defect: a commit and a pull by the user with no later edit; a folder deleted here reaches the other clone; `git status` is clean after a sync; a note deleted on the other machine goes. Rejected for defects that the fix adds: a move of `HEAD` with no pull (a reset of the user, a rebase of the stage left halfway) writes older text over the notes (B4B-30, high); a commit of the user and a later save give a false conflict (B4B-31); while a note waits, `git status` shows a false change, and a commit of the user drops the remote edit (B4B-32). A note that a crash left half written is still committed (B4B-33). A git that the time limit of `run` kills can still leave `.git/index.lock`; that stays a question of the plan. |
| B4B-10 | 77df779d: `mirror` holds the shared lock of a note only while it reads the note; git adds and commits the stage with no lock held | a critic with a new context that did not write the fix | accepted | `a_slow_hook_of_the_commit_does_not_stop_a_save` passes, and fails on the code of 30c2747b with "a second zendo holds its lock". `land` holds the lock of the writer only for the write of one note. |
| B4B-11 | 77df779d: `mirror` takes a note that went away as gone (`NotFound` in `copy`, a second `prune`), and git adds the folder with `add -A` | a critic with a new context that did not write the fix | accepted | `a_new_note_that_goes_away_during_the_sync_does_not_fail_it` passes, and fails on the code of 30c2747b. |
| B4B-12 | 77df779d: git adds one folder of the stage, and `land` gives the blob ids to `git cat-file --batch` on its standard input | a critic with a new context that did not write the fix | accepted | `many_long_names_do_not_stop_the_sync` (2,400 names of about 900 bytes) passes, and fails on the code of 30c2747b with "Argument list too long". |
| B4B-30 | - | - | - | New in the fix review of 77df779d. |
| B4B-31 | - | - | - | New in the fix review of 77df779d. |
| B4B-32 | - | - | - | New in the fix review of 77df779d. |
| B4B-33 | - | - | - | New in the fix review of 77df779d. |
| B4B-20 | d1d4d310: `way_out` takes the receiver of the results; after `Executor::finish` it gives each waiting message to `update`, drops the commands, and then works out what it gave up | a critic with a new context that did not write the fix | rejected | The false give-up is gone: `a_way_out_with_no_exit_writes_the_text_that_waits` passes with `given == None`, and fails with the drain taken out (`.take(0)`). The drain stays in the one limit: `finish(EXIT_LIMIT)` waits, and the drain only takes what is there (`try_recv`); with a write that never ends, `a_way_out_with_no_exit_names_what_it_gave_up` names it and the drop does not wait. No write comes after the terminal is restored: the commands of the drained steps are dropped, and `Restore` drops in `main.rs` after `run`. Rejected for two defects that the drain adds: a failed write of a way out is not named, and the text is lost with no word (B4B-40); a held move is released in the drain, dropped, and counted as done (B4B-41). |
| B4B-21 | d1d4d310: `way_out` runs the save step only when `app.quit` is false | a critic with a new context that did not write the fix | accepted | `a_way_out_after_the_quit_saves_no_second_time` passes, and fails with the guard set to `true` (two writes). Only `conflict::quit` sets `app.quit`, after it gave its saves to the executor, so a way out after a quit never writes twice. A failed write at the exit clears `app.quit`; a later way out then saves as a new quit, as a second quit does. |
| B4B-2 | d1d4d310 (with B4B-20 and B4B-21) | a critic with a new context that did not write the fix | rejected | The text that waits is written once, and the test fails with the save step taken out (`if false`). The panic path is not changed (`terminal_panic.rs` and `Executor::drop` are not in the commit), and no save after a panic stays sound. B4B-21 is accepted, but B4B-20 is rejected: a failed write of the way out is lost with no word (B4B-40), so the way out still does not end with a true account of its writes. |
| B4B-40 | - | - | - | New in the fix review of d1d4d310. |
| B4B-41 | - | - | - | New in the fix review of d1d4d310. |
| B4B-1 | 9eed8204: no base and no waiting list; the pull fetches, compares both sides from their common commit, lands the changes of the remote in the notes under the lock of the writer, and rebases the stage only when every note has landed; the sync stops while a rebase, a merge, a cherry-pick or a revert is in progress or `HEAD` is detached; a `pulling` mark ends a pull that a kill stopped; a held note gives `State::Behind`; `mirror` skips a note whose backup waits | a critic with a new context that did not write the fix | rejected | The race of the finding stays fixed: `the_sync_never_meets_a_write_in_place_of_a_large_note` passes, and a probe of 25 s, run twice (a 1 MB note written in place every 10 ms on `a`, and in each round a push of `b`, a commit and a pull of `a`; 35 and 36 rounds, 21 and 23 commits of the note), had no failed run, no `.git/index.lock`, and a whole text in each commit and in the note. Checked with no defect: an edit of a landed note between `land` and the rebase (a `post-checkout` hook) stays and is pushed; a delete on either side against an edit on the other is a conflict and keeps the note; a force-push of the remote keeps the text of this machine and lands the other; two workers with one sync lock on one repo. Rejected for new defects: notes that landed while the branch waits give a false conflict (B4B-50, new in 9eed8204); a link that became a file lands as a link, or the note goes (B4B-51, since 77df779d); a reset of the user stops the pull for good (B4B-52, since 77df779d); a stale `pulling` mark aborts a rebase of the user (B4B-53). |
| B4B-30 | 9eed8204: only the commits of the remote land; `Stage::ready` stops on an open rebase, merge, cherry-pick or revert and on a detached `HEAD`, and ends a rebase of the sync that has the `pulling` mark | a critic with a new context that did not write the fix | accepted | `a_reset_of_the_user_lands_nothing`, `a_rebase_of_the_user_halfway_stops_the_commit` and `a_pull_of_the_sync_stopped_halfway_ends_at_the_next_interval` pass, and each fails on the sync code of 77df779d (with the mark written by hand). The pull computes what lands from the common commit of `HEAD` and the fetched commit, so a move of `HEAD` by the user lands nothing. Two related defects are new findings: B4B-52 and B4B-53. |
| B4B-31 | 9eed8204 (with B4B-30) | a critic with a new context that did not write the fix | accepted | `a_commit_of_the_user_and_a_save_are_no_conflict` passes, and fails on the sync code of 77df779d. |
| B4B-32 | 9eed8204: the branch and the index move only after every note has landed; a held note gives `State::Behind` | a critic with a new context that did not write the fix | rejected | The loss of the finding is fixed: `a_note_that_a_write_holds_lands_at_the_next_interval` passes, and fails on the sync code of 77df779d; the held note is not in `git status`, and a commit with `-a` keeps the remote edit. The change that nobody made stays for the other notes of the same pull: they land, and `git status` shows them as changes of this machine (` D a/~/gone.md`, `?? b/`) until a later interval moves the branch. A further edit of such a note on the other machine then stops the sync with a false conflict (B4B-50). |
| B4B-33 | 9eed8204: `mirror::copy` keeps the copy of the stage while the backup of the note waits; `land` fails with the name of a waiting backup | a critic with a new context that did not write the fix | accepted | `a_note_whose_backup_waits_keeps_its_copy`, `the_sync_commits_no_backup_of_zendo` and `a_pulled_note_whose_backup_waits_stops_with_its_name` pass, and each fails on the sync code of 77df779d. The check of the backup runs under the shared lock, after `hold`, so a write that runs is not taken as a crash. |
| B4B-50 | - | - | - | New in the fix review of 9eed8204. |
| B4B-51 | - | - | - | New in the fix review of 9eed8204. |
| B4B-52 | - | - | - | New in the fix review of 9eed8204. |
| B4B-53 | - | - | - | New in the fix review of 9eed8204. |
| B4B-40 | 9b778114: after the drain, `way_out_words` names each path of `writes().unsaved()`: "the write of X failed: its text is not saved", alone or after what the exit gave up | a critic with a new context that did not write the fix | accepted | `a_way_out_names_a_write_that_failed` passes, and fails with `given_up` in place of `way_out_words`. The names are sorted and joined, and the message goes to the flash and to `given_up`, which `main.rs` prints after the terminal is restored. The normal exit is not changed: `end` and `ended` read the moves at the same point as before, now in `moves_of`, and `given_up` gives the same words. |
| B4B-41 | 9b778114: `way_out` reads the moves that wait before the drain, and the drain gives the model only the answers of writes | a critic with a new context that did not write the fix | rejected | `a_way_out_names_a_held_move_that_it_did_not_do` passes on real files, and fails with both parts taken out. Each part alone fixes the defect: with the moves read after the drain, or with no filter, the test passes. The filter adds B4B-60: a new note on a taken name gets a false give-up, and a write that a waiting backup stopped is named as a write that did not end. |
| B4B-20 | 9b778114 (with B4B-40 and B4B-41) | a critic with a new context that did not write the fix | rejected | B4B-40 is fixed. The drain stays in the one limit (`try_recv` after `finish(EXIT_LIMIT)`), and the commands of its steps are dropped, so no write runs after the terminal is restored. The false give-up of B4B-20 comes back for a new note whose name a file holds: the filter drops `NotePlaced`, the write that ended is named, and the last sync does not run (B4B-60). |
| B4B-2 | 9b778114 (with B4B-20, B4B-40 and B4B-41) | a critic with a new context that did not write the fix | rejected | The text that waits is written once: `a_way_out_with_no_exit_writes_the_text_that_waits` and `a_way_out_after_the_quit_saves_no_second_time` pass. It is accepted when B4B-20 is, and B4B-20 is rejected for B4B-60. |
| B4B-60 | - | - | - | New in the fix review of 9b778114. |
| B4B-60 | 24b7bedc: the drain gives each answer to the model, with no filter; `way_out_words` also names the path of `text_in_no_file` as not saved | a critic with a new context that did not write the fix | rejected | `a_way_out_follows_a_new_note_to_its_free_name` passes, and fails with `NotePlaced` dropped from the drain. `a_way_out_names_a_write_that_a_backup_stopped` passes, and fails with `Backup` dropped and with the `text_in_no_file` part taken out. Rejected: with two writes that waiting backups stop, only the first text is named, and the second is lost with no word (B4B-81). |
| B4B-41 | 24b7bedc: the filter is gone; the guard is that `way_out` reads the waiting moves before the drain | a critic with a new context that did not write the fix | rejected | `a_way_out_names_a_held_move_that_it_did_not_do` now fails with only the moves read after the drain. Probes on real files: three chained moves name both held moves, and the note stays in `b.md`; two chained renames of a folder name the held one; a move and a save of the moved note write `b.md` with no message. The drain releases a held move only after the moves are read, and no other command is held for a move. Rejected: when a command did not end, the moves read before the drain include a move that ended, and the message names it as not ended (B4B-80). |
| B4B-20 | 24b7bedc (with B4B-41 and B4B-60) | a critic with a new context that did not write the fix | rejected | The false give-up for a new note on a taken name is gone. The drain stays in the one limit: `try_recv` after `finish(EXIT_LIMIT)`; a way out with a write that never ends takes 2.004 s. The commands of the drained steps are dropped, so no write comes after the terminal is restored. Rejected because B4B-41 (B4B-80) and B4B-60 (B4B-81) are rejected. |
| B4B-2 | 24b7bedc (with B4B-20, B4B-41 and B4B-60) | a critic with a new context that did not write the fix | rejected | The text that waits is written once. The panic path is not changed: the commit changes only `exit.rs` and `exit_tests.rs`, and a panic does no save. It is accepted when B4B-20 is, and B4B-20 is rejected. |
| B4B-80 | - | - | - | New in the fix review of 24b7bedc. |
| B4B-81 | - | - | - | New in the fix review of 24b7bedc. |
| B4B-82 | - | - | - | New in the fix review of 24b7bedc. |
| B4B-1 | 01a9dc12: `land` checks every note of the pull under the lock of the writer and writes none when one is held, changed or failed; a mark with the fetched commit comes before the first write, and each interval ends that pull first and commits nothing meanwhile; the branch moves by a fast-forward or a merge commit built in a temporary index (`read-tree -m -u`, `update-ref`), with no rebase; files and links land by their git mode; `follow` runs `git clean` in the stage | a critic with a new context that did not write the fix | rejected | The race of the finding stays fixed: `the_sync_never_meets_a_write_in_place_of_a_large_note` passes, and a probe of 25 s, run twice (a 1 MB note written in place every 10 ms on `a`; in each round `b` pushes a note, `a` commits and pulls, so each round makes a merge commit; 33 rounds, 18 commits of the note each time), had no failed run, no `.git/index.lock`, a whole text in each commit and in the note, every note of `b` landed, and a clean `git status`. The five new or changed tests of `land_tests.rs` fail on the sync code of 9eed8204. Checked with no defect: a merge with commits on both sides keeps both, and `git status` of the notes and of the stage is clean, and `b` then fast-forwards; a stop (a `git` on the `PATH` of the test that fails one step) after the landing and before the merge (`update-index --index-info`), at `commit-tree`, at `read-tree -m`, and at `update-ref`, for a merge and a fast-forward: the next `step` is `Synced`, and no commit of this machine takes a landed note; a note edited between the check and the write (a pause between the two passes) keeps its text, and the sync stops with a conflict on that note only, then syncs when it gets the text of the other machine; `git commit -a` of the user while the mark waits loses no edit of the remote; `git clean` leaves untracked notes and folders of the notes repo; two workers with one sync lock on one repo for 12 s; the reset, the half rebase, the commit and save, the held note and the backup of the earlier reviews (their tests pass). The exit sync is not changed (`syncer.rs`); each git step of the pull has its time limit. Rejected for a new defect: the merge commit drops a backup or a repository inside that the user committed by hand (B4B-70, new in 01a9dc12). Older defects found: B4B-71, B4B-72, B4B-73. |
| B4B-32 | 01a9dc12: no note lands while one is held; a stopped pull ends first at the next interval | a critic with a new context that did not write the fix | accepted | `a_note_that_a_write_holds_lands_at_the_next_interval` passes and fails on the sync code of 9eed8204: no note of the pull lands, and `git status` is empty. After a stop between the landing and the move of the branch, `git status` shows the landed notes until the next interval; a probe with `git add -A` and `git commit` of the user in that state, and a second edit of the remote, ends `Synced` with the edit of the remote in the notes and on the remote. |
| B4B-50 | 01a9dc12: all notes or none; the mark names the fetched commit; nothing commits while it waits | a critic with a new context that did not write the fix | accepted | `a_pull_that_a_kill_stopped_ends_at_the_next_interval` passes and fails on the sync code of 9eed8204. The six stop probes of the B4B-1 row end with no commit of this machine that holds a landed note. A local edit of a landed note while the mark waits still gives a conflict; that is older (B4B-71). |
| B4B-51 | 01a9dc12: `settle` compares and writes by git mode; a link that becomes a file goes in with `atomic::replace`, a file that becomes a link with a new link renamed over it | a critic with a new context that did not write the fix | accepted | `a_link_and_a_note_that_change_their_kind_land_as_they_are_now` passes (a link that became a note of 9,000 bytes, and a note that became a link) and fails on the sync code of 9eed8204. Both writes put the new entry beside the note and rename it, so a failure leaves the old note. |
| B4B-52 | 01a9dc12: `follow` runs `git clean -f -d -q` in the stage | a critic with a new context that did not write the fix | accepted | `a_reset_of_the_user_over_a_pull_does_not_stop_the_pulls` passes and fails on the sync code of 9eed8204 ("untracked working tree files would be overwritten"). The same probe with a global ignore of `*~` and the notes in `b/~` passes. A probe shows that `git clean` works only in the stage: untracked notes and folders of the notes repo stay. |
| B4B-53 | 01a9dc12: the sync starts no rebase and aborts none; a mark names a commit, and a mark with none is ignored | a critic with a new context that did not write the fix | accepted | `a_mark_of_the_sync_leaves_a_rebase_of_the_user` passes and fails on the sync code of 9eed8204. No code of the sync runs `rebase` now. |
| B4B-70 | - | - | - | New in the fix review of 01a9dc12. |
| B4B-71 | - | - | - | New in the fix review of 01a9dc12. |
| B4B-72 | - | - | - | New in the fix review of 01a9dc12. |
| B4B-73 | - | - | - | New in the fix review of 01a9dc12. |
| B4B-80 | d02ee04c: `way_out` reads only the held moves before the drain, and adds after it the sent moves that still wait when a command did not end | a critic with a new context that did not write the fix | accepted | `a_way_out_names_no_move_that_ended` passes, and fails with `moves_of(app, change)` before the drain. A probe with a sent move that never ends names it. The second half of the fix has no test (B4B-96). A move that went back in the drain is still named as not ended (B4B-95, older). |
| B4B-81 | d02ee04c: `Docs::texts_in_no_file` lists each held path whose text no file holds; `way_out_words` names them as texts that wait for the choice of a version | a critic with a new context that did not write the fix | accepted | `a_way_out_names_each_text_that_a_backup_stopped` passes, and fails with `.take(1)` in `texts_in_no_file` and with the old words "failed". The quit still names only the first text (B4B-94, older). |
| B4B-82 | d02ee04c: a save under the name of a held move waits in `Moves` and goes out as a command right after that move | a critic with a new context that did not write the fix | rejected | Both new tests pass. `a_save_under_the_name_of_a_held_move_waits_for_the_move` fails with the hold taken out, with the writes before the moves, and with the writes as `Out::Write` of the root; the test of the way out fails only with the hold taken out. Probes on real files with one whole note at the end: three chained moves with a save of the last and of the middle name; two moves with saves between, during and after; a save of the source name of a held move. The lane keeps the order: it does the move before it gives the write to the writer. Rejected: a refused first move leaves the held write in `Moves` forever, and its text is lost (B4B-90, new); a held write that the exit gives up is named as kept in a backup (B4B-91, new); a chained rename of a folder still makes two files (B4B-92, older); a refused held move puts the text against another file (B4B-93, older). |
| B4B-60 | d02ee04c (with B4B-81) | a critic with a new context that did not write the fix | accepted | Its open part was B4B-81, which is accepted. |
| B4B-41 | d02ee04c (with B4B-80) | a critic with a new context that did not write the fix | accepted | Its open part was B4B-80, which is accepted. |
| B4B-20 | d02ee04c (with B4B-41 and B4B-60) | a critic with a new context that did not write the fix | accepted | B4B-41 and B4B-60 are accepted. The drain stays in the one limit, and its commands are dropped. |
| B4B-2 | d02ee04c (with B4B-20) | a critic with a new context that did not write the fix | accepted | B4B-20 is accepted. The text that waits is written once, and the panic path is as before. The loss of a held write in a way out is B4B-90 and B4B-91. |
| B4B-90 | - | - | - | New in the fix review of d02ee04c. |
| B4B-91 | - | - | - | New in the fix review of d02ee04c. |
| B4B-92 | - | - | - | New in the fix review of d02ee04c. |
| B4B-93 | - | - | - | New in the fix review of d02ee04c. |
| B4B-94 | - | - | - | New in the fix review of d02ee04c. |
| B4B-95 | - | - | - | New in the fix review of d02ee04c. |
| B4B-96 | - | - | - | New in the fix review of d02ee04c. |
| B4B-1 | f733060a: the merge applies every change of this side (`diff_all`); the mark lists the notes that the pull wrote, and an edit of one after a stop is a change of this machine; the conflict message names a `git show` step; the git of the stage runs with `-c core.excludesFile=/dev/null`; a recent copy in the stage gets a time one day ahead; a conflict stops only the pull and the push | a critic with a new context that did not write the fix | rejected | The race of the finding stays fixed: `the_sync_never_meets_a_write_in_place_of_a_large_note` passes, and a probe of 25 s, run twice (a 1 MB note written in place every 10 ms on `a`; in each round `b` pushes a note, and `a` commits and pulls; 29 and 31 rounds, 25 and 35 merge commits, 14 and 18 commits of the note), had no failed run, no failed write, no `.git/index.lock`, a whole text in each commit and in the note, every note of `b` landed, and a clean `git status`. A stop (a `git` on the `PATH` of the test that fails one step once) at `read-tree` of the merge index, `update-index --index-info`, `write-tree`, `commit-tree`, `read-tree -m -u`, `symbolic-ref` and `update-ref` of a merge, and at the last three of a fast-forward, then an edit of a landed note: the next `step` is `Synced`, the remote has the edit and every note of `b`, `git status` is clean, no mark stays, and no commit of this machine takes `b/new/y.md`. The time of the stage copies: `git status` of the user in the notes is clean; a copy is written twice (with the time one day ahead, then with the time of the note at the next interval) and then not again; a note with a time in the future is copied at each interval until that time passes, as with the time 0 before (older, a cost only). The 50 tests of `setup::sync` pass. Rejected for a defect that the fix adds: after a kill during the writes of a pull, an edit of a note that was not written yet replaces the text of the other machine with no conflict (B4B-100, medium). Also new: B4B-101, B4B-102, B4B-103. Older: B4B-104. |
| B4B-70 | f733060a: `merge` applies `diff_all` of this branch, with no `kept` filter | a critic with a new context that did not write the fix | accepted | `a_merge_keeps_the_entries_that_the_user_committed` passes and fails on the sync code of 01a9dc12; it holds both probes of the finding (a backup `name~~` and a repository inside, committed by hand). The race probe made 60 merge commits and lost no note. |
| B4B-71 | f733060a: the mark lists the notes that the pull wrote; `settle` takes a changed note of the list as `Done`; the conflict message names `git -C <repo> show <commit>:<path>` | a critic with a new context that did not write the fix | rejected | `an_edit_of_a_landed_note_is_a_change_on_top_of_the_pull` passes and fails on the sync code of 01a9dc12. The probe of the finding (a `git` that fails `read-tree -m -u` once, then an edit of the landed note) gives `Synced` and pushes the edit, for a merge and for a fast-forward. Rejected: the list of the mark is written before the writes, so after a kill a note that was not written counts as written, and an edit of it replaces the text of the other machine (B4B-100, new). The git step of the message fails for a name with a space or a quote and for a note that the other machine deleted, and done in one interval it does not end the conflict (B4B-101, new). An undo of a landed note is lost (B4B-104, older). |
| B4B-72 | f733060a: the git of the stage runs with `-c core.excludesFile=/dev/null` | a critic with a new context that did not write the fix | accepted | `an_ignore_rule_of_the_user_hides_no_note` passes and fails on the sync code of 01a9dc12. The option replaces only the global ignore file; the ignore files of the notes repo still count. |
| B4B-73 | f733060a: a recent copy in the stage gets the time of now plus one day | a critic with a new context that did not write the fix | accepted | `a_save_of_the_same_size_in_the_same_second_is_committed` passes in two runs and fails on the sync code of 01a9dc12; `a_changed_note_is_copied_again` too. Git reads the copy because its time is newer than the index, and the next interval gives the copy the time of the note. `git status` of the user stays clean. The test does not check that the two saves fall in one second (B4B-103, new). |
| B4B-100 | - | - | - | New in the fix review of f733060a. |
| B4B-101 | - | - | - | New in the fix review of f733060a. |
| B4B-102 | - | - | - | New in the fix review of f733060a. |
| B4B-103 | - | - | - | New in the fix review of f733060a. |
| B4B-104 | - | - | - | New in the fix review of f733060a. |
| B4B-1 | b7ac3315: the mark holds the fetched commit before the first write, and each note is appended after its write ends (synced; a partial last name is dropped); a listed note is a change of this machine whatever it holds; during a conflict the sync only pulls; a note that changed on both sides and holds the text of the remote, read under the lock of the writer, ends the conflict, and the merge takes the remote entry; the message quotes the step for a shell and names a note deleted remotely | a critic with a new context that did not write the fix | rejected | The race of the finding stays fixed: a probe of 25 s, run twice (a 1 MB note written in place every 10 ms on `a`; in each round `b` pushes a note, and `a` commits and pulls; 29 and 30 rounds, 28 and 29 merge commits, 16 commits of the note each time), had no failed git step, no failed write, no `.git/index.lock`, a whole text in each commit and in the note, every note of `b` landed, and a clean `git status`. A stop (a `git` on the `PATH` of the test that fails one step once) at `read-tree` of the merge index, `update-index --index-info`, `write-tree`, `commit-tree`, `read-tree -m -u`, `symbolic-ref` and `update-ref`, for a merge and a fast-forward, then an edit or an undo of a landed note: the next `step` is `Synced`, the remote has the edit or the undo and every note of `b`, `git status` is clean, and no mark stays. The 56 tests of `setup::sync` and the 1,817 tests of `--lib` pass. Rejected for a defect that the fix adds: during a conflict no commit takes an edit that is not committed, and the step of the message overwrites it (B4B-110, medium). Also: B4B-111 (older), B4B-112. |
| B4B-71 | b7ac3315: a listed note is `Done` whatever it holds; the list names only notes that were written | a critic with a new context that did not write the fix | accepted | The stop at each git step above, then an edit of the landed `x.md`: `Synced` at the next `step`, and the remote has the edit. `an_edit_of_a_landed_note_is_a_change_on_top_of_the_pull` and `a_commit_by_hand_of_a_landed_note_is_no_conflict` pass; the second fails on the sync code of f733060a. |
| B4B-100 | b7ac3315: `land` calls `mark(None)` before the first write and `mark(Some(note))` after each write that ended; `wrote` appends the name and a zero byte and syncs; `mark` drops a last name with no zero byte | a critic with a new context that did not write the fix | accepted | A mark that names only `gone.md` (deleted), as a kill after the first write leaves it; the user makes `gone.md` again and edits the unwritten `x.md`: `Conflict` on `x.md`, and the remote keeps "# x from b". After the step of the message, `Synced`: the remote has "# x from b", the new `gone.md`, and `y.md`. A mark with a part of the name `x.md` and no zero byte, then an edit of the written `x.md`: a conflict (the safe side), and the remote keeps its text. `the_mark_names_a_note_only_after_its_write` checks the order of the writes and the mark. The test that names B4B-100 passes on f733060a (B4B-112). |
| B4B-101 | b7ac3315: the folder and `<commit>:<path>` in single quotes; a note that the other machine deleted gets "delete it here too" | a critic with a new context that did not write the fix | rejected | The step of the message, run with `sh -c`, prints the text of the remote and ends the conflict for names with a space, a quote, `$HOME`, a backslash, a leading `-`, a newline, a colon, a backtick, `;` and `"`, `*[]`, and a folder with a space. A deleted note with a space or a quote: the message says "the other machine deleted", and a delete ends the conflict. Rejected: the message names a step only for the first note. When `x.md` changed there and `z.md` was deleted there, the message does not say that `z.md` was deleted, and the step of `x.md` done for `z.md` fails ("exists on disk, but not in '<commit>'"). A name that is not UTF-8 (`bad\xffutf.md`) gets a path with U+FFFD, and git fails ("does not exist"). |
| B4B-102 | b7ac3315: `step` only pulls during a conflict; `meet` takes a note that both changed and that holds the text of the remote as no conflict, and the merge takes the remote entry | a critic with a new context that did not write the fix | rejected | Five `step`s during a conflict, while a write in place saves `other.md` every 15 ms: no commit, no push. The exit (`last`) commits nothing. After the step of the message, `Synced`: the remote has "# x from b" and the last `other.md`. A delete of a note deleted remotely ends that conflict. The three tests of the conflict (`a_note_changed_here_and_there_stops_the_sync`, `a_committed_conflict_ends_when_the_note_holds_the_other_text`, `a_note_deleted_there_and_edited_here_ends_with_a_delete`) fail on the sync code of f733060a. Rejected: with no commit during a conflict, an edit that was not committed is only in the note, and the step of the message overwrites it (B4B-110). The conflict still ends with an offline interval or a restart (B4B-111, older). |
| B4B-103 | b7ac3315: the test keeps the second before the first write, compares it after the second commit, and counts three rounds in one second | a critic with a new context that did not write the fix | accepted | The test fails on the sync code of b7ac3315 with the time 0 for a recent stage copy (the code before B4B-73). It passed five times in a row while the 1,817 tests of `--lib` ran beside it with `-j 8`. A slow machine makes it fail with a message, not pass. |
| B4B-104 | b7ac3315: a listed note is `Done` also with its old text | a critic with a new context that did not write the fix | accepted | A real stop at each git step after the land, then an undo of `x.md` to "# x": `Synced`, and the remote has "# x". `an_undo_of_a_landed_note_stays` fails on the sync code of f733060a. Safe only with B4B-100, which is accepted. |
| B4B-110 | - | - | - | New in the fix review of b7ac3315. |
| B4B-111 | - | - | - | New in the fix review of b7ac3315. |
| B4B-112 | - | - | - | New in the fix review of b7ac3315. |
| B4B-82 | 7b47ff3f: a save waits for the answer of the last held move to its name or to a folder of its path (`held_over`); when that move is done, the save goes under its name; when the move is refused, the save goes under the name where the file is | a critic with a new context that did not write the fix | accepted | `a_held_save_goes_to_the_note_when_its_move_is_refused`, `a_save_in_the_folder_of_a_held_rename_waits_for_it` and `a_held_save_does_not_go_against_a_file_of_another_program` fail on the code of b7ac3315. Probes on real files through the quit and `exit`, each with one whole note at the end and no other file changed: three chained moves with saves of the middle name and of the last name (`d.md` holds the last text); two saves held behind one move (`c.md` holds the second text); a save of the source name of the held move, then of its target. A held save in a way out is B4B-120. |
| B4B-90 | 7b47ff3f: `writes_back` sends a held write whose move went back under the name where the file is, or holds it again for a move before; `send_back` renames its writes | a critic with a new context that did not write the fix | accepted | The test fails on b7ac3315 (the exit takes 5 s, and no file holds the text). It also fails with the second hold of `writes_back` taken out: the save then goes against the `b.md` of the other program. Probes: a refused first move with two saves held behind the second move: `a.md` holds the second text, `b.md` keeps "other\n", the exit ends in 30 ms, and the words name the refusal. Three chained moves, the last one refused because another program made `d.md`: `c.md` holds the last text, and `d.md` keeps "foreign\n". A refused rename of the folder `f` to `g` (`g/` is there): `f/a.md` holds the text. A save of `a.md` and then of `c.md` with a refused first move: `a.md` holds the last text. A first move that never answers: the exit ends at its limit (5.0 s) and names both moves and the held text as not saved. A refusal in the drain of a way out still loses the text (B4B-120). |
| B4B-91 | 7b47ff3f: `given_up` names a held write as not saved, with no words about a backup, and leaves it out of the writes that run | a critic with a new context that did not write the fix | rejected | `a_way_out_names_a_save_that_waited_for_a_move` passes, and fails on b7ac3315 and with the filter of the held paths taken out of `given_up`. Rejected: a held write that the drain of a way out releases is still named as a write with a backup `name~~`, and no backup is there. This happens with the first move refused in the drain (the probe of B4B-90 in a way out), and, new, with the second move done in the drain (B4B-120). |
| B4B-92 | 7b47ff3f: `held_over` holds a save whose path is inside the name of a held move; the save takes its base from `source_of`, the name before the moves | a critic with a new context that did not write the fix | accepted | The test fails on b7ac3315 (`g/a.md` and `h/a.md`), and with the base from `source_of` taken out. A refused rename of the folder leaves one whole note in `f/a.md`. Only tests send chained renames of a folder through `move_file`: the title rename moves only notes. |
| B4B-93 | 7b47ff3f: a held write goes at the answer of its move (`writes_after`, `writes_back`), not at the release of the move | a critic with a new context that did not write the fix | accepted | The test fails on b7ac3315 (`c.md~~` with the text of the note beside the file of the other program). Three chained moves, the last one refused: `d.md` keeps "foreign\n", there is no `d.md~~`, and `c.md` holds the last text. A refused second move with its answer before the quit: `c.md` keeps "foreign\n", and `b.md` holds the text. |
| B4B-94 | 7b47ff3f: the quit names each text of `texts_in_no_file` and stops once for each | a critic with a new context that did not write the fix | accepted | `a_quit_names_each_text_that_a_backup_stopped` fails on b7ac3315. After that quit, a failed keep has the words of the quit only for the first text (B4B-121, new). |
| B4B-95 | 7b47ff3f: `way_out` names only the held moves that still wait after the drain; `undo_move` records each refusal during a quit (`MoveRefused`), and `exit_words` names it | a critic with a new context that did not write the fix | accepted | `a_way_out_names_a_refused_move_and_not_its_held_move` fails on b7ac3315, and with the filter after the drain taken out. The words after the exit are "the move of .../a.md to .../b.md was refused: a file with that name exists". |
| B4B-96 | 7b47ff3f: the test `a_way_out_names_a_sent_move_that_did_not_end` | a critic with a new context that did not write the fix | accepted | The test passes on b7ac3315, where the code was right, and fails with `moves_of(app, None)` after the drain. |
| B4B-120 | - | - | - | New in the fix review of 7b47ff3f. |
| B4B-121 | - | - | - | New in the fix review of 7b47ff3f. |
| B4B-122 | - | - | - | New in the fix review of 7b47ff3f. |
| B4B-1 | ae9f0136: at a conflict, the text here of each note goes as a blob, read under the lock of the writer, into a commit of `refs/zendo/conflicts`; `.git/zendo/conflict` holds the open conflict, nothing commits while it is there, and only a pull that ends removes it; the message names each note with `git cat-file blob <id>` commands | a critic with a new context that did not write the fix | accepted | The race of the finding stays fixed: a probe of 25 s, run twice (a 1 MB note written in place every 10 ms on `a`; in each round `b` pushes a note, and `a` commits and pulls; 30 and 28 rounds, 22 and 39 merge commits, 13 and 20 commits of the note), had no failed git step, no git signal, no failed write, no `.git/index.lock`, a whole text in each commit and in the note, every note of `b` landed, and a clean `git status`. New: the same writer on a note in an open conflict for 10 s (20 intervals): 9 commits of `refs/zendo/conflicts`, each with a whole text, and no failed interval. A stop (a `git` on the `PATH` of the test that fails one step once) at the end of a conflict, at `read-tree -m -u`, `update-ref` and `symbolic-ref` of a fast-forward, and at `update-index --index-info`, `commit-tree`, `read-tree -m -u` and `update-ref` of a merge: the next `step` is `Synced`, the remote has the text of `b`, the notes of `b` and a later note of `a`, `git status` is clean, and no conflict file stays. The 59 tests of `setup::sync` pass. The two new defects (B4B-130, B4B-131) are low and outside the path of the race. |
| B4B-101 | ae9f0136: each note of the conflict gets its own part: what the other machine did, and `git -C '<repo>' cat-file blob <id>` for the text there and for the text here; a name that is not UTF-8 says so | a critic with a new context that did not write the fix | accepted | Ten notes in one conflict, in a repo folder with a space, a quote and `$HOME`: names with a space, a quote, `$HOME`, a newline, a byte that is not UTF-8, a backtick with `;` and `"`, a leading `-`, a note deleted there, and two notes deleted here (one with quotes). Each of the 17 commands of the message, run with `sh -c`, works and prints the expected text; the message says "the other machine deleted it" and "it is gone here". With each note set to the text of the other machine, or deleted where the other machine deleted it, the next `step` is `Synced`. `a_conflict_on_a_name_that_is_not_utf8_has_working_steps` and `a_conflict_keeps_the_text_of_this_machine` fail on the sync code of b7ac3315. |
| B4B-102 | ae9f0136: `commit_step` gives the conflict while `.git/zendo/conflict` is there; `step` only pulls | a critic with a new context that did not write the fix | accepted | During a conflict, with a new note: `step` after a stop at each new git step of the conflict, four `step`s with no remote, a new worker, and `last` of a new worker (state `Starting`): no commit, `HEAD` does not move, and `last` gives the conflict. `a_conflict_stays_offline_and_after_a_restart` checks no commit over an offline interval and a restart. The pull returns the conflict before the push. `zendo notes sync` stops at the commit with the message, and `consolidate` stops on the conflict. |
| B4B-110 | ae9f0136: the text here of each note of a conflict is a blob in a commit of `refs/zendo/conflicts`, which each new conflict extends; the message names its id | a critic with a new context that did not write the fix | accepted | `a_conflict_keeps_the_text_of_this_machine` fails on the sync code of b7ac3315. Probe: a conflict on an edit that is not committed ("# mine 1"), ended by the user; a second conflict on the same note ("# mine 2", not committed); then `git reflog expire --expire=now --all` and `git gc --prune=now`: the commands of both messages print "# x from b", "# mine 1", "# x from b 2" and "# mine 2". The command of the message written into the note with `>` ends the second conflict. The ref is not pushed: zendo pushes only the branch (`git push origin <branch>`), and the bare remote has only `refs/heads/main`; NOTESREP does not name the ref, and the texts stay on this machine, as NOTESREP-3 keeps the files. After the end, `git status` is clean, and `git log` of the branch has no commit of the ref; `git log --all` shows them as "notes: the texts of this machine in a conflict of the sync". The ref only grows: one commit for each interval in which the text here changed during a conflict (11 commits for 10 edits), and nothing removes it; git packs the versions as deltas, so the cost is small. A failed `rev-parse` of the ref drops the earlier texts (B4B-130, new). |
| B4B-111 | ae9f0136: `.git/zendo/conflict` holds the open conflict; `step` reads it and shows its message when the pull is offline or fails; `commit_step`, and so `last`, commit nothing while it is there | a critic with a new context that did not write the fix | accepted | `a_conflict_stays_offline_and_after_a_restart` fails on the sync code of b7ac3315 ("offline, the status shows the conflict: Offline(..)"). Probes: `last` of a new worker during a conflict gives the conflict and commits nothing; a stop at each new git step of the conflict (`hash-object`, `update-index`, `write-tree`, `rev-parse` and `update-ref` of the ref, `commit-tree`): the message says that the text here is not kept or that the texts are not in the repo, `HEAD` does not move, and the next interval keeps the text; a conflict that the user ends by hand (`git commit`, `git pull --no-rebase` with a merge conflict, the merged text, `git commit`): the next `step` is `Synced`, the conflict file is gone, and the remote has the merged text. A repo with no remote keeps the conflict for good (B4B-131, new). |
| B4B-112 | ae9f0136: the test is named `a_note_whose_write_failed_is_not_taken_as_landed`, and its comment names `the_mark_names_a_note_only_after_its_write` for the order of a kill | a critic with a new context that did not write the fix | accepted | The name and the comment now say what the test checks (a write that fails); it passes on b7ac3315, as a rename does. The order of B4B-100 stays in `the_mark_names_a_note_only_after_its_write`. |
| B4B-130 | - | - | - | New in the fix review of ae9f0136. |
| B4B-131 | - | - | - | New in the fix review of ae9f0136. |
| B4B-91 | 5eeb313b: `given_up` names a write that a way out released and did not send as "not saved: zendo ended before its write", with no words about a backup; a released write goes to the writer within the limit | a critic with a new context that did not write the fix | accepted | `a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases` and `a_way_out_writes_a_save_that_a_refusal_in_its_drain_sends_back` fail on the code of 7b47ff3f. Probes on real files: two saves released in the drain: `c.md` and `z.md` hold their texts, and no words; the same beside a write that never ends: the way out ends at 2.0 s, names only `n-never.md` with the backup words, and names `c.md` and `z.md` as not saved; a released write that fails: "the write of c.md failed: its text is not saved", and `c.md` keeps "# A\n"; a released write that never ends: 2.0 s, named as a write that runs. No test covers the branch of the writes that did not go (B4B-140, new). |
| B4B-120 | 5eeb313b: `way_out` keeps the commands of the drained steps; `late_writes` gives their writes to the writer (`Executor::write_late`) until the one limit, at most four rounds, and gives the answers to the model | a critic with a new context that did not write the fix | accepted | Both probes of B4B-120 are now tests and pass: `c.md` holds "# A\nmore\n" after a move done in the drain, `a.md` after a refusal in the drain, and no words claim a backup. Each way out took at most the 2 s of `EXIT_LIMIT`: `end` is set before `finish`, and `write_late` waits only until it. Only the answer of a move releases a write; the answers of the late writes release none in the probes, and what a fifth round would have is named as not saved. The normal quit gets no paths (`ended`), and the panic path (`Drop`) is as before. A late write that does not end in the limit runs on after the way out, as a write of `finish` does (FAIL-7). A move that the drain releases is still not done (B4B-141, older). |
| B4B-121 | 5eeb313b: `backup_found` checks `texts_in_no_file().contains(&path)` | a critic with a new context that did not write the fix | accepted | `a_failed_keep_of_each_stopped_text_keeps_the_words_of_the_quit` fails on the code of 7b47ff3f. The quit stops each lost text (`ExitStopped`), so each failed keep of such a text keeps "zendo stays open: quit again to leave without it". |
| B4B-122 | 5eeb313b: the doc comment of `text_in_no_file` is back above it | a critic with a new context that did not write the fix | accepted | `writes_held_by_moves` has one doc comment, and `text_in_no_file` has its own. `text_in_no_file` now has no caller. |
| B4B-140 | - | - | - | New in the fix review of 5eeb313b. |
| B4B-141 | - | - | - | New in the fix review of 5eeb313b. |
| B4B-140 | a8a17e64: tests `a_way_out_names_a_save_that_its_limit_left_out` and `a_way_out_names_a_save_that_a_late_refusal_sends_back`, with `on_disk_with` and `real_but_never` | a critic with a new context that did not write the fix | accepted | The three mutants of the finding each fail a test: `way_out_words` with `&[]` fails both new tests; no check of the time in `do_late` (`if false`) fails `a_way_out_names_a_save_that_a_late_refusal_sends_back`; one round fails `a_way_out_does_the_moves_that_its_drain_releases`. The two tests pass on the code of 5eeb313b, as they should for a gap of the tests. One more mutant survives, with no effect that a user sees: with the result of `settle` in `do_late` ignored, the `NoteFollowed` that always comes between a released write and a later released move runs after the limit, and the time check before the move still stops it. |
| B4B-141 | a8a17e64: `Executor::do_late` does the released moves, `NoteFollowed` and writes in their order until the one limit; `late_writes` runs up to 16 rounds | a critic with a new context that did not write the fix | rejected | `a_way_out_does_the_moves_that_its_drain_releases` and `a_way_out_does_a_held_move_that_its_drain_releases` fail on the code of 5eeb313b. Probes on real files through `way_out`, each against the same steps done in the normal way: chains of three and four moves with a save of each name, also with the saves between the moves, end equal (`d.md` or `e.md` with the last text, no words); on 5eeb313b they stop at `c.md` or `b.md`. A rename of a folder in the chain ends equal. A late refusal of the third move puts the save on `c.md`, as the normal way does. A late write that fails: "the write of d.md failed: its text is not saved", in 16 ms. A save released after the limit, beside a slow write: named as not saved, at 2.0 s. `do_late` gets only moves, writes and `NoteFollowed` (the filter `of_files`); a move goes before the saves of the same answer, as in the lane; each round checks the time, so the 16 rounds end at the limit. The normal quit (`exit`, `end`) and the panic path (`Drop`) are not changed. Rejected for two defects that the fix adds: a late move that does not answer holds the way out past the limit, 30.0 s in the probe (B4B-150); a move done in a round that the limit stops is named as not ended (B4B-151). |
| B4B-41 | a8a17e64 (the test of the guard changed) | a critic with a new context that did not write the fix | accepted | The guard is still right. The claim that no test can pin it is not true: with the held moves read after the drain, all 46 tests of `runtime::exit` pass, but a probe where the drain releases a save and a move in one round, and the move waits for a slow write until the limit, loses the name of that move (B4B-152). |
| B4B-150 | - | - | - | New in the fix review of a8a17e64. |
| B4B-151 | - | - | - | New in the fix review of a8a17e64. |
| B4B-152 | - | - | - | New in the fix review of a8a17e64. |
| B4B-153 | - | - | - | Seen in the fix review of a8a17e64 (older). |
| B4B-130 | 0e182f71: `save` reads the ref with `for-each-ref`, stops on any git failure and says so in the message, and gives `update-ref` the value that it read | a critic with a new context that did not write the fix | accepted | `a_ref_of_the_kept_texts_that_does_not_read_is_not_replaced` fails on the sync code of ae9f0136. Probes (a `git` on the `PATH` of the test that fails one step once, or moves the ref just before `commit-tree`), each with two conflicts on one note ("# mine 1", ended by the user, then "# mine 2"). A failed `for-each-ref`, and a failed `rev-parse` of the tree of the last commit: the message says "The texts here are not in the repo (...)", and the ref keeps its commit. A ref that another writer moved between the read and the update: `update-ref` refuses ("is at ... but expected ..."), the message says that the texts are not in the repo, and the ref keeps the commit of the other writer. After `git reflog expire --expire=now --all` and `git gc --prune=now`, the commands of the first message print "# x from b" and "# mine 1". The text here of the failed save is gone ("bad file"), as its message says, and the note still holds it; the next interval keeps it, the ref has two commits, and after a second `gc` all four texts read. |
| B4B-131 | 0e182f71: with no remote, `pull_push_in` removes the conflict file and gives `Local`; offline, the conflict file holds the fetched commit on its first line, and `step` runs `recheck`, the pull against that commit with no network | a critic with a new context that did not write the fix | rejected | `a_conflict_ends_when_the_remote_goes` and `a_conflict_ends_offline_when_the_note_holds_the_fetched_text` fail on the sync code of ae9f0136. Checked with no defect: offline with the note still different, three intervals with new edits: each gives the conflict, `HEAD` does not move (NOTESREP-3), the ref gets a commit for each new text, and after `gc` the commands print "# x from b" and the last text here. An offline end, then the remote comes back with a newer commit of the other machine (`x.md` and `y.md` again, a new `z.md`), and a new note here during the offline time: `Synced`; the remote and this machine hold "# x from b 2", "# y 2", `z.md`, `other.md` and the new note, and the other machine gets them. No remote with the note still holding the text here: the conflict ends, and the next interval commits "# x edited here"; when the user adds the remote again and edits a note, the sync opens the conflict on `x.md` again, the remote keeps "# x from b", and the note keeps the text here. So the end with no remote commits no text over a text of the other machine. After `git remote remove`, the remote-tracking ref goes, and `git gc --prune=now` removes the text of the other machine from this repo; it stays on the remote and on the other machine. The race of B4B-1 stays fixed: 25 s of a 1 MB note written in place every 10 ms beside a `step` and a push of the other machine in each round (33 rounds, 1,218 writes, 31 merge commits, 17 commits of the note): each `step` `Synced`, no failed write, no git signal, no `.git/index.lock`, a whole text in each commit and in the note, every note of the other machine landed, and a clean `git status`. Rejected: a conflict that the mark of a stopped pull opens still stops the commits for good with no remote, and the status now changes between `Local` and the conflict at each interval; offline, `recheck` ignores that mark and writes the remote text over an undo of a landed note (B4B-160, new). |
| B4B-160 | - | - | - | New in the fix review of 0e182f71. |
| B4B-161 | - | - | - | Seen in the fix review of 0e182f71 (older). |
| B4B-153 | 13558c32: a save under the name that a sent move goes to goes under the name where the writes of the file are (`Moves::sent_source`), so the saves of both names share one writer queue | a critic with a new context that did not write the fix | rejected | `saves_of_both_names_of_a_moving_note_keep_the_newest_text` passes 20 of 20 with `--stress-count 20` (400 rounds), and fails in its first round with the remap taken out (`c.md` keeps "old name"). Probes on real files, 20 rounds each, each failing on the docs code of a8a17e64: one move with saves of the new, the old and the new name: `c.md` holds the last text, no backup; two chained moves with saves of `a.md`, `b.md` and `c.md` in that order: `c.md` holds the last text, no backup; a refused move (`b.md` is there) with saves of both names: `a.md` holds the newest text, `b.md` keeps its text, no backup. Rejected: in a folder rename the remap sends a save of the new name to the old folder, which the runtime does not follow, and the note is in two files (B4B-170, new). Older cases in the scope of the finding stay: a save of the old name in a folder rename (B4B-171); a held save in a chain, then a save of another name, leaves the newest text only in `c.md~~` (B4B-172). With a move that never answers, both saves wait behind it, and the words claim a backup (B4B-173, older). |
| B4B-150 | 13558c32: `do_late` runs a late move on a thread of its own and waits for it only until the limit | a critic with a new context that did not write the fix | accepted | `a_late_move_that_does_not_end_holds_the_way_out_only_to_its_limit` takes 30.0 s and fails on the code of a8a17e64. At 13558c32 the way out takes 2.000 s, and the words name the move of `b.md` to `never.md` and the text of `never.md` as not saved. The thread left behind does only the move; the commands after it go back, are named, and never run, so no write of a document runs after the terminal is restored. The rename itself can still end after the exit, as a command of the lane that `finish` gives up can. |
| B4B-151 | 13558c32: `late_writes` gives the answers in the channel to the model also after a round that the limit stopped | a critic with a new context that did not write the fix | accepted | `a_way_out_names_no_late_move_that_ended` fails on the code of a8a17e64 and with the new `drained` taken out. With its check made strict (`q.md` is there, and the move of `p.md` is not named), it passes 5 of 5. Its check as written (`!q || ...`) also passes when the move does not go; the move went in each run. |
| B4B-152 | 13558c32: test `a_way_out_names_a_late_move_that_its_slow_round_left` | a critic with a new context that did not write the fix | accepted | With the held moves read after the drain, the test fails. It passes at 13558c32 and on a8a17e64, as it should for a gap of the tests. |
| B4B-141 | 13558c32 (with B4B-150 and B4B-151) | a critic with a new context that did not write the fix | accepted | Its open parts were B4B-150 and B4B-151, which are accepted. The 50 tests of `runtime::exit` pass. |
| B4B-170 | - | - | - | New in the fix review of 13558c32. |
| B4B-171 | - | - | - | Seen in the fix review of 13558c32 (older). |
| B4B-172 | - | - | - | Seen in the fix review of 13558c32 (older). |
| B4B-173 | - | - | - | Seen in the fix review of 13558c32 (older). |
| B4B-131 | 0ac2c112: offline, `recheck` first ends a pull that a kill stopped; with no remote, the end of a conflict also removes the mark of that pull | a critic with a new context that did not write the fix | accepted | With no mark, the two ends of 0e182f71 stay as accepted there: `a_conflict_ends_when_the_remote_goes` and `a_conflict_ends_offline_when_the_note_holds_the_fetched_text` pass. With a mark, the conflict no longer stops the commits for good: with no remote, four `step`s give `Local`, and `HEAD` has the new note and the edit here. The defect of the marked pull with no remote is B4B-180. The race of B4B-1 stays fixed: 25 s of a 1 MB note written in place every 10 ms beside a `step` and a push of the other machine in each round (32 rounds, 1,059 writes, 42 merge commits, 22 commits of the note, 97 commits): each `step` `Synced`, no failed write, no `.git/index.lock`, a whole text in each commit and in the note, every note of the other machine landed, the note on the remote, and a clean `git status`. |
| B4B-160 | 0ac2c112: `recheck` calls `end_pull` before the pull against the commit of the conflict file; `no_remote` removes the mark with the conflict file | a critic with a new context that did not write the fix | rejected | Both new tests fail on the sync code of 0e182f71, and each fails alone with its own line taken out (`end_pull` in `recheck`; `pulling(None)` in `no_remote`). Offline: the undo of the landed `x.md` stays here, and the remote has "# x" when it comes back. An edit on top of the landed text offline: no false conflict, `Offline`, the mark goes, and the remote gets the edit. No remote: four `step`s give `Local`, the notes are committed, and no state changes back. When the remote comes back with the same commit of the other machine: `Synced`, `y.md` lands, and the remote gets the new note. Rejected: removing the mark with no remote commits the notes that the stopped pull wrote as changes of this machine. When the remote comes back with a newer text of such a note, the sync stops with a false conflict, and the rest of the pull does not land (B4B-180, new). |
| B4B-161 | 0ac2c112: a busy sync lock is asked again up to five times, 10 ms apart (`try_lock`, also in `holder`) | a critic with a new context that did not write the fix | rejected | The cause in the commit message is right: Rust opens the lock file with `O_CLOEXEC`, so a child holds a copy of the lock only from its fork to its exec, and `flock` lets go only when the last copy closes. Close-on-exec cannot close that window. `cargo test --lib setup::sync` in one process: 20 of 20 pass at 0ac2c112, and 20 of 20 fail with the `lock.rs` of 0e182f71. NOTESREP-15 holds: a second process that holds the lock for 2 s makes each `step` skip in 40 ms with the state `Starting`, nothing pushed and no error; `holder` names it; after it ends, `step` gives `Synced`. Rejected: the retry only makes the window less likely. With `--test-threads=128` and a busy loop on each of the 64 cores, 3 of 18 runs fail (`lock_tests.rs:21`, `mod_tests.rs:207`, `mod_tests.rs:223`). An explicit unlock (`File::unlock`, `LOCK_UN`) when the lock drops, and after the test of `holder`, ends the lock whatever copy a child holds: with the `lock.rs` of 0e182f71 and these two lines, 20 of 20 pass, and 18 of 18 under the same load. Suggested fix: unlock explicitly in a `Drop` of `SyncLock` and in `holder`, and drop the retry. |
| B4B-180 | - | - | - | New in the fix review of 0ac2c112. |
| B4B-153 | 7187e731: while a held move takes the note to its last name, a save of any of its names waits under that name (`Moves::last_name`); else a save of the new name goes under the name where the writes of the file are, and the runtime follows each move that it ran, also of a folder (`Placed::real`) | a critic with a new context that did not write the fix | accepted | `saves_of_both_names_of_a_moving_note_keep_the_newest_text` passes with `--stress-count 20` (400 rounds). Probes on real files, 20 rounds each; each ends with the newest text in one file, no backup, `Ends(None)` and no words: one move with saves of the new, the old and the new name; the same with answers stepped between the saves; three chained moves with saves of all four names, also with answers between them; a refused move in a chain, with saves of three names (`f/a.md` holds the newest text; at 13558c32 it kept an older one); a slow first write (300 ms) behind a title move and behind a rename of the tree, then saves of the new name after the answer: no save overtook. The reason not to key the writer queues by file identity holds: `expect`, `wait_for` and `WritesEnded` count the requests of each queue name for the core (COMMAND-7, S76-21), and in the probes the core kept the order. The case that stays (B4B-190) is a wrong map of names in `Placed`; a queue by identity would not fix it. |
| B4B-170 | 7187e731: `Placed::real` follows the move of a folder that holds the path; `Writes::renamed` takes the writes of the files of a renamed folder | a critic with a new context that did not write the fix | accepted | Both new folder tests fail at 13558c32, and each fails with `Placed::real` or `Writes::renamed` back to whole names. Probes on real files, 20 rounds each, which pass at 7187e731 and fail at 13558c32: a nested folder (`f/s/a.md`) with saves of both names; two notes in one renamed folder, saved under mixed names; a rename of a folder back to its old name, before and after the first answer; chains of a file move and a folder move in both orders; a chain of a folder, a file and a folder move. A title move during a rename of the tree is B4B-190, new. |
| B4B-171 | 7187e731: as for B4B-170 | a critic with a new context that did not write the fix | accepted | Also on the path of the product, a rename of the folder as the tree asks it (`done: Some`): a save of `f/a.md` before the answer, saves of `g/a.md` after it: `g/a.md` holds the newest text in 20 of 20; at 13558c32 `f/a.md` holds "1", `g/a.md` the old text, and `g/a.md~~` the newest text. A way out with the same rename and two saves of `f/a.md`: `g/a.md` holds the last text, with no words (13558c32: `f/a.md` and `g/a.md`). |
| B4B-172 | 7187e731: `save` sends a save of any name of the note under its last name while a held move goes there; the base also comes through the move of a folder (`in_folder`) | a critic with a new context that did not write the fix | accepted | `a_second_move_while_the_first_waits_keeps_the_base` and `a_save_after_a_held_save_goes_after_it` fail at 13558c32 and with the routing of `save` taken back. Probes on real files: three chained moves with saves of all names (13558c32: `c.md` old, a newer text only in `c.md~~`, and the last move refused for that backup); a refused chain with saves of three names; a way out with two chained moves in a folder and saves of three names: `f/c.md` holds the last text, with no words (13558c32: "waits for the choice of a version"). The `in_folder` part has no test (B4B-192). |
| B4B-173 | 7187e731: `Lane::queued_writes` and `Executor::writes_not_sent`; the way out and the normal exit name these writes as not saved, with no words of a backup | a critic with a new context that did not write the fix | accepted | The new test fails at 13558c32. Probes on real files: the normal quit with a move that never answers and saves of both names says "the text of a.md is not saved: zendo ended before its write", and `a.md` is untouched with no backup (13558c32 claimed a backup); a rename of a folder from the tree that never answers, then a save, says the same of `f/a.md`, at the quit and at a way out. The part of the normal exit has no test (B4B-192), and a held chain repeats its sentence (B4B-191). |
| B4B-190 | - | - | - | New in the fix review of 7187e731. |
| B4B-191 | - | - | - | New in the fix review of 7187e731. |
| B4B-192 | - | - | - | New in the fix review of 7187e731. |
| B4B-160 | 859e0c7a: with no remote, `no_remote` ends a stopped pull with no network (`end_pull_here`) before it ends the conflict; offline, `recheck` stays as in 0ac2c112 | a critic with a new context that did not write the fix | accepted | `the_end_of_a_conflict_with_no_remote_stays` and `an_offline_end_of_a_conflict_keeps_a_note_of_a_stopped_pull` pass: with no remote, four `step`s give `Local`, and no state changes back; offline, the undo of the landed note stays. When the stopped pull meets an edit here, the first `step` with no remote gives the conflict once (`commit_step` ends the pull before `no_remote`), and the next `step`s give `Local`. The defect of the end with no remote is B4B-200. |
| B4B-161 | 859e0c7a: `SyncLock` unlocks explicitly when it drops, and `holder` unlocks after its test; no retry | a critic with a new context that did not write the fix | accepted | The fix is the one that the fix review of 0ac2c112 suggested. `cargo test --lib setup::sync` in one process with `--test-threads=128` and a busy loop on each of the 64 cores (load 115): 20 of 20 runs pass, 68 tests each. Control: the `lock.rs` of 0e182f71, 5 of 5 runs fail. NOTESREP-15 holds: a second process (`flock -x` for 2 s) makes each `step` skip in less than 0.1 ms with the state `Starting`, nothing pushed and no error; `holder` names it also after its own test; after it ends, `step` gives `Synced`. |
| B4B-180 | 859e0c7a: with no remote, a stopped pull ends here: the branch takes the commit of the pull by a fast-forward or a merge, and a note that changed here keeps its text (`here` in `meet` and `settle`) | a critic with a new context that did not write the fix | rejected | `a_stopped_pull_ends_with_no_remote_and_the_remote_comes_back` fails on the sync code of 0ac2c112. Probes: with no edit here, the remote comes back with a newer text of the note that the stopped pull wrote: `Synced`, the note gets "# x from b 2", `y.md` lands, and `gone.md` stays deleted. An edit here after the end with no remote, and a newer text there: the conflict on `x.md` at each interval, the note keeps the edit here, and the remote keeps the text of the other machine. Rejected: an edit here that met the stopped pull itself goes over the text of the other machine with no conflict when the remote comes back, and a delete of the other machine is undone (B4B-200, new). The race of B4B-1 stays fixed: 25 s of a 1 MB note written in place every 10 ms beside a `step` and a push of the other machine in each round (26 rounds, 1,172 writes, 51 merge commits, 27 commits of the note): each `step` `Synced`, no failed write, no `.git/index.lock`, a whole text in each commit, in the note and on the remote, every note of the other machine landed, and a clean `git status`. |
| B4B-200 | - | - | - | New in the review of 859e0c7a. |
| B4B-201 | - | - | - | New in the review of 859e0c7a. |
| B4B-180 | 483a5072: with no remote, a stopped pull ends through `end_pull`, as online; `here` is gone from `meet`, `land` and `settle` | a critic with a new context that did not write the fix | accepted | The probe of the finding is the updated `a_stopped_pull_ends_with_no_remote_and_the_remote_comes_back`: after the conflict on `gone.md` ends, the branch has the commit of the stopped pull, and when the remote comes back with "# x from b 2", the sync ends `Synced` with that text and `y.md` here, and the new note on the remote. The test fails on the sync code of 859e0c7a. The race of B4B-1 stays fixed: 25 s of a 1 MB note written in place every 10 ms beside a `step` and a push of the other machine in each round (38 rounds, 1,135 writes, 36 merge commits, 18 commits of the note, 93 commits): each `step` and each push `Synced`, no failed write, no `.git/index.lock`, a whole text in each commit, in the note and on the remote, every note of the other machine landed, and a clean `git status`. |
| B4B-200 | 483a5072: the same change; an edit here that meets the stopped pull is a conflict, also with no remote | a critic with a new context that did not write the fix | accepted | `an_edit_that_meets_a_stopped_pull_with_no_remote_is_a_conflict` (the first probe of the finding) and the updated `the_end_of_a_conflict_with_no_remote_stays` and `a_stopped_pull_ends_with_no_remote_and_the_remote_comes_back` (the second probe: the delete of `gone.md` there) pass, and all three fail on the sync code of 859e0c7a. With no remote, the conflict stays at each interval and nothing commits; when the remote comes back, the remote keeps "# x from b", and the note keeps the edit here. This is the behavior online. |
| B4B-201 | 483a5072: `killed` records a lock only for a git that writes the index and that started with no lock; `clear_killed` deletes it only when no process has it open and no live `git` runs in the repo | a critic with a new context that did not write the fix | accepted | The probe of the finding is `the_lock_of_a_git_of_the_user_stays_when_zendo_ends_its_fetch`: it passes three times in a row and fails on 859e0c7a. `a_lock_that_a_live_process_has_open_stays_until_it_ends` fails on 859e0c7a; `only_a_git_that_writes_the_index_may_leave_a_lock` fails with either half of `may_leave_lock` taken out. Probes (temporary tests, removed): the lock of a killed `commit` of zendo still goes at the next interval; a `git commit -a` of the user that started first and waits for its editor keeps its lock through three intervals, nothing is recorded, and its commit ends; a `git commit` that waits for its editor in another repo, whose name starts with the name of the notes repo, does not stop the removal; a `git cat-file --batch` that waits in the notes repo keeps zendo's lock as long as it runs, and the next interval after its end removes it. Each git of zendo with no environment of its own that writes the index is in the list; `write-tree` runs only with an index of its own. New in this review: with no `/proc` the lock of zendo never goes (B4B-210); after the move of the branch, the commit of zendo can still record the lock of the user, and only the check of `/proc` keeps it (B4B-211). |
| B4B-210 | - | - | - | New in the fix review of 483a5072. |
| B4B-211 | - | - | - | New in the fix review of 483a5072. |
| B4B-190 | 3a2bfc2b: the runtime takes the old name of a move through the moves before it, and its target, a new file and a new folder through the moves of their folders (`Placed::real`, `Placed::inside`); it keeps each step under the name that the file left and removes it under that name or the name of the core; the core rebases the waiting moves at the answer of a move (`Moves::rebase`, `Docs::as_now`), the library moves the notes of a moved folder (`Files::moved_inside`), and the editor follows a folder | a critic with a new context that did not write the fix | rejected | `a_title_move_during_a_folder_rename_of_the_tree_lands_in_the_new_folder` (the probe of the finding) and `a_title_move_asked_before_the_answer_of_a_folder_rename_follows_the_folder` fail on the code of 7187e731. Hand mutants, each restored, each killed by at least one test of the commit: the target of a move not through `inside`; no `moved_inside`; no `as_now`; no `rebase` at an answer of the tree; `Writer::moved` back to whole names; `Placed::remove` by the left name only. Probes on real files, 20 rounds each, with the document opened as the program opens it and loads that read the real notes folder (the tests of the commit put a document of a folder into the library and load another folder; the probes give the same results): the probe of the finding; the outer folder renamed while a note in `f/s` moves; the inner and then the outer folder; a folder renamed, answered and renamed again with a title move; a folder renamed back with a title move; a refused folder rename with a title move; a way out after a title move during a rename. Each ends in one file with the newest text, no backup, no old folder and no words. Rejected for B4B-220: the rebase also runs at the answer of a move of the core, which no test needs. New: B4B-220, B4B-221. Older, seen here: B4B-222, B4B-223, B4B-224. |
| B4B-191 | 3a2bfc2b: `given_up` names each path of a held write once, and leaves out of the writes that the lane held a path that a held write names | a critic with a new context that did not write the fix | accepted | `the_words_of_the_exit_name_each_held_text_once` fails on the code of 7187e731 (the sentence three times) and passes now, at the quit and at a way out. In the probe of B4B-220 the words of the quit name the text once, and they are true. |
| B4B-192 | 3a2bfc2b: the tests `a_quit_names_the_saves_behind_a_move_that_never_answers` and `a_save_through_a_folder_renamed_back_keeps_the_newest_text` | a critic with a new context that did not write the fix | accepted | Both pass on the code of 7187e731, which had the two changes. `ended` with no writes that the lane held fails the first; `in_folder` taken out of the base fails the second (20 of 20 rounds). |
| B4B-220 | - | - | - | New in the fix review of 3a2bfc2b. |
| B4B-221 | - | - | - | New in the fix review of 3a2bfc2b. |
| B4B-222 | - | - | - | New in the fix review of 3a2bfc2b. |
| B4B-223 | - | - | - | New in the fix review of 3a2bfc2b. |
| B4B-224 | - | - | - | New in the fix review of 3a2bfc2b. |
| B4B-210 | e11f4342: with no folder of processes, the lock stays, as the user decided; a failure of git that names `index.lock` while `.git/index.lock` exists ends with the step to delete that lock by hand when no git runs (`with_step`); `clear_killed_in` takes the folder of processes for the test | a critic with a new context that did not write the fix | accepted | `with_no_processes_to_see_the_lock_stays_and_the_status_names_it` fails with `with_env` back to the bare failure (no step), and fails with `free` true when the folder of processes does not read (the lock goes). The text names the path of the lock, the repo and the step. The status shows it through `State::Failed` after the quiet failures of the syncer. zendo still deletes only a lock that it recorded as its own (NOTESREP-16, NOTESREP-18). The rest of the sync is unchanged: `git.rs` changes one line, and `clear_killed` calls `clear_killed_in` with `/proc`. New in this review: the step also comes for the lock of an index of zendo's own, and no test holds the conditions of `with_step` (B4B-230). |
| B4B-211 | e11f4342: test `a_lock_stays_while_a_git_of_the_user_runs_in_the_repo`, with a program named `git` that holds no file of the repo open | a critic with a new context that did not write the fix | accepted | The test fails when only the check for a live `git` is taken out of `free` (`opened \|\| (git && false)`); the other 73 tests of `setup::sync` pass. The fake `git` ends and is reaped before each assertion, so a failed check leaves no process of it; after the test, no process named `git` runs in its folder. The slow hook `pre-commit` of the fixture runs on for about 2 s after the test, as in the older tests of the lock; it holds no lock and ends by itself. The suggested fix of the finding (record no lock after the commit moved `HEAD`) is not made; the check of `/proc` stays the only guard, and now a test holds it. |
| B4B-230 | - | - | - | New in the fix review of e11f4342. |
| B4B-230 | be56e79c: `with_step` takes the path of the lock from the words `Unable to create '…'` and adds the step only when it is `<repo>/.git/index.lock`, both with the links resolved; test `the_step_is_only_for_the_lock_of_the_index_that_fails` | a critic with a new context that did not write the fix | rejected | In English the fix works: the test fails on a mutant with no compare of the paths (the step for `merge-index.lock`) and on a mutant that adds the step whenever `.git/index.lock` exists; the rest of `setup::sync` passes. But the words are English only: with `LC_ALL=de_DE.UTF-8` the test fails, and the step no longer comes for `.git/index.lock` (B4B-240). A mutant without the check that the lock exists survives (B4B-241). |
| B4B-240 | - | - | - | New in the fix review of be56e79c. |
| B4B-241 | - | - | - | New in the fix review of be56e79c. |
| B4B-190 | 758d3a99: the waiting moves rebase only at the answer of a move of the tree (B4B-220); a file operation of the tree waits behind a waiting move of the tree (B4B-221, B4B-222) | a critic with a new context that did not write the fix | accepted | Rejected before only for B4B-220, which is accepted now. `a_title_move_during_a_folder_rename_of_the_tree_lands_in_the_new_folder` passes. Probes on real files, 20 rounds each, with the note on a real load of the notes folder and opened in write mode, saves of the editor and the quit: a title move during a folder rename (`f`, and the nested `p/f`); the same with a second rename of the folder, and with a rename of its parent `p`, both refused with the words. Each ends in one file under the name of the editor, with its text, no backup, no old folder and `Ends(None)`. |
| B4B-220 | 758d3a99: the arm of `Followed` no longer calls `rebase` | a critic with a new context that did not write the fix | accepted | `a_title_move_there_back_and_there_again_goes_to_the_runtime` fails with `rebase` put back in the arm of `Followed`. Probes, 20 rounds each: the first answer, then `b.md` to `a.md`, `a.md` to `b.md` and `b.md` to `c.md`, with saves of `a.md` and `c.md`: `c.md` holds the newest text, no move waits (the same mutant fails it); a way out after the three moves and saves of both names: `b.md` holds the newest text, no backup, no words; the three moves with the note opened in write mode on a real load: one file `b.md`. Four moves end at the wrong name: B4B-242, older. |
| B4B-221 | 758d3a99: the core keeps the moves of the tree until their answers (`Msg::TreeMove`), and `waits_for_a_move` refuses a file operation of the tree on their names with the words of S76-36 | a critic with a new context that did not write the fix | accepted | `a_new_file_in_a_folder_that_is_renamed_waits_for_the_rename` fails with no wait for the moves of the tree, and with a move of the tree that never ends. Probe, 20 rounds: while `f` to `g` waits, the tree asks a delete of `f`, a new folder `f`, a move of `x.md` into `g`, a move of `f/a.md` out, a new file `g/n.md` and a rename of `x.md` to `f`: each is refused with "the move of docs/notes/f waits: try again in a moment"; no file changes, no folder `f` comes back, and the note ends as `g/a.md` with the newest text. The words are clear. A refused new file loses no text of a note, but the question closes with the typed name: B4B-245, older. |
| B4B-222 | 758d3a99: the same wait; the second rename of the folder is refused | a critic with a new context that did not write the fix | accepted | `a_second_rename_of_a_folder_waits_for_the_first` fails with no wait for the moves of the tree. Probe, 20 rounds: the second rename refused, a title move, saves of both names, all answers, then the rename of `g` to `h` goes with no words: the note is one file `h/b.md` with the newest text, no `f`, no `g`, `Ends(None)`; it fails with no wait, and with a move of the tree that never ends (the wait then lasts forever). The wait for a folder that holds a name has no test: B4B-244. |
| B4B-223 | 758d3a99: `tabs::renamed` changes a path under a renamed folder by its parts; the tabs, their jumps, the recent files and the last documents of the sessions use it | a critic with a new context that did not write the fix | accepted | `a_rename_of_a_folder_changes_the_paths_of_its_tabs` fails with the tabs, and with the recent files, back to whole names; `a_rename_of_a_folder_changes_the_last_documents_under_it` fails with the last documents back to whole names, and with `renamed` as a plain prefix (`docs/fx/a.md` then moves too). `renamed` keeps `notes2` when `notes` is renamed. The jumps have no test: B4B-244. The open document of the library does not follow the folder: B4B-243, older. |
| B4B-224 | 758d3a99: a note outside the top of the notes folder goes into the extra files of the loads (`loads_read`), and the extra files follow a renamed folder | a critic with a new context that did not write the fix | accepted | `a_note_moved_into_a_folder_stays_in_the_library` fails with `loads_read` back to a prefix of the notes folder. Probes on the real notes folder, 20 rounds each: the tree moves `a.md` to `f/a.md`, saves of both names, a real load, the rename of `f` to `g`, a real load, a save and the quit: the library keeps `g/a.md`, which holds the newest text, with no backup and no `f`; a title move of `a.md` to `f/a.md`, a real load, a save and a way out: `f/a.md` holds the newest text, with no backup and no words. The first probe fails with the extra files not following the folder, which no test of the commit needs: B4B-244. |
| B4B-242 | - | - | - | New in the fix review of 758d3a99. |
| B4B-243 | - | - | - | New in the fix review of 758d3a99. |
| B4B-244 | - | - | - | New in the fix review of 758d3a99. |
| B4B-245 | - | - | - | New in the fix review of 758d3a99. |
| B4B-240 | 10d6a39c: `with_step` adds the step when the failure contains the path of `<repo>/.git/index.lock`, as given or with the links resolved, and that lock exists; test `the_step_comes_in_each_language_of_git` | a critic with a new context that did not write the fix | accepted | The test fails on a hand mutant that takes the path from the English words `Unable to create '…'` again. Its lines of German and Russian that go straight to `with_step` fail that mutant on each machine; its run of git with `LC_ALL=de_AT.UTF-8` proves the language only where that locale is installed (with a missing locale, git speaks English and the step comes, as a probe with `xx_YY.UTF-8` shows). Probes with git 2.52 (a temporary test, removed): `de_AT.UTF-8`, `ru_RU.UTF-8`, `de_AT.iso88591` and `xx_YY.UTF-8`, on a repo path with a space and bytes that are not UTF-8, with `core.quotePath` on: the step comes each time, as git does not quote the path of the lock. A repo through a link: git names the resolved path, and the step comes. A failure that names `.git/worktrees/wt/index.lock` while `.git/index.lock` exists: no step. New: B4B-250, B4B-251. |
| B4B-241 | 10d6a39c: a lock of the index that does not resolve gets no step; test `a_lock_that_is_gone_gets_no_step` | a critic with a new context that did not write the fix | accepted | The test fails on the hand mutant `let real = lock.canonicalize().unwrap_or(lock.clone());`; the other tests of the step pass with it. |
| B4B-250 | - | - | - | New in the fix review of 10d6a39c. |
| B4B-251 | - | - | - | New in the fix review of 10d6a39c. |
| B4B-242 | d38b4204: `Moves::release` sends only the first held move from the target, in the order of the asks | a critic with a new context that did not write the fix | accepted | `four_title_moves_end_at_the_last_name` passes (20 rounds on real files) and fails with `release` back to all held moves. Probes at the core: the moves `a.md` to `b.md`, `b.md` to `c.md`, `c.md` to `b.md` and `b.md` to `d.md`, answered one by one: each answer sends the next move, and the note ends as `d.md` with no move waiting; the cycle `a.md` to `b.md` and back goes in order; with the first of four moves done and the second refused with a failure, the third and the fourth go back with it, nothing waits, the note is `b.md`, and the status bar says "rename failed: permission denied". The refusal of the first of four moves leaves the fourth held for good: B4B-260, older, in `held_after`, which the fix does not reach. |
| B4B-243 | d38b4204: `moved_inside` takes `current` and `as_is` under the old folder to the new folder, and drops an open under the old folder | a critic with a new context that did not write the fix | accepted | `the_open_document_follows_a_renamed_folder` fails with `current` taken out of the paths that follow. Probe with the document `p/f/a.md` in write mode and the renames `p` to `q`, `q/f` to `q/h`, `q/h` back to `q/f` and `q` back to `p` (a parent, a nested folder, a rename back): after each, `current` and the editor name the same file, and `info::note` has the document. The drop of an open has no words and no test, and `as_is` has no test: B4B-262. |
| B4B-244 | d38b4204: tests `a_note_in_a_renamed_folder_stays_in_the_library`, `a_rename_of_a_folder_that_holds_a_waiting_tree_move_waits` and `the_jumps_of_a_file_in_a_renamed_folder_follow_it` | a critic with a new context that did not write the fix | accepted | Each test fails on the mutant of the finding: no follow of the extra files in `moved_inside` (the first, on real files); `meets` with only `path.starts_with(name)` (the second); the jumps moved only for the whole name (the third). The tests name their requirements, keep their files in folders of their own, and clean them up first. |
| B4B-245 | d38b4204: when a file operation of the tree waits, `file_op` sends `FilesMsg::AskAgain`, and the library opens the last question that got a key again (`prompt_asked`) | a critic with a new context that did not write the fix | rejected | The typed name is kept: the test passes, and fails with the `AskAgain` taken out. Each `Effect::Do` comes from `key_prompt`, which sets `prompt_asked` first, so no older question comes back. `esc` on the question that opened again closes it, and the words then show; a second `enter` while the move waits opens it again. Rejected for B4B-261: while the question is open, it takes the place of the status bar, so the words of the wait never show, and `enter` seems to do nothing. |
| B4B-260 | - | - | - | New in the fix review of d38b4204. |
| B4B-261 | - | - | - | New in the fix review of d38b4204. |
| B4B-262 | - | - | - | New in the fix review of d38b4204. |
| B4B-250 | 5d78a372: `lock_of` takes the git folder from the `gitdir:` line of a `.git` file, relative to the repo, and needs that folder to exist; test `the_step_finds_the_lock_where_the_git_file_points` | a critic with a new context that did not write the fix | accepted | The test fails on a hand mutant with `lock_of` back to `repo.join(".git")` (at the linked worktree). Probes with git 2.52 (a temporary test, removed), each with the lock in place: a `.git` file with a relative path, a linked worktree made with `worktree.useRelativePaths`, a submodule form (`gitdir: ../.git/modules/sub`) and a `.git` file with no end of line each get the step with the resolved lock. A path with trailing spaces and CRLF, `gitdir:` with no space and a missing target are refused by git itself as "not a git repository" or "invalid gitfile format", and zendo adds no step. In a linked worktree the lock of the index is in its own git folder (`.git/worktrees/<name>`), not in the common folder: with `.git/index.lock` of the main checkout in place, `git add` in the worktree works. `may_leave_lock` sees the worktree, so the record of a killed git goes to `<gitdir>/zendo/killed-lock` of that worktree. A hand mutant that takes the path of the `gitdir:` line as it is (`PathBuf::from`), not from the repo, survives all tests of `setup::`: both forms of the test write absolute paths (B4B-270). |
| B4B-251 | 5d78a372: test `the_step_finds_the_lock_by_each_form_of_its_path` runs git in the notes repo through a link (git names the resolved path) and gives `with_step` a failure with the path as given | a critic with a new context that did not write the fix | accepted | The test fails on each hand mutant of the finding, each restored: `[&real]` only (at the failure with the path as given) and `[&lock]` only (at the failure of git through the link). It keeps its files in a folder of its own, which it removes first, and names NOTESREP-16. |
| B4B-270 | - | - | - | New in the fix review of 5d78a372. |
| B4B-245 | 906f601d: `AskAgain` carries why the operation waits, and the question opens again with the typed name and those words | a critic with a new context that did not write the fix | accepted | `a_question_whose_operation_waits_stays_open_with_its_name` passes. Probe (a temporary test, removed): while the rename of `f` to `g` waits, `enter` on the question with `docs/notes/f/n` sends no file command and keeps the name; a second `enter` while it still waits does the same and shows the words again. After the answer of the move, `enter` sends the `Make`. The words stay after that answer, and the typed path does not follow the rename: B4B-281. |
| B4B-260 | 906f601d: `held_after` takes the held moves after the refused one in the order of the asks, each that leaves the name where the one before it goes | a critic with a new context that did not write the fix | accepted | `a_refused_title_move_takes_back_each_move_after_it` passes (20 rounds on real files) and fails with `held_after` back to the code of d38b4204 ("run 0: a move still waits"). Probes at the core (a temporary test, removed), with the note open and a save of `a.md` typed while the moves were held: four moves there and back, the first refused with "permission denied" and with "No such file or directory (os error 2)": nothing waits, the editor and `current` are `a.md`, the held save goes as `WriteNote` of `a.md`, and the status bar says "rename failed: …" with the reason. Chains with the first answers done and a later one refused (`a`→`b`→`a`→`b`→`a` with the second refused; `a`→`b`→`c`→`a`→`b`→`d` with the third refused; the cycle `a`→`b`→`c`→`a`→`b` with the first refused): nothing waits, and the note ends at the name of the last move that was done. A title move comes only from a new title, not from each save, so the take-back starts no loop. |
| B4B-261 | 906f601d: `draw_file_prompt` shows the words of the wait and "esc cancel" in place of the keys until the next key; the test reads the drawn last row | a critic with a new context that did not write the fix | accepted | The test fails with the words not drawn (`prompt_waits` replaced by none). At 160 columns the row is "NEW FILE   docs/notes/f/n    the move of /r/docs/notes/f waits: try again in a moment   esc cancel"; after `left` it is "… enter ok   esc cancel". New: at 80 columns the words and "esc cancel" are cut (B4B-280); the words stay after the move ends (B4B-281); no test holds their end at the next key (B4B-285). |
| B4B-262 | 906f601d: `moved_inside` gives the open under the old folder to `open_moved`, which asks it again under the new name with a new ticket, the same start and the same write mode; `Files::done` returns a list of effects | a critic with a new context that did not write the fix | accepted | `an_open_under_a_renamed_folder_goes_on_under_the_new_name` fails with the open dropped in `open_moved`; `the_note_of_a_spec_task_follows_a_renamed_folder` fails with `as_is` taken out of the paths that follow the folder. Probes (temporary tests, removed): renames `f` to `g`, `g` to `h` and `h` back to `f` while the open waits give tickets 2, 3 and 4 under each name, and write mode stays. A late answer of the old ticket under the old name is not taken. A delete of the folder `f` does not drop the open of `f/b.md`: its refused answer shows `f/b.md` with "b.md: No such file or directory (os error 2)" (FAIL-6). New: a rename of the single file still drops the open (B4B-282, older); the place of the open is lost (B4B-283); a late refusal after a rename back shows false words (B4B-284); write mode and the start time have no test (B4B-285). |
| B4B-280 | - | - | - | New in the fix review of 906f601d. |
| B4B-281 | - | - | - | New in the fix review of 906f601d. |
| B4B-282 | - | - | - | New in the fix review of 906f601d. |
| B4B-283 | - | - | - | New in the fix review of 906f601d. |
| B4B-284 | - | - | - | New in the fix review of 906f601d. |
| B4B-285 | - | - | - | New in the fix review of 906f601d. |
| B4B-270 | d67bdb3c: test `the_step_finds_the_lock_where_the_git_file_points` adds a folder `rel` whose `.git` file holds `gitdir: ../sep.git` | a critic with a new context that did not write the fix | accepted | The test fails on the hand mutant of the finding, `lock_of` with `PathBuf::from(d.trim())`, at the case `rel`: "Unable to create '…/sep.git/index.lock'" with no step. On d67bdb3c the test passes, and so do all 326 tests of `setup::`. The relative path is read from the folder of the `.git` file, as git reads it; the folder of the process (the root of the crate) has no `../sep.git`, so the mutant cannot pass by chance. The test keeps its files in a folder of its own and names NOTESREP-16. |
| B4B-290 | - | - | - | New in the fix review of d67bdb3c. |
| B4B-290 | 67f6dde7: the message of the first assertion of `saved_tabs` says that the state file lacks the last tabs of the model, names both causes (no save asked after the last change, or a failed write of the state, FAIL-1), asserts none, and shows the status bar; the doc comment says the same | a critic with a new context that did not write the fix | accepted | The hand mutant of the finding, no `keep_tabs` in `rename_session_docs` (restored), fails `a_rename_in_zendo_changes_the_path_of_its_tab` at this assertion with "the state file lacks the last tabs of the model: the last change asked for no save, or the write of the state failed (FAIL-1); the status bar: Some(("renamed to docs/z.md", …))": the message states what the test sees, and the status bar tells the reader which cause it is. The save carries `app.state.text()` when it is asked, so a save asked before the change of the tabs also gives this result; it falls under "asked for no save" after the last change. A probe mutant that moves `rename_session_docs` after the saves of `keys_moved` passes all 28 tests: a later save of the same step writes the tabs. The comparison and the check after the restart are unchanged. |
| B4B-280 | 90e8fc1e: `draw_file_prompt` shows "esc cancel" before the words, which are short ("waits for docs/notes/f") | a critic with a new context that did not write the fix | accepted | `a_question_whose_operation_waits_stays_open_with_its_name` passes, and fails with the long words and their old place back (at 80 columns). Rows drawn in a probe (a temporary test, removed): 80 columns "NEW FILE   docs/notes/f/n    esc cancel   waits for docs/notes/f"; 60 columns "… esc cancel   waits for docs/"; 40 columns "… docs/notes/f/n    esc canc", where the typed path itself fills the line, as with the keys "enter ok". The words are cut first. No test holds the order: with the words before "esc cancel" again all tests of the library pass (B4B-313). |
| B4B-281 | 90e8fc1e: `files_apply::prompt_waits` shows the words only while the move waits; `FilesMsg::PromptMoved` takes the paths of the question to the new name | a critic with a new context that did not write the fix | rejected | The case of the finding is fixed: `a_question_that_waits_follows_the_rename_that_it_waits_for` passes and fails with the `PromptMoved` of `file_moved` taken out; `a_question_that_waits_says_nothing_of_a_refused_rename` fails with the check of the waiting move taken out of `prompt_waits`. Probes (temporary tests, removed): a rename of the parent `docs/notes` to `docs/n2` takes a move question to `docs/n2/f/a.md` and `docs/n2/f`; `esc` after the follow closes the question with no command. Rejected for two defects that the follow adds: a typed name equal to the moved path becomes the new name, which exists (B4B-310), and the cursor jumps to the end of the path (B4B-311). |
| B4B-282 | 90e8fc1e: `Files::done` calls `open_moved` with the new name of the moved file | a critic with a new context that did not write the fix | rejected | `an_open_under_a_renamed_folder_goes_on_under_the_new_name` passes, and fails at its second round (`g/b.md` to `g/c.md`) with the result of the new `open_moved` dropped. The open of the file can never be the shown document (`Files::open` drops an open of the current one), so the follow replaces no document with unsaved text. Rejected for a defect that the order of the calls adds: the open of the note of a spec task loses `as_is` (B4B-312). |
| B4B-283 | 90e8fc1e: `open_moved` keeps `place` | a critic with a new context that did not write the fix | accepted | The test checks `Place::Line(7)` after a folder rename and after a file rename, and fails with `self.place = place` taken out. |
| B4B-284 | 90e8fc1e: `open_refused` flashes only when the open took the ticket | a critic with a new context that did not write the fix | accepted | `a_late_refusal_of_an_earlier_open_says_nothing` passes, and fails with the new guard taken out. With the guard made to return always, four tests of `tests/new_note.rs` fail, so the refusal of the open of now still shows (S71-21). `Opening::takes` takes no ticket of the dropped open: `open_moved` starts with no asks. |
| B4B-285 | 90e8fc1e: the tests check write mode, the start time, the place and the end of the words at a key | a critic with a new context that did not write the fix | accepted | Each hand mutant of the finding now fails a test: `o.write` false in `open_moved`, the start moved by 5 s, and no clear of `prompt_why` in `key_prompt` (at the key `up`, which changes nothing in the question). The tests name requirements, use only paths under `/r` with no files, and share no state. |
| B4B-310 | e2bab4d4: `follow_text` follows the field of a new file or folder only when the rest after the moved path starts with `/`; the folder field of a move question follows also as a whole; the name of a rename question follows while it is the name of its file | a critic with a new context that did not write the fix | accepted | `a_new_name_typed_as_the_moved_path_stays` fails with the equal path followed again and with the end `/` dropped; `the_file_of_a_question_follows_a_move` fails with no follow of the name and with no follow of the file. Probes (a temporary test, removed): a new file typed as `docs/notes/f` while `f` is renamed to `g` stays `docs/notes/f`, by the rule of the finding; `docs/notes/fo` does not follow (a string prefix with no `/` after it); `enter` on the rename question that followed sends no file command and closes it; the folder field `docs/notes/h` of a move question follows the rename of `h` to `k`. New: four parts have no test (B4B-323). |
| B4B-311 | e2bab4d4: `follow_text` computes the new place of the cursor in chars, and `set_at` takes it there with `home` and `right` actions of the field | a critic with a new context that did not write the fix | accepted | `the_cursor_keeps_its_place_in_the_typed_path` fails with the cursor left at the end and with no shift by the change of length. Probes (a temporary test, removed): multi-byte names (`docs/ñotes/fé/n` to `docs/ñotes/日本語/n`, cursor after the folder: column 14 in chars, 17 cells, and `x` lands after `日本語`); a rename that shortens the path past the cursor (`folder` to `f` with the cursor after `fold`: column 12, after `f`); the cursor after the moved part with a shorter path (column 20 to 15). The keymap is not read: the actions go by name to `Editor::line_move`, so a rebind does not change the result. New: the design of `set_at` (B4B-320); the name of a rename question still gets the cursor at its end (B4B-321); the undo of the field is still dropped, as the row of this finding said (B4B-322); the cursor inside the moved part has no test (B4B-323). |
| B4B-312 | e2bab4d4: `open_moved` takes `as_is` to the new name with the same `follow` before `open` | a critic with a new context that did not write the fix | accepted | `the_note_of_a_spec_task_that_opens_follows_its_rename` fails with the follow of `as_is` taken out of `open_moved`. `the_note_of_a_spec_task_follows_a_renamed_folder` still passes: `moved_inside` takes `as_is` first, and the `follow` of the single file then finds no match. A path cannot follow twice, since a move never puts a path inside itself. |
| B4B-313 | e2bab4d4: the waiting question is also drawn at 60 columns; tests of the file of a question that follows and of a typed path with an end `/` | a critic with a new context that did not write the fix | accepted | Each mutant of the finding now fails a test: the words before "esc cancel" (`a_question_whose_operation_waits_stays_open_with_its_name`, at 60 columns); no follow of the file of a question (`the_file_of_a_question_follows_a_move`, the move question under `docs/n2`); the end `/` dropped (`a_new_name_typed_as_the_moved_path_stays`). The tests name their requirements, use only paths under `/r` with no files, and share no state. |
| B4B-281 | e2bab4d4, with 90e8fc1e | a critic with a new context that did not write the fix | accepted | The two defects of the rejection are fixed: B4B-310 and B4B-311 are accepted above. The case of the finding still passes (`a_question_that_waits_follows_the_rename_that_it_waits_for`). |
| B4B-282 | e2bab4d4, with 90e8fc1e | a critic with a new context that did not write the fix | accepted | The defect of the rejection is fixed: B4B-312 is accepted above. `an_open_under_a_renamed_folder_goes_on_under_the_new_name` passes. |
| B4B-320 | - | - | - | New in the fix review of e2bab4d4. |
| B4B-321 | - | - | - | New in the fix review of e2bab4d4. |
| B4B-322 | - | - | - | New in the fix review of e2bab4d4. |
| B4B-323 | - | - | - | New in the fix review of e2bab4d4. |
| B4B-320 | 0ea60a98: new `Field::replace_at(text, at)`, the text and the cursor at the char `at`, at most the end, with no selection; `follow_text` uses it; `set_at`, `Key::parse` and the key event are gone | a critic with a new context that did not write the fix | accepted | `set_at`, `Key::parse` and the `KeyEvent` are gone from `file_prompt.rs`. The cursor after `replace_at` is at `at`, at most the end, with no selection and no `want_x`. Hand mutants, each restored: `replace_at` as `set` with the cursor at `at` (kills `a_replaced_text_is_one_undo_step_with_its_cursor`, `a_replaced_text_never_joins_the_typing_before_it` and `the_follow_of_a_typed_path_is_one_undo_step`); no bound at the end (kills `a_replaced_text_is_one_undo_step_with_its_cursor`, "at most the end"). Clearing the anchor at the end is an equivalent mutant: `type_str` clears it already. No other user of `Field` changes: `replace_at` is new, and `set` is as before. |
| B4B-321 | 0ea60a98: the name of a rename question follows with `replace_at` at the column of its cursor | a critic with a new context that did not write the fix | accepted | With `name.set` back, `the_file_of_a_question_follows_a_move` fails at the cursor of `bb.md` (5 against 0). |
| B4B-322 | 0ea60a98: `replace_at` commits the typing, moves the cursor to the other end of the text and commits, so that the group ends; then it selects all, types the new text and commits | a critic with a new context that did not write the fix | rejected | The case of the finding is fixed: after a follow, the first `undo` takes back the follow (cursor at the end of the change, UNDO-8), the second the typing; `redo` does both again, the last with the cursor at 7 of `docs/gg/n`. A follow to the same text records nothing. An empty field (no move of the cursor) cannot join, since the open group there is a delete. With the move of the cursor taken out, `a_replaced_text_never_joins_the_typing_before_it` fails. Rejected for two defects that the fix adds: the typing after a one-char follow joins it (B4B-330), and a tab of the new text becomes four spaces (B4B-331). |
| B4B-323 | 0ea60a98: cases for a changed name, a rename of a folder above the file, the folder of a move question, and a cursor inside the moved part | a critic with a new context that did not write the fix | accepted | Each mutant of the finding, in its own build, fails one new check: the check of the name taken out (`the_file_of_a_question_follows_a_move`, the changed name `x.md`); `rel == old` taken out (the same test, the rename above the file); `whole` false for a move question (the same test, `docs/notes/k`); the cursor inside the moved part at column 0 (`the_cursor_keeps_its_place_in_the_typed_path`, column 12). |
| B4B-330 | - | - | - | New in the fix review of 0ea60a98. |
| B4B-331 | - | - | - | New in the fix review of 0ea60a98. |
| B4B-322 | 850dfa0d: `replace_at` commits the typing, ends its group with the new `Editor::end_group`, puts the new text in with `Editor::set_text`, commits it and ends its group again | a critic with a new context that did not write the fix | accepted | After a follow, the first `undo` takes back the follow and the second the typing; the two defects that rejected 0ea60a98 are fixed (B4B-330, B4B-331). With the first `end_group` taken out, `a_replaced_text_never_joins_the_typing_before_it` fails at the first `undo`. Probes (a temporary test, removed): after the undo of the follow of `docs/f/n` to `docs/ff/n` the cursor is at 6, the end of the change (UNDO-8); `redo` gives `docs/ff/n` with the cursor at 7, and a key after the redo is a step of its own; a follow to the same text records nothing, and `undo` takes back the typing. `end_group` has no other caller; the note editor does not change. |
| B4B-330 | 850dfa0d: `Editor::end_group` after the commit of the new text; test `a_key_after_a_replaced_text_never_joins_it` | a critic with a new context that did not write the fix | accepted | With the second `end_group` taken out, the new test fails at the first `undo` (`docs/f/n` in place of `docs/ff/n`), and its backspace half, run alone, fails the same way. The trick of the move of the cursor is gone. A follow at the end of the typing (`docs/f` to `docs/ff`, then `x`) gives three steps: `docs/ff`, `docs/f`, `""`. A key that deletes the char before a one-char follow (`abc` to `abcd` with the cursor at 4, then `backspace`) is a step of its own. |
| B4B-331 | 850dfa0d: `replace_at` puts the text in with `Editor::set_text`; a case with a tab in `a_replaced_text_is_one_undo_step_with_its_cursor` | a critic with a new context that did not write the fix | accepted | With the select and `type_str` of 0ea60a98 back in place of `set_text`, the test fails at the tab (`x    y`). `one_line` still runs before `set_text`, so the field keeps one line: `a\r\nb\n` gives `a b`, `cd\r\n` gives `cd` with the cursor at 2, `e\rf\ng` gives `e f g`; each with one line in the editor. |

## Checks run

- Fix review of 850dfa0d, in a worktree at 850dfa0d: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8`, 3,075 passed, 8 skipped; `cargo test --doc` passed.
  `cargo nextest run -j 8 --lib` of the
  tests of `field`, `file_prompt` and `files_apply` under three builds of hand mutants, each
  restored by a copy of the file: the select and `type_str` of 0ea60a98 in place of `set_text`
  with no second `end_group` (2 failed: the tab and the key after the follow); no second
  `end_group` (1 failed, and the backspace half run alone failed); no first `end_group` (1 failed,
  `a_replaced_text_never_joins_the_typing_before_it`). Probes as a temporary test in
  `src/text/field_tests.rs`, removed: the cursor after the undo of a follow, `redo` and a key after
  it, CRLF, a lone `\r` and an end new line, a follow to the same text, a follow at the end of the
  typing, a backspace after a one-char follow. The worktree is back at a clean 850dfa0d, and
  `cargo clean` removed the build folder.
- Fix review of 0ea60a98, in a worktree at 0ea60a98: `cargo nextest run -j 8 --lib` under four
  builds of hand mutants, each restored by a copy of the file: the name of a rename question with
  `set`, the cursor inside the moved part at 0, and no move of the cursor in `replace_at` (3
  failed, one for each); the check of the name taken out, and `replace_at` as `set` (4 failed);
  `rel == old` taken out, and no bound of the cursor (2 failed); `whole` false for a move question (1 failed).
  Probes as temporary tests in `src/text/field_tests.rs`, removed: a key after a one-char follow
  (B4B-330), undo and redo with the cursor, an empty field, a follow to the same text, a tab
  (B4B-331). The worktree is back at a clean 0ea60a98, and `cargo clean` removed the build folder.
- Fix review of e2bab4d4, in the worktree at e2bab4d4: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8`, 3,029 passed, 8 skipped; `cargo test --doc` passed.
  Hand mutants, each restored: the equal path followed, the end
  `/` dropped, the cursor left at the end, no shift of the cursor, no follow of the name of a
  rename question, no follow of the file of a question, no follow of `as_is` in `open_moved`, the
  words before "esc cancel" (each killed); the check of the name of a rename question, the check
  `rel == old`, `whole` false for a move question, the cursor inside the moved part at column 0
  (all four at once survived the 2,045 tests of the library and of
  `tests/ui_flows.rs`, B4B-323). Probes as a temporary test in
  `src/core/app/files_apply_tests.rs`, removed: a path typed as the moved folder and as a prefix of
  it, multi-byte names, a rename that shortens the path before and after the cursor, the cursor of
  a rename question (B4B-321), `undo` after the follow (B4B-322), `enter` after the follow of a
  rename question, the folder field of a move question. The worktree is back at a clean e2bab4d4,
  and `cargo clean` removed the build folder.
- Fix review of 90e8fc1e, in the worktree at 90e8fc1e: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8`, 2,999 passed, 8 skipped; `cargo test --doc` passed.
  Hand mutants, each restored: the long words before "esc cancel" (killed); the words before
  "esc cancel" alone (survived, B4B-313); no check of the waiting move in `prompt_waits`, no
  `PromptMoved` in `file_moved`, the single-file `open_moved` dropped, no `place` kept, no guard
  in `open_refused`, write mode false, the start moved by 5 s, no clear of `prompt_why` (each
  killed); the guard of `open_refused` always taken (killed by four tests of `tests/new_note.rs`);
  no follow of the file of a question, no end `/` (each survived, B4B-313). Probes as temporary
  tests in `src/core/app/files_apply_tests.rs`, removed: the waiting question at 40, 60 and 80
  columns; the cursor in the middle of the typed path at the answer (B4B-311); `esc` after the
  follow; a new folder and a new file named as the moved path, and a rename question of the moved
  file (B4B-310); a rename of a parent folder with a move question open; the single-file follow of
  the note of a spec task (B4B-312). The worktree is back at a clean 90e8fc1e, and `cargo clean`
  removed the build folder.
- Fix review of 67f6dde7, in the worktree at 67f6dde7: `cargo nextest run -j 8 --test doc_tabs`,
  28 passed. Hand mutants, each restored: no `keep_tabs` in `rename_session_docs` (killed by
  `saved_tabs`, with the new message); `rename_session_docs` after the saves of `keys_moved`
  (survived: a later save of the step writes the tabs). The worktree is back at a clean
  67f6dde7, and `cargo clean` removed the build folder.
- Fix review of 906f601d, in the worktree at 906f601d: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib`, 1,978 passed. Hand mutants, each restored:
  `held_after` back to the code of d38b4204, the words of the wait not drawn, the open dropped in
  `open_moved`, `as_is` out of `moved_inside` (each killed); no clear of `prompt_why` in
  `key_prompt`, write mode not kept, the start time moved (each survived, B4B-285). Probes as
  temporary tests in `src/core/app/files_apply_tests.rs`, removed: the question at 160, 100, 80,
  60 and 40 columns, a second `enter`, `left` and `enter` after the move (B4B-280, B4B-281);
  refusals of a title move for "permission denied" and a vanished file with a held save; three
  chains with a later move refused; a rename of the single file that opens (B4B-282); renames of
  the folder there and back with a place and write mode (B4B-283), and a late refusal (B4B-284);
  a delete of the folder of the open. The worktree is back at a clean 906f601d, and `cargo clean`
  removed the build folder.
- Fix review of d67bdb3c, in the worktree at d67bdb3c: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::`, 328 passed; `doc_tabs` and
  `user_data_writes`, 35 passed. Hand mutants, each restored: the path of the `gitdir:` line as it
  is in `lock_of` (killed, at the case `rel`); in the core, the save of the recent files before the
  rename of the tabs, and no save in `rename_recent` (both survive `doc_tabs`: a later save of the
  same step writes the state); no `keep_tabs` in `rename_session_docs` (killed by `saved_tabs`
  with the wrong cause, B4B-290). The worktree is back at a clean d67bdb3c, and `cargo clean`
  removed the build folder.
- Fix review of 5d78a372, in the worktree at 5d78a372: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::`, 326 passed. Hand mutants, each
  restored: `lock_of` back to `.git` alone, `[&real]` only, `[&lock]` only (each killed), the
  path of the `gitdir:` line not joined to the repo (survived; the probe holds it). Probes as a
  temporary test in `src/setup/sync/git_tests.rs`, removed: relative, trailing-space, CRLF and
  missing `gitdir:` paths, a linked worktree with relative paths, a submodule form, and the lock of
  the main index while a worktree runs. The worktree is back at a clean 5d78a372, and `cargo clean`
  removed the build folder.
- Fix review of d38b4204, in the worktree at d38b4204: the six new tests pass. Hand mutants, each
  restored: `release` back to all held moves; `current` or `as_is` out of `moved_inside`; no
  `AskAgain` in `file_op`; no follow of the extra files; `meets` in one direction; the jumps by
  whole name; no drop of the open in `moved_inside`. Each new test fails on its mutant; with the
  last two mutants, all 1,947 tests of the library pass (B4B-262). Probes as temporary tests in
  `src/core/app/files_apply_tests.rs` and `src/runtime/exit_tests.rs`, removed: the chains of
  B4B-242, a refusal of the first of four moves on real files (B4B-260), a failure of the second,
  the renames of a parent, a nested folder and back, an open under a renamed folder, and the drawn
  status bar of a question that opens again (B4B-261). The worktree is back at a clean d38b4204,
  and `cargo clean` removed the build folder.
- Fix review of 10d6a39c, in the worktree at 10d6a39c: `cargo nextest run -j 8 --lib setup::`,
  322 passed; `user_data_writes`, `code_size` and `traceability`, 11 passed. Hand mutants, each
  restored: the English words in `with_step` (killed), no check that the lock exists (killed),
  `[&real]` only and `[&lock]` only (each survived, B4B-251). Probes as a temporary test in
  `src/setup/sync/git_tests.rs`, removed: the languages, an odd path, a link, a linked worktree and
  a `.git` file (B4B-250). The worktree is back at a clean 10d6a39c, and `cargo clean` removed the
  build folder.

- Fix review of 758d3a99, in the worktree at 758d3a99: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib`, 1,911 passed; `doc_tabs`, `code_size`,
  `traceability`, `user_data_writes`, `external_programs` and `interactivity`, 56 passed. Hand
  mutants, each restored: `rebase` back in the arm of `Followed`; no wait for the moves of the
  tree; a move of the tree that never ends; `loads_read` back to a prefix; the tabs, the recent
  files and the last documents back to whole names; `renamed` as a plain prefix (each killed);
  no follow of the extra files in `moved_inside`, `meets` in one direction, the jumps by whole
  name (each survived, B4B-244). Probes as temporary tests in `src/runtime/exit_tests.rs`,
  removed, on real files, 20 rounds each, some on a real load of the notes folder with the note
  opened in write mode: the cases in the Fix review rows of B4B-190 and B4B-220 to B4B-224, four
  title moves (B4B-242), the library after a folder rename (B4B-243), a refused new file
  (B4B-245), the normal quit and a way out. The worktree is back at a clean 758d3a99, and
  `cargo clean` removed the build folder.
- Fix review of be56e79c, in the worktree at be56e79c: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::`, 316 passed. Hand mutants of `with_step`,
  each restored: no compare of the paths, the step whenever `.git/index.lock` exists (each
  killed), no check that the lock exists (survived, B4B-241). The test of B4B-230 with
  `LC_ALL=de_DE.UTF-8` on the test process (failed, B4B-240), and git with `.git/index.lock` in
  German, French and Russian. The worktree was restored to a clean be56e79c, and `cargo clean`
  removed the build folder.

- Fix review of e11f4342, in the worktree at e11f4342: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::sync`, 74 passed; `code_size`,
  `traceability`, `user_data_writes` and `external_programs`, 12 passed. Hand mutants, each
  restored: no step in `with_env`, `free` true with no folder of processes, no check for a live
  `git` in `free` (each killed); `with_step` with no check of the words, and with no check that the
  lock exists (each survived, B4B-230). The probe of B4B-230 as a temporary test, removed. The
  worktree is back at a clean e11f4342, and `cargo clean` removed the build folder.

- Fix review of 3a2bfc2b, in the worktree at 3a2bfc2b with the `src/runtime/test_folder.rs` of
  aad12209, as the tree of the commit does not build alone: `cargo clippy --all-targets -- -D
  warnings` with no warning; `cargo nextest run -j 8 --lib`, 1,890 passed; `code_size`,
  `traceability` and `user_data_writes`, 8 passed. The 11 changed source files of 7187e731 under
  the tests of 3a2bfc2b: the 3 tests of B4B-190 and B4B-191 failed, the 2 of B4B-192 passed. Hand
  mutants, each restored: the six parts of the fix of B4B-190 (each killed), no `rebase` at the
  answer of a move of the core (survived the tests; it fixes B4B-220), `ended` with no writes that
  the lane held and no `in_folder` in the base (each killed). Probes as temporary tests in
  `src/runtime/exit_tests.rs` and `src/core/app/files_apply_tests.rs`, removed, on real files, 20
  rounds each, also on the code of 7187e731: the cases in the Fix review row of B4B-190, a folder
  renamed twice before its answer (B4B-222), a note moved into a folder that is being renamed and
  into a folder with no rename (B4B-224), a new file in a folder that is being renamed (B4B-221),
  title moves there, back and there again (B4B-220), the tabs after a folder rename (B4B-223), the
  normal quit and a way out. The worktree is back at a clean 3a2bfc2b, and `cargo clean` removed
  the build folder.
- Fix review of 859e0c7a, in the worktree at 859e0c7a: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::sync`, 68 passed; `code_size`,
  `traceability`, `user_data_writes` and `external_programs`, 11 passed. The sync code of 0ac2c112
  under the tests of 859e0c7a: 3 of the 4 new tests failed; `a_lock_that_zendo_did_not_make_stays`
  passed, as 0ac2c112 deletes no lock. The A4 items: the conflict is told at each interval
  (`each_interval_of_a_conflict_tells_it_again`; the label stays in the status, and only a late
  agent or a flash covers it); the lock of a git that zendo ended goes at the next interval, also
  after a restart; a lock that changed, was made again, or got a new time stays and fails the
  commit with its name; the pid of the record is not used; two zendo processes clear the record
  only under the sync lock; a lock of the user during a fetch that zendo ended is deleted
  (B4B-201). Probes as temporary tests in `src/setup/sync/land_tests.rs`, `git_tests.rs` and
  `mod_tests.rs`, removed: the end of a stopped pull with no remote and the remote back, with no
  edit, with an edit after the end, with an edit before it, with and without the mark, also on
  0ac2c112 (B4B-200); a second process that holds the sync lock; the race of B4B-1 for 25 s;
  `cargo test --lib setup::sync` 20 times under load. The worktree is back at a clean 859e0c7a,
  and `cargo clean` removed the build folder.

- Fix review of 7187e731, in the worktree at 7187e731: `cargo clippy --all-targets -- -D warnings`
  with no warning; the new tests with `--stress-count 20`, 20 of 20; the code of 13558c32 under the
  tests of 7187e731: the 5 new tests failed. Hand mutants, each restored: `Placed::real` and
  `Writes::renamed` back to whole names (each killed by 2 tests), the routing of `save` taken back
  (killed by 2 tests), no `in_folder` in the base (survived), no held writes of the lane in `ended`
  (survived the whole suite, 2,810 tests; B4B-192). Probes as temporary tests in
  `src/runtime/exit_tests.rs`, removed, on real files, 20 rounds each, also on the code of
  13558c32: saves of the old and the new name during a file move, a nested folder rename, a rename
  of a folder back, two notes in one folder, chains of two and three file and folder moves, a
  refused move, a move that never answers, a slow write, renames of the tree with and without a
  title move (B4B-190), the normal quit and a way out. The worktree is back at a clean 7187e731,
  and `cargo clean` removed the build folder.
- Fix review of 0ac2c112, in the worktree at 0ac2c112: `cargo nextest run -j 8 --lib setup::sync`,
  64 passed; `cargo test --lib setup::sync` in one process, 20 runs at 0ac2c112 (20 passed), 20
  with the `lock.rs` of 0e182f71 (20 failed), 20 with that `lock.rs` and an explicit unlock (20
  passed); under a busy loop on each core with `--test-threads=128`, 18 runs each of the retry (3
  failed) and of the explicit unlock (0 failed). The `conflict.rs` of 0e182f71 under the tests of
  0ac2c112: both new tests failed; hand mutants (no `end_pull` in `recheck`, no `pulling(None)` in
  `no_remote`) each killed by its test. Probes as temporary tests in
  `src/setup/sync/land_tests.rs` and `src/setup/sync/mod_tests.rs`, removed: the offline end and
  the end with no remote beside a stopped pull, the remote back with the same and with a newer
  commit of the other machine (B4B-180, also on 0e182f71), an edit on top of a landed note offline,
  a second process that holds the sync lock, and the race of B4B-1 for 25 s. The worktree is back
  at a clean 0ac2c112, and `cargo clean` removed the build folder.
- Fix review of 13558c32, in the worktree at 13558c32: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib`, 1,840 passed; `code_size`, `traceability` and
  `user_data_writes`, 7 passed. The race test with `--stress-count 20`, 20 of 20. The code of
  a8a17e64 (`exit.rs`, `executor_late.rs`) under the tests of 13558c32: the tests of B4B-150 and
  B4B-151 failed, the test of B4B-152 passed. Hand mutants, each restored: no remap in `save`
  (killed by the race test), no `drained` after a stopped round (killed), the held moves read after
  the drain (killed). Probes as temporary tests in `src/runtime/exit_tests.rs`, removed, on real
  files, 20 rounds each, also on the docs code of a8a17e64: saves of both names during one move,
  during two chained moves (also with a held save first), during a folder rename and a chain of two
  folder renames, with the move refused, and with a move that never answers (B4B-170 to B4B-173);
  a late move that does not end, timed. The worktree is back at a clean 13558c32, and
  `cargo clean` removed the build folder.
- Fix review of 0e182f71, in the worktree at 0e182f71: `cargo nextest run -j 8 --lib setup::sync`,
  62 passed. The sync code of ae9f0136 (`conflict.rs`, `git.rs`, `pull.rs`, `syncer.rs`) under the
  tests of 0e182f71: the 3 new tests failed. Probes as temporary tests in
  `src/setup/sync/land_tests.rs`, removed, with a `git` on the `PATH` of the test that fails one
  step once or moves the ref: a failed `for-each-ref`, a failed read of the tree of the ref, and a
  ref moved between the read and the update, each with `git gc --prune=now` (B4B-130); the remote
  removed with the note still different, then added again with an edit; offline with the note still
  different; an offline end and a newer remote; a mark of a stopped pull with no remote and offline,
  also on the sync code of ae9f0136 and online as a control (B4B-160); the race of B4B-1 with
  merges for 25 s. Under `cargo test`, which runs the tests as threads of one process, tests of
  `setup::sync` fail at random, also older ones (`a_note_changed_here_and_there_stops_the_sync`);
  under nextest each passes. The worktree is back at a clean 0e182f71, and `cargo clean` removed
  the build folder.
- Fix review of a8a17e64, in the worktree at a8a17e64: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib runtime::`, 250 passed. The code of 5eeb313b
  (`exit.rs`, `executor.rs`) under the tests of a8a17e64: 2 failed, 45 passed. Hand mutants against
  the 46 tests of `runtime::exit`, each restored: `way_out_words` with `&[]`, no check of the time
  in `do_late`, one round, and only writes in `of_files` (each killed); the held moves read after
  the drain (survived, B4B-152); the result of `settle` in `do_late` ignored (survived; the next
  time check stops the move). Probes as
  temporary tests in `src/runtime/exit_tests.rs`, removed, on real files through `way_out`, each
  against the same steps done in the normal way: chains of two, three and four moves with saves of
  each name; a rename of a folder in a chain; a late refusal; a late write that fails; a late move
  that does not answer, timed (B4B-150); a round that the limit stops (B4B-151); a move and a save
  released in one round beside a slow write (B4B-152). The worktree is back at a clean a8a17e64,
  and `cargo clean` removed the build folder.
- Fix review of 5eeb313b, in the worktree at 5eeb313b: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib`, 1,830 passed; `code_size`, `traceability` and
  `user_data_writes`, 7 passed. The four files of the fix at 7b47ff3f under the new tests: the 3
  new tests failed, the other 40 tests of `runtime::exit` passed. Hand mutants against the 43
  tests of `runtime::exit`, each restored, each survived (B4B-140): no paths that did not go in
  the words; no check of the time in `late_writes`; one round. Probes as temporary tests in
  `src/runtime/exit_tests.rs`, removed, on real files through `way_out`: three chained moves with a
  save of the last name, and of the middle and the last name (B4B-141); two saves released in the
  drain; the same beside a write that never ends, timed; a released write that fails; a released
  write that never ends, timed; a released write whose answer is a change from outside. The
  worktree is back at a clean 5eeb313b, and `cargo clean` removed the build folder.
- Fix review of ae9f0136, in the worktree at ae9f0136: `cargo nextest run -j 8 --lib setup::sync`,
  59 passed; `code_size`, `traceability`, `user_data_writes` and `external_programs`, 10 passed.
  The sync code of b7ac3315 under the tests of ae9f0136: 4 failed
  (`a_conflict_keeps_the_text_of_this_machine`,
  `a_conflict_on_a_name_that_is_not_utf8_has_working_steps`,
  `a_conflict_stays_offline_and_after_a_restart`, and
  `a_note_deleted_there_and_edited_here_ends_with_a_delete` by its words only), 55 passed. Probes
  as temporary tests in `src/setup/sync/land_tests.rs`, removed: two conflicts on one note and
  `git gc --prune=now` (B4B-110); ten names and deletes on both sides through `sh -c` (B4B-101); the
  exit, a restart and no remote during a conflict (B4B-111, B4B-131); a conflict ended by hand; the
  edits of a note during a conflict (the growth of the ref); a stop at each git step of the
  conflict and at the end of a conflict, with a `git` on the `PATH` of the test that fails one step
  once (B4B-130); a 1 MB note written in place every 10 ms in an open conflict for 10 s, and beside
  pulls and merges for 25 s, twice. The worktree is back at a clean ae9f0136, and `cargo clean`
  removed the build folder.
- Fix review of 7b47ff3f, in the worktree at 7b47ff3f: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib`, 1,824 passed; `code_size`, `traceability` and
  `user_data_writes`, 7 passed. The six files of the fix at b7ac3315 (the same as at d02ee04c) under
  the new tests: 6 of 7 failed; `a_way_out_names_a_sent_move_that_did_not_end` passed, as the code
  was right. Hand mutants against the 40 tests of `runtime::exit`, each restored, and each killed
  by one test: `moves_of(app, None)` after the drain; no filter of the held moves after the drain;
  no base from `source_of`; no second hold in `writes_back`; no filter of the held paths in
  `given_up`. Probes as temporary tests in `src/runtime/exit_tests.rs`, removed, on real files, also
  on the code of b7ac3315 as a control: a way out with a refused first move and a held save, and
  with the held move done in the drain (B4B-120); three chained moves with saves of the middle and
  the last name; the same with the last move refused by a file of another program; two saves held
  behind one move, with the first move done and refused; a refused rename of a folder; saves of the
  source name and of the old name; a refused second move with its answer before the quit; a save of
  the old name after a save of the last name (the later save meets a file that the held save has not
  written yet, and its text goes to `c.md~~`; on b7ac3315 its text goes to `c.md~~` too, older and
  outside this fix). On the fake disk: a first move that never answers, with a held save; a failed
  keep of the second text that a backup stopped (B4B-121). The worktree is back at a clean 7b47ff3f,
  and `cargo clean` removed the build folder.
- Fix review of b7ac3315, in the worktree at b7ac3315: `cargo nextest run -j 8 --lib setup::sync`,
  56 passed; `cargo nextest run -j 8 --lib`, 1,817 passed. The sync code of f733060a under the new
  tests: 5 failed (`a_note_changed_here_and_there_stops_the_sync`,
  `a_committed_conflict_ends_when_the_note_holds_the_other_text`,
  `a_note_deleted_there_and_edited_here_ends_with_a_delete`, `an_undo_of_a_landed_note_stays`,
  `a_commit_by_hand_of_a_landed_note_is_no_conflict`); `a_note_that_did_not_land_is_not_taken_as_landed`
  passed (B4B-112); `the_mark_names_a_note_only_after_its_write` does not build there. The test of
  B4B-103 with the stage time of 01a9dc12: failed. Probes as temporary tests in
  `src/setup/sync/land_tests.rs`, removed: a stop at each git step of a merge and a fast-forward,
  then an edit or an undo of a landed note; a mark as a kill between two writes leaves it, and with
  a part of a name; a conflict with saves in place, the exit, an offline interval, and a restart
  (B4B-111); the step of the message through `sh -c` for 12 names and two deleted notes, and with
  a second note deleted remotely (B4B-101); an edit that is not committed in a conflict, on
  b7ac3315 and on f733060a (B4B-110); a 1 MB note written in place every 10 ms beside pulls and
  merges for 25 s, twice. The worktree is back at a clean b7ac3315, and `cargo clean` removed the
  build folder.
- Fix review of f733060a, in the worktree at f733060a: `cargo nextest run -j 8 --lib setup::sync`,
  50 passed. The sync code of 01a9dc12 under the new tests: 7 failed (the tests of B4B-70, B4B-71,
  B4B-72, B4B-73, the mirror time, the conflict message, and the mark with a list). Probes as
  temporary tests in `src/setup/sync/land_tests.rs`, removed: a stop at each git step of a pull
  after the landing, with a `git` on the `PATH` of the test that fails the step once, then an edit
  of a landed note; the race of B4B-1 with merges for 25 s, twice; the times of the stage copies;
  a mark as `begin` writes it, then an edit (B4B-100, also on 01a9dc12); the step of the conflict
  message through `sh -c` (B4B-101); the message done in one interval, and after a commit by hand
  while a mark waits (B4B-101, also on 01a9dc12); an undo of a landed note (B4B-104, also on
  01a9dc12). The worktree is back at a clean f733060a, and `cargo clean` removed the build folder.
- Fix review of d02ee04c, in the worktree at d02ee04c: `cargo nextest run -j 8 --lib`, 1,806
  passed. Hand mutants against the 33 tests of `runtime::exit`, each restored: the hold of
  `save` taken out (kills both tests of B4B-82); the held writes before the moves, and as
  `Out::Write` of the root (each kills the test of the exit only); `moves_of(app, change)` before
  the drain (kills `a_way_out_names_no_move_that_ended`); `moves_of(app, None)` after the drain
  (survives, B4B-96); `.take(1)` in `texts_in_no_file`, and the old words "failed" (each kills
  `a_way_out_names_each_text_that_a_backup_stopped`). Probes as temporary tests in
  `src/runtime/exit_tests.rs`, removed, on real files: three chained moves with a save of the last
  and of the middle name, two moves with saves between and after, a save of the source name, a
  chained rename of a folder (B4B-92), a refused first move with the exit and with a way out
  (B4B-90, B4B-95), a refused held move (B4B-93), a way out with a held save (B4B-91); on the fake
  disk: a quit with two texts that backups stopped (B4B-94), a way out with a sent move that never
  ends. The same probes with the hold taken out, as a control. The worktree is back at a clean
  d02ee04c, and `cargo clean` removed the build folder.
- Fix review of 01a9dc12, in the worktree at 01a9dc12: `cargo nextest run -j 8 --lib setup::sync`,
  46 passed. The sync code of 9eed8204 under the new tests: 5 failed (the tests of B4B-32, B4B-50,
  B4B-51, B4B-52 and B4B-53). Probes as temporary tests in `src/setup/sync/land_tests.rs`, removed:
  a merge with commits on both sides; a stop at each step after the landing, with a `git` on the
  `PATH` of the test that fails one step once; a pause between the check and the write of `land`
  (a temporary line, removed) with an edit in it; `git commit -a` of the user while the mark waits;
  `git clean` beside untracked notes; two workers with one sync lock for 12 s; a 1 MB note written
  in place every 10 ms beside pulls and merges for 25 s, twice; a backup and a gitlink committed by
  hand before a merge (B4B-70, also on the sync code of 9eed8204: passed there); an edit of a
  landed note after a stop (B4B-71, also on 9eed8204 with the stop at `rebase`: the same conflict);
  a global ignore of `*~` (B4B-72); a save of the same size in the same second (B4B-73). The
  worktree is back at a clean 01a9dc12, and `cargo clean` removed the build folder.
- Fix review of 9eed8204, in the worktree at 9eed8204: `cargo nextest run -j 8 --lib setup::sync`,
  43 passed. The sync code of 77df779d under the new tests: 8 failed (the seven new or changed
  tests of B4B-30, B4B-31, B4B-32 and B4B-33, and the test of the waiting backup of a pull). Probes
  as temporary tests in `src/setup/sync/land_tests.rs`, removed: notes landed beside a held note,
  then a second remote edit (B4B-50, in two folders); a link that became a file, short and of
  8,800 bytes, and a file that became a link (B4B-51); a reset of the user over a pulled note of
  another folder (B4B-52); a mark with a rebase of the user (B4B-53); B4B-51 and B4B-52 also on
  the sync code of 77df779d, with the same result. Probes with no defect: an edit between `land`
  and the rebase, deletes on either side, a force-push, two workers with one sync lock, and a 1 MB
  note written in place beside commits and pulls for 25 s, twice. The worktree is back at a clean
  9eed8204, and `cargo clean` removed the build folder.
- Fix review of 24b7bedc, in the worktree at 24b7bedc: `cargo nextest run -j 8 --lib`, 1,801
  passed. Hand mutants against the way-out tests, each restored: the moves read after the drain
  (kills `a_way_out_names_a_held_move_that_it_did_not_do`); `NotePlaced` dropped from the drain
  (kills `a_way_out_follows_a_new_note_to_its_free_name`); `Backup` dropped, and no
  `text_in_no_file` in `way_out_words` (each kills `a_way_out_names_a_write_that_a_backup_stopped`).
  Probes as temporary tests in `src/runtime/exit_tests.rs`, removed: three chained moves, two
  chained renames of a folder, a move and a save of the moved note, two moves and a save (B4B-82,
  also through `exit`), all on real files; two writes stopped by backups (B4B-81); a move that ended
  and a write that never ends (B4B-80). The worktree is back at a clean 24b7bedc, and `cargo clean`
  removed the build folder.
- Fix review of 9b778114, in the worktree at 9b778114: library, `decoration` and `handoff` tests,
  1,815 passed. Hand mutants against the way-out tests, each restored: `given_up` in place of
  `way_out_words` (kills `a_way_out_names_a_write_that_failed`); the moves read after the drain
  and no filter (kills `a_way_out_names_a_held_move_that_it_did_not_do`); each of the two alone
  (survives). Probes as temporary tests in `src/runtime/exit_tests.rs`, removed: a new note on a
  taken name and a write that a waiting backup stops (B4B-60), each also with its answer added to
  the filter as a control. The worktree is back at a clean 9b778114, and `cargo clean` removed the
  build folder.
- Fix review of d1d4d310, in the worktree at d1d4d310: the new tests of the commit pass. Hand
  mutants, each restored: the drain with `.take(0)` (kills both way-out tests with text), the guard
  of the quit set to `true` (kills `a_way_out_after_the_quit_saves_no_second_time`), the save step
  set to `if false` (kills `a_way_out_with_no_exit_writes_the_text_that_waits`). Probes as
  temporary tests in `src/runtime/exit_tests.rs`, removed: a failed write of a way out (B4B-40), and
  two chained moves on real files (B4B-41), each also with the drain taken out as a control. The
  worktree is back at a clean d1d4d310, and `cargo clean` removed the build folder.
- Fix review of 77df779d, in the worktree at 77df779d: `cargo nextest run -j 8 --lib setup::sync`,
  38 passed. The loop test for 25 s, twice. The four new tests of `git_tests.rs` on the sync code
  of 30c2747b: 4 failed. Probes as temporary tests in `src/setup/sync/land_tests.rs`, removed: a
  reset of the user (B4B-30), a rebase of the stage left halfway (B4B-30), a commit of the user and
  a save (B4B-31), `git status` and a commit of the user while a note waits (B4B-32), a note with a
  waiting backup (B4B-33), and the controls with no defect. The worktree is back at a clean
  77df779d, and `cargo clean` removed the build folder.

- Fix review of 00f4c4ed, in the worktree at 00f4c4ed: `cargo nextest run -j 8 --no-fail-fast`,
  2715 passed, 8 skipped. Probes as temporary tests in `src/runtime/exit_tests.rs`, removed: the
  result of a way out with text (B4B-20), and a way out after a quit (B4B-21). Hand mutants, each
  restored: `telemetry.finish()` in `Services::finish` (killed), the reaped-pid guard (killed). The
  worktree is back at a clean 00f4c4ed.
- `cargo nextest run -j 8 --no-fail-fast` on 3f9d860f: 2692 tests run, 2691 passed, 1 failed
  (`zendo::responsiveness every_action_gets_a_time`, B4B-4), 8 skipped.
- Probes as temporary tests, removed after the run: the way out (B4B-2) and its control, the limit
  of `finish` (B4B-3), and the sync beside a write in place (B4B-1, notes of 8 KB and 1 MB). A shell
  loop of `git add -A` and `git status` beside a write in place of 8 KB and 1 MB with `O_TRUNC`
  (B4B-1).
- Hand mutants, each against all tests of `--lib`. Killed: no `settle` in the lane before an ordered
  command; no stay of `leave` after a failed write; no `WritesEnded`; `Writer::pending` always none;
  no check of a waiting backup in `over`; no wait in `Sessions::finish`; the temporary files of a
  write as a change; a gone writer that does not wake the loop; no `give_up` at the end of the exit;
  `replace` with the base of the new request; one number in the failed range; `Drawn` twice; no due
  time for the minute of the digest; music tells of an old start. Survived: the reaped-pid guard
  (B4B-5); `Hold::EachWrite` without the check of the way back in `serve` (the `Tty` checks it on
  each write, so the mutant does almost nothing); `always` of a look of the core (the look number
  makes each answer new); the words about the backup when only the core names a write that runs
  (only the text of a message).
- The worktree is back at a clean 3f9d860f, and `cargo clean` removed the build folder.
