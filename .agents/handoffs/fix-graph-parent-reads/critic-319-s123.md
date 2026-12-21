# Critic of #319 steps 1–3 (a325b506..d653b982): REJECT, 6 findings, all to fix

Measured: with a8cdfb3c applied on d653b982 the key is 16 (expected 15). Behavior for the user is the same; no fake drops; STOPPED in exit_tests is parallel-safe.

1. high — src/runtime/perform_backup.rs:149-152 `waits` calls `found(locked)`, which builds `conflicts::Found::{Both,None,Failed}`; the check counts them as answers of conflicts to `docs::Cmd::Writes`. Fix: under the held lock check only that the backup exists, answer `writes::News::Waits { path }`.
2. medium — same place: `found()` reads both files under the lock only to test `Both`; a failed read gives `Failed`, so the write goes ahead over a waiting backup. The fix of 1 makes a failed read wait (WRITE-26); add a test.
3. low — src/core/docs/backups.rs:23-31 `conflicts_news`: the group looks into the child's news (`Found::Failed`) to decide `Out::BackupFailed` (COMP-3). Fix: conflicts returns `Out::Failed(path)`, mapped in `conflict_said`.
4. low — src/core/docs_tests.rs:344-346: the comment of `the_backups_ask_and_hear_through_the_group` sits above the new tests; move it back.
5. low — src/core/conflicts.rs:194-196 `Msg::Waits { path, found: Found }` always gets `Both`; carry `Versions`.
6. low — src/runtime/exit_tests.rs:61-63 `STOPPED`: say that each test stops writes of a name of its own (S76-13).

State at the handoff: an implementer was on finding 1; its uncommitted changes are in src/atomic/backup.rs, src/runtime/perform_backup.rs, src/runtime/perform_backup_tests.rs (not checked).
