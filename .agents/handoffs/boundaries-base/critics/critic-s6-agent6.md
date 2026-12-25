# Critic review: agent pillar pass 6 (s6-agent6, base 817700f9, 7 commits)

The clone is `/data0/tmp-s4/critic-s6-agent6/src` at 6c1e8dad. Each mutation and each compile experiment was undone with `git apply -R`, and `git status` is empty afterwards. The patches and logs are in `/data0/tmp-s4/critic-s6-agent6/muts/`. The target has been deleted.

## Gates

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5562 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 817700f9` | pass |
| Baselines | `graph_platform_to_pillar` 146→139, `graph_core_cross_edges` 527→526. No other number changed |
| `.githooks/commit-msg`, 7 messages | pass. The user is author and committer. No `Co-Authored-By` and no AI attribution |
| Snapshots | `git diff 817700f9 HEAD -- tests/snapshots` is empty |
| Docs | `pillars.md` has 992 words by the rule of `doc_limits` (limit 1,000) and stays `draft`. The ADR 0043 addendum keeps `approved`, and its `note` says "auto-approved for the final review of the user" |
| Version | `Cargo.toml` is unchanged (0.165.118), as in the earlier stacked passes. The PR gate must bump it |

## 1. Behaviour

I compared each moved path with the base and found no change of behaviour.

- **Connection.** `connection::update` sends `Link` and `News` to the link and `Log` to the log. `said::link_said` and `log_said` map the outs one to one. In `agent::said::connection_said`:
  - `Launch`, `Send` and `Ask` become `Out::LinkAsk(Cmd::Launch|Send|Light)`. At the base all three were `LinkAsk(Cmd::Link(..))`.
  - `Find` becomes `Out::Ask(Cmd::Light(Find))`, as `Ask(Link(FindApi))` was.
  - `Log` becomes `Out::Ask(Cmd::Log)`, and `Tell` becomes `Out::Processes(Said::Tell)`, as `log_msg` did.
- **Order.** `cmd_order` now matches `Launch | Send | Light` where it matched `Link(_)`, and `Stop | Log` where it matched `Background(_) | Log(_)`. `lane::change_of` changed the same way. `background::Cmd` had only `Stop`, so the sets are equal.
- **Stop and log failure.** The background's `LogFailed` now goes through `route(Msg::Connection(log_failed))` and not straight to `log_msg`. The outs are the same.
- **Runtime.**
  - `services::agent` reads `launch()` and `into_agent()`.
  - The gate and the executor read `to_agent()`.
  - The driver reads `light().is_some_and(Light::takes_time)`, which equals the old `AskApi | CheckApi`.
  - `perform_agent::stop` and `logged` are the old `background` and `logged` with new return types.
  - `NotSent` goes through the sink as `Msg::QuestionNotSent` did.

## 2. F1: the typing per effect

I ran each experiment with `cargo check -p zendo-runtime`:

| # | What I planted | Result |
|---|---|---|
| c1 | `LogLines::failed` in the stop path | E0271 |
| c2 | `Process::log_failed` in `logged` | E0308 |
| c3 | `Process::refused` in `light` | E0308 |
| c4 | `agent::Msg` in the stop path | E0271 |
| c6 | `LightModel` through the executor's sink | E0277 (not `Owned`) |
| **c5** | **`Process::scanned(..)` returned by `stop`** | **compiles** |

`Process` holds the answers of two effects: the scan of the process watch and the stop command. So the typing is per child, not per effect, for `Process`. That is as coarse as `background::Msg` was at pass 4, so nothing is lost. But the addendum says that the constructors "build only the answers of that effect", and the commit says "each effect … has one small pillar type". Both claims are wrong for `Process` (F1 below). The addendum does record auto-approval for the final review, and the status stays `approved`.

## 3. COMP-2 and the base types

- No file under `connection/` names `crate::core::agent::` outside `connection`, nor `app` or `docs`. `Agent` routes between the connection and its other children through `said::connection_said`, `asks`, `image_said` and `processes`.
- `Launch`, `Find`, `Asked` and `Light` in `zendo-base` are plain data: derives, public fields, and one pure `takes_time`.

## 4. Mutations

Each run used the workspace without `zendo-checks`, under `timeout 600`.

| # | Mutation | Result |
|---|---|---|
| m01 | connection: `Launch` dropped | caught by 145 tests |
| m02 | connection: `Send` dropped | caught by 158 |
| m03 | log: the start lines are emptied | caught by 4 |
| m04 | log: `Tell` dropped | caught by 5 |
| m05 | link: the light-model news dropped | caught by 47 |
| m06 | core: the stop from the group never has `force` | **survives** (F2) |
| m07 | runtime: `procs::stop(pgid, !force)` | **survives**. It was already there at the base: the log text still says TERM, and a `sleep` dies either way |
| m08 | link service: the send to the agent dropped | caught by 143 |
| m09 | the gate never sees a command for the agent | caught by 5 |
| m10 | the light check always gives `None` | caught by 1 (`the check of the login runs`) |
| m11 | pass-5 m01: `Said::Answered` gives `Some(false)` | caught by the new `the_key_that_answers_the_quit_leaves_the_input` |
| m12 | pass-5 m06: `terminal_pids` is empty | caught by the new `the_scans_skip_the_terminals_of_the_user` |
| m13 | the `Process` answer dropped in `Agent::route` | caught by 18 |
| m14 | the `LogLines` answer dropped | caught by 3 |
| m15 | the stop drops its log failure | caught by 1 |

## 5. The `PartialEq` comparisons

`perform_tests` now compares:
- `[Msg::Agent(Msg::Process(p))] if *p == refused`;
- `Msg::LogLines(l) == LogLines::failed(broken_log(..))`;
- `assert_eq!(stop(..), [refused, log_failed])`.

`broken_log` gets the real `create_dir_all` error, so the file and the error text are compared exactly. This is stronger than the old `Debug` substrings, and it tells the log answer from a stop answer.

One weaker check: `wrap_tests` changed an exact match (`Msg::Link(News(ApiChecked(None)))`) into `Msg::LightModel(_)` (F5).

## 6. Visibility, doors, `cfg(test)` and `testing`

- There is no new `cfg(test)` re-export and no use of the `testing` feature. `connection.rs` has only `mod tests`. `link.rs`'s `#[cfg(test)] pub use reads::View` was already there at the base.
- No model field became public. The new pillar items are opaque answer types, plus readers on `agent::Cmd` (data of a command, not a door into a model).
- One visibility widening: `platform::perform::log_line` and `log_failure` went from private to `pub(in crate::runtime)`, so that `runtime/agent/perform_agent.rs` can call them (F3).
- `process_found`, `processes()`, `processes_open()` and `Background::list`/`open` are gone. The three `transcript_*` facts stay, as the author said.

## 7. Docs

- **ADR addendum.** It uses EARS ("Where …, shall"). The word count is fine. Its accuracy is F1.
- **`pillars.md`.** The paragraph "The groups of Agent (User, 2026-12-25)" says that the four groups are "each a component in its own folder". Only `connection` exists. The paragraph is no EARS requirement, and it states a temporary state as fact in a specification (F4).
- **Stale code docs (F5):**
  - `connection/link/cmd.rs:1-3` still names `agent::Cmd::Link` and `agent::News`. Neither exists now.
  - In `agent/mod.rs:48`, the comment "The prompt with which Claude Code goes on after a stop" now sits above `pub use answers::{..}`, not above `CONTINUE`.
  - The doc of the `running` helper in `app/leaving_tests.rs` still says "found by a step of a test with no scan", but the helper now uses a scan.

## Pass-5 findings

| Finding | Status |
|---|---|
| F1 | Closed in substance. Each runtime function returns a small type, and there is no `Option` dispatch. Left: the addendum overstates the typing (F1 below) |
| F2 | Closed, apart from the three `transcript_*` facts, which stay as the author said |
| F3 | Closed |
| F4 | Closed. m11 and m12 are caught |
| F5 | Closed for the two files. New stale docs are listed in F5 below |
| F6 | Closed. The body of 041e0908 explains it |

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | ADR 0043 addendum; body of fefb6807; `agent/answers.rs` `Process` | low | doc accuracy, ADR 0043 | `Process` carries the answers of the scan and of the stop. `stop` can return `Process::scanned(..)`, and that compiles (c5). The addendum's "only the answers of that effect" is wrong for this type | Split `Process` into a scan type and a stop type, or reword the addendum: "one type per child that the runtime answers; `Process` holds the scan and the stop" |
| F2 | `agent/processes.rs:101-103` | low | Tests (COMP-4) | m06 survives. No test at the group or root level checks that a forced stop (BG-9, the second quit or kill) reaches `Cmd::Stop { force: true }`. This pass rewrote that mapping | Add `stops(..) == [(7, true)]` to the quit flow in `leaving_tests`, or add a group test for the kill |
| F3 | `runtime/platform/perform.rs` `log_line`, `log_failure` | nit | S6 "never a wider visibility" | Private became `pub(in crate::runtime)` so that the moved dispatch can call them | Move both into `runtime/agent` with the agent log, or accept and note it in the body |
| F4 | `docs/zendo/internals/pillars.md`, the new paragraph | nit | AGENTS.md (specs hold only lasting requirements; EARS) | It says the four groups exist as components. Only the connection does | Put the plan in the milestone or the handoff, or phrase it as a requirement for the final review |
| F5 | `connection/link/cmd.rs:1-3`, `agent/mod.rs:48`, `app/leaving_tests.rs` `running`, `wrap_tests.rs` (`Msg::LightModel(_)`) | nit | doc accuracy; test strength | Stale module docs, a comment above the wrong line, and one match that became looser | Reword the docs. Compare with `PartialEq` against `LightModel::checked(None)` |

## Verdict per commit

| Commit | Verdict |
|---|---|
| ee0e6adb runtime takes link as plain data and news | accept. The behaviour is the same. `News` is replaced in fefb6807 |
| 80fb909b connection group | accept with F5 (the stale doc in `link/cmd.rs`). COMP-2 holds, it has its own tests, and m01–m05 are caught |
| fefb6807 typed answers per effect | accept with F1 (the addendum overstates `Process`), F2 and F3. c1–c4 and c6 fail to compile as they should |
| 041e0908 module docs | accept |
| 2b8916b5 pin quit key and terminal skip | accept. m11 and m12 are caught |
| bceb2905 drop test-only background reads | accept with F5 (the stale helper doc). The frame checks stand in for `processes_open` |
| 6c1e8dad pillars groups | accept with F4 |
