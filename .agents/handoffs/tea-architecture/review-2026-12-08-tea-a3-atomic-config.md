---
status: "completed"
date: "2026-12-08"
scope: "commit dd510912, plan item A3 (E73-1): the config, the keymap, the trust records, zendo doctor, zendo setup and the fonts write through zendo::atomic::in_place"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: dd510912, the config and the setup write in place

The commit moves the last writers of user data from the temporary file and the rename to the
write in place of ADR 0029, under the locks of the runtime. The review checked each changed writer
against ADR 0029, WRITE-5 to WRITE-30, FAIL-1 to FAIL-7 and CMD-19, with probes on real files and
hand mutants. Result: the move is complete, and the ten new tests each fail on a mutant that puts
`atomic::write` back. However, the in-place write adds two new failure cases that the commit does
not handle (A3R-1, A3R-2), and the new source check misses a plain rename (A3R-3).

## Scope

Reviewed: every file of `git show dd510912`; `src/atomic.rs`, `src/atomic/in_place.rs`,
`src/atomic/lock.rs`; the start of the program (`main.rs`, `runtime/terminal_start.rs`) for the
lock folder; every call that writes, renames or opens a file for writing in `src` outside
`src/setup/sync`.

Not reviewed: `src/setup/sync` (excluded by the brief); the TUI with a real terminal.

Results that need no finding:

- No write of user data is left outside `zendo::atomic` in `src` outside `src/setup/sync`. The
  remaining direct writes are in `OWN` and write files of zendo itself.
- The CLI and the TUI use one lock folder, `~/.zendo/locks` (`main.rs:76`, `main.rs:120`,
  `runtime/terminal_start.rs:73`). A held lock makes `zendo init` wait about one second and then
  report `✗ agents cannot write …/CLAUDE.md: a second zendo holds its lock`; the other files are
  written, and nothing hangs (probe with an outside `flock` on the lock file).
- The first save with no config and no lock folder works and writes the head comment.
- A symlinked config stays a link; a hard-linked config keeps its inode (the new tests, and
  `a_saved_setting_keeps_a_linked_config_a_link`).
- The older issue "a profile file is left when the config write fails": a probe held the lock of
  the config during `move_profiles`. The profile file got `[env]`, the table stayed in the config,
  and `load` gave the same variables. The next run moved the table and left `sound = true` alone
  in the config. The state heals at the next start; no finding.
- The older issue "the read and the write of the config are not under one lock" is A3R-1. The
  write in place makes it worse.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| A3R-1 | high | `src/setup/config/mod.rs:176` | A save reads the config outside the lock, so it can read a file that a second zendo writes in place, and then writes its edit of that partial text over the whole config. | FAIL-3, CMD-19, WRITE-17 | fixed (91283898; fix review accepted) |
| A3R-2 | medium | `src/setup/config/mod.rs:160` | A `config.toml~~` left by a stop during a write is never reconciled: zendo and `zendo doctor` read the partial config without a word about the backup, and every later save fails. | WRITE-23, FAIL-7, FAIL-6 | fixed (91283898; fix review accepted) |
| A3R-3 | medium | `tests/user_data_writes.rs:39` | The source check does not see `fs::rename(` or `File::options(`: a new write by a rename, or a direct write of user data, passes both tests. | FAIL-2 | fixed (91283898; fix review accepted) |
| A3R-4 | low | `src/atomic/lock.rs:179` | The failures of these writers name no step for the user: a held lock says only "a second zendo holds its lock", and a moved profile that stays drops the reason. | FAIL-6 | fixed (91283898; fix review accepted) |
| A3R-10 | low | `src/setup/config/mod.rs:164` | Older. The start reads the config without the shared lock, so a start during a write of a second zendo runs with the defaults. | WRITE-17, FAIL-1 | fixed (6ca7b53f; fix review accepted) |
| A3R-11 | low | `src/setup/doctor/fix.rs:74` | New in 91283898. No test covers the refusal of the structure fix when the file changed after the read. | WRITE-17, CMD-15 | fixed (6ca7b53f; fix review accepted) |
| A3R-12 | low | `src/setup/config/change.rs:56` | Older. A backup `name~~` left beside a profile file or a recipe of the fonts is not named at the start or by `zendo doctor`. | WRITE-23, FAIL-7 | fixed (6ca7b53f; fix review accepted) |
| A3R-13 | low | `tests/user_data_writes.rs:41` | Older. The source check misses `File::create_new(` and a renamed import such as `use std::fs::rename as mv`. | FAIL-2 | fixed (6ca7b53f; fix review accepted) |
| A3R-14 | low | `src/setup/config/change.rs:33` | New in 91283898. The message for a folder that the user cannot write depends on the mode bits, not on the access of the user. | FAIL-6 | fixed (6ca7b53f; fix review accepted) |
| A3R-15 | low | `src/setup/config/change.rs:56` | New in 91283898. `left_backups` checks the backup before it tries the lock, so a write that ends between the two steps is reported as a left backup. | WRITE-23, FAIL-6 | fixed (6ca7b53f; fix review accepted) |
| A3R-20 | low | `src/setup/config/mod.rs:171`, `src/setup/config/layers.rs:193` | New in 6ca7b53f. Each read of the config at the start waits one second for a held lock, and the start reads the config about seven times, so a held lock delays the start by seconds. | FAIL-1 | fixed (be56e79c; fix review accepted) |
| A3R-21 | low | `src/setup/config/layers.rs:193`, `src/setup/config/mod.rs:111` | New in 6ca7b53f. No test covers the locked read of `layers::load` and of `keymap_file`: a mutant that puts `fs::read` back in each passes the whole suite. | WRITE-17, FAIL-1 | fixed (be56e79c; fix review accepted) |
| A3R-22 | low | `tests/user_data_writes.rs:81` | Older. The source check misses a nested import (`use std::{fs::write as w, io}`), an alias of the module (`use std::fs as f`) and an alias of a type (`use std::fs::File as F`, `OpenOptions as O`). | FAIL-2 | fixed (be56e79c; fix review accepted) |
| A3R-23 | low | `src/setup/config/mod.rs:160`, `src/setup/config/layers.rs:193` | Older. When a second zendo holds the lock of the config longer than one second and its backup is there, the start runs with the defaults and shows no message. | FAIL-1, FAIL-6 | fixed (be56e79c; fix review accepted) |
| A3R-30 | low | `tests/user_data_writes.rs:92` | Older. The source check still misses a glob import (`use std::fs::*; write(…)`) and a type alias (`type F = std::fs::File; F::create(…)`). | FAIL-2 | fixed |
| A3R-31 | low | `src/setup/config/keys_write.rs:22`, `src/setup/config/layers.rs:142` | Older; the shorter wait of be56e79c makes it more likely. A key change chooses its file from a read of the config that a held lock stopped, so it uses the defaults: the config gets `keymap = "~/.zendo/keymap.toml"` in place of the keymap file that the user named. | WRITE-17, FAIL-1 | fixed |
| A3R-32 | low | `src/main.rs:56`, `src/main.rs:65` | Older, seen with the message of be56e79c. With the config held at the start, zendo asks the trust question for a folder that the config trusts, before the line that names the held config. A yes then waits 1 s for the lock and counts for this run only. | FAIL-1, FAIL-6 | fixed |
| A3R-40 | low | `src/setup/config/layers.rs` (`file_for_in`) | New in 10d6a39c. With the profile file held and unread, every change goes to the profile. When the second zendo frees the lock within the wait of the update, a setting that the profile does not set lands in the profile, not in the config. | PROFILE-23, WRITE-17 | fixed (5d78a372; fix review accepted) |
| A3R-41 | low | `tests/user_data_writes.rs` (`writes`, `bound`) | Older, and the alias part new in 10d6a39c. The source check still misses a type alias of an imported name (`use std::fs::File; type F = File;`), a write function used as a value, a turbofish, a space before `(` in a macro, and `<std::fs::File>::create(`. | FAIL-2 | fixed (5d78a372; fix review accepted) |
| A3R-42 | low | `src/setup/config/trust.rs` (`run_env`), `src/main.rs` (`parse`) | Older. With no terminal, a command stops with "is not trusted" and the step to add a record to the config, and does not name the held config, which holds that record. | FAIL-1, FAIL-6, TRUST-2 | fixed (5d78a372; fix review accepted) |
| A3R-50 | low | `src/setup/config/layers_tests.rs` (`a_change_is_refused_while_the_profile_file_is_held_unread`) | New in 5d78a372. The test frees the lock 300 ms after it starts, and the first read of the held profile in `file_for_in` ends after 282 ms: a margin of about 18 ms, not the 300 ms of the comment. On a slow machine the read gets the whole text, the config is chosen, and the test fails on the fixed code. | AGENTS.md "Tests" | fixed (d67bdb3c; fix review accepted) |
| A3R-51 | low | `src/setup/config/settings_read.rs` (`refuse_held`) | New in 5d78a372. No test holds the new read in `refuse_held`: with `refuse_unread` alone, all 326 tests of `setup::` pass. Without that read, a config that was held at the start refuses each change of the run after the lock frees. | WRITE-17, FAIL-1; AGENTS.md "Tests" | fixed (d67bdb3c; fix review accepted) |
| A3R-52 | low | `src/runtime/perform.rs` (`Cmd::SetConfig`), `src/setup/config/layers.rs` (`file_for_in`) | New in 5d78a372 (the rest of A3R-40). When the second zendo frees the profile between the read of `file_for_in` and the read of `refuse_held`, the change goes to the profile, which was chosen without its text, also for a setting that the profile does not set. | PROFILE-23, WRITE-17 | fixed (d67bdb3c; fix review accepted) |
| A3R-53 | low | `tests/user_data_writes.rs` (`writes`, `Code`) | Older. The check still misses a write in a macro body through a name of its own (`use std::fs as f;` then `f::write(` in a `macro_rules!`), a name reached through a module path (`m::G::create(` for `pub use std::fs::File as G`), and an open for write by `rustix::fs::open` or `libc::open`; `rustix` with the feature `fs` and `libc` are dependencies. | FAIL-2 | fixed (d67bdb3c; fix review accepted) |
| A3R-60 | low | `src/runtime/perform.rs` (`Cmd::SetConfig`), `src/setup/config/layers.rs` (`file_for`) | New in d67bdb3c. `Cmd::SetConfig` chooses the file with `file_for`, which reads under `atomic::user_locks()`, and updates it under `context.locks`. The mark of A3R-52 and the flags of the reads are kept by the folder of the locks, so the update finds them only where the two folders are one, as in the program. In the driver of the tests the choice reads the profile under `~/.zendo/locks` of the machine. | PROFILE-23, WRITE-17; AGENTS.md "Tests" | fixed (67f6dde7; fix review accepted) |
| A3R-61 | low | `tests/user_data_writes.rs` (`WRITES`, `RENAME_WRITES`, `writes`) | Older. The check still misses an open for a write by a glob import (`use rustix::fs::*;` or `use libc::*;` with `open(…)`), by `rustix::fs::openat2`, `libc::creat`, `libc::open64`, and by an alias of `rustix::fs::open` called in a macro body; and a rename by `rustix::fs::renameat` or `libc::rename`. | FAIL-2 | fixed (67f6dde7; fix review accepted) |
| A3R-70 | low | `tests/user_data_writes.rs` (`RENAME_WRITES`, `writes`) | New in 67f6dde7. The check misses `rustix::fs::renameat_with(…)`, the rename of `rustix` with flags (`renameat2` of Linux), while it counts `libc::renameat2(`. It also misses a call through a glob import of the crate `rustix`: `use rustix::*;` with `fs::open(…)` or `fs::renameat(…)`. A glob of `libc` or `rustix::fs` counts as a write by itself, also when the file calls no write (`use libc::*;` with `kill` only). | FAIL-2 | fixed (662c4ef5; fix review accepted) |
| A3R-71 | low | `tests/user_data_writes.rs` (`the_check_sees_each_system_call_that_writes`, `Code::spelled`, `writes`) | New in 67f6dde7. Two new arms catch the alias of `rustix::fs::open` called in a macro: the arm `_ => ends(path)` of `imported` and the `(` arm of `spelled`. With either one taken out, all 8 tests pass; only with both out does the test fail. No form of the test needs the `(` arm. A chain of aliases in a macro is caught in one order of the `use` items and missed in the other. | FAIL-2; AGENTS.md "Tests" | fixed (7a3ec183; fix review accepted) |
| A3R-72 | low | `src/runtime/perform.rs` (`keys_now`, `Cmd::LoadTips`) | New in 67f6dde7 (the rest of A3R-60). `Cmd::WriteKeys` writes under `context.locks` and then reads the result with `layers::load` and `UserConfig::keymap`, which read under `atomic::user_locks()`. `Cmd::LoadTips` reads under `atomic::user_locks()` too. In the driver of the tests these reads lock the files of the test in `~/.zendo/locks` of the machine, and they do not see a lock that a test holds in its own folder. | WRITE-17; AGENTS.md "Tests" | fixed (7a3ec183; fix review accepted) |
| A3R-80 | medium | `tests/user_data_writes.rs` (`OWN`, `unlisted`, `RENAME_WRITES`) | New in 7a3ec183. The seven files that name `libc` or `rustix` with no write join `OWN`, and a file of `OWN` is exempt from each check of a write. `std::fs::write`, `rustix::fs::open` with `TRUNC` and `rustix::fs::renameat` in `src/setup/config/change.rs`, the writer of the settings, pass all tests; on 7a3ec183^ each was caught. | FAIL-2 | fixed (662c4ef5; fix review accepted) |
| A3R-81 | low | `src/runtime/perform_tests.rs` (`the_reads_of_the_settings_take_the_locks_of_the_runtime`) | New in 7a3ec183. The read of the config and the profile in `keys_now` has no test: `layers::load` in place of `load_in` passes. | WRITE-17; AGENTS.md "Tests" | fixed (662c4ef5; fix review accepted) |
| A3R-82 | low | `src/runtime/driver.rs:61`, `src/core/app/new.rs:59` | Older, the rest of A3R-72. The driver of the tests reads the config with `layers::load` and the keymap with `UserConfig::keymap`, under `atomic::user_locks()`, while its `Context` locks in `<root>/.zendo/locks`. | WRITE-17; AGENTS.md "Tests" | fixed (662c4ef5; fix review accepted) |
| A3R-83 | low | `tests/user_data_writes.rs` (`writes`, `SYSTEM_CRATES`) | New in 7a3ec183. Two open edges of the closed rule: a crate of system calls renamed in `Cargo.toml` (`sys = { package = "rustix" }`) has no name of `SYSTEM_CRATES` in the code; a write of another crate imported under a name of its own (`use tokio::fs::write as w;`) and called only in a macro is missed again. | FAIL-2 | fixed (662c4ef5; fix review accepted) |
| A3R-75 | low | `src/setup/config/settings_read.rs` (`refuse_held`), `src/setup/config/mod_tests.rs` (`two_saves_of_the_config_at_one_time_keep_both`) | Found by a full check after 7a3ec183: the test failed once under load with "a second zendo holds its lock … could not read it". `update` read the config again in `refuse_held` with the short wait of a read (about 0.3 s) and refused the save when the other save held the lock longer, although `atomic::update` waits up to 1 s for the lock and edits the whole text that it reads under it. | WRITE-17, CMD-19; AGENTS.md "Tests" | fixed (662c4ef5; fix review accepted) |
| A3R-90 | low | `tests/user_data_writes.rs` (`system_crates`) | New in 662c4ef5. The renamed crates are read only from `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]`, not from the tables `[target.'cfg(…)'.dependencies]`, where `Cargo.toml` already has `libc`. A rename there is not counted. | FAIL-2 | fixed (594c02cd; fix review accepted) |
| A3R-91 | low | `tests/user_data_writes.rs` (`system_misuse`, `a_file_of_system_calls_is_still_checked_for_writes`) | New in 662c4ef5. The guard `!item.ends_with('*')` can go with no test failing: the glob of the test is outside the items of its entry anyway. | FAIL-2; AGENTS.md "Tests" | fixed (594c02cd; fix review accepted) |
| A3R-92 | low | `src/core/app/new.rs:62` (`init`), `src/core/app/new.rs:52` (`Machine::locks`) | New in 662c4ef5. An empty `locks` stands for `atomic::user_locks()`. In the program `locks` is always empty, so the start reads the keymap through this hidden branch, and the folder of the program is named in two places. | WRITE-17 | fixed (594c02cd; fix review accepted) |
| A3R-100 | low | `src/core/app/new.rs:50` (`Machine::locks`), `src/runtime/mod.rs:44` (`machine`) | New in 594c02cd. The doc of `locks` says that a test gives a folder of its own, but `Machine::default()` and `runtime::machine()` give an empty path, and nine calls of `init` in the tests give it. `keymap_in` takes an empty folder as lock files in the current folder: the keymap is read with no lock. No doc names this value. | WRITE-17 | fixed (850dfa0d; fix review accepted) |
| A3R-110 | low | `src/runtime/mod.rs:45` (doc of `machine`) | New in 0ea60a98. The doc says that a test has no folder of locks, "so its start reads the keymap with no lock". Each caller of `runtime::machine()` (`Driver::new`, `tests/common/mod.rs`, `tests/board.rs`, `tests/fonts_tip.rs`, `main.rs`) starts through `Driver::on_machine` or sets `locks`: `on_machine` replaces `locks` with `<root>/.zendo/locks` of the context before `init`. No start from `runtime::machine()` reads the keymap with no lock. | WRITE-17 | fixed (850dfa0d; fix review accepted) |
| A3R-120 | low | `src/runtime/mod.rs:45` (doc of `machine`) | New in 850dfa0d (older in part). The doc lists what the program adds to `runtime::machine()`: the fonts, the message board and the folder of the locks. `main.rs:282` also sets `measured`. A reader of the doc concludes that the program measures no action, or that `measured` stays at its default. | TELEM-12, RESP-1 | fixed (e7201282; fix review accepted) |

### A3R-1: the edit of the config is computed from a read outside the lock

`UserConfig::update` reads the file with `load_from`, and `save_changes` reads it again with
`read_file`. Both reads take no lock. Then `atomic::in_place` takes the lock, reads the file again
only for the backup, and writes the text that was computed from the first read. The same pattern
is in `trust_save::save` (`trust_save.rs:37`, `:48`), `keys_write::edit_file`, `layers::save_into`,
`move_profiles`, `recipe::write_line` and `recipe::remember`.

With the rename of the parent commit, a reader saw the old file or the new file. With the write in
place, a reader can see the file truncated or half written (ADR 0029, option B).

Probe 1 (unit test, removed after the run): the config is
`# mine\nwidth = 80\nagent = "my agent"\nsound = true\n`. The probe takes the lock, writes the
backup, and leaves `# mine\n` in the file: the state of a second zendo halfway through
`Locked::write`. A thread runs `UserConfig::update(locks, path, |u| u.music = Some(false))`. The
probe then completes the write of the second zendo (`sound = false`), removes the backup and drops
the lock. Result: `update` returns `Ok(())`, and the config is `music = false\n# mine\n`. The
settings `width`, `agent` and `sound` are lost.

Probe 2: the same without a partial file. The probe holds the lock, the thread reads
`sound = true` and waits for the lock, and the probe writes `sound = false` through
`Locked::write`. Result: `# mine\nsound = true\nmusic = false\n`. The change of the second zendo is
lost.

Suggested fix: add `atomic::update(locks, path, edit)`. It takes the lock, reads with
`Locked::read`, which also refuses a waiting backup, runs `edit` on those bytes, and writes with
`Locked::write`. Use it in each writer of this commit, so that the text that is written is computed
from the bytes that were read under the lock. Read the config at the start with `atomic::read`. Add
a test with probe 1 that fails now.

### A3R-2: a backup of the config from a stopped write is not reconciled

Before this commit, a stop during a save left the config whole. Now a stop between the truncation
and the end of the write leaves a partial `config.toml` and the whole text in `config.toml~~`
(FAIL-7). Nothing looks for this backup. The start looks for backups only among the documents
(`core/docs.rs`, `runtime/perform_backup.rs`). `UserConfig::read_from` reads the partial file.

Probe (CLI, own `HOME`): `~/.zendo/config.toml` is `# mine\nwid`, and `config.toml~~` holds
`width = 80`, `music = false` and `sound = false`. `zendo doctor` reports `✓ music on at the
start`, and `! config … line 2: key with no value … Fix these lines by hand`. It says nothing
about the backup. After a fix by hand, each save still fails, because the backup waits
(WRITE-26). The message of that failure says "open config.toml in zendo to choose the version
that stays", which zendo does not offer for the config.

Suggested fix: when zendo reads the config, the keymap, a profile file or the recipes of the
fonts, it shall look for their backup `name~~` (`atomic::backup_waits`). If it finds one, it shall
show a failure that names the two files and the step, for example "compare them and delete
config.toml~~" (FAIL-6). `zendo doctor` shall report the backup as a failure in its line `config`.
Whether the start offers the choice of WRITE-29 for the config is a question for the user. Add a
test with the probe state.

### A3R-3: the source check misses a rename and a direct write

`user_data_is_written_in_place` looks only for `atomic::write(`, `atomic::write_with(` and
`atomic::replace(`. `user_data_goes_through_the_atomic_write` looks only for `fs::write(`,
`File::create(` and `OpenOptions::new(`. Two hand mutants of `trust_save.rs:68` passed both
tests:

- `{ let tmp = path.with_extension("tmp"); crate::atomic::in_place(locks, &tmp, &text).and_then(|()| std::fs::rename(&tmp, path)) }`:
  a write by a rename, which replaces the config.
- `std::fs::File::options().write(true).create(true).truncate(true).open(path)?.write_all(text.as_bytes())`:
  a write with no backup and no lock.

The other mutant, `atomic::write` back in all seven writers, was caught: all ten new tests failed.

Suggested fix: add `fs::rename(` to `RENAME_WRITES`, and `File::options(` and `fs::copy(` to
`WRITES`. Add an entry to `RENAMES` for each file that renames for a reason, for example the file
move of `runtime/perform_files.rs` and the own files of `runtime/perform.rs`, `setup/logs.rs` and
`setup/fonts/install.rs`.

### A3R-4: the failures name no step

A held lock gives `cannot write …/CLAUDE.md: a second zendo holds its lock` in `zendo init`,
`zendo doctor --fix`, `zendo setup`, a save of a setting and a font. The message names no step.
`move_profiles` (`move_old.rs:201`) drops the error of the config write: the start prints
`[profiles.work] stays in …/config.toml: cannot write …/config.toml`, without the reason. A config
folder that is read-only, with a writable config, gives
`cannot write …/config.toml: Permission denied`: the failed step is the backup in the folder, not
the file.

Suggested fix: end the lock message with the step, for example "wait for it to save, then run the
command again". Keep the error in the reason of `move_profiles`. In `Locked::write`, name the
backup when its creation fails.

### A3R-10: the start reads the config without the shared lock

Older. `UserConfig::read_from` uses `fs::read`, not `atomic::read` (S71-26). Probe: a second
zendo is halfway through a write in place (`meet_halfway`, partial text `# mine\nwid`) of a config
with `width = 80`, `agent = "codex"` and `music = false`. `read_from` returns `width None`,
`agent None`, `music None` and one problem. `atomic::read` in the same state waits and returns the
whole new text.

No write of the defaults over the config was found. Each writer now reads under the lock
(`update`, `save_changes`, `save_into`, trust records), and `save_changes` and `save_into` write
only the settings that differ between `before` and `after`. The effect is a run with the wrong
agent and settings, and a trust question again.

Suggested fix: read the config, the profile file and the keymap at the start with `atomic::read`.

### A3R-11: the refusal of the structure fix has no test

New in 91283898. A hand mutant removed the compare in both `apply` (`project.rs`) and the quick
fix (`fix.rs:74`), so that each writes its text without a check. The whole suite ran: 2852 passed,
1 failed, and the only failure was the test of `apply`. The mutant of `fix.rs` survives.

Suggested fix: add a test that changes `project-structure.toml` between the read and the fix
(`meet_halfway`), and checks that the file keeps the change and that the message has the step.

### A3R-12: a left backup of a profile file is not named

Older. `left_backups` looks only at the config and the keymap. Probe (CLI, own `HOME`):
`profiles/work.toml` is `# work\nmus` and `profiles/work.toml~~` holds the whole text.
`zendo doctor --profile work` prints `! profile … line 2: key with no value` and `✓ config`, with
no word about the backup. A recipe file of the fonts has the same gap. A save of these files names
the backup, because `failure` maps the refusal to `left_backup`.

Suggested fix: add the profile file of the run and the recipe files to `left_backups`.

### A3R-13: the source check misses two more forms

Older. Five hand mutants in `trust_save.rs`, each checked with the built test binary:
`std::fs::rename(`, `File::options()` and `std::fs::copy(` were caught. `File::create_new(path)`
with `write_all`, and `use std::fs::rename as mv; mv(a, b)`, passed both tests.

Suggested fix: add `File::create_new(` to `WRITES`, and catch `use std::fs::rename` and
`use std::fs::{… write …}` imports.

### A3R-14: the message of a folder that the user cannot write uses the mode bits

New in 91283898. `failure` names the backup and the folder only when
`Permissions::readonly()` is true, that is when no write bit is set. Probe: the config folder has
mode `0o575` (no write for the owner, write for the group and others) and the config can be
written. The save fails with the plain message `cannot write …/config.toml: Permission denied
(os error 13)`. The same happens for a folder of another owner with mode `0o755`.

Suggested fix: name the backup in `Locked::write` when its creation fails, as A3R-4 suggested,
in place of a guess from the mode bits.

### A3R-15: `left_backups` checks the backup before the lock

New in 91283898. `left_backup(&f).filter(|_| idle(&f))` first sees the backup and then tries the
lock. A write that removes its backup and drops its lock between the two steps is reported as a
left backup, and `zendo doctor` fails its line `config` with a step for a file that is gone.
Probe: the lock is held and the backup is there; a thread removes the backup and drops the lock
after 20 ms. With a timing-only mutant (a sleep of 50 ms before the lock try), `left_backups`
reports 1 backup while the backup is gone. Without the mutant, a loop of 3000 updates against
160,093 checks gave no false report, so the window is small.

Suggested fix: take `try_lock` first, and check the backup while the lock is held.

### A3R-20: a held lock delays the start by one second for each read

New in 6ca7b53f. `UserConfig::read_from`, `layers::text_of` and `keymap_file` now read with
`atomic::read`, which tries the shared lock 50 times with a pause of 20 ms. Probe (CLI, own
`HOME`): an outside `flock -x` holds the lock of `config.toml`. `zendo keymap` takes 3.94 s, and
0.01 s with no lock. It reads the config four times: `move_profiles`, `left_backups`, and
`UserConfig::load` twice. The start of the screen reads it about seven times (also the trust
check, `main.rs:233`, `main.rs:239`), so it waits about seven seconds, where 91283898 waited one
second in `move_profiles`. The start does come up: after the tries, a file with no backup is read
without the lock.

Suggested fix: read the config, its profile file and the keymap once at the start, under one
`hold` of each lock, and pass the text on; or try the lock once at the start, not 50 times.

### A3R-21: the locked reads of the layers and the keymap have no test

New in 6ca7b53f. The new test calls only `UserConfig::read_in`. The screen reads its config with
`layers::load` (`main.rs:233`, `runtime/driver.rs:61`), and the keymap with `keymap_file`. Two
mutants put `std::fs::read` back in `layers::text_of` and in `keymap_file`. With both, no test
failed for them: of the 1897 unit tests, only the 3 tests of the other mutants of the same run
failed, and the 973 integration tests passed. A probe with `meet_halfway` and `HOME` set on the test process
gave `width 80, agent codex` through `layers::load`, and `width None, agent None` on the mutant.

Suggested fix: let `layers::load` and `keymap_file` take the lock folder, as `read_in` does, and
add a test with `meet_halfway` for each.

### A3R-22: the source check misses three more import forms

Older. Hand mutants in `trust_save.rs`, each checked with the built `user_data_writes` binary:
`File::create_new(`, `use std::fs::{rename as mv}` and `use std::fs::write as w` were caught.
These passed all three tests: `use std::{fs::write as w, io as _}; w(a, b"x")`,
`use std::fs as f; f::write(a, b"x")`, `use std::fs::File as F; F::create(a)` and
`use std::fs::OpenOptions as O; O::new().write(true).open(a)`. No file of `src` uses these forms
today.

Suggested fix: also find `fs::` items in `use std::{…}` lists, the name of `use std::fs as x` with
`x::write(`, `x::copy(`, `x::rename(`, and the aliases of `File` and `OpenOptions`.

### A3R-23: a long hold of the config gives the defaults with no message

Older. A second zendo stops during a write in place and keeps its lock, for example after
Ctrl-Z. Its backup `config.toml~~` stays. At the start, `atomic::read` refuses the file after one
second (S71-23). `UserConfig::load` drops the problem, and `text_of` gives an empty text, so the
run has the defaults: another agent and other settings, with no message (CLI probe: no line on
`stderr`). `left_backups` rightly does not name the backup, because the lock is held. 91283898 read
the partial text, with the same silence.

Suggested fix: when the start cannot read the config, show one line that names the file, the
second zendo, and the step, for example "close the other zendo, then start again" (FAIL-1, FAIL-6).

### A3R-30: the source check misses a glob import and a type alias

Older. Hand mutants appended to `src/setup/config/settings_read.rs`, each checked with the built
`user_data_writes` binary and restored: `use std::fs::*; fn _p(a: &Path) { let _ = write(a,
b"x"); }` and `type F = std::fs::File; fn _p(a: &Path) { let _ = F::create(a); }` pass all four
tests. `bound` skips `UseTree::Glob`, and a `type` item is not a `use`. No file of `src` uses these
forms today.

Suggested fix: count `use std::fs::*` as an import of each name of `WRITE_IMPORTS` and
`RENAME_IMPORTS`, and read `type X = std::fs::File` and `type X = std::fs::OpenOptions` as names
of the types, as `bound` does for a `use`.

### A3R-31: a key change chooses its file from the defaults of a held config

Older; the shorter wait of be56e79c makes it more likely. `write_keys` reads the config and the
profile file with `UserConfig::load_from` to choose the file of the keys, before it takes the lock
of the write. When a second zendo holds the lock of the config with its backup, and this run read
no whole text of the config before, `load_from` gives the defaults. `write_keys` then sees no
`keymap` line. It writes the keys into a new `keymap.toml` beside the config, and sets `keymap` in
the config with `UserConfig::update`, which waits up to 1 s for the lock.

Probe (a temporary test, run with its own `HOME`, removed): the config holds
`keymap = "<home>/mine.toml"`; a second zendo holds its lock, with the backup and a partial text,
and after 600 ms writes the whole text, removes the backup and frees the lock. `write_keys` returns
`~/.zendo/keymap.toml`. The config then holds `keymap = "~/.zendo/keymap.toml"`, and `mine.toml`
gets no key. The setting of the user is lost. `layers::file_for` (`runtime/perform.rs:83`) chooses
the file of a setting in the same way from the text of the profile file: with the profile file
held, a setting that the profile sets goes to the config, where it has no effect.

Suggested fix: choose the file from the text that the write reads under its lock, or refuse the
change with the message of the held file when the read gave no whole text. Add the probe as a
test.

### A3R-32: a held config asks the trust question before it names the file

Older, seen with the message of be56e79c. The trust records are in the config. With the config
held and its backup there, `parse` reads the defaults, so `run_env` (`main.rs:56`) asks the trust
question for a folder that the config trusts. The line that names the held config comes after the
question (`main.rs:65`). CLI probe (own `HOME`, an outside `flock` on the lock of the config, a
backup and a partial config, a terminal): the question comes at 0.29 s. A yes waits until 1.27 s
for the lock of the save, then prints "cannot write …: the answer counts for this run only", and
only then "cannot read …: … runs with the defaults". The screen comes at 2.23 s, against 0.99 s
with no lock. With a no, the run does not read the `.envrc` of a trusted folder.

Suggested fix: print the messages of the held files before the trust question. With the config
held, do not save the answer, or do not ask and say that the trust of the folder is not known in
this run.

### A3R-40: a held profile file gets a setting that it does not set

Location: `src/setup/config/layers.rs` (`file_for_in`). New in 10d6a39c.

Severity: low (it needs a profile file that a second zendo holds with its backup, and a lock that
it frees within about 1 s.)

Requirement: PROFILE-23, WRITE-17.

Problem: `file_for_in` chooses the profile file for every key while the profile is held and
unread. `UserConfig::update` then waits for the lock. When the second zendo frees it in time, the
update reads the whole text and adds the setting to the profile, also when the profile does not set
it. Probe (a temporary test, removed): the config holds `sound = true` and the profile `work` holds
`music = false`; a second zendo holds the profile with its backup and a partial text, and after
300 ms writes the whole text, removes the backup and frees the lock. `file_for_in(…, "sound")`
gives the profile, and the update returns `Ok(())`: the profile then holds `sound = false`, and the
config keeps `sound = true`. By PROFILE-23 the change goes to the config.

Suggested fix: refuse the change with the message of `refuse_unread` (`file_for_in` gives a
`Result`, and `Cmd::SetConfig` reports the failure), or choose the file again from the text that
the update reads under the lock of the profile. Add the probe as a test.

### A3R-41: the source check misses more forms of a write

Location: `tests/user_data_writes.rs` (`writes`, `bound`). Older; the alias part is new in
10d6a39c.

Severity: low (no file of `src` uses these forms today.)

Requirement: FAIL-2.

Problem: probe with `writes` and `WRITES` (a temporary test, removed). Caught: `use
std::fs::{self as f}; f::write(…)` and `use std::fs::*;` inside a function. Missed:
`use std::fs::File; type F = File; F::create(a)`; `use std::fs; type F = fs::File; F::create(a)`;
`let w = std::fs::write; w(a, …)`; `std::fs::write::<_, _>(a, b)`; `std::fs::write ($p, …)` in the
body of a `macro_rules!`, which rustfmt does not format; `<std::fs::File>::create(a)`.

Suggested fix: resolve the first segment of the path of a type alias through the names of
`bound`. Find the writes with `syn`: each path of an expression or a type, resolved through
`bound`, that names `std::fs::{write, copy, rename}`, `File::{create, create_new, options}` or
`OpenOptions::new`, and the tokens of each macro with no spaces, in place of text matches.

### A3R-42: with no terminal, the trust error does not name the held config

Location: `src/setup/config/trust.rs` (`run_env`), `src/main.rs` (`parse`). Older.

Severity: low (it needs a command without a terminal that does not check the machine, while a
second zendo holds the config.)

Requirement: FAIL-1, FAIL-6, TRUST-2.

Problem: without a terminal, `run_env` returns the error of `how_to_trust` for a command that does
not check the machine. `parse` stops there, before `untold_notices`, so the held config is not
named. CLI probe (own `HOME`, an outside `flock` on the lock of the config, a backup and a partial
config whose whole text trusts the folder): `zendo notes consolidate </dev/null` says "Error:
…/proj is not trusted: zendo does not read the .envrc and starts no agent there. To trust a
folder, … add a record with the folder and your user name to trusted_dirs of …/config.toml". The
config holds that record.

Suggested fix: when the config is held and unread, add the line of `tell_held` to the error of
`how_to_trust`, also to the refusal of a command that checks the machine, or say that the trust of
the folder is not known in this run.

### A3R-50: the test of A3R-40 frees the lock at the end of the first read

Location: `src/setup/config/layers_tests.rs`
(`a_change_is_refused_while_the_profile_file_is_held_unread`). New in 5d78a372.

Severity: low (a test that can fail on a loaded machine; the code is not wrong.)

Requirement: AGENTS.md "Tests".

Problem: the comment says that the second zendo frees the lock "within the wait of a lock". But
the profile is read for the first time in this run inside `file_for_in`, and that read tries the
lock 15 times with a pause of 20 ms. A probe (a temporary test, removed) with the same files
measured 281.9 ms for `file_for_in`. The thread of the test frees the lock at 300 ms. When the main
thread is about 18 ms later, the last try of the read gets the lock and the whole text, the config
is chosen, `update` returns `Ok(())`, and the first assertion fails on the fixed code. The test
passed in each run of this review, also with all tests of `setup::config` on one CPU.

Suggested fix: free the lock at 600 ms, inside the 1 s of tries of the write and well after the
first read; or read the profile once before (`UserConfig::read_in`), so that `file_for_in` tries
the lock only once.

### A3R-51: no test holds the new read of `refuse_held`

Location: `src/setup/config/settings_read.rs` (`refuse_held`). New in 5d78a372.

Severity: low.

Requirement: WRITE-17, FAIL-1; AGENTS.md "Tests".

Problem: a hand mutant that drops `let _ = read_settings(locks, path);` from `refuse_held` passes
all 326 tests of `setup::`. The read matters: `Cmd::SetConfig` with no profile reads no file
before `update`, so the flag of the config is the one of the start. Probe (a temporary test,
removed): the config is held and unread at the start, then the second zendo ends its write and
frees the lock; `update` of the config returns `Ok(())` and writes `sound = false`. With the
mutant, each change of the run is refused until zendo starts again.

Suggested fix: add the probe as a test: a config held and unread at its read, then freed; a change
of it works.

### A3R-52: a profile freed between the choice and the update still gets the change

Location: `src/runtime/perform.rs` (`Cmd::SetConfig`), `src/setup/config/layers.rs`
(`file_for_in`). New in 5d78a372: the part of A3R-40 that the fix does not reach.

Severity: low (the second zendo must free the lock in the short time between two reads in one
command.)

Requirement: PROFILE-23, WRITE-17.

Problem: `file_for_in` chooses the profile when its read finds it held and unread. `update` then
reads it again in `refuse_held`; when the lock is free by then, `refuse_unread` passes, and the
change goes to the profile that was chosen without its text. Probe (a temporary test, removed):
the config holds `sound = true` and the held profile `music = false`; `file_for_in(…, "sound")`
gives the profile; the second zendo writes the whole text and frees the lock; `update` returns
`Ok(())`, and the profile holds `music = false` and `sound = false`. By PROFILE-23 the change
goes to the config.

Suggested fix: refuse the change when the choice of the file was made without the text of the
profile, as the first fix of A3R-40 suggested: `file_for_in` gives a `Result`, and
`Cmd::SetConfig` reports its error. Or choose the file again from the text that the update reads
under the lock of the profile.

### A3R-53: the source check misses a write through a macro alias, a module path or a system call

Location: `tests/user_data_writes.rs` (`writes`, `Code`). Older; the six forms of A3R-41 are now
caught.

Severity: low (no file of `src` uses these forms today.)

Requirement: FAIL-2.

Problem: probe with `writes` and `WRITES` or `RENAME_WRITES` (a temporary test, removed). Missed:
`use std::fs as f;` with `f::write($p, …)` in the body of a `macro_rules!`, also `F::create` for
an alias `F` of `File` and `f::rename` there; `mod m { pub use std::fs::File as G; }` with
`m::G::create(a)`; `use self::inner::F;` for `pub type F = std::fs::File;` in `inner`;
`rustix::fs::open(a, OFlags::WRONLY | OFlags::CREATE, …)` and `libc::open(…, O_WRONLY)`. Caught:
a function of `std::fs` passed as an argument or kept in a `const`, `<File>::create` after an
import, `<std::fs::File as Clone>::create`, and `tokio::fs::write`. No new false hit: the false
hits of a type `File` of its own, a module `fs` of its own and a comment come from the text match,
which is older; the whole `src` passes with the lists `OWN` and `RENAMES` unchanged.

Suggested fix: replace the names that `bound` knows in the tokens of each macro before the
match; resolve each segment of a path, not only the first, through `bound`; add `rustix::fs::open(`,
`rustix::fs::openat(` and `libc::open(` to `WRITES`, so that a file that opens a file this way is
in `OWN` with its reason.

### A3R-60: the choice and the update of a setting read under two folders of locks

Location: `src/runtime/perform.rs` (`Cmd::SetConfig`), `src/setup/config/layers.rs`
(`file_for`). New in d67bdb3c: the fix of A3R-52 makes the two reads depend on each other.

Severity: low (in the program `context.locks` is `atomic::user_locks()`, set in
`runtime/terminal_start.rs`; the defect shows only with another context.)

Requirement: PROFILE-23, WRITE-17; AGENTS.md "Tests".

Problem: `Cmd::SetConfig` calls `file_for`, which reads the profile under
`atomic::user_locks()`, and then `UserConfig::update(&context.locks, …)`. `chosen` keeps the mark
of a blind choice under the first folder, and `refuse_held` looks for it under the second. With
`Context::new` (the driver of the tests: `<root>/.zendo/locks`), a profile chosen without its text
is not refused, and the choice takes the lock of the profile in `~/.zendo/locks` of the machine,
outside the folder of the test. No test runs `Cmd::SetConfig` with a profile today.

Suggested fix: call `file_for_in(&context.locks, …)` in `Cmd::SetConfig`, and add a test of
`perform` with a profile that a second zendo holds.

### A3R-61: the source check still misses some opens and renames by system calls

Location: `tests/user_data_writes.rs` (`WRITES`, `RENAME_WRITES`, `writes`). Older; the forms of
A3R-53 are caught.

Severity: low (no file of `src` uses these forms today.)

Requirement: FAIL-2.

Problem: probe with `writes` (a temporary test, removed). Missed with `WRITES`:
`use rustix::fs::*;` and `use libc::*;` with `open(a, …WRONLY…)`, since `imported` knows only the
glob of `std::fs`; `rustix::fs::openat2(…)`; `libc::creat(…)`; `libc::open64(…)`;
`use rustix::fs::open as o;` with `o(…)` in the body of a `macro_rules!`, since `spelled` spells
only a name before `::`. Missed with `RENAME_WRITES`: `rustix::fs::renameat(…)` and
`libc::rename(…)`. `rustix::fs::rename(` is caught only by the text `fs::rename(`.

Suggested fix: add `rustix::fs::openat2(`, `libc::creat(`, `libc::open64(`, `libc::openat64(` to
`WRITES` and `rustix::fs::renameat(`, `libc::rename(`, `libc::renameat(` to `RENAME_WRITES`; let a
glob import of `rustix::fs` or `libc` count as an import of `open`; spell a bound name in a macro
also where a `(` follows it.

### A3R-70: the source check misses the rename with flags of `rustix` and a glob of the crate

Location: `tests/user_data_writes.rs` (`RENAME_WRITES`, `writes`). New in 67f6dde7.

Severity: low (no file of `src` uses these forms today.)

Requirement: FAIL-2.

Problem: probe with `writes` (a temporary test, removed). `rustix` 1.1.6 has no `renameat2`; its
rename with flags (`RENAME_NOREPLACE`, `RENAME_EXCHANGE`) is `rustix::fs::renameat_with`. With
`RENAME_WRITES`, `rustix::fs::renameat_with(CWD, a, CWD, b, RenameFlags::NOREPLACE)` is not
caught, while `libc::renameat2(…)` is. `module` counts a glob only one segment above a target, so
`use rustix::*;` with `fs::open(…)` (with `WRITES`) or `fs::renameat(…)` (with `RENAME_WRITES`) is
not caught. In the other direction, `use libc::*;` with only `kill(1, SIGTERM)`, and
`use rustix::fs::*;` with only `stat(a)`, count as writes: such a file must go into `OWN` with no
write in it.

Suggested fix: add `rustix::fs::renameat_with(` to `RENAME_WRITES`. Resolve each path of the code
also under the prefix of each glob import (`fs::open` under `use rustix::*` is
`rustix::fs::open`), so that a call through a glob counts at any depth, and the glob alone does
not.

### A3R-71: no test holds either of the two arms that catch an alias called in a macro

Location: `tests/user_data_writes.rs` (`the_check_sees_each_system_call_that_writes`,
`Code::spelled`, `writes`). New in 67f6dde7.

Severity: low (the form of A3R-61 is caught; the test does not say by which arm.)

Requirement: FAIL-2; AGENTS.md "Tests".

Problem: hand mutants, each restored. `_ => ends(path)` in `imported` replaced by `_ => false`:
8 of 8 tests pass. The `|| *n == '('` of `spelled` taken out: 8 of 8 pass. Both: the test fails
at `use rustix::fs::open as o;` with `o(…)` in a `macro_rules!`. The import of `o` alone already
counts through `ends`, so the `(` arm adds a hit only for a chain of aliases. `spelled` spells
the names in the order of the `use` items, once: `use rfs::open as o; use rustix::fs as rfs;`
with `o(…)` in a macro is caught, and `use rustix::fs as rfs; use rfs::open as o;`, the usual
order, is missed. `libc::renameat2(` is in `RENAME_WRITES` and has no form in the test.

Suggested fix: add a form that only `ends` catches (an import with no call, such as
`use rustix::fs::open;`), and either drop the `(` arm or spell the names again until no name
changes and add the chain in the usual order as a form. Add a form of `libc::renameat2(`.

### A3R-72: the reads after a change of the keys use the locks of the machine

Location: `src/runtime/perform.rs` (`keys_now`, `Cmd::LoadTips`). New in 67f6dde7: the rest of
A3R-60, in the same function.

Severity: low (in the program `context.locks` is `atomic::user_locks()`; the defect shows only
with another context, and no test runs `Cmd::WriteKeys` or `Cmd::LoadTips` through `perform` with
files today.)

Requirement: WRITE-17; AGENTS.md "Tests".

Problem: after `write_keys(&context.locks, …)`, `keys_now` calls `layers::load`, which reads the
config and the profile under `atomic::user_locks()`, and `UserConfig::keymap`, which reads the
keymap file through `keymap_file` under the same folder. `Cmd::LoadTips` calls `layers::load`.
With `Context::new` (the driver of the tests), these reads take the locks of the files of the
test in `~/.zendo/locks` of the machine, outside the folder of the test, and a lock that a test
holds in its own folder of locks does not stop them: they can read a file halfway through a write
that the test stands for.

Suggested fix: read with `layers::load_in(&context.locks, …)` and `keymap_file_in(&context.locks)`
in `keys_now` and in `Cmd::LoadTips`.

### A3R-80: a file that names a crate of system calls is exempt from each check of a write

Location: `tests/user_data_writes.rs` (`OWN`, `unlisted`, `RENAME_WRITES`). New in 7a3ec183.

Severity: medium (no file writes user data this way today; the check no longer guards the writer
of the settings.)

Requirement: FAIL-2.

Problem: `OWN` was the list of the files that write a file of zendo itself. 7a3ec183 adds seven
files that write no file and only name `libc` or `rustix`, among them
`src/setup/config/change.rs`, the writer of the config, the profiles, the keymap and the recipes.
`unlisted` leaves out each file of `OWN`, so these files are no longer checked for a write of
`std::fs` either. The system renames left `RENAME_WRITES`, so `user_data_is_written_in_place`
does not see them in any file. Probe on 7a3ec183 with the built test binary, restored:
`let _ = std::fs::write(path, b"x");` in `change_in_folder` passes
`user_data_goes_through_the_atomic_write`; `rustix::fs::renameat(…)` and
`rustix::fs::open(a, OFlags::WRONLY | OFlags::TRUNC, …)` in `change.rs` pass all 9 tests. On
7a3ec183^ each of these is caught. The module comment still says that a file of `OWN` "writes a
file of zendo itself".

Suggested fix: keep `OWN` for the files that write a file of zendo itself. Put the files that
name a crate of system calls for no write into a list of their own (`SYSTEM`, with the reason). A
file that names such a crate is in `OWN` or in `SYSTEM`; a file of `SYSTEM` is still checked for
the writes of `std::fs`, and a file that names such a crate counts in `user_data_is_written_in_place`
unless it is in `RENAMES` or `SYSTEM`. Add a test: a file of `SYSTEM` with `fs::write(` fails the
check.

### A3R-81: no test holds the read of the config after a change of the keys

Location: `src/runtime/perform_tests.rs` (`the_reads_of_the_settings_take_the_locks_of_the_runtime`).
New in 7a3ec183.

Severity: low.

Requirement: WRITE-17; AGENTS.md "Tests".

Problem: hand mutant, restored: `config::layers::load(config, profile)` in place of
`load_in(locks, config, profile)` in `keys_now`. The test passes: it holds only the keymap file
halfway, and the config that `keys_now` reads is whole.

Suggested fix: in the same test, also hold the config halfway (or the profile) while `keys_now`
reads, with a text that changes the result, such as a second `keymap` path, and assert on it.

### A3R-82: the driver of the tests reads the config and the keymap under the locks of the machine

Location: `src/runtime/driver.rs:61` (`Driver::on_machine`), `src/core/app/new.rs:59` (`init`).
Older: the rest of A3R-72, outside `perform.rs`.

Severity: low (in the program the context locks in `atomic::user_locks()` too.)

Requirement: WRITE-17; AGENTS.md "Tests".

Problem: `on_machine` reads the config and the profile with `layers::load`, and `init` reads the
keymap file with `UserConfig::keymap`; both lock in `atomic::user_locks()`, `~/.zendo/locks` of
the machine. The `Context` of the driver locks in `<root>/.zendo/locks`. A test that runs the
driver takes locks outside its folder, and a lock that it holds in its own folder does not stop
these reads.

Suggested fix: make the `Context` first and read with `layers::load_in(&context.locks, …)`; give
`init` the keymap read with `keymap_in(&context.locks)`, or the folder of the locks, in place of
the read in the core.

### A3R-83: two open edges of the closed rule of the crates of system calls

Location: `tests/user_data_writes.rs` (`writes`, `SYSTEM_CRATES`). New in 7a3ec183.

Severity: low (no file of `src` uses these forms, and `Cargo.toml` renames no crate.)

Requirement: FAIL-2.

Problem: the rule looks for the names `libc` and `rustix` in the tokens. A dependency renamed in
`Cargo.toml` (`sys = { package = "rustix", … }`) is named `sys` in the code and passes. A crate of
system calls that is not in the list, such as `nix`, passes too. The removal of the `ends` arm
also reopens one form: `use tokio::fs::write as w;` with `w(p, b)` only in a `macro_rules!` body
is not caught (`spelled` spells a name only before `::`, and `imported` counts only `std::fs`).
`std::os::unix` adds no open of its own: its write needs `OpenOptions`, which the check sees.

Suggested fix: add a test that reads `Cargo.toml` and fails when a dependency has `package` with a
name of `SYSTEM_CRATES`, or when a dependency is `nix` and not in `SYSTEM_CRATES`. Count an import
of a write of `WRITES` from any crate (`tokio::fs::write`) as a write, as `imported` does for
`std::fs`, with a form in the test.

### A3R-75: a save refuses a lock that it could wait for

Location: `src/setup/config/settings_read.rs` (`refuse_held`), `src/setup/config/mod_tests.rs`
(`two_saves_of_the_config_at_one_time_keep_both`). Found by a full check after 7a3ec183.

Severity: low (a refused save under load; the user can try again.)

Requirement: WRITE-17, CMD-19; AGENTS.md "Tests".

Problem: the test failed once under load with "a second zendo holds its lock … could not read
it". `UserConfig::update` first read the file again in `refuse_held`, with the short wait of a
read (15 tries of 20 ms), and refused the change when the last read of the run had no whole text.
The second save of the test held the lock for 250 ms; under load it held it longer than the wait
of the read. `atomic::update` waits up to 1 s for the lock and edits the text that it reads under
the lock, so the refusal was not needed.

Suggested fix: refuse only a file that was chosen without its text (A3R-40, A3R-52); let any other
save wait for the lock in `atomic::update`. Order the test by signals, not by a pause.

### A3R-90: a crate of system calls renamed in a table of a target is not counted

Location: `tests/user_data_writes.rs` (`system_crates`). New in 662c4ef5.

Severity: low (`Cargo.toml` renames no crate today.)

Requirement: FAIL-2.

Problem: `system_crates` reads the tables `dependencies`, `dev-dependencies` and
`build-dependencies` at the top of the manifest only. `Cargo.toml` already puts `libc` in
`[target.'cfg(target_os = "macos")'.dependencies]`. Probe (a temporary test, removed):
`system_crates` of `[target.'cfg(unix)'.dependencies]` with `sys = { package = "libc", … }` gives
`["libc", "rustix", "nix"]`, with no `sys`. A file that calls `sys::open(…)` then passes
`system_calls_name_only_their_items`.

Suggested fix: also read the three tables of each entry of `target`. Add the form to
`each_form_of_a_system_call_is_an_item`.

### A3R-91: no test holds the guard against a glob in `system_misuse`

Location: `tests/user_data_writes.rs` (`system_misuse`,
`a_file_of_system_calls_is_still_checked_for_writes`). New in 662c4ef5.

Severity: low.

Requirement: FAIL-2; AGENTS.md "Tests".

Problem: hand mutant, restored: `!item.ends_with('*') &&` taken out of `ok`. All 11 tests pass.
The test checks `use libc::*;` in `src/procs/mod.rs`, whose entry holds only items of `rustix`, so
the glob fails without the guard too. The guard decides only a glob under an item of the entry,
such as `use rustix::fs::OFlags::*;` in `src/runtime/tty.rs`: without the guard it passes as a
path in `rustix::fs::OFlags`.

Suggested fix: check the glob under an item of the entry:
`system_misuse("src/runtime/tty.rs", "use rustix::fs::OFlags::*;", …)` gives
`["rustix::fs::OFlags::*"]`. Or remove the guard and the claim that no entry closes a glob.

### A3R-92: an empty folder of locks stands for the folder of the user

Location: `src/core/app/new.rs:62` (`init`), `src/core/app/new.rs:52` (`Machine::locks`). New in
662c4ef5.

Severity: low (the folder is the same today; no behavior changes.)

Requirement: WRITE-17.

Problem: `init` reads the keymap with `user.keymap()`, under `atomic::user_locks()`, when
`machine.locks` is empty, and with `keymap_in(&machine.locks)` otherwise. `runtime::machine()`
does not set `locks`, so in the program (`main.rs:243`) it is always empty, and the start of the
program reads the keymap through this hidden branch. The folder of the program is then named in
two places: here, and in `runtime/terminal_start.rs:77` for the `Context`. Only the driver of the
tests sets `locks`. A caller that forgets it gets the folder of the machine with no sign, which is
the defect of A3R-72 and A3R-82.

Suggested fix: set `locks: atomic::user_locks()` in `runtime::machine()`, and read with
`keymap_in(&machine.locks)` only. The tests of the core that use `Machine::default()` name no
keymap file and take no lock; a test that names one sets the folder of its own test.

### A3R-100: the doc of `Machine::locks` does not name the empty folder

Location: `src/core/app/new.rs:50` (`Machine::locks`), `src/runtime/mod.rs:44` (`machine`). New
in 594c02cd.

Severity: low (only tests give the empty path, and they name no keymap file.)

Requirement: WRITE-17.

Problem: the new doc of `locks` says "the program gives `atomic::user_locks`, a test the folder of
its own". `Machine::default()` and `runtime::machine()` give an empty path. Nine calls of `init`
in the tests give `Machine::default()` (`src/core/app/new_tests.rs`, `tests/core_messages.rs`,
`tests/wakes.rs`, `tests/interactivity.rs`, `tests/view.rs`, `tests/user_config.rs`). With an
empty folder, `atomic::read_within` opens the lock file `<hash>.lock` relative to the current
folder; it is not there, so the keymap is read with no lock. The read creates no file, so no test
breaks today. But the meaning of the empty value is in no doc, and a test that names a keymap
file with `Machine::default()` reads it with no lock and no sign. The doc of `runtime::machine()`
also still says that the program adds only the fonts and the message board.

Suggested fix: state in the doc of `locks`: "empty (`Machine::default()`): the keymap file is read
with no lock; only for a test that names no keymap file". State in the doc of `runtime::machine()`
that the program also adds the folder of the locks.

### A3R-110: the doc of `runtime::machine` names a read with no lock that does not happen

Location: `src/runtime/mod.rs:45` (doc of `machine`). New in 0ea60a98.

Severity: low (a doc only; the code reads under a lock).

Requirement: WRITE-17.

Problem: the new doc says "a test has none, so its start reads the keymap with no lock". Each
start from `runtime::machine()` goes through `Driver::on_machine` (`Driver::new`,
`tests/common/mod.rs:77`, `tests/board.rs:29`, `tests/fonts_tip.rs:33`), which sets
`Machine { locks: context.locks.clone(), ..machine }` before `init` (`src/runtime/driver.rs:65`);
`context.locks` is `<root>/.zendo/locks` (`src/runtime/perform.rs:32`). `main.rs` sets `locks` to
`atomic::user_locks()`. Only the calls of `init` with `Machine::default()` read with no lock, and
the doc of `Machine::locks` already says so. A reader of `machine` concludes that the driver
tests read the keymap with no lock.

Suggested fix: state in the doc of `runtime::machine()`: "a test has none; `Driver::on_machine`
adds the folder of the locks of its context".

### A3R-120: the doc of `runtime::machine` leaves out `measured`

Location: `src/runtime/mod.rs:45` (doc of `machine`). New in 850dfa0d; the list was short of
`measured` before, and the fix of A3R-110 wrote it again.

Severity: low (a doc only).

Requirement: TELEM-12, RESP-1.

Problem: the doc says that the program adds the fonts, the message board and the folder of the
locks of the user. `main.rs:282` builds `Machine { fonts, board, measured, locks, .. }`: it also
sets `measured` from `stats` of the config of the user. `tests/common/mod.rs:77` sets it too.

Suggested fix: name `measured` in the list, such as "the fonts, the message board, whether the
actions are measured and the folder of the locks of the user (`main`)".

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A3R-1 | 91283898: `atomic::update` reads, edits and writes under one lock; the config, its layers, the trust records, the keymap, the move of profiles and the font recipes use it; doctor `apply` refuses a changed file | a critic with a new context that did not write the fix | accepted | A mutant that reads the file before the lock in `update` fails 10 tests: the 8 halfway tests of the writers and the 2 tests of two saves at one time. The `apply` test fails on a mutant without the compare. A probe of 50 rounds of two parallel `UserConfig::update` calls kept both changes in 50 of 50, and failed on the first mutant. |
| A3R-2 | 91283898: `left_backup` and `left_backups` name a left `config.toml~~` or `keymap.toml~~` at the start and in doctor's line `config` | a critic with a new context that did not write the fix | accepted | CLI probe: a left `config.toml~~` is named at the start and as `✗ config`, and doctor fails. With the lock held by an outside `flock`, the backup is not reported. A save names the backup and the step. Profile files and recipes: A3R-12. |
| A3R-3 | 91283898: `fs::rename(` in `RENAME_WRITES`; `File::options(` and `fs::copy(` in `WRITES`; entries in `RENAMES` | a critic with a new context that did not write the fix | accepted | Mutants with `std::fs::rename(`, `File::options()` and `std::fs::copy(` each fail one test. Two more forms pass: A3R-13. |
| A3R-4 | 91283898: `failure` names the file and a step for a held lock, a left backup and a folder without write; `move_profiles` keeps the reason | a critic with a new context that did not write the fix | accepted | CLI probe with the lock of the config held: the start waits about 1 s (2.0 s for the whole `zendo doctor`), prints `[profiles.work] stays in …: cannot write …: a second zendo holds its lock and writes it now: wait until it saves, or close it, then try again`, and does not hang. The config does not change. Mode-bit gap: A3R-14. |
| A3R-10 | 6ca7b53f: `UserConfig::read_from` reads through `read_in` with `atomic::read`; `layers::text_of` and `keymap_file` read with `atomic::read` | a critic with a new context that did not write the fix | accepted | `the_start_reads_the_whole_config_during_a_write` fails on a mutant with `fs::read` in `read_in` (one problem, `key with no value`). A probe through `layers::load` and `keymap_file` during `meet_halfway` gets the whole new text. A held lock does not hang the start: `zendo keymap` comes up after 3.94 s. The delay: A3R-20; the missing tests of the layers and the keymap: A3R-21; the silent defaults of a long hold: A3R-23. |
| A3R-11 | 6ca7b53f: the quick fix of doctor moves into `write_quick_fix`, with a test of the refusal and a test of the write | a critic with a new context that did not write the fix | accepted | A mutant without the compare in `write_quick_fix` fails `the_quick_fix_refuses_a_structure_file_that_changed_after_the_read` only; the file keeps the text of the second zendo on the real code. |
| A3R-12 | 6ca7b53f: `left_backups` also checks the profile files, also one with only a backup, `terminal-fonts.toml` and the files of the recipes | a critic with a new context that did not write the fix | accepted | CLI probe (`zendo keymap`, own `HOME`): the backups of `profiles/work.toml`, of `profiles/gone.toml` with no file, of `terminal-fonts.toml` and of `~/.config/kitty/kitty.conf` are named. With their locks held by an outside `flock`, only `gone.toml~~` (no lock held) is named. A mutant with the old list of files fails the new test. |
| A3R-13 | 6ca7b53f: `File::create_new(` in `WRITES`; imports of `write`, `copy` and `rename` from `std::fs`, also renamed | a critic with a new context that did not write the fix | accepted | Mutants in `trust_save.rs`: `File::create_new(`, `use std::fs::{rename as mv}` and `use std::fs::write as w` each fail one test. `the_check_sees_each_form_of_a_write` fails on the old constants. Other forms pass: A3R-22. |
| A3R-14 | 6ca7b53f: `failure` asks the system for the write access of the folder (`accessat`, `EACCESS`), and also maps `ReadOnlyFilesystem` | a critic with a new context that did not write the fix | accepted | `a_folder_that_the_user_cannot_write_is_named_whatever_its_mode` fails on a mutant with the old mode-bit check (0o575: plain `Permission denied`). Probe with a read-only bind mount (`unshare -rm`): the message names the backup and the folder, and the config keeps `a = 1`. With the lock folder also read-only, the message names the lock folder. |
| A3R-15 | 6ca7b53f: `left_of` tries the lock first and looks at the backup while it holds the lock | a critic with a new context that did not write the fix | accepted | A mutant that looks at the backup, runs the hook, then tries the lock fails `a_write_that_ends_during_the_check_is_not_a_left_backup`. A mutant without the check of the held lock passes the new test, but fails the older `the_backup_of_a_running_write_is_not_left`. |
| A3R-20 | - | - | - | New in the fix review of 6ca7b53f. |
| A3R-21 | - | - | - | New in the fix review of 6ca7b53f. |
| A3R-22 | - | - | - | New in the fix review of 6ca7b53f. |
| A3R-23 | - | - | - | New in the fix review of 6ca7b53f. |
| A3R-20 | be56e79c: `read_settings` tries the shared lock 15 times (about 0.3 s) at the first read of a file in a run, and once after a read that found it held; `move_profiles` takes no lock when the config has no table | a critic with a new context that did not write the fix | accepted | CLI probe, own `HOME`, an outside `flock` on the lock of the config: `zendo keymap` takes 0.29 s (0.01 s with no lock, 3.94 s at 6ca7b53f). The screen comes at 1.25 s, against 0.99 s with no lock; with the config and the keymap held, at 1.56 s: each held file adds about 0.3 s once. `a_held_lock_delays_the_reads_of_a_file_once_and_briefly` fails on a mutant with 15 tries for each read (1.70 s). |
| A3R-21 | be56e79c: `layers::load_in` and `keymap_file_in` read through `read_settings`, with the tests `the_layers_wait_for_a_write_halfway` and `the_keymap_waits_for_a_write_halfway` | a critic with a new context that did not write the fix | accepted | A mutant with `std::fs::read` in `layers::text_in` fails the test of the layers, and a mutant with `std::fs::read` in `keymap_file_in` fails the test of the keymap. |
| A3R-22 | be56e79c: `bound` reads the `use` trees of each file with `syn`, also nested, renamed and inside functions; `writes` follows a name of its own for `std::fs`, `File` and `OpenOptions` | a critic with a new context that did not write the fix | accepted | Hand mutants in `settings_read.rs`, each checked with the built binary and restored: `use std::{fs::write as w, io as _}`, `use std::fs as f; f::write(`, `use std::fs::File as F; F::create(`, `use std::fs::OpenOptions as O; O::new().write(true)`, `use std::{fs::rename as mv}` and `use std::fs::{File as F}; F::options()` each fail one test. All 805 files of `src` parse with `syn`, and the four tests pass on the tree: no false hit. A mutant that drops the names of `bound` fails both tests of the forms. A glob import and a type alias still pass: A3R-30. |
| A3R-23 | be56e79c: a read that a held lock stops gives the last whole text of the run, else the error; `held_notices` names the file, the second zendo and the step, on stderr at the start and in red in the status | a critic with a new context that did not write the fix | accepted | CLI probe with a backup and a partial config under an outside `flock`: stderr and the status of the screen say "cannot read …/config.toml: a second zendo holds its lock and writes it now, so this zendo runs with the defaults: close the other zendo, then start again". A held keymap is named in the status. The config keeps the text of the second zendo. `a_long_hold_runs_with_the_last_whole_text_and_says_so` fails on a mutant with no last text and on a mutant with no message. A probe test: after the lock is freed, the next read takes the lock and reads the whole new text in under 1 ms. New: a key change on the defaults replaces the `keymap` line (A3R-31); the trust question comes before the message (A3R-32). |
| A3R-30 | - | - | - | New in the fix review of be56e79c. |
| A3R-31 | - | - | - | New in the fix review of be56e79c. |
| A3R-32 | - | - | - | New in the fix review of be56e79c. |
| A3R-30 | 10d6a39c: `bound` binds `*` to the prefix of a glob `use`, and the name of a `type` item to its path; `writes` counts a glob of `std::fs` as an import of each name; test `the_check_sees_a_glob_import_and_a_type_alias` | a critic with a new context that did not write the fix | accepted | The test fails on a hand mutant with the arm of the glob back to `{}` (at the glob line) and on a hand mutant with no `visit_item_type` (at the alias line). A glob `use` inside a function and `use std::fs::{self as f}` are caught. The four other tests pass on the tree: no false hit. More forms are still missed: A3R-41. |
| A3R-31 | 10d6a39c: `write_keys` reads the config and the profile with `read_in` in the lock folder of its write and refuses with `refuse_unread`; `file_for_in` sends a change to a held, unread profile file; tests `a_key_change_is_refused_while_the_config_is_held_unread` and `a_change_does_not_choose_the_config_for_a_held_profile_file` | a critic with a new context that did not write the fix | accepted | Each test fails on its hand mutant: no `refuse_unread` in `write_keys` (a new `keymap.toml` is made), and no `refuse_unread` in `file_for_in` (the config is chosen). When the held file becomes free between the read and the write, `write_keys` still refuses, as the flag is of the read, and the user tries again; no text is lost. The same case in `file_for_in` puts a setting in the wrong file: A3R-40. |
| A3R-32 | 10d6a39c: `settle` prints the line of `tell_held` before the question and refuses the save of a held, unread config with no wait; `untold_notices` leaves out the lines said; tests `a_held_config_keeps_the_answer_for_this_run_with_no_wait` and `the_held_config_is_named_before_the_trust_question` | a critic with a new context that did not write the fix | accepted | Hand mutants, each restored: no line of `tell_held` (the order assertion fails), `said` never set (the assertion "named once" fails), no `refuse_unread` in `settle` (the save waits about 1 s and the time assertion fails). CLI probes with an own `HOME`, an outside `flock`, a backup and a partial config, in a terminal (`script`): `zendo doctor` and `zendo notes consolidate` name the held config once, before the question; with a yes, `notes consolidate` says "cannot write …: … the answer counts for this run only" and ends in 0.53 s; the config keeps its text. `settle` is the only caller of `trust_save::save`, so no other path saves the answer. With no terminal: A3R-42. |
| A3R-40 | - | - | - | New in the fix review of 10d6a39c. |
| A3R-41 | - | - | - | New in the fix review of 10d6a39c. |
| A3R-42 | - | - | - | New in the fix review of 10d6a39c. |
| A3R-40 | 5d78a372: `UserConfig::update` calls `refuse_held`, which reads the file again with one try of a held lock and refuses with `refuse_unread`; test `a_change_is_refused_while_the_profile_file_is_held_unread` | a critic with a new context that did not write the fix | accepted | The test fails on a hand mutant with `update` back to `no_file(path)?` (at the refusal assertion: the change lands in the profile when the lock frees). Probes (a temporary test, removed): the refusal comes in 0.15 ms and says "cannot write …/profiles/work.toml: a second zendo holds its lock and writes it now, and this zendo could not read it: wait until it saves, or close it, then try again"; the profile keeps its text, and no file is written. With the profile and the config both held, the change is refused with the name of the profile, and with no profile with the name of the config. A config held at the start and freed later takes the change. New: the test frees the lock about 18 ms after the first read ends (A3R-50); the new read has no test (A3R-51); a lock freed between the choice and the update still sends the change to the profile (A3R-52). |
| A3R-41 | 5d78a372: `Code` reads each file with `syn`: the names of `use` items and type aliases, the path of each expression with its qualified type, and the tokens of each macro with no spaces; `writes` resolves the first name of each path; test `the_check_sees_the_writes_through_the_code` | a critic with a new context that did not write the fix | accepted | The test fails on three hand mutants, each restored: no match in the tokens of a macro, a qualified type that keeps only its own path, and paths that are not resolved through `bound`. It also holds the false hit of `std::fs::read` kept in a variable. The whole `src` passes `user_data_goes_through_the_atomic_write` and `user_data_is_written_in_place` with `OWN` and `RENAMES` unchanged: no new exception and no new false hit. Probes of more forms: a function of `std::fs` as an argument or in a `const`, `<File>::create` after an import, a qualified type with a trait, and `tokio::fs::write` are caught. Still missed: an alias inside a macro body, a name reached through a module path, and `rustix::fs::open` or `libc::open` (A3R-53, older). |
| A3R-42 | 5d78a372: `run_env` puts the line of `held_line` before the text of `how_to_trust`, in the error with no terminal and in the refusal of a command that checks the machine; test `with_no_terminal_the_error_names_the_held_config` | a critic with a new context that did not write the fix | accepted | The test fails on a hand mutant with `held_first` back to the bare text (at the error) and on a mutant without it in the arm of `cmd.checks` only (at the refusal). Probe (a temporary test, removed): both texts start with "cannot read …/config.toml: a second zendo holds its lock and writes it now, so this zendo runs with the defaults: close the other zendo, then start again", and the next line says that the folder is not trusted and how to trust it. `held_line` marks the line as said, so `untold_notices` is then empty and the start does not say it a second time. The words "this zendo runs with the defaults" are older and fit a run that goes on better than an error that stops; the step "close the other zendo, then start again" is right for both. |
| A3R-50 | - | - | - | New in the fix review of 5d78a372. |
| A3R-51 | - | - | - | New in the fix review of 5d78a372. |
| A3R-52 | - | - | - | New in the fix review of 5d78a372. |
| A3R-53 | - | - | - | New in the fix review of 5d78a372. |
| A3R-50 | d67bdb3c: test `a_change_is_refused_while_the_profile_file_is_held_unread` frees the profile on a signal that the main thread sends after `file_for_in` | a critic with a new context that did not write the fix | accepted | The lock stays held for the whole first read (15 tries), so the choice is always made without the text. After the signal, `refuse_held` reads either while the lock is held ("…and this zendo could not read it…") or after the second zendo freed it (the refusal of A3R-52); both contain "a second zendo holds its lock", so the test has no time in it. With `update` back to `no_file(path)?`, the test fails: the change waits for the lock and lands in the profile. |
| A3R-51 | d67bdb3c: test `a_config_freed_after_the_start_takes_a_change` | a critic with a new context that did not write the fix | accepted | The test fails on the hand mutant of the finding, with no `read_settings` in `refuse_held` (the update is refused). It passes on d67bdb3c. It keeps its files in a folder of its own, which it removes first, and names WRITE-17 and FAIL-1. |
| A3R-52 | d67bdb3c: `file_for_in` records with `chosen` whether the profile was chosen without its text; `refuse_held` takes that mark and refuses the change; test `a_profile_freed_after_a_blind_choice_does_not_get_the_change` | a critic with a new context that did not write the fix | accepted | The test fails on two hand mutants, each restored: the mark not checked in `refuse_held`, and no `chosen` call in `file_for_in`. The mark does not stay: `refuse_held` takes it on the first update of the file, each `Cmd::SetConfig` makes a new choice that sets it again, and the lane runs the writes of the config one at a time. Probes (temporary tests, removed): after the refusal, the next choice reads the freed profile in 0.3 ms and the change goes to the config, or to the profile when the profile sets the key; a direct `update` of the profile after the refusal works; while the profile stays held, each choice is refused with the message of the held file, and the first choice after the lock frees works. The user sees "sound off; not saved: cannot write …/profiles/work.toml: a second zendo holds its lock or held it while zendo chose the file, so zendo could not read it: try again", and the next try works. The choice and the update read under two folders of locks where the context is not of the program: A3R-60. |
| A3R-53 | d67bdb3c: `Code::spelled` spells the bound names in the tokens of a macro, `Code::resolve` replaces each part of a path, `WRITES` holds `rustix::fs::open(`, `rustix::fs::openat(`, `libc::open(` and `libc::openat(`; test `the_check_sees_the_writes_through_macros_modules_and_system_calls` | a critic with a new context that did not write the fix | accepted | The test fails on three hand mutants, each restored: no `spelled` (at the macro form), only the first part of a path resolved (at `m::G::create`), and no system calls in `WRITES` (at `rustix::fs::open`). The whole `src` passes both checks with `OWN` and `RENAMES` unchanged: no new false hit. Probes (a temporary test, removed): `use rustix as rx` with `rx::fs::open`, `use rustix::fs::{self as rfs}`, `use rustix::fs::open`, a nested macro and `tokio::fs` under a name of its own are caught. A read-only `rustix::fs::open` counts as a write, as the finding suggested; a type `G` of another module counts as the `G` that a `use` binds, because `resolve` does not know the module. Still missed: A3R-61. |
| A3R-60 | - | - | - | New in the fix review of d67bdb3c. |
| A3R-61 | - | - | - | New in the fix review of d67bdb3c. |
| A3R-60 | 67f6dde7: `Cmd::SetConfig` chooses the file with `layers::file_for_in(&context.locks, …)`, the folder of its update; `file_for` removed; test `a_setting_chooses_and_changes_its_file_under_the_locks_of_the_runtime` | a critic with a new context that did not write the fix | accepted | The test fails on a hand mutant with `atomic::user_locks()` in place of `context.locks` in `Cmd::SetConfig` (restored), at "the held profile refuses the setting": the choice reads the profile under the free folder of the machine, chooses the config, and the setting lands there. On 67f6dde7 the choice is made without the text of the held profile, `refuse_held` finds the mark in the same folder, and neither file changes. No other caller chooses a config file: `file_for_in` has one caller, and `write_keys` reads and writes under the `locks` that it gets. The test keeps its files and its locks in a folder of its own, which `folder` removes first, and names PROFILE-23 and WRITE-17. The reads of `Cmd::WriteKeys` and `Cmd::LoadTips` in the same file still use the locks of the machine: A3R-72. |
| A3R-61 | 67f6dde7: `WRITES` and `RENAME_WRITES` hold the system calls of the finding and `libc::renameat2(`; `imported` counts a glob of a module one segment above a target and any import whose path ends with a target; `spelled` spells a bound name also before `(`; test `the_check_sees_each_system_call_that_writes` | a critic with a new context that did not write the fix | accepted | Each form of the finding is caught. The test fails on three hand mutants, each restored: no glob arm (at `use rustix::fs::*;`), the constants of d67bdb3c (at `rustix::fs::openat2`), and both the `ends` arm and the `(` arm taken out (at the macro form). The whole `src` passes `user_data_goes_through_the_atomic_write` and `user_data_is_written_in_place` with `OWN` and `RENAMES` unchanged: no new false hit. Probes (a temporary test, removed): `use rustix as rx` with `rx::fs::openat2`, `use libc::{open64 as o}` in a macro, `use tokio::fs::*` with `write`, a function value `rustix::fs::open`, `libc::renameat2` and `use libc::*` with `renameat2` are caught; the read-only `x.open(1)` in a `writeln!` is not. New: `rustix::fs::renameat_with` and a glob of the crate `rustix` are missed, and a glob counts with no write (A3R-70); either arm for the macro alias can go with no test failing (A3R-71). |
| A3R-70 | - | - | - | New in the fix review of 67f6dde7. |
| A3R-71 | - | - | - | New in the fix review of 67f6dde7. |
| A3R-72 | - | - | - | New in the fix review of 67f6dde7. |
| A3R-70 | 7a3ec183: a file of `src` that names `libc` or `rustix` in its tokens may write and must be in `OWN` (`names_a_system_crate`, `may_write`); the system calls leave `WRITES` and `RENAME_WRITES`; seven files join `OWN`; tests `a_file_that_names_a_crate_of_system_calls_may_write` and `a_file_that_names_a_crate_of_system_calls_needs_its_place_in_own` | a critic with a new context that did not write the fix | rejected | Each form of the finding is caught, and a glob with no write is no longer a write. Hand mutants of `tests/user_data_writes.rs`, each restored, each killed: `names_a_system_crate` always false (3 tests fail), no walk into the groups of the tokens (2 fail), a crate counted by `text.contains`, also in a comment or a string (the new form test fails). The seven new reasons hold: each file uses the crates for signals, process groups, process lists, the poll and the writes of a pty, and an access check, and opens, makes or renames no file with them. But the fix exempts these seven files from each check of a write: `OWN` is the list of the files that may write anything. Probe on 7a3ec183 with the built test binary, restored: `std::fs::write(path, …)` in `change_in_folder` of `src/setup/config/change.rs`, the writer of the settings, passes `user_data_goes_through_the_atomic_write`; `rustix::fs::renameat(…)` and `rustix::fs::open(…, WRONLY \| TRUNC, …)` in the same file pass all 9 tests. On 7a3ec183^ the file is not in `OWN`, and `fs::write(`, `rustix::fs::renameat(` and `rustix::fs::open(` are in the lists: each is caught. The same write in `layers.rs`, a file not in `OWN`, still fails the test. A3R-80. |
| A3R-71 | 7a3ec183: the `ends` arm of `imported` and the `(` arm of `spelled` removed; the macro alias, the chain of aliases in the usual order and `libc::renameat2` are forms of `a_file_that_names_a_crate_of_system_calls_may_write` | a critic with a new context that did not write the fix | accepted | No arm is left without a test: the two arms are gone, and the forms of the finding count by the names of the crates, which the mutants above kill. `imported` now counts only an import from `std::fs`. A write function of another crate, imported under a name of its own and called only in the body of a macro, is missed again (A3R-83); no file of `src` uses `tokio::fs`. |
| A3R-72 | 7a3ec183: `keys_now` reads with `layers::load_in` and `UserConfig::keymap_in` under `context.locks`; `Cmd::LoadTips` reads with `layers::load_in`; test `the_reads_of_the_settings_take_the_locks_of_the_runtime` | a critic with a new context that did not write the fix | accepted | Hand mutants of `src/runtime/perform.rs`, each restored: `user.keymap()` in place of `keymap_in(locks)` in `keys_now` (killed, at "the whole keymap"); `layers::load` in `Cmd::LoadTips` (killed, at "the whole config"); `layers::load` in place of `load_in` in `keys_now` (survived: the test holds only the keymap halfway, A3R-81). The test keeps its files and its locks in a folder of its own, which `folder` removes first, and names WRITE-17. No other read of the settings in `perform.rs` uses `user_locks()`. In the runtime, `Driver::on_machine` reads the config with `layers::load` and `core::app::new::init` reads the keymap with `UserConfig::keymap`, both under the locks of the machine, while the context of the driver locks in the folder of the test (A3R-82). |
| A3R-80 | - | - | - | New in the fix review of 7a3ec183. |
| A3R-81 | - | - | - | New in the fix review of 7a3ec183. |
| A3R-82 | - | - | - | New in the fix review of 7a3ec183. |
| A3R-83 | - | - | - | New in the fix review of 7a3ec183. |
| A3R-75 | - | - | - | Found by a full check after 7a3ec183. |
| A3R-75 | 662c4ef5: `refuse_held` becomes `refuse_blind`, which refuses only a file chosen without its text and reads nothing; any other save waits for the lock in `atomic::update`; the test orders the two saves by a signal | a critic with a new context that did not write the fix | accepted | `--stress-count 50` of `two_saves_of_the_config_at_one_time_keep_both`: 50 of 50 passed at a load average of 35. Hand mutants, restored: the old body of `refuse_held` in `refuse_blind` (killed, at "a lock that the save meets is no refusal"); the mark of the choice not checked (killed by `a_profile_freed_after_a_blind_choice_does_not_get_the_change`). The wait has a bound: `atomic::lock` tries 50 times with 20 ms between, about 1 s, then gives "a second zendo holds its lock and writes it now: wait until it saves, or close it". Only `Cmd::SetConfig` and `Cmd::WriteKeys` call `update`; both run in `perform` on a thread of the executor, never in the start, so a second zendo that holds the lock holds neither the start nor the screen. The start reads the settings with the short wait of A3R-20, and `write_keys` and the trust question still refuse with `refuse_unread`. The test keeps one timing edge: after the signal, the other save must end within the 1 s of the lock, against microseconds of work. With no new read in `update`, the mark `unread` of a config held at the start no longer blocks later saves, which A3R-51 asked for. |
| A3R-70 | 662c4ef5: each file that names a crate of system calls names only the items of its entry of `SYSTEM_CALLS`; a glob of these crates fails; test `each_form_of_a_system_call_is_an_item` | a critic with a new context that did not write the fix | accepted | Each form of the finding fails the check: `rustix::fs::renameat_with`, `use rustix::*` with `fs::open`, `use libc::*` with `rename`. A glob with no write fails too, as an item that no entry holds. A probe (a temporary test, removed) printed the items of each of the ten files: each entry holds exactly the items that its file uses, none more. More forms caught in the probe: `rustix :: fs :: open` with spaces, `use rustix::{process::Pid, fs::open}`, `extern crate rustix as r`, a type argument `rustix::fs::Mode`. The guard against a glob has no test (A3R-91). |
| A3R-80 | 662c4ef5: `OWN` back to the 23 files of 7a3ec183^; new list `SYSTEM_CALLS` with the reason and the closed set of items; these files stay under the checks of `std::fs`; test `a_file_of_system_calls_is_still_checked_for_writes` | a critic with a new context that did not write the fix | accepted | The entries of `OWN` equal those of 7a3ec183^ (`git diff 7a3ec183^ 662c4ef5`). Probe on the real source, restored: `std::fs::write(path, …)` and `rustix::fs::renameat(…)` in `change_in_folder` of `src/setup/config/change.rs` fail `user_data_goes_through_the_atomic_write`, `system_calls_name_only_their_items` and the new test. The new test also catches the open with `TRUNC`. The ten reasons hold: signals, process groups and lists, the poll and the reads and writes of a pty, the name of a terminal, the flags of a descriptor, and an access check; none opens, makes or renames a file. `rustix::io::write` in `pty_io.rs` writes to the descriptor of the pty only. A rename in a table of a target escapes the names of the crates (A3R-90). |
| A3R-81 | 662c4ef5: `the_reads_of_the_settings_take_the_locks_of_the_runtime` also holds the config halfway while `keys_now` reads it, and checks the keymap file that the whole config names | a critic with a new context that did not write the fix | accepted | Hand mutant, restored: `layers::load(config, profile)` in place of `load_in` in `keys_now` (killed, at "the whole config"). With the fix the read gets the whole text, or, after the short wait, the last whole text of the run, which names the same file; so the fixed code passes also under load. |
| A3R-82 | 662c4ef5: `Driver::on_machine` makes the `Context` first and reads with `layers::load_in(&context.locks, …)`; `Machine` gets `locks`, which the driver sets and under which `init` reads the keymap; new `src/runtime/driver_tests.rs` | a critic with a new context that did not write the fix | accepted | Hand mutants, restored: `layers::load` in `on_machine` (killed, at "the config is held"); `user.keymap()` always in `init` (killed, at "the keymap is held"). The test makes its folder with a removal first, holds each file under the locks of the context, puts the file back, and names WRITE-17. In the program `locks` is always empty, and `init` falls back to `user.keymap()`, the same folder as the context of the program (`terminal_start.rs:77`), so the program does not change; the empty value is a hidden default (A3R-92). `src/runtime/driver.rs` has 300 lines, at the limit; `code_size` passes. |
| A3R-83 | 662c4ef5: `system_crates` adds each dependency of `Cargo.toml` whose `package` is a crate of system calls, by its new name; `imported` counts an import from any crate whose path ends with a write; tests `each_form_of_a_system_call_is_an_item` and `an_import_of_a_write_of_any_crate_counts` | a critic with a new context that did not write the fix | accepted | Hand mutants of `tests/user_data_writes.rs`, restored: no new names in `system_crates` (killed, at the list of the crates); `_ => false` in place of `_ => ends(path)` in `imported` (killed). `nix` is in `SYSTEM_CRATES`. A rename in `[target.'cfg(…)'.dependencies]` does not (A3R-90). The arm `ends` gives no new hit in `src`: `user_data_goes_through_the_atomic_write` passes with `OWN` unchanged. |
| A3R-90 | - | - | - | New in the fix review of 662c4ef5. |
| A3R-91 | - | - | - | New in the fix review of 662c4ef5. |
| A3R-92 | - | - | - | New in the fix review of 662c4ef5. |
| A3R-90 | 594c02cd: `system_crates` reads the three tables of dependencies at the top and in each entry of `target`; `each_form_of_a_system_call_is_an_item` renames `libc` as `c-sys` in `[target.'cfg(unix)'.dependencies]` and calls `c_sys::open` | a critic with a new context that did not write the fix | accepted | Hand mutant, restored: no tables of a target (killed, at the list of the crates). Probe (a temporary test, removed): a rename in `[target.'cfg(unix)'.dev-dependencies]`, `[target.'cfg(unix)'.build-dependencies]`, a dotted table `[target.'cfg(unix)'.dependencies.t-sys]` and a target triple each gives its name. A rename in `[workspace.dependencies]` with `workspace = true` is not read; `Cargo.toml` has no workspace, so no change is needed now. |
| A3R-91 | 594c02cd: `a_file_of_system_calls_is_still_checked_for_writes` checks `use rustix::fs::OFlags::*;` in `src/runtime/tty.rs` | a critic with a new context that did not write the fix | accepted | Hand mutant, restored: `!item.ends_with('*') &&` taken out of `ok` (killed, `[]` against `["rustix::fs::OFlags::*"]`). The comment names A3R-91; the test function names FAIL-2. |
| A3R-92 | 594c02cd: `init` reads only with `keymap_in(&machine.locks)`; `main.rs` builds its `Machine` in the new `machine`, with `locks: atomic::user_locks()`; test `the_program_starts_with_its_folder_of_locks` | a critic with a new context that did not write the fix | accepted | Hand mutant, restored: no `locks` in `machine` of `main.rs` (killed, `""` against `~/.zendo/locks`). The hidden branch is gone. The only callers of `init` are `open_app`, through `machine`, and `Driver::on_machine`, which sets `context.locks`; each other use of `runtime::machine()` goes to `on_machine`. So no program path reads with an empty folder. The folder is still named twice, in `machine` and in `terminal_start.rs:77`, but both call `atomic::user_locks()` with no default between. The test does not hold that `open_app` calls `machine`; that needs a terminal, so this is in proportion. The test reads only the environment and is parallel-safe. The doc of the empty value: A3R-100. |
| A3R-100 | - | - | - | New in the fix review of 594c02cd. |
| A3R-100 | 0ea60a98: the doc of `Machine::locks` names the empty folder (`Machine::default()`: the keymap is read with no lock, only in a test that writes no settings); the doc of `runtime::machine` names the folder of the locks of the program | a critic with a new context that did not write the fix | rejected | The doc of `Machine::locks` matches the code: `init` calls `keymap_in(&machine.locks)` and nothing else; with an empty folder, the lock file is a relative path that is not there, and the read goes on with no lock. The nine calls of `init` with `Machine::default()` write no settings. The doc of `runtime::machine` now names the folder of the locks of the program, as `main.rs` sets it. Rejected for a defect that the fix adds: the same doc says that a start from `runtime::machine()` reads the keymap with no lock, which no such start does (A3R-110). |
| A3R-110 | - | - | - | New in the fix review of 0ea60a98. |
| A3R-100 | 850dfa0d: no change of the code; with A3R-110 fixed, the doc of `runtime::machine` names who sets the folder of the locks | a critic with a new context that did not write the fix | accepted | The doc of `Machine::locks` names the empty folder of `Machine::default()` (accepted in the review of 0ea60a98), and the doc of `runtime::machine` names the folder of the locks of the program. The defect that rejected the fix is A3R-110, fixed in this commit. |
| A3R-110 | 850dfa0d: the doc of `runtime::machine` says that the test driver sets the folder of the locks of its context (`Driver::on_machine`), so each start reads the keymap under a lock | a critic with a new context that did not write the fix | accepted | Each caller of `runtime::machine()` checked: `Driver::new` calls `on_machine`; `tests/common/mod.rs:77`, `tests/board.rs:29` and `tests/fonts_tip.rs:33` call `App::on_machine`; `on_machine` gives `init` the machine with `locks: context.locks`, which `Context::new` sets to `<root>/.zendo/locks`; `main.rs:282` sets `atomic::user_locks()`. No other code calls `init` with `runtime::machine()`. The doc is exact on the locks. The list of what the program adds leaves out `measured`: A3R-120. |
| A3R-120 | - | - | - | New in the fix review of 850dfa0d. |
| A3R-120 | e7201282: the doc of `runtime::machine` names whether the actions are measured among the facts that the program adds | a critic with a new context that did not write the fix | accepted | `machine` of `main.rs:282` sets `fonts`, `board`, `measured` and `locks` over `runtime::machine()`, and the doc now names these four, in this order, with `main`. `runtime::machine()` itself sets only `version` and `dates`. The words match the doc of `Machine::measured` ("the actions are measured"). The doc keeps the lines on `Driver::on_machine` that the review of 850dfa0d accepted. A change of a doc only: no test can fail on it. `cargo clippy --all-targets -- -D warnings`, `traceability` and `code_size` pass at e7201282. |

## Checks run

- `cargo nextest run` of the ten new tests on a mutant that puts `atomic::write` back in the seven
  changed writers: 10 of 10 failed.
- `cargo nextest run --test user_data_writes` on the two mutants of A3R-3: 2 of 2 passed (the
  defect).
- Unit probes for A3R-1, the first start, the read-only folder and the held lock of
  `move_profiles`: run with `--no-capture`, then removed.
- CLI probes with an own `HOME`: `zendo doctor` with a waiting `config.toml~~`; `zendo init` with
  the lock of `CLAUDE.md` held by an outside `flock`.
- The worktree was restored to a clean dd510912 after each mutant and probe.
- Fix review of 6ca7b53f: `cargo nextest run` of the whole suite on one build with five mutants
  (A3R-10 `read_in`, `text_of`, `keymap_file`, A3R-11 compare, A3R-14 mode bits): 3 unit tests
  failed, one for each mutant with a test. Separate builds for the mutants of A3R-12, A3R-15 and
  the constants of `user_data_writes`.
- CLI probes of 6ca7b53f with an own `HOME` and an outside `flock`: the left backups, and the
  time of `zendo keymap` with the lock of the config held. A probe test with a read-only bind
  mount in `unshare -rm`. The worktree was restored to a clean 6ca7b53f after each mutant and
  probe.
- Fix review of be56e79c, in the worktree at be56e79c: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::`, 316 passed; `code_size`,
  `traceability`, `user_data_writes`, `doc_limits` and `external_programs`, 17 passed. Hand mutants,
  each restored: `std::fs::read` in `text_in` and in `keymap_file_in`, 15 tries for each read, no
  last text, no message, no names from `bound` (each killed). Source mutants of A3R-22 and A3R-30
  with the built `user_data_writes` binary. Probe tests for the read after a freed lock and for
  A3R-31, removed. CLI probes with an own `HOME`, an outside `flock` and a terminal: `zendo
  keymap` and the start of the screen with the config, the keymap, or both held. The worktree was
  restored to a clean be56e79c, and `cargo clean` removed the build folder.
- Fix review of 10d6a39c, in the worktree at 10d6a39c: `cargo nextest run -j 8 --lib setup::`,
  322 passed; `user_data_writes`, `code_size` and `traceability`, 11 passed. Hand mutants, each
  restored: no `refuse_unread` in `write_keys`, in `file_for_in` and in `settle`, no line of
  `tell_held`, `said` never set, the arm of the glob, no `visit_item_type` (each killed). Probe
  tests for A3R-40 and A3R-41, removed. CLI probes with an own `HOME` and an outside `flock`, with
  and without a terminal. The worktree is back at a clean 10d6a39c, and `cargo clean` removed the
  build folder.
- Fix review of 5d78a372, in the worktree at 5d78a372: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::`, 326 passed; `user_data_writes`,
  `code_size` and `traceability`, 12 passed. Hand mutants, each restored: no `refuse_held` in
  `update`, no `held_first` in each of the two arms, three mutants of `writes` (each killed); no new read in `refuse_held`
  (survived, A3R-51). Probes as temporary tests in `layers_tests.rs`, `trust_tests.rs` and
  `tests/user_data_writes.rs`, removed: the time of the first read of a held profile, the refusal
  and its message, a lock freed between the choice and the update, a config freed after the
  start, the profile and the config both held, the texts with no terminal, and more forms of a
  write. The worktree is back at a clean 5d78a372, and `cargo clean` removed the build folder.
- Fix review of d67bdb3c, in the worktree at d67bdb3c: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8 --lib setup::`, 328 passed; `user_data_writes`,
  `doc_tabs`, `code_size` and `traceability`, 41 passed. Hand mutants, each restored: no new read
  in `refuse_held`, the mark not checked, no `chosen` call, no `refuse_held` in `update`, no
  `spelled`, only the first part of a path resolved, no system calls in `WRITES` (each killed).
  Probes as temporary tests in `layers_tests.rs` and `tests/user_data_writes.rs`, removed: the
  retry after a blind refusal, to the config and to the profile, a direct update after it, a
  profile held for three tries, and more forms of a write. The worktree is back at a clean
  d67bdb3c, and `cargo clean` removed the build folder.
- Fix review of 67f6dde7, in the worktree at 67f6dde7: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8` of `setup::`, `runtime::perform`, `traceability` and
  `code_size`, 365 passed; `user_data_writes` and `doc_tabs`, 36 passed. Hand mutants, each
  restored: `atomic::user_locks()` in `Cmd::SetConfig`, no glob arm, the constants of d67bdb3c,
  the `ends` arm and the `(` arm together (each killed); the `ends` arm alone and the `(` arm
  alone (each survived, A3R-71). Probes as a temporary test in `tests/user_data_writes.rs`,
  removed: more forms of an open and a rename, and globs with no write (A3R-70). The worktree is
  back at a clean 67f6dde7, and `cargo clean` removed the build folder.
- Fix review of 7a3ec183, in the worktree at 7a3ec183: `cargo nextest run -j 8` of
  `user_data_writes`, the keymap and layers tests and the new test of `perform`, 50 passed. Hand
  mutants, each restored: three of `names_a_system_crate` (each killed), `keymap()` in `keys_now`
  and `layers::load` in `Cmd::LoadTips` (each killed), `layers::load` in `keys_now` (survived,
  A3R-81). Probes with the built `user_data_writes` binary, restored: a write of `std::fs` and a
  system rename and open in `change.rs` (passed, A3R-80), a write of `std::fs` in `layers.rs`
  (caught). The worktree is back at a clean 7a3ec183, and `cargo clean` removed the build folder.
- Fix review of 662c4ef5, in the worktree at 662c4ef5: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8` of `setup::config`, `runtime::perform`,
  `runtime::driver`, `user_data_writes`, `code_size` and `traceability`, 231 passed;
  `--stress-count 50` of `two_saves_of_the_config_at_one_time_keep_both`, 50 passed at a load
  average of 35. Hand mutants, each restored: the old body of `refuse_held`, no check of the mark
  of the choice, `layers::load` in `keys_now`, `layers::load` in `on_machine`, `user.keymap()`
  always in `init`, no new names in `system_crates`, no `ends` arm in `imported` (each killed); no
  guard against a glob in `system_misuse` (survived, A3R-91). Probes, removed: a write of `std::fs`
  and a system rename in `change.rs` (caught), the items that each file of `SYSTEM_CALLS` uses
  (each entry exact), more forms of an item, a rename in a table of a target (missed, A3R-90). The
  worktree is back at a clean 662c4ef5, and `cargo clean` removed the build folder.
- Fix review of 594c02cd, in the worktree at 594c02cd: `cargo clippy --all-targets -- -D warnings`
  with no warning; `cargo nextest run -j 8` of `user_data_writes` and the tests of the program, 15
  passed; `code_size`, `traceability`, `user_config`, `core_messages`, `core::app::new`,
  `runtime::driver` and `settings_read`, 50 passed. Hand mutants, each restored: no tables of a
  target in `system_crates`, no guard against a glob, no `locks` in `machine` of `main.rs` (each
  killed). Probe as a temporary test in `tests/user_data_writes.rs`, removed: renames in the
  tables of a target and of a workspace. The worktree is back at a clean 594c02cd, and
  `cargo clean` removed the build folder.
- Fix review of 0ea60a98, in a worktree at 0ea60a98: a read of the docs of `Machine::locks` and
  `runtime::machine` against `init`, `keymap_in`, `Driver::on_machine`, `Context::new` and each
  caller of `runtime::machine()` and of `Machine::default()`. The worktree is back at a clean
  0ea60a98, and `cargo clean` removed the build folder.
- Fix review of 850dfa0d, in a worktree at 850dfa0d: a read of the new doc of `runtime::machine`
  against `Driver::new`, `Driver::on_machine`, `Context::new`, `main.rs` and each caller of
  `runtime::machine()` in `tests/`. The worktree is back at a clean 850dfa0d, and `cargo clean`
  removed the build folder.
