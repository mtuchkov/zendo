# Critic review 1 of issue #210, runtime batch (format/batch-runtime)

Reviewed: `format/batch-setup..format/batch-runtime` (a192039f, 05eaa5d4, c8101a5d, be1bbf7f) in
`.worktrees/4`. Read-only; no cargo run. Scripts in `/tmp/tmp.QQ7LDC2kaG/`.

## Verdict

**Accept the code; changes needed in two commit messages (findings 2, 3).** Finding 1 is not a
code defect: it is the gate of `graph_cross_edges` for the PR body.

## Checks run

- **(1) Format commits.** Own tokenizer (comments, strings, raw strings, char literals vs
  lifetimes, `b'..'`), each of the 77 files against its parent: the token multiset without
  `, { } ;` is equal for all 77, and the token sequence without `use` items is equal for 76. The
  one left, `tree_watch.rs`, differs only in the order of its `use` lines (rustfmt sorts the
  `#[cfg(test)] pub(crate)/pub(super) use super::tree_watch_hooks::…` items). The only other file
  touched is `tests/unformatted-files.txt`, with only `src/runtime/` lines removed; none is left.
- **(2) Splits.** Each item of the old file compared by tokens with its new place:
  - Moved unchanged: `DIFF_MAX`, `chat_input`, `editor`, `explained`, `file_meta`, `find`, `jobs`,
    `keys_now`, `library`, `link`, `rekey`, `set_config`, `syntax`, `tips`, `tree`, `highlight`,
    `diff`, `work`, `Placed` and its impl, `BoardEye`, `scan`, `watch_board`, `watch_procs`, the
    four functions of `exit_words.rs`, and all hooks of `tree_watch_hooks.rs`. The bodies of
    `perform_docs`/`perform_settings` keep their order of effects and answer only with the
    message of their owner.
  - Changed only in a path: `docs_group` (`super::perform_view::work`), `reconcile`
    (`perform_settings::explained`), `Context.placed`; driver `look`, `scan_background_now`,
    `scan_if_due` (`sources::`, `disk_look::`, formatted). The callers of `round`/`held` stay
    under `#[cfg(test)]`.
  - `perform`: the arms still name each root constructor (`Msg::docs`, `Msg::Codex`,
    `Msg::leaving`, `Msg::agent`, `Msg::code`, `Msg::look`, `Msg::Wrote`); `wrap` only maps, and
    `leaving_group`, `fonts` and `failure` build no root message and match no `app::Cmd`, so
    `one_arm` and COMP-6 hold. `leaving::Msg::from` then `Msg::leaving` equals the old
    `Msg::leaving(impl Into)`.
  - `codex`: `kept(path)` now runs before the read or the record, but `Answers::at`/`none` are
    pure constructors (`src/setup/answers.rs:18-24`), so the IO keeps its order.
  - `run_on`, `sources` (`if let` to `match`) and the four tests: same calls, same order; the
    count of `assert*!` is the same in each changed test file.
  - Limits: the largest changed file has 299 lines of code (`perform_files.rs`).
  - Lists baseline: `perform.rs` keeps `write_own`/`log_line` and its rename, `perform_files.rs`
    its rename, `perform_forks.rs` its `git`, `tty.rs` is only formatted. No new file starts a
    program or writes a file.
- **(3) Graph fix.** `leaves` plus one arm in `Patterns::value` is minimal, and it agrees with
  the existing arms (`Return/Break/Continue`, `diverges`). The first case `{ return n; }` gave
  `Value::Unknown` before the fix, so the new test fails without it. No labeled block exists in
  `src`. The +1 is real: `select::dropped_files` is `text::clipboard::dropped_files`
  (`src/text/clipboard.rs:121`). Kept in `perform.rs`, `chat_input` would duplicate
  `docs::disk` (`repo_files`, `open_chip`) in its place, so it is still +1. Only a pass-through
  wrapper inside `runtime` avoids it, and that hides a real dependency. No key of the stack below
  changes, but one item does (finding 2).
- **(4) Messages.** All four pass `.githooks/commit-msg`; author is the user; no AI attribution,
  no `wip`. No version bump, as the brief says (ADR 0041).

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|----------|----------|---------|---------------|---------|
| 1 | `tests/graph-baseline.toml` `graph_cross_edges = 1043` | medium (gate) | `baseline-check.sh --base format/batch-setup` fails on 1043 > 1042. The pair `runtime::perform_docs::fn → text::clipboard::fn` is real, and no honest layout of the split avoids it (see check 3). | Keep 1043 and put the decision in the PR body as a gate item ("auto-approved for final review"), with the reason above. Do not add a wrapper to hide the pair. | open |
| 2 | be1bbf7f message ("No other item of the graph changes") and the report ("the base had no other block arm that hid a read") | low | Wrong: `tests/app-graph.dot` gains `core::ui::fn → core::ui::screen::Rows` (reads), and the `core` and `core::ui` rows of `app-graph.md` change. The cause is the `Base::Hold`/`Base::Terminal` arms with `return` in a block, `src/core/ui/mod.rs:205-217`, which `main` holds too. No key changes, because the read stays inside one component. | Reword the Result of be1bbf7f (not pushed): "No key changes but these two; the fix also shows a read inside `core::ui` (`src/core/ui/mod.rs`) that no key counts." Correct the report. | open |
| 3 | a192039f message, bullet `tests/graph-baseline.toml` | low | It explains `graph_cross_edges` 1042 with a wrong reason ("perform_docs.rs names `text::clipboard`, which perform.rs names too"). The pair is new, and the lost `Pane` pair hid it. be1bbf7f corrects the number but leaves the false claim in the history. | When rewording (2), fix this bullet too: "1042 hides +1: the new pair `perform_docs → text::clipboard` and a lost pair of `Pane`; be1bbf7f fixes the graph." | open |
| 4 | `tests/governance/app_graph/bindings_tests.rs` `an_arm_that_returns_in_a_block_gives_no_value` | low | `break`/`continue` in a block and `Stmt::Expr(Expr::Macro, Some(_))` are not tested; only `return` and `panic!` are. | Optional: add a fixture with the match inside a `loop` and the arm `{ continue; }`. | open |
