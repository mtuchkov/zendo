---
status: "completed"
date: "2026-12-07"
scope: "branch tea-architecture, plan item 7.2c (the watch of the folders, the reload, the merge): 3955eaf3 (parent a793de4a)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 7.2c, the watch of the folders of the notes

The review covers 3955eaf3. The commit adds `FolderWatch` (`notify`, not recursive) on the notes
folder and on the folder of the open document and of its link target. An event that is not a read,
a backup `name~~` or a hidden file wakes the look of the disk source, which keeps its interval of
1 s (WRITE-25). When a write of zendo ends while a load of the notes waits, the core asks for a new
load (WRITE-31). The checks pass. A single change, a rename over a file, and the saves of vim and of
JetBrains each wake the look once, and reads wake nothing. The review found these problems:

- Medium: there is no minimum time between two looks. A burst of more than 30 ms, or a folder that
  another program writes often, gives about 30 looks a second, and each look that sees a change
  asks for a full load of the notes in the ordered lane (S75-1).
- Low: a folder that is missing at the start or is made again is never watched (S75-2). The watch
  skips a hidden open document (S75-3). The WRITE-31 reload is wider than the requirement, and its
  test uses an order that the runtime does not produce (S75-4). A slow in-place write is read
  halfway (S75-5). Test gaps and surviving mutants (S75-6). A watch that cannot start is silent
  (S75-7).

## Scope

Reviewed: the whole diff of 3955eaf3: `src/runtime/{folder_watch,sources}.rs` and their tests,
`src/core/app/{files,files_text}.rs`, `tests/file_watch.rs`, `tests/undo.rs`, the two
specification edits. To follow the paths, also read: `src/docs/disk.rs` (`look`),
`src/docs/notes.rs` (`load_all_busy`), `src/core/app/{files_disk,files_state,files_opening,
files_msg,cmd}.rs`, `src/core/docs.rs` (`write`, the `Loaded` branch),
`src/runtime/{executor,lane,writer}.rs`, `src/core/shared/latest.rs`, `other-writers.md`,
`write-conflicts.md`, `failures.md`, the plan entry "7.2 split".

Not reviewed: the book; `src/tea_demo`; a real TUI run with a real vim or emacs (the probes copy
their file operations).

Probes, all outside the commit and removed after the review (`folder_watch_probe_tests.rs`, real
folders):

- 3,000 notes written in 1.35 s: 43 wakes (S75-1).
- A file written each 10 ms in a watched folder: 61 wakes in 2 s (S75-1).
- One `disk::look` of a folder of 3,000 notes: 15 ms. One `load_notes` of 3,000 notes: 183 ms
  (dev build, no optimization).
- 20 rounds of `disk::look` and a read of each note: 0 wakes.
- vim (`4913`, a rename to `a.md~`, a new `a.md`, fsync, removal of `a.md~`): 1 wake. JetBrains
  safe write (`___jb_tmp___`, two renames, removal of `___jb_old___`): 1 wake.
- A watched folder removed and made again, then a new file in it: the removal wakes, the new file
  does not (S75-2). A folder that is missing at `follow` and comes later: never watched (S75-2).
- A change of `.env` in a watched folder: no wake (S75-3).
- A writer that truncates the file, waits 80 ms, then writes: the look after the wake reads `""`
  (S75-5).

Checked with no finding:

- Notes in subfolders: the load (`load_all_busy`) and the look (`disk::look`) read only the top of
  the notes folder, so a non-recursive watch sees every note. An open document in a subfolder gets
  the watch of its own folder (`folders_of`). A note moved into a subfolder is a remove event in
  the notes folder.
- The open that reads during a write (the implementer left it to the next look): `opened` keeps
  the read only when the library does not know the file (`files_opening.rs:65-70`). A write of
  zendo puts the file into the library when the write is asked (`docs.rs:159`). So an old read of
  a file that zendo writes is never kept. The judgment holds.
- Own writes: the temporary file `.<name>.zendo-<pid>-<n>.tmp` is hidden and the backup is
  `name~~`, so only the final rename wakes the look. The locks are in `.zendo/locks`, outside the
  watched folders. The look and the load cause only access events, which `changes` drops, so no
  loop of wakes.
- Resources: one `notify` watcher at a time (one inotify instance, one thread, at most three
  watches). A change of the folders drops the old watcher before it makes a new one. An idle source
  blocks in `recv_timeout`; there is no busy loop.
- Order: `watch_disk` follows the folders before the look, so a change between them comes from the
  look or from the watch. A new open document is watched at the next turn of the loop, at most 1 s
  later, and the poll covers that second.
- Core and runtime: the watch is in the runtime; the core only gets `Files::load_waits`.
- Code limits: `folder_watch.rs` 90 lines, `sources.rs` 260 lines; clippy is clean. The tests name
  WRITE-11, 12, 13, 16, 24, 25, 31 and UNDO-15; all are in tables.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| S75-1 | medium   | `src/runtime/folder_watch.rs:52-56`, `src/runtime/sources.rs:144-148`, `src/core/app/files_state.rs:210-213` | There is no minimum time between two looks: a burst longer than 30 ms or a busy folder gives about 30 looks a second, and each changed look queues a full load of the notes in the ordered lane, in front of the saves of the user. | WRITE-16 | fixed (a05a6de2; fix review accepted) |
| S75-2 | low      | `src/runtime/folder_watch.rs:23-36`, `:59-62` | A folder that cannot be watched at `follow` (the notes folder before the first note), that is removed and made again, or whose watcher thread ends, is never watched again in the run. | WRITE-16 | fixed (a05a6de2; fix review accepted) |
| S75-3 | low      | `src/runtime/folder_watch.rs:71-72` | The filter of hidden files drops each change of a hidden open document (`.env`, `.gitignore`, a note `.x.md`). | WRITE-16 | fixed (a05a6de2; fix review accepted) |
| S75-4 | low      | `src/core/app/files.rs:115-119`, `tests/file_watch.rs:66-84` | The reload fires for each waiting load at the end of any write. In the runtime the lane makes that load read after the write, so the reload drops a good answer and loads again. The test reaches the race only by a `perform` outside the lane. | WRITE-31 | fixed (a05a6de2; fix review accepted) |
| S75-5 | low      | `src/runtime/folder_watch.rs:52-55`, `:71-73` | The look starts 30 ms after the first event of a write. An in-place write that takes longer is read halfway (a truncated file), and the end of a write (`IN_CLOSE_WRITE`, an access kind in `notify`) is dropped. | WRITE-11, WRITE-12 | fixed (a05a6de2; fix review accepted) |
| S75-6 | low      | `src/runtime/folder_watch_tests.rs`, `src/runtime/sources_tests.rs`, `src/core/app/files.rs:117` | No test watches the folder of an open document outside the notes folder or of a link target, and 5 of 7 own mutants survive (see Mutations). | WRITE-16, WRITE-24, WRITE-31 | fixed (a05a6de2; fix review accepted) |
| S75-7 | low      | `src/runtime/folder_watch.rs:30-36` | A watch that cannot start (`recommended_watcher` or every `watch` fails, for example at the inotify limit) falls back to the poll and shows nothing. | FAIL-1 | fixed (a05a6de2, 00732c50; fix review accepted) |
| S75-8 | low      | `src/runtime/folder_watch.rs:60` | A watched folder that is renamed away keeps its watch on the moved folder: the new folder at its path is never watched, and changes in the moved folder wake the look. | WRITE-16 | fixed (00732c50; fix review accepted) |
| S75-9 | low      | `src/core/docs.rs:136`, `:165-168`, `src/core/app/files_msg.rs:152`, `src/core/app/files_state.rs:210-213` | Two paths ask a full load that is not needed: the WRITE-31 ticket is kept per path, so a later write of the same file decides for an earlier one; and the `again` mark of a look survives a load that starts after the look. | WRITE-31, WRITE-16 | fixed (00732c50; fix review accepted) |
| S75-10 | low     | `src/runtime/folder_watch.rs:47`, `:96-99`, `src/core/app/files_state.rs:249` | Three branches of the fix have no test: 3 of 11 own mutants survive. | WRITE-16, FAIL-1 | fixed (00732c50; fix review accepted) |
| S75-11 | low     | `src/runtime/folder_watch.rs:12`, `:103`, `src/core/app/files_msg.rs:152` | A writer whose pauses are longer than 100 ms gives one look per write; when it writes a note, the loads run back to back. | WRITE-16 | fixed (00732c50; fix review accepted) |
| S75-12 | low     | `src/core/docs/loads.rs:21-38` | A failure clears only the first write of the path in `Loads`. When the runtime put a later write in the place of a waiting one (WRITE-2), one failure answers several asked writes, and the others stay until the next answered write of the path; an answer that ends in a choice (`NoteOutside`, a backup) leaves its write too. A leftover with the text of a later write hides the ticket of that write, as `before` takes the first match: the WRITE-31 load is not asked. Three branches of `Loads` have no test. | WRITE-31 | fixed (52737ddd; fix review accepted) |
| S75-13 | low     | `src/runtime/folder_watch.rs:118-121` | The wait for `GAP` calls `recv_timeout` again after `Disconnected`, which returns at once: a watcher whose thread ended while a change waits in the channel makes the look spin on one core for up to 1 s. | WRITE-16 | fixed (52737ddd; fix review accepted) |
| S75-14 | low     | `src/core/docs.rs:164-168`, `src/core/docs/loads.rs:29-32` | `Loads` drops the writes of a path only when no write of the path runs. While each save is asked before the answer of the one before, every answered write stays, each with its whole text, until the path is quiet. | WRITE-31 | fixed (fd6885d9; fix review accepted) |

### S75-1: no minimum time between two looks

Location: `src/runtime/folder_watch.rs:52-56`, `src/runtime/sources.rs:144-148`,
`src/core/app/files_state.rs:210-213`.

Severity: medium. Requirement: WRITE-16 (the design of the watch). The plan item and the commit
message say "a burst wakes the look once".

Problem: `wait` sleeps a fixed 30 ms after the first event and then drains the channel. It does not
wait for a quiet time. An event after the 30 ms wakes the next look at once. A git checkout or a
sync of many notes gives one look about each 30 ms; the probe gave 43 wakes for 3,000 notes in
1.35 s. Each look that sees a different `(count, newest change)` makes the core ask for `reload`,
a `HeadAgain` read of git, a `mark_tree` and a recap stir (`files.rs:209-233`). `reload` does not
cancel the load that it replaces (`let (ticket, _) = self.notes.start()`). `LoadNotes` runs in the
ordered lane (`cmd.rs:273`), so the loads run one after the other. With 3,000 notes (183 ms each in
the dev build) that is about 8 s of loads. A save asked in that time waits behind them, because
`WriteNote` goes through the same lane. A folder that another program writes often has the same
cause: a log beside an open `README.md`, the state file of a sync tool in the notes folder, a file
in `/tmp`. The probe gave 61 wakes in 2 s, and one look of a folder of 3,000 notes costs 15 ms.
That is a large part of one core while the user does nothing. Before the commit, one look a second
was the most.

Suggested fix: in `wait`, wait until no event comes for about 100 ms, but at most about 1 s after
the first event. In `watch_disk`, keep a minimum time between two looks (for example 250 ms). In the
core, do not ask a second `LoadNotes` while one waits: mark the load as stale and ask once more
when its answer comes.

### S75-2: a folder that is not there is never watched

Location: `src/runtime/folder_watch.rs:23-36`, `:59-62`.

Severity: low. Requirement: WRITE-16.

Problem: `follow` returns at once when the list of folders is the same, also when `on` is `None` or
a watched folder has lost its watch. The notes folder does not exist before the first note ("zendo
creates it with the first note", `notes.rs:91`), so in a new repository the notes are never
watched in that run. A folder that is removed and made again (a `rm -rf` and a checkout, a sync
tool) loses its inotify watch: the probe shows that a new file in it wakes nothing. A watcher thread
that ends (`Disconnected`) sets `on = None` for good. In each case only the poll of 1 s remains.

Suggested fix: keep the folders that have a watch. At each turn of the loop, try again the folders
that have none and exist now, and do the same after a `Remove` event of a watched folder itself or
after `Disconnected`.

### S75-3: a hidden open document is not watched

Location: `src/runtime/folder_watch.rs:71-72`.

Severity: low. Requirement: WRITE-16.

Problem: `shown` drops each path whose name starts with a dot, to skip the temporary file of a
write. The open document can be such a file (`.env`, `.gitignore`, a note `.x.md`, which the load
reads). The probe shows that a change of `.env` wakes nothing, so only the poll sees it.

Suggested fix: drop only the temporary file of zendo (`.<name>.zendo-<pid>-<n>.tmp`, from
`atomic::temp_beside`) and `name~~`, or count each event that names the open document.

### S75-4: the WRITE-31 reload is wider than the requirement

Location: `src/core/app/files.rs:115-119`, `tests/file_watch.rs:66-84`.

Severity: low. Requirement: WRITE-31 ("each read of that file that started earlier").

Problem: `LoadNotes` and `WriteNote` both go through the ordered lane (`executor.rs:55-61`,
`cmd.rs:273`). A load that the core asked for before a write runs and answers before the write
starts, while the core still has the write waiting, so `Docs::update` keeps the text of the model
(`docs.rs:220-223`). A load asked after a write waits for it (`Writer::settle`) and reads the new
file. So when `note_written` finds `load_waits()`, the load that waits started after the write and
reads after it. The reload makes that good answer stale and asks a second full load. With N writes
in flight in front of one load, the core asks N loads. The reload also fires for a write of a file
that no load reads. The test `a_load_from_before_a_write_is_old` calls `perform` outside the
executor and gives the answer after the write. The lane does not produce that order. The mutant
"always reload" survives.

Suggested fix: at `WritesMsg::Ask`, keep the ticket of the load that waits. At the end of that
write, reload only when that same ticket still waits. Or state in the code that the lane gives the
order, drop the reload, and test the order through the executor.

### S75-5: a slow in-place write is read halfway

Location: `src/runtime/folder_watch.rs:52-55`, `:71-73`.

Severity: low. Requirement: WRITE-11, WRITE-12.

Problem: an in-place save (VS Code, `>` in a shell, a slow disk) first truncates the file. The
watch wakes at that event, and the look runs 30 ms later. When the write takes longer, the look sees
a new mtime and the load reads a truncated file: the probe read `""`. A document with no unsaved
text shows empty until the next event. In write mode the editor merges "the whole text deleted"
with the unsaved text, and then a second change. The poll of 1 s had the same risk at a random
moment. The watch starts the look near the start of each write. `changes` drops all access events,
also `Access(Close(Write))`, which is the event at the end of a write.

Suggested fix: the quiet-time wait of S75-1. Let `Access(Close(Write))` count as an event, so that
a write that is still open keeps the look waiting.

### S75-6: test gaps and surviving mutants

Location: `src/runtime/folder_watch_tests.rs`, `src/runtime/sources_tests.rs`,
`src/core/app/files.rs:117`.

Severity: low. Requirement: WRITE-16, WRITE-24, WRITE-31.

Problem: no test opens a document outside the notes folder, or through a link, and changes it with
a long `disk_every`. The mutant that watches only the notes folder survives. Reads and the
lost-event branch have no test. The 30 ms wait has no test with a burst. See Mutations.

Suggested fix: a sources test with an open document in a second folder (and one through a symbolic
link) and `disk_every` of 60 s. A folder test where reads wake nothing. A burst test that counts the
wakes after the fix of S75-1. For S75-4, a test of the chosen behavior.

### S75-7: a watch that cannot start is silent

Location: `src/runtime/folder_watch.rs:30-36`.

Severity: low. Requirement: FAIL-1.

Problem: when `recommended_watcher` fails or no folder can be watched for a reason other than a
missing folder (for example the inotify limits `max_user_instances` and `max_user_watches`), the
source quietly falls back to the poll. FAIL-1 asks to show a failed dependency once. The
specification has no requirement for a different behavior.

Suggested fix: show the failure once (for example "the watch of the notes folder did not start:
<reason>; changes show within a second"). Or add a requirement to `other-writers.md` that the poll
is the silent fallback. That needs the review of the user.

### S75-8: a folder that is renamed away keeps its watch

Location: `src/runtime/folder_watch.rs:60`. New in the fix review of a05a6de2.

Severity: low. Requirement: WRITE-16.

Problem: the fix of S75-2 takes a watched folder as gone only at a remove event. inotify watches
the inode, and `notify` 8.2 tells a rename of the watched folder itself (`IN_MOVE_SELF`) as
`Modify(Name(From))` with the old path, and keeps the path in its map. The folder stays in
`watched`, so `follow` never watches the new folder at that path. A probe (`mv notes notes.old`,
`mkdir notes`, `follow`, a new file in `notes`): the new file wakes nothing within 2 s, and a file
written in `notes.old` wakes the look. Only the poll of 1 s sees the notes until the folders of
the look change. A sync tool or a script that swaps a folder by a rename does this.

Suggested fix: take a `Name` event whose path is a watched folder as `Told::Gone` too, and drop the
watcher (`on = None`) for such a folder, so that the next `follow` starts a new one (an `unwatch`
alone leaves the old descriptor in the map of `notify`).

### S75-9: two loads that are not needed

Location: `src/core/docs.rs:136`, `:165-168`, `src/core/app/files_msg.rs:152`,
`src/core/app/files_state.rs:210-213`. New in the fix review of a05a6de2.

Severity: low. Requirement: WRITE-31, WRITE-16.

Problem: (a) `load_before` holds one ticket per path, the one of the last write. Probe on the core:
write W1 of `a.md`, a load L, write W2 of `a.md`, then the end of W1 while L waits: the core asks a
new load. In the lane L runs after W1, so its answer was good; the fix says a load asked later is
not read again. (b) A look that sees a change while load L1 waits sets `again`. A load L2 that
starts after the look (a focus, a write of the agent) does not clear it, so the answer of L2 asks
L3. Probe: `ReloadSoon`, `Reload`, the old answer of L1, the answer of L2: L3 is asked. Each case
costs one full load of the notes in the ordered lane, no wrong text.

Suggested fix: (a) keep the ticket per write (the number of the write in `Writes`), or keep the
first ticket while a write of the path waits. (b) Clear `again` in `Files::reload`: a load that
starts after the look reads its change.

### S75-10: branches of the fix without a test

Location: `src/runtime/folder_watch.rs:47`, `:96-99`, `src/core/app/files_state.rs:249`. New in
the fix review of a05a6de2.

Severity: low. Requirement: WRITE-16, FAIL-1.

Problem: 3 of 11 own mutants survive the tests of `folder_watch`, `sources`, `files_state`,
`files_apply`, `latest`, `docs` and the binaries `file_watch`, `core_messages`, `undo`,
`write_conflicts`. X4: `wait` keeps a watcher whose thread ended; then each `recv_timeout` returns
at once and the source looks in a busy loop. X5: no `is_dir` filter; a notes folder that does not
exist yet gives a false "the watch did not start" message in a new repository. X6: no `take_again`
after a failed load; the change that a look saw waits until the next look. The code is right
(probes: a watcher with a closed channel starts again at the next `follow`; a failed load asks the
next one), but nothing keeps it right.

Suggested fix: three tests: a `FolderWatch` whose channel is closed starts again and wakes at a
change; a missing folder gives no `failure()`; `ReloadSoon`, then `LoadFailed` of the load that
waits, asks a load.

### S75-11: a writer with pauses longer than the quiet time

Location: `src/runtime/folder_watch.rs:12`, `:103`, `src/core/app/files_msg.rs:152`. New in the
fix review of a05a6de2. It is the open question "a minimum time between two looks".

Severity: low. Requirement: WRITE-16.

Problem: the cap of 1 s holds only while events come within 100 ms of each other. A writer that
pauses longer wakes one look per write. Probe through the executor, the sources and the core, 3,000
notes, dev build, 6 s: a note written each 150 ms gives 34 looks that saw a change and 22 loads;
the loads run back to back (`again` asks the next at each answer), and the process uses 5.95 s of
CPU, one core. Each 400 ms: 15 looks, 11 loads, 4.15 s of CPU. A save waits behind one load:
median 85 ms, at most 238 ms (150 ms), at most 526 ms (400 ms). A file that is no note, each
150 ms: only looks (15 ms each). Before 3955eaf3 the poll gave at most one look and one load a
second.

Suggested fix: add the minimum of the open question, for the load rather than the look: after a
load answers, the `again` load waits about 1 s (a wake timer of the core), or `wait` returns at
most once per 500 ms. A single change then still shows within about 100 ms.

### S75-12: writes that stay in `Loads`

Location: `src/core/docs/loads.rs:21-38`. New in the fix review of 00732c50.

Severity: low. Requirement: WRITE-31.

Problem: `answered` clears the first write of the path for `Failed`, and the writes up to the
written text for `Written`. The runtime does only the last of the writes that wait for a path
(WRITE-2), so one failure can answer several asked writes; the rest stay. A write whose answer is
`NoteOutside` or a backup that waits has no `Written` of its text either. The leftovers go only at
the next `Written` of the path, and `before` takes the first write with the text. Core probe: writes
of `A`, `X` and `Y`; the end of `A`; a failure; a load L; a write of `Y` while L waits; the end of
that write: no load, because the leftover `Y` of the failed run holds no ticket. In the runtime the
lane answers a load asked before a write before that write ends, so no old text arrives today: the
rule of the core is wrong, with no visible effect. Mutants that survive the whole suite: X17
(`Failed` clears nothing), X18 (`Renamed` does not move the writes), X26 (the write of a merge is
not kept).

Suggested fix: let the error go towards one load too many, never one too few: `before` looks at each
write up to the last one with the text, and the writes of a path go when `Writes` holds no write
of the path any more (after `Failed`, after a release with no write). Tests for a failure, a rename
(`note_placed`) and the write of a merge.

### S75-13: a busy wait for the gap

Location: `src/runtime/folder_watch.rs:118-121`. New in the fix review of 00732c50.

Severity: low. Requirement: WRITE-16.

Problem: `while let Some(left) = earliest… { all.extend(told.recv_timeout(left).ok()) }` calls
`recv_timeout` again after `Disconnected`, which returns at once. Probe: a `FolderWatch` with a
change in a closed channel and `woke` now: `wait` returns after 1.0 s and uses 98 of 100 ticks of
CPU. It happens only when the thread of the watcher ends with a change in the channel.

Suggested fix: on `Disconnected`, set `on = None` and leave the loop (or sleep for the rest of the
gap); a test with a closed channel and a recent wake.

### S75-14: answered writes stay in `Loads` while the path runs

Location: `src/core/docs.rs:164-168` (`writes_update`), `src/core/docs/loads.rs:29-32`
(`forget`). New in the fix review of 52737ddd.

Severity: low. Requirement: WRITE-31.

Problem: before 52737ddd, `Written` cleared the writes up to its text. Now `Written` clears
nothing, and the writes of a path go only when `Writes::runs` is false. The runtime answers the
writes of a path in order, so a write before the answered one can never end later. Core probe at
b7802096 (`Docs` alone): 500 saves of a text of 10 kB, each asked before the `Written` and the
`Ended` of the save before it: `Loads` holds 500 writes, about 5 MB, until the last answer, then
none. This happens when each write takes longer than the pause between two saves (the autosave
waits 1.5 s), for example on a slow network folder. `before` also compares the text with each
of them at each answer.

Suggested fix: at `Written`, drop the writes before the first write with that text. They are
older than the answered write. `before` keeps its rule, the last write with the text.

## Mutations

Each mutant ran with the tests of `folder_watch`, `sources`, `files_state` and the binaries
`file_watch`, `undo` and `write_conflicts` (41 to 43 tests). No mutant ran with the whole suite.

| Mutant | Change | Result |
| ------ | ------ | ------ |
| M1 | `wait`: no sleep of `BURST` | survives |
| M2 | `wait`: no drain of the events of the burst | killed by `a_rename_that_replaces_a_file_wakes_the_look` |
| M3 | `changes`: an access counts as a change | survives |
| M5 | `changes`: no wake for a lost event or an event with no path | survives |
| M9 | `folders_of`: only the notes folder | survives (S75-6) |
| M12 | `note_written`: no WRITE-31 reload | killed by `a_load_from_before_a_write_is_old` |
| M13 | `note_written`: a reload at the end of each write | survives (S75-4) |

5 of 7 mutants survive.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S75-1 | a05a6de2: `wait` waits for 100 ms of quiet, at most 1 s after the first event; `FilesMsg::ReloadSoon` sets `again` while a load waits, and the answer (or the failure) of that load asks the next; tests `a_burst_wakes_the_look_once_when_it_ends`, `a_busy_folder_gives_few_looks`, `a_load_that_waits_takes_the_next_one` | a critic with a new context that did not write the fix | accepted | Probe through the executor, the sources and the core, real folders, dev build: a `git checkout` of 3,000 notes (0.43 s) gives 1 look and 1 load, saves during it 20 ms median, 35 ms most; 3,000 more notes, one each 1 ms: 4 looks, 4 loads, about 1 s apart, saves 20 ms median, 257 ms most (one load of 6,000 notes in front); a note each 10 ms for 5 s: 5 looks, 5 loads, saves 11 ms median, 294 ms most. At most one load is in the lane at a time. Mutants X1, X2, X7 killed. Writers with pauses longer than 100 ms: S75-11; extra loads: S75-9. |
| S75-2 | a05a6de2: `watched` holds the folders with a watch; `follow` tries each other folder that exists at each turn; a remove event of a watched folder drops it; a watcher whose thread ended starts again; test `a_folder_that_comes_later_is_watched` | a critic with a new context that did not write the fix | accepted | The test covers a later folder and a folder removed and made again; X3 killed. Probe: a `FolderWatch` with a closed channel sets `on = None`, and the next `follow` watches again and wakes at a change (X4 survives the tests: S75-10). A folder renamed away is not covered: S75-8. |
| S75-3 | a05a6de2: `changes` drops only `.<name>.zendo-…tmp` and `name~~`; test `a_hidden_document_wakes_the_look` | a critic with a new context that did not write the fix | accepted | Loop probe: an open `.env` at the root changed by another program shows in the core after 122 ms. A hidden file that is no note, written each 10 ms for 5 s with no saves: about one look a second, no `DiskSeen`, no load, 210 ms of CPU. |
| S75-4 | a05a6de2: `Docs::write` keeps the ticket of the load that waits (`load_before`), and `note_written` reloads only when that ticket still waits (`Latest::waiting`); test `a_load_asked_after_a_write_is_not_read_again` | a critic with a new context that did not write the fix | accepted | Core probes: L, W, answer of L, end of W: no load; L, W, end of W first: a load (WRITE-31, `a_load_from_before_a_write_is_old` passes); L1, W, `Reload` L2, end of W: no load; write of `a`, L, write of `b`, end of `a`: no load. X10 (the old rule) killed. A later write of the same file decides for an earlier one: S75-9. |
| S75-5 | a05a6de2: the quiet time of S75-1, and `Access(Close(Write))` counts as a change; tests `a_slow_write_wakes_the_look_after_it_ends`, `lost_events_count_as_a_change` | a critic with a new context that did not write the fix | accepted | Loop probe on the open note: a write in place with pauses of 60 ms: the core holds only the old and the whole text; with pauses of 150 ms it holds `""` and each part, as the poll did at a random moment: a write that pauses longer than the quiet time stays out of reach, as the finding expected. X9 killed (by the unit test only). |
| S75-6 | a05a6de2: tests `the_folder_of_the_open_document_is_watched` (a second folder and a symbolic link, `disk_every` 60 s), `a_read_wakes_nothing`, `lost_events_count_as_a_change`, the burst tests, and the S75-4 test | a critic with a new context that did not write the fix | accepted | The gaps of the finding are closed: M3, M5, M9 and M13 of the review are covered by these tests. The new branches of the fix have gaps of their own: S75-10 (X4, X5, X6 survive). |
| S75-7 | a05a6de2: `FolderWatch::failure` keeps the first reason of a folder that exists and cannot be watched, or of a watcher that does not start; `watch_disk` sends `Msg::WatchFailed` once; the core flashes it; tests `a_watch_that_does_not_start_is_told_once`, `a_watch_that_does_not_start_is_told` | a critic with a new context that did not write the fix | accepted | Loop probe: an open document in a folder with mode 0311: one flash "the watch of the folders of the notes did not start (…/away: Permission denied (os error 13) about ["…/away"]): changes show within a second", no second one; changes show by the poll after 172 to 859 ms. X8, X12 killed; X5 survives (S75-10). The text names the path twice, the second time in the debug form of `notify`, and says "of the notes" for the folder of an open document: cosmetic. |
| S75-8 | New in the fix review of a05a6de2. | | | |
| S75-9 | New in the fix review of a05a6de2. | | | |
| S75-10 | New in the fix review of a05a6de2. | | | |
| S75-11 | New in the fix review of a05a6de2. | | | |
| S75-7 | fix review of 00732c50: `reason` gives the error without the path; the message says "the notes folder" (the first folder of `folders_of`) or "the folder of the open document"; test `the_failure_names_the_folder_once` | a critic with a new context that did not write the fix | accepted | The flash is now "the watch of the notes folder <path> (Permission denied (os error 13)) did not start: changes show within a second"; a watcher that does not start says "the folders of the documents (<reason>)". X24 (the labels swapped) and X25 (the `notify` error with its path) killed. |
| S75-8 | fix review of 00732c50: a remove or a `Modify(Name(_))` event whose path is a folder of the watch is `Told::Gone`; `wait` drops the watcher (`on = None`), and the next `follow` starts a new one at the paths; test `a_folder_renamed_away_is_watched_again_at_its_path` | a critic with a new context that did not write the fix | accepted | X13 (only a remove is gone) and X14 (the watcher stays, `watched` cleared) killed. Probe: 20 renames of the watched folder, each made again and followed: 3 threads before and after, no watcher thread stays. A rename into the path of a folder that is not watched yet also starts the watch again: no harm. No event of a folder that stays at its path is a `Gone`, so no loop of new watchers. |
| S75-9 | fix review of 00732c50: `Loads` keeps for each write that has no answer its text and the load that waited; `Written` clears up to its text, `Failed` the first, `Renamed` moves them; `Files::reload` clears `again`; tests `the_ticket_of_a_load_is_kept_for_each_write`, `an_answered_write_keeps_no_load`, `a_load_that_starts_after_a_look_takes_its_change` | a critic with a new context that did not write the fix | accepted | Both cases of the finding are closed: X15 (the last ticket of the path, the old rule), X16 (`Written` clears nothing), X27 (`Written` clears all) and X19 (`reload` keeps `again`) killed. A failure that answers several writes leaves the others, and a leftover hides a later ticket: S75-12 (X17, X18, X26 survive). Default (2), a write that the core sends again after a backup records no load: safe. The lane answers a load asked before that write before the write ends, so no old answer comes after it; the `Written` of that text clears the first write with the text, at most one load too many. |
| S75-10 | fix review of 00732c50: tests `a_watcher_whose_thread_ended_starts_again`, `a_folder_that_is_not_there_is_no_failure`, `a_failed_load_takes_the_next_one_that_a_look_asked` | a critic with a new context that did not write the fix | accepted | X4 (as X20: the ended watcher is kept), X5 (as X21: no `is_dir`) and X6 (as X22: no load after a failed load) each killed by its test. The new wait for the gap has a branch of its own with no test: S75-13. |
| S75-11 | fix review of 00732c50: `GAP` of 1 s between two wakes of `wait`; the events of the gap go into the wake; test `a_writer_with_pauses_wakes_the_look_about_once_a_second` | a critic with a new context that did not write the fix | accepted | Loop probe (`Executor`, `Sources` and the core, 3,000 notes, dev build, 6 s of writes of one note): each 20 ms: 5 looks, 5 loads; each 150 ms: 6 looks, 6 loads, 1.5 s of CPU (before: 22 loads, 5.95 s); each 400 ms: 6, 6; each 1,100 ms: 6, 6, one per write. Loads 1.00 to 1.12 s apart; after each run the core holds the last text of the note. X23 (`GAP` 0) killed. Default (1) is safe: no event is lost, a change in the gap shows at most about 1 s later (up to 2 s after the first event in a folder that never goes quiet), and the source follows a new open document that much later. A poll look can come right before a wake: one more look, no load, as the poll look saw no change. |
| S75-12 | fix review of 52737ddd: `Loads::before` takes the last write of the text; `Docs::writes_update` takes each message of the writes but the `Ask` and drops the writes of a path when `Writes::runs` is false (the check was `text_of` in 52737ddd); `Renamed` moves them; the write of a merge records its load; tests `a_failure_leaves_no_write_that_hides_a_load`, `a_write_that_moved_keeps_its_load`, `the_write_of_a_merge_keeps_its_load`, `the_last_write_of_a_text_keeps_its_load`, `the_loads_of_the_writes_go_with_the_writes` | a critic with a new context that did not write the fix | accepted | Judged on b7802096. Mutants on the tests of `docs`, `files`, `writes` and `load` (216): `forget` that keeps the writes (X17) fails `the_loads_of_the_writes_go_with_the_writes`; `before` with the first write of the text fails `the_last_write_of_a_text_keeps_its_load` and `a_failure_leaves_no_write_that_hides_a_load`; `Renamed` that does not move the writes (X18) fails `a_write_that_moved_keeps_its_load`; no load for the write of a merge (X26) fails `the_write_of_a_merge_keeps_its_load`; `Msg::Writes` past `writes_update` fails `the_loads_of_the_writes_go_with_the_writes`. The last write of a text waited for a load at least as late as each earlier one, so the rule asks one load too many, never one too few. `Ask` does not go through `writes_update`. That is safe: it ends no write, and `Sent` follows it through `writes_update`. The writes are kept until the path is quiet: S75-14. |
| S75-13 | fix review of 52737ddd: `Disconnected` in the wait for the gap leaves the loop and drops the watcher (`on = None`); test `a_watcher_that_ends_in_the_gap_does_not_spin` | a critic with a new context that did not write the fix | accepted | Judged on b7802096. The test makes a closed channel with a change and a recent wake. Mutants on the `folder_watch` tests: a loop that goes on after `Disconnected` fails the test after 1.0 s, and no `ended` (the watcher kept) fails its `on.is_none()` check. A watcher that ends in the quiet wait, before the gap, breaks that loop; the gap loop then gets `Disconnected` at once, or with no gap the next `wait` drops the watcher and returns. No path spins. |
| S75-14 | New in the fix review of 52737ddd. | | | |
| S75-14 | fix review of fd6885d9: `Loads::written` drops, at `Written`, the writes of the path asked before the first write of the written text; `before` keeps its rule (the last write of the text); test `a_written_text_ends_the_writes_asked_before_it` (500 saves, then `Written` of save 498: 2 writes stay) | a critic with a new context that did not write the fix | accepted | Fix review of fd6885d9: accepted. Without the drain the test holds 500 writes and fails; a drain that also drops the written text fails it too. `note_written` asks `load_from_before` with the written text before the `Written` goes to `Loads`, so the drain cannot change that answer. The runtime answers the writes of a path in order, so no `Written` comes later for a dropped write. A written text that is not one of the asked texts drops nothing, as before the fix. A text asked twice keeps the writes from its first ask on until the path is quiet: the bound is the writes since that ask, no defect. |

## Checks run

In the worktree `critic-s0-s72c` (detached at 3955eaf3):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  is clean; 2,428 tests passed, 7 skipped; the doc tests pass.
- The probes above, on real folders: they show the behavior of S75-1, S75-2, S75-3 and S75-5.
- 7 manual mutants (see Mutations).

In the worktree `critic-s0-s75f` (detached at a05a6de2), for the fix review:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clippy
  is clean; 2,459 tests passed, 7 skipped; the doc tests pass. Code limits hold
  (`folder_watch.rs` 140 lines, `files_state.rs` 296, `files.rs` 291); the new tests name WRITE-11,
  WRITE-16, WRITE-31, FAIL-1 and MSG-7, all in tables.
- A loop probe (removed after the review): `Executor`, `Sources` and the core in one loop with no
  terminal, on real folders and a real git repository: the checkout, the bursts, the busy folders
  and the save latency of S75-1 and S75-11, the slow write, `.env`, the refused folder, 5 s of idle
  (no `DiskSeen`, no load; 100 ms of CPU for the whole probe process with its own loop).
- Core probes of the WRITE-31 races and of `ReloadSoon` with a load that fails (S75-4, S75-9).
- `FolderWatch` probes: a folder renamed away (S75-8); a watcher whose thread ended.
- 11 own mutants, each with the tests of `folder_watch`, `sources`, `files_state`,
  `files_apply`, `latest`, `docs` and the binaries `file_watch`, `core_messages`, `undo`,
  `write_conflicts` (225 tests): X1 no quiet wait, X2 no cap, X3 no drop of a removed folder, X7 no
  load after the answer, X8 no `WatchFailed`, X9 no `Close(Write)`, X10 the old WRITE-31 rule, X12
  told each time: killed. X4 a watcher that ended is kept, X5 no `is_dir` filter, X6 no load after
  a failed load: survive (S75-10).

In the worktree `critic-s0-x7` (detached at 00732c50), for the fix review of S75-7 to S75-11:

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast` and
  `cargo test --doc`: clippy is clean; 2,505 tests passed, 7 skipped; the doc tests pass. Code limits
  hold (`docs.rs` 290 lines, `files_state.rs` 299, `folder_watch.rs` 166, `loads.rs` 40).
- A loop probe (removed): `Executor`, `Sources` and the core with no terminal, writers of 20, 150,
  400 and 1,100 ms (S75-11).
- Core probes (removed): a failure that answers several writes, a rename by `note_placed` (S75-12).
  `FolderWatch` probes: 20 renames and the threads; a closed channel in the gap (S75-13).
- 15 own mutants on the tests of `folder_watch`, `files_apply`, `sources`, `docs`, `files_state`,
  `latest`, `writes` and the binaries `file_watch`, `write_conflicts`, `undo`, `core_messages`;
  the survivors again on the whole suite. Killed: X13, X14, X15, X16, X19, X20, X21, X22, X23, X24,
  X25, X27. Survive the whole suite: X17, X18, X26 (S75-12).

In the worktree `critic-s0-g5` (detached at b7802096), for the fix review of 52737ddd (S75-12,
S75-13):

- `cargo clippy --all-targets -q -- -D warnings`, `cargo nextest run --no-fail-fast -j 16` and
  `cargo test --doc`: clippy is clean; 2,675 tests passed, 8 skipped; the doc tests pass.
- 7 own mutants (above, in the verdicts), each killed by the named test.
- A core probe (removed): 500 saves that overlap their answers (S75-14).
