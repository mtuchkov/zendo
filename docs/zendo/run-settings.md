---
status: "draft"
revision: "1"
date: "2026-12-27"
parent: "zendo.md"
prev: "repo-consent.md"
next: "trust.md"
level: "the settings that keys change for one run, and the question at the quit whether to keep them, and where"
note: "From issue #97 and the design that the user accepted on 2026-12-27 (relayed: \"I like 97\"), with one checkbox for each setting (relayed user decision of 2026-12-27). Replaces PANES-72, which retires. The text waits for the review of the user."
---

# Settings of the run

A key that changes a setting changes it only in this zendo window, and zendo writes nothing then.
At the quit, zendo asks where to keep what the run changed. The layers of the settings are in
[Settings of a repository](repo-config.md).

## What falls under the rule

The text width and the code width, which `alt-=` and `alt--` change
([Panes and layouts](panes/panes.md), PANES-22). The config sets them with `width` (default 76)
and `code_width` (default 120). An older zendo kept the widths in `.zendo/db.json` for each
repository; zendo reads them no more. The buttons still write the config at once (CMD-19).

## The question at the quit

The snapshot `keep-settings` shows it. `p` keeps the marked settings in this project, `u` in the
profile, `n` nowhere; `esc` goes back to zendo. The checkbox below the rule ends the question for
good, until the user sets `ask_to_keep_settings` to `true` or deletes it.

**Project.** `.zendo/overrides.toml` of the main checkout of a trusted repository: a personal
file that git does not see. It applies over all other layers (REPO-1) and holds only the settings
of zendo itself. zendo never writes `zendo.toml` (REPO-13).

**Profile.** The file that REPO-3 names, which the question shows. zendo takes the line of the
setting out of `.zendo/overrides.toml`, so that the new value applies.

**Order at the quit.** This question, the wait for the writes (WRITE-7), then the question about
the running agent sessions (SESSIONS-6).

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| KEEP-1 | Ubiquitous | The system shall apply a change of the text width or of the code width by the action `global.wider` or `global.narrower` only to the run where the user makes it, write no file for it, and change no other run. | User, 2026-12-27 (relayed) |
| KEEP-2 | Event | When the user quits, `ask_to_keep_settings` is not `false`, and the text width or the code width of the run differs from its value at the start or at the last answer of the question, the system shall, before the wait of WRITE-7, show one question with a marked checkbox and a line `name: old → new` for each such setting, the answers project (only in a main checkout of a trusted repository), profile, nowhere and back to zendo, and below a rule the checkbox "do not suggest settings updates again", not marked. | User, 2026-12-27 (relayed) |
| KEEP-3 | Event | When the user answers project, the system shall write each marked setting into `.zendo/overrides.toml` of the main checkout, change no other line of the file (CMD-19), and go on with the quit. | User, 2026-12-27 (relayed) |
| KEEP-4 | Event | When the user answers profile, the system shall write each marked setting into the file that REPO-3 names without `.zendo/overrides.toml`, take only the line of the setting out of `.zendo/overrides.toml` when that file sets it, change no other line (CMD-19), and go on with the quit. | User, 2026-12-27 (relayed) |
| KEEP-5 | Event | When the user presses `esc` in the question, the system shall close the question, keep the values of the run, write nothing, and stay open. | User, 2026-12-27 (relayed) |
| KEEP-6 | Event | When the user answers project, profile or nowhere while the checkbox below the rule is marked, the system shall also write `ask_to_keep_settings = false` into `~/.zendo/config.toml`, with a comment line above it that says how to ask again, and change no other line of it. | User, 2026-12-27 (relayed) |
| KEEP-7 | State | While `ask_to_keep_settings` is `false`, the system shall ask no question at the quit, and the changes of KEEP-1 shall end with the run. | User, 2026-12-27 (relayed) |
| KEEP-8 | Unwanted | If the run ends without the quit, as at a signal or a lost terminal, then the system shall ask nothing and write no setting of KEEP-1. | User, 2026-12-27 (relayed) |
| KEEP-9 | Unwanted | If a write of KEEP-3, KEEP-4 or KEEP-6 does not complete, then the system shall keep the content of the file as it was (FAIL-2), still end, and name the setting, the file and the error after the exit. | Design |
| KEEP-10 | Ubiquitous | The system shall take the width of the code column from `code_width` of the settings, default 120, and read no width of a column from `.zendo/db.json`. | User, 2026-12-27 (relayed) |

### Acceptance tests

**`the_answer_profile_keeps_the_width_of_the_run`** (mock agent; verifies KEEP-1, KEEP-2, KEEP-4, KEEP-5)

- Given a config with `width = 60`. When the user presses `alt-=`, quits, `esc`, quits, `u`.
- Then no file changes before `u`, `esc` stays open, and then the config has `width = 64`.

**`the_answer_project_keeps_the_widths_in_the_project`** (mock agent; verifies KEEP-3, KEEP-10)

- When the user widens the text column, quits and presses `p`.
- Then `.zendo/overrides.toml` has the width, git ignores it, and the next run has it.

**`do_not_suggest_again_ends_the_question`** (mock agent; verifies KEEP-6, KEEP-7)

- When the user marks the checkbox and presses `n`, then the next run quits with no question.

**`a_way_out_asks_nothing_and_keeps_no_width`** (mock agent; verifies KEEP-8)

**`a_write_that_fails_keeps_the_file_and_names_it`** (unit test; verifies KEEP-9)

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| KEEP-11 | Event | When the user runs the action `up` or `down` of the pane `question` in the question, the system shall move the cursor over the rows of the settings and the row of the checkbox, and at `toggle` it shall mark or unmark the row under the cursor. | User, 2026-12-27 (relayed) |
| KEEP-12 | Event | When the user answers nowhere, the system shall write no setting of KEEP-1 and go on with the quit. | User, 2026-12-27 (relayed) |
| KEEP-13 | Ubiquitous | The system shall take the answers of the question from the actions `permanent` (project), `profile` and `no` (nowhere) of the pane `question`, show the key of each (KEYMAP-5), and name with profile the file of KEEP-4 for each setting of the question. | Design |
| KEEP-14 | State | While `ask_to_keep_settings` is `false`, the system shall show in `zendo doctor` that the settings on exit are not asked. | User, 2026-12-27 (relayed) |
| KEEP-15 | Event | When the user changes in zendo a setting that `.zendo/overrides.toml` sets, the system shall write it into that file, the last overrides file of REPO-3, and change no other line. | Design |

Tests that verify detailed requirements: the unit tests of
`crates/zendo-core/src/core/machine/run_settings_tests.rs` (KEEP-11, KEEP-12, KEEP-13),
`doctor_names_the_settings_that_the_quit_does_not_ask_for` (KEEP-14),
`a_button_writes_the_file_of_the_project_that_sets_the_setting` (KEEP-15).
