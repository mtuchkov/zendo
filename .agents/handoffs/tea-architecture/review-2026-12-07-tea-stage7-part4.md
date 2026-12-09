---
status: "completed"
date: "2026-12-07"
scope: "branch tea-architecture, plan item 7.2b (the conflict, its two versions and the recovery of name~~): bb4f1d28 (parent 8b94621b)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 7.2b, a conflict keeps both versions and asks which stays

The review covers bb4f1d28. The commit finds a conflict when a load or a refused save brings a
change from outside that meets the unsaved text (`conflicts::meet`), writes the text of zendo into
a new `name~~` (`Locked::keep_beside`), asks " two versions " (`y` keeps `name~~`, `n` keeps the
file, `esc` later), holds the writes of the path while the backup waits (`Writes::held`), runs the
backup commands in the queue of the path (`Cmd::Reconcile`), sends the choice with the hashes of
what the question showed (WRITE-29), and reconciles at each look the backups with a changed stamp
(WRITE-23, WRITE-28). The checks pass, the disk steps of the keep and of the two choices lose no
version at any stop, and `meet` finds every pair of changes of one line in an exhaustive probe.
The review found these problems:

- High: a keep that fails holds the writes of the file for the rest of the run, with no question
  and no backup (S74-1); a backup that goes with no choice in this zendo (deleted by hand, or `n`
  in a second zendo, or a stale question answered `n`) makes zendo write its text over the version
  from outside, which then no file holds (S74-2).
- Medium: the text saved while the question waits leaves the document at a choice, silently
  (S74-3); `meet` lets OT break a line (S74-4) and asks far too often (S74-5); the quit drops the
  held text after 2 s (S74-6); a rename or a move of a held file hides the backup for good (S74-7).
- Low: the words for a backup of unknown origin (S74-8), a question that a small screen cuts
  (S74-9), a silent hold with no valid version (S74-10), a sleep in `try_lock` (S74-11), answers that
  take no click (S74-12), surviving mutants (S74-13).

## Scope

Reviewed: the whole diff of bb4f1d28: `src/atomic/{backup,lock,in_place}.rs` and
`backup_tests.rs`; `src/core/app/{conflicts,conflicts_text,conflict,writes,writes_msg,cmd,msg,
input,overlays,step,files,files_disk}.rs` and their tests; `src/core/docs.rs`,
`src/core/docs/backups.rs`; `src/core/editor/writer_active.rs`, `src/text/editor/history.rs`;
`src/core/ui/{layers,overlays}.rs`; `src/docs/disk.rs`; `src/runtime/{perform_backup,perform_files,
writer,executor,guard,lane,perform}.rs` and their tests; `tests/write_conflicts.rs`; the keymaps;
ADR 0029; `write-conflicts.md`, `file-writes.md` (WRITE-7, WRITE-23, WRITE-24), `failures.md`; the
plan entries "7.2 split" and "7.2b done" with C72-1 to C72-7. Also read: `src/tui/mod.rs` (the
exit), `src/core/app/cli.rs` (`writes_done`), `src/core/app/mouse.rs`, `src/runtime/writer.rs`
(`replace`).

Not reviewed: WRITE-20 beyond the lines that can be lost (7.2d); the book; `src/tea_demo`; a real
TUI run.

Probes, all outside the commit and removed after the review:

- `zz_probe_s74_tests.rs` (in `writes.rs`): an exhaustive run of `meet` and `merge` over a base of
  5 distinct lines and every pair of edits with one or two line operations on each side (replace,
  delete, append in the line, insert a line; 46,656 pairs); a run over bases with repeated lines;
  single cases. Results in S74-4 and S74-5; no pair that changes one line on both sides passes as
  no meet, and no merge without a meet loses a new text.
- `tests/zz_probe_s74.rs` (driver, real files): P1 a keep in a read-only folder (S74-1); P2, P2b,
  P2c a backup deleted by hand, with and without a look before, and then a save and `n` (S74-2);
  P3 the file made equal to the backup after typing in the wait (S74-3); P5 two zendo on one
  repository (S74-2, S74-8); P6 `n` after typing in the wait, P8 `n` on a recovered backup after
  typing (S74-3); P9 a rename while the backup waits (S74-7); P10 three long lost lines on an
  80x24 screen: the float shows " two versions " but neither "Which version stays?" nor the answers
  (S74-9).

Checked with no finding:

- The disk steps: `keep_beside` makes a new file only (`create_new`), so a backup that is there
  stays (WRITE-30); `choose_backup` puts the bytes in place and removes the backup only after the
  file has them whole; `choose_file` removes only the backup. The tests stop at each step and find
  both versions or the chosen one whole (FAIL-7).
- WRITE-29: `perform_backup::choose` compares both hashes under the lock; a third change of the
  file while the question shows changes the stamp, the look reads the two files again, and the
  question shows them as they are (`both` keeps `later`).
- The writer queue: a `Reconcile` keeps its place; a write after it does not merge into a write
  before it (`writer.rs:89-93`); `failure` counts a held write as not written for COMMAND-7 and
  not as failed for a `Reconcile`.
- The runtime refuses a write over a waiting backup whatever the core does (`perform_files.rs:53`),
  so a write that the core sends past its hold (`Docs::outside`) writes nothing.
- Code limits: the changed files have at most 266 lines; clippy (length and cognitive complexity)
  is clean. Tests name WRITE-5, 17, 18, 19, 23, 26 to 30 and FAIL-6, 7; all are in tables.
- The look cost: two `stat` and one `canonicalize` for each backup in the notes folder and for the
  open document; only a new or changed stamp asks the runtime. A thousand backups cost a few
  milliseconds per look, off the loop.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S74-1  | high     | `src/core/app/conflicts.rs:155-157`, `:188-191` | A keep that fails leaves the file held with no backup and no question: every later save is held in silence, and the text of zendo is only in memory until the quit drops it. | WRITE-18, WRITE-26, FAIL-6 | fixed (a793de4a; fix review accepted) |
| S74-2  | high     | `src/core/docs/backups.rs:51`, `src/core/app/conflicts.rs:186`, `src/runtime/perform_backup.rs:49` | A backup that goes with no choice in this zendo makes zendo write its text over the version from outside, also after the user answered `n` ("keep the file"); the version from outside is then in no file. | WRITE-18, WRITE-29 | fixed (a793de4a; fix review accepted) |
| S74-3  | medium   | `src/core/docs/backups.rs:51-64`, `src/core/app/conflicts.rs:207-210` | The text saved while the question waits leaves the document at `n`, at any choice of a recovered backup, and at the silent choice of two equal files: the editor shows the chosen version as saved, the edits only in the undo, with no word. | WRITE-18 | fixed (a793de4a; fix review accepted) |
| S74-4  | medium   | `src/core/app/conflicts_text.rs:39-45`, `src/core/app/writes.rs:165-169` | `meet` lets pass a change at the start of a line against new lines inserted just before it, and OT breaks the line: "the first" and a new line "new" above it give "the new\nfirst". | WRITE-12, WRITE-18 | fixed (a793de4a; fix review accepted) |
| S74-5  | medium   | `src/core/app/conflicts_text.rs:72-88` | `meet` takes each side as one span from its first to its last change: a change between two changes of the other side meets them, and a deleted line meets the next line when the two lines start alike; OT could merge these with no question. | WRITE-12 | fixed (a793de4a; fix review accepted) |
| S74-6  | medium   | `src/tui/mod.rs:258`, `src/core/app/writes.rs:118-126`, `src/core/app/cli.rs:138` | A quit while a backup waits waits the full 2 s, then ends and drops the text typed and saved after the conflict, with no word (C72-1). | WRITE-7, WRITE-18 | fixed (0.140.65 behavior, requirement WRITE-34; fix review of ebe33fcc accepted) |
| S74-7  | medium   | `src/runtime/perform_files.rs:94-96`, `src/core/app/writes.rs:73-78` | A rename, a move or a delete of a file whose backup waits goes on: the backup stays at the old name, hidden; the question does not come back; the text of zendo is only in the hidden `name~~`. | WRITE-26, WRITE-18 | fixed (a793de4a; fix review accepted) |
| S74-8  | low      | `src/core/app/conflicts_text.rs:7-11`, `src/atomic/backup.rs:28-35` | Each backup not made in this run is "a write of zendo that did not end" whose `name~~` "holds the text from before the write": wrong for the conflict of a second zendo and for a part of a keep after a stop, where `y` puts a part over the whole version from outside. | WRITE-19, WRITE-23 | fixed (a793de4a; fix review accepted) |
| S74-9  | low      | `src/core/app/conflicts_text.rs:30-34` | The lost lines go whole into the question; a paragraph of a note is one line, so on a small screen the float is cut before "Which version stays?" and the answers. | WRITE-20 (part), OVERLAY-2 | fixed (a793de4a; fix review accepted) |
| S74-10 | low      | `src/core/app/conflicts.rs:206-207`, `src/core/docs.rs:165-167` | With no valid version (WRITE-27) the failure flashes once; each later save of the file is held with no word. | WRITE-27, FAIL-6 | fixed (a793de4a; fix review accepted) |
| S74-11 | low      | `src/atomic/lock.rs:134-141` | `try_lock` sleeps 20 ms after its one failed try, so each look of a file that a second zendo writes holds the queue of the path 20 ms for nothing. | WRITE-17 | fixed (a793de4a; fix review accepted) |
| S74-12 | low      | `src/core/ui/overlays.rs:234`, `src/core/app/mouse.rs:43` | The two answers look like the buttons of the other questions but take no click (C72-5). | MOUSE-3 | fixed (a793de4a; fix review accepted) |
| S74-13 | low      | `src/core/app/conflicts_tests.rs`, `src/runtime/writer_tests.rs`, `src/atomic/backup_tests.rs` | 9 of 17 own mutants survive the whole suite (see Mutations). | WRITE-23, WRITE-26, WRITE-29 | fixed (a793de4a; fix review accepted) |
| S74-14 | medium   | `src/core/app/conflicts.rs:162-164`, `:204-218`, `src/runtime/perform_backup.rs:34-37`, `src/core/docs/backups.rs:546-549` | A keep that finds a `name~~` already there counts it as the text of zendo: the question says so, and `y` puts that version into the file and then writes the text of zendo over it; the version that the user chose is in no file. | WRITE-18, WRITE-19, WRITE-29 | fixed (ac02922d; fix review accepted) |
| S74-15 | medium   | `src/text/merge3.rs:38-58` | Where a text has two equal lines next to each other, the two sides can align with different copies; hunks that only touch then both go in, and a line that both sides kept is lost with no question: a checked "TODO" against a deleted duplicate "TODO" leaves no plain "TODO". | WRITE-18, WRITE-12 | fixed (b7566102; fix review accepted) |
| S74-16 | low      | `src/text/editor/history.rs:133-138`, `src/text/ot.rs:113-124` | After a change from outside that merges by lines, the cursor can land on another line: `Op::by_lines` diffs the editor text and the merge again, and with repeated (empty) lines it deletes and inserts the typed line again; the next keys go into the wrong line. | UNDO-13 | fixed (b7566102; fix review accepted) |
| S74-17 | low      | `src/core/docs/backups.rs:582-590`, `src/core/editor/writer_active.rs:124-132` | Text typed and not saved yet (the 1.5 s before the autosave) leaves the editor at a choice that comes with no answer of a key after it: the file made equal to `name~~` outside, or the question brought back by a refused move; the editor shows the version as saved, the words only in the undo, with no word. | WRITE-18, WRITE-3 | fixed (ac02922d; fix review accepted) |
| S74-18 | low      | `src/core/docs/backups.rs`, `src/atomic/backup.rs`, `src/atomic/lock.rs`, `src/core/app/files_apply.rs`, `tests/write_conflicts.rs` | 8 of 23 own mutants of the fix survive the focused tests, among them the drop of the text that meets the version that stays (m15). | WRITE-18, WRITE-26, WRITE-30, WRITE-17 | fixed (ac02922d; fix review accepted) |
| S74-19 | low      | `docs/zendo/internals/file-writes/write-conflicts.md` (WRITE-12, lines 23-29), `docs/zendo/panes/text-input/undo-documents.md` (UNDO-13) | WRITE-12 and UNDO-13 say that OT moves the unsaved text; the code now merges by lines and asks where hunks meet, with rules that no requirement states (new lines of both sides at one place both stay, mine first; an insert right above a changed line meets, right below does not; touching hunks do not meet). | WRITE-12, UNDO-13 | fixed (2bd166bf, 7d96d8ab; fix review accepted) |
| S74-20 | medium   | `src/core/app/conflicts.rs:218-222`, `:255-260`, `src/core/docs/backups.rs:62-77` | While the question about a `name~~` that was there waits (after `esc`, or before the answer), the text of zendo is in no file; a quit ends and loses it, also the change that made the conflict, with no word, and the editor shows it as saved. | WRITE-7, WRITE-18, WRITE-19, WRITE-3 | fixed (b7566102; fix review accepted) |
| S74-21 | low      | `src/core/app/conflicts.rs:169`, `:258-259`, `:218` | A keep that failed (S74-1) and goes again with the text of a later save puts that text into `name~~`, but `kept` keeps the hash of the first text: zendo takes its own backup for one that was there, asks with the words of a second zendo or a stopped write, and after `n` asks again about the same text. | WRITE-19, WRITE-20 | fixed (b7566102; fix review accepted) |
| S74-22 | low      | `src/core/app/conflicts.rs:218-220`, `src/core/app/conflicts_text.rs:15-27` | The words of a backup that was there are wrong in three cases: a `name~~` equal to the file goes with no question, but the flash says zendo asks about it first; a `name~~` of zendo that the user changed by hand is told as one of a stopped write or another zendo; the question after `y` says that the file keeps the version from outside, but it holds the version that the user chose. | FAIL-6, WRITE-20 | fixed (b7566102; fix review accepted) |
| S74-23 | low      | `src/core/docs/backups.rs:46-49`, `:62-77`, `:98-103`, `src/core/app/conflicts.rs:221` | Mutants of the fix survive the focused tests: no `Unsaved` for a backup that was there (n2), no library update in `apart` (n4), the S74-17 branch where no write waits (n6, n6b), `apart` not called (n10); m5, m22a, m22b also survive. | WRITE-18, WRITE-3 | fixed (b7566102; fix review accepted) |
| S74-24 | medium   | `src/text/merge3.rs:119` (`anchor`), `:67`, `src/text/merge3_tests.rs` (`a_merge_is_one_that_git_makes`) | A blank line counts as an anchor between two hunks, but blank lines repeat and git slides a hunk over them: at runs of blank lines zendo merges where `git merge-file` asks (122 of 203,933 triples in the form of the editor and of `meet`), and in a few cases merges to another text (9: one blank line fewer, or a new line at another place in the run). The test with git passes by its seed. | WRITE-18, WRITE-12 | fixed (2bd166bf; fix review accepted) |
| S74-25 | low      | `src/text/ot.rs:129-147` (`of_line_edits`), `:205` (`map`), `src/text/editor/history.rs:140` | A cursor at the start of a line that both sides keep, or on such an empty line, moves onto the lines that the change from outside put right above it; the next keys go into the start of the line from outside. | UNDO-13 | fixed (e9feb4c3; fix review accepted) |
| S74-26 | low      | `src/core/app/conflict.rs:74-84`, `src/core/app/conflicts_found.rs:224-233` | After a failed keep, the quit stays open, but the save of the quit sends the keep again, and its failure replaces the message of the quit: the user reads "the next save tries again", not that a second quit leaves without the text. | WRITE-7, FAIL-6 | fixed (e9feb4c3; fix review accepted) |
| S74-27 | low      | `src/core/app/writes.rs:62`, `:98`, `:204-212`, `src/core/app/files.rs:132` | `exit_stopped` is one value for the whole exit: after the quit stayed for a text of zendo in no file, a write of another document that fails at the next quit does not keep zendo open; a write that ends between two quits clears the stop, and the next quit stays again. | WRITE-7, WRITE-3 | fixed (f9063226, e9feb4c3; fix review accepted) |
| S74-28 | low      | `src/text/merge3.rs:105-108`, `src/text/editor/history.rs:135-136`, `src/core/docs/backups.rs:74`, `:126`, `:117` | Mutants of the fix survive the focused tests: no git line count (M4), the editor back on `Op::by_lines` (M5, the fix of S74-16), `chosen: false` in `apart` and in `chosen` (M18, M13, the words of S74-22 after a choice), and m22a again. | WRITE-18, UNDO-13, FAIL-6 | fixed (e9feb4c3; fix review accepted) |
| S74-29 | low      | `src/text/merge3.rs:17-20` (`lines`), `:138-140`, ADR 0032 | With the git line count gone, a last line with no new line is the same line as one with it, while git counts it as another line: where a file has no new line at its end, zendo merges where `git merge-file` asks, and in a few cases gives another order of lines. The ADR says that the check of the anchors asks there. | WRITE-12, WRITE-18 | fixed (2bd166bf; fix review accepted) |
| S74-30 | low      | ADR 0032 (Decision, Verification), `src/text/merge3.rs` | git does not always take a shortest diff: it drops lines that are frequent in the other text (`xdl_cleanup_records`) and then asks where each shortest diff merges. "zendo asks wherever git asks" cannot hold with shortest diffs. | WRITE-18 | fixed (2bd166bf; fix review accepted) |
| S74-31 | low      | `src/text/merge3.rs:140-142` (merge from the end), `src/text/merge3_tests.rs` | The check of the merge from the end survives the focused tests (K11), though without it the merges where git asks double in an exhaustive set; `a_merge_is_one_that_git_makes` (9,000 random triples) does not find the cases of S74-24 (again). | WRITE-18 | fixed (2bd166bf; fix review accepted) |
| S74-32 | low      | `src/text/merge3.rs:69` (`any(&anchor)`), `:103-117` (`stays`) | Each line of a gap that is no anchor costs two Myers diffs over the window, and a run of equal lines has no anchor: a merge over a run of 20,000 equal lines takes 1.3 s in a release build, quadratic in the run. | WRITE-12 | fixed (2bd166bf; fix review accepted) |
| S74-33 | low      | `src/text/merge3_pairs.rs:255-257` (`kept` scans the hunks before it looks at the tables), `:162` (`Runs::of` diffs again), ADR 0032 | A text too large for the tables still costs a scan of the hunks of each side at each gap, quadratic in the hunks: release build, both sides change every third line or every other paragraph: 100,000 lines 1.5 s, 300,000 lines 13 s, and the merge asks. The ADR says that the tables bound the work. | WRITE-12 | fixed (7d96d8ab; fix review accepted) |
| S74-34 | low      | `src/text/editor/history_tests.rs:333` | The new cursor test names S74-30 (git's frequent lines); it tests the cursor claim of S74-19 (again, 2) and S74-25. | - | fixed (7d96d8ab; fix review accepted) |
| S74-35 | low      | ADR 0032 (Decision, Consequences), `src/text/merge3.rs:95`, `src/text/merge3_pairs.rs:8` | "Larger texts ask" and "a side with no tables asks at once" hold only where both sides change the chunk and differ; a large change of one side alone, or the same on both sides, merges (correctly). | - | fixed (4e5b2014; fix review accepted) |
| S74-36 | low      | `src/text/merge3.rs:22-25` (`hunks`), ADR 0032 (Decision) | The ADR and `hunks` speak of a shortest diff, but `Algorithm::Myers` of `similar` 3.2.1 limits its work as git does and gives a longer diff on hard inputs. The check of the anchors then counts fewer common lines than the longest run, so the merge asks more (no wrong text), and the cost that the ADR gives for shuffled texts is that of the limited search. New in the fix review of 4e5b2014. | WRITE-12 | fixed (3f9d860f; fix review accepted) |

### S74-1: a failed keep holds the file for ever

Location: `src/core/app/conflicts.rs:155-157` (`Msg::Keep` makes a `Waiting` with no versions),
`:188-191` (`Found::Failed` only clears `chosen`); `src/core/docs/backups.rs:91-95`.

Problem: when `keep_beside` fails (a read-only folder, a full disk, a quota), the core flashes the
error, and keeps the `Waiting` with `versions: None` and the hold in `Writes`. The question needs
versions, so it never shows; no backup is on the disk, so no look asks again. Probe P1: after the
folder is writable again, a save writes nothing, shows nothing, and the file keeps the version from
outside; the editor holds the only copy of the text of zendo. The quit then drops it (S74-6).
C72-7 ("a failed backup step flashes and the question stays") does not hold for the keep.

Suggested fix: at a `Failed` answer to a `Keep` (a `Waiting` with `ours` and no versions), end the
hold, keep the editor text as not saved (WRITE-3) and say that the text of zendo is only in the
editor; or send the `Keep` again at the next save (`Msg::Again` on such a `Waiting`). Test both
with a disk that fails the backup step.

### S74-2: a backup that went with no choice lets zendo write over the version from outside

Location: `src/core/docs/backups.rs:51` (`goes_on = side.is_none() || ...`),
`src/core/app/conflicts.rs:186` (`Found::None` → `done(path, None)`),
`src/runtime/perform_backup.rs:49` (`choose` answers `Found::None` when no backup is there).

Problem: after a conflict the core knows the file as the version from outside (`Writes::hold` sets
`disk`). When the backup goes with no choice of this zendo, `chosen` releases the hold with
`write: true`, and the waiting text goes on that base: the base check passes, and the text of zendo
replaces the version from outside, which was never in the editor. Probes:

- P2b: a look sees `a.md~~`, the user deletes it by hand (the refusal of WRITE-26 tells the user to
  "compare it with the file, then delete" it), the next look: the file is `# A mine`.
- P2c: no look between; the next save shows the old question; `n` ("keep the file") finds no
  backup, `Found::None` ends the wait as no choice, and the file is `# A mine word`. The user chose
  the file and lost it.
- P5: a second zendo shows the backup of the first one, the user answers `n` there; the next look
  of the first zendo writes its text over the file that the user kept.

Suggested fix: a backup that went with no choice of this zendo is no choice of the text of zendo.
For a `Waiting` with `ours`, at `Found::None`, read the file again and treat it as a new change from
outside on the text that waits: no write when they are equal, a new conflict (a new `name~~`) when
they differ and meet, a merge otherwise; never a write on the base of the conflict. A `Choose` that
finds no backup ends with the choice of the user (`Side::File` for `n`), not with `None`.

### S74-3: the text saved during the wait leaves the document in silence

Location: `src/core/docs/backups.rs:51-64` (`goes_on` false for `n`, and for both answers of a
backup that is not ours; then `Release { write: false }` and `Editor::Take`),
`src/core/app/conflicts.rs:207-210` (two equal files: `Side::File` chosen with no question),
`src/core/editor/writer_active.rs:124-132`.

Problem: after `esc`, the user types and saves; the text waits in `Writes`. Then:

- P6 (`n` on a conflict): the file and the editor are the version from outside; " word" is in the
  undo only.
- P8 (`n` on a recovered backup): the edits were made on the file that the user keeps, and still
  go; the editor shows `# A\n\nfir`.
- P3 (the user copies `name~~` over the file outside zendo): the two files are equal, the core
  chooses the file with no question, `ours` makes `goes_on` false, and " word" goes from the editor.

In each case `Take` sets the editor as saved, and no message says that the edits are in the undo.
The question does not name the text that waits either. C72-4 names only `y` after a stopped write.

Suggested fix: when the text that waits differs from the version that the question showed for
zendo, keep it: for `n` on a backup that is not ours, write it on the file (it was made on the
file); for the others, move it by OT onto the chosen version, or ask a second question. Two equal
files of a conflict of this run count as the choice of the backup (`goes_on`). At least flash
"the edits since the question are in the undo".

### S74-4: `meet` lets OT break a line

Location: `src/core/app/conflicts_text.rs:39-45` (`Between` against `Lines` never meets),
`src/core/app/writes.rs:165-169` (`merge`); the editor uses the same transform
(`src/text/editor/history.rs:128-135`).

Problem: mine changes the start of line k ("first" → "the first"), theirs inserts the line "new"
before line k. Both are inserts at one offset; OT puts mine first, so the merge is
`"# A\n\nthe new\nfirst\n"`: the words of zendo go onto the line from outside. The exhaustive
probe finds the same for each line (5 of 401 pairs of single edits). WRITE-12 allows a silent merge
only where OT can move the text; here it cannot.

Suggested fix: in `meet`, an insert of whole lines at `2k` meets a change that starts at the start
of line k; or make the OT place an insert that ends in a new line before an insert of the other
side at the same offset. Add the case to a property test of `meet` and `merge`.

### S74-5: `meet` asks far too often

Location: `src/core/app/conflicts_text.rs:72-88` (`place`: one span per side, from the longest
common start and end).

Problem: in the exhaustive probe, 20,407 of the pairs that change no common line meet: every change
of one side that lies between two changes of the other. A `git pull` or an edit of Claude that
touches the top and the end of a note meets every unsaved edit in between (probe: lines 2 and 48
against line 25). With single edits, a deleted line meets the next line when the two lines start
alike ("- a", "- b" in a list): the common start moves the span. Each such case writes a `name~~`
and blocks the screen with a question that WRITE-12 says not to ask.

Suggested fix: compare the hunks: a line diff of base→mine and base→theirs (or the hunks of
`Op::diff`), and a meet when two hunks touch a common base line. Keep the rules for inserts and
equal changes.

### S74-6: the quit drops the held text after 2 s

Location: `src/tui/mod.rs:258` (`while !writes_done`), `src/core/app/cli.rs:138`,
`src/core/app/writes.rs:118-126` (the hold puts the text into `waiting`).

Problem: a held text never gets an answer, so each quit with a waiting backup waits the whole
`EXIT_LIMIT` and then ends. The text typed after the conflict (saved in the view of the user) is
not in the file nor in `name~~`. No message says so. WRITE-7 counts "the write of a choice in a
conflict" as a waiting write. C72-1 defers it to 7.3.

Suggested fix: until 7.3, refuse the first quit while a held text differs from `name~~`, with a
flash that names the file and the question (as SESSIONS-6 does for sessions), and do not count a
held path in `writes_done`. 7.3 keeps the text in the state of zendo.

### S74-7: a rename or a move of a held file hides its backup

Location: `src/runtime/perform_files.rs:94-96` (`Delete`, `Move`), `src/core/app/writes.rs:73-78`
(`renamed` moves `waiting`, not `held`), `src/core/app/conflicts.rs` (`waiting` keeps the old
path).

Problem: probe P9: after a conflict and `esc`, a rename of `a.md` to `z.md` goes through; the notes
folder has `a.md~~` and `z.md`. The tree hides `a.md~~` (WRITE-24), the question for `a.md` stays
put off for ever (only a write of `a.md` brings it back), and the text of zendo is only in the
hidden file. A delete does the same. This is S73-1 for the backup of a conflict.

Suggested fix: refuse a move, a rename or a delete of a path that `Conflicts::holds`, in the core,
and of a path with a `name~~`, in the runtime, with a flash that points to the question.

### S74-8: the words for a backup of unknown origin

Location: `src/core/app/conflicts_text.rs:7-11`, `src/atomic/backup.rs:28-35`.

Problem: `ours` is true only for a conflict of this run. A conflict backup of a second zendo (P5),
or a part of a keep that a stop cut, shows as "A write of zendo to a.md did not end. a.md~~ holds
the text from before the write; the file can hold a part of the new one." The words point the user
to `y`. For a cut keep, `y` puts a part of the text of zendo over the whole version from outside.

Suggested fix: make the keep whole or nothing: write the text to a temporary file and link it to
`name~~` (`link` fails when the name is there, so WRITE-30 holds). For a backup of unknown origin,
say that `name~~` is a second version, with no claim of which is whole.

### S74-9: a small screen cuts the question

Location: `src/core/app/conflicts_text.rs:30-34`.

Problem: `lost` keeps up to three whole lines. A paragraph of a note is one line of hundreds of
characters; three of them wrap to about 25 rows at the width of 54. `question_rect` clamps the
float to the screen, and the last rows ("Which version stays? esc decides later." and the answers)
are not drawn on a 24-row terminal.

Suggested fix: cut each lost line to about 60 characters with "…", or put the question and the
answers before the list.

### S74-10: no valid version: later saves are held in silence

Location: `src/core/app/conflicts.rs:206-207`, `src/core/docs.rs:165-167`.

Problem: WRITE-27 flashes once. The hold stays; each later save sends `Again`, which shows nothing
because `shown` needs text. The user sees the text as saved.

Suggested fix: at `Again` on a `Waiting` whose versions have no text, flash the WRITE-27 failure
again.

### S74-11: `try_lock` sleeps after its last try

Location: `src/atomic/lock.rs:134-141`.

Problem: `take` sleeps 20 ms after each `WouldBlock`, also after the last try; with one try, each
look of a busy file waits 20 ms in the queue of the path for nothing.

Suggested fix: sleep only between tries.

### S74-12: the answers take no click

Location: `src/core/ui/overlays.rs:234` (the rects of `question` are dropped),
`src/core/app/mouse.rs:43` (a click goes to `click_external_question`, which finds no target).

Problem: the answers are drawn as the buttons of the music and external questions, which take a
click; these do not. C72-5 accepts keys only for now.

Suggested fix: keep the rects in the frame cache and add a `Target::ConflictAnswer(Side)`, as for
the music question.

### S74-13: mutants survive

Location: `src/core/app/conflicts_tests.rs`, `src/runtime/writer_tests.rs`,
`src/atomic/backup_tests.rs`, `src/core/docs/backups.rs`, `src/runtime/perform_backup_tests.rs`.

Problem: 9 of 17 mutants pass the whole suite. The important ones: m4 (a `Reconcile` pushed behind a
waiting write merges into it; `replace` then panics with `unreachable!`), m6 (the look of a backup
that went is never asked; `a_backup_that_went_ends_the_wait` passes through `asked`), m15 (a keep
over a backup that is there), m5 and m13 (`goes_on` and `Take`, the core of S74-2 and S74-3).

Suggested fix: a writer test with a write that waits, then a `Reconcile`, then a write; a conflicts
test where the look that saw the backup answered before it went; a perform test of a keep over a
backup; scenario tests for S74-2 and S74-3.

### S74-14: a keep over a backup that is there takes it for the text of zendo

Found in the fix review of a793de4a; the behavior is from bb4f1d28.

Location: `src/core/app/conflicts.rs:162-164` (`Msg::Keep` inserts a `Waiting` with `ours: true`),
`:204-218` (`both` keeps `ours`), `src/runtime/perform_backup.rs:34-37` (`keep` answers `Both`
for a backup that is there and keeps nothing), `src/core/docs/backups.rs:546-549` (`zendo` is the
text of the backup when `ours`).

Problem: a `name~~` can come between two looks: the conflict of a second zendo on the same change
from outside, or a stopped write. Then the keep writes nothing, but the core counts the backup as
the text of zendo. Driver probe P11 (`a.md~~` = `# A older`, the file changed outside, a reload):
the question says "a.md~~ keeps the text of zendo" and shows «# A older». `y`: `choose_backup`
puts `# A older` into the file, then `chosen` finds `base == chosen` and writes the waiting text of
zendo over it: the file is `# A mine`, and `# A older`, the version that the user chose, is in no
file. `n` meets and keeps the text of zendo in a new `name~~` (no loss). The text of zendo is in no
file while the question shows.

Suggested fix: when the answer to a `Keep` is `Both` whose backup does not hold the kept text (its
hash), set `ours: false` for it and mark the keep as not done (`failed`, `Out::Unsaved`), so that
the text of zendo goes into a new `name~~` after the choice; a `y` then writes nothing over the
version the user chose. Test with a backup written before the reload.

### S74-15: equal lines next to each other lose a line in the merge

Location: `src/text/merge3.rs:38-58` (`hunks` with `similar` Myers, `meets` lets touching hunks
pass).

Problem: each side is diffed with the base on its own. Where the base has two equal lines next to
each other, a side that deletes one copy and a side that changes the other copy can align with
different copies; the hunks then only touch, and both go in. Probes:

- `merge3("x\nTODO\nTODO\ny\n", "x\nTODO done\nTODO\ny\n", "x\nTODO\ny\n")` =
  `Some("x\nTODO done\ny\n")`: mine kept a plain "TODO", theirs kept one; the merge has none.
  `git merge-file` reports a conflict. With the other copy checked, merge3 meets.
- In the comparison with `git merge-file` (85,948 triples), 7 merge cleanly in both with a
  different result: both sides delete one of two empty lines at the end, and merge3 deletes both.

The rule of S74-5 (a meet only on a common base line) is sound; the alignment of two separate
diffs is not stable over equal lines.

Suggested fix: count touching hunks as a meet when the lines at the border are equal (the diff
could slide there), or check the merge: each line of `mine` outside its hunks and each line of
`theirs` outside its hunks keeps its count in the result, else ask. Add the cases above to
`merge3_tests.rs`.

### S74-16: the cursor can land on another line after a merge by lines

Location: `src/text/editor/history.rs:133-138` (`Op::by_lines(&self.text(), &merged)` and
`over.map(self.offset())`), `src/text/ot.rs:113-124`.

Problem: the operation is a new Myers diff of the editor text and the merge. With repeated lines,
it can match an empty line in place of the typed line, delete the typed line and insert it again;
the cursor maps to the end of that change. Probe: base three empty lines, " MINE" typed in row 1,
theirs `"T2230\n\n\n T"`: the text is right (`"T2230\n MINE\n\n T"`), the cursor is at (3, 2) in
place of (1, 5). In a random run, 13 of 3,559 merges that do not meet move the cursor to another
line. The next keys of the user go into that line.

Suggested fix: build the operation from the hunks of `theirs` that `merge3` puts into `mine` (the
kept lines map to themselves), not from a second diff; a property test of the cursor.

### S74-17: text not saved yet leaves the editor at a choice with no key

Location: `src/core/docs/backups.rs:582-590` (`chosen` takes the text that waits from `Writes`,
not from the editor), `src/core/editor/writer_active.rs:124-132` (`take`: `flush` of the editor
text, the version over it, `dirty = false`).

Problem: the autosave runs after 1.5 s without a key. A choice that comes in that time takes the
version over the typed words: P8 (" word" typed, the file made equal to `name~~` outside, a look):
the editor shows `# A mine\n\nfirst` as saved, the next save writes nothing; P7 (" word" typed, a
delete of the file refused by `holds_op`, the question shows, `y` or `n`): the same. The words are
only in the undo, and no message says so.

Suggested fix: in `chosen`, take the editor text (`Writer::unsaved_of`) as the text that waits when
it differs from the last request, so that the rules of S74-3 hold for it; or save before a choice
is applied.

### S74-18: mutants of the fix survive

Location: the tests of `src/core/docs/backups.rs`, `src/atomic/backup.rs`, `src/atomic/lock.rs`,
`src/core/app/files_apply.rs`.

Problem: 8 of 23 own mutants of a793de4a pass the focused tests (see Fix review mutations in
"Checks run"). The important one: m15, the branch where the edits since the question meet the
version that stays drops the text of zendo in place of keeping it in a new `name~~`; no test runs
that branch (probe P6 "same" shows that the code keeps it). Also: m11 (the rename fallback of the
keep), m12 (S74-11), m13 and m14 (the calls of `holds_op` in `files_said` and `move_file`; the
tests call `holds_op` directly), m16 (`no_text_chosen` says nothing), m17 (`Release` ignores
`text`), m22, m5.

Suggested fix: a driver test of `n` after edits of the conflict line; a backup test with a disk
whose link fails; a `take` test with a lock that blocks once and no pause; tests through the tree
keys for a rename and a delete of a held file.

### S74-19: the requirements still say OT

Location: `docs/zendo/internals/file-writes/write-conflicts.md` (lines 23-29, WRITE-12),
`docs/zendo/panes/text-input/undo-documents.md` (UNDO-13).

Problem: WRITE-12 merges silently where "OT can move the unsaved text over the change", UNDO-13
moves the text and the cursor "with OT". a793de4a decides by a merge by lines and uses OT only
where hunks meet. Its rules are in no requirement: new lines of both sides at one place both stay,
the lines of zendo first; new lines right above a changed line meet, right below do not; changes of
lines next to each other do not meet (`git merge-file` asks there).

Suggested fix: propose to the user new wording of WRITE-12 and UNDO-13 (a merge by lines, the
rules above) or a decision record; the IDs stay.

### S74-20: the text of zendo kept apart is in no file, and a quit loses it

Found in the fix review of ac02922d.

Location: `src/core/app/conflicts.rs:218-222` (`both` marks the keep `apart` and sends `Unsaved`),
`:255-260` (`again` sends no keep for a held write while the text waits apart),
`src/core/docs/backups.rs:62-77` (`apart` keeps the text only after the choice).

Problem: the fix of S74-14 keeps the text of zendo in the editor and in the held write until the
user answers the question about the `name~~` that was there. Until then no file holds it. Driver
probe F1q (`a.md~~` = `# A older`, the file changed outside, `esc`, " word" typed, quit): the quit
ends at once in the driver; `a.md` holds the version from outside, `a.md~~` `# A older`; the text
`# A mine\n\nfirst word`, with the change that made the conflict, is in no file, and the editor
shows it as saved (the save of the quit went into the held write). No message tells it. In the
normal conflict only the edits after the question wait (S74-6); here the whole text of zendo does,
and the retry of S74-1 does not run, because the keep did not fail.

Suggested fix: when a text waits apart, the save of the quit keeps zendo open once with the text
marked not saved and a message, as 6fc01c16 does for a write that fails at the exit (WRITE-7); or
keep the text apart on the disk (a second name beside `name~~`, which needs the decision of the
user, ADR 0029). A driver test of a quit while the text waits apart.

### S74-21: a keep tried again with newer text is taken for a backup that was there

Found in the fix review of ac02922d.

Location: `src/core/app/conflicts.rs:169` (`kept` is the hash of the text of `Msg::Keep`),
`:258-259` (`again` sends `Reconcile::Keep` with the text of the later save and leaves `kept`),
`:218` (the check).

Problem: driver probe F9: the keep fails in a read-only folder; the folder is writable again;
" more" typed and saved: the keep runs again and writes `# A mine\n\nfirst more` into `a.md~~`.
The hash differs from `kept`, so the flash says "a.md~~ was there before", the question tells a
second version "from before a write of zendo that did not end, or from a conflict of another
zendo", and the text of zendo "is in neither". `n` removes that backup and keeps the same text in
a new `a.md~~` with a second question; a second `n` keeps the file. No text is lost, but the user
is told a wrong origin and asked twice about the same text.

Suggested fix: `again` sets `kept` to the hash of the text that it sends; a test of the retry with
a typed save between.

### S74-22: the words of a backup that was there

Found in the fix review of ac02922d.

Location: `src/core/app/conflicts.rs:218-220` (the flash), `src/core/app/conflicts_text.rs:15-27`
(the question).

Problem: driver probes: F3, a `name~~` equal to the file: it goes with no question, but the flash
says "zendo asks about it first"; F5, the user changes the `name~~` of zendo by hand during the
question (a merge in the backup): the flash says "was there before" and the question calls it a
version "from before a write of zendo that did not end, or from a conflict of another zendo"; after
`y` the hand merge is in the file, and the next question asks about the old text of zendo, which
`n` ends (no loss); F1 `y`: the question of the text of zendo says "The file keeps the version from
outside", but the file holds the version of `name~~` that the user chose.

Suggested fix: words that fit each case: "changed since zendo wrote it" when the backup was the
keep of this zendo; no "asks about it first" when the files are equal; "the file keeps the version
that you chose" after a choice.

### S74-23: mutants of the fix survive

Found in the fix review of ac02922d.

Location: the tests of `src/core/app/conflicts.rs` and `src/core/docs/backups.rs`.

Problem: of 15 own mutants of ac02922d, 7 pass the focused tests (see "Checks run"): n2 (no
`Unsaved` for a backup that was there: the editor shows the text of zendo as saved), n4 (`apart`
does not tell the library the chosen version), n6 and n6b (the S74-17 branch where no write waits:
words typed on a recovered backup are dropped at the choice), n10 (`apart` never runs: in the tested
case `chosen` meets and keeps the text apart too), n3 (always a new keep after the choice) and n13
(no hold before the new keep), both near equivalent. Of the earlier survivors, m5 (the `failed` flag
not cleared) survives, benign as before; m22a and m22b (one of the two tests that release and take
the version in `chosen` dropped) survive: each gives an extra write of the same text and the flash
"the edits since the question went onto the version that stays" with no edits.

Suggested fix: assert `dirty` in `a_backup_that_was_there_is_not_the_text_of_zendo`; a driver test
of a recovered backup at the start with typed words and `y`; a test of a foreign version that
merges with the text of zendo (n10); a test that `n` with no edits gives no flash and no write.

### S74-24: blank lines count as anchors, so zendo merges where git asks

Found in the fix review of b7566102.

Location: `src/text/merge3.rs:119` (`anchor`: `line.trim().is_empty() || …`), `:67` (`chunks`),
`src/text/merge3_tests.rs` (`a_merge_is_one_that_git_makes`).

Problem: the decision asks that zendo never merges where `git merge-file` asks, and gives the text
of git where both merge. Two hunks stand apart when a blank line lies between them, but a run of
blank lines is where a diff can put a hunk in more than one place: git slides it down to the
change of the other side and asks; zendo keeps it up and merges. Probes against `git merge-file
-p` (git 2.52, no user config), texts that end with a new line:

- `merge3("second\n- item\nfirst\n\n\n", "second\n- item\nsecond x\nfirst\n\n",
  "second\n- item\nfirst\n\n\n- item\n")` = `"second\n- item\nsecond x\nfirst\n\n- item\n"`; git
  asks.
- `merge3("text\n\nTODO\n- item\nTODO\n\n\n\nsecond\n", "text\n\n- item\nTODO\n\n\nsecond\n",
  "text\n\nTODO\n- item\nTODO\n\n\nsecond\nmore\n")` = `"text\n\n- item\nTODO\n\nsecond\nmore\n"`;
  git keeps two blank lines before `second`: each side deleted one of three, and zendo deletes two.
- Counts: one edit per side on every base of up to four lines of `a`, `b` and blank (103,933
  triples): 28 merges where git asks; 1 to 3 random edits on bases of up to 8 lines (120,033): 78,
  and 1 other text; markdown-like texts of 4 to 17 lines (100,000): 119, and 8 other texts. CRLF
  gives the same. In the form of the editor and of `meet` (no new line at the end; git gets the
  files with one), 203,933 triples: 122 merges where git asks, 9 other texts.
- Each other text differs from git only in blank lines (one fewer, or a new line at another place
  in the run); no case lost a line that is not blank or joined two paragraphs.
- With the blank line no anchor (a probe edit), the exhaustive and the markdown sets give 0 and
  the random set 9 of 120,033 (other repeated lines, e.g. `c\n\n` / `\nc\nm\n` / `c\nm\n`); the
  questions where git merges grow from 21,392 to 32,068 of 51,943 git merges (markdown set).
- The test `a_merge_is_one_that_git_makes` checks 1000 random triples with the seed 7: a random
  triple hits about once in 1,500, so the test passes by its seed.

Suggested fix: count only a line that each text has once as an anchor (the cost above), or slide
each hunk over equal lines to its lowest place as git does (`xdl_change_compact`) before the check
of touching hunks; make the git test exhaustive over small bases with blank lines (about 20 s with
git) and keep the cases above.

### S74-25: a cursor at the start of a kept line moves onto the new lines above it

Found in the fix review of b7566102.

Location: `src/text/ot.rs:129-147` (`of_line_edits` inserts new lines at the start of the next
line), `:205` (`map` keeps a place at the border before an insert), `src/text/editor/history.rs:140`.

Problem: editor probe: base `# A\n\nfirst\n\nsecond`, " MINE" typed at the end of row 0, the cursor
moved to (4, 0), the start of `second`; the file changes outside to `# A\n\nfirst\n\nnew\nsecond`:
the text is right, the cursor is at (4, 0), the start of `new`, and `X` gives `Xnew`. Over the
probes, a cursor at the end of a kept line that is not empty never moves (none among about 3
million checked places, half of them at line ends); at the start of a kept line it moves 5,164 times, and on a kept empty line 8,984 times, of
311,654 places in the exhaustive set (markdown set: 6,877 and 5,724 of 628,882). The draft ADR
0032 says that a place in a line that both keep stays in that line.

Suggested fix: in `of_line_edits`, an insert of whole lines after line `first - 1` goes before its
new line (`"\n" + lines` at the end of the line above), so that the start of line `first` maps
after the insert; a test with the cursor at the start of a line.

### S74-26: the failure of a retried keep hides the message of the quit

Found in the fix review of b7566102.

Location: `src/core/app/conflict.rs:74-84`, `src/core/app/conflicts_found.rs:224-233`.

Problem: driver probe Q1: the keep fails in a read-only folder, then the quit. zendo stays open
(right), but the save of the quit sends the keep again, which fails after `quit` returned; its
flash replaces the message of the quit: "zendo could not keep its text … the next save tries
again". Nothing says that a second quit leaves without the text; the second quit leaves, and the
text is in no file. Probe Q1b: the folder writable again at the quit: zendo stays once although
the keep of the quit writes the text into `name~~` a moment later (harmless).

Suggested fix: add the words of the quit to the failure of a keep while a quit stopped for that
path, or show the message of the quit after the commands of the save; a driver test.

### S74-27: one stop of the exit for all documents

Found in the fix review of b7566102.

Location: `src/core/app/writes.rs:62` (`exit_stopped: Option<(PathBuf, String)>`), `:98` (each
write that ends clears it), `:204-212`, `src/core/app/files.rs:132` (`!exit_stopped()`).

Problem: the stop of S74-20 shares the value of the stop of a failed write (S76-3). After the quit
stayed for a text of zendo in no file of `a.md`, a write of another document that fails at the
second quit does not keep zendo open: its text goes with a flash only. And a write of any document
that ends between two quits clears the stop of `a.md`, so the next quit stays again. Found by
reading the code; no probe with two documents.

Suggested fix: keep the stops per path, and let `files.rs` ask `stopped_for(path)`.

### S74-28: mutants of the fix survive

Found in the fix review of b7566102.

Location: the tests of `src/text/merge3.rs`, `src/text/editor/history.rs`, `src/core/docs/backups.rs`.

Problem: of 23 own mutants of b7566102 (see "Checks run"), 8 pass the focused tests. Not
equivalent: M4 (`ends = false`, no git line count: the merges where git asks grow from 28 to 80 in
the exhaustive set, and the git test still passes); M5 (the editor takes `Op::by_lines` again: the
fix of S74-16 has no test that fails without it; with `by_lines` the cursor at the end of a kept
line leaves its row in 846 of 103,933 triples in the form of the editor, e.g. base `a\nb\nb\nb`,
mine `b\na\nb\nb\nb`, theirs `a\nb\nb\nb\nb`); M18 and M13 (`keep_both(…, false)` in `apart` and in
the branch of `chosen` that meets: the question after a choice says again "keeps the version from
outside"; only the unit test sets `chosen: true`); m22a (no `latest == chosen` in `chosen`) as
before. Equivalent: M1 (`<` for `<=`: an empty gap has no anchor), M16 (`!w.apart`: `ours` is
false with it), M17 (`stopped_for` without the text check: `ask` clears the stop on a new text).

Suggested fix: a case of git line counting in `changes_next_to_each_other_meet`; a cursor test with
the case of M5; a driver test of the question after `y` on a backup that was there.

### S74-29: a last line with no new line merges where git asks

Found in the fix review of e9feb4c3.

Location: `src/text/merge3.rs:17-20` (`lines` splits at each new line), `:138-140` (no git line
count), ADR 0032 ("where git counts them otherwise, the check of the anchors asks").

Problem: git compares lines with their new lines: a last line `b` with no new line differs from
`b\n`. zendo writes each file as `text.trim_end()` with one new line (`files.rs:67`,
`backups.rs:101`), but a file from outside can end with no new line, so `Writes::outside` and
`Docs::chosen` get a base and `mine` with a new line at the end and a file from outside with none.
Against `git merge-file -p` (git 2.52, no user config), one edit per side on every base of up to
four lines of `a`, `b` and blank (130,192 triples): with the base and `mine` ending with a new line
and the file from outside with none, zendo merges where git asks in 4,532 and gives another text
in 174; with the base also without it, 6,905 and 144; with each text free, 5,169 and 100. Example:
`merge3("a\nb\n\nb", "a\nb\n\nx\nb", "a\nb\na\n\nb\n")` = `"a\nb\na\n\nx\nb\n"`; git asks. In
the cases looked at, the text of zendo has the lines of both sides (git there loses or doubles a
line); no loss by zendo found. Texts that all end with a new line, or all with none in the form of
the editor, gave no such case in one-edit sets.

Suggested fix: compare lines with their line ends, as git does (`split_inclusive('\n')`), so that
a changed last new line is a change of the last line; or state the case in the ADR.

### S74-30: git asks where every shortest diff merges

Found in the fix review of e9feb4c3.

Location: ADR 0032 ("zendo asks wherever git asks"), `src/text/merge3.rs`.

Problem: git drops a line that the other text has often (at least about twice the square root of
the line count) when changed lines surround it, so its diff is not a shortest one. Base `top`,
`u0`..`u9`, `B`, `X`, `B`, `v0`..`v9`, then 10 to 40 groups `z<i>`, `B`, `X`, `end`; `mine`
rewrites the `u` and `v` lines; theirs changes `X` between them to `Y`: git asks, zendo merges to
the right text. Blank lines and `---` are such lines in notes. No loss: the merge of zendo is the
one that every shortest diff gives.

Suggested fix: write in the ADR that zendo follows shortest diffs and asks in many cases that git
merges, and that git asks in a few cases that zendo merges where git's diff heuristics (frequent
lines, the cost limit of large diffs) do not take a shortest diff.

### S74-31: the merge from the end has no test

Found in the fix review of e9feb4c3.

Location: `src/text/merge3.rs:140-142`, `src/text/merge3_tests.rs`.

Problem: mutant K11 (no check of the merge from the end) passes the focused tests (566). In the
exhaustive two-edit set of S74-24 (again) it doubles the merges where git asks (52 to 104) and the
other texts (4 to 8). Mutant K14 (each line counted as repeated) also survives. The git test takes
9,000 random triples and does not hit the cases of S74-24 (again), about one in 6,000 small
two-edit triples.

Suggested fix: keep the cases of S74-24 (again) and one case that only the merge from the end
catches in `a_change_that_a_diff_can_put_elsewhere_asks`; an exhaustive set of small bases of `a`
and blank lines with two edits per side, without git (the expected answers in the test).

### S74-32: a run of equal lines makes the merge quadratic

Found in the fix review of e9feb4c3.

Location: `src/text/merge3.rs:69` (`(c.end..h.start).any(&anchor)`), `:103-117` (`stays`).

Problem: release build, one merge each: a note of 5,000 lines with 50 changes per side 25 ms; 20,000
lines with 50 or 200 changes 114 ms; periodic lists of 20,000 lines 6 ms; but 20,000 equal lines
with one change at each end 1.27 s (5,000 lines: 81 ms), and it asks (git merges). In a run of
equal lines no line is an anchor, so each line of the gap runs `common` twice per side over the
whole window. The merge runs in the core on a change from outside, so a long run blocks the
screen. Such runs are rare in notes; generated files (logs, tables of equal rows) have them.

Suggested fix: stop the search for an anchor in a gap after a bound and ask, or test a run of equal
lines once (no line of it is an anchor when a hunk next to it inserts or deletes that line).

### S74-33: a text too large for the tables still scans the hunks quadratically

Found in the fix review of 2bd166bf.

Location: `src/text/merge3_pairs.rs:255-257` (`Side::kept`: `before` and `shift` over the hunks
come before `let Some(runs) = &self.runs else …`), `:162` (`Runs::of` runs again the Myers diff
that `hunks` ran), ADR 0032 ("its work is bounded by the tables").

Problem: `chunks` calls `apart` for each hunk after a gap, and `kept` counts the hunks before the
gap with `take_while` and sums their shift, on each side, also when the side has no tables and the
answer is all false. With H hunks that is O(H²). Release build, one merge each (`merge3` and
`merge3_edits` alike): base `a0`..`aN`, `mine` changes each line `i % 3 == 0`, theirs each
`i % 3 == 1`: 20,000 lines 66 ms, 100,000 lines 1.5 s, 300,000 lines 12.9 s; every other paragraph
changed per side: 1.6 s and 13.9 s. Each asks. With the scan moved after the check of the tables
(a probe edit), 100,000 lines take 0.16 s and 0.12 s. The merge runs in the core on a change from
outside (`Editor::external`, `meet`, `Writes::outside`), so the screen stops that long. Within
the tables the scan is bounded (H² ≤ cells). Apart from it, `Runs::of` repeats the diff of
`hunks`, so each side costs two Myers diffs: a reversed text of 300,000 lines takes 2.7 s. Such
files are rare among notes (large logs, generated tables).

Suggested fix: return all false before the scan when a side has no tables (or let `apart` answer
false at once then: no gap can be apart); keep a running index of the hunks over the gaps, which
only grow; give `Runs::of` the count of equal lines of `hunks` instead of a second diff; a test
that a large text with many hunks asks in bounded time. Correct the ADR sentence with the fix.

### S74-34: a cursor test names the wrong finding

Found in the fix review of 2bd166bf.

Location: `src/text/editor/history_tests.rs:333`
(`the_cursor_on_the_first_line_stays_under_new_lines_above`).

Problem: the comment says "UNDO-13 (S74-30)"; S74-30 is about git's frequent lines. The test backs
the corrected cursor claim of ADR 0032 (S74-19 (again, 2), item 3) and S74-25.

Suggested fix: name S74-25 or S74-19 in the comment.

### S74-35: "larger texts ask" holds only where both sides change

Found in the fix review of 7d96d8ab.

Location: ADR 0032, Decision ("The tables have at most 2,000,000 cells a side; larger texts ask",
line 58) and Consequences ("a side with no tables asks at once", line 80);
`src/text/merge3.rs:95` ("the merge asks with no scan of the gaps"); `src/text/merge3_pairs.rs:8`.

Problem: a side with no tables keeps no gap apart, so all hunks form one chunk. That chunk asks only
when both sides change it and make other texts. Where only one side changes, or both sides make
the same text, the merge takes that side, as it should. Release build: base `a0`..`a99999`,
`mine` reversed (no tables), `theirs` the base: merges in 0.3 s; `mine` and `theirs` both
reversed: merges in 0.6 s. The draft says that larger texts ask, and the user reads that a large
change from outside always gives a question. No result is wrong; only the text is.

Suggested fix: "a side with no tables keeps no anchor: its hunks and those of the other side form
one chunk, which asks unless only one side changes or both make the same text"; the same in the
comments of `merge_with` and `MOST`.

### S74-36: the hunks are not always of a shortest diff

Found in the fix review of 4e5b2014.

Location: `src/text/merge3.rs:22-25` (`hunks`: "the hunks of a shortest diff",
`capture_diff_slices(Algorithm::Myers, …)`); ADR 0032, Decision ("every shortest diff of each
side", "The shortest diffs of the hunks have no bound: a shuffled text of 300,000 lines takes 3
to 5 s").

Severity: low. Requirement: WRITE-12.

Problem: in `similar` 3.2.1, `Algorithm::Myers` takes the policy of git: after a size-dependent
work limit it takes the best split that it has, and "can produce a non-minimal script".
`Algorithm::RawMyers` is the exact search. Probe at b7802096 (debug build), a shuffle of `n`
distinct lines against the lines in order: at 1,000 lines Myers keeps 45 equal lines and RawMyers
57; at 3,000 lines 91 and 107; at 6,000 lines 92 and 146 (195 ms against 3.9 s). On such inputs
`Side::new` takes `all` from these hunks, below the longest common run. `Runs::pairs` then
refuses each pair for which a path that leaves it out reaches `all`, also a pair that every
shortest diff keeps. So the merge asks more. It never merges wrongly: a pair passes only when
every path that leaves it out is shorter than `all`, so shorter than the longest run. The wider
band (`off` grows as `all` falls) also reaches `MOST` sooner. The ADR times the shuffled texts
with this limited search, and calls it the cost of shortest diffs with no bound.

Suggested fix: in the ADR and the comment of `hunks`, say that the hunks come from the Myers diff
of `similar`, which limits its work as git does and is not always shortest, and that the merge
then asks more. Or use `Algorithm::RawMyers` with a deadline after which the merge asks.

## Mutations

Each mutant ran first with the tests whose names match
`conflict|backup|writer|writes|meet|choice|keep` and `tests/write_conflicts.rs` (337 tests); each
survivor ran again with the whole suite.

| Mutant | Change | Result |
| ------ | ------ | ------ |
| m1 | `meet`: overlap with `<` in place of `<=` | killed (10 tests) |
| m2 | `both`: `later` not cleared after a choice | survives |
| m3 | `choose`: no hash check | killed by `a_choice_over_a_changed_file_*` (2 tests) |
| m4 | writer: a `Reconcile` merges into a waiting write | survives (S74-13) |
| m5 | `goes_on` true for each choice of the backup | survives (S74-13) |
| m6 | `seen`: no look of a backup that went | survives (S74-13) |
| m7 | `keep_beside`: no removal of a part of a backup | survives |
| m8 | `place`: no `Between` after a line end | killed (3 tests) |
| m9 | `release`: the text that waits always goes on | killed by `a_held_write_waits_for_the_choice` and one more |
| m10 | load: a held document takes the change | survives |
| m11 | `found`: `Busy` clears `asked` | killed by `a_look_asks_for_a_new_or_changed_backup` |
| m12 | write: no check of a waiting backup | killed by `a_write_over_a_backup_that_waits_tells_the_versions` |
| m13 | `chosen`: always `Take` | survives (S74-13) |
| m14 | `both`: no choice of two equal files | killed by `a_backup_like_the_file_goes_with_no_question` |
| m15 | `keep`: no check of a backup that is there | survives (S74-13) |
| m16 | `take`: the editor stays not saved | survives |
| m17 | `take`: no flush of the own text | killed by `the_choice_of_the_file_keeps_the_version_from_outside` |

9 of 17 mutants survive, also with the whole suite (2,394 tests with the probes of the library).

## Answer to the defaults of the plan

- **C72-1** (a quit before the choice can lose the text typed after the conflict; 7.3 keeps it):
  acceptable as a deferral only with a guard now. Today the loss is silent and follows a save that
  the screen showed as done, and each such quit waits 2 s (S74-6). The failed keep makes the loss
  larger: then the whole text of zendo goes (S74-1).
- **C72-2** (the backup of a file outside the notes that is not open is found at its next write):
  sound for the safety of the disk: the runtime refuses the write and shows the question. But that
  write then goes at the choice (S74-3), so the user loses the edit that found the backup.
- **C72-3** (a change that does not meet the waiting text merges by OT): sound as a rule (WRITE-12).
  The implementation of `meet` misses one case where OT breaks a line (S74-4) and meets far more
  often than the rule says (S74-5).
- **C72-4** (`y` after a stopped write replaces the editor text; the edits of the wait stay in the
  undo): not sound as stated. It holds for `n` too, for `n` of a conflict, and for the silent choice
  of two equal files; and for `n` of a recovered backup the edits were made on the version that
  the user keeps (S74-3). At least a message is needed.
- **C72-5** (keys only, no clicks): acceptable for now; the answers look clickable (S74-12).
- **C72-6** (W72-1 open): agreed; the line of ADR 0029 is for the user.
- **C72-7** (a failed backup step flashes and the question stays): true for a failed choice and a
  failed look; false for a failed keep, where no question ever shows and the writes stay held
  (S74-1).

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S74-1 | a793de4a: `Conflicts::failed` marks a keep with no versions as `failed`, flashes that the text is only in the editor and sends `Out::Unsaved` (editor not saved); `again` sends the `Keep` again with the text of the next save; tests `a_failed_keep_is_told_and_tried_again`, `a_failed_keep_is_told_and_the_next_save_keeps_both` | a critic with a new context that did not write the fix | accepted | Probe P1 (read-only folder): flash, editor dirty; a save while still read-only fails and tells it again; after the folder is writable the next save keeps `# A mine\n\nfirst more` in `name~~` and the question shows; `y` writes it. P1q: a quit after the failed keep saves, the keep runs again and `name~~` holds the text. The look does not retry; the autosave does after 1.5 s. Mutants m6, m19 killed; m5 (the flag not cleared) survives, benign: a second keep finds the backup. |
| S74-2 | a793de4a: `Done { side: None }` goes to `Docs::went`: `Writes::unknown` sends the waiting text with no base, and the next answer with the file is a new conflict unless it is that text; `choose` of the file with no backup is `Chosen(File)`; test `a_backup_deleted_by_hand_writes_nothing_over_the_file` | a critic with a new context that did not write the fix | accepted | Probes: a backup deleted by hand after a look: the file keeps the version from outside, a new `name~~` with the text of zendo, the question (test); P2d a merge by hand and `name~~` deleted: the merge stays, a new conflict; P2e `mv name~~ name`: no conflict, nothing written over; P2g a stale `y`: a new conflict; P5 a second zendo answers `n`: the first writes nothing over the file, keeps its text in a new `name~~`, asks; `y` there: no question. P2f a stale `n` after the user put `name~~` over the file: the file keeps it; the editor shows the old version as saved until the next load, which corrects it (no loss). Mutants m8, m9 killed. |
| S74-3 | a793de4a: `Docs::chosen` keeps the text that waits: no edits, take the version; edits made on the version that stays, write them; else `merge3` onto it with a flash, or a new conflict; tests `keep_the_file_keeps_it_and_the_edits_since_the_question`, `equal_files_keep_the_edits_since_the_question`, `keep_the_file_of_a_stopped_write_writes_its_edits` | a critic with a new context that did not write the fix | accepted | Probes on saved text: P6 `n` with edits of another line: `# A theirs\n\nfirst word\n` and the flash; P6 `n` with edits of the conflict line: the file keeps the version from outside, `name~~` holds `# A mine word`, the question again; P6y: `# A mine word`. Mutants m7, m20 killed; m15 (the meet branch drops the text), m16, m22 survive (S74-18). Text typed and not saved yet is not covered (S74-17). |
| S74-4 | a793de4a: `meet` is `merge3(...).is_none()`; new lines right above a changed line meet; `Writes::outside` uses `merge3`; test `changes_of_one_line_meet` | a critic with a new context that did not write the fix | accepted | "the first" against "new" above it meets. Own property run over 601,642 pairs of one or two edits on four bases (with repeated and empty lines) and 20,000 random triples: no merged line that is in none of the texts; each merge has the lines of both sides, also in the other order. Mutants m1, m4 killed. The editor still uses OT where the hunks meet (`Docs::outside`, `change_doc`), which can join lines (`"- x T MINE"`); loads that meet are conflicts, so this needs a race. |
| S74-5 | a793de4a: `src/text/merge3.rs`, hunks of a Myers line diff, a meet only on a common base line; the editor takes a change by lines (`Op::by_lines`); tests `changes_of_other_lines_merge`, `an_external_change_around_the_unsaved_text_merges_by_lines` | a critic with a new context that did not write the fix | accepted | Lines 2 and 48 against 25 merge; a deleted list line beside a change of the next merges. Against `git merge-file` (85,948 triples): 10,836 clean and equal; 26,472 merged where git asks (touching changes, new lines at one place); 10 asked where git merges (safe); 7 clean in both and different: S74-15, with the loss of a duplicate line. `Op::by_lines` makes the target in 20,000 random pairs. Cursor: S74-16. Mutants m2, m3, m18 killed. |
| S74-6 | - | - | - | fixed (0.140.65 behavior, requirement WRITE-34; fix review of ebe33fcc accepted) |
| S74-7 | a793de4a: `conflict::holds_op` refuses a delete or a move of a held path in `move_file` and `files_said` (`Effect::Do`), flashes and shows the question; tests `a_rename_waits_for_the_choice`, `the_core_asks_for_no_move_while_a_backup_waits` | a critic with a new context that did not write the fix | accepted | The runtime refuses too (S73-1), so both layers hold. zendo moves only files (`tree_file`); a folder moved outside zendo hides the backup (probe P9), as any move outside zendo does. Mutant m21 killed; m13, m14 (the two calls) survive (S74-18). |
| S74-8 | a793de4a: the keep writes a hidden temp file, gives it the permissions of the file, syncs, links it to `name~~` (a rename only where links fail and no backup is there), removes the temp name; new words for a backup of unknown origin; tests `a_stop_during_the_keep_loses_no_version`, `the_text_of_zendo_does_not_go_over_a_backup`, `the_question_of_a_stopped_write_says_so` | a critic with a new context that did not write the fix | accepted | At each stop the backup is whole or not there; no temp file stays after a refused keep. The tests ran on xfs (`/tmp`), where the link works; the rename fallback is not run by any test (m11 survives, S74-18). A keep over a backup that is there still counts it as the text of zendo: S74-14. Mutant m10 killed. |
| S74-9 | a793de4a: each lost line cut at 60 chars with "…"; tests `a_long_lost_line_is_cut`, `the_question_fits_a_small_screen` | a critic with a new context that did not write the fix | accepted | The question and the answers fit 80x24 with three long paragraphs. Mutant m23 killed. |
| S74-10 | a793de4a: `again` flashes the WRITE-27 failure at each held write with no valid version; test `a_held_write_with_no_valid_version_shows_the_failure_again` | a critic with a new context that did not write the fix | accepted | The test passes; the flash names `name~~` and the step. |
| S74-11 | a793de4a: `take` pauses only between two tries | a critic with a new context that did not write the fix | accepted | The loop is right; no test (m12 survives, S74-18). |
| S74-12 | a793de4a: the frame keeps the rects of the answers (`conflict_answers`), `Target::ConflictAnswer`, `click_conflict`; test `the_answers_take_a_click` | a critic with a new context that did not write the fix | accepted | A click on `keep name~~` writes the text of zendo. |
| S74-13 | a793de4a: tests for the writer queue, the look of a backup that went, a keep over a backup, the scenarios of S74-2 and S74-3 | a critic with a new context that did not write the fix | accepted | The surviving mutants of the review again on a793de4a: m2, m4, m6, m15 and m16 are killed (by `a_choice_that_met_other_files_shows_the_question_put_off`, `a_command_of_a_backup_goes_behind_a_write_that_waits`, `a_backup_that_went_ends_the_wait`, `a_keep_over_a_backup_tells_it`, `the_choice_of_the_file_keeps_the_version_from_outside`); m5 and m13 are gone with the code; m10 survives, equivalent (`writes.waits` also filters a held path). New survivors: S74-18. |
| S74-14 | ac02922d: the keep records the hash of its text (`kept`); a backup with other bytes is a second version (`ours: false`, `apart`), the flash and `Out::Unsaved`; the question says that the text of zendo is in neither; after the choice `Docs::apart` keeps the text of zendo in a new `name~~` with its own question, unless the file holds it; test `a_backup_that_was_there_is_not_the_text_of_zendo` | a critic with a new context that did not write the fix | accepted | Driver probes with `a.md~~` = `# A older` before the conflict: `y`: the file is `# A older`, `a.md~~` the text of zendo, the second question, `y` writes it and `n` keeps `# A older`; `n` first: the file keeps the version from outside, the text of zendo in a new `a.md~~`; `esc`, a saved word, `y`: the new `a.md~~` has the word; a partial backup `# A ol` of a stop: the words of a stopped write, `n`, then the text of zendo; a backup equal to the file goes and the text of zendo is kept; equal to the text of zendo: the normal question; deleted by hand or put over the file outside: the text of zendo is kept with the question. No version is lost while zendo runs. New: a quit while the text waits apart loses it (S74-20); a retried keep is taken for a foreign backup (S74-21); words (S74-22). Mutants n1, n9, n11, n12 killed; n2, n4, n10 survive (S74-23). |
| S74-15 | ac02922d: `merge3` meets when the merge keeps fewer copies of a line than both sides keep (`keeps_lines`); tests `equal_lines_next_to_each_other_lose_no_line`, `a_merge_keeps_each_line_that_both_sides_keep` | a critic with a new context that did not write the fix | rejected | The case of the review now meets. The check counts copies in the whole text, so a side that adds the same line elsewhere hides the loss: `merge3("# A\n\nfirst\n\n\nsecond\n", "# A\n\nfirst\n\nsecond\n\nthird\n", "# A theirs\n\nfirst\n\nsecond\n")` = `"# A theirs\n\nfirst\nsecond\n\nthird\n"`: both sides kept one empty line between the paragraphs, the new paragraph of mine brings one more, and the merge joins "first" and "second" into one paragraph with no question; `git merge-file` merges it right. Also `x/TODO done/TODO/y/TODO` against `x/TODO/y` loses the plain TODO both kept (git asks). Against `git merge-file` on 163,482 pairs of up to two edits of bases of `T`, `x` and empty lines: 35,028 equal, 74,261 both ask, 50,942 merged where git asks, 2,465 asked where git merges, 786 merged differently (150 with fewer copies of a line than git, mostly one copy of a line that both sides added at one place). Suggested: count touching hunks as a meet where the line at their border is equal to a line that a hunk moves (the diff could slide), or check the merge by position, not by count. Mutants n7, n8 killed. |
| S74-16 | ac02922d: no code change; the guard test `the_cursor_stays_on_its_line_among_equal_lines` | a critic with a new context that did not write the fix | rejected | The test covers one change from outside on bases of `a` and empty lines, where I found no move either (28,489 merges). With two or three changes the cursor still leaves its line: base `# A\n\nfirst`, " MINE" typed at the end of `first`, the file changed outside to `# A theirs\n\nfirst\n\nmore`: the text is right, the cursor is at (4, 4), the end of `more`, in place of (2, 10); the next keys go into the new paragraph. In 23,569 random merges with 1 to 3 changes, 585 move the cursor, each with the typed line the last line and new lines appended after it. The suggested fix (the operation from the hunks of `merge3`, not a second diff) is not done. |
| S74-17 | ac02922d: `Docs::chosen` takes the editor text that the autosave did not ask to write yet as the text that waits; tests `words_not_saved_yet_stay_at_a_choice` | a critic with a new context that did not write the fix | accepted | Probes: typed after a save during the question, more words not saved, the file made equal to `name~~` outside: the file gets `first one two`; `n` with unsaved words on the conflict line (refused delete): the file keeps the version from outside, `name~~` holds `# A mine too`, the question again; at a backup that was there the words reach `name~~` through the next save. Mutants n5, n14 killed; the branch where no write waits (n6, n6b) has no test (S74-23). |
| S74-18 | ac02922d: tests for m11 (`Step::Link`, a disk with no links), m12 (`the_look_of_a_busy_file_does_not_wait`), m13 and m14 (`a_file_whose_backup_waits_takes_no_move_and_no_delete`), m15, m16, m17 (driver tests) | a critic with a new context that did not write the fix | accepted | Each mutant made again on ac02922d is killed: m11 by `with_no_links_the_backup_comes_by_a_rename`, m12 by `the_look_of_a_busy_file_does_not_wait`, m13 and m14 by `a_file_whose_backup_waits_takes_no_move_and_no_delete`, m15 by `edits_that_meet_the_version_that_stays_are_kept`, m16 by `a_version_with_no_text_keeps_the_text_of_zendo_in_the_editor`, m17 by `keep_the_file_keeps_it_and_the_edits_since_the_question`. m5 is the `failed` flag not cleared (the note of S74-1): it survives, benign. m22 is not named in the earlier review; of four candidates in `chosen`, the flash of the merge and `zendo.or(disk)` are killed, the two tests that release and take survive (S74-23). |
| S74-19 | ac02922d: the draft ADR 0032 (option B, a merge by lines; WRITE-12 and UNDO-13 unchanged for the user) | a critic with a new context that did not write the fix | rejected | Accuracy, not approval: (1) the Decision says that the changes from outside go into the editor as the hunks of the merge, so the cursor stays in its line; the code makes a second diff (`Op::by_lines(&self.text(), &merged)` in `Editor::external`), and the cursor leaves its line (S74-16). (2) The Context lists S74-15 as solved and the Decision gives the count check as the rule; the check misses a loss where a side adds a copy (S74-15). (3) Consequences name only the merges that git makes and zendo asks; they do not say that zendo merges with no question many changes where `git merge-file` asks (touching changes, new lines of both sides at one place: 50,942 of 163,482 pairs). (4) `Docs::chosen` (S74-3) also uses `merge3`. The tests named in Verification exist. 788 words, front matter `draft`. |
| S74-15 (again) | b7566102: `merge3` rebuilt as diff3: hunks that overlap or touch form one chunk, which asks unless both sides make the same text; two hunks stand apart only with a blank or a once-only line between them; the merges from the start and from the end must agree; git line count when the three texts end with a new line; test `a_merge_is_one_that_git_makes` with real `git merge-file` | a critic with a new context that did not write the fix | accepted | The losses of S74-15 are gone: `x/TODO done/TODO/y` against `x/TODO/y` asks (git asks), also with a `TODO` added elsewhere; the paragraph case of the last review asks (git merges it; safe). Against `git merge-file` (own probes, 1,335,397 triples with LF, CRLF, no final new line and mixed ends, plus 203,933 in the form of the editor): no merge lost a line that is not blank. But zendo merges where git asks, and gives another text in a few cases, at runs of blank lines: S74-24. Cost to the user: zendo asks where git merges in 27,352 of 66,755 git merges (exhaustive LF set), 21,392 of 51,943 (markdown set), 46,874 of 117,854 (form of the editor), about 40 %. Mutants M2, M3, M6 killed; M1 equivalent; M4 survives (S74-28). |
| S74-16 (again) | b7566102: `merge3_edits` gives the changes for `mine`; `Op::of_line_edits` makes the operation of the editor from them, `Op::by_lines` only when it does not give the merge; test `the_cursor_stays_after_two_changes_from_outside` | a critic with a new context that did not write the fix | accepted | A cursor at the end of a kept line that is not empty never leaves its line (no case in about 3 million checked places of the probes, half of them at the end of a line). The fallback runs only where `mine` or the merge has no line (e.g. an empty base and a new file from outside: all 3,229 fallbacks of the probes are of that kind), where the cursor has one place. The case of the last review now asks (touching hunks), so the new test passes with `Op::by_lines` too: M5 survives, though `by_lines` moves the cursor in 846 of 103,933 triples (S74-28). Undo after a merge by hunks: the save, then `ctrl-z` gives the file from outside, `ctrl-z` the base, two redos the merge. New: a cursor at the start of a kept line or on a kept empty line moves onto new lines above it (S74-25). |
| S74-19 (again) | b7566102: ADR 0032 rewritten for the diff3 of git, `merge3_edits`, `Op::of_line_edits`, `Docs::chosen` | a critic with a new context that did not write the fix | rejected | Accuracy, not approval: (1) "zendo asks at least where git asks" and the Verification ("wherever zendo merges, `git merge-file` merges to the same text") are false at runs of blank lines (S74-24), and the Decision gives the blank line as an anchor in the same list. (2) "zendo also asks in some cases that git merges": about 40 % of the merges of git ask in zendo. (3) "a place in a line that both keep stays in that line": not at the start of a line (S74-25); the fallback to `Op::by_lines` for an empty text is not named. (4) The git line count acts only in `Writes::outside`: the editor and `meet` get texts with no new line at the end. Items (1) and (4) of the last review are fixed. 867 words with the front matter, status `draft`. |
| S74-20 | b7566102: `conflict::quit` keeps zendo open once, with a message, while a held path has a text of zendo that `name~~` does not hold (`Docs::text_in_no_file`); `Writes::none_runs` lets the exit end with held writes; `Docs` marks the held text not saved (the hold of a backup that was there); tests `a_quit_while_a_text_is_in_no_file_stays_once`, `a_write_that_waits_for_a_choice_holds_no_exit`, `a_save_that_meets_a_foreign_backup_marks_the_text_not_saved` | a critic with a new context that did not write the fix | accepted | Driver probes on real files: Q5 a `name~~` that was there, the question shown, quit: stays, the editor not saved; `y`: the file holds the old backup, a new `name~~` the text of zendo, and the quit leaves; Q4 a conflict with no edits: the quit leaves at once (the text is in `name~~`); Q3 words after `esc`: the quit stays, more words and the quit stays again, the third quit leaves; Q1 a failed keep: stays once, the second quit leaves. The exit no longer waits 2 s for a held write (`leave` ends when `none_runs`; M9 killed). A choice in flight with no edits: no stop, and `end` gives the command the rest of the limit. Mutants M7, M8, M10 killed; M17 equivalent. New: S74-26 (the message after a failed keep), S74-27 (one stop for all documents). At the stop of Q3 the editor shows the words as saved (`dirty` false) while the message says that they are in no file: the edits since the question of S74-6, open for the user. |
| S74-21 | b7566102: `again` sets `kept` to the hash of the text that it keeps; test `a_keep_again_with_a_later_text_is_the_text_of_zendo` | a critic with a new context that did not write the fix | accepted | The mutant without the line (M12) is killed by the test. |
| S74-22 | b7566102: `kept_seen`, `changed` and `after_choice` in `Waiting`; no "asks about it first" for equal files; "changed since zendo wrote it"; "keeps the version that you chose" after a choice (`keep_both(…, true)` in `apart` and `chosen`); tests `the_words_fit_the_case`, `the_choice_of_the_file_keeps_the_version_from_outside` | a critic with a new context that did not write the fix | accepted | The three words are right in the code and in Q5. M14, M15 killed by `the_words_fit_the_case`; the flag that `Docs` passes after a choice is not pinned (M13, M18 survive, S74-28). |
| S74-23 | b7566102: assertions of `dirty` and of the library in `a_backup_that_was_there_is_not_the_text_of_zendo`; tests `the_choice_of_a_foreign_backup_keeps_the_text_of_zendo_apart`, `words_typed_on_a_recovered_file_stay_at_a_choice`, `a_save_that_meets_a_foreign_backup_marks_the_text_not_saved`; no flash of edits after `n` with no edits | a critic with a new context that did not write the fix | accepted | Made again on b7566102: n2 (no not-saved mark at the hold, M11) killed by `a_save_that_meets_a_foreign_backup_marks_the_text_not_saved`; n4 killed by `a_backup_that_was_there_is_not_the_text_of_zendo`; n6 killed by `words_typed_on_a_recovered_file_stay_at_a_choice`; n10 killed by two tests; m22b killed by `the_choice_of_the_file_keeps_the_version_from_outside`; m22a survives (S74-28). n6b, n3, n13 and m5 were not made again. |
| S74-24 | - | - | - | New in the fix review of b7566102. |
| S74-25 | - | - | - | New in the fix review of b7566102. |
| S74-26 | - | - | - | New in the fix review of b7566102. |
| S74-27 | - | - | - | New in the fix review of b7566102. |
| S74-28 | - | - | - | New in the fix review of b7566102. |
| S74-24 (again) | e9feb4c3: no blank anchor; a base line is an anchor only when each shortest diff of each side keeps it (`stays`: the common lines fall without it), a repeated line only when each shortest diff also keeps its partner; the check over 3 hunks of the side each way; the git line count removed; tests `a_merge_is_one_that_git_makes` (9,000 triples, 3 seeds, empty git config), `a_change_that_a_diff_can_put_elsewhere_asks` | a critic with a new context that did not write the fix | rejected | Better, not done. Own probes against `git merge-file -p` and `--diff3` (git 2.52, `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`), texts that all end with a new line or all in the form of the editor: 0 bad of 130,192 one-edit triples per form (LF, editor, CRLF), 25,216 with unicode lines, 240,000 random markdown-like triples (4 seeds), 3,000 long ones (up to 400 lines), 20,000 with no line in common, 120,000 of blank and `a` runs. But every base of up to five lines of `a` and blank with one or two edits per side (337,580 triples, files with a new line at the end): 52 merges where git asks and 4 other texts, with a line fewer: `merge3("a\n\na\n\na\n", "\na\n\na\na\na\n", "a\n\na\na\na\n")` = `"\na\n\na\na\na\n"`, git `"\na\na\na\na\na\n"` (one `a` more, one blank fewer); in the form of the editor `merge3("a\n\na\n\na", "\na\n\na\na\na", "\na\n\na\n\na")` merges, git asks. Cause: the partner check proves that line `i` and line `j` are each kept by every shortest diff, not that every shortest diff pairs them: git pairs base line 1 with line 0 of `mine` and keeps line 2 of `mine` for base line 3. A right check: every path of the edit graph that avoids the match `(i, j)` is shorter (the best path over the antidiagonal `x + y = i + j + 1` and over the other matches that jump it; checked against all LCS of 48,621 small pairs). The window of 3 hunks: 2,240,000 dense triples (20 to 80 lines, 4 to 15 edits a side) differ from an unbounded window in 44, and in 2 of them zendo merges where git and the unbounded window ask. Cost to the user: zendo asks where git merges in 29,730 of 82,174 git merges (one-edit LF set), 3,740 to 3,835 of about 22,000 (random sets); no question where git merges in the two-edit set. Mutants K8 (no partner check), K9, K10 (window 0, 1), K12, K13, K15 killed; K11 and K14 survive (S74-31). Default (2): the cost is fine for notes (5,000 lines 25 ms, 20,000 lines 114 ms, release), not for runs of equal lines (S74-32). Default (3): removing the line count is a choice, but the ADR claim that the anchors ask there is false (S74-29). Also S74-30. |
| S74-25 (again) | e9feb4c3: `Op::of_line_edits` puts new lines at the end of the line above (`"\n" + lines` at `start(first) - 1`); test `the_cursor_at_the_start_of_a_kept_line_stays_on_it` | a critic with a new context that did not write the fix | accepted | The case of the review now keeps the cursor at the start of `second`, and `X` goes there. K1 (the arm removed) is killed by the test. A cursor at the end of the line above stays before the insert (`map` keeps a border place before an insert). Default (1) is moot: editor probe, base `first\n\nsecond`, cursor (0, 0), `new` above the first line from outside: the cursor goes to (1, 0), the start of `first`, so it stays on its line there too (the insert at 0 has no retain before it); the ADR's "except above the first line" is wrong (S74-19 (again)). |
| S74-26 (again) | e9feb4c3: `backup_found` adds "zendo stays open: quit again to leave without it" to the flash of a failed keep while the quit stopped for that path; test `a_failed_keep_at_the_quit_keeps_the_words_of_the_quit` | a critic with a new context that did not write the fix | accepted | K3 (the block off) is killed by the test. The words are those of a failed write at the quit (`files.rs:142`). |
| S74-27 (again) | f9063226 (stops per path, S76-3) and e9feb4c3: test `the_stop_of_a_text_in_no_file_is_for_its_document` | a critic with a new context that did not write the fix | accepted | K7 (`written` clears every stop) is killed by the new test and by `the_stop_of_the_exit_is_for_each_document`. |
| S74-28 (again) | e9feb4c3: M4 gone with the line count; asserts for M13, M18 in `tests/write_conflicts.rs`; tests `the_cursor_stays_on_its_line_among_equal_lines_of_a_merge` (M5), `edits_that_make_the_version_that_stays_say_nothing` (m22a) | a critic with a new context that did not write the fix | accepted | Made again: M5 (K2, the editor on `Op::by_lines`) killed by two cursor tests; M13 (K4) by `edits_that_meet_the_version_that_stays_are_kept`; M18 (K5) by `a_backup_that_was_there_is_not_the_text_of_zendo`; m22a (K6) by `edits_that_make_the_version_that_stays_say_nothing`. M4 has no code now; its cost is S74-29. New survivors: S74-31. |
| S74-19 (again, 2) | e9feb4c3: ADR 0032 corrected to the code (anchors of shortest diffs, the window, no line count, the cursor, the numbers) | a critic with a new context that did not write the fix | rejected | Accuracy, not approval: (1) "zendo asks wherever git asks, and where both merge, it gives the text of git, blank lines too" and "never merges where git asks and never gives another text" are false: S74-24 (again), S74-30. (2) "where git counts them otherwise, the check of the anchors asks" is false: S74-29. (3) "except above the first line of the text": the cursor stays there too (S74-25 (again)). The rest agrees with the code: the window of 3 hunks, the partner rule, the merge from the end, the fallback to `Op::by_lines`, `Docs::chosen`. 992 words after the front matter, status `draft`, no AI attribution. The commit message says "blank lines are no anchors"; in the code a blank line is an anchor when it passes the partner check, as the ADR says. |
| S74-29 | - | - | - | New in the fix review of e9feb4c3. |
| S74-30 | - | - | - | New in the fix review of e9feb4c3. |
| S74-31 | - | - | - | New in the fix review of e9feb4c3. |
| S74-32 | - | - | - | New in the fix review of e9feb4c3. |
| S74-24 (again, 2) | 2bd166bf: `merge3_pairs.rs`: a base line is an anchor only when every path of the edit graph that leaves its pair out is shorter (the antidiagonal and the jumping pairs), in the band of the diagonals of a shortest diff; window and merge from the end removed; tests `the_check_finds_the_pairs_of_every_longest_run`, `the_cases_of_two_edits_merge_as_git_or_ask` | a critic with a new context that did not write the fix | accepted | fix review of 2bd166bf: accepted — the check is exact. Band: a path with k matches reaches only the diagonals `-(m - k)..=n - k`, so every path with at least `all` matches lies in the band, and a table value with 0 outside it is never above the true value; so the antidiagonal or a jump reaches `all` exactly when a longest run avoids the pair. Where `similar` gives a diff that is not shortest (`all` below the LCS), the check only gets stricter. Own brute force (2 to 4 letters, 0 to 8 lines each, 636,510 pairs, every longest run enumerated) agrees, also on `all`. Own probes against `git merge-file -p` 2.52 (no user config), about 1.95 million triples: three edits a side on bases of `a`, `b`, blank (300,000, LF and editor); 11 lines with unicode, `}`, `---`, a CR in a line, each text with or without a last new line (100,000), CRLF, mixed and editor (100,000); every triple of strings over `a` and LF of up to 5 chars in both forms (500,094, empty texts and one empty side included); strings over `a`, `b`, LF and over `a`, CR, LF (700,000); notes with code blocks, lists and headings of 20 to 1,500 lines, up to 40 edits a side (133,000); frequent lines among rewritten regions (60,000). Result: 0 other texts, 0 panics, and zendo merges where git asks only in git's frequent-line cases (2 of 60,000; 72 of 80 S74-30 shapes), which S74-30 states. The edits of `merge3_edits` replayed on `mine` give the merge in every editor probe. Cost: zendo asks in 6,352 of 57,132 merges of git (notes of 20 to 80 lines). Mutants: M1 (band one narrower), M2 (no jump), M3 (no antidiagonal), M4 (`<` in `kept`), M5 (`||` in `apart`), M7 (no `+ 1` in a jump), M9, M11, M12 (`p == i` allowed) killed; M10 (low edge + 1) hangs the tests; M8 (`<` for a touch) equivalent: an empty gap has no anchor. |
| S74-19 (again, 3) | 2bd166bf: ADR 0032 rewritten (pairs of every shortest diff, the band, git's frequent lines, the bound, lines with their ends) | a critic with a new context that did not write the fix | accepted | fix review of 2bd166bf: accepted — the claims of the rejections agree with the code now: no merge where the diff3 of a shortest diff asks, git asks in a few cases that zendo merges (S74-30), the cursor also above the first line, lines with their ends, `Docs::chosen`. 1,000 words after the front matter, status `draft`, no AI attribution. Left for S74-33: "its work is bounded by the tables" is false for large texts. Notes: the probe counts are not reproducible from the text (the edits of each set are not defined; my set of single edits on the same bases gives 35,511 merges of git, not 94,278); "a note of 20,000 lines with 200 changes a side" understates the bound: such a note asks from about 50 changes a side (cells = lines x (edit distance + 1)). |
| S74-29 (again) | 2bd166bf: `split_inclusive`; `merge3` for files, `merge3_edits` appends a new line to each editor text; test `a_last_line_with_no_new_line_is_another_line` | a critic with a new context that did not write the fix | accepted | fix review of 2bd166bf: accepted — 0 merges where git asks and 0 other texts with each text free to end with or without a new line (100,000 large-alphabet triples, 500,094 exhaustive strings, 700,000 with CR). M11 (`split`) killed by 16 tests, M9 (no new line appended in `merge3_edits`) by 6. Default (2) accepted: it is git's rule and loses nothing. Its cost: in `Writes::outside`, when the file from outside has no last new line, notes of 5 to 60 lines with 1 to 4 edits a side ask in 4,972 of the 28,353 cases that the form of the editor merges (the last line counts as changed). |
| S74-30 (again) | 2bd166bf: ADR 0032 says that git leaves out frequent lines and limits large diffs, so git asks in a few cases that zendo merges | a critic with a new context that did not write the fix | accepted | fix review of 2bd166bf: accepted — S74-30 shapes (5 to 44 groups, both forms): git asks where zendo merges in 72 of 80 and gives the text of zendo in the other merges; random rewritten regions with frequent lines: 2 of 60,000, 0 other texts. |
| S74-31 (again) | 2bd166bf: the merge from the end and the repeated-line rule are gone; the 112 two-edit cases and the brute force of the pairs are tests | a critic with a new context that did not write the fix | accepted | fix review of 2bd166bf: accepted — K11 and K14 have no code now; each of my mutants of the new check is killed by `the_check_finds_the_pairs_of_every_longest_run` or `the_cases_of_two_edits_merge_as_git_or_ask` (see S74-24 (again, 2)). |
| S74-32 (again) | 2bd166bf: band tables, at most 2,000,000 cells a side, larger asks; test `a_long_run_of_equal_lines_asks_at_once` | a critic with a new context that did not write the fix | accepted | fix review of 2bd166bf: accepted for its case — release build: 20,000 equal lines 6 ms, 100,000 30 ms, 300,000 84 ms (linear); a 5,000-line note with 50 changes a side merges in 27 ms; the tables take at most 16 MB a side (maxrss 95 MB at 100,000 lines). Default (1) accepted: 2,000,000 cells cost about 55 ms; a 20,000-line note asks from about 50 changes a side, which loses nothing. But a text too large for the tables still costs a quadratic scan of the hunks: S74-33. |
| S74-33 | - | - | - | New in the fix review of 2bd166bf. |
| S74-34 | - | - | - | New in the fix review of 2bd166bf. |
| S74-33 (again) | 7d96d8ab: `merge_with` keeps no gap apart when a side has no tables (`Side::checks`), with no call of `kept`; `Side::kept` keeps the hunks passed and their shift in a `Cell` over the gaps; `Runs::of` takes the equal lines from the hunks (no second Myers); test `a_large_text_with_many_changes_asks_in_bounded_time` | a critic with a new context that did not write the fix | accepted | fix review of 7d96d8ab: accepted — no merge result changes. The gaps that `chunks` gives `apart` only grow (a new chunk starts after the end of the last), so the running count equals the old `take_while` count; `all` comes from the same `capture_diff_slices(Myers, base, side)` call as before, and the base lines outside the hunks are its equal lines; with no tables the old `kept` gave all false, so `apart` was false then too. Differential probe of a copy of the `merge3` of 2bd166bf against 7d96d8ab (`merge3` on texts with or without a last new line, `merge3_edits` with its edits): 2,426,400 triples (small alphabets, markdown-like notes of 20 to 420 lines, runs of equal lines, 800 to 3,300 lines with 20 to 470 changes a side around the bound of the tables, 20,000-line notes with 30 to 60 changes a side), 0 differences. Against `git merge-file` 2.52 (no user config): 306,000 triples, 0 other texts; 31 merges where git asks, all on texts with frequent lines (runs of `=`, blank lines, `}`, `---`): the S74-30 class, and the parent gives the same 31 on the same triples. Release build (load about 70 on 64 cores), new / old: every third line changed per side, 100,000 lines 0.11 s / 2.5 s, 300,000 lines 0.38 s / 22 s; 10 % of the lines changed per side, 300,000 lines 0.33 s / 3.5 s; maxrss at most 100 MB at 300,000 lines. Mutants: `<` in the running count, `all` + 1, `all` - 1, the length of the new lines in `all`, the sign of the shift: killed; no `checks` in `apart`, no `passed.set`, `||` or one side in `checks`: survive, equivalent (same results, linear cost with the other half of the fix); both halves removed: killed by the new test (0.53 s in debug with the fix). Default (Myers diffs of the hunks unbounded) accepted for notes: a shuffled text is worse than a reversed one, 100,000 lines 1.0 s, 300,000 lines 3.4 to 4.6 s, 1,000,000 lines 22 s (reversed 2.5 to 2.9 s and 11 s); the user may want a deadline on the diff that asks. Wording: S74-35. |
| S74-34 (again) | 7d96d8ab: the comment names UNDO-13 (S74-25, S74-19) | a critic with a new context that did not write the fix | accepted | fix review of 7d96d8ab: accepted — the comment names the findings that the test backs. |
| S74-19 (again, 4) | 7d96d8ab: ADR 0032: the bound as measured, the sets defined and built by the ignored test `the_sets_of_the_adr`, a 20,000-line note asks from about 50 changes a side | a critic with a new context that did not write the fix | accepted | fix review of 7d96d8ab: accepted — I ran `the_sets_of_the_adr` once (release, 455 s under load): single edits 146,466 (94,278 / 38,856), two edits 692,558 (291,600 / 192,736), mixed ends 219,699 (81,635 / 33,252), random 160,000 (55,439 / 9,667), 0 wrong each: every count of the ADR. 50 one-line changes on 20,000 lines give a band of 101 diagonals, 2,020,101 cells, over the bound; 49 fit. 994 words after the front matter, status `draft`, no AI attribution. "Larger texts ask" and "asks at once" overstate: S74-35. |
| S74-35 | - | - | - | New in the fix review of 7d96d8ab. |
| S74-35 | 4e5b2014: ADR 0032 (Decision, Consequences) and the comments of `merge_with`, `MOST` and `Side::checks` say that a side with no tables keeps no anchor, so its hunks and those of the other side form one chunk, which asks unless only one side changes or both make the same text; the cost of the diffs of the hunks recorded; test `a_large_change_of_one_side_merges` | a critic with a new context that did not write the fix | accepted | fix review of 4e5b2014, judged on b7802096: accepted. The four places of the finding say what `merge_with` does: one side with no tables turns `checks` off for both, so no gap is apart. The test has no tables (5,000 lines reversed: a band of about 10,000 diagonals). The old claim, a merge that asks at once with no tables, fails it, and so does one that asks when both sides change, also with the same text. Probe: a note of 20,000 lines with 50 changes on one side and one change far away on the other asks; with 49 changes it merges; both sides with the same 50 changes merge. So "a note of 20,000 lines asks from about 50 changes a side" holds when one side has the 50 changes and the other changes anything. The times of the shuffled texts were not measured again. They time a search that `similar` limits: S74-36. |
| S74-36 | - | - | - | New in the fix review of 4e5b2014. |
| S74-36 | fd6885d9: the comment of `hunks` says that the hunks come from the Myers diff of `similar`, bounded like git's and not always shortest; ADR 0032 says the same and drops "shortest" from the times of the shuffled texts | a critic with a new context that did not write the fix | rejected | Fix review of fd6885d9: rejected. The comment of `hunks` is right: `similar` 3.2.1 `Algorithm::Myers` stops at a size-dependent work limit (`heuristic_max_cost`) and can give a longer diff. The new sentence of the ADR lost its word: "The hunks come from the Myers diff of ,". The next bullet still says "The diffs of the hunks have no bound", two lines after "bounded like git's"; the bound that it means is a time limit, which the diff has not. Remedy: "the Myers diff of `similar`", and "The diffs of the hunks have no time limit" (or "no deadline"). |
| S74-36 | 3f9d860f: ADR 0032 says "the Myers diff of `similar`, bounded like git's and not always shortest" and "The diffs of the hunks have no time limit" | a critic with a new context that did not write the fix | accepted | Fix review of 3f9d860f: accepted. Both words of the remedy are in the ADR. "Bounded like git's" (the work limit of `similar`) and "no time limit" (no deadline) no longer contradict each other. The comment of `hunks` in `src/text/merge3.rs` says the same as the ADR. The times of the shuffled texts stay those of the limited search, which the ADR now names. |

## Checks run

In the worktree `critic-s0-s72b` (detached at bb4f1d28):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  clean; 2,389 tests passed, 7 skipped; doc tests pass.
- The probes above (meet and merge, exhaustive; ten driver probes on real files): they show the
  behavior of S74-1 to S74-5 and S74-7 to S74-9.
- 17 manual mutants (see Mutations).

Fix review of a793de4a, in the worktree `critic-s0-s74f` (detached at a793de4a):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  clean; 2,421 tests passed, 7 skipped; doc tests pass. `conflicts.rs` has 298 lines; the code
  size, traceability and user data checks pass; the tests name WRITE-1, 2, 3, 12, 18, 19, 20, 23,
  26, 27, 29, 30, FAIL-6, 7, MOUSE-3, OVERLAY-2, UNDO-13, all in tables (see S74-19 for the words
  of WRITE-12 and UNDO-13).
- Driver probe `tests/zz_probe_s74f.rs` on real files: P1 a keep in a read-only folder, a save
  while it is still read-only, then writable; P1q a quit after the failed keep; P2d a merge by hand
  and `name~~` deleted; P2e `mv name~~ name`; P2f a stale `n` after `name~~` was put over the file;
  P2g a stale `y`; P5 a second zendo answers `n` and `y`, with and without a look of the first
  before; P6 a save during the question, then `n` (edits of another line and of the conflict line)
  and `y`; P7 typing not saved, a refused delete, `y` and `n`; P8 typing not saved, the files made
  equal outside; P9 a move of the folder; P10 a quit; P11 a keep over a backup that is there, `n`
  and `y`.
- S74-6 now: the quit key saves the text of write mode; a held write puts the question back but
  writes nothing; the exit waits for `writes_done` (no write waits), which a held path never is,
  so each such quit waits the whole `EXIT_LIMIT` (2 s) and ends. P10: " word" typed after `esc`
  and saved by the quit is in neither `a.md` (the version from outside) nor `a.md~~` (`# A mine`
  from the keep); no message. After a failed keep, the save of the quit sends the keep again, so a
  folder that is writable again gets the whole text in `name~~` before the end.
- `merge3` properties (`src/text/zz_probe_merge3_tests.rs`): one side alone, equal sides, symmetry,
  the count of each line (mine + theirs − base), over 601,642 pairs and 20,000 random triples:
  no failure but the empty text of a merge that deletes every line (`""` has no last empty line).
  `git merge-file -p --diff-algorithm=myers` (git 2.52, run by hand) on 85,948 triples and on 2,100
  triples with equal lines next to each other: see S74-5 and S74-15.
- The editor (`src/text/editor/zz_probe_tests.rs`): `Op::by_lines(a, b)` makes `b` in 20,000 random
  pairs; the cursor after 3,559 merges by lines (S74-16); the undo after a merge by lines takes the
  change from outside and the text not saved back together, then the last save, as before
  (UNDO-13); redo brings both changes of the loglet.
- 23 own mutants of the fix (m1 to m23) and 6 of the survivors of the review on the new code, each
  with the tests that match `conflict|backup|writer|writes|meet|choice|keep|merge3|history|external|
  lock|choose|held|rename|click|question` and `tests/write_conflicts.rs` (572 tests): killed m1 to
  m4, m6 to m10, m18 to m21, m23 and p2, p4, p6, p15, p16; survived m5, m11 to m17, m22 and p10
  (S74-13, S74-18).
- All probes, the mutants and the target folder were removed after the review.

Fix review of ac02922d, in the worktree `critic-s0-s74g` (detached at ac02922d):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  clean; 2,447 tests passed, 7 skipped; doc tests pass. `conflicts.rs` has 300 lines, the limit:
  the fix of S74-21 has to make room.
- Driver probe `tests/zz_probe_s74g.rs` on real files, each with `a.md~~` = `# A older` written
  before the conflict unless said: F1 `y y`, `y n`, `n y`; `esc`, a word saved, `y y`; `esc`, a word
  not saved, a refused delete, `y`, a save, `y`; F1q `esc`, a word, a quit (S74-20); F2 a partial
  backup `# A ol`, `n y`; F3 a backup equal to the file; F4 a backup equal to the text of zendo; F5
  the backup of zendo changed by hand during the question, `y`, then `n` (S74-22); F6 the file made
  equal to the foreign backup outside with a word not saved; F7 the foreign backup deleted after a
  look with a word not saved; F8 S74-17 with a save and more words, and `n` with words on the
  conflict line; F9 a failed keep, a typed save, `n n` (S74-21).
- `merge3`, in `src/text/merge3_tests.rs`: an oracle that applies each pair of up to two edits
  (change, delete, insert of `T` or a new line) per side to bases of up to four lines of `T`, `x`
  and empty lines, 291,625 pairs; every alignment of equal lines (all LCS matchings) merged with the
  rules of `merge3` (S74-15); concrete cases of repeated lines with a copy added elsewhere; `git
  merge-file -p --diff-algorithm=myers` (git 2.52) on 163,482 of these pairs (S74-15).
- The editor, in `src/text/editor/history_tests.rs`: the case of S74-16 again (now right), 40,000
  random bases of `""`, `a`, `b`, `- x` with " MINE" typed at the end of a row and 1 to 3 changes
  from outside (23,569 merges, 585 cursors off their line; with one change 28,489 merges, none);
  four markdown cases (S74-16).
- 27 mutants, each with the tests of the lib, `tests/write_conflicts.rs` and `tests/file_watch.rs`
  that match `conflict|backup|writer|writes|meet|choice|keep|merge3|history|external|lock|choose|
  held|rename|click|question|apart|unsaved|foreign|cursor|equal_lines|no_links|busy|move|delete`
  (505 tests): the earlier survivors m11 to m17 are killed, m5 survives; m22 candidates in
  `chosen`: m22c (no flash of the merge) and m22d (`disk.or(zendo)`) killed, m22a (no
  `latest == chosen`) and m22b (no `base == latest`) survive; own mutants of ac02922d: n1, n5, n7,
  n8, n9, n11, n12, n14 killed; n2, n3, n4, n6, n6b, n10, n13 survive (n3 and n13 near equivalent;
  S74-23).
- All probes, the mutants and the target folder were removed after the review.

Fix review of b7566102, in the worktree `critic-s0-d3` (detached at b7566102):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  clean; 2,480 tests passed, 7 skipped; doc tests pass. The changed files keep the limits
  (`docs.rs` 286 lines, `ot.rs` 288, `conflicts.rs` 237); the tests name WRITE-3, 7, 12, 18, 19,
  23, FAIL-6 and UNDO-13, all in tables; ADR 0032 has 867 words with the front matter.
- The git test lives in `src/text/merge3_tests.rs`: `tests/external_programs.rs` skips `_tests.rs`
  files, and no file of `src` starts git for a merge. It uses the git config of the user (no
  `GIT_CONFIG_GLOBAL`).
- `tests/zz_probe_c31_git.rs` against `git merge-file -p` (git 2.52, `GIT_CONFIG_NOSYSTEM`,
  `GIT_CONFIG_GLOBAL=/dev/null`), 48 threads: every base of up to four lines of `a`, `b` and blank
  with each pair of one edit per side (insert, delete or change to `a`, `b`, blank, `x`), with LF,
  CRLF, no final new line, and every mix of final new lines (935,397 triples); 300,000 random
  triples of 1 to 3 edits on bases of up to 8 lines; 100,000 markdown-like triples; 203,933 in
  the form of the editor and of `meet` (texts with no final new line, git on files with one).
  Each zendo merge was checked for the operation of `Op::of_line_edits` (fallbacks), for the
  cursor at the end and at the start of each kept line (`Op::map`, as `Editor::external`), and
  for the cursor of `Op::by_lines`. A second run with no blank anchor (S74-24) and a third with
  M4. Numbers: S74-15 (again), S74-16 (again), S74-24, S74-25, S74-28. With mixed final new
  lines (a file saved outside with no final new line) zendo merges where git asks in 10,688 of
  623,598 exhaustive triples; 8,044 of them merge in git to the same text once each file ends
  with a new line.
- Editor probe in `src/text/editor/history_tests.rs`: the undo and the redo after a merge by
  hunks, a cursor at the start of a kept line (S74-25), an empty document and a new file from
  outside (the fallback).
- Driver probe `tests/zz_probe_c31_quit.rs` on real files: Q1 a failed keep and two quits; Q1b
  the folder writable again at the quit; Q3 words after `esc`, quit, more words, quit, quit; Q4 a
  conflict with no edits and a quit; Q5 a `name~~` that was there, quit, `y`, quit (S74-20,
  S74-26).
- 23 own mutants, each with the tests that match `merge3|history|ot::|conflict|writes|docs_tests|
  backup|meet|external|cursor|quit|chosen|keep|apart|foreign|choice` and `tests/write_conflicts.rs`
  and `tests/file_watch.rs` (463 tests): M1 `<` for `<=` in `chunks`; M2 no check from the end;
  M3 `any` for `all` in `anchor`; M4 no git line count; M5 `Op::by_lines` in the editor; M6 no
  shift of the edits; M7 no second quit; M8 no stop at the quit; M9 `none_runs` as `is_empty`;
  M10 `==` in `text_in_no_file`; M11 (n2) no not-saved mark at the hold; M12 no `kept` in `again`;
  M13 and M18 `chosen: false` in `chosen` and `apart`; M14 no `kept_seen`; M15 the condition of
  "asks about it first" turned; M16 no `!apart` in `text_of_zendo`; M17 no text check in
  `stopped_for`; n4, n6, n10, m22a, m22b made again. Killed: M2, M3, M6 to M12, M14, M15, n4, n6,
  n10, m22b. Survived: M4, M5, M13, M18, m22a (S74-28); M1, M16, M17 equivalent.
- All probes and mutants were removed and the target folder cleaned after the review.

Fix review of e9feb4c3, in the worktree `critic-s0-m3` (detached at e9feb4c3):

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy clean; 2,512 tests passed, 7 skipped; doc tests pass. `merge3.rs` 183 lines,
  `ot.rs` 291, `conflict.rs` 109.
- `tests/zz_probe_m3.rs` against `git merge-file -p` (git 2.52, `GIT_CONFIG_GLOBAL=/dev/null`,
  `GIT_CONFIG_NOSYSTEM=1`, `HOME` in the probe folder), 56 threads: one edit per side on every base
  of up to four lines of `a`, `b` and blank in six forms of the line ends (LF, editor, CRLF, mixed,
  base and `mine` with a last new line and the file without, base and file without); unicode
  lines; 4 x 60,000 random markdown-like triples; 3,000 long ones; 20,000 with no line in common;
  120,000 with runs of blank lines; one or two edits per side on every base of up to five lines of
  `a` and blank (337,580), also with `--diff3` (same answers). A copy of `merge3` with an unbounded
  window on 2,240,000 dense triples. Crafted cases of the frequent-line rule of git. Release-build
  timing of large and pathological notes. An editor probe of the cursor at (0, 0) and at the start
  of a line under new lines.
- 15 mutants (K1 to K15) with the tests that match
  `merge3|history|ot::|cursor|keep|quit|backup|chosen|stays|stop|conflict|writes|apart|choice|version`
  (566 tests): killed K1 to K10, K12, K13, K15; survived K11 (no merge from the end) and K14 (each
  line counted as repeated) (S74-31).
- All probes and mutants were removed and the target folder cleaned after the review.

Fix review of 2bd166bf, in the worktree `critic-s0-m4` (detached at 2bd166bf):

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy clean; 2,532 tests passed, 7 skipped; doc tests pass.
- A release probe binary (`merge3`; `merge3_edits` with its edits replayed on `mine`; panics
  caught) against `git merge-file -p` 2.52 (`GIT_CONFIG_GLOBAL=/dev/null`,
  `GIT_CONFIG_NOSYSTEM=1`), 60 processes, about 1.95 million triples (see S74-24 (again, 2)).
- A brute force of `Runs::pairs` against every longest common run: random texts over 2 to 4
  letters of 0 to 8 lines each (636,510 pairs).
- Release timing and maxrss of equal runs, texts with no line in common, reversed texts, every
  other or every third line changed, paragraphs, periodic texts, empty bases and sides, at 2,000
  to 300,000 lines; notes of 5,000 and 20,000 lines with 50 to 200 changes a side.
- 12 mutants (M1 to M12) with the tests that match `merge3|conflict|meet|writes|history` (144
  tests): killed M1 to M7, M9, M11, M12; M10 hangs the tests; M8 equivalent.
- All probes and mutants were removed and the target folder cleaned after the review.

Fix review of 7d96d8ab, in the worktree `critic-s0-m5` (detached at 7d96d8ab):

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast`, `cargo test
  --doc`: clippy clean; 2,539 tests passed, 8 skipped; doc tests pass. `.githooks/commit-msg`
  passes on the message.
- A release probe crate with the `merge3` of 2bd166bf and of 7d96d8ab side by side: 2,426,400
  triples compared (`merge3` and `merge3_edits`), 0 differences; 306,000 triples against `git
  merge-file -p` 2.52 (`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`), for both commits.
- `cargo test --release --lib merge3::tests::the_sets_of_the_adr -- --ignored --nocapture`.
- Release timing and maxrss, old and new: every third line, 10 % of the lines, reversed, shuffled,
  disjoint texts, runs of equal lines, texts at the bound of the tables, 5,000 to 1,000,000 lines.
- 10 mutants with the tests that match `merge3|history|conflict|meet|writes|external|chosen` (155
  tests): 6 killed, 4 equivalent (see S74-33 (again)).
- All probes and mutants were removed and the target folder cleaned after the review.

Fix review of 4e5b2014 (worktree `critic-s0-g5`, detached at b7802096):

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast -j 16`, `cargo
  test --doc`: clippy clean; 2,675 tests passed, 8 skipped; doc tests pass.
- 2 mutants of `merge_with` on the `merge3` tests: an early question with no tables, and a question
  when both sides change with no tables. Both are killed by `a_large_change_of_one_side_merges`.
- Debug probes (removed): 20,000 lines with 40 to 60 changes of one side (S74-35); `Myers`
  against `RawMyers` on shuffled texts (S74-36).
