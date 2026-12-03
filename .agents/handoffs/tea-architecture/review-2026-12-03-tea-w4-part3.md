---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture, plan item W4.4: a81aeb57"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: W4.4, an event of the agent costs only its item

The review covers a81aeb57 (plan item W4.4). The items of a thread are a deque with places
(`Items`, `fronts`), and an index kept with each change answers the lookups of the transcript
(`items_index.rs`). The index gave the answers of a walk of all items in every sequence that the
review drove, the screens are the screens of the parent, and the release numbers of the commit
message hold. No defect of the index, the places, the stamps or the view was found. One rule of the
conversation for the names depends on whether the thread was empty at `/clear`, and there a user
can get a name later and from fewer messages than at the parent (W44-1). One walk per draw remains
(W44-2). Four reads of the change have no test that fails without them (W44-3, W44-4).

## Scope

Reviewed: the diff of a81aeb57 in `src/core/shared/items.rs`, `items_index.rs`,
`src/core/transcript.rs`, `transcript_tools.rs`, `transcript_ask.rs`, `transcript_cli.rs`,
`transcript/thread.rs`, `src/core/names.rs`, `src/core/work/names.rs`,
`src/core/app/background.rs`, `questions.rs`, `spec.rs`, `shown.rs`, `shown_held.rs`,
`src/core/ui/thread_rows.rs`, and the new and changed tests. The review checked them against
BUDGET-1, ACT-1, ACT-4, BG-1, CLAUDE-6, NAMES-1, NAMES-4 and VIEW-6, and against `AGENTS.md`.

Not reviewed: W4.5 (the open with a replay, the first draw).

The probes ran in two clones, at a81aeb57 and at its parent (`/data0/tmp/critic-s0-w44/zendo` and
`parent`), and they are not in the repository.

Probes that found no defect:

- The index against a walk: the property test `the_index_answers_as_a_walk_of_the_items` with 40
  more seeds (10,240 cases; tool IDs reused across and inside items, inserts at the front and in
  the middle, a result before a call, questions answered, runs closed, `/clear` marks). No
  difference.
- The screens at both commits (`critic_screens_of_events` in `thread_probe_tests.rs`, the same
  code in both clones; 300 items, 160 by 48). The steps: a tool call; two runs open with a message
  between them; a resumed session with runs open; the clocks 3.3 s later; a result; the end of the
  turn with a run open; three page ups; a resumed session while scrolled; a page down; a question
  with two replay chunks before it; width 120; a resumed session there; the width back; 200 page
  ups. The text of all 15 screens is equal at both commits.
- The rows of the view after items went in front (`critic_fronts_across_widths_themes_and_log` in
  `thread_tests.rs`): caches of two widths and two themes made before the first front item, three
  resumed lines, 1,029 chunks between them (the log of changes overflows), a run that runs, and
  draws 5.3 s and 9.3 s later. All rows are the rows of `reference`.
- The release probe, three runs at each commit (the parent with the same events added to its
  probe): a resumed session with its draw 0.90 to 1.23 ms at the parent and 0.34 to 0.55 ms at the
  commit; a tool call 0.48 to 0.60 ms and 0.35 to 0.60 ms. A draw with no change takes 0.33 ms, so
  the events now cost about a draw. Each event walks 0 or 1 item. The claimed numbers hold within
  the noise of the machine.
- Mutations that the tests catch (17 of 25, the 4 others in W44-3 and W44-4): the mark moved by an insert at its place; the size
  counted from after the mark; a change that keeps the old facts; a stamp of 0 for a front item;
  `changed_since` without `fronts`; a blank agent message that counts; commands of any kind; a
  front insert that moves all items; the first item of a tool ID in place of the last; an append
  that keeps the size; `running` ignored in `exec_step`; the conversation with its first message
  twice; the clocks not moved by a front item; the sums of a front item without its empty row; no
  `render_fronts`; `Kept::fronts` not updated.
- Mutations that pass all tests and change nothing: `agents(from, 1)` in `Items::told` (the places
  rise, so only the first agent message can decide; the `2` is not needed); a cache of the view
  that starts over with `fronts` 0 (the front items render first, and the log then names the
  first item after them, so each item renders once); no clocks for front
  items (a front item is never a run of tools); the `last` flag of a front item; `iter_from`
  without its count of walked items (no walk test depends on it).

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| W44-1 | low      | `src/core/shared/items.rs:131`, `src/core/shared/items_index.rs:128` | After `/clear`, a replay chunk that goes before the question that waits is in the conversation for the names when another item is before it, and out of it when the question is the first item. In the second case the user gets the name later than at the parent, and from a conversation without the replayed messages. | NAMES-1, NAMES-4 | fixed (2d7eff36) |
| W44-2 | low      | `src/core/ui/steps.rs:24` | `running_step` walks the items back to the last question of the user on each draw of a turn that runs. A draw with no change walks 2,001 items in a turn of 2,000 items. | BUDGET-1 | fixed (2d7eff36) |
| W44-3 | low      | `src/core/app/questions.rs:9`, `src/core/transcript.rs:225`, `src/core/app/spec.rs:78` | No test fails when `asking` gives an answered question, when a replay ignores the question that waits, or when `free_session` ignores the questions of the user. The commit moved all three reads to the index. | ACT-4, CLAUDE-6, SPEC-9 | fixed (2d7eff36) |
| W44-4 | low      | `src/core/transcript.rs:239` | No test fails when the end of a turn closes only the first open run. No test has two open runs at the end of a turn. | ACT-1 | fixed (2d7eff36) |
| W44-5 | low      | `src/core/ui/steps.rs:27` | No test fails when `running_step` gives the first step of its run that has not ended, in place of the last. The status line then names another step while two steps of one run run. The read is older than 2d7eff36, which wrote the function again around it. | ACT-1 | fixed (617f14c8) |

### W44-1: the conversation after `/clear` depends on the place of the waiting question

The settled point: yes, a user can see a different name than at the parent, in one flow.

The flow is real. `/clear` in Claude Code of an agent session keeps the ID of the new Claude session
(`claude_session_started`) and marks the conversation (`Msg::Started { clear: true }`). The next
question from the chat of that session goes with `known` (`send`, `Out::Prompt`), so
`open_session` loads that Claude session: its messages come as replay chunks before the question
that waits, and then the line "resumed the earlier thread" goes in front.

`Items::insert` treats the two places differently. In the middle, an item that takes the place of
the mark stays in the conversation (`Index::inserted` moves only a mark after the place). At the
front, the item gets the place before the mark and is out.

Probe `critic_names_probe` in `transcript_tests.rs`, both clones:

| Case | Parent | a81aeb57 |
| ---- | ------ | -------- |
| A: `/clear` on an empty thread, a question, a replay chunk | `told` 37 while busy; conversation: the replayed answer, the question | `told` none; conversation: the question only |
| B: one item, `/clear`, a question, a replay chunk | `told` 37; both messages | the same as the parent |
| C: a turn, `/clear`, a resumed line, a new turn | conversation with "old answer" from before the `/clear` | the new turn only |

In A the parent asks for a name at once, from the replayed messages of the new Claude session. The
commit asks only after the first complete answer of the new turn, and the question for the name
has no replayed message. The name comes later and can be another word. Thread A is empty at
`/clear` when zendo showed no message of that session before it. In C the commit corrects the
parent: the parent kept `name_from` while the resumed line moved every item, so the last message
before the `/clear` went into the name. That change is for the better.

Suggested fix: give one rule. When the mark is at the place of the first item, an item that goes in
front stays in the conversation (move the mark to its place and count its size), as the insert in
the middle does. The resumed line has no content for a name, so only replay chunks change. Add
cases A and B as a test of NAMES-1 and NAMES-4, and make the oracle of the property test follow the
same rule.

### W44-2: the status line walks the turn on each draw

`status_line` runs on each draw while a turn runs. With no question that waits, `running_step`
walks the items from the end to the last question of the user and reads each run of tools.

Probe `critic_a_draw_in_a_long_turn_walks_no_items` in `thread_probe_tests.rs`: a question and
2,000 items of one turn (runs that ended and messages); a second draw with no change walks 2,001
items. The parent has the same walk; the commit removed the other walks and kept this one. The
index has what the read needs.

Suggested fix: answer from the index: the last run with a step that has not ended (a set of the
places of such runs, kept as `open` is), bounded by `last_user`. Add the read to
`an_event_of_the_agent_walks_a_bounded_number_of_items`.

### W44-3: three reads of the index have no test

Each mutation passes all 1,846 tests: (a) `asking` without `.filter(|a| !a.done)`, so an answered
question still waits (the status line says "waits for your answer", and the keys of the question
stay); (b) `replay` with no waiting question, so replay chunks go after the question that waits;
(c) `free_session` without `last_user`, so a session that got a question counts as free for a
specification. `an_event_of_the_agent_visits_only_its_items` compares the rows of a replay with a
walk of the same items, so it cannot see their order.

Suggested fix: a test of each: `asking` is none after the answer (ACT-4); the items after a
question and a replay are the replay, then the question (CLAUDE-6); `free_session` skips a session
with a question and no turn (SPEC-9).

### W44-4: the end of a turn with two open runs has no test

`turn_end` closes each run of `open_tools`. With `.take(1)` all tests pass. Two open runs come when
an item goes between them without `Thread::push` (a replay chunk in the middle), so the case is
rare; the loop is still the only code that closes them.

Suggested fix: a test with a run, a replay chunk after it, a second run, and the end of the turn;
both runs shall have their time.

### W44-5: the step of the status line in a run with two steps that run has no test

Found in the fix review of 2d7eff36. Mutation: `uses.iter().find(...)` in place of `uses.iter().rev().find(...)` in `running_step`. All 1,854 tests pass. The tests of the status line have one step that runs, and the property test of the index compares the run, not the step.

Suggested fix: a test with a run of two steps that run; the status line names the second. After the second ends, it names the first.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| W44-1 | 2d7eff36: `Index::fronted`: an item that goes before the first item moves the start of the conversation to its place, when the conversation starts at the first item. The oracle of the property test follows the rule. New test `the_replay_after_a_clear_is_in_the_conversation_for_the_name`. | a critic with a new context that did not write the fix | accepted | Probe `critic_names_probe`: A gives `told` 37 while busy and both messages, as a81aeb57~1; B and C as before the fix. `critic_fx_names_probe`, 14 flows at a81aeb57~1, at the parent and at the fix (`/clear` once and twice, on an empty thread and after a turn, replay chunks of the user and of the agent, one to three resumed lines, in several orders): the fix equals a81aeb57~1 in 10 flows, in `told` and in the conversation. In the other 4 (C, G, J, M) a81aeb57~1 had a message from before the `/clear` in the conversation, and the fix has none. The parent differed from a81aeb57~1 in A, E and H. Without the call of `fronted`, and with a move of any mark, the new test and the property test fail. The property test passes with 40 more seeds. Seen, older than the fix and equal at all three commits: a replay chunk of the agent joins an agent message that stands before the question that waits, also one from before the `/clear` (`replay` in `transcript.rs`). |
| W44-2 | 2d7eff36: the index keeps the runs with a step that has not ended (`stepping`); `Items::running_run` gives the last of them after the last question of the user, and `running_step` reads that item. The property test compares `running_run` with a walk. New test `the_status_line_of_a_long_turn_walks_no_items`. | a critic with a new context that did not write the fix | accepted | Probe `critic_a_draw_in_a_long_turn_walks_no_items`: 0 items walked, 2,001 at the parent. Release: 10 draws of a turn of 20,000 items take 2.4 to 2.5 ms and walk 0 items. `critic_fx_running_run_is_the_walk`: 3,000 random flows of messages (questions, tool calls with 6 IDs that start and end in any order, text, replay chunks, ends of a turn also cancelled, resumed sessions, `/clear`), 73,966 checks, 21,357 of them with a step that runs: the run and the step are those of the walk of the parent. The 15 screens of `critic_screens_of_events` equal the parent and a81aeb57~1. Tests fail with the first run in place of the last, with no bound by the question of the user, with `stepping` equal to `open`, and with no update of the set. New: W44-5. |
| W44-3 | 2d7eff36: asserts of `asking` before and after the answer in `the_question_of_the_agent_takes_the_choices_of_the_user` (ACT-4); `a_replay_goes_before_the_question_that_waits` (CLAUDE-6); `a_session_with_a_question_is_not_free` (SPEC-9). | a critic with a new context that did not write the fix | accepted | Each of the three mutations of the finding now fails: `asking` with an answered question fails the first test, a replay that ignores the question that waits fails the second and the test of W44-1, and `free_session` without `last_user` fails the third. |
| W44-4 | 2d7eff36: `the_end_of_a_turn_times_each_open_run` (ACT-1): a run, a replay chunk, a second run, and the end of the turn. | a critic with a new context that did not write the fix | accepted | With `.take(1)` in `turn_end` the test fails: one run has its time, not two. |
| W44-5 | 617f14c8 (tests only): `the_status_line_names_the_last_step_that_runs` in `thread_tests.rs` (ACT-1): a run with two steps that run; the status line names the second, and the first after the second ends. | a critic with a new context that did not write the fix | accepted | With `find` in place of `rev().find` in `running_step` the test fails, and no other test does. At 617f14c8: `cargo clippy --all-targets -- -D warnings` gives no warning, `cargo nextest run` passes 1,856 tests with 6 skipped, and `cargo test --doc` passes. |

## Checks run

At a81aeb57 in a clone, with its own target folders (`/data0` had 220 to 268 GB free):

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1,846 tests passed, 4 skipped.
- `cargo test --doc`: passed (no doc tests).
- `cargo test --release --lib thread_probe -- --ignored --nocapture`: three runs at each commit,
  the numbers above.
- 25 mutations with the library tests; the 4 of W44-3 and W44-4 and the cache that starts over
  again with the full `cargo nextest run`, where they pass all tests. 17 fail 1 to 4 tests; 5 pass
  and change nothing.
- Probes: `critic_screens_of_events` (both commits, equal), `critic_names_probe` (both commits,
  W44-1), `critic_fronts_across_widths_themes_and_log` (passes),
  `critic_a_draw_in_a_long_turn_walks_no_items` (fails, W44-2), the property test of the index with
  `PROPTEST_SEED` 1 to 40 (passes).

The fix review of 2d7eff36 (W44-1 to W44-4), in clones with their own target folders:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run`: 1,854 tests passed,
  6 skipped. `cargo test --doc`: passed.
- 11 mutations of `items.rs`, `items_index.rs`, `steps.rs`, `transcript.rs`, `questions.rs` and
  `spec.rs`, each with the full `cargo nextest run`. Ten fail 1 to 4 tests. One passes: the first
  step of the run in `running_step` (W44-5).
- Probes: `critic_names_probe` and `critic_fx_names_probe` (a81aeb57~1, the parent, the fix),
  `critic_screens_of_events` (equal at all three), `critic_a_draw_in_a_long_turn_walks_no_items`
  (passes; fails at the parent), `critic_fronts_across_widths_themes_and_log` (passes),
  `critic_fx_running_run_is_the_walk` (passes), the property test of the index with
  `PROPTEST_SEED` 1 to 40 (passes), and `thread_probe` in release.
