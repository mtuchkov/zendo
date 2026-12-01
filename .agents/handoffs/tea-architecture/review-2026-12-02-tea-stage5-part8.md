---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 8 (slice S10): a0d9168 (the view of the chat pane by messages), f1667b2 (the terminals by messages), 5810431 (the jobs of the agent as a component of its group)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 8 of the move to The Elm Architecture

The review covers `ChatView::update` (a0d9168), the terminals component `terms_io` with the links
of the agent group and the root (f1667b2), and the `Jobs` component in the agent group (5810431).
Each commit was compared line by line with its parent. a0d9168 keeps the behaviour: the drag still
sets the `free` flag before it moves the selection, the edge scroll and the click do what they did,
and the `Unused` path calls the same actions for the same keys. 5810431 keeps the behaviour: the
Forget of a throwaway session still goes only when a job existed, `recap_input` reads `free` from
the same job slot, and `agent_step` gives `recap_tick` the same values as `review_msg` and
`meta_msg`. `Finished` is still read in `attention_tick`, and the Forget and the Remove of an ended
session still come before the reopen and the flash. f1667b2 changes one order, with two effects:
the root now gets the start of a Claude session only after the group has put all the messages of
the tick into the thread and removed the threads of the ended sessions. Two experiment tests pass
at a0d9168 and fail at f1667b2. The new component tests do not check the decisions that moved, and
four mutations of those decisions pass all 1435 tests.

## Scope

Reviewed: `git show a0d9168`, `git show f1667b2`, `git show 5810431` (each against its parent), the
S10 entries of `.agents/handoffs/tea-architecture/progress.md`, COMP-1 to COMP-11 in
`docs/zendo/internals/components.md`, the commit messages (checked with `.githooks/commit-msg`) and
the versions (0.139.21, 0.139.22, 0.139.24). The test move `threads_tests` to `chat_view_tests`
of 9a10e08 was checked for lost tests: all five tests moved.

Not reviewed: da073ce and dca5f22, except as the base of 5810431; a run of the TUI in a real
terminal; a run with a real Claude Code session.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S10-27 | medium | `src/core/agent.rs:107`; `src/core/app/cli.rs:175` | The group puts the messages of Claude Code into the thread at once, but gives the start of a Claude session (`Message::Session`) to the root, which handles it after them. After a `/clear`, `Started` sets `name_from` after the texts of the new conversation that came in the same tick, so these texts do not count for the name. Before f1667b2, `Started` came first, as the inbox orders them (`a_clear_moves_to_the_new_transcript`). | NAMES-1, NAMES-4, CLIMSG-10 | fixed |
| S10-28 | medium | `src/core/agent.rs:111`; `src/core/app/cli.rs:175` | When a Claude session starts and its Claude Code session ends in one tick, the group removes the thread first, and then the root's `claude_session_started` sends `Started`, which makes the thread again with `session: Some(id)`. The reopen (`Transcript::Open`) then sees a session and does not ask the agent, so the chat does not show the messages of Claude Code. Before f1667b2, `Started` came before the Remove, and the reopen asked the agent. | SESSIONS-13 | fixed |
| S10-29 | low | `src/core/app/mouse.rs:266`; `src/core/app/terms.rs:147-212`; 24 files of `tests/` | The wheel over a terminal in the chat pane still calls `app.agent.cli.scroll` directly. The mutators of `Terminals` (`open`, `write`, `paste`, `resize`, `touch`, `stop_all`, the fields `pressed` and `quit_asked`) stay `pub`. 94 calls in `tests/` (mostly `a.agent.cli.stop_all()`, also `write`) go past `Agent::update`. The commit says that the terminals change through their messages, except at construction. | COMP-11 | fixed |
| S10-30 | low | `src/core/agent.rs:90`, `:96`; `src/core/terms_io.rs:61` | Two components change one model: `Terminals::choose` (`Msg::Terms`) and `terms_io::update` (`Msg::TermIo`) both work on `Agent.cli`. | COMP-1 | no change needed |
| S10-31 | low | `src/core/work/recap.rs:130-131`; `src/core/app/events.rs:91` | The end of a job goes from the jobs through the root to the link: `Out::Ended` reaches `job_ended`, which sends the Forget of the throwaway session to the link. Both are children of `Agent`, and `Agent::io_said` already does the same link (Forget of an ended session) inside the group. | COMP-7, COMP-8 | fixed |
| S10-32 | low | `src/core/app/events.rs:79`; `src/core/app/transcript_keys.rs:16` | `agent_step` drops `Out::View` without a word, so `ViewOut::Unused` reaches only a caller that calls `agent.update` itself. `key_transcript` does so, and it drops every other out of that call. Today `Msg::View` gives no other outs. A later `agent_msg(View(Key))`, or a new out of the view, is lost without an error. | COMP-3 | fixed |
| S10-33 | medium | `src/core/terms_io_tests.rs:12`; `src/core/agent_tests.rs` | No test checks the decisions that f1667b2 moved. `the_terminals_change_by_their_messages` checks only that `Tick` and `Finished` give nothing without news. No test gives `Tick` with messages and ends and checks the order, or `Agent::io_said`. With the Forget of an ended session removed from `io_said`, all 1435 tests pass. The same mutation in `cli_tick` passed at a0d9168 too. Such tests would have caught S10-27 and S10-28. | COMP-4, SESSIONS-13 | fixed |
| S10-34 | low | `src/core/app/chat_view_tests.rs:82` | `the_view_changes_by_its_messages` names PANES-50, but it sends no `Drag` and no `EdgeScroll`. If `Drag` drops its `free` flag, all tests pass, at a0d9168 and at its parent. | COMP-4, PANES-50 | fixed |
| S10-35 | low | `src/core/jobs_tests.rs`; `src/core/work/recap.rs:91` | The jobs tests do not send `Reviews` or `Meta`. The values that gate `recap_tick` have no test: with `reviews_said` or `meta_said` returning `false` (through `jobs_said`), all 1435 tests pass. The same mutations of `review_msg` and `meta_msg` passed at da073ce too. | COMP-4, WORK-2 | fixed |
| S10-36 | low | `src/core/jobs_tests.rs:42` | The moved `the_input_of_a_recap_holds_the_work` checks less: `work_tests` compared the whole `Out::Read { candidates: vec![("a.md", None)], .. }`. The new test checks only `candidates[0].0`, so an extra candidate or a hash would pass. | WORK-9 | fixed |

### S10-27: the start of a Claude session comes after its texts

Experiment (unit test in `src/core/ui/screen_tests.rs`): a thread of session 0 with one item, then
`Msg::Terms(News { messages: [(0, Session { id: "s2", clear: true }), (0, Text("In the new."))] })`.
At a0d9168 `name_from` is 1. At f1667b2 it is 2, so the text of the new conversation is not in
`items[name_from..]`, which `names.rs:101` and `:112` read for the name.

Suggested fix: keep the order of the tick in the group. In `Agent::io_said`, route
`Transcript::Started` for a `Message::Session` at its place, as the other messages go, and give the
root only the state part (the saved session ID and the name). Drop the `Started` from
`claude_session_started`, but keep its check that the ID is new. Keep the experiment as a test.

### S10-28: a session that starts and ends in one tick is not opened again

Experiment: the chat pane shown (`ViewMsg::Show`), then
`News { messages: [(0, Session { id: "s3", clear: false })], ended: [0] }`. At a0d9168 the thread
after the tick has `opened: true, session: None`: the reopen asked the agent. At f1667b2 it has
`opened: false, session: Some("s3")`: no `Cmd::Open`. A second experiment also shows that the
thread of the ended session stays at f1667b2 and is gone at a0d9168.

Suggested fix: the same fix as S10-27. With `Started` routed in order inside the group, the Remove
comes after it again. Add the experiment as a test of SESSIONS-13.

### S10-29: direct changes of the terminals remain

Suggested fix: send `TermIo(Scroll { n, up })` in `mouse.rs:266`. Make the mutators of `Terminals`
`pub(crate)` or private, as a0d9168 did for the view. Change the tests to `agent_msg(TermIo(..))`,
for example with a helper `stop_all(&mut a)`. Or name the exception in the commit and the handoff.

### S10-30: one model, two components

Suggested fix: make one component of the terminals: move `choose` into `terms_io` as a group of
its messages, or give the choice its own model. Or record in the handoff why the two share
`Terminals`.

### S10-31: the Forget of a job goes through the root

Suggested fix: in `Agent::route`, handle `jobs::Out::Ended` in a `jobs_said` of the group. It
sends the Forget to the link and passes `Out::Jobs(Ended)` to the root for the rest.

### S10-32: a dropped out of the view

Suggested fix: give `ViewOut::Unused` the action, and let `agent_step` handle it: it calls the
root action of `key_transcript` (copy, add to the chat, open the step). `key_transcript` then
sends `agent_msg` like every other caller. Or make `agent_step` return the outs that it does not
handle, so that a dropped out shows in the type.

### S10-33: the decisions of the terminals have no test

Suggested fix: add a test of `terms_io::update` with news that has messages, an end and a finished
turn. It checks that `Tick` gives the messages before the ends and that `Finished` gives
`Out::Finished`. Add a test in `agent_tests.rs` of `Agent::update(TermIo(..))`: a message goes into
the thread, an end sends a Forget and removes the thread, the end of a shell gives nothing, and a
Session message keeps its order (S10-27).

### S10-34: the drag of the view is not tested

Suggested fix: in `the_view_changes_by_its_messages`, send `Drag { free: true, .. }` and
`EdgeScroll`, and check the selection and the `free` flag of the transcript. Or drop PANES-50 from
the comment.

### S10-35: the gate of the recap tick has no test

Suggested fix: add a test that sends `Jobs(Reviews(Next))` with a review that waits, and
`Jobs(Meta(Next))` with a file that waits, through `agent_step`, and checks that it returns `true`
and that `recap_tick` then starts no recap.

### S10-36: a weaker check after the move

Suggested fix: compare the whole out again:
`[Out::Recaps(recaps::Out::Read { candidates, auto: false })] if *candidates == vec![("a.md".into(), None)]`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S10-27 | a1722b3 | a critic with a new context | accepted | `cli::io_said` takes the outs of `terms_io` in their order again. That is the order of `cli_tick` at a0d9168: each message, the session start among them, then the ends. `a_clear_and_its_text_in_one_tick_name_the_new_conversation` fails when the messages of a tick are reversed. |
| S10-28 | a1722b3 | a critic with a new context | accepted | The Forget and Remove, then the reopen and the flash, are back in the root after the messages. `a_start_and_an_end_in_one_tick_open_the_session_again` fails when `Tick` gives the ends before the messages. |
| S10-29 | a1722b3 | a critic with a new context | accepted | `mouse.rs` sends `TermIo(Scroll)`. The 94 calls in `tests/` and the `pub` mutators of `Terminals` stay until S12, where the Driver loses `DerefMut`. The handoff should say so: it now says only "S10-29 fixed". |
| S10-30 | none | a critic with a new context | accepted | `no change needed`: one model with two concerns, the choice of a terminal and its I/O. The composer has the same split. |
| S10-31 | a1722b3 | a critic with a new context | accepted | `Agent::job_said` sends the Forget before the root gets `Out::Ended`, so the order of `job_ended` at the parent stays. No test checks this Forget; see S10-33. |
| S10-32 | a1722b3 | a critic with a new context | accepted | `key_transcript` gives all outs to `agent_said` and reads `Unused` itself. `agent_said` still drops `Out::View`, but a comment names the one reader. |
| S10-33 | a1722b3 | a critic with a new context | rejected | The two tests check the order of one tick. Two mutations still pass all 1443 tests: no Forget of an ended session in `cli::io_said:183`, and no Forget of a job in `Agent::job_said`. Add a check of each Forget, for example on a link that runs (`LinkMsg::Start`, then `take_out`). |
| S10-34 | a1722b3 | a critic with a new context | rejected | The test sends `Drag { free: true }` but checks only the cursor, which `free` does not change. With `set_free` removed from `Drag`, all 1443 tests pass. `free` shows in `Transcript::table()`: drag in a box table with `free: true` and check `table()` is `None`, and with `free: false` that it is `Some`. |
| S10-35 | a1722b3 | a critic with a new context | rejected | `a_job_that_starts_counts_as_asked` checks the values of `reviews_said` and `meta_said`; a mutation of `reviews_said` now fails it. The mutation of the finding is still alive: if `jobs_said` drops the value of `Out::Reviews` (`{ reviews_said(..); }`), all 1443 tests pass. Check the whole path: `agent_step(app, Jobs(Reviews(Next)))` with a review that waits returns `true`. |
| S10-36 | a1722b3 | a critic with a new context | accepted | The test compares all the candidates: `*candidates == [("a.md", None)]`. |
| S10-33 | f4335a0 | a critic with a new context | accepted | `an_ended_session_goes_at_the_agent` fails without the Forget in `cli::io_said`. `a_job_that_ended_forgets_its_session` fails without the Forget in `Agent::job_said`. |
| S10-34 | f4335a0 | a critic with a new context | accepted | `a_free_drag_in_a_table_selects_chars` fails when `Drag` drops `free`. |
| S10-35 | f4335a0 | a critic with a new context | rejected | `a_review_that_waits_starts_on_the_tick` fails when `jobs_said` drops the value of `Out::Reviews`. The finding names the metadata too, and its mutation still passes all 1450 tests: `Out::Meta(out) => { meta_said(app, out); }` in `jobs_said`. The round-2 note asked only for the reviews; that was the critic's omission. Add the same check for a file that waits for its metadata: `agent_step(Jobs(Meta(Next)))` gives true, then false. |
| S10-35 | 82be2da | a critic with a new context | accepted | `a_file_that_waits_for_its_metadata_takes_the_tick` fails when `jobs_said` drops the value of `Out::Meta`. Together with `a_review_that_waits_starts_on_the_tick`, both values that gate `recap_tick` are now checked through `agent_step`. |

## Checks run

Round 4, at 82be2da, in a new clone (S10-35 only):

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1452 tests passed, 3 skipped; the doc tests pass.
- Mutation `jobs_said` drops the value of `Out::Meta`: caught by
  `a_file_that_waits_for_its_metadata_takes_the_tick`.

Round 3, at f4335a0, in a new clone:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1450 tests passed, 3 skipped; the doc tests pass.
- Mutations, full `cargo nextest run` each. These are caught: no Forget of an ended session in
  `cli::io_said`; no Forget in `Agent::job_said`; `jobs_said` drops the value of `Out::Reviews`;
  `Drag` drops `free`. This one passes all tests: `jobs_said` drops the value of `Out::Meta`.

Round 2, at a1722b3, in a new clone:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc`: clean;
  1443 tests passed, 3 skipped; the doc tests pass.
- Mutations, full `cargo nextest run` each. These are caught: the messages of a tick reversed
  (2 tests, among them the S10-27 test), the ends before the messages (the S10-28 test),
  `reviews_said` gives `false` for `Start` (`a_job_that_starts_counts_as_asked`). These pass all
  tests: no Forget in `cli::io_said` for an ended session; no Forget in `Agent::job_said`;
  `jobs_said` drops the value of `Out::Reviews`; `Drag` drops `free`.

Round 1, at dca5f22:

- `cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc` at
  dca5f22, in a clone: clean; 1435 tests passed, 3 skipped; the doc tests pass.
- Experiments S10-27 and S10-28 (`experiment_clear_before_the_text`,
  `experiment_start_and_end_in_one_tick`, `experiment_start_and_end_opens_again`): pass at a0d9168,
  fail at f1667b2.
- Mutations at dca5f22, full `cargo nextest run` each. These pass all tests: no Forget in
  `Agent::io_said`; `reviews_said` gives `false`; `meta_said` gives `false`; `Drag` drops `free`.
  These are caught: no Remove (2 tests); `EdgeScroll` does nothing (1); a key never `Unused` (6);
  `Finished` gives nothing (3).
- The surviving mutations, at the parent: no Forget in `cli_tick` at a0d9168; `free: false` at
  a0d9168; `review_msg` and `meta_msg` say `false` at da073ce. All pass all tests there too.
- `.githooks/commit-msg` on the three messages: pass. Each commit raises the version.
