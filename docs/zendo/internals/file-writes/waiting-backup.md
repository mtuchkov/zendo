---
status: "implemented"
approved: "2026-12-09"
revision: "1"
date: "2026-12-09"
parent: "file-writes.md"
prev: "write-conflicts.md"
next: "quit-waits.md"
level: "what the user sees of a backup `name~~` that waits: the explanation of the changes that a choice loses, and the message for a file of the settings, which no editor of zendo opens"
note: "The user approved WRITE-35 (the message for a backup of the config or the keymap) and WRITE-36 to WRITE-39 (the button that explains the lost changes) on 2026-12-09. Split from File writes and Write conflicts, which have no room for them; their requirements did not move. On 2026-12-15 the user approved WRITE-40: a link to no file in place of a backup goes at the next write of the file."
---

# A backup that waits

Parent: [File writes](file-writes.md). The conflict and the question of a backup are in
[Write conflicts](write-conflicts.md) (WRITE-18 to WRITE-20); the backup of a write that did not
end is in [File writes](file-writes.md) (WRITE-23).

## The explanation of the lost changes

The question of a backup shows the changes of `name~~` that the version from outside loses
(WRITE-20). A button of the question asks the light model of the agent to explain them. The
question goes off the loop, and the answer shows in the question. An answer that comes after the
choice of a version, or after a change of the versions, is old, and the question drops it.

## A backup of a file of the settings

No editor of zendo opens the config or the keymap, so a backup of them gets no question. The
start and `zendo doctor` name the file and the backup, and say what the user does: compare the
two, keep the wanted text in the file, and delete the backup. Until then, zendo does not write the
file (WRITE-26).

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| WRITE-35 | Event | When zendo starts or `zendo doctor` runs and finds the backup `name~~` of the config or the keymap from a write that did not end, the system shall name the file and the backup and tell the user to compare them, keep the wanted text in the file, and delete the backup. | User, 2026-12-09 |
| WRITE-36 | State | While the question of a backup shows changes that a choice loses, the system shall show a button that asks the light model of the agent to explain those changes. | User, 2026-12-09 |
| WRITE-37 | Event | When the user clicks the button of WRITE-36, the system shall send the lost changes and both versions to the light model off the loop and shall show its answer in the question. | User, 2026-12-09 |
| WRITE-38 | Unwanted | If the user chose a version or the versions changed before the answer of WRITE-37 comes, then the system shall drop the answer. | User, 2026-12-09 |
| WRITE-39 | Unwanted | If no light model is available, then the question shall say so and name `zendo doctor`. | User, 2026-12-09 |
| WRITE-40 | Unwanted | If `name~~` is a link to no file, then the system shall remove the link before it writes the file or its backup; it shall remove only the link, never the file itself. | User, 2026-12-15 |

Tests that verify detailed requirements: `a_save_names_a_left_backup_of_the_config_and_the_step`
and `the_backup_of_a_running_write_is_not_left` (WRITE-35), and
`a_backup_link_to_no_file_is_no_left_backup` (WRITE-35, WRITE-40), in
`crates/zendo-runtime/src/setup/config/change_tests.rs`; the tests of the button in `crates/zendo-core/src/core/app/conflict_tests.rs`
(WRITE-36 to WRITE-39); `a_save_removes_a_backup_link_to_no_file_and_no_other_backup` and
`a_save_whose_link_to_no_file_does_not_go_fails_with_its_error` in `crates/zendo-platform/src/atomic/in_place_tests.rs`,
and `a_keep_over_a_backup_link_to_no_file_keeps_the_text_of_zendo` in
`crates/zendo-platform/src/atomic/backup_tests.rs`, `a_note_whose_backup_links_to_no_file_syncs` in
`crates/zendo-runtime/src/setup/sync/mirror_tests.rs`, and `the_look_lists_no_backup_link_to_no_file` in
`crates/zendo-runtime/src/runtime/docs/disk_look_tests.rs` (WRITE-40).
