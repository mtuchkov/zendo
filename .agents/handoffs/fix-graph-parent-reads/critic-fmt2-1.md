# Critic review 1 of issue #210, setup batch (format/batch-setup)

Reviewed: `format/batch-small..format/batch-setup` in `.worktrees/4`: f98172c4 (the splits),
0060b03a, 7b75675d, 148952ad (the format). Read-only; no cargo run. Scripts in
`/tmp/critic-fmt2-ykJV/`.

## Verdict

**Accept.** The format commits change only the layout, the splits keep the behavior, every file
fits the limits, and no baseline changed. Four low notes follow. None blocks the merge.

## Checks run

- **Tokens, all 95 formatted files, not a sample.** A Rust tokenizer handled strings, raw strings,
  char literals with quotes against lifetimes, and comments. For each format commit it compared
  each file with its parent.
  - First pass: 3 files are identical, 22 differ only in `,` `;` `{` `}`, and 70 reorder.
  - Second pass: each `use` or `mod` item, with its attributes, was taken as a unit. The script
    compared the multiset of units, then the order of all other tokens.
  - Result: 0 differences in all 95 files. `#[cfg(test)]` and `#[cfg(not(target_os = "macos"))]`
    stay on their `use` lines (doctor/mod.rs, sync/lock.rs, sync/land_tests.rs). No comment text
    changed.
- **rustfmt 1.100.1** (`--edition 2024 --config-path /dev/null`, as `format-check.sh` runs it):
  every `.rs` file of `src/setup` is clean at the head, the new modules too.
- **`tests/unformatted-files.txt`:** exactly 95 lines were removed, the same set as the files that
  the format commits change, and none were added. 376 lines are left, none of them under
  `src/setup/`.
- **Baselines.** No `tests/*baseline*.toml` changed in the range. Only `tests/app-graph.md` and
  `.dot` were generated again.
- **Limits at the head**, counted as `tests/governance/code_size.rs` counts:
  - Files: the largest under `src/setup` are write.rs 296, doctor/mod.rs 292 and
    sync/land.rs 283. New modules: move_old_tables 231, consolidate 171, catalog_more 156,
    claude_task 138, config_checks 124, trust_place 116, settings 105, version 102.
  - Functions: a brace scan found none above 69 lines, test files included. The longest are
    `run_env` 67, `move_notes` 66 and `consolidate` 63.
- **Moved code**, compared by the tokens of the removed and the added hunks of f98172c4:
  - checks → config_checks, upgrade → version, catalog → catalog_more, trust_save →
    trust_place, read → scan, lsp → lsp_place/lsp_ask: only `use` lines, `pub(super)` and
    module names differ.
  - Read line by line for the same behavior:
    - `old_tables`/`table_of`: the guard order is kept, and `places` is counted per block as
      the `twice` closure counted it.
    - `run_env`/`layered`/`problems`: the problems keep their order (unknown, asked, unread
      repository file, trust records, consents).
    - `parts`/`setting`/`without_torn`: `None` takes the place of `continue`.
    - `claude_task`: may_give, started and answer_of, with the same arms.
    - `consolidate`: origin, folder, pull, sources and forget, in the same order.
    - `install_adapter`/`installed`.
  - The comments that were removed are back as doc comments. No requirement ID was lost. The
    new IDs in the module docs (FONT-1/3/7/8/11, PROFILE-18 and others) exist in `docs/zendo`.
- **Visibility.** The only widenings are `pub(super)`: `torn_of`, `sync_lock`, `Place::show`,
  `Place::detected`, and the moved helpers. Each one has a caller in a sibling module. The
  doctor `pub use` set is unchanged; it now points to `version::`.
- **Core and runtime.** All the code is in `src/setup` (CLI), which holds no model, no `update`
  and no `Cmd` of the core. No rule is touched.
- **Lists baseline.** The program starts (`run("node"/"npm")` in setup.rs; `git`/`cargo` in
  upgrade.rs) and the own writes (upgrade.rs update cache, fix.rs) stay in the files that the list
  names. None of the new modules has a `Command`, a `fs::write` or a `run(`.
- **Four tests.** Every assertion and message is kept, now inside `for_the_run_only`,
  `without_a_home_folder`, `put_in_as_text`, `quotes_in_a_name_are_escapes` and the `write`
  closure. The requirement comments above the tests are unchanged.
- **Commits.** All four pass `.githooks/commit-msg`. Their headers are 39 to 69 chars. Each has
  `Refs #210`, no `Co-Authored-By` and no AI attribution. `claude_task` names the product
  function. The author is the user. There is no `wip` commit in the range.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| 1 | src/setup/doctor/consolidate.rs, `consolidate`: `notes_folder(paths, n, o).filter(\|_\| pull_first(n, o))` | low | The pull of the notes repo, under the sync lock, is a side effect hidden in `Option::filter`. The order is right, but a reader does not expect a pull there. | `let Some(to) = notes_folder(paths, n, o) else { return false };` then `if !pull_first(n, o) { return false; }` | open |
| 2 | src/setup/doctor/claude_task.rs, `answer_of` | low | The split shortened `claude_task`, but the loop keeps its match with 10 arms, a nested `if`/`else if`, and the empty `if read {}` branch (this code was there before). AGENTS.md asks for less nesting when code is split for the limits. | Move the `Event::Permission` arm into a function `permission(...) -> Cmd` that returns the answer and says allowed or refused (`if !read { o.more(...) }`). | open |
| 3 | src/setup/config/move_old_tables.rs, `Old` | info | The fields are `pub` inside a `pub(super)` struct. This is harmless: the struct bounds them. | None needed, or `pub(super)` fields for consistency. | no change needed |
| 4 | Process, report /tmp/s4-impl-210-setup-report.md | info | The implementer made a temporary `wip: splits` commit with `--no-verify`, which the brief forbids. It was amended into f98172c4, which passed the hook, so no commit in the range skipped the hook. | Remind implementers that `--no-verify` is forbidden also for temporary commits. | no change needed |
