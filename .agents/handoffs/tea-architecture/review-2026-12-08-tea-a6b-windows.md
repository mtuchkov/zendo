---
status: "completed"
date: "2026-12-08"
scope: "commit 75edbb09, stage 1 of plan item A6b: `src/text/windows/`, `src/runtime/line_scan.rs`; commit c33f87bf, stage 2 (the reads off the loop) and the fixes of A6W-1 to A6W-9; commit 2b2289ea, the fixes of A6W-20 to A6W-27; commit 1c204cf1, the fixes of A6W-20 and A6W-30 to A6W-35; commit 9c823fb7, the fixes of A6W-20, A6W-30, A6W-33 and A6W-40 to A6W-43; commit 73f42fc9, the fixes of A6W-41, A6W-50 and A6W-53; commit 2037bc04, the fixes of A6W-41, A6W-50 and A6W-60; commit c2701401, the fixes of A6W-41 and A6W-70; commit 360df68a, stage 3a (read mode from the windows) and the fixes of A6W-51 and A6W-52; commit 3584cbff, stage 5a (the edits and the save of a large document); commit 8d38b7fc, the fixes of A6W-90 to A6W-92"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: A6b stage 1, the windows of a large document

The review covers the model of the windows of a large document and its sparse line index, the
first stage of plan item A6b. The model is not wired in yet. Result: the index and the ring are
correct for the cases checked; the planner `want` can ask for the same read forever, and the model
cannot tell a changed file or a stale read.

## Scope

Reviewed: `src/text/windows/{mod,index,plan,look,ring}.rs` and their tests,
`src/runtime/line_scan.rs` and its tests, against the A6 and "A6b stages" paragraphs of the plan.

Not reviewed: stages 2 to 7, which do not exist yet. The requirements are drafts without IDs.

Evidence: each finding marked "shown" was reproduced by a test that was added to a scratch copy
of `src/text/windows/mod_tests.rs` and then removed.

## Findings

| ID    | Severity | Location                       | Finding                                                                                     | Requirement | Outcome |
| ----- | -------- | ------------------------------ | ------------------------------------------------------------------------------------------- | ----------- | ------- |
| A6W-1 | high     | `src/text/windows/plan.rs:38`  | `want` returns the same read again and again when the view does not fit the ring (shown).  | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-2 | high     | `src/text/windows/mod.rs:127`  | `take` accepts text of a file that changed with the same length or grew (shown).           | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-3 | medium   | `src/text/windows/mod.rs:140`  | A read that ends late pushes out the window of the current view (shown).                    | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-4 | medium   | `src/text/windows/mod_tests.rs:150` | The property test caps the reads at 4 and does not check views that do not fit.        | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-5 | low      | `src/text/windows/mod.rs:127`  | `take` keeps an empty place read as a window; the ring list grows without a bound (shown). | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-6 | low      | `src/text/windows/plan.rs:61`  | When a block is longer than the pinned cap, the tail read does not reach the end (shown).  | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-7 | low      | `src/text/windows/plan.rs:48`  | No test checks that reads are in whole blocks; a mutant that drops the rule passes.        | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-8 | low      | `src/text/windows/mod.rs:6`    | No test keeps the model free of IO; `src/text` is outside the core checks.                 | A6b draft   | fixed (c33f87bf; fix review accepted) |
| A6W-9 | low      | `src/text/windows/mod.rs:127`  | `take` copies each place read into the ring on the loop; `NotHeld` mixes two states.       | A6b draft   | fixed (c33f87bf; fix review accepted) |

### A6W-1: `want` never settles for a view that does not fit the ring

`want` asks for a read while a line of the view is not held. When the reach of the view is longer
than the ring, the read starts at the first line of the view and stops at the ring cap. The lines of
the view after the cap are never held, so the next `want` gives the same read. Two cases:

- A line longer than the ring, followed by more view lines: text `"a\n" + "x"*100 + "\nb\n"`,
  budget 80, margin 0, block 4, view `1..3`: ten calls of `want`, ten equal reads.
- A view whose bytes exceed the ring: `numbered(1000)`, budget 400 (ring 300), view `500..540`
  (400 bytes): ten equal reads.

Stage 2 reads while `want` says so; it would read the disk without an end. Lines of minified JSON
or logs make the first case real with the default budget.

Suggested fix: define the target of `want` as "the lines of the view that a read of the ring from
the first not-held view line can hold", and return `None` when the windows already hold the read
that `want` would give (the read is a fixed point). Add a property: after `take(want(v))`,
`want(v)` is `None` for every view, also one that does not fit.

### A6W-2: a change of the file is not seen

`take` refuses only text of another length (`Refused::Length`). A change that keeps the length, or
that adds bytes after the read, is taken as the file of the index. Shown: index of `"aa\nbb\ncc\n"`,
text `"a\nbbb\ncc\n"` taken; `line(0)` is `Held("a")`. The newline counts of the index then do not
match the text: `start_of` finds the wrong line, silently. `index_file` also records nothing of the
file it scanned (length, modification time), and a file that grows during the scan gives an index
of a state that never existed on disk. The doc comment of `Refused::Length` says "the file
changed", which promises more than the check gives.

Suggested fix: keep the identity of the scanned file (length and modification time, read before
and after the scan) in the index or next to it; stage 2 checks it at each read and drops the
windows and indexes again when it differs. Record the assumption in the doc of `Windows` and add
the failure behavior to the draft requirements (the failure default: a dependency that changes
during use).

### A6W-3: a late read pushes out the window of the view

Reads end off the loop and in any order. `take` puts each place read into the ring and pushes out
the oldest windows, with no notion of the current view. Shown: `numbered(1000)`, budget 1000,
`r1 = want(300..340)`, `r2 = want(600..640)`; `take(r2)` then `take(r1)`: line 600 is no longer
held and `want(600..640)` asks again. With prefetch (stage 4) the same happens on each read ahead
that is larger than the free room. The fix of the earlier loop (the read includes the lines of
place windows) is complete only for one read at a time.

Suggested fix: give each `Read` a ticket or generation, and let `take` refuse a read that is older
than the last `want` of the view; or keep the window of the current view out of eviction and
evict prefetch windows first.

### A6W-4: the property test hides loops

`the_windows_hold_the_file` calls `scroll(.., 4)`, which stops after four reads, and checks the
rounds only when the view fits (`fits`). A mutant that never settles for a view that does not fit
passes. A6W-1 passes for this reason.

Suggested fix: assert for every view that `scroll` ends in fewer rounds than the cap, and that
each view line up to the ring reach is held.

### A6W-5: empty place reads pile up

`take(&Read { kind: Place, bytes: 16..16 }, vec![])` is accepted and adds an empty slot to the
ring. Shown: 1,000 such calls give 1,000 windows in `held()`. The slots are outside the budget.
`want` does not make such reads today; stage 2 may.

Suggested fix: refuse an empty read in `take` (`Refused::Size` or a new variant), or skip it in
`Ring::push`.

### A6W-6: the tail is not the tail when a block is longer than the pinned cap

`back` returns `last..last + cap` when the last block alone is longer than the cap: the start of
the last block, not the end of the file. Shown: `numbered(100)`, budget 80, margin 1, block 64:
the tail read is `960..970` of 1,000 bytes. With the defaults (cap 1.25 MiB, block 64 KiB) this
does not occur, but the property test runs it and the doc says the tail holds the end.

Suggested fix: return `end - cap..end` cut to whole chars in `look`, or no tail; or require
`budget / 8 >= block` in `Windows::new` and assert it.

### A6W-7: the rule of whole blocks is not tested

The module doc says each read starts at a block start and ends at a block end or at the end of the
document. A mutant of `forward` that reads `cap` bytes (`let blocks = cap;`) passes all tests of
`text::windows`. The other hand mutants were caught: the read without the lines of place windows,
`\r` kept in a whole line, the ring cap of one pinned window only, no cut at a whole char, a long
line held only when whole, and `newline_block` off by one.

Suggested fix: in `the_windows_hold_the_file`, assert for each read of `first_reads` and `want`
that it starts at a block start and ends at a block end, at the end of the document, or inside
its first block when that block is longer than the cap.

### A6W-8: the purity of the model is not checked

The module doc says "the model does no IO", and today it does none. `tests/core_source.rs` checks
only `src/core`, and `src/text` holds the clipboard, which does IO. A later change can add a read
to `src/text/windows` without a failed test.

Suggested fix: add `src/text/windows` to the folders that the IO check of `tests/core_source.rs`
scans, or a test of its own with the same marks.

### A6W-9: gaps of the API for stages 2 and 3

- `take` gets a `Vec<u8>` and copies it into the ring on the loop: up to 7.5 MiB a copy, and for
  that time the memory is the budget plus the read. Stage 2 can read into the room of the ring off
  the loop only with an API that hands out that room, or it accepts the copy; the plan should say
  which.
- `Line::NotHeld` stands for a line past the end and for a line not read yet. Stage 3 shows a
  "loading" row only for the second; it has to ask `index().lines()` each time.
- `Read` has no ticket (see A6W-3), and the index has no file identity (see A6W-2).
- `want` gives one read for the view; stage 4 needs a read ahead that does not push out the view
  window (see A6W-3).

Suggested fix: add `Line::Loading` (or `NotRead`) apart from past the end; decide in the plan of
stage 2 between the copy and a read into the ring; carry the ticket and the file identity in
`Read`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A6W-1   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `want` gives `None` when a window holds the read that it would give; both cases of the finding read once (`a_view_longer_than_the_ring_is_read_once`). Mutant `(missed && !held)` to `missed`: 2 tests fail. |
| A6W-2   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `Stamp` (length, mtime, inode) before and after each scan and read; the scan also compares the bytes of the index. Mutant without the inode: the rename test fails; mutant without the mtime: the same-size test fails. The mtime tick leaves a gap: A6W-22. |
| A6W-3   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `Large::read` drops an answer that is not the latest of its kind. Mutant that ignores `resolve`: 3 tests fail. `Windows::take` still takes any read: the rule holds only through `Large`; a read ahead is open in A6W-26. |
| A6W-4   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | The property asserts one round at most and `want == None` for every view, and that each line in reach is held. The A6W-1 mutant fails the property. |
| A6W-5   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `Ring::push` keeps no empty window. Mutant without the check: 2 tests fail. |
| A6W-6   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `back` gives no tail when the last block is longer than the cap; `planned` asserts that a tail ends at the end. Mutant with the old tail: 2 tests fail. |
| A6W-7   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `planned` checks each read. The mutant `let blocks = cap;` that passed in stage 1 now fails 2 tests. |
| A6W-8   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `the_models_outside_the_core_are_pure` scans `src/text/windows` for IO, clock and handle marks. Mutant with `std::fs::read` in `mod.rs`: the test fails. |
| A6W-9   | c33f87bf | critic of stage 2, 2026-12-09 | accepted | `Line::NotRead` apart from `Line::Past` (mutant: 4 tests fail); the ticket and the stamp are in `LargeCmd`; the doc of `large.rs` decides the copy on the loop (MODEL-2). The read ahead that keeps the view window is open in A6W-26. |
| A6W-20  | 2b2289ea | critic of the fixes, 2026-12-09 | rejected | The loop is bounded: `RETRIES` changes in a row stop the owner with `CHANGING`, rows show `Failed`, the next `show` scans once more (mutant `if true` for the retry check: `a_file_that_keeps_changing_fails` fails). The append path is tested (mutant `resume` gives `None`: `an_append_extends_the_scan` fails; mutant without the check of the old last block: `a_change_before_the_old_end_scans_the_whole_file` fails). Rejected for two defects of the fix: the append path takes a rewrite of an early block plus an append as an append and keeps stale windows (A6W-30); a file that grows while its scan runs never opens, and each `show` after the stop scans the whole file again (A6W-31). The line `changes.min(RETRIES - 1)` in `show` has no effect: the mutant without it passes, and one more change stops the owner either way. |
| A6W-21  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | One place read in flight (mutant without the wait check: 2 tests fail); the owner asks the read of the latest view after each answer (mutant: `one_read_of_the_place_is_in_flight` fails); `keeps` refuses a late read that pushes out a window of the view (mutant `keeps` always true: 2 tests fail); the stop flag stops a read and a scan between blocks (mutant without each check: `a_cancelled_read_stops`, `a_cancelled_scan_stops` fail). The order of eviction in `keeps` is not tested: A6W-32. In flight at most: the place, the read ahead, the head and the tail, about 17.5 MiB with the default shape; bounded. |
| A6W-22  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | `Stamp` has the ctime with nanoseconds and the device; each read checks the SHA-256 sum (8 bytes) of each whole block (mutant `sum_fits` always true: `a_rewrite_with_the_same_stamp_answers_changed` fails; mutant without the ctime: `a_change_with_the_old_time_answers_changed` fails). The device has no test. Memory of the sums: 8 bytes per 64 KiB, 128 KiB at 1 GB; fine. Time: see A6W-33. |
| A6W-23  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | A range past the stamp answers `Past` before any IO (mutant that answers `Changed`: `a_read_past_the_end_is_refused` fails). The branch `length > MAX_READ` has no test (mutant without it passes): A6W-32. |
| A6W-24  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | A good read clears the failure (mutant: `a_good_read_clears_the_failure` fails); a failed scan is tried on the next `show` (mutant: 2 tests fail); rows show `Row::Failed` (mutant `Loading` always: 3 tests fail); a missing file on a read answers `Changed` (mutant: `a_missing_file_fails` fails). |
| A6W-25  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | `LargeDocs` never gives a number twice (mutant without `next += 1`: the registry test fails); an owner drops an answer for another document (mutant: `an_answer_that_no_request_waits_for_is_dropped` fails). |
| A6W-26  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | The `ahead()` slot (mutant that ignores the wait: `a_read_ahead_keeps_the_window_of_the_view` fails), the ask after a good answer, and `estimated_bytes` (mutant: its test fails) are in. The route in `step.rs` has no test: the mutant `Msg::Large(_) => {}` passes all 2,021 tests of `--lib`, and `Docs` has no way to open a large document yet: A6W-34. |
| A6W-27  | 2b2289ea | critic of the fixes, 2026-12-09 | accepted | `a_command_answers_through_the_runtime` runs both commands through `perform` (mutant without the arm of `Cmd::Large`: it fails); `a_cancel_stops_a_read_that_runs` cancels a running task through the executor and gets no answer. The executor test runs a stand-in perform, not `range_read::perform`; `a_cancelled_read_stops` covers the read side. |
| A6W-20  | 1c204cf1 | critic of the fixes, 2026-12-09 | rejected | The retries count only real changes (A6W-31), and a stop waits for `touched` (mutants below). Rejected again for the same defect in a narrower case: a rewrite in place of a block that no window holds, while the file grows, gives scans and reads without an end, and no failure is told (A6W-40). A good read of the tail resets `changes` between two failed reads of the place, so `RETRIES` never trips. |
| A6W-30  | 1c204cf1 | critic of the fixes, 2026-12-09 | rejected | `resume` checks the held blocks (mutant `take(0)` on `held`: `a_rewrite_of_a_held_block_and_an_append_scans_the_whole_file` fails), the last whole block (mutant without `checked.extend`: `the_last_whole_block_is_checked` fails) and the last part. Rejected for two defects of the rule "a block that no window holds is checked by its read": the scan after that read fails does not check the block of the read, so it resumes again and the read fails again (A6W-40); until such a read, the index of the changed block is stale, and the line numbers after it are wrong (A6W-41). |
| A6W-31  | 1c204cf1 | critic of the fixes, 2026-12-09 | accepted | A scan reads up to the length at its start (mutant that reads to the end: `a_file_that_grows_during_its_scan_has_more` fails) and says `more` (mutant `more: false`: the same test fails); a read accepts a grown stamp and tells it (mutants: `a_read_of_a_grown_file_tells_it` fails); a first scan with `more` goes on once (mutant: `a_file_that_grows_while_scanned_opens` fails); one scan for each view (mutants without `extended` and without its reset in `show`: `a_read_of_a_grown_file_is_news` fails); a stop keeps the scan and shows nothing (mutants: `a_stop_keeps_the_scan_before` fails). `show` never scans. Open: no test sees the document again after `touched`, and `touched` cancels a scan that runs (A6W-43). |
| A6W-32  | 1c204cf1 | critic of the fixes, 2026-12-09 | accepted | Mutant without `.rev()` in `keeps`: `a_late_read_pushes_out_the_oldest_window_first` fails. Mutant without `length > MAX_READ`: `a_read_past_the_end_is_refused` fails. Mutant with device 0 in `stamp`: `the_stamp_names_the_device_and_the_inode` fails. The `min` line is gone. |
| A6W-33  | 1c204cf1 | critic of the fixes, 2026-12-09 | rejected | The cost is fixed: 35 ms for 200 MB in a release build on the review machine, against 17 ms for a round of xxh64. The claim on one word is true: for a given state, each step is a bijection of the word, and each later step, the length and the final mix are bijections of the state, so the sum of a block of the same length changes. Rejected for a weakness that SHA-256 did not have: a change of bit 63 of a word and of bit 28 of the next word keeps the sum for any data, and a plain xor or a plain sum passes all tests (A6W-42). |
| A6W-34  | 1c204cf1 | critic of the fixes, 2026-12-09 | accepted | `an_answer_goes_through_the_step_to_its_owner` opens through `Docs` and sends the answer through `step::update`; mutant `Msg::Large(_msg) => {}` in `step.rs`: it fails. |
| A6W-35  | 1c204cf1 | critic of the fixes, 2026-12-09 | accepted | Mutant without the new branch: `a_line_not_read_has_an_estimated_length` fails (64 against 192). A line whose newline is in the next block keeps the average of its block (strict `>`); the suggested fix allowed it. |
| A6W-20  | 9c823fb7 | critic of the fixes, 2026-12-09 | accepted | The loop of A6W-40 ends (see A6W-40). A file that keeps changing still stops after `RETRIES` changes when the view stays (mutant: a new view that ends the row also after a stop: `a_file_that_keeps_changing_fails` fails). A view that moves resets the row, so a file that changes at each read is not stopped while the user scrolls: A6W-52. |
| A6W-30  | 9c823fb7 | critic of the fixes, 2026-12-09 | accepted | The stale text of the windows after a rewrite plus an append is closed: the held blocks, the bytes of the read that saw the change and the spot are checked before an extension. The stale line numbers are the open part of A6W-41 (A6W-50). |
| A6W-33  | 9c823fb7 | critic of the fixes, 2026-12-09 | accepted | No SHA-256: a stand-alone release build of `block_sum.rs` sums 200 MB in blocks of 64 KiB in 18 ms, against 21 ms for a reference xxh64 and 69 ms for a plain newline count. |
| A6W-40  | 9c823fb7 | critic of the fixes, 2026-12-09 | accepted | The scan after a `Changed` read checks the bytes of that read (mutant without `doubt` in `held`: `the_scan_after_a_changed_read_checks_its_bytes` fails); only a good read of the same part ends the row (mutant `if true`: `a_good_read_of_another_part_keeps_the_count_of_changes` fails); a new view ends it (mutant without the reset: `a_new_view_ends_the_count_of_changes` fails). The real-file test `a_rewritten_block_in_a_growing_file_ends` passes also without `doubt`, as the spot reaches block 9 in its second scan; it fails only without both (A6W-53). A file that keeps changing while the view moves is bounded per view and per change, not stopped: A6W-52. |
| A6W-41  | 9c823fb7 | critic of the fixes, 2026-12-09 | rejected | The spot moves round a file of a fixed length (mutants without the spot, and with a spot that does not move: `each_scan_checks_the_next_blocks_in_turn` and `a_rewrite_between_the_windows_is_found_by_the_next_scan` fail). Rejected: in a file that grows before each scan, the spot reaches the old end and then follows the end; it never starts from 0 again, so the limit ceil(length / budget) of the plan does not hold for a growing log, the case of the finding (A6W-50). |
| A6W-42  | 9c823fb7 | critic of the fixes, 2026-12-09 | accepted | The lanes after each stripe are the lanes of xxh64 (a reference xxh64 that gives the known values for "" and "Nobody inspects the spammish repetition"; random inputs of 32 to 65,537 bytes in chunks of 7 bytes). The end is not xxh64, as the doc says, and each step of it is a bijection of the state, so the claim on one word holds. The two-bit pairs of the finding keep no sum (0 of 24,564 pairs of word i and i + 4). The tests do not reject two weaker rounds (A6W-53). |
| A6W-43  | 9c823fb7 | critic of the fixes, 2026-12-09 | accepted | A touch during a scan does not cancel it (mutant: `a_touch_while_a_scan_runs_scans_once_more_after_it` fails), and two touches give one more scan; the scan after the answer runs (mutant: the same test fails); a stop ends at `touched` (mutant that keeps `stopped`: `a_stopped_document_shows_again_after_the_watch` fails). `again` after a failed scan has no test (A6W-53). A watch that tells of the file faster than a scan ends still keeps the document from showing: A6W-51. |
| A6W-41  | 73f42fc9 | critic of the fixes, 2026-12-09 | rejected | The spot starts from 0 again after the old end of a file that grows by one line before each scan (see A6W-50). Rejected: the limit of the plan, ceil(length / budget) scans, does not hold in a growing file. A round ends only when the spot passes the length of the scan before, which moves on with each append. A growth of a quarter of the budget for each scan makes a round of 4 scans for a file of 3 budgets; a growth of the budget or more for each scan gives no round at all (A6W-60). |
| A6W-50  | 73f42fc9 | critic of the fixes, 2026-12-09 | rejected | `indexed` starts the spot from 0 when its end reaches the old length (mutant with the old line: `the_spot_starts_again_in_a_growing_file` and `a_rewrite_after_the_spot_passed_the_end_is_found` fail; mutant with a spot that stays at 0: these two and two older tests fail). The case of the finding is closed: one line for each scan. Rejected for the same defect in a narrower case: when the file grows by the budget or more between two scans, the spot never reaches the old end, follows the end, and never starts from 0 again (A6W-60). |
| A6W-53  | 73f42fc9 | critic of the fixes, 2026-12-09 | accepted | Mutants `(acc ^ word) * P1` and `(acc + word * P2) * P1`: `a_change_of_two_bits_in_two_words_changes_the_sum` fails. Mutant that ignores `again` after a failed scan: `a_touch_while_a_scan_fails_scans_once_more` fails; mutant that ignores it only after a stop: the same test fails. Mutant that keeps `doubt` after a good scan: `a_good_scan_ends_the_doubt` fails. Mutant without `doubt` in `held`: `a_rewritten_late_block_in_a_growing_file_ends`, `a_good_scan_ends_the_doubt` and `the_scan_after_a_changed_read_checks_its_bytes` fail. |
| A6W-41  | 2037bc04 | critic of the fixes, 2026-12-09 | rejected | In a file that only grows, a round of the spot covers the length at its start, and each block is checked within 2 × ceil(length / budget) scans (the tests and the mutants of A6W-50 and A6W-60). Rejected: `round` outlives a shrink. After a full scan of a file that shrank below `round`, the spot follows the end of the growing file until the file reaches the old `round`, so the bound of the plan line does not hold for a truncated log that grows again (A6W-70). |
| A6W-50  | 2037bc04 | critic of the fixes, 2026-12-09 | accepted | The spot starts from 0 again in a growing file. Mutant with the old rule (`end < old.stamp.len`): both new tests fail. The same symptom after a shrink is A6W-70. |
| A6W-60  | 2037bc04 | critic of the fixes, 2026-12-09 | accepted | The round ends at the length at its start. Mutants: a round that is never renewed (`(0, round)`) fails both new tests; a new round at the old length (`(0, old.stamp.len)`) fails `a_file_that_grows_by_the_budget_is_checked_round`. The bound 2 × ceil(length / budget) is in the plan line of the main checkout (not committed). |
| A6W-41  | c2701401 | critic of the fixes, 2026-12-09 | accepted | With A6W-70 closed, the spot goes round a file that grows at any rate, also after a shrink, within 2 × ceil(length / budget) scans: the limit of the plan line holds. A whole scan indexes the file again, so its line numbers are right after it. |
| A6W-70  | c2701401 | critic of the fixes, 2026-12-09 | accepted | A good whole scan sets `(spot, round)` to `(0, 0)`. Hand mutants on the `None` arm: keep both, keep `round` only (`(0, self.round)`): `a_whole_scan_starts_a_new_round` fails at the bound check; keep `spot` only (`(self.spot, 0)`): it fails at the spot `0..1024`. A whole scan that fails keeps both: it checked nothing, and the next good scan is whole (no `known` after `Failed`; `resume` refuses a shorter file after `Changed`), so it resets them. |
| A6W-51  | 360df68a | critic of stage 3a, 2026-12-09 | accepted | The windows of the scan before show while a scan runs (`kept`; mutant `kept` = `ready`: `a_changed_file_is_scanned_again` and `a_watch_faster_than_the_scans_still_shows_the_lines` fail). A touch on a blank owner asks the head, the tail and the view first, and scans when they end (mutant `touched` that always scans: 2 tests fail; mutant without the scan in `want`: the A6W-51 test fails; mutant without the scan after a failed read: `a_failed_read_does_not_hold_back_the_scan_of_a_touch` fails; mutant `blank` without `failed` and `idle`: 2 older tests fail). The look of the disk runs once a second and gives at most one touch, and a touch during a scan sets `again`, so a scan follows a scan at most once a look. No test runs a change on disk through the watch to the screen (A6W-96); a scratch real-file test (append, rewrite in place at the view and in the middle, then a look) showed the right lines. |
| A6W-52  | 360df68a | critic of stage 3a, 2026-12-09 | accepted | A new view clears `changed` and keeps `changes`, so a file that changes at each read stops after `RETRIES` also while the view moves (mutant with the old reset: `a_file_that_changes_at_each_read_stops_while_the_view_moves` fails). A good read of any part after a new view ends the row (`a_good_read_after_a_new_view_ends_the_count_of_changes`), so a file that changes now and then is not stopped. |
| A6W-100 | 572195bf | critic of the fixes, 2026-12-09 | accepted | `under_lock` takes the look for a waiting backup from its caller; the notes pass `perform_backup::waits` as before (`a_write_over_a_backup_that_waits_tells_the_versions` passes; mutant `Ok(None)` in the notes closure: it fails). A large save looks with `backup_waits` and answers `Waiting` with lengths and SHA-256 sums read as a stream: no `String` of either file. Mutants: no look (`if true`), the hash of no bytes, the two sides swapped: `a_backup_that_waits_stops_the_save_without_its_text` fails for each. `save` has no caller yet, so the hash is not on the loop; `sha256sum` of 1 GB takes 0.75 s on the review machine (SHA instructions, as `sha2` uses), under the lock of the file. The choice with the two sums puts the backup in place (the test, through `perform`). Open: a choice over a file that changed since the question answers both whole texts (A6W-110). |
| A6W-101 | 572195bf | critic of the fixes, 2026-12-09 | accepted | `a_base_that_does_not_cover_the_file_is_refused`: one sum, no sums and one sum too many are `Changed`, and the file keeps its bytes. The mutant of the finding (`zip` and `all`) now fails it. The `first` field is gone with `Check` in the save. A mutant without the length check passes all tests; it is equivalent, as the sums of the blocks fix the count of blocks and the length of the last one. |
| A6W-102 | 572195bf | critic of the fixes, 2026-12-09 | accepted | `Draft` keeps the length, the block and all sums of its scan in a private `Base`; `save(locks, path, &Draft)` has no other base, so edits cannot meet the base of a later scan through the save. `edits_over_an_older_scan_are_a_conflict` (two lines swapped outside: the same lines and bytes) is `Changed` and keeps the file; a draft over the new scan writes. Mutant `is_over` without the sums: it and `a_draft_is_over_its_scan_only` fail. Scratch test: a draft made before a rewrite with the same bytes and a new mtime is over the new scan and saves the edited text (WRITE-10: same bytes, no change). `edits_mut` can still take a whole `Edits` of another draft; no code does that. |
| A6W-90  | 8d38b7fc | critic of the fixes, 2026-12-09 | accepted | `take` keeps the read of the place that `want` planned for the view that shows (`placed == view`). When one read of the ring holds fewer lines of the view than shares do, `want` gives each line a share of at least two blocks from the block of the newline before it, only as many shares as the ring holds together, one read at a time. Mutants: `own` false: `a_view_of_long_lines_settles` fails; no shares: it and `a_view_longer_than_the_ring_is_read_once` fail; shares of one block: `the_windows_hold_the_file` fails; no stop at the ring: 2 tests fail. Two mutants pass with no visible effect: no reuse of the read of the line before (`inside`) and no `got` check; each only adds reads that the ring holds. Release, default budget, a real file of 100 MB in 200 lines of 512 KiB through `Driver`: the open ends in 117, 276 and 227 ms in three runs on a loaded machine (claim: 94 ms); PgDn, End, PgUp and Home take 14 to 134 ms; after each, no row is loading and each of the 26 rows shows the start of its line; RSS 43 MB. |
| A6W-91  | 8d38b7fc | critic of the fixes, 2026-12-09 | rejected | The defect of the finding is closed: the load reads the open note also past the budget, so the screen, the notes list and write mode stay, and the key is saved with no `~~`. Mutants: `open` = `None` in `loads.rs`, no exception in `load_notes`, no `open` in the chain of `load_notes`: `a_note_that_grows_past_the_budget_stays_open` fails for each. The exception has no bound: an open note that grows to any size is read whole at each look and rendered whole on the loop of the core (A6W-121). |
| A6W-92  | 8d38b7fc | critic of the fixes, 2026-12-09 | accepted | `place_when_open` waits for the lines of the scan of a large document, `fit` gives it the place once they come, and the place moves the view with `Move::To`. A find hit, a link, a step line and a session place land on their line; a line past the end goes to the last line with "the file has no line …". Mutants: no call in `fit`: both new tests fail; the top of the session place ignored, `Move::To` without the lead, the old gate on `info::note`: `a_large_document_opens_at_the_place_of_the_open` fails; a line past the end taken as there: `a_line_past_the_end_of_a_large_document_says_so` fails. Open: a line that the last scan has not counted yet is said to be past the end (A6W-120). |

## Stage 2 findings (c33f87bf)

Reviewed: `git show c33f87bf`, with `src/runtime/{executor,abort,guard,perform}.rs` for the wiring.
Evidence marked "shown" comes from scratch tests in `src/core/docs/large_tests.rs` and
`src/runtime/range_read_tests.rs`, removed after the run.

| ID     | Severity | Location                                 | Finding                                                                                                    | Requirement       | Outcome |
| ------ | -------- | ---------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-20 | medium   | `src/core/docs/large.rs:283`             | A file that keeps changing is scanned again without an end, and no failure is told (shown).                | A6b draft, FAIL-1 | fixed (9c823fb7; fix review accepted) |
| A6W-21 | medium   | `src/runtime/executor.rs:106`            | Reads in flight have no bound and keep buffers outside the budget; under fast moves no read ends.           | A6b draft         | fixed (2b2289ea; fix review accepted) |
| A6W-22 | medium   | `src/runtime/range_read.rs:25`           | The stamp does not see a rewrite of the same size in one tick of the mtime clock (shown: 148 of 200).       | A6b draft, FAIL-1 | fixed (2b2289ea; fix review accepted) |
| A6W-23 | low      | `src/runtime/range_read.rs:57`           | A range past the stamp answers `Changed`; a huge range aborts the process (shown).                          | A6b draft, FAIL-1 | fixed (2b2289ea; fix review accepted) |
| A6W-24 | low      | `src/core/docs/large.rs:184`             | A failed scan is never tried again, a failure stays after a good read, and rows show "loading" (shown).     | FAIL-1, FAIL-4    | fixed (2b2289ea; fix review accepted) |
| A6W-25 | low      | `src/core/docs/large.rs:154`             | A new owner with a reused document number takes a late answer of the old owner (shown).                     | TICKET-1          | fixed (2b2289ea; fix review accepted) |
| A6W-26 | low      | `src/core/app/step.rs:160`               | Gaps for stages 3 and 4: no route, no read ahead slot, no ask after an answer, no height of unread lines.   | A6b draft         | fixed (2b2289ea; fix review accepted) |
| A6W-27 | low      | `src/runtime/perform.rs:143`             | No test sends `Cmd::Large` through `perform` or the executor; a lost arm leaves the document waiting.        | A6b draft         | fixed (2b2289ea; fix review accepted) |

### A6W-20: a file that keeps changing is scanned without an end

`fail(Failure::Changed)` calls `scan()` at once, and a scan that sees a change answers `Changed`
again. Shown: 1,000 `Changed` answers to the scan in a row give 1,000 new scans, and `failed()`
stays `None`. A log that grows while it is open is read whole again and again, each scan a full
read of the file, and its lines stay "loading". Each append also ends all windows: the spill of the
transcript in stage 6 is append-only, so each new message of the agent would scan the whole spill
again.

Suggested fix: after two or three `Changed` in a row, keep the words "the file changes while zendo
reads it" in `failed`, and scan again only on the next event of a watch or after a delay. When the
new stamp has the same inode and a larger length, and the bytes of the old last block are the
same, extend the index from the old end and keep the windows (needed for stage 6).

### A6W-21: reads in flight have no bound

Each `Cmd::Large` runs on a thread of its own (`executor.rs:106`, `in_order` is false). A cancel
does not stop a read that runs (`abort.rs:3`): it runs to its end, and its answer is dropped.
`read_range` allocates the whole range at once (`range_read.rs:59`), up to the ring cap: 7.5 MiB
with the default budget. `show` cancels the place read that waits each time the planned read
changes: a drag of the scrollbar, or PgDn held across block edges. With a disk that answers in T
seconds and view changes at a rate r, about r × T reads run at once, each with its buffer outside
the 10 MB budget; on a network file system that stalls, the threads grow without a bound. Because
each cancelled answer is dropped, no read ends while the user moves faster than one read takes, and
the view shows "loading" until the user stops.

Suggested fix: at most one place read in flight per document. While it waits, `show` records the
view only. When it answers, take its text if it belongs to the same scan (the text is correct; the
ticket guards only the order), without pushing out the window of the view now, then ask the read of
the latest view. As an option, read in chunks of 64 KiB and stop when the abort flag is set.

### A6W-22: the mtime tick hides a rewrite of the same size

The kernel stamps the mtime from a coarse clock (one tick, 1 to 10 ms on kernel 6.12); the
nanosecond field does not help. A rewrite in place keeps the inode. Shown with zendo's code: write
"one\ntwo\n", `scan`, truncate and write "ONE\nTWO\n", `read_range` with the old stamp: 148 of 200
reads answered `Ok` with the new bytes. A check with `stat` gave the same (size, mtime, inode) after
an in-place rewrite in 185 of 200 runs on xfs and 188 of 200 on btrfs. A formatter that runs right
after a save and keeps the size (quotes, case) hits this window. The commit says that a changed
file must never give wrong lines. The stamp also lacks the ctime and the device: `set_modified`,
`touch -r`, `cp -p` and `rsync -t` restore the mtime but change the ctime.

Suggested fix: add the ctime and the device to `Stamp`. Apply the rule of racy files of git: when a
scan starts less than one second after the mtime of the file, the stamp is not proof; the runtime
waits until that second has passed and checks the stamp again, or the owner scans again once.

### A6W-23: a range past the stamp is a "change", and a huge range aborts

`read_range` answers `Changed` for any short read. A range past the length of the stamp is a
defect of the plan, not a change; the test `a_short_read_is_a_changed_file` asks for bytes 4..12 of
an 8-byte file with the same stamp and expects `Changed`. With A6W-20 such a defect becomes a loop
of scans. `Vec::with_capacity(length)` trusts the range: shown, `read_range(path, 0..1 << 44,
stamp)` printed "memory allocation of 17592186044416 bytes failed" and ended the test process with
SIGABRT. An allocation failure does not unwind, so the guard cannot answer it.

Suggested fix: before any IO, answer `Failed` with the range and the length when
`bytes.end > stamp.len`; limit the capacity to `stamp.len - bytes.start`; keep `Changed` for a short
read inside the stamp.

### A6W-24: the failure state of the owner

Shown: after a scan answers `Failed("not found")`, ten `show` calls give no command: the scan is
never tried again, and each line stays "loading". After a read answers `Failed("EIO")` and a later
read succeeds, `failed()` is still `Some("EIO")` while the rows show text; only a good scan clears
it (FAIL-4). A file that vanished answers `Failed` (not found), not `Changed`, so the old windows
stay. `rows` has no failed state: the view can only show "loading" for a file that does not read.

Suggested fix: clear `failed` on each good answer; add `Row::Failed`, or tell the view to show
`failed()` in place of "loading"; answer `Changed` for a read whose file is not found, so that the
scan runs and tells the failure; try a failed scan again on the next `show` or watch event.

### A6W-25: a reused document number takes an old answer

The tickets of an owner start at 0, and the task of a request is `(doc, part)`. Shown: two owners
of document 3 at two paths; the second takes the answer to the scan of the first, `lines()` is
`Some(100)`. `LargeMsg::Read` carries no stamp, so the text of a read of the old file would go into
the new windows. The keys of the abort table collide as well.

Suggested fix: carry the stamp, or a generation of the scan, in each answer and drop an answer of
another scan; or state and assert that a document number is never used twice while zendo runs, with
the allocator of stage 3.

### A6W-26: gaps for stages 3 and 4

- `step.rs:160` drops `Msg::Large`; no registry of owners, no allocator of document numbers, and
  no caller of `Large::close`.
- `want` asks only when a line of the view is missed. Without a read ahead, each crossing of the
  margin shows "loading" rows. The margin could serve as a low-water mark.
- One `Latest` for each kind: a read ahead would cancel the read of the view, or the reverse. The
  ring pushes out the oldest window first, so a read ahead can push out the window of the view.
- The owner asks nothing after an answer. After a failed read, or a failed read of the head that
  held the view, the view waits for the next `show`.
- `Kept` needs the wrapped height of lines that are not read; the index has only the newlines of
  each block, and the owner gives no length or estimate.
- `Row` has no failed state (A6W-24).

Suggested fix: name these items in the plan of stages 3 and 4, each with a test: a route test from
`Msg::Large` to the owner, a slot for the read ahead that keeps the view window, a low-water mark,
and a call of `show` after each answer.

### A6W-27: the runtime wiring is not tested

No test sends `Cmd::Large` through `runtime::perform::perform` or the executor:
`a_command_answers_with_its_ticket` calls `range_read::perform`, and the guard test calls `failed`.
`perform` ends with `unwrap_or_default()`, so a lost arm gives no answer, and the document waits
without an end. Shown: a mutant without the arm of `Cmd::Large` in `perform.rs` passes every test of
`runtime` and `core::docs::large`.

Suggested fix: a test that runs `Cmd::Large` through `perform` with a real file, and one through
the executor that cancels a read and gets no answer.

## Findings of the fix review (2b2289ea)

Reviewed: `git show 2b2289ea`, with `src/runtime/{executor,abort,guard,perform}.rs` and
`src/text/windows/{look,plan,ring}.rs` for the context. Evidence marked "shown" comes from
scratch tests in `src/runtime/range_scan_tests.rs` and `src/core/docs/large_tests.rs`, removed
after the run.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-30 | medium   | `src/runtime/range_scan.rs:100`            | A rewrite in place of early blocks plus an append is taken as an append; the windows keep the old text (shown). | A6b draft, FAIL-1 | fixed (9c823fb7; fix review accepted) |
| A6W-31 | medium   | `src/core/docs/large/owner.rs:181`         | Appends count as changes: a file that grows during its scan never opens, and each `show` then scans it whole (shown). | A6b draft, FAIL-1 | fixed (1c204cf1; fix review accepted) |
| A6W-32 | low      | `src/core/docs/large/answer.rs:84`         | Test gaps: the order of eviction in `keeps`, the `MAX_READ` branch, the device of the stamp; one line with no effect. | A6b draft         | fixed (1c204cf1; fix review accepted) |
| A6W-33 | low      | `src/runtime/range_scan.rs:22`             | SHA-256 makes the scan 6 to 11 times slower than the newline count on a CPU without SHA instructions.     | A6b draft         | fixed (9c823fb7; fix review accepted) |
| A6W-34 | low      | `src/core/app/step.rs:160`                 | The route of `Msg::Large` has no test, and `Docs` cannot open a large document: a lost arm passes all tests. | A6b draft         | fixed (1c204cf1; fix review accepted) |
| A6W-35 | low      | `src/core/docs/large/owner.rs:114`         | `estimated_bytes` never exceeds one block: a line of 10 MB is estimated at 64 KiB.                        | A6b draft         | fixed (1c204cf1; fix review accepted) |

### A6W-30: a rewrite plus an append is taken as an append

`resume` accepts the old scan when the device and inode are the same, the file is longer, and the
bytes of the old last partial block have their sum. It does not check any other old block. When
the old length is on a block edge, it checks nothing. The kept sums of the old blocks are the old
sums, and `Windows::grow` keeps the head and the place windows with their old bytes.

Shown: a file of 2.5 blocks, scanned; then, with the same inode, "YYYY" written at byte 0 and one
block appended. `scan(path, Some(first))` answers `grown == true`, and its sum of block 0 is the
old sum, not the sum of a whole scan. A file of exactly 2 blocks of `a`, truncated in place and
written as 3 blocks of `\n`: `grown == true`, 65,536 lines in the index against 196,608 in a
whole scan. The owner then keeps the head window, and the view shows the old first lines. Only a
later read of a changed old block that no window holds answers `Changed` and heals it; while the
view stays in held windows, it never does. Editors that write in place (O_TRUNC, for example vim
with `backupcopy=yes`) keep the inode. Before the fix, every change caused a whole scan, so the
fix brings this defect in.

Suggested fix: in `resume`, also check the sums of the old blocks that the windows hold (send
their ranges in `known`: at most the budget, 10 MB), and of the last whole block when the old
length is on a block edge. As an alternative, let the owner drop the windows after a grown scan
and keep only the index, so that each window is read again against the kept sums. Add a test with
a rewrite of block 0 plus an append.

### A6W-31: a file that grows is a file that changes

Each read checks the whole stamp, so any append makes every read answer `Changed`, also for
blocks that did not change. A grown scan does not reset `changes`; only a good read does. Shown
(model): after the first scan, three appends, each between a grown scan and its read of the tail,
stop the owner with `CHANGING`. The stop drops the windows and the known scan, so the retry of the
next `show` is a whole scan (`known: None`).

A whole scan of a file that grows while it runs always ends `Changed` (`before != after`). The
first scan of a large log that a program writes (a build log, `tail -f` material) has no known
scan: three whole scans, each `Changed`, then `CHANGING`. Such a log never opens while it grows,
and each later `show` starts one more whole scan of it, up to a full read of a gigabyte. Stage 3
calls `show` on each move of the view, so this retry rate depends on the keys, not on the file.
The spill of the transcript in stage 6 grows while the agent answers.

Suggested fix: treat a file that grew, with the same device and inode, as news, not as a change:
a read checks the sums of its blocks and accepts a longer file; a scan that sees the file grow
during its read keeps its index up to the length it read and answers it as a grown scan, and the
owner scans the rest next. Count only real changes toward `RETRIES`. Keep the known scan after
the stop. Retry after a stop on a watch event or after a delay, not on each `show`. Add the
draft requirement for a file that keeps growing.

### A6W-32: test gaps of the fixes

- `keeps` frees the oldest place windows first (`places.iter().rev()`, as `ranges` lists the
  newest first). The mutant without `.rev()` passes every test: the order is not tested. A wrong
  order takes a late read that pushes out the window of the view, or drops a read that fits.
- `read_range` refuses a range longer than `MAX_READ`, but the test asks only for a range past the
  stamp. The mutant without `length > MAX_READ` passes.
- The device in `Stamp` has no test; a mutant that drops it would pass.
- `show` sets `changes` to `RETRIES - 1` at most before the retry. The mutant without the line
  passes: one more change stops the owner in both cases.

Suggested fix: a test with two place windows in the ring, where only the oldest one is outside the
view; a test with a stamp longer than `MAX_READ` and a range of `MAX_READ + 1` bytes inside it; a
note in the test of the rename that it covers the inode only; remove the `min` line or test the
case where it matters.

### A6W-33: the cost of SHA-256 on the scan and on each read

Measured with a stand-alone release program over `sha2` 0.10.9, 200 MB in blocks of 64 KiB, on
the review machine under load: 111 to 117 ms with the SHA instructions of the CPU, 736 ms with
the software path (`force-soft`), against 68 ms for the count of newlines. CPUs without the SHA
instructions (many Intel desktop CPUs before 2021) take the software path: about 3.7 s of hashing
for a scan of 1 GB, and about 28 ms for a read of 7.5 MiB, against the plan target of about 8 ms
for a read of 5 MiB. The memory is fine: 8 bytes per block, 128 KiB at 1 GB. The sum guards
against accidental change, not against an attacker.

Suggested fix: use a fast non-cryptographic 64-bit hash for the block sums (a dependency that the
lock file already has, such as `crc32fast`, or a short hash of zendo's own), or measure the scan
and the read in stage 7 on a CPU without SHA instructions and record the choice in the plan.

### A6W-34: the route of the answers is not tested

`step.rs` sends `Msg::Large` to `Docs`, and `Docs` to `LargeDocs::update`. Shown: the mutant
`Msg::Large(_) => {}` in `step.rs` passes all 2,021 tests of `cargo test --lib` (two tests of
`runtime::terminal` that measure time failed also without the mutant). `Docs` has no function
that opens a large document, so the registry in `Docs` is always empty; the suggested route test
of A6W-26 cannot be written yet.

Suggested fix: with the open of stage 3, add a test that opens a large document through `Docs`,
sends `Msg::Large` through `step`, and sees the owner take it.

### A6W-35: the estimate of a long line

`estimated_bytes` divides the bytes of the block where the line starts by the lines that start in
it. A line that spans many blocks is estimated at one block at most: the test
`a_line_not_read_has_an_estimated_length` expects 64 bytes for a line of 200 bytes, and a line of
10 MB gets 64 KiB. `Kept` in stage 3 needs the wrapped height of such lines (minified JSON, logs);
a low estimate makes the scroll bar and the page moves jump when the line is read.

Suggested fix: when the next newline is in a later block (`newline_block(line + 1)`), estimate at
least the bytes from the start of the line's block to the start of the block of that newline.

## Findings of the fix review (1c204cf1)

Reviewed: `git show 1c204cf1`, with `src/text/windows/index.rs` and `src/runtime/range_read.rs`
for the context. Evidence marked "shown" comes from scratch tests in
`src/runtime/range_scan_tests.rs`, `src/runtime/block_sum_tests.rs` and
`src/core/docs/large_tests.rs`, removed after the run. The scratch tests of the owner ran each
command through `range_read::perform` on a real file of 1.3 MB (20 blocks of 64 KiB) and fed each
answer back.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-40 | medium   | `src/core/docs/large/owner.rs:197`         | A rewrite of a block that no window holds, in a file that grows, gives scans and reads without an end (shown). | A6b draft, FAIL-1 | fixed (9c823fb7; fix review accepted) |
| A6W-41 | low      | `src/runtime/range_scan.rs:100`            | After a rewrite of a block that no window holds plus an append, the line numbers after the block are wrong until that block is read (shown). | A6b draft         | fixed (c2701401; fix review accepted) |
| A6W-42 | low      | `src/runtime/block_sum.rs:51`              | Two bit flips in two words keep the sum for any data; a plain xor or sum passes all tests (shown).       | A6b draft, FAIL-1 | fixed (9c823fb7; fix review accepted) |
| A6W-43 | low      | `src/core/docs/large/owner.rs:94`          | No test sees the document again after a stop and `touched`; `touched` cancels a scan that runs (shown).  | A6b draft         | fixed (9c823fb7; fix review accepted) |

### A6W-40: a changed block that no window holds loops while the file grows

When a read of a block finds that its sum changed, `fail` scans again with the scan before and
`held`, the blocks of the windows. The block of the failed read is not in `held`. When the file
grew since the scan before, `resume` checks only `held`, the last whole block and the last part,
takes the file as grown, and keeps the old sum of the changed block. The next read of the view
asks for the same block with the same old sum and fails again. A read of the new tail between the
two answers `Ok` with `grown` and sets `changes` to 0, so `RETRIES` never trips, and `failed` is
cleared each time.

Shown: a file of 1,300 lines of 1,000 bytes, opened and read; then four bytes of block 9 written
in place as newlines (same inode), and one line appended before each read. `show(640..642)` gives
the cycle "place read: `Changed`; scan: `grown`; tail read: `Ok`, `grown`; place read: `Changed`"
without an end: the driver stopped it after 200 commands. The rows of the view stay "loading", and
no failure is told. A build log that a program appends to while a line in its middle was
rewritten in place, or a scan torn by such a rewrite while the file grows, gives the same cycle.
Each turn reads all held blocks again for `resume` (up to the budget, 10 MB).

Suggested fix: when a read answers `Changed`, add the bytes of that read to `held` of the next
scan, or make that scan whole (`known: None`). Count a change of the same block toward `RETRIES`
also across good reads of other parts. Add a test with real files: a rewrite of a block that no
window holds, an append before each read, and a view on that block.

### A6W-41: the line numbers are stale after a rewrite of a block that no window holds

`resume` keeps the old checkpoints of each block that it does not check. A rewrite in place of
such a block that changes its newlines, plus an append, extends the stale index. The text of the
held windows is right, as their sums match, but the numbers of their lines are not.

Shown: the same file; four bytes of line 655 (block 9, no window) written as newlines, one line
appended, then `touched`. `lines()` gives 1,301; a whole scan gives 1,305. Row 1290 shows the line
that is line 1294 of the file. The index heals only when a read touches block 9; a view that
stays at the tail, the usual place in a log, never does. A jump to a line number from a compiler
message or from search lands four lines off. The commit says "without wrong lines".

Suggested fix: state the limit in the A6b draft (line numbers can lag after a rewrite in place
plus an append, until the changed block is read or the next whole scan), or bound it: let each
resumed scan also check a few blocks that no window holds, in turn, so that a whole pass ends
after a bounded number of scans; and scan whole on `touched` when the time of change moved
without growth of the file.

### A6W-42: the block sum cancels a two-bit change

`mix` is `rotl((state ^ word) * K, 29)`. A flip of bit 63 of `state ^ word` adds 2^63 to the
product, which flips bit 63 only (K is odd); the rotation moves it to bit 28. A flip of bit 28 of
the next word cancels it. So a flip of bit 7 of byte `8i + 7` and of bit 4 of byte `8i + 11`
keeps the sum for any data. Shown: at each of 8,191 positions of a block of 64 KiB the sum stays;
"abcdefg\xE1abcd" and "abcdefgaabct" (same length, two bytes changed) have the same sum. The
class is wider: a change of the top bits of a word gives a change in bits 21 to 28 of the state,
and a change of those bits of the next word cancels it (shown: 202 of 202 positions with a change
of the two top bits found a cancelling byte). For a change of byte 7 and of bytes 10 and 11 of
the next word, a collision has a chance of about 2^-16, not 2^-64.

The sum is the only guard for a rewrite plus an append (the stamp then fits as grown) and for a
rewrite with the same stamp. The claim on one word in the doc of `block_sum.rs` is true. The tests
do not guard the quality: the mutants `state ^= word` and `state = state.wrapping_add(word)` pass
all tests, and both keep the sum when two words swap.

Suggested fix: use the round of xxh64 (`acc = rotl(acc + word * P2, 31) * P1`, four lanes): it is
a bijection of the word and of the state as well, so the claim stays, and it took 17 ms for 200 MB
against 35 ms here. Add tests: the two-bit change above, two swapped words, and a text shifted by
one word with the same bytes.

### A6W-43: the way back after a stop is not tested

The mutant that leaves `stopped` set in `touched` passes all tests: the scan of `touched` then
ends, but `ready()` stays `None`, and the document shows "failed" for good. The tests check only
that `touched` asks for a scan with the scan before. Also, `touched` cancels a scan that runs and
the reads in flight. Shown: `touched` while the first scan waits cancels it, and its late answer
is dropped. A watch in stage 3 that tells each append of a log faster than a scan of the file
ends keeps the document from opening.

Suggested fix: a test of a stop, `touched`, a good scan and a good read, which sees the lines
again. When a scan waits, let `touched` mark one more scan after it instead of cancelling it, and
keep the reads.

## Findings of the fix review (9c823fb7)

Reviewed: `git show 9c823fb7`, with `src/runtime/range_scan.rs` and the A6W-41 limit line of the
plan. Evidence marked "shown" comes from scratch tests in `src/core/docs/large_tests.rs` and
`src/runtime/range_read_tests.rs` (real files of 1.3 MB through `range_read::perform`), removed
after the run.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-50 | low      | `src/core/docs/large/answer.rs:48`         | In a file that grows before each scan, the spot follows the end and never starts from 0 again; line numbers stay wrong (shown). | A6b draft (A6W-41 limit) | fixed (2037bc04; fix review accepted) |
| A6W-51 | low      | `src/core/docs/large/answer.rs:56`         | While the watch tells of the file faster than a scan ends, the document never shows a line and asks no read (shown). | A6b draft         | fixed (360df68a; fix review accepted) |
| A6W-52 | low      | `src/core/docs/large/owner.rs:101`         | A file that changes at each read is never stopped while the view moves: 60 views gave 15 whole scans and no failure (shown). | A6b draft, FAIL-1 | fixed (360df68a; fix review accepted) |
| A6W-53 | low      | `src/runtime/block_sum_tests.rs:47`        | Test gaps: two weak rounds, `again` after a failed scan and the end of `doubt` pass all tests; the real-file A6W-40 test passes without `doubt`. | A6b draft         | fixed (73f42fc9; fix review accepted) |

### A6W-50: the spot follows the end of a growing file

`indexed` sets `self.spot = self.spot(old.stamp.len).end`. Once the spot reaches the old length
`L1`, the next scan has a longer `known.stamp.len` `L2`, so `spot(L2)` starts at `L1 < L2` and
covers only `L1..L2`, the bytes of the last append. The spot starts from 0 only when the file did
not grow between two scans. Shown (model): `long_text(300)`, one line appended before each
answer: the spots are `0..1024, 1024..2048, 2048..2718, 2718..2727, 2727..2736, …`. Shown (real
file, shape `LOG`): three appends with `touched` move the spot to the end; then block 9 is
rewritten with four newlines, and twelve more appends with `touched` and a view at the tail give
1,315 lines, against 1,319 in the file. The plan limit is three scans. A log that a program
appends to between two scans is the case of A6W-41.

Suggested fix: start the next spot from 0 when the spot reached the old length, for example
`self.spot = if spot.end >= old.stamp.len { 0 } else { spot.end }`. Add the test above: a rewrite
after the spot passed the end, with an append before each scan.

### A6W-51: touches faster than a scan hide the document

A touch while a scan runs sets `again`. When the scan answers, `indexed` stores the windows and
calls `touched`, which starts the next scan in the same update. `ready()` is `None` while a scan
waits, so the document shows no line, and `scan` cancels the reads and asks none. Shown (model):
five rounds of "touch during the scan, answer the scan": after each answer `lines()` is `None`,
the row is "loading", and the only command is the next scan. Each scan of a large file that
extends the one before reads the windows and the spot, up to two budgets (20 MB). A log that a
program writes many times a second keeps the document blank as long as the program writes. The
doc of `touched` says that such a file "still opens".

Suggested fix: show the kept windows while a scan that may extend them runs, or ask the first
reads before the scan of `again`; and let the watch of stage 3 coalesce its events, at most one
scan for each interval. Correct the doc of `touched`.

### A6W-52: a moving view keeps a changing file in whole scans

`show` ends the row of changes on each new view. When the file changes before each read (a file
rewritten in place without end), each `Changed` read scans again; the scan checks the bytes of the
read, finds the change and reads the whole file. Each new view allows `RETRIES` more changes, so
the owner never stops and never tells `CHANGING` while the view moves. Shown (real file): one
command between two of 60 views gave 15 scans and 45 failed reads, and `failed()` was `None` at
the end. The work is bounded: at most one scan for each change of the file and `RETRIES` for each
view, and no loop without a change of the file. At 1 GB each scan is a full read of the file.

Suggested fix: on a new view, clear `changed` but keep `changes`, so that a good read of any part,
not the view itself, ends the row; or count the changes in a span of time. Add the test above.

### A6W-53: test gaps of the fixes

- The round mutants `(acc ^ word) * P1` and `(acc + word * P2) * P1` (no rotation) pass all
  tests. Both keep the sum when bit 63 of word i and bit 63 of word i + 4 flip: shown at 8,188 of
  8,188 positions of a block. The test of two bits checks bit 63 with bit 28 only.
- The mutant that ignores `again` after a failed scan passes: no test touches during a scan that
  answers `Changed` or another failure.
- The mutant that keeps `doubt` after a good scan passes. The cost is a read of up to 5 MiB more
  in each later extending scan.
- The real-file test `a_rewritten_block_in_a_growing_file_ends` passes without `doubt`: the spot
  reaches block 9 in its second scan. Only the model test guards `doubt`.

Suggested fix: add the pair (bit 63, bit 63) at words i and i + 4; a test of a touch during a
scan that fails; a check that the scan after a good scan has no `doubt`; and a real-file test
where the spot cannot reach the rewritten block in time (a smaller budget or a later block).

## Findings of the fix review (73f42fc9)

Reviewed: `git show 73f42fc9`, with `src/core/docs/large/{owner,answer}.rs` and the A6W-41 limit
line of the plan. Evidence marked "shown" comes from scratch tests in
`src/core/docs/large_tests.rs` and `src/runtime/range_read_tests.rs`, removed after the run.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-60 | low      | `src/core/docs/large/answer.rs:51`         | A round of the spot ends at the length of the scan before, which moves with each append; a file that grows by the budget between two scans is never checked round (shown). | A6b draft (A6W-41 limit) | fixed (2037bc04; fix review accepted) |

### A6W-60: the round of the spot moves with the end of a fast-growing file

`indexed` sets the spot to 0 only when the spot of the scan before reached `old.stamp.len`, the
length of that scan. Each scan of a growing file has a larger length, so the end of the round
moves by the growth of each scan, while the spot moves by the budget. A round of a file of `L`
bytes takes about `L / (budget - growth)` scans, and never ends when the growth for each scan is
the budget or more. The limit line of the plan says ceil(length / budget) scans.

Shown (model, `long_text(300)`, 2,700 bytes, budget 1,024): a growth of 270 bytes for each scan
gives a round of 4 scans, 540 bytes a round of 5, and 1,017 or 1,080 bytes no round in 12 scans:
the spots are `0..1024, 1024..2048, 2048..3072, 3072..4096, …`. Shown (real file, shape `LOG`,
budget 512 KiB): block 9 rewritten with four newlines after four scans; with 400 appended lines
(about 390 KiB) before each scan the line count is right only after scan 6, and with 600 lines
(about 585 KiB) it is still wrong after 12 scans. With the default budget of 10 MB, a log that
gets more than 10 MB between two scans of the watch keeps its stale line numbers.

Suggested fix: keep the length at the start of a round, and start the spot from 0 when it passes
that length, not the length of the scan before. A scratch build of this rule passed the 48 tests
of `core::docs::large` and `runtime::range_read`; the model rounds took 3 scans and then
ceil(start length / budget) scans, and the real file was right after the first scan for 1 to 600
lines for each scan. A rewrite is then found within the rest of the round plus the next round,
at most about 2 × ceil(length / budget) scans; state that bound in the plan line. Add a test with
a growth of the budget or more before each scan.

## Findings of the fix review (2037bc04)

Reviewed: `git show 2037bc04`, with `src/core/docs/large/{owner,answer}.rs`, the new
`answer_tests.rs` and the A6W-41 limit line of the plan. Evidence marked "shown" comes from a
scratch test in `src/core/docs/large/answer_tests.rs`, removed after the run.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-70 | low      | `src/core/docs/large/answer.rs:51`         | `round` is kept through a full scan of a file that shrank; the spot then follows the end of the growing file until the file reaches the old `round` (shown). | A6b draft (A6W-41 limit) | fixed (c2701401; fix review accepted) |

### A6W-70: the round of the spot outlives a shrink

`indexed` changes `spot` and `round` only after a scan that extends the one before. A full scan,
which comes after a shrink, keeps both. When the file then grows again below the old `round`,
each extending scan sees `end < round` and keeps the round. Once the spot reaches the length of
the file, `spot` gives the bytes from the old end to the new end, so the spot follows the end, as
in A6W-50, until the file reaches the old `round`. A rewrite of a block between 0 and the old end
is not found in that time, and its line numbers stay wrong.

Shown (model, budget 1,024): a file of 10,000 bytes, three extending scans (spot 3,072, round
10,000), a full scan at 3,000 bytes, then a growth of 64 bytes before each scan. The spots are
`0..1024, 1024..2048, 2048..3072, 3072..3192, 3192..3256, …, 5432..5496`: one spot at 0 in 40
scans, against a bound of 2 × ceil(3,000 / 1,024) = 6. The spot stays in the file: no range past
the length, no panic. The case is a log that is truncated in place (copytruncate) and grows again.

Suggested fix: start a new round after each full scan, for example `(self.spot, self.round) =
(0, 0)` when a good scan does not extend the one before; the full scan has checked every block.
Add a test of a shrink below `round` followed by a slow growth.

## Findings of the fix review (c2701401)

Reviewed: `git show c2701401`, with `src/core/docs/large/{owner,answer}.rs` and
`src/runtime/range_scan.rs`.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-80 | low      | `src/core/docs/large/owner.rs:57`          | The doc of `round` does not say that 0 means "no round yet" or that a whole scan resets the spot and the round. | A6b draft (A6W-41 limit) | skipped (deferred: the user stopped the review rounds on 2026-12-09) |

### A6W-80: the doc of `round` hides its value 0

`indexed` reads `round == 0` as "no round yet: the next extending scan starts one at the length of
the scan before", and a good whole scan now sets `round` to 0. The doc of the field names neither
rule, and the doc of `spot` names only the extending scans. A reader of `owner.rs` cannot see why
the spot is at 0 after a whole scan.

Suggested fix: add to the doc of `round`: "0: no round yet; the next scan that extends the one
before starts a round at the length of that one. A good whole scan sets it and `spot` to 0
(A6W-70)." No code change.

## Stage 3a findings (360df68a)

Reviewed: `git show 360df68a`, stage 3a of plan item A6b (a large document opens in read mode from
its windows), with the fixes of A6W-51 and A6W-52, against the A6, "A6b stages" and "(A6b stage
3, default …)" paragraphs of the plan. Evidence marked "shown" comes from scratch tests in
`src/runtime/perform_files_tests.rs` (real files through `Driver`, the budget lowered to 256 KiB),
in `src/core/app/read_large_tests.rs` (the fake runtime of the commit, budget 64 KiB) and from a
scratch release test at 200 MB and 1 GB, all removed after the run.

| ID     | Severity | Location                                   | Finding                                                                                                   | Requirement       | Outcome |
| ------ | -------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ----------------- | ------- |
| A6W-90 | high     | `src/core/docs/large/answer.rs:107`        | When the lines of one screen and their margin do not fit the ring, the owner reads without an end and some rows stay "loading" (shown: 300 reads and no end at 2,000-byte lines with a budget of 64 KiB; a 100 MB file of 512 KiB lines at the default budget did not end its open in 18 minutes). | A6b draft, BUDGET-1 | fixed (8d38b7fc; fix review accepted) |
| A6W-91 | medium   | `src/docs/notes.rs:117`                    | A note that grows past the budget while it is open leaves the library: the screen goes to another note; in write mode the next key gives a write conflict and a backup `name~~` (shown). | A6b draft, FAIL-1 | fixed (b482cbdf, DOC-35; fix review accepted) |
| A6W-92 | medium   | `src/core/app/files_open.rs:129`           | A find hit, a link with a line, a step place or the place of a session in a large document opens at the top, with no word (the known gap). | A6b draft, FIND-3 | fixed (8d38b7fc; fix review accepted) |
| A6W-93 | low      | `src/core/app/read_large.rs:96`            | A file that shrinks below the budget while it shows keeps the plain rows, but its note is in the library and write mode starts on it (shown). | A6b draft         | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-94 | low      | `src/runtime/perform.rs:288`               | Two runtime paths still read a large file whole: the title of a large `.md` for the find list, and the marks of the tree for a file with a `seen` hash. | A6b draft         | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-95 | low      | `src/core/app/mouse.rs:196`                | A click in the large view does nothing and says nothing; the footer still offers the keys that are refused. | A6b draft         | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-96 | low      | `src/core/app/read_large.rs:96`            | Test gaps: six hand mutants pass all tests of the commit (the hide of the owner, the watch wiring, the skip of a large note in the notes folder, the find preview, the cursor tint, the tab). | A6b draft         | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-97 | low      | `src/text/windows/look.rs:13`              | The counter `LOOKED` of a test counts in each build, also in release. | A6b draft         | skipped (deferred: the user stopped the review rounds on 2026-12-09) |

### A6W-90: a screen of long lines reads without an end

Trace (model, the fake runtime of `read_large_tests.rs`, budget 64 KiB, ring 48 KiB, 2,000-byte
lines, the view `0..26` at the top): the scan; a place read `0..49152` (asked before the head is
held); the tail; the head `0..8192`; then the place read `7168..56320` again and again. That read
does not cover the bytes of the view (it starts after the head), so `take` keeps it only when
`keeps` allows it, and `keeps` refuses it, as it would push out the place window `0..49152`, which
holds lines of the view. `take` drops the text and answers `Ok`, `good` calls `want`, and `want`
gives the same read, as no window holds it. Each answer asks it again, without an end.

Shown (model): lines of 1,000 and 1,500 bytes end after 4 asks; lines of 2,000, 2,500, 3,000 and
4,000 bytes give more than 300 asks with no end, and 2, 7, 10 and 14 rows of the 27 stay
"loading". Shown (release, real file, default budget): a file of 200 lines of 512 KiB did not end
its open in 18 minutes of CPU; the stack was in `Large::want` and `range_read::read_range`. In the
program the reads run off the loop of the UI, so the keys still work, but a core and the disk work
without an end and the rows never fill. Files with long lines are common: minified bundles, JSON
lines, logs with base64 parts.

Suggested fix: a read that `take` drops must not be asked again for the same view: remember it,
as `want` remembers a read that a window holds, and let the lines that it would give stay "loading"
or show as `Row::Cut` from what is held. Better for the screen: a row needs only the bytes of the
width, so hold at most a prefix of a long line (for example 4 × width bytes) and show it as
`Row::Cut`. Add a test that counts the asks for a view whose lines do not fit the ring.

### A6W-91: a note that grows past the budget leaves the library

`load_all_busy` skips a `.md` longer than `large`. A note that the library knew is then not in
the load, and not in `extra` (only an unknown file gets there at its open), so `loaded` sets the
current document to the first note. Shown (budget 256 KiB): `grow.md` of 17 KB open in write
mode, a program rewrites it with 510 KB, a look: the current document is `other.md`, the notes
list has no `grow.md`, and write mode stays. A key `Z` goes into the old text; its save finds the
file changed and leaves `grow.md~~` (17 KB) with a conflict question. Before the commit (the same
test with `large = u64::MAX`), the editor followed the disk and the key was saved, with no
conflict. The reconcile of the conflict reads the large file whole. A note larger than the
budget in the notes folder is also never in the notes list.

Suggested fix: the load answers the paths that it skipped as large; the library keeps them as
known notes with no body, so that the current document stays and the notes list shows them. A
current document that becomes large reopens through `LargeOpened` in read mode, with its status
line. While write mode holds edits, the conflict path applies as for any change on disk.

### A6W-92: a place in a large document opens at the top

`place_when_open` returns while `info::note` is `None`, which is always the case for a large
document, so the place of the open stays in `Files.place` and is never applied. A find hit at
line 5,000,000 of a 1 GB log, a link `big.log:48211` of a step, or the place that a session
restore gives opens the view at line 0, and no line tells it. With no find in the document and no
jump to a line, the hit is hidden: the wheel needs about 1,700 turns of 3,000 lines to get there.

Suggested fix: in `read::large::opened`, take the place and move the view to its line
(`Move::Lines` from 0, or a `Move::To(line)`); the owner reads the place off the loop as for any
move. Until then, say in the status line that the document opens at the top.

### A6W-93: a file that shrinks below the budget stays in the large view

Shown (budget 256 KiB): a file of 1.4 MB is shown, then rewritten with 50 lines. After a look,
the view shows the 50 lines as plain rows (the scan is right), but the load read the file into
the library: `refused()` is `None`, `i` starts write mode on the note, and after `Esc` the plain
rows show again, with the word count of the note in the footer. No data is lost. The plan does
not say what a document that crosses the budget does.

Suggested fix: decide it in the A6b draft. The default that matches the rule "the budget decides
the view": when a load brings the text of the current large document, drop the view and show the
note as any note.

### A6W-94: whole reads that remain

`file_meta` (`FindMeta`) loads each `.md` of the find list with `load_in` for its title: a large
`.md` is read whole each time the list shows. `mark_tree` asks `HashFiles` for each file with a
`seen` hash after each change of the notes; `changed_files` reads each file whole. A log visited
while small and grown past the budget is read whole at each look that sees a change. Read in the
code; not run.

Suggested fix: read the title from a bounded prefix; skip, or hash by stream, a file longer than
`large` in `changed_files`.

### A6W-95: refusals that say nothing

The keys of read mode on a large document are told: each refused key flashes "… does not work
here: the file is larger than …". A click on a row goes to `place_reader`, which moves the cursor
of no note: the cursor of the view does not move, and nothing says why. The footer of read mode
still shows "h/j/k/l cursor", "^⇧h/j/k/l select", "a ask" and "alt-s say here". Nothing that
writes the file is open: write mode, `Enter`, split, to-spec and say are refused, and a move or a
delete of the file works on its path.

Suggested fix: a click on a row moves the cursor of the view to that row; the footer of a large
document shows the keys that work.

### A6W-96: test gaps

Hand mutants that pass all tests of the commit: `fit` never sends `Hide` (the owner of a document
that no longer shows stays open, with its reads); the call of `touched` in `disk_seen` removed
(only a scratch real-file test failed); the skip of a large `.md` in `load_all_busy` removed (a
large note in the notes folder is read whole at each load); the skip in `find_preview` removed;
the tint of the cursor row removed; a tab shown as a tab. The A6W-51 and A6W-52 tests call the
owner directly, so no test runs a change on disk through the watch to the screen.

Suggested fix: a test that opens another document and sees the owner closed (no reads asked for
the old document); a real-file test that appends to the file, looks, and sees the new last line at
`End`; a load test with a large `.md` in the notes folder; a find preview test; a screen test of
the cursor row and of a tab.

### A6W-97: the counter of a test counts in release

`look()` adds to the thread-local `LOOKED` at each line and byte that a look goes over, in every
build; only `looked()` is `#[cfg(test)]`. The cost is small, but it is test state in the core
model, which the purity rules of the windows keep free of such state.

Suggested fix: make `LOOKED` and the body of `look()` `#[cfg(test)]`.

### Measured (release, review machine)

| File                         | Open (scan and first reads) | Worst key on the loop | Worst draw | 600 × PgDn             | Wheel end to end (3,000 lines a turn) | RSS          |
| ---------------------------- | --------------------------- | --------------------- | ---------- | ---------------------- | ------------------------------------- | ------------ |
| 200 MB, 2.45 M lines         | 117 to 119 ms               | 0.10 to 0.13 ms       | 0.64 to 2.5 ms | 17 reads, 4.3 to 5.4 ms | 818 turns, 108 to 137 ms          | 31 to 41 MB  |
| 1 GB, 12.3 M lines           | 578 ms                      | 0.11 ms (0.36 ms in a first run) | 0.63 ms (1.4 ms) | 17 reads, 5.3 ms | 4,089 turns, 537 to 596 ms | 32 to 41 MB  |
| 100 MB, 200 lines of 512 KiB | no end (A6W-90)             |                       |            |                        |                                       | 51 MB        |

The RSS includes the test process and the `Driver`; it stays bounded while the view goes from the
first line to the last. At each position after the bursts (600 PgDn, End, Home, End and 300 PgUp,
a check every 97 turns of the wheel and at the end), each row equals the line of the file. The
claims of the commit hold within the noise of two runs: one run gave a worst key of 0.36 ms at
1 GB, the other 0.11 ms. The 600 × PgDn row agrees with the claim (23 reads in 4 ms there).

## Stage 5a findings (3584cbff)

Reviewed: `git show 3584cbff`, stage 5a of plan item A6b (the edits and the save of a large
document, not yet wired into write mode), against DOC-27 to DOC-33, ADR 0029, WRITE-8, WRITE-10,
WRITE-26, FAIL-2, FAIL-5 and the decisions (3) and (4) of the user of 2026-12-09 in the plan.
Evidence marked "shown" comes from scratch tests in `src/text/windows/edits_tests.rs` and
`src/runtime/large_save_tests.rs` and from hand mutants, all removed after the run.

| ID      | Severity | Location                          | Finding                                                                                                   | Requirement               | Outcome |
| ------- | -------- | --------------------------------- | --------------------------------------------------------------------------------------------------------- | ------------------------- | ------- |
| A6W-100 | medium   | `src/runtime/large_save.rs:55`    | A save over a waiting backup `name~~` reads the whole file and the whole backup into `Strings` of a `Msg::Backup` for the core; the core keeps both and diffs them on the loop. | DOC-27, BUDGET-1, WRITE-26 | fixed (572195bf; fix review accepted) |
| A6W-101 | medium   | `src/runtime/large_save.rs:61`    | No test pins that a base whose sums do not cover the whole file is refused: a mutant that checks only the sums that the base has (none for an empty list) passes all tests (shown). | DOC-31, WRITE-10          | fixed (572195bf; fix review accepted) |
| A6W-102 | medium   | `src/runtime/large_save.rs:37`    | The base and the edits are separate arguments: nothing ties the edits to the scan whose lines they count, except the line count in `apply`. | DOC-31, WRITE-10          | fixed (572195bf; fix review accepted) |

### A6W-100: a waiting backup of a large file goes whole into the core

`under_lock` calls `perform_backup::waits`, which calls `found(&locked)`, which reads
`locked.versions()`: `fs::read` of the file and of `name~~`, each made a `Version::Text(String)`.
`save` returns it as `Saved::Waits(Box<Msg>)`. For a note this is right; for a large document of
1 GB it is 2 GB in one message. When stage 5b gives the message to the core as the notes path
does, `Conflicts::both` keeps both texts in `waiting.versions` and calls `lost`
(`src/core/app/conflicts_text.rs:43`), which copies each non-empty line of both texts into
`Vec<String>` and runs a patience diff over them, on the loop. The memory of the document then
stays far above the 10 MB of DOC-27 for as long as the question shows, and the diff blocks the
keys (BUDGET-1). The trigger is the failure mode of this very path: a large save that stops after
its backup is on the disk (the test `a_save_stopped_halfway_leaves_the_file_or_its_backup_whole`
leaves such a backup), or a backup of a second zendo.

Suggested fix: for a large document, check for the waiting backup with `crate::atomic::backup_waits`
(no read) and answer `Saved::Waits` with the path only, or with a `Found` that carries the stamps
and sums of the two files, not their text; leave the question for a large document to stage 5b
with a line in the A6b plan. Add a test that a save over a waiting backup of a large file gives
no text of either file.

### A6W-101: the refusal of an incomplete base is not tested

`is_base` compares `bytes.chunks(block).map(Sum::of)` with `base.sums` by `Iterator::eq`, so a
base with fewer sums than the file has blocks is refused: right. Shown: the mutant
`bytes.chunks(block).zip(base.sums.iter()).all(|(c, s)| Sum::of(c) == *s)` passes all five tests
of `large_save_tests.rs`; with it a base with an empty `sums` (a scan that has not ended, or a
`Check` built for a read, whose `sums` cover only the blocks of that read) checks only the length,
and the save writes over a file changed in place. The other key mutants fail a test (shown): the
removal of the sum check (`a_file_changed_on_disk_is_a_conflict`), of the UTF-8 check
(`a_file_that_is_not_utf8_is_not_written_over`), and the write without the `disk` of the test
(`a_save_stopped_halfway_…`). The check `base.first == 0` has no test either.

Suggested fix: add to `a_file_changed_on_disk_is_a_conflict` (or a new test) a save with the base
of the scan but its `sums` cut to one entry, with `sums` empty, and with `first = 1`: each is
`Changed`, and the file keeps its bytes.

### A6W-102: the edits are not bound to their base

`save(locks, path, base, edits)` takes the `Check` and the `Edits` apart. `Edits` count lines of
one scan (`Edits::new(index.lines())`), but they keep no trace of it. The owner replaces its scan
when the file changes outside (A6W-20, A6W-30, DOC-33: an extended scan, a new scan after a
rewrite in place). If stage 5b then passes the current `Check` with edits made over the scan
before, and the line count is the same (a line changed in place, or one line added and one
removed outside), the base check passes against the new bytes and `apply` replaces lines by their
old numbers in the new text: lines of the other program are overwritten or shifted with no
conflict (WRITE-10). When the count differs, the save fails with `InvalidData`, an error and not
the conflict that the user should see.

Suggested fix: keep the base in the edits, for example `Edits::new(check: Check, lines: usize)`
with `save(locks, path, &edits)`, or a `Draft { base, edits }` that the owner keeps and that a new
scan does not change while an edit waits; state in the A6b plan that a new scan with unsaved edits
is a conflict. Add a test that edits over an older scan give `Changed`, not a write.

### Checks run (stage 5a)

- `cargo test --lib -- large_save edits`: the tests of the commit passed. The full `cargo test
  --lib`, with the scratch tests: 2,132 passed.
- `cargo nextest run` on the commit: 3,142 tests run, 3,142 passed, 8 skipped.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- Scratch property test (5,000 cases) of `apply` against a reference over lines with their own
  ends, over the alphabet `[ab\r\n]`: mixed `\n` and `\r\n`, a lone `\r`, no final newline, an
  empty file, edits at the start and the end, the delete of all lines: equal in each case. One
  difference, low and not listed: when the file has no final newline and the last line of the
  edited document is empty, that empty line is lost (`"a\nb"` plus an empty line saves as
  `"a\nb\n"`, two lines).
- Scratch save tests on real files: a base with one sum and with no sums is `Changed`; a file
  renamed away is `Changed` and no file comes in its place; the same bytes put back are written;
  a second save with the old base after a save is `Changed`; a file of 30,000 lines with mixed
  line ends and no final newline keeps the bytes of each untouched line.
- Read by hand: every block sum is checked under the lock, and `Iterator::eq` refuses a base with
  fewer or more sums; the scan sums exactly the bytes of `stamp.len` (`range_scan.rs`), so the
  length and the sums agree; a missing file is `Changed`, not created. The notes path keeps its
  behavior: `over` gives `under_lock` the same filter, the same UTF-8 answers and `disk`, which is
  what `Locked::write` used. The save holds the file read once and the edited bytes once (the
  backup and the restore write from the same slice): the one peak of decision (3).
- Hand mutants: four, three failed a test; one passed (A6W-101).

## Findings of the fix review (572195bf)

Reviewed: `git show 572195bf`, with `src/runtime/perform_backup.rs`, `src/atomic/backup.rs`,
`src/atomic/lock.rs` and `src/runtime/range_scan.rs`. Evidence marked "shown" comes from scratch
tests in `src/runtime/large_save_tests.rs` and from hand mutants, all removed after the run.

| ID      | Severity | Location                           | Finding                                                                                                   | Requirement                | Outcome |
| ------- | -------- | ---------------------------------- | --------------------------------------------------------------------------------------------------------- | -------------------------- | ------- |
| A6W-110 | medium   | `src/runtime/perform_backup.rs:55` | The choice of the user over a large file that changed since the question answers `Found::Both` with the whole text of the file and of the backup (shown); `Look` and `Keep` always do. | DOC-27, BUDGET-1, WRITE-29 | fixed (c7d7a9de; fix review accepted) |

### A6W-110: the answer to a choice over a large file holds both texts

A6W-100 keeps the text out of the answer of the save, and the test sends the choice of the user
with the two sums through `Reconcile::Choose`. When the sums still fit, the answer is
`Found::Chosen`, with no text. When the file or the backup changed since the question, `choose`
answers `found(locked)`: `Locked::versions` reads both files whole, and `Version::of` makes each a
`Version::Text(String)` for the core. Shown: a save over a waiting backup of a file of 50,000
lines, a change of one line outside, then the choice with the sums of `Waiting`: the answer holds
the whole file, 538,890 of 538,890 bytes. For a file of 1 GB that is 1 GB or more in one message;
the notes path of the core keeps both texts in the question and diffs their lines on the loop
(`conflicts_text.rs`, A6W-100). The trigger is likely, not rare: a backup waits after a write that
stopped, often while the other program still writes the file. A second question for the same
file, through `Reconcile::Look`, has the same defect, and no plan line says how stage 5b asks
again.

Suggested fix: give the large path an answer without text for each reconcile command: for
example a `Version` with the length and the streamed hash for a file above the budget of DOC-27,
made from the same `sized` read as `Waiting`, and the question of the core for a large document
built on it. Add a test that a choice over a changed large file, and a look, answer no text.

## Findings of the fix review (8d38b7fc)

Reviewed: `git show 8d38b7fc`, the fixes of A6W-90 to A6W-92, with
`src/core/docs/large/{owner,registry}.rs`, `src/core/app/files_open.rs` and
`src/runtime/perform_files.rs`. Evidence marked "shown" comes from scratch tests in
`src/core/app/read_large_tests.rs` (the fake runtime, budget 64 KiB) and in
`src/runtime/perform_files_tests.rs` (real files through `Driver`, a release build), all removed
after the run.

| ID      | Severity | Location                           | Finding                                                                                                   | Requirement                | Outcome |
| ------- | -------- | ---------------------------------- | --------------------------------------------------------------------------------------------------------- | -------------------------- | ------- |
| A6W-120 | medium   | `src/core/app/files_open.rs:129`   | The place of an open of the large document that shows uses the line count of its last scan: a line that the file got after that scan is said to be past the end, and the view stays at the old last line also after the next scan counts it (shown). | A6b draft, FIND-3, INTER-15 | fixed (ebe33fcc; fix review accepted) |
| A6W-121 | medium   | `src/runtime/perform_files.rs:204` | The open note is read whole at each load whatever its size, and the core renders it whole on its loop: memory and time grow with the file, with no bound (shown: 16 MiB, 25.8 s and a peak of 820 MB; 48 MiB, 228 s and 2.4 GB). | BUDGET-1, A6b draft        | fixed (b482cbdf, DOC-35; fix review accepted) |
| A6W-130 | high | `src/core/docs/large/registry.rs` `LargeDocs::view` | The old owner is closed through `close`, not `hide`: opening another large document while write mode has unsaved edits drops them, with no save and no message (shown: type "a", open `/r/other.log`, zero saves). Fix: route the old view through `hide()`. New in the review of c7d7a9de. | WRITE-18 | fixed (a1db4dcc; fix review accepted) |
| A6W-131 | high | `src/core/docs/large/registry.rs` `hide`, `write.rs` `start_save` | While a save runs, `start_save` only sets `again`, then the owner closes: keys typed during the save are lost (shown: save sent, type "b", leave, Written, zero saves). Fix: keep the owner, its draft and `again` until the save and the rebase end, then send the second save. | WRITE-18 | fixed (a1db4dcc; fix review accepted) |
| A6W-132 | medium | `src/core/docs/large/write.rs` `rebase` | The replay of the `since` ops checks only the line count: a change from outside between the write and the rescan is overwritten, or an op lands on a shifted line (shown: "THEIR" on line 1 lost in the next save). Fix: `Saved::Written` returns the length and sums of the written bytes, and `rebase` replays only when the new scan matches them. | WRITE-10, WRITE-18 | fixed (a1db4dcc; fix review accepted) |
| A6W-133 | medium | `src/text/windows` `edits.rs` `apply`, `write.rs` `rebase` | In a file with no final newline an empty last line is written as only the newline; the rescan counts one line fewer than `sent_lines`, so keys typed during the save become a false conflict that cannot be saved, with no message. Fix: make the line counts agree, or rebase from the scan of the written bytes (A6W-132). | DOC-32 | fixed (a1db4dcc; fix review accepted) |
| A6W-134 | low | `src/runtime/perform_backup.rs` `found` | `found()` reads both files whole as strings before `shrink`: about twice the file size at the peak, off the loop. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-135 | low | `src/core/docs/large/registry.rs` | Leaving a document in conflict drops its edits with only a flash; a save that answers Changed after the document closed loses them too. | WRITE-18 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-136 | low | `src/core/docs/large/write.rs` | After a written save the exit waits for the rescan; a scan that fails leaves `saving` as Written until the time limit ends. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-140 | medium | `src/core/app/read_large.rs` `fit`/`lines`, `files_open.rs` `place_when_open` | On a reopen the waiting place is applied after the user moved the view by hand: during the rescan `counted()` is none but `lines()` keeps the old lines, so keys move the view (shown: 20,000 lines, reopen at line 5,000, End, scan answer: the view jumps to 5,000). Fix: drop the waiting place when the user moves the view or edits. New in the review of ebe33fcc. | INTER-15, DOC-28 | fixed (1bb95d51; fix review accepted) |
| A6W-141 | low | `status::Msg::Unsay` | `Unsay` removes only the message on screen; a matching "no line" message waiting in `later` shows later, false by then. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-142 | low | `src/core/app/read_large.rs` | When a kept step line is reached later, the chip window with the kept output of the step stays open. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-150 | medium | `src/core/docs/large/registry.rs` `answer`/`hide`, `answer.rs` `indexed`/`fail` | A left document whose scan after the save fails stays in `Saving::Written` forever: only the shown document gets `Touched`, so nothing scans it again; it never closes, "saving" stays on screen and the quit waits until `EXIT_LIMIT`. Fix: when the scan of a leaving document fails, close it with the `dropped` message. New in the review of a1db4dcc. | WRITE-18 | fixed (4d72f296; fix review accepted) |
| A6W-151 | low | `src/core/docs/large/registry.rs` | Opening the same file again while its old document is leaving makes a second owner; its scan may come before the second save, so its own save can become a false conflict. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-152 | low | `src/core/docs/large/registry.rs` | A leaving save that fails or waits for a backup choice drops the edits with a message, with no retry. | WRITE-18 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-161 | low | `src/core/app/read_large_tests.rs` | The tests of 1bb95d51 do not cover a move that comes before the answer of the open. New in the review of 1bb95d51. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-170 | medium | `src/core/docs/large/registry.rs` `hide` | The scan after a save fails while the document shows, then the user leaves: `hide` adds it to `leaving`, but no request is pending and nothing touches it again; it never closes and the quit waits until `EXIT_LIMIT` (the fix review of e2997600 rejected A6W-150 for this case). Fix: in `hide`, when the draft waits for a scan and no scan runs, scan again or close as `answer` does. | WRITE-18 | fixed (4d72f296; fix review accepted) |
| A6W-180 | medium | `src/core/app/write_large.rs` `quit`, `src/core/docs/large/registry.rs` `saving` | A quit while the document still shows after its failed scan after a save: `app.quit` is set with no command and no message, the exit waits the full `EXIT_LIMIT`, and the edit typed during the save is lost with no word (`given_up` names only small writes). Fix: on the quit, scan a stuck shown document again or close it with the dropped message, and count in `saving` only owners that are not settled. New in the review of 4d72f296. | WRITE-18, WRITE-34 | fixed (34dcec96; fix review accepted) |
| A6W-181 | low | `src/runtime/terminal_measure_tests.rs` | The ignored measurement test overwrites `.git/HEAD` and `zendo-config.toml` in the folder of the file it is given and removes neither. | - | fixed (adafd1f1; fix review accepted) |
| A6W-190 | medium | `src/core/app/write_large.rs` `quit`, `registry.rs` `saving` | Type "a", save, type "b", quit; the save writes and its scan fails: `saving()` turns false, the exit ends at once and "b" is lost with no word (the fix review of adafd1f1 rejected A6W-180 for this order). Fix: check the stuck state in `quit` and during the exit, and treat it as WRITE-34. | WRITE-34 | fixed (34dcec96; fix review accepted) |
| A6W-191 | medium | `src/core/app/write_large.rs` `quit`, `warned` | The warning of a stranded document stays set: a touch rescans, the rebase succeeds, the user types "c" and quits; `quit` returns at `warned()` and sends no save, so the exit loses the edits silently. Fix: clear `warned` when the document leaves the stranded or stuck state. | WRITE-34 | fixed (34dcec96; fix review accepted) |
| A6W-192 | low | `src/core/app/write_large.rs` `quit` | A stranded document plus a small note waiting for the choice of a version needs three quits, not two. | WRITE-34 | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-200 | medium | `src/core/app/write_large_props_tests.rs` `take` | The model of the property test is weakened: a flash lasts 4 s and is recorded again at each event, so an old warning names every later key; a mutant that loses a key typed after a warning passes. Fix: record a flash only when its time changes. New in the review of 34dcec96. | WRITE-34 | fixed (c0edda26; fix review accepted) |
| A6W-201 | medium | `src/core/app/write_large_props_tests.rs` | 269 of 300 cases type no key, because the scan of the open is not answered and the keys run app actions; only 7 cases reach a quit warning. Fix: answer the scan of the open first. | WRITE-34 | fixed (c0edda26; fix review accepted) |
| A6W-202 | medium | `src/core/app/write_large.rs` `quit`, `in_no_file` `refused` | After a save that failed (disk full), neither quit tries the save again, and the second quit loses edits a retry would write. Fix: on an error send the save again at the quit; warn only for a waiting backup. | WRITE-7 | fixed (c0edda26; fix review accepted; the retry is right and its unit tests fail on the mutant) |
| A6W-210 | medium | `src/core/app/write_large_props_tests.rs` | The property test passes a mutant with no retry of a failed save at the quit: the warning names the file, so the key check passes. Fix: when the last save answer failed and nothing was sent since, require the first quit to send a save. New in the review of c0edda26. | WRITE-7 | no change needed (the unit tests `the_quit_tries_a_failed_save_once_more` and `a_key_after_a_warning_is_named_by_the_next_quit` fail on that mutant) |
| A6W-211 | low | `src/core/app/write_large_props_tests.rs` | The property test takes 8.5 s. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |
| A6W-220 | medium | `src/runtime/perform_files_tests.rs` `an_open_note_past_the_budget_shows_plain_rows` | The test checks only read mode: the mutant `plain: false` in `send` (`src/core/app/fit_model.rs:199`) passes, so formatting work in the size of the file in write mode goes undetected. Fix: after `i`, assert that the written document is plain. New in the review of b482cbdf. | DOC-35 | fixed (96cf8d7a; fix review accepted) |
| A6W-221 | low | `docs/zendo/internals/document/large-documents.md` | The note of the spec does not list DOC-35 as implemented. | - | skipped (deferred: the user stopped the review rounds on 2026-12-09) |

### A6W-120: a line after the last scan is said to be past the end

`place_when_open` takes the line count from `read::large::lines`, the count of the last scan that
ended. An open of the path of the large document that shows reuses its owner: `LargeDocs::view`
(`registry.rs:114`) only fits the view and asks no scan, so `document_opened` applies the place at
once with the old count. Shown (fake runtime): `big.log` of 20,000 lines shows; the file grows to
30,000 lines; an open of it at the step line 25,000 before the next look: the view goes to line
19,999 and the status line says "the file has no line 25001 anymore". After the look and its scan
(30,000 lines), the view stays at line 19,999 and nothing corrects the place. The case is common
for the files that are large: a log that a program or a step still writes, a find hit or a step
line in the lines just written, within the second between two looks or during the scan of a
large file. Before the fix the view opened at the top with no word; now the word is false.

Suggested fix: when the line of the place is not under the count of the last scan, keep the place
and ask a scan (as `touched` does), and apply the place, or say that the line is past the end,
only when a scan that started after the open ends. A test: a document that grows between its scan
and an open at a line in the new part lands on that line with no word.

### A6W-121: the open note is read and rendered whole at any size

`said` in `loads.rs:102` names the current document, when it is a known note, as `open` of
`LoadNotes`, and `load_notes` reads `open` whole whatever its length (`perform_files.rs:204`). The
answer replaces the text of the note in the library, and the editor follows the disk:
`fit_document` → `Writer::change_document` → `Kept::update_lines` renders the whole text on the
loop of the core (the stack of the scratch test). Shown (release, default budget 10 MiB, a note
open in read mode that a program rewrites with log lines): 16 MiB: the look takes 25.8 s, the peak
RSS goes from 33 MB to 820 MB, and the next key (`G`) takes 3.4 s; 48 MiB: the look takes 228 s
and the peak RSS is 2.4 GB. The memory grows about 50 times the file, and the time about with the
square of its length (three times the length, nine times the time): a log note that grows to 1 GB
while open needs about 50 GB, or the screen stops for about a day. Each look of a note that keeps
growing reads and renders it whole again. The lines had no blank line between them (one
paragraph), as in a log. The rule "a document keeps its mode until it opens again" holds only while the note stays
near the budget, and the fix gives it no bound.

Suggested fix: bound the exception: read `open` whole only up to a limit (for example twice the
budget); past it, the load answers the path as known and grown, the library keeps the note with
its old text and no new body, the screen stays on it, and the note reopens through
`LargeOpened` in read mode when no edit waits; with edits in write mode, the save goes to the
conflict path of a large document. A test: an open note that grows past the limit stays the
current document and is not read whole.

## Readiness for stages 3 and 4

Stage 3 (`Kept` over `Windows`) can start on this model after A6W-30 and A6W-31, which decide
what an append and a change do and need a retry policy that does not run on each `show`; A6W-34
and A6W-35 belong to stage 3 itself. Stage 4 (prefetch) has its slot (`ahead`), one read ahead in
flight, and a rule that keeps the window of the view; A6W-32 adds the missing test of that rule.
No watch of the file exists yet: a change while the view stays in held windows is not seen until
a read; stage 3 should name it.

After 1c204cf1: the retry policy no longer runs on each `show`, and appends are news. Stage 3 can
start once A6W-40 is fixed, as its view moves make the cycle likely on a growing log. Stage 3 also
owns the watch: it should coalesce the events (A6W-43) and decide how often `show` runs, as
`extended` allows one scan for each `show`. A6W-41 needs a line in the A6b draft before stage 5
(search) uses line numbers. A6W-42 is independent of the stages. Stage 4 is ready.

After 9c823fb7: the loop of A6W-40 ends, and the block sum is fast and strong enough. Stage 3 can
start. It owns the watch and the cadence of `show`, so it should take A6W-51 (coalesce the events,
show the kept windows during a scan) and A6W-52 (what a moving view does to the row of changes).
A6W-50 must be fixed before stage 5 (search) uses line numbers. A6W-53 is independent.

After 73f42fc9: the spot goes round a file that grows slowly, and the test gaps of A6W-53 are
closed. A6W-60 (a file that grows by the budget or more between two scans, and the bound of the
plan line) must be fixed before stage 5 uses line numbers. A6W-51 and A6W-52 stay with stage 3a.

After 2037bc04: the spot goes round a file that grows at any rate, within 2 × ceil(length /
budget) scans. A6W-70 (a shrink below the round) must be fixed before stage 5 uses line numbers;
A6W-41 stays open for it. A6W-51 and A6W-52 stay with stage 3a.

After c2701401: the bound of the plan line holds also after a shrink; stage 5 can use line
numbers. A6W-80 is a doc fix. A6W-51 and A6W-52 stay with stage 3a.

After 360df68a: read mode works from the windows, and the rows equal the file at every position
checked, at 200 MB and 1 GB in about 40 MB. A6W-90 must be fixed before stage 3b: a screen of
long lines reads without an end. A6W-91 and A6W-93 need a line in the A6b draft on a document that
crosses the budget; A6W-92 can go with 3b or before it. A6W-51 and A6W-52 are closed.

## Checks run

Fix review (8d38b7fc), 2026-12-09:

- `cargo test --lib -- core::docs::large core::app::read::large runtime::perform_files
  runtime::perform_tests runtime::range text::windows`: 106 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo test --test code_size --test
  traceability --test user_data_writes --test external_programs --test core_source --test
  file_watch`: all passed.
- Hand mutants: 14. Twelve failed at least one test (see "Fix review"). Two passed with no visible
  effect: the shares without the reuse of the read of the line before, and without the `got`
  check.
- Scratch tests: the reopen of a grown large document at a line in the new part, and a first open
  whose file grows during the scan (A6W-120); a release test of a real file of 100 MB in 200 lines
  of 512 KiB at the default budget, run three times (A6W-90); a release test of an open note that
  grows to 16 MiB and to 48 MiB (A6W-121). All scratch code and files removed; the tree of the
  review was the commit again at the end.

Stage 3a (360df68a), 2026-12-09:

- `cargo test --lib -- core::docs::large core::app::read::large runtime::perform_files
  runtime::range text::windows`: 93 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo test --test core_source --test
  core_update --test code_size --test traceability --test user_data_writes --test
  external_programs`: all passed.
- Hand mutants: 16. Ten failed at least one test (see "Fix review" for the six of A6W-51 and
  A6W-52; the refusal line, the list of refused keys, the skip of `extra` in `load_notes`, the
  margin of `follow`). Six passed (A6W-96).
- Scratch tests (budget 256 KiB, real files through `Driver`): 600 random keys (PgDn, PgUp, Up,
  Down, End, Home, the wheel) over a 2.5 MB file with empty lines, lines of up to 3,000 bytes,
  tabs, Cyrillic and CJK, `\r\n` lines and no final newline: after each key each row equals its
  line and the cursor is on the screen. An append, a rewrite in place at the view and in the
  middle, each followed by a look: the right lines. A shrink below the budget (A6W-93); a note that
  grows past the budget in write mode, against the same test with no budget (A6W-91). Long lines
  in the fake runtime of `read_large_tests.rs` (A6W-90).
- A scratch release test at 200 MB and 1 GB, run twice (the table of the stage 3a findings), and
  one at 100 MB of 512 KiB lines, stopped after 18 minutes (A6W-90).
- All scratch code and files removed; the tree of the review was the commit again at the end.

Fix review (c2701401), 2026-12-09:

- `cargo test --lib -- core::docs::large runtime::range_read runtime::range_scan
  runtime::block_sum text::windows`: 85 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo test --test code_size --test
  traceability`: passed.
- Hand mutants: 3 on the `None` arm of `indexed`, each failed `a_whole_scan_starts_a_new_round`
  (see "Fix review"). The tree of the review was the commit again at the end.

Fix review (2037bc04), 2026-12-09:

- `cargo test --lib -- core::docs::large runtime::range_read runtime::range_scan
  runtime::block_sum text::windows`: 84 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo test --test code_size --test
  traceability`: passed.
- Hand mutants: 3, each failed at least one new test (see "Fix review"): the old A6W-50 rule, a
  round never renewed, a new round at the old length.
- Scratch probe: a shrink below `round` mid-round and a slow growth after it (A6W-70). A file that
  stops growing gets full scans (`grown` is false for the same length), which index it whole.
  Removed; the tree of the review was the commit again at the end.

Fix review (73f42fc9), 2026-12-09:

- `cargo test --lib -- core::docs::large runtime::range_read runtime::range_scan
  runtime::block_sum text::windows`: 82 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test code_size --test traceability --test user_data_writes --test
  external_programs`: all passed.
- Hand mutants: 9, each failed at least one test (see "Fix review"): the old spot line, a spot
  that stays at 0, two weak rounds, `again` ignored after a failed scan and after a stop only,
  `doubt` kept after a good scan, no `doubt` in `held`.
- Scratch probes: the spot of a model file at five rates of growth; a real file at four rates of
  growth (A6W-60); a real file that shrinks to 600 lines, gets a rewrite in place and grows to
  1,405 lines: the line count was right at each of nine scans. A scratch build of the suggested
  fix of A6W-60. All removed; the tree of the review was the commit again at the end.

Fix review (9c823fb7), 2026-12-09:

- `cargo test --lib -- core::docs::large runtime::range_read runtime::range_scan
  runtime::block_sum text::windows`: 77 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test code_size --test traceability --test core_source --test core_update --test
  user_data_writes --test external_programs`: all passed.
- Hand mutants: 14. Ten failed at least one test (see "Fix review"). Four passed: `again` ignored
  after a failed scan, `doubt` kept after a good scan, and two weak rounds (A6W-53). The mutant
  without `doubt` failed only the model test.
- A stand-alone release program: the lanes of `Sum` against a reference xxh64 (checked with two
  known values), the time of the sum over 200 MB, and the collisions of the weak rounds.
- Scratch tests for A6W-50 to A6W-52: each showed the defect; removed after. The tree of the
  review was the commit again at the end.

Fix review (1c204cf1), 2026-12-09:

- `cargo test --lib -- text::windows runtime::range_read runtime::range_scan runtime::block_sum
  core::docs::large runtime::guard runtime::abort`: 75 passed.
- `cargo test --lib`: 2,060 passed; three failed also outside this change (two tests of
  `runtime::terminal` that measure time, one of `agent::api::cli` that needs a login).
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test core_source --test core_update --test core_messages --test code_size --test
  traceability --test user_data_writes --test external_programs`: all passed. The core files of
  the change read no file, clock or runtime module.
- Hand mutants: 20. Sixteen failed at least one test (see "Fix review"). Four passed: a scan that
  reads to the end with the cap of `want` kept (no effect: the cap stops it), `touched` that keeps
  `stopped` (A6W-43), and a block sum of a plain xor or a plain sum (A6W-42).
- Scratch tests for A6W-40 to A6W-43: each showed the defect; removed after. A stand-alone release
  program timed the block sum and three other mixes over 200 MB. The tree of the review was the
  commit again at the end.

Fix review (2b2289ea), 2026-12-09:

- `cargo test --lib -- text::windows runtime::range_read runtime::range_scan core::docs::large
  runtime::guard runtime::abort`: 62 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test core_source --test core_update --test core_messages --test code_size --test
  traceability --test user_data_writes --test external_programs`: all passed.
- Hand mutants: 26. Twenty-one failed at least one test (see "Fix review"). Five passed: the route in
  `step.rs` (A6W-34), `keeps` without `.rev()` and without the `MAX_READ` check (A6W-32), the
  `min` line in `show` (no effect), and a read ahead that covers the view taken as a place read
  (no effect: it holds the view itself).
- Scratch tests for A6W-30 and A6W-31: each showed the defect; removed after. A stand-alone
  release program for A6W-33. The tree of the review was the commit again at the end.
- Read by hand: the stop flag. A cancel before the task starts stops it; a cancel while it runs
  stops it between blocks, and `unless_aborted` drops its answer; a cancel after the answer was
  sent finds the ticket cancelled in `Latest`, and the core drops it. No case takes a stale
  answer. The thread-local flag is restored after each task, also after a panic, as `guarded`
  catches it inside `running`. The ring evicts whole windows, the oldest first, and `room`
  matches it.

Stage 2 (c33f87bf), 2026-12-09:

- `cargo test --lib -- text::windows runtime::range_read core::docs::large runtime::guard
  runtime::line_scan`: 48 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test core_source --test core_update --test core_messages --test code_size --test
  traceability --test user_data_writes --test external_programs`: all passed.
- Hand mutants of the fixes: nine, each failed at least one test (see "Fix review"). The mutant of
  A6W-27 passed all tests.
- Scratch tests for A6W-20, A6W-22, A6W-23, A6W-24 and A6W-25: each showed the defect; removed
  after. The tree of the review was the commit again at the end.
- Four tests of `runtime::terminal` that measure time failed under `cargo test` on the machine
  under load, also without a mutant; they are outside this review.

Stage 1 (75edbb09):

- `cargo test --lib -- text::windows runtime::line_scan`: 18 passed.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo test --test code_size --test core_source --test user_data_writes --test external_programs
  --test traceability`: all passed.
- Scratch tests for A6W-1, A6W-2, A6W-3, A6W-5 and A6W-6: each showed the defect; removed after.
- Seven hand mutants: six failed the tests, one (A6W-7) passed.
- Read by hand: offsets above 4 GiB use `u64` in the index, the plan and the ring; no `u32`. The
  count of lines matches `str::lines` for `\n`, `\r\n`, a lone `\r`, no final newline and an empty
  file. A char across a block edge is whole when its window holds both blocks, and a cut ends
  before it. `index_file` reads with a buffer of 64 KiB, retries on `Interrupted`, returns other
  errors, and is the only IO of the stage. The budget holds in `take`, in eviction and in cut lines:
  `memory()` counts the capacities, and the ring never grows past its cap.
