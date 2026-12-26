# Critic of R1 part E, round 3 (`a08c52f9..c534157b` tree diff; chain `172b1108..c534157b`, 6 commits)

Clone `/data0/tmp-s4/s6/crit-r1e3` at `c534157b` (clean after the mutations); logs `/data0/tmp-s4/s6/crit-r1e3-logs/`;
tools `/data0/tmp-s4/s6/crit-r1e3-tools/`. The target dir `/data0/tmp-s4/s6/crit-r1e3-target` is deleted.

## Verdict

**Approved: no finding.** G1 of `critic-r1e2.md` is fixed. The 8 sync tests moved to the root with their checks and
IDs; the header of `git_tests.rs` is true; the user item is true in size. The full check and
`baseline-check --base 172b1108` pass. No baseline number rose; no snapshot, `Cargo.toml`, `docs/book` or
`project-structure.toml` changed.

## Findings

| id | location | severity | rule | what | fix | outcome |
| -- | -- | -- | -- | -- | -- | -- |

(none)

## Checks of the brief

- **The 8 moved tests** (body compare with `crit-r1e2-tools/fn.py`, old = `a08c52f9:.../sync/git_tests.rs`, new =
  `tests/cli_ops/notes_sync_writes.rs`, comments and attributes included):
  - Byte-equal: `the_sync_takes_each_name_as_it_is`, `a_slow_hook_of_the_commit_does_not_stop_a_save`,
    `a_new_note_that_goes_away_during_the_sync_does_not_fail_it`, `many_long_names_do_not_stop_the_sync`,
    `an_empty_folder_is_nothing_to_commit`, `a_lock_that_zendo_did_not_make_stays`,
    `the_lock_of_a_git_that_zendo_ends_goes_at_the_next_interval` (its `#[cfg(target_os = "linux")]` kept).
  - `the_step_finds_the_lock_where_the_git_file_points`: one line changed, `run(work, &["add","-A"], ..)` became
    `git(..)`. `git` is `run(..).map(lossy utf8 + trim)` (`sync/git.rs:19`), so `unwrap_err()` yields the same
    string and the "delete <lock> by hand" check is unchanged.
  - The requirement IDs in the comments (NOTESREP-2/8/16/17/18/20/21, WRITE-17, FAIL-1/6, B4B-*) are kept.
  - The root helpers `notes_repo`, `waiting_hook`, `end_hook` are byte-equal to the unit ones; root
    `commit_ended_in_its_hook` differs only in `run` -> `git` and `Vec<u8>` -> `String` (accepted in round 2).
  - The test folder names (`notes_repo("...")`) of the 14 root and 6 unit tests are all distinct (18 calls, no
    duplicate), so the shared prefix `zendo-sync-git-` gives no clash.
  - The full run shows 14 `notes_sync_writes::` and 6 `setup::sync::git::tests::` tests passed.
- **No item widened:** the tree diff `a08c52f9..c534157b` touches only `sync/git_tests.rs` and
  `tests/cli_ops/notes_sync_writes.rs`. `command` (private), `with_env` (`pub(crate)`), `may_leave_lock`,
  `clear_killed_in`, `with_step` (`pub(super)`) and `run` (`pub(super)`) are unchanged.
- **Header of `git_tests.rs`:** it is true. Each of the 6 tests left reaches a crate-only item:
  `only_a_git_that_writes_the_index_may_leave_a_lock` (`command`, `may_leave_lock`),
  `with_no_processes_to_see_the_lock_stays_and_the_status_names_it` (`clear_killed_in`),
  `the_step_is_only_for_the_lock_of_the_index_that_fails` (`with_env`), `the_step_comes_in_each_language_of_git`
  (`with_env`, `with_step`), `a_lock_that_is_gone_gets_no_step` and `the_step_finds_the_lock_by_each_form_of_its_path`
  (`with_step`). The file has no `Command::new`. The unused imports `crate::atomic` and `thread` were removed.
- **User item, size:** 28 = 2+1+1+4+9+3+4+4 (as in round 2). `git_tests.rs` 6: true. `land_tests.rs` "29 more than
  the 4 above, of 34": true. I classified all 34: 4 start `sh` through `told_steps`/`told_step`, 29 start git
  through `two_clones`/`git`, and 1 (`the_output_of_git_keeps_each_name`) parses fixed bytes and starts nothing.
  So "about 63" = 28 + 6 + 29 is right. Other runtime unit files that match crate-git names
  (`lock_tests`, `tree_tests`, `find/mod_tests`, the remaining 3 of `sync/mod_tests`) do not start git; tree scans
  call git only for `Want::Changes`, which no runtime unit test uses.
- **Commits:** all 6 pass `.githooks/commit-msg`. Author and committer is the user. No attribution: the grep hits
  are product terms (the mock `claude`, `agent`). `git range-diff` shows only commit 2.4 changed
  (`6f4829d81` -> `2c3e0311f`); the others are patch-equal. The reworded 2.4 message is true: 14 tests in
  `notes_sync_writes.rs`, `git` in place of `run`, 6 tests left in `git_tests.rs`. The moved files are identical
  in 2.4 and at the tip.
- **Baselines vs `172b1108`:** `parent_doors` 24->23, `graph_cross_edges` 1179->1168, `graph_core_cross_edges`
  250->249, `graph_public_model_fields` 130->129. These are the same numbers as in round 2, and none rose.

## Mutations (each reverted with `git checkout HEAD -- <literal path>`; the clone is clean after)

| # | mutation | expected | result |
| -- | -- | -- | -- |
| M1 | `sync/killed.rs` `lock_of`: a `.git` file resolves to `repo/.git` in place of the folder it names | root `the_step_finds_the_lock_where_the_git_file_points` fails | FAIL at `notes_sync_writes.rs:776`, the wt lock gets no step (`m1.log`) |
| M2 | `sync/stage.rs` `commit_stage`: nothing staged returns `Ok(true)` in place of `Ok(false)` | root `an_empty_folder_is_nothing_to_commit`, `the_sync_takes_each_name_as_it_is` fail | both FAIL (`:666`, `:580`, left `Ok(true)` right `Ok(false)`) (`m2.log`) |

## Evidence

- Full check on `c534157b` (`CARGO_INCREMENTAL=0`, `crit-r1e3-logs/full.log`): clippy `--all-targets -D warnings` OK;
  nextest 5681 run, 5681 passed, 14 skipped; `cargo test --doc` OK; `fmt --check` (1.100.1) OK;
  `.githooks/baseline-check.sh --base 172b1108` OK; `ALL OK`, exit 0.
- No test failed and then passed on a rerun. I saw no machine fault.
