# Critic review: #280, part 2 (commits 918bb113, 3184bf71)

Range: `ce0949a9..3184bf71` on `refactor/logs-reads-in-docs`.

## Verdict: ACCEPT

The two last reads of the root into the undo history through `Docs::logs()` are gone by a change of
the design, not by a shape that hides an edge. Behavior is unchanged. The low findings below are
optional.

## What I checked

- **`name_known`.** The old `app.docs.logs().get(&rel).is_some()` was `docs.get(rel).map(..).is_some()`.
  The new `Logs::has` is `docs.contains_key(rel)`, which gives the same answer for every `rel`.
  `Docs::has_log` and `Logs::has` are real queries: `&self`, a `&str` fact, a `bool` back. The child
  computes the fact; nothing of the grandchild reaches the root.
- **History file, same text at the same moments.** `Out::Logs` comes only from `logs::Out::Changed`.
  That out comes from `Msg::Logs(Put | Remove | Rename)` and `Msg::KeepLog`, and each of these
  gives exactly `[Out::Logs]`. `Resume` gives `Out::Resume` and never `Changed`. `Loaded` gives no
  out, so the drop in `new.rs` is unchanged. The root handles each out at once: the `docs_msg` loop,
  `docs_update`, and the `edit` loop of `write.rs`, which never gets `Out::Logs` from an editor
  message. No docs update runs between the moment `docs` takes `self.logs.view()` and the moment the
  root pushes `Cmd::Write { file: Own::Logs, .. }`. So the snapshot equals what the old code read
  at handling time. `view()` is the same `Loglets::of(self.docs.clone())`, which shares its texts as
  before (BUDGET-1).
- **Move of `OwnText` into `core::shared`.** The file moved with 100% similarity. `OwnText` names
  only `text::loglets::Loglets`; other `shared` files already name `text::*` modules. It does not
  name `Own`, the file kinds of the root, and that type stays in `core::app`. The rule in the header
  of `shared.rs` holds: shared types name no component and nothing of the root. The precedent is
  `FileOp`, `Ticket` and `StepOutput`, which are command payloads of the root that children build,
  and which live in `shared`. Issue #280 itself proposes "`OwnText` built in `docs`".
- **Hidden edges (skill §11).** The pairs that left are all real:
  - `version::fn → logs::Logs` (reads): the getter is gone and the query gives a `bool`.
  - `files_apply::fn → docs::Docs` and `files_apply::fn → logs::Logs` (reads): the root no longer
    calls the getter `logs()` (which gave `&Logs`, a model) or `Logs::view`. It moves the payload of
    the out into its command.

  `graph_cross_edges` stays at 1055: the pair `OwnText → Loglets` existed before and only changed
  its module. `docs::Out → Loglets` is not a new direct edge: `docs` passes the value of its child's
  view through and reads nothing of it, as the root did before. The new edges `docs → shared`
  (22 → 24) and `root → shared` (400 → 401) are edges into `shared` and count against no key. No key
  rose. The `app-graph.md` diff matches the commit messages.
- **Tests.**
  - `logs_tests::the_history_tells_whether_it_keeps_a_document`, `docs_tests::the_group_tells_whether_a_document_has_a_history`
    and `docs_tests::the_group_gives_the_text_of_the_history_file` each give a model and a message,
    and check the model or the outs. They name only the component and its children (COMP-4), and
    they name UNDO-4, NOTE-35, COMP-3 and COMP-4.
  - On the old code they do not compile (`has`, `has_log` and the payload of `Out::Logs` are
    missing), which is a failure.
  - The out test checks the text after a put and after a remove, so it would catch a stale snapshot.
  - `tests/editor/new_note.rs` now asks `has_log` and asserts the same thing.
  - `perform_tests.rs` only follows the new path.
- **Limits and governance.**
  - Size: `files_apply.rs` has 306 raw lines and one fewer than before. The governance check counts
    lines of code, and it passes in the log. `docs.rs` has 479 raw lines, and its count also passes
    (`/tmp/s4-check-280a.log`: clippy, 4953 tests passed, doc tests, format-check with and without
    `--base ce0949a9`, exit 0).
  - No snapshot changed.
  - The headers pass `.githooks/commit-msg` (67 and 69 characters) and have no attribution lines.
  - The worktree `AGENTS.md` and `VERSION.md` (ADR 0041) say that a normal commit does not bump the
    version, so no bump is right.
  - No document in `docs/` or `.skills/` refers to `Docs::logs()`, `Out::Logs` or `own_text`.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| 1 | `src/core/docs.rs:303-306` | low | COMP-2 (hygiene) | The test-only getter `logs()` is still `pub`. Under `#[cfg(test)]` only `docs_tests.rs` calls it, and that is a child module, so it needs no `pub`. | Make it a private `fn logs`, or drop it (see 2). |
| 2 | `src/core/docs_tests.rs:419` | low | COMP-4 (hygiene) | `the_group_says_when_the_undo_history_changes` still reads the grandchild through `d.logs().get(..).is_some()`, where the new query `d.has_log(..)` says the same thing. After the fix, line 685 (`.at` of the saved loglet) is the only reader. | Use `has_log` at line 419. |
| 3 | `src/core/docs_tests.rs:415-437` | low | Tests (clarity) | The new `the_group_gives_the_text_of_the_history_file` repeats the put/remove setup of `the_group_says_when_the_undo_history_changes`, which only checks `[Out::Logs(_)]`. | Optional: fold the text checks into the older test, or keep both and drop the `matches!` duplicates. |
| 4 | `src/core/docs.rs:381` | low (latent) | UNDO-4 | `docs` now takes the text when the history changes, not when the root handles the out. Today these are the same moment (see "What I checked"). If a future update returned some out X before `Out::Logs`, and the root's handling of X changed the history again, the nested write would be pushed first and the older snapshot last. The file would then be stale. The old code could not write a stale file this way. | No change needed now. Optionally note at `logs_said` that `Out::Logs` must be the last out of an update that changes the history, or that the root must write it before it sends docs anything else. |
| 5 | `src/core/logs.rs:2-4` | low | Docs accuracy | The module doc says "The parent writes the history file when the history says so". The parent `docs` now builds the text, and the root writes it. The wording was already inexact before this change. | "The parent gives the text of the history file to the root, which writes it, when the history says so." |

No finding breaks a rule of `AGENTS.md`. None blocks the change.
