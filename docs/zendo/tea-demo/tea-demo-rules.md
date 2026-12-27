---
status: "draft"
revision: "1"
date: "2026-11-29"
parent: "tea-demo.md"
level: "for each rule of the internals that the demo keeps (TEA-2): the test that checks it"
note: "Draft from the decision of the user of 2026-11-28 that TEA-2 is a list of rules, each with a test. Not reviewed by the user."
---

# The rules of the demo and their tests

Parent: [The tea demo](tea-demo.md). TEA-2 says that the demo keeps the rules of
[Internals](../internals/internals.md) for each part that it has. This document names, for each
such rule, the test that fails when the demo breaks it. A rule with no row here has no check.

The source checks are in `crates/zendo-checks/tests/governance/tea_demo_source.rs`; the other tests are beside the code, in
`crates/zendo-tea-demo/src`.

| Rule | Requirements | Tests |
| ---- | ------------ | ----- |
| The core does no IO and names only a closed list of outer paths. | CORE-1 | `the_demo_core_does_no_io` |
| The core, with its tests, names no runtime. | CORE-8 | `the_core_does_not_name_the_runtime`, `test_code_is_only_for_tests` |
| Each part of the core is a known component or a shared type. | COMP-1 | `each_part_of_the_core_is_on_its_list` |
| A component names no parent and no sibling. | COMP-2 | `a_component_names_no_neighbor`, `the_shared_types_name_no_component` |
| Only `update` changes a component. | COMP-11, MSG-5 | `a_component_changes_only_in_update` |
| The runtime does not know the address of a result. | COMP-6 | `only_the_loop_gives_a_result_its_address` |
| The core holds no key, and each hint comes from the keymap. | KEYMAP-5, KEYMAP-11 | `the_core_holds_no_key`, `the_line_shows_the_keys_that_it_gets` |
| A ticket field keeps the latest answer, and an event edits it in place. | TICKET-1, TICKET-2, TICKET-12 | `latest_keeps_only_the_newest`, `an_edit_changes_the_value_and_no_request` |
| A source follows its subscription and does not block the loop. | SUB-2, SUB-10 | `the_source_follows_the_subscription`, `a_slow_watch_does_not_stop_the_screen` |
| A failure of a source is a message. | MSG-7 | `a_watch_that_does_not_start_shows_its_failure_once` |
| Slow IO does not stop the screen. | ASYNC-1 | `a_slow_disk_does_not_stop_the_screen` |
| The background of a modal overlay covers the screen and takes the clicks. | MOUSE-5, VIEW-12 | `the_veil_covers_the_screen_and_takes_the_clicks` |
| The backup has the permissions of the file. | WRITE-5 | `the_backup_has_the_permissions_of_the_file` |
| The exit waits for each waiting write. | WRITE-7 | `the_exit_waits_for_the_write_of_a_choice`, `the_exit_tries_a_failed_write_again` |
| A backup that waits stops each write, and a choice touches only its own versions. | WRITE-26, WRITE-29, WRITE-30 | `a_write_leaves_a_backup_that_waits_for_a_choice`, `take_disk_takes_only_the_file_that_the_user_saw` |
| A backup beside no valid version gives a failure and no write. | WRITE-27, WRITE-28 | `no_valid_version_beside_a_backup_leaves_both_files`, `a_blocked_store_looks_at_both_files_again` |
| A first read that fails writes nothing. | WRITE-33 | `a_backup_that_cannot_be_read_leaves_both_files` |
| The terminal goes back to the shell after a panic. | FAIL-8 | `the_terminal_goes_back_after_a_panic` |

Not in the demo, so with no row: the cache of the view, the animation, the merge of a conflict, and
the parts that the milestone [the tea demo as a clean example](../../milestones/tea-demo.md) lists
as temporary.
