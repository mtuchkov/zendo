# Critic report: ADR 0044 on the top of the stack (344349ae..b619ac53)

Verdict: **ACCEPT**. Nothing of the stack is lost and nothing of ADR 0044 is undone. Findings 1 to 8
and 10 of the earlier review are fixed, and finding 9 needs no change. The four new findings are low.

Evidence: `git show` of each commit, `git show --cc c3230ada`, `git diff 344349ae..b619ac53`, the
tree `b619ac53`, and the log `/tmp/s4-check-adr44-d.log`. In that log clippy and the build pass,
nextest gives 4931 passed and 16 skipped (the ignored `probe` is one of the 16), the doctests pass,
the format check passes, and the log ends `EXIT-CORE 0`. I built nothing. I counted the words with
the rule of `tests/governance/doc_limits.rs` in a short script.

## Point 1: the merge resolution

- `git diff-tree --cc` lists these files as changed on both sides: `src/atomic.rs`, `src/atomic/lock.rs`,
  `driver_msgs.rs`, `folder_watch.rs`, `src/runtime/mod.rs`, `perform_files_tests.rs`,
  `services_tests.rs`, `sources.rs`, `terminal_tests.rs`, `tests/governance/main.rs`,
  `core_messages.rs`, the three graph files and `tests/graph-baseline.toml`. Only three files have a
  hand resolution in the combined diff:
  - `src/runtime/mod.rs` keeps `given_paths` and drops `guard`.
  - `tests/governance/main.rs` keeps `message_time` from the stack and adds `panics` from the ADR.
  - `graph-baseline.toml` keeps the comment of #254 from the stack, with `graph_foreign_reads = 739`.
  Git merged the other files with no conflict, and the full check passes on them.
- `graph_foreign_reads` 748 → 739: the diff of `tests/app-graph.md` under the key removes exactly 9
  items, all of them `runtime::guard::Asked → …` (`Why`, `Setting`, `base_pick::git::Cmd`, `LargeCmd`,
  `Question`, `FileOp`, `Scan`, `ForkEdit`, `DiffAsk`). No other item changed. `graph_cross_edges`
  stays at 1053 in the merge: it loses `runtime::guard::Asked → text::decor::delta::DiffAsk` and gains
  `runtime::terminal::panic::fn → atomic::fn`.
- Stack code that goes on after a panic: the only form in `git diff 1a372e9d 344349ae -- src` is
  `given_paths.rs` (`unwrap_or_else(PoisonError::into_inner)`). `3fa09a95` fixes it with `expect`, as
  ADR 0044 asks ("shall panic at the next use"). I found no other `catch_unwind`, poison form,
  `is_poisoned` or ignored `join()` in `src` at `b619ac53`. The rest of the `lock()` uses go through
  wrappers that the check of the ADR branch already covers. `panics::no_code_goes_on_after_a_panic_of_another_thread`
  passes in the log.

## Point 2: findings of the earlier review

| # | Outcome | Notes |
| - | ------- | ----- |
| 1 | fixed | `23fb21bf` formats `panic_probe.rs`, and the log reports `✓ format-check`. |
| 2 | fixed | `atomic.rs` re-exports `stop::{alive, stopped}`. The forwards in `in_place` and `perform_files::stopped` are gone, and `executor_stop` and `perform_files::file_op` name `crate::atomic::stopped` and `atomic::alive`. |
| 3 | fixed | `main` calls `terminal::Restore::reports_in(state::panic_log(&cfg.root), state::add_report)`. `perform::keep_reports` and `terminal::reports_in_repo` are deleted. The check in `program_terminal.rs` (`ends_by_a_panic_first`) asks for exactly that line. |
| 4 | fixed | The new modes `worker` and `loop-probe` use `panic_probe::add_report`, which tries a locked write in the hook. `the_hook_of_any_thread_stops_the_writes_first` checks both modes, and `no_write_after_the_panic` also runs for `plain`. |
| 5 | fixed | `probe` is `#[ignore = …]`, its comment names FAIL-9 and FAIL-10, it fails without its mode (`expect`), and its parents start it with `--ignored --exact`. |
| 6 | fixed (in the text) | ADR 0044 now says that a copy, a board batch or a telemetry record in the queue of its worker still runs. See new finding 4: the ADR is approved, and its note does not list this edit. |
| 7 | fixed | ADR 0042 (two lines) and ADR 0043 (one line) say "Replaced by ADR 0044" in place. ADR 0044 names `panic_probe.rs`, and the milestone no longer names `guard.rs`. |
| 8 | fixed | The 500 ms sleep is replaced by a wait for a state (`waits_for_the_end`) or for `WENT_ON`, and the test asserts `the loop: waits for the end`. See point 3 and new finding 3. |
| 9 | no change needed: agreed | The rule of the checker gives exactly 1,000 words after the front matter (my earlier 1118 counted the table marks). AGENTS.md checks "at most 1,000", so the file is within the limit. A child `failures/panics.md` would turn `failures.md` into `failures/failures.md`, a new folder of `docs/`, and that is a change of the project structure, which needs the user. Risk: the next edit of `failures.md` must split it, or lose words. |
| 10 | fixed (mitigated) | `Perform` and `Executor::start_with` are `#[doc(hidden)]`. Cargo.toml has no `testing` feature, and the mock binary is a crate of its own, so `pub` is needed. |

## Point 3: the test hook `WAITS` / `Restore::waits_for_the_end()`

- It is sound. `wait_for_the_end` sets `WAITS` inside `while ENDS { … park }`, so `WAITS` is true only
  for a thread that reached the waiting point while `ENDS` was set. The code never resets `ENDS`, so
  the thread stays there; a spurious unpark only loops again. In mode `drop` the loop is the only
  thread that calls `wait_for_the_end`. The loop sees `IN_THE_HOOK` only after `end()` swapped `ENDS`
  (the report is added after the swap), so its drop always enters the waiting body. This is "a thread
  that waits at a known point", as the AGENTS.md rule asks.
- Comparison with `atomic::on_first_pause`: that hook is `#[cfg(test)]` and works per thread. This one
  must be `pub` because a separate binary uses it, like the existing `ends_within`. It costs one
  atomic store per park, and only during an end by a panic.
- CORE-1 and the other rules: no breach. `terminal_panic.rs` is in `src/runtime`, and no model holds
  the atomic.
- The polling in the mock has a 30 s deadline and a named outcome
  (`neither waits for the end nor went on within 30 s`), but the default end limit of 5 s
  (`END_LIMIT_MS`) ends the process first, so that deadline can never be reached (new finding 3).
- Moving `WENT_ON` to after the file write is correct. A loop that goes on now ends `main` with exit
  0, and `ends_by_a_panic` fails on the exit status, on `the loop draws on`, and on the `after` file.

## Point 4: `6f423107` and `within_three_runs`

- The use is correct. The timed work runs at most three times, one run after the other. A run returns
  `Err` only when `given` is `Some`, that is, when the way out names something that it did not do.
  This is the sign that `EXIT_LIMIT` (2 s) ran out, and the sibling test
  `a_way_out_names_a_save_that_its_limit_left_out` shows that the words appear exactly then. Each run
  cleans its folder before it returns.
- Defects stay visible: one that always leaves words fails all three runs with
  `no run within its bounds`, and one that gives the wrong files with no words still fails the
  `assert_eq!` at once. The test always waits for a time limit in the code (2 s for two rounds of work
  on disk), so it is a test of a time bound, and the AGENTS.md rule applies. The only thing that can
  hide is a defect that leaves words in at most two of three runs. That is the cost the rule accepts.
- The commit message says "each run in a folder of its own", but every run uses the same name,
  `zendo-way-out-late-moves` (new finding 1). The sibling test with the same limit was not wrapped
  (new finding 2).

## Point 5: the +3 pairs of `5c48e3ad`

Confirmed exactly: the items under `graph_cross_edges` gain only
`main::fn → setup::state::fn`, `runtime::executor::Executor → atomic::stop::fn` and
`runtime::perform_files::fn → atomic::stop::fn`. The other lines of that diff move items without a
change (`Context`, `large_save`, `perform_files → in_place`). `runtime::perform → setup::state` stays,
because `perform` still uses `state`. `runtime::terminal → runtime::perform` goes, but it is a pair
inside `runtime` and does not count. 1053 + 3 = 1056. These are the pairs that the user approved on
2026-12-18. The pull request needs the line `Exception approved: numbers.graph_cross_edges` in its body.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| - | -------- | -------- | ---- | ------- | ------------- |
| 1 | `src/runtime/exit_tests.rs`, `a_way_out_does_the_moves_that_its_drain_releases` (line about 1215) | low | AGENTS.md Tests ("a test shall keep its files in a folder of its own"; each run of a timed test is independent) | Every run uses `test_folder::temp("zendo-way-out-late-moves")`, and that contradicts the commit message. A run reruns only when the limit ran out, which means work was still in flight. `Drop for Executor` waits at most `EXIT_LIMIT` more for that work, and a late move or save can land in the folder that the next run made again with the same path. The siblings in the same file use `{run}` for this reason (lines about 998 and 1129). | Count the runs as the siblings do: `let mut run = 0; within_three_runs(\|\| { run += 1; let root = test_folder::temp(&format!("zendo-way-out-late-moves-{run}")); async move { … } })`. |
| 2 | `src/runtime/exit_tests.rs`, `a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases` (line about 1236) | low | AGENTS.md Tests (timed work runs up to three times) | This test has the same 2 s limit of the way out for a move and the save that it releases, and it asserts the files after the limit. A busy machine can spend the limit here too, as in the test that `6f423107` fixed. | Wrap it the same way: return `Err` when `given` is `Some`, with a folder per run. |
| 3 | `src/bin/zendo-mock-panic/main.rs`, `add_report_and_hold` and mode `drop` | low | AGENTS.md Tests (a polling deadline far above normal, 30 s; its failure names what it waited for) | The hook polls for 30 s, but the limit thread of `end()` ends the process after `END_LIMIT_MS` (5 s, which mode `drop` does not change). The 30 s deadline and its named outcome can never happen. A slow loop gives exit 101 and a report with no `the loop:` line, and the test failure then names nothing. `panic_while_the_loop_ends` also falls through without a word after 30 s. This is older code, out of scope. | In mode `drop` call `terminal::Restore::ends_within(Duration::from_secs(60))`, so that the 30 s wait and its words apply. Optionally make `panic_while_the_loop_ends` panic with a message at its deadline. |
| 4 | `docs/architecture/decisions/0044-a-panic-stops-zendo-at-once.md`, front matter `note` and Consequences | low | AGENTS.md Documentation (a reviewed document; `approved` is set only after the user approves) | `b619ac53` changes the Consequences of an approved record ("So does a copy, a board batch or a telemetry record …" and the name of `panic_probe.rs`). The `note` lists the changes after the approval that the user has not seen yet, but not these. The edit also leaves a broken line: "backups. Only the" / "TUI waits …". | Add to the note: "and the work in the queue of a worker that still runs (review of the merge, 2026-12-21)". Reflow the paragraph. |

## Short verdict

ACCEPT. The merge keeps the stack and ADR 0044 together. The guard and its 9 reads go, `given_paths`
stays, and its poison recovery now panics. Findings 2 and 3 are paid honestly with the approved +3
pairs, and findings 1, 4–8 and 10 are fixed. Finding 9 needs no change, and the reason is sound
(exactly 1,000 words; a split needs a change of the project structure). The four new findings are low
and can go into the next commit of this branch.
