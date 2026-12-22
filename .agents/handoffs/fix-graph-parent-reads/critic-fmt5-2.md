# Critic review: fix of finding 2 of critic-fmt5-1 (commit 9cf8ed42)

Read-only review. I did not run cargo.

## Verdict

**Accept.** Finding 2 of `critic-fmt5-1.md` is **fixed**. I found no new finding that blocks it. One
info note is below.

## Checks

| # | Check | Result |
|---|---|---|
| 1 | The asserts cannot fire on a real path | Each `out @ (..)` group of `agent_said` (`events_said.rs:22-53`) matches the arms of its helper one to one. `threads_said` has 8 of 8 arms (DraftsDue, Drafts, KeepSession, Dispatch, Queued/Unsent, OpenSession, TurnEnded). `terms_said` has 9 of 9 (StartCli, CliAnswered, OpenTerminal, ThenPut, ThenFull, CliMessage, CliEnded, CliFinished, CliFailed). `forks_said` has 4 of 4 (SideNumber, SideDirty, SideOutside, SideFailed). `answers_said` has 8 of 8 (Names, Titles, Jobs, Hints, Unasked, Light, Named, Titled), and `Unasked` keeps its own explicit arm, so it cannot reach the assert. No other caller exists: grep over `src` finds the four helpers only in `events_said.rs` and its tests. |
| 2 | Release behavior is unchanged | `debug_assert!` compiles to nothing without `debug_assertions`, and its format args are not evaluated. The `other` arm then drops the out, which is what `_ => {}` did. `answers_said` still returns `false` after the match. `{other:?}` compiles because `agent::Out` derives `Debug` (`src/core/agent/out.rs:44`). Clippy's `assertions_on_constants` skips `debug_assert!(false, ..)`, and `codenav.rs:170` already uses that form. |
| 3 | The tests are sound and named | Each test gives `AgentOut::Reload`, which `agent_said` handles itself and which is in none of the four groups. The `expected` text of each test is a substring of the panic message of its helper. `#[cfg(debug_assertions)]` matches the build in which the assert is live. Each test names COMP-3 (`docs/zendo/internals/components.md:58`), which is right for the routing of an out by the parent. Each test is a pure core call (`new::tests::app()`, `Commands::default()`, both used in other `*_tests.rs`), with no shared state, so it can run in parallel. The test file sits beside the code, is linked with `#[cfg(test)] #[path]`, and has a module doc. `app_graph` skips `#[cfg(test)]` items (`nodes.rs:90-96`), and so do the counts of the core baseline, so no baseline moves. |
| 4 | Nothing else changed | The diff touches only `events_said.rs` (four arms and the `mod tests` link) and the new `events_said_tests.rs`. The comments now say why the arm exists. `events_said.rs` has 273 lines, under 300. The commit message follows the format and has no attribution. |

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| 1 | Commit 9cf8ed42, `Cargo.toml` | Info | The commit does not raise the package version. AGENTS.md asks for a bump in every commit. The other commits of the batch (250f08b7 to e28bbbf1) do not raise it either, so this follows the branch's practice and is not new to this fix. | Raise the version once before the PR leaves draft, or follow the rule the stack uses. | no change needed |
