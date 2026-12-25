# Critic review: agent pillar pass 7 (s6-agent7, base 6c1e8dad, 6 commits)

My clone is `/data0/tmp-s4/critic-s6-agent7/src` at 34843b33. I undid each mutation and each compile experiment by restoring the file from a copy. `git status` is empty afterwards. The patches and logs are in `/data0/tmp-s4/critic-s6-agent7/muts/`, and the target has been deleted. `git log 817700f9..HEAD` shows that the 7 pass-6 commits end at 6c1e8dad, so this review covers only the 6 commits after it.

## Gates

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo nextest run --workspace` | 5573 passed, 14 skipped |
| `cargo test --doc --workspace` | pass |
| `.githooks/baseline-check.sh --base 6c1e8dad` | pass. The only number that changed is `graph_core_cross_edges`, 526→520 |
| `.githooks/commit-msg`, 6 messages | pass. The user is author and committer, with no `Co-Authored-By` line and no AI attribution |
| Snapshots | `git diff 6c1e8dad HEAD -- tests/snapshots` is empty |
| Interface | 52→50 names. Five names left: `Process`, `JobsCmd`, `RecapJob`, `RecapsCmd`, `RecapsNews`. Three came in: `Scan`, `Stop`, `RecapRead` |
| Version | `Cargo.toml` is unchanged, as in the earlier stacked passes. The PR gate must bump it |

## 1. Behaviour

I compared each moved path with the base.

- **Title turn.** At the base: `step(Titles(Typed))`, then `|| step(Titles(Next))`, both with `title_asked`. The root guard `title_waits` was `naming_off && (Typed | Next)`. Now `TitleTurn(float)` runs Typed, and runs Next only when no out of Typed is `title_asked`. `Took` follows when one out is `title_asked`. The group drops `Typed | Next` and `TitleTurn` when `naming_off` is set. The behaviour is the same.
- **Job turn.** The order is still review, then metadata, with `job_started`. One small change: the outs of the review are now routed after the metadata update, not before it. `Jobs::update` reads no state of the connection, so the result is the same.
- **`Out::Took`.** Only `TitleTurn` and `JobTurn` emit it. `work_turn` reads it, and `work_said` drops it. It never reaches the root.
- **Job outs.** `Prompt` goes to the agent and never to the root, as before. `Ended` gives `Forget`, then `Jobs(Ended)`, in the same order as the old `job_said`.
- **Recap read.** `recaps::Cmd::Input` becomes `jobs::Cmd::ReadRecap`, then `Out::ReadRecap`, then `Out::Ask(Cmd::ReadRecap)`. At the base the path was `Out::Jobs(Do)`, then `jobs_said`, then `cmds.push`. One difference: `agent_update` now pushes the command at once, before the outs that come back to the caller. `ReadRecap` is `in_order() == false`, so the order of the step does not count. The runtime's `read_recap` is the old `jobs` arm. `RecapRead::into_msg` builds `recaps::News::Input { auto, input: Box }` as before.
- **Background processes.** `background_said` maps the outs one to one. In the root, `work_said` maps `Stop` to `Cmd::Stop` and `QuitNow` to `Said::Answered`.

## 2. F1: the scan and the stop

I planted each experiment and ran `cargo check -p zendo-runtime`:

| # | What I planted | Result |
|---|---|---|
| c1 | `Scan::scanned` returned by `stop()` | E0271 |
| c2 | `Stop::refused` returned by `scan()` | E0308 |
| c3 | `Stop::refused` sent into the scan sink | E0308 |
| c4 | `Sink<agent::Stop>` for the scans | E0277 (not `Owned`) |
| c5 | `LogLines::failed` in the stop path | E0271 |
| c6 | the `Cmd::Stop` arm of `perform` chains `Scan::scanned(..).into()` | **compiles** |

The addendum says that "the function of an effect cannot return the answer of another effect". That holds for `stop()` and `scan()`. But `perform` returns `Vec<agent::Msg>`, so its arm can still wrap a wrong answer (c6). The addendum states only the rule that the arm "shall wrap it once with `From`" and does not claim that the compiler holds it. So the text is accurate. The commit body is too strong: "A stop that answers with a scan … fails to compile" (F2 below). The other part of the addendum is also correct: inside the pillar, `Scan` and `Stop` both carry `background_work::Processes`.

## 3. Mutations

I ran each mutation with `nextest --workspace --exclude zendo-checks`, under `timeout 600`.

| # | Mutation | Result |
|---|---|---|
| m01 | job turn: the metadata fallback dropped | caught by 2 |
| m02 | job turn: `Took` never sent | caught by 3 |
| m03 | title turn: the typed float ignored | caught by 7 |
| m04 | title turn: `Took` never sent (`said::took`) | caught by 4 |
| m05 | root: `work_turn` never sees `Took` | caught by 4 |
| m06 | recap read: the input dropped in `RecapRead::into_msg` | caught by 3 |
| m07 | recap read: `auto` flipped in `into_msg` | caught by 3 |
| m08 | runtime `read_recap` always answers `None` | caught by 2 |
| m09 | root: `Cmd::Stop` never has `force` (pass-6 m06) | caught by the new `a_stop_that_does_not_end_asks_the_runtime_for_the_kill` |
| m10 | group: `background_said` drops `force` | caught by 1 (the same test) |
| **m11** | **runtime: `procs::stop(pgid, !force)` (pass-6 m07)** | **survives** (F1) |
| m12 | runtime: the log word KILL/TERM flipped | caught by 2, among them the new `a_stop_by_force_writes_the_kill_signal` |
| m13 | jobs (group said): `Forget` dropped | caught by 4 |
| m14 | jobs: `Drop` keeps the job | caught by 6 |
| m15 | meta: `Next` gives nothing | caught by 4 |
| m16 | recaps: `Next` gives nothing | caught by 13 |
| m17 | reviews: `Next` gives nothing | caught by 6 |
| m18 | titles: `ripe` needs 100 lines | caught by 10 |
| m19 | background: the late stop is sent without `force` | caught by 2 |
| **m20** | **job turn: metadata before review** | **survives** (F3). The order was not tested at the base either |
| m21 | `Ended` before `Forget` | caught by 2 |

## 4. Reshaped asserts and the dropped test

- These asserts are as strong as before:
  - `mod_tests`: `[Out::Ask(Cmd::ReadRecap{auto:false,..})]`.
  - `settle_tests::reads_recap`.
  - The three matches in `jobs_tests`.
- `perform_tests::the_input_of_a_recap_answers_the_jobs` is stronger: it now uses `assert_eq!` against `RecapRead::read(true, None)`.
- `wrap_tests` is looser than before. It now checks `Msg::RecapRead(_)`, where the old test compared the content. `From` only moves the value, and m06 and m07 show that other tests cover the content path. Still, pass 7 made the `LightModel` match exact in the same function and left this one loose (F4).
- The `From<jobs::Cmd>` impl is gone, so dropping its test loses no coverage.
- The `title_asked` and `job_started` checks moved from `settle_tests` to `background_work_tests`, with one more case (`Ask`).

## 5. F3 (pass 6): the visibility of the log

The reason holds. `pub(in path)` must name an ancestor of `runtime::platform::perform`. The narrowest ancestor that also holds `runtime::agent` is `crate::runtime`. If the write moved into `perform_agent.rs`, that file would need a new item in `[user_data_writes]` of `lists-baseline.toml`, and only the user approves a new item there. The doc comments now say this.

## 6. COMP-2, doors, `cfg(test)`, `testing`

- No file of `background_work/` names `crate::core::agent::` outside `background_work`, nor `app` or `docs`. The group's public surface is `BackgroundWork`, `Msg`, `Out` and `Processes`. Everything else is `pub(in crate::core::agent)` or narrower.
- The pass adds no `cfg(test)` re-export, uses no `testing` feature, and makes no model field public. The `#[cfg(test)] Metadata::waits` method was already there at the base (a pure rename).
- `impl From<background::Msg> for background_work::Msg` exists only for the tests, as its doc says. The same impl existed at the base, on `agent::Msg`.
- Nit: the root tests (`processes_tests`, `settle_tests`, `mod_tests`, `asks_tests`, `event_tests`) now build grandchild messages, such as `work::Msg::Jobs(jobs::Msg::Start{..})`. The production code of the root does not.
- The root still reads `&Jobs` and passes `jobs::Out` and `titles::Out` up to the app. Both were there at the base, and both fit the "middle way" (reads through `pub fn`).

## 7. Docs

- **ADR 0043 addendum.** It is accurate (see section 2). It keeps `approved` with the note about auto-approval.
- **`pillars.md`.** It now names only `connection` and `background_work`, so it is accurate. But the commit says "Each pass that lands a group adds it here". That makes the paragraph a list that changes from milestone to milestone, inside a specification, and it is not EARS. The pass-6 critic gave the same reason (F5).
- **Stale code docs.** The three stale docs are fixed: `link/cmd.rs`, the comment in `mod.rs`, and the `running` helper.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|---|---|---|---|---|
| F1 | `runtime/platform/perform_tests.rs` `a_stop_by_force_writes_the_kill_signal`; body of 0a7f0222 | low | Tests; BG-9 | The new runtime test pins only the word in the log. It stops group 1, which `may_stop` refuses, so `force` never reaches `procs::stop`. m11 (`procs::stop(pgid, !force)`) survives. The body says "a mix-up of the two signals passed" before; that mix-up still passes | Add a test of `procs::stop(pgid, true)` against a child group that ignores TERM (`trap '' TERM`). Or, at the least, reword the body |
| F2 | body of b859fe8b ("A stop that answers with a scan … fails to compile") | nit | doc accuracy | The `perform` arm returns `Vec<agent::Msg>` and can chain a `Scan` into the answers of a stop. That compiles (c6). The addendum is accurate; the commit body overstates | None needed in the code. Note it in the PR text, or have the arm return a typed vector |
| F3 | `background_work.rs` `Msg::JobTurn` | low | Tests; WORK-2, NOTE-22 | Nothing pins the order "review before metadata". m20 survives. The gap is older than this pass, but this pass moved and redocumented that decision, and the brief asks for the order of the jobs | Add a group test: a review and a file without metadata wait; the `JobTurn` starts the review, and the next one asks for the metadata |
| F4 | `wrap_tests.rs` `Msg::RecapRead(_)` | nit | test strength | The match is looser than the old content match, and it is the same pattern that pass 7 fixed for `LightModel` in that function | `Msg::RecapRead(r) if r == RecapRead::read(true, None)` |
| F5 | `docs/zendo/internals/pillars.md`, "The groups of Agent" | nit | AGENTS.md (specs hold lasting requirements; EARS) | The list is accurate now, but it is meant to grow with each pass: it is a temporary state in a specification | Move the list of the groups that have landed to the milestone or the handoff, and keep the target as a requirement for the final review |

## Pass-6 findings

| Finding | Status |
|---|---|
| F1 | Closed. c1–c5 fail to compile, and the addendum is accurate. Left: a nit on the commit body (F2) |
| F2 | Closed for the core: the group test catches m09 and m10. The runtime part is only partly closed (F1) |
| F3 | Closed. The reason holds |
| F4 | Closed for accuracy. Left: a nit, the list is temporary (F5) |
| F5 | Closed |

## Verdict per commit

| Commit | Verdict |
|---|---|
| 2a785729 group the jobs, the titles and the processes | accept with F3. The behaviour is unchanged, COMP-2 holds, the group has its own tests, and every break of a child or a turn is caught |
| b859fe8b an answer type each for the scan and the stop | accept with F2. c1–c5 fail to compile, as they should |
| 0a7f0222 pin the kill | accept with F1. The core test is good; the runtime test does not pin the signal |
| 616a22be why the log is open to the runtime | accept |
| 42b812f3 pillars names only existing groups | accept with F5 |
| 34843b33 stale docs and loose match | accept with F4 |
