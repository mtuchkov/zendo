# Critic review: S6 part 1, close the code navigation pillar (s6-codenav, ab58af5a..8b117a88)

Fresh context; nothing fixed. Clone /data0/tmp-s4/critic-s6-codenav/src, CARGO_INCREMENTAL=0.

## Verdicts

- 9038ed23 refactor(codenav): give out the interface of the pillar: ACCEPT with one finding (F1).
- 8b117a88 refactor(codenav): close the pillar to the outside: ACCEPT.

## Checks

| Check | Result |
|---|---|
| clippy --workspace --all-targets -D warnings (HEAD, and 9038ed23 alone) | pass |
| cargo nextest run --workspace (HEAD) | 5495 passed, 14 skipped, 0 failed |
| nextest app_graph on 9038ed23 alone | 160 passed |
| cargo test --doc --workspace | pass |
| .githooks/baseline-check.sh --base ab58af5a | pass, all 5 baselines |
| .githooks/commit-msg on both messages | pass |
| Plant core -> `core::codenav::outs::Sub` (zendo-core, core/app/codenav.rs) | E0603 module `outs` is private |
| Plant runtime -> `core::codenav::nav::hover` (zendo-runtime, platform/services.rs) | E0603 module `nav` is private |
| Plant integration test -> `zendo::core::codenav::lsp::Lsp` (tests/lsp_end_all.rs) | E0603 module `lsp` is private |

## Claims checked

- Inner modules: `lsp`, `msgs`, `outs`, `queries` (mod.rs), and `comments`, `hover`, `occ` (nav.rs) are
  `pub(in crate::core::codenav) mod`. `nav` already was. True.
- 14 names: CodeNav, View, Msg, Cmd, Out, Sub + Key, Looked, LspCmd, News, Run, SETTLE, State, Wanted. True.
- LIMITS moved to `shared::lsp::client` with equal values. True.
- `Lsp::waiting` is `#[cfg(test)]`; at the base its only callers were lsp/sync_tests.rs and lsp/life_tests.rs. True.
- Bare `mod life/msgs/shows/sync` inside lsp.rs: narrower than the pillar (visible in `codenav::lsp` only).
  This breaks the literal plan rule ("never a bare mod"), but the rule exists to stop a wider look, and
  `pub(in crate::core::codenav)` would widen these modules. Accepted; the plan text could say "or narrower".
- Visibility: nothing widened. `mod x` in codenav/mod.rs equals `pub(in crate::core::codenav)`; `pub mod lsp`
  and `pub mod comments/hover/occ` narrowed; the re-export `lsp::View` dropped (no user outside lsp);
  `Lsp::waiting` narrowed to test builds. `client::LIMITS` is pub in base, as it was through `pub mod lsp`.
- Tests: the diff of tests/code_nav/*, tests/common/lsp.rs, tests/evidence/snapshots.rs, tests/lsp_end_all.rs,
  lsp/life_tests.rs, lsp_servers_tests.rs and sink_tests.rs changes only `use` paths and type paths
  (one rustfmt rejoin of a `matches!` in code_search.rs). No assert changed.
- Graph: the only edge change is the const LIMITS: `codenav::lsp::fn -> client::Limits` leaves, and
  `codenav::lsp::Lsp -> client::fn` and `client::fn -> client::Limits` come; one node `client::fn` is new.
  Every runtime edge to `core::codenav::lsp::{Key, LspCmd, News, Run, Wanted, Looked}` stays with its
  weight: the `pub use` paths resolve to the declaring type; no edge drops through a re-export. app-graph.md
  numbers follow (Lsp fan-out 32 -> 33, `core` and `shared` +1). No baseline file changed.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
|---|---|---|---|---|---|---|
| F1 | crates/zendo-core/src/core/codenav/mod.rs:26 (`SETTLE`) | Medium | PILLAR-4 | `SETTLE` is a constant, not a message, command, out-message, view, fact, event or a type that these carry. Its only outside use is tests/code_nav/code_search.rs:781 (`a.pass(SETTLE)`): a test-only door. | Drop it from the interface; the test advances the frozen clock to the fact `query::codenav(&a).wake_at(now)` (which returns `since + SETTLE`), or SETTLE moves to shared like LIMITS if it is a design value of more than the core. | open |
| F2 | mod.rs:26 (`State`), queries.rs `CodeNav::state` | Low (info) | PILLAR-4 | `State` is carried by the fact `CodeNav::state`, so PILLAR-4 allows it, but that fact has no caller outside tests (tests/common/lsp.rs `server`). The tests read a fact, not the model; no change needed for S6. Worth a line in the PR so R1 can judge whether the fact earns its place. | Note in the PR body. | no change needed |
| F3 | lsp.rs `Lsp::waiting` `#[cfg(test)]` | Info | COMP-4 | Used only by the unit tests of `Lsp` itself, which may check their own model (COMP-4); it hides no test from outside the component. | None. | no change needed |
| F4 | Cargo.toml | Info | AGENTS.md "Commits" | Neither commit bumps the version; the whole stack (ab58af5a and below) keeps 0.165.118, so this follows the convention of the stacked branch; the bump is due at the PR gate. | Bump at the PR. | no change needed |
