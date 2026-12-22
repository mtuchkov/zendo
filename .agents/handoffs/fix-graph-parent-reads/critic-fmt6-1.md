# Critic: #210 end (format/batch-core..format/list-gone), round 1

Commits: 88984800 (split of `src/main.rs`), e0ae7609 (format), 99aa6266 (removal of the list,
CI, references). Read-only review; no cargo run.

## Verdict

**Accept.** No finding blocks. One optional Low (a layout with one pair less), the rest Info.

## What was checked

1. **Split keeps behavior.**
   - Old and new `parse` read side by side. The order of effects and errors is unchanged:
     `current_dir`, HOME, `repo_root`, `read_args`, the HOME bail, `move_old_settings`,
     `UserConfig::load`, `incomplete` (notes, then doctor `--agent`), `agent_env`,
     `use_sources`, the second load, `untold_notices`, `notes_of_run`, the notes bail,
     `leave_untrusted`, `agents_off`, `Paths`, `run_of`.
   - `keymap` still prints and exits after `Paths` is built.
   - `run_of` and `notes_of_run` match the old code line for line.
   - `notes_repo` is the old `match` as `Option::map`, with the same `process::exit(1)`.
   - e0ae7609 is layout only. The character counts differ only in `{}`/`;` from rustfmt's arm
     blocks and `let-else`. It also deletes the list line.
   - The exec stays in `main.rs`, so the lists-baseline entry `"src/main.rs"` stays valid.
   - Limits: `main.rs` has 271 raw lines and `main_run.rs` 297. `main()` has 69 code lines
     (threshold 70). `parse` has 51 raw lines.
   - Tests: `main_run_tests.rs` has the `repo_root` and `start_locks` tests, and
     `main_tests.rs` keeps `start_notices`. No test covers `parse`, before or after this change.
2. **Graph rise.** The +5/+1 items are real. Each is a target that both `main::fn` and
   `main::run::fn` name. Keeping `settings` in `main.rs` would cost about +5, not −1 (Layered,
   UserConfig, layers::fn, settings_read::fn, config::fn, atomic::lock::fn come back against
   Settings). Moving `machine` costs about +2. See F1 for the one cheaper honest layout I found.
3. **Removal.**
   - `git grep` for format-check, unformatted-files and format_list outside `docs/book` and
     `.agents` finds only the new test, the milestone row and its acceptance line (history),
     ADR 0040 and the lists-baseline comment.
   - CI job `format`: `rustup toolchain install 1.100.1 --profile minimal -c rustfmt`, then
     `cargo +1.100.1 fmt --all -- --check`. `fetch-depth` is gone. `actionlint` exits 0.
   - I checked reachability with a script: every one of the 1595 tracked `.rs` files of `src/`,
     `tests/` and `build.rs` is reachable by `mod` from a crate root. So `cargo fmt --all`
     covers what the per-file script covered (no fixtures, no `include!`, no `rustfmt::skip`).
   - The new workflows test is sound. It checks that the 3 files are absent and that the job
     `format` has the exact command, through the existing `jobs`/`commands` parsers.
   - AGENTS.md: only the format bullets changed. Removing "WHILE the list names a file …" is
     right, because its only reason (formatting files that other PRs touch) went with the list.
   - ADR 0040 is `completed`, keeps `approved`, and has a note. It has 941 tokens by the
     doc_limits rule (914 before).
   - The empty `[burn_down_lists]` table is fine. `baseline-check.sh` says "A table of the base
     that held a name leaves empty: the checkout keeps its header", and `[mixed_layouts]` already
     does the same.
4. **Commits.** All 3 pass `.githooks/commit-msg`. Headers are 47, 33 and 60 characters.
   `Closes #210` is in the last commit. The author is the user. There is no AI attribution and no
   Co-Authored-By.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| F1 | `src/main.rs` `open_app` (`query::cfg(&app).agent_env.off` / `.problems`), `src/main_run.rs` `settings` | Low (optional) | +5/+1 is not quite the smallest honest rise. `main::fn → AgentEnv (reads)` is the only reason `main.rs` still touches AgentEnv. `run::settings` already takes `&cfg.agent_env` and returns the held notices, which are half of the PROFILE-19 red list. `new::init` does not change `agent_env` (`core/app/new.rs` only reads it). | Let `run::settings` (or a sibling in `run`) return the red list (`env.off` values chained with the held notices) and `env.problems`. `main::fn` then reads no AgentEnv: expected +4/+0. Do this only if it reads as cohesive and not as a move for the number. If not, keep +5/+1 and say in the PR why. | open |
| F2 | `/tmp/s4-impl-210-end-report.md` ("the side effects run in the same order as before") | Info | Not exact. `settings_of` (the keymap read under the locks), the `stats` load and `held_notices` now run before `fonts::search_dirs`, `recipe::current_terminal`, `board::default_dir` and `machine()` (which takes the upgrade mark). No settings-file read happens in between, so `held_notices` gives the same list, and behavior is equal. The commit messages make no such claim. | Fix the wording in the PR if the report text is reused. No code change. | no change needed |
| F3 | `docs/architecture/decisions/0040-…md`, Options row "Where the format check runs" (default "CI, and a script of `.githooks/`") | Info | The table still records the script as the chosen default. That is history, and the note says the script left with #210. | None, or add "(the script left with #210)" to the row. | no change needed |
| F4 | `src/main.rs` `main()` | Info | 69 of 70 code lines: the next added line breaks clippy `too_many_lines`. | None now. Split the `Run` dispatch when it next grows. | no change needed |
| F5 | PR of the stack | Info | `graph_cross_edges` +5 and `graph_foreign_reads` +1 make `baseline-check` fail until the user approves the rise. | Put the rise and its 5+1 items in the PR body as a gate for the user. | open |
