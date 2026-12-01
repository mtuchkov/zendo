---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 5 (slice S10, the work of the agent): the commits of 41d2413..d129dca (76a9f38 the session names, 216dae2 the titles of new notes, d129dca the title and front matter of a document), and the fixes in 4f0d30c"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 5 of the move to The Elm Architecture

The review covers the three parts of the work of the agent that became components in S10: the
names of the agent sessions (`src/core/names.rs`), the titles of new notes in the float
(`src/core/titles.rs`) and the title and front matter that the agent adds after write mode
(`src/core/meta.rs`). The code of each part was compared line by line with the code at 41d2413.
The names keep their behaviour: one question per tick for the first session that is due, the
record of the question before the prompt, the taken names, the API or the throwaway session, the
check that the Claude session is still open, the time of `name_at`, and the return value of
`name_tick` that gates `recap_tick`. The metadata keep their behaviour: the file waits once, the
agent starts at the first wait, `Next` counts as taken also when the file needs nothing any more,
the same path, text and flash. The titles keep the order of the questions, the `Gone` result that
gates `recap_tick`, the path of the answer (float, file, rename or not), the spec mark and the
closed floats that follow a move. One behaviour changed: the close of a float no longer starts
the agent, because the component never sends `Out::Waits`; when the agent is down, the title of
the closed note waits until something else starts the agent.

## Scope

Reviewed: the diff of `41d2413..d129dca` in `src/core` and `tests`, the S10 entries of
`.agents/handoffs/tea-architecture/progress.md`, COMP-1 to COMP-11 in
`docs/zendo/internals/components.md`, FLOAT-17 to FLOAT-23 in `docs/zendo/float-title.md`,
NOTE-22 and NOTE-23 in `docs/zendo/write.md`.

Not reviewed: a run of the TUI in a real terminal; the answers of a real name model.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S10-9  | medium | `src/core/titles.rs:70`, `:112`; `src/core/work/title.rs:21` | `titles::Out::Waits` is never sent: `Titles::closed` queues the question and returns nothing, so the `ensure_agent` of `titles_msg` is dead code. At 41d2413 `title_on_close` started the agent when no API was ready. `recap_tick` starts it later only while `link.down()` is none and no API check is pending, so after the agent went down the closed note gets no title. | FLOAT-19 | fixed |
| S10-10 | low | `src/core/work/title.rs:43`, `:67`, `:117` | The titles of the open float stay outside the component: the parent sets `fl.title.asked` and `fl.title.agent` of `Titling` (a type of the titles component) in the float model directly, and the decision "ripe, no title, not asked" (`live_title`) stays in the parent. The component covers only the closed floats. | COMP-1, COMP-11 | fixed |
| S10-11 | low | `src/core/titles_tests.rs:52`, `src/core/names_tests.rs:68` | The component tests do not check `titles::Msg::Moved` (the closed float that follows a move, which 216dae2 took out of `Writer::moved`), and do not check `Out::Waits`. The names test does not check that a new question replaces the size of the last one, which the removed `the_last_question_for_a_name_is_kept` checked. | COMP-4 | fixed |
| S10-12 | low | `src/core/meta_tests.rs:3`, `:19` | The tests of the metadata name only COMP-4; they name no requirement of the feature, although NOTE-22 and NOTE-23 state it. The old test (`a_file_waits_once_for_its_meta`) named only ADR 0008. | NOTE-22, NOTE-23 | fixed |
| S10-13 | low | `src/core/names.rs:8` | The names component takes `&[crate::app::Item]` in `told` and `conversation`, the item type of the threads model, so it names a type of a sibling. | COMP-2 | skipped |
| S10-14 | low | `src/core/work/names.rs` (`ask_name`) | `ask_name` indexes `app.threads[&session_key(n)]` and `t.items[t.name_from..]`, where the code at 41d2413 used `get(..)?`. It is safe only while `Out::Ask` comes in the same call as the `Check` that `name_tick` built; a later sender of `Msg::Check` can make it panic. | - | fixed |

### S10-9: the close of a float does not start the agent

At 41d2413 `title_on_close` ran `ensure_agent` when the question was queued and no API was ready,
also when the agent was down. At d129dca `Titles::update(Msg::Closed { .. })` returns no `Out`,
and the only other start is the check in `recap_tick` (`src/core/work/recap.rs:71`), which skips
a down agent on purpose and skips while the API check is pending.

Proof: an experiment test in a copy (`tests/float.rs`): `alt-n`, type one line,
`a.link.disconnect("gone")`, `esc`, then `assert!(a.link.running())`. It passes at 41d2413 and
fails at d129dca. The pending API check is a smaller difference: the title then waits for the
check and goes through the API when one is ready, which NAMES-15 prefers.

Suggested fix: let `Titles::closed` return `vec![Out::Waits]` when it queues a question (not when
`quiet`), as `Metadata` does for `Msg::Ask`, and add the assertion to
`a_closed_float_waits_for_its_title`. If the start after a down agent is not wanted, remove
`Out::Waits` and its arms instead, and record the decision.

### S10-10: the open float keeps its titling in the parent

Suggested fix: move `Titling` into the titles model by the `opened` time of the float, or send
messages (`Msg::Asked { opened }`, `Msg::AgentTitle { opened, title, body }`) and let the
component decide `live_title` from the text that the parent gives. If this waits for the writer
component, record it in the plan.

### S10-11: tests of the moved decisions

Suggested fix: add to `titles_tests.rs` a test that closes two floats, sends
`Msg::Moved { old, new }` for one, and checks `closed_note` of both and the `Out::Ask` path after
`Next`; assert `Out::Waits` in `a_closed_float_waits_for_its_title` (with S10-9); in
`the_names_ask_when_a_question_is_due` assert `names.asked("s").map(|a| a.size)` after the second
question.

### S10-12: the metadata tests name no feature requirement

Suggested fix: name NOTE-22 and NOTE-23 in the comments of both tests of `meta_tests.rs`, and
lower the gap count of `tests/traceability-baseline.toml` if the check counts it.

### S10-13: the names component names the thread item

Suggested fix: give the component the messages as `(&str kind, &str text)` pairs or as a small
type of its own that the parent builds from the thread, or record the exception with S10-4 (the
models of the agent group move with the agent parent).

### S10-14: a panic path in `ask_name`

Suggested fix: keep the `get(..)?` form (return when the thread or the slice is gone), or carry
the conversation text in `Out::Ask`, so `ask_name` does not read the thread again.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S10-9  | 4f0d30c | a critic with a new context that did not write the fix | accepted | `Titles::closed` returns `Out::Waits` when it queues a question and not when `quiet`; the parent starts the agent where no API is ready, as at 41d2413. The experiment of the review is now `closing_the_float_starts_the_agent_for_its_title` (FLOAT-19) and passes; `a_closed_float_waits_for_its_title` asserts `[Out::Waits]`. |
| S10-10 | 4f0d30c | a critic with a new context that did not write the fix | accepted | `Float.title` is gone; `Titles.float` keeps the `Titling` by `opened`. `Msg::Typed` gives `Out::AskFloat` once per float (`live`: ripe, no title, not asked); `Msg::Answer { float }` runs `with_title` on the text of the open float, records the title of the agent and its body, and gives `Out::IntoFloat { title, text }`; `Msg::Closed` takes the title of the agent from the component. Compared with d129dca: the first question, its return value in `title_tick` and `wants_title`, the answer that changes nothing (no save, no record), the cursor shift, the rename and the old title at the close are the same. A float that closes without a file leaves a stale entry, which the `opened` filter makes harmless. Test `the_open_float_asks_once_and_the_close_asks_again`. |
| S10-11 | 4f0d30c | a critic with a new context that did not write the fix | accepted | `a_closed_float_waits_for_its_title` asserts `Out::Waits` and the closed note that follows `Msg::Moved` both ways; `the_names_ask_when_a_question_is_due` asserts `names.asked("s")` after the first question. |
| S10-12 | 4f0d30c | a critic with a new context that did not write the fix | accepted | Both tests of `meta_tests.rs` name NOTE-22 and NOTE-23. |
| S10-14 | 4f0d30c | a critic with a new context that did not write the fix | accepted | `ask_name` returns when the thread is gone; a `name_from` past the end gives an empty conversation instead of a panic. The question is then recorded and sent with no messages, but no path reaches that case. |

## Checks run

In a clone at d129dca: `cargo clippy --all-targets -- -D warnings` passes;
`cargo nextest run`: 1418 tests run, 1418 passed, 3 skipped; `cargo test --doc` passes. Files of
the range are at most 298 lines (`src/core/app/mod.rs`). No commit message of the range names an
AI tool. The experiment test of S10-9 passes at 41d2413 and fails at d129dca.

In a new clone at 4f0d30c: `cargo clippy --all-targets -- -D warnings` passes;
`cargo nextest run`: 1420 tests run, 1420 passed, 3 skipped; `cargo test --doc` passes.
`src/core/titles.rs` has 219 lines, `src/core/work/title.rs` 144.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S10-13 | `Item` is the data of a thread; the names read it as input and never change it, and the type moves with the threads model when the agent parent groups them. | the S10 entries of `.agents/handoffs/tea-architecture/progress.md`, with S10-4 |
