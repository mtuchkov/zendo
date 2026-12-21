# Critic review: #280, round 2 (commit 2e05bb35)

Range: `3184bf71..2e05bb35` on `refactor/logs-reads-in-docs`. The commit fixes the five low findings
of `critic-280-1.md`.

## Verdict: ACCEPT

All five findings are fixed. The commit changes no behavior. I found one new cosmetic finding, which
does not block.

## Findings of round 1

| # | Outcome | Evidence |
|---|---|---|
| 1 | fixed | `Docs::logs()` is now a private `fn` under `#[cfg(test)]` (`src/core/docs.rs:303-306`). Its only caller is `docs_tests.rs:673`, which reads `.at` of the saved loglet that `has_log` cannot give. `docs_tests` is a child module, so the private getter compiles: clippy and the suite pass in `/tmp/s4-check-280b.log`. |
| 2 | fixed | `the_group_says_when_the_undo_history_changes` now asks `d.has_log("docs/a.md")` (`docs_tests.rs:422`). No other test reads the history through `logs().get(..).is_some()`. |
| 3 | fixed | The folded test keeps every check of the two old tests. (a) A remove with no history gives no out. (b) A put gives exactly one out. `<[Out; 1]>::try_from(..).expect("one out-message")` with the `let .. else` is as strict as the old `matches!(&put[..], [Out::Logs(_)])`. That out is `Out::Logs`, and its text names `docs/a.md` and `"ab"`. (c) `has_log` is true after the put. (d) A remove gives exactly one `Out::Logs`, and its text no longer names `docs/a.md`. The old second test sent `Msg::Logs(logs::Msg::Remove(..))` directly. The closure `gone` builds the same message, so the remove path is the same. The comment names COMP-3, COMP-4, COMP-5 and UNDO-4, which is the union of the IDs of the two old tests. No spec, plan or test outside the round-1 report names the removed function. The suite count fell from 4953 to 4952, which matches the one removed test. |
| 4 | fixed | The comment at `logs_said` (`docs.rs:381-382`) is true. In `docs`, the history changes only through `Msg::Logs(Put \| Remove \| Rename)` and `Msg::KeepLog`. `keep_log` sends only `Msg::Logs(Put)`. Each of these gives one `logs::Out::Changed`, and that becomes exactly `[Out::Logs]` with nothing after it. `Resume` gives `logs::Out::Resume` and no `Changed`. `Loaded` (`app/new.rs:248`) gives no out. The root sends `Remove` (`files_apply.rs:157`), `Rename` (`files_apply.rs:208`) and `KeepLog` (`undo.rs:123`) through `docs_msg`. It pushes `Cmd::Write { file: Own::Logs, .. }` when it handles the out (`files_apply.rs:37`). So the newest text is written last, as the comment says. The folded test pins the single out for put and remove. |
| 5 | fixed | The module doc of `src/core/logs.rs` now says that the parent gives the text of the history file to the root, which writes it (COMP-3, COMP-7). This matches the code. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| 1 | `src/core/logs.rs:3-4` | low | none (style) | The rewrap of the module doc leaves line 4 at 109 characters, while lines 1-3 wrap at about 95. rustfmt does not wrap comments here, and the format check passes, so only the look suffers. | Optional: rewrap lines 3-5 at about 100 characters, at the next change of the file. | no change needed |

## Other checks

- **Commit message.** The header `refactor(docs): tidy the history reads after the review of #280` has
  63 characters and passes `.githooks/commit-msg`. The message has no `Co-Authored-By` line and names
  no AI tool. The author is the user.
- **Version.** `Cargo.toml` is unchanged. Round 1 found that the project rules (ADR 0041) take no
  bump for a normal commit.
- **Code limits.** `docs.rs` has 481 raw lines, up 2 for the comment, and `logs.rs` has 142. The
  governance checks count lines of code and pass in the log.
- **Tests.** The folded test gives a model and a message, and it checks the outs and a query of the
  model, with no other component (COMP-4). It needs no clock, no files and no shared state.
- **Check log.** `/tmp/s4-check-280b.log` shows clippy and 4952 of 4952 tests passed (16 skipped).
  The doc tests and the format check, with and without `--base ce0949a9`, also passed, with
  `EXIT-CORE 0`.
- **Tree.** The working tree is clean except for the untracked review reports.
