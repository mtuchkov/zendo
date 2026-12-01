---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 11 (S12 step 1, the root as free functions): 1e92ea6..45fc7d0, 63 commits; the fixes in 88a3b5b"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 11 of the move to The Elm Architecture

The review covers S12 step 1: 61 `impl App` blocks of `src/core/app` and `src/core/work` become
free functions, the re-exports of `app/mod.rs` go (c217ced), the `settled!` table names its step
functions, and the MSG-2 and RESP-2 source checks follow the new call form. The review found no
change of behaviour. Every changed file has the same comments, the same string literals (except
the two source checks), the same functions in the same order, and the same counts of `;`, `=>`,
`let`, `if`, `match`, `return`, `?`, `&&` and `||`. The only exception is the reported edit in
`src/core/app/cli_tests.rs` (one `let now`). Each of the 314 converted methods keeps its receiver:
73 `&self` became `&App` and 241 `&mut self` became `&mut App`. No function changed its
visibility. Only `impl App` blocks went: the other impl blocks of the changed files stay. The tests
call the `Driver` steps exactly as many times as before: no test moved from a step that settles to
an app function that does not settle, or back. Each rewritten test call of a name that `Driver` also has
(`draw`, `reload`, `toggle_tree`, `open_find`, `switch_session`, `agent_msg`) had an `App` as its
receiver. Each of the 15 `settled!` rows names the function of the same module as the old method, in
the same order, and the step still settles after the call. The findings are about the MSG-2 source
check, a stale comment, and a note on visibility.

## Scope

Reviewed: `git diff 1e92ea6 45fc7d0` of `src/` and `tests/`, with scripted checks for each changed
file: the comments, the strings, the order of the functions, the receivers, the visibility, the
counts of control tokens, the calls of `Driver` methods in the tests, and functions of the same
name in two modules. Read by hand: `src/runtime/driver*.rs`, `src/tui`, `src/core/work/review.rs`,
`src/core/ui/layout.rs`, `src/core/ui/cli.rs`, `src/core/app/cli_tests.rs`, and the source checks
in `tests/core_source.rs`, `tests/responsiveness.rs`, `tests/external_programs.rs`,
`tests/user_data_writes.rs` and `tests/traceability.rs`. Each string literal of each test that reads
the sources was compared before and after the range: no pattern that matched code at 1e92ea6
matches nothing at 45fc7d0. Also checked: the commit messages with `.githooks/commit-msg`, the
versions (0.139.58 to 0.139.121, one bump for each commit), the authors, the AI attribution
rules, and the file size limits.

Not reviewed: `.agents/handoffs/tea-architecture/progress.md`; a run of the TUI in a real terminal.

## Findings

| ID     | Severity | Location                         | Finding                                                                                                                                                         | Requirement | Outcome |
| ------ | -------- | -------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- | ------- |
| S12-1  | low      | `tests/core_source.rs:149`       | `each_event_goes_through_update` matches only a qualified call such as `::on_focus(`: if the loop imports a handler with `use` and calls it unqualified, the check passes. | MSG-2       | fixed   |
| S12-2  | low      | `tests/core_source.rs:149`       | The patterns `app.tick()` and `app.poll_find(` match no function: the app has no `tick` or `poll_find` since before 1e92ea6, so these two marks always pass. | MSG-2       | fixed   |
| S12-3  | low      | `src/runtime/driver_steps.rs:1`  | The module comment still says "a method of the state". The step is now a free function, which the `settled!` doc comment already says.                          | -           | fixed   |
| S12-4  | low      | `src/core/app/mod.rs:1`          | Note: 18 modules are now `pub` because the integration tests or `main.rs` name them. They export 74 `pub fn`, of which 40 are used outside the crate.             | -           | skipped |

### S12-1: the MSG-2 check misses an imported handler

The handlers that the loop could reach are `attention::on_focus` (`pub mod`, `pub(crate) fn`) and
`events::on_agent` (`pub(crate)` module). `on_key`, `on_paste`, `on_mouse` (`undo`) and
`edge_scroll` (`transcript_mouse`) are in private modules, so the compiler already keeps them out
of `src/tui`. Experiment at 45fc7d0:
`use crate::app::attention::on_focus;` in `src/tui/mod.rs`, and `on_focus(app, true);` in
`on_input`. With this change, `cargo test --test core_source each_event_goes_through_update` passes.
With `crate::app::attention::on_focus(app, true);` instead, it fails, as it should. At 1e92ea6 the
check had a similar gap (`App::on_focus(app, ..)`), so this is not a regression of the range.

Suggested fix: match the bare names of the handlers at a word boundary (`on_focus(`, and the name in a
`use` line), or find the calls with `syn` by the last segment of the path. Then the form of the
call does not matter.

### S12-2: two dead marks in the MSG-2 check

45fc7d0 rewrote the list of handlers but kept `app.tick()` and `app.poll_find(`. Neither function
exists in `src/core` (`git grep "fn tick\|fn poll_find"` finds only `Terms::tick` and the synth).

Suggested fix: remove the two marks, or replace them with the names of the handlers that exist
now, so that each mark can match a real call.

### S12-3: stale module comment

Suggested fix: "The steps that a test takes without a key: a function of the state with the
commands that it asks for, …".

### S12-4: the public surface (note)

The external surface did not grow. Before the range, each `pub fn` of an `impl App` block was
callable as a public method of `zendo::app::App`, from any module. Now a `pub fn` is reachable from
outside the crate only through a `pub` module. The `pub fn` of a `pub(crate)` or private module
can no longer be called from the integration tests, though it was callable before. No function
changed its own visibility. 34 `pub fn` of the `pub` modules have no caller outside the crate.

Suggested fix: none in this step. When step 3 removes `DerefMut` and the tests change the model
only through messages, make the functions that no test names `pub(crate)`, and make the modules
`pub(crate)` where it is possible.

## Checks run

- `cargo clippy --all-targets -- -D warnings` at 45fc7d0: passes.
- `cargo nextest run` at 45fc7d0: 1473 tests run, 1473 passed, 3 skipped.
- `cargo test --doc` at 45fc7d0: passes.
- `.githooks/commit-msg` on each of the 63 messages: passes. Each commit bumps the version, the
  author is the user, and no message or file names an AI tool.
- Experiment of S12-1: described above. It was made in a separate clone, which was deleted after.
- At 88a3b5b, in a new clone: `cargo clippy --all-targets -- -D warnings` passes, `cargo nextest
  run` gives 1473 passed and 3 skipped, and `cargo test --doc` passes. The commit message passes
  `.githooks/commit-msg`, and the version goes from 0.139.121 to 0.139.122.

## Fix review

| Finding | Fix     | Critic                                               | Verdict  | Note                                                                                                                                                                                                                                                       |
| ------- | ------- | ---------------------------------------------------- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S12-1   | 88a3b5b | a critic with a new context that did not write the fix | accepted | The check now finds `name(` when no letter, digit or `_` comes before it. The experiment of S12-1, repeated at 88a3b5b, fails the check for the imported call (`on_focus(app, true)` after `use crate::app::attention::on_focus;`) and for the qualified call. A `fn on_key(` in `src/tui` would also count; this is stricter, and no such line exists. |
| S12-2   | 88a3b5b | a critic with a new context that did not write the fix | accepted | `app.tick()` and `app.poll_find(` are gone. The list holds the six handlers that exist: `on_key`, `on_paste`, `on_mouse`, `on_focus`, `on_agent`, `edge_scroll`.                                                                                     |
| S12-3   | 88a3b5b | a critic with a new context that did not write the fix | accepted | The comment says "a function of the state".                                                                                                                                                                                                              |

## Follow-up

| Finding | Why it was skipped                                                                                                          | Where it is tracked                                  |
| ------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- |
| S12-4   | Before this range, each of these functions was already a public method of `App`. They can become `pub(crate)` after S12 step 3, when the driver drops `DerefMut` and the tests change. | `.agents/handoffs/tea-architecture/progress.md`, S12 |
