---
status: "completed"
date: "2026-12-02"
scope: "branch tea-architecture, stage 5 part 12 (S12 step 2, the commands leave the model): 36879ca, c4e18f6, a194d1c, 57af0af, aecf2f3, 84a8dc4 (eac3636..84a8dc4)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 12 of the move to The Elm Architecture

The review covers S12 step 2: `App.out`, `Files.asks`, `AgentLink.out`, `Terminals.out` and
`Music.asks` go; a step collects its commands in `Commands { root, files, link, terms, music }`,
and `step::finish` joins them. To check the order of the commands, an experiment test (not
committed) played a random walk of messages through `init` and `step::update`: keys, pastes,
focus changes, ticks, draws, and the answers of a fake runtime (loads, writes, agent start, the
text and the end of a turn, the clipboard). It recorded the commands of each step at eac3636 and
at 84a8dc4. The walk covers a save with a prompt in one step (82 steps), a start of the agent with
a prompt (8), a load with a scan, terminal commands and music asks. In 20,000 steps, 98 steps
differ. Each first difference of a walk is a reorder, and all of them come from held input that a
step plays inside itself (S12-10). With that one change undone in an experiment, 120,000 steps
(with the agent connected at the start) and 50,000 steps (without it) give the same commands as
eac3636, in the same order. No command is dropped: the outs of `board_posts_context` are a
`Context` only, and every caller of `docs.update` and `agent.update` goes through `docs_update`,
`docs_msg` or `agent_update`, which take the `Cmd` outs first. The result: the refactor keeps the
commands, but one path changes their order, no test checks the order, and the new syn check is
narrow.

## Scope

Reviewed: the six commits against eac3636; `src/core/app/{commands,step,held,events,docs_calls,
files_apply}.rs`, `src/core/{docs,agent,terms_io,terms,music}.rs`, `src/music/mod.rs`,
`src/core/app/{link,terms,files_state,files_msg,files_tree,tree_msg}.rs`, `src/runtime/driver.rs`,
`src/runtime/driver_steps.rs`, `src/tui/mod.rs`, the test changes, `tests/core_source.rs`;
COMP-1 to COMP-11; AGENTS.md (versions 0.139.124 to 0.139.129, one bump in each commit; the six
messages pass `.githooks/commit-msg`; no attribution lines).

Not reviewed: a run of the TUI in a real terminal; the order in which the executor completes the
commands after it takes them.

## Findings

| ID     | Severity | Location                                                                 | Finding                                                                                                                                 | Requirement | Outcome |
| ------ | -------- | ------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------- | ----------- | ------- |
| S12-10 | medium   | `src/core/app/held.rs:70`                                                | Held input that plays inside a step now sends its commands before the library, link, terminal and music commands that the step made earlier. | -           | fixed   |
| S12-11 | medium   | `src/core/app/commands.rs:30`                                            | No test checks the order of the commands of a step: link before root passes all 1,474 tests.                                            | -           | fixed   |
| S12-12 | low      | `tests/core_source.rs:127`                                               | `the_model_holds_no_command` finds only a field of type `Vec<Cmd>`, `Vec<TermCmd>` or `Vec<FindCmd>` and two function names.           | -           | fixed   |
| S12-13 | low      | `src/core/board_link.rs:70`, `src/core/app/pointer.rs:20`                | Two outboxes stay in the model: `BoardLink.asks` (not named in the report of the step) and `Pointer.clip`.                              | -           | skipped |
| S12-14 | low      | `.agents/handoffs/tea-architecture.md:311`                               | The status of the handoff still names `App.out` and `take_out` as next work.                                                            | -           | fixed   |

### S12-10: held input changes the order of the commands

`play_held` runs a nested `step::update` for each held event and puts the whole result into
`cmds.root` (lines 70–71). Before, the nested `take_out` also drained the outboxes of the outer
step. The outer library, link, terminal and music commands therefore went out before the commands
of the held input. Now they stay in `cmds.files`, `cmds.link`, `cmds.terms` and `cmds.music`, and
go out after all the commands of the held input. `play_held` runs from `wake::after:47`, after any
message once the clipboard answer is late, and from the clipboard and dropped-files answers.
Examples from the walk:

- A turn of a title job ends: before `[Forget (recap), Prompt (chat 3)]`, now `[Prompt (chat 3),
  Forget (recap)]`.
- A turn ends, with a reload: before `LoadNotes, Agent(Prompt), …WriteNote…`, now `…WriteNote…,
  LoadNotes, Agent(Prompt)`.
- A focus change sends `Music(Play)`: before it went first, now it goes last.

Two link commands for one session can swap in the same way. For example, a queued prompt that
the end of a turn sends, followed by a held `esc` that cancels, now gives `Cancel` before
`Prompt`. That would change what the agent does.

Suggested fix: give the nested step the commands that the outer step has collected, as
`take_out` did. For example, add `step::update_into(app, cmds: Commands, msg, at)` that runs
`step` and `finish` on them. Then `play_held` does
`let outer = std::mem::take(cmds); cmds.root = update_into(app, outer, msg, at);`. With this
change the walk matched eac3636 in all 170,000 steps. Add a test: a step with a link command
before late held input that makes a link command (or a `LoadNotes` before a held save) keeps
the order of eac3636.

### S12-11: no test checks the order of the commands

`Commands::into_vec` gives the order root, library, link, terminals, music. `finish` adds the
board send last. The commit messages say that the runtime needs this order: a prompt must not go
before the write of the note that the same step saves. In an experiment, `into_vec` put the
link part first, and all 1,474 tests passed. S12-10 also passed all tests. No requirement in
`docs/zendo/internals/commands.md` states the order.

Suggested fix: add a unit test of `into_vec`. Add step tests: a save with a prompt in one step
gives `WriteNote` before `Agent(Prompt)`; a start of the agent with a prompt gives `StartAgent`
before the prompt; a load with a scan keeps its order. Add the held case of S12-10. The order is
behavior that no requirement covers. The user decides whether `commands.md` gets a requirement
for it; only the user can approve a new identifier.

### S12-12: the syn check is narrow

`visit_field` matches only a field whose own type is `Vec<X>`, where X is `Cmd`, `TermCmd` or
`FindCmd`. In an experiment, `Pointer` got four fields. Only `out: Vec<super::Cmd>` failed the
check. `VecDeque<Cmd>`, `Option<Cmd>` and `Vec<(usize, Cmd)>` passed. The check also does not
find `Vec<crate::music::Ask>` (the old `Music.asks`), `Vec<BoardAsk>`, or `Option<String>` for
the clipboard. The functions that it finds are `take_out` and `take_asks`, but not `take_clip`
or `take_command`. It skips every struct named `Commands`, in any file. It reads only `src/core`
and `src/music`; `App.responsiveness` (`src/responsiveness`) is outside it.

Suggested fix: visit each type path inside a field type. Match the last segment against `Cmd`,
`TermCmd`, `FindCmd`, `Ask` and `BoardAsk`. Skip `Commands` only in
`src/core/app/commands.rs`. Keep the remaining outboxes of S12-13 in an explicit list, each with
its reason and the step that removes it, so that a new one fails.

### S12-13: outboxes that stay in the model

`BoardLink.asks: Vec<BoardAsk>` collects the asks of the journal. The board send that `finish`
runs takes them out (`take_command`, `src/core/board_link.rs:104`; `src/core/app/step.rs:68`).
Within a step this is the same outbox pattern as the ones that went. Between steps, while a
board command runs (`busy`), it is a queue that the model has to keep. `Pointer.clip` is
the clipboard text that `clip_out` turns into `Cmd::Copy` (`src/core/app/step.rs:62`). The
report of the step names only `Pointer.clip`. No child keeps a `Cmd` now (COMP-4 holds for the
link, the terminals, the library and the music).

Suggested fix: name `BoardLink.asks` next to `Pointer.clip` in the plan as a remainder. Either
give the board asks of a step as an out of the board update, and keep only the queue of a busy
journal as model state, or record both as accepted, in the list of S12-12.

### S12-14: stale next step in the handoff

Line 311 of the handoff still lists "`App.out`, `take_out`" under "Next: S12". 84a8dc4 updated the
core section (line 167) but not this status line.

Suggested fix: remove `App.out` and `take_out` from the next steps.

## Other questions of the review

- **Timing in the TUI.** All four reported changes are harmless.
  - A refused quit now sends its commands at once (`src/tui/mod.rs:250`). Before, a
    `TermCmd::Tell` waited until the next step, up to one poll. Now the quit is decided sooner.
  - The music and tips start (`started`, `src/tui/mod.rs:184`) now go out with the first
    commands, before the first frame. Both are non-blocking: the player starts a thread, and
    `LoadTips` runs on a thread of the executor.
  - The extra `finish` after `init` adds nothing. An experiment gave `[LoadTips]` for the start
    step and `[]` for an empty step.
  - Nothing that the user sees changes, except that a quit with running terminals is decided
    sooner.
- **Driver.** `settled!`, `settle_quit` and `end_telemetry` settle as before. `draw_at` fits two
  times, as before. `alone` has one user (`tests/worktree.rs:123`), and it keeps the pre-answer
  check of that test. Its commands go before all the commands of the next step, not part by
  part as before; this is only in tests.
  - The direct calls that became `a.step(..)` now perform their commands at once, as the loop
    does. No test asserted a state before the answer, except the one that now uses `alone`.
  - `a.stop_all()` now really stops the terminals. Before, the `StopAll` of a direct call at the
    end of a test often waited for a step that never came.
- **COMP-11.** `cli::settle_quit` still calls the child method `fresh_for_quit` directly
  (`src/core/app/cli.rs:142`). This was there before; step 3 of S12 removes the `pub` mutators.

## Checks run

- `cargo clippy --all-targets -- -D warnings`: clean at 84a8dc4.
- `cargo nextest run`: 1,474 passed, 3 skipped.
- `cargo test --doc`: ok.
- Experiments, in a separate clone and not committed:
  - the random-walk trace at eac3636 and 84a8dc4 (S12-10);
  - the same trace with the `update_into` change (identical to eac3636);
  - the mutation of `into_vec` (all tests pass, S12-11);
  - extra fields in `Pointer` against `the_model_holds_no_command` (S12-12);
  - the commands of the start step and of an empty step.
- Fix review, in a separate clone (not committed):
  - at 4668633: the three tests of `commands_tests.rs` pass; `held_input_goes_after_the_commands_before_it`
    fails on the code before bbdeb3a and on the reorder `cmds.root = nested;
    cmds.root.extend(before.into_vec())`;
  - at 4668633: stray outboxes in `src/core`, `src/music` and `board_link.rs` against
    `the_model_holds_no_command` (S12-12);
  - at 6604af5: `cargo clippy --all-targets -- -D warnings` clean; `cargo nextest run` 1,570 passed,
    3 skipped; `cargo test --doc` ok.

## Fix review

The fixes are in bbdeb3a. The critic read the diff, the callers of `play_held`
(`src/core/app/field_keys.rs:82`, `src/core/app/step.rs:100`, `src/core/app/wake.rs:47`) and
`take_out` at eac3636, and ran experiments in a separate clone at 22dfda4 (not committed).

| Finding | Fix     | Critic                                                 | Verdict  | Note |
| ------- | ------- | ------------------------------------------------------ | -------- | ---- |
| S12-10  | bbdeb3a | a critic with a new context that did not write the fix | rejected | The code is correct: it is the suggested fix. The nested step starts from the parts of the outer step, so the joined list is the outer root, the held root, the outer library, the held library, and so on, as the nested `take_out` of eac3636 gave. In each part the commands of the outer step go first; across parts the order of the parts wins (an outer link command goes after a held root command, as at eac3636). The test is not enough. `held_input_goes_after_the_commands_before_it` fails on the code before bbdeb3a (`["later", "before"]`). But the held key makes no command that the test looks at (only `LookAtDisk`, which the filter drops). A fix that puts the commands of the held input before all the earlier ones (`cmds.root = nested; cmds.root.extend(before.into_vec())`) passes the test. That is the reorder of the finding (a held `Cancel` before the `Prompt` of the same step). A test that catches it: `cmds.push(write("root before"))`, `cmds.link.push(write("link before"))`, play the held key, `cmds.push(write("later"))`, map `LookAtDisk` to `"held"`, expect `["root before", "held", "link before", "later"]`. In the clone it passes at bbdeb3a and fails on the old code and on the reorder. Also, the doc comment of `update_into` says the earlier commands "keep their place before the commands of this one". That holds only in each part; the comment should say so. |
| S12-11  | bbdeb3a | a critic with a new context that did not write the fix | accepted | `the_commands_keep_the_order_of_their_parts` checks the whole list of `into_vec`. The mutation of the finding (link before the library) fails it. The step tests of the suggested fix (a save with a prompt, a start with a prompt) were not added. `into_vec` is the one place that orders the parts, so the unit test covers it. No test checks that the board send of `finish` goes last. The comment of the test states the order of the parts under COMMAND-6, but COMMAND-6 says only that `update` returns its commands and waits for none. The order stays an open decision of the user (see S12-11). |
| S12-12  | bbdeb3a | a critic with a new context that did not write the fix | rejected | The new check finds a command anywhere in the type of a field. In the clone, a stray file with fields `VecDeque<super::Cmd>`, `Option<Cmd>`, `Vec<(usize, crate::app::Cmd)>` and `Box<[TermCmd]>` failed `the_model_holds_no_command` for all four. The rest of the finding is neither fixed nor recorded as deferred: `Vec<crate::music::Ask>`, `Vec<BoardAsk>`, `Option<String>` for the clipboard, `take_clip` and `take_command` are not found, and `Commands` is still skipped in any file (a `struct Commands { hidden: Vec<Cmd> }` in the stray file passed). The fix also adds a hole: `visit_item_enum` now skips every enum. An outbox in a variant of a model enum (`enum Mode { Sending { out: Vec<Cmd> } }`) passed, and the old check found it. Fix: skip `Commands` only in `src/core/app/commands.rs`. Skip only the enums that carry commands by design (the `Msg`, `Out` and `Cmd` enums), or name them. Add `Ask` and `BoardAsk` with an explicit list of the outboxes that stay (`BoardLink.asks`, `Pointer.clip`), each with the step that removes it. Or record these parts as skipped, with the reason and the step. |
| S12-13  | bbdeb3a | a critic with a new context that did not write the fix | accepted | Deferred, not fixed. The status in `.agents/handoffs/tea-architecture.md:312` names `Pointer.clip` and `BoardLink.asks` as the last outboxes for S12 step 3. |
| S12-14  | bbdeb3a | a critic with a new context that did not write the fix | accepted | The status (lines 308 to 314) names steps 1 and 2 as done and steps 3 to 5 as next, and it no longer names `App.out` or `take_out` as next work. Line 323 (the notes of stage 5) still says that `App.out` goes; it is a note of the plan, not a next step. |
| S12-10  | 4668633 | a critic with a new context that did not write the fix | accepted | The code of `play_held` is the one of bbdeb3a. `held_input_goes_after_the_commands_before_it` now maps the `LookAtDisk` of the held key to `"held"` and expects `["root before", "held", "link before", "later"]`. In the clone it passes at 4668633 and fails on the code before bbdeb3a (`cmds.root.extend(update(..))`: `["root before", "held", "later", "link before"]`) and on the reorder `cmds.root = nested; cmds.root.extend(before.into_vec())` (`["held", "root before", "link before", "later"]`). The doc comment of `update_into` now says that the earlier commands keep their place in each part and that the parts keep their order, which is what the code does. |
| S12-12  | 4668633 | a critic with a new context that did not write the fix | accepted | In the clone, a stray `src/core/stray_probe.rs` failed `the_model_holds_no_command` for `VecDeque<Cmd>`, a variant field of a model enum (`enum Mode { Sending { out: Vec<Cmd> } }`), `struct Commands { hidden: Vec<Cmd> }` outside `commands.rs`, `Vec<crate::music::Ask>`, `Vec<BoardAsk>`, `Option<(usize, Cmd)>` in a tuple struct, `fn take_clip` and `fn take_command`; a stray `src/music/stray_probe.rs` failed for `Vec<Ask>`; a new field `pending: Vec<BoardAsk>` in `board_link.rs` failed. `Vec<crate::core::agent::Ask>` passed, as it should. The clipboard text left the model: `Pointer.clip`, `copy`, `clip` and `take_clip` are gone, and the text waits in `Commands.clip`. The exception for `BoardLink.asks` is sound: while `busy`, a `Tick` asks nothing, but `TurnEnded` (`Land`) and `Reply` (`Append`) still add asks, and these must wait for `Msg::News` because the journal runs one command at a time; an out of the step would only move this queue into the runtime. Holes that stay, all low: a field of a type alias (`type Outbox = Vec<Cmd>`), a model enum whose name ends in `Msg`, `Out` or `Cmd`, a text outbox such as `Option<String>` with a drain not named `take_clip`, and any field named `asks` in `board_link.rs` (QUEUES matches the name, not the type; `asks: Vec<Cmd>` there passed). |
| S12-13  | 4668633 | a critic with a new context that did not write the fix | accepted | `Pointer.clip` went in 4668633, and `BoardLink.asks` stays as a queue by design, named in QUEUES of `tests/core_source.rs`. The move keeps the behaviour: `clip_out` still runs first in `finish` and takes the last text of the step; a clip made before held input goes out with the `finish` of the nested step, as `Pointer.clip` did, because the nested step starts from the `Commands` of the outer one. `the_end_of_the_step_copies_the_last_text` checks one `Copy` with the last text and `last_copy`. `Commands::into_vec` drops `clip` (`..`): only `finish` and the board send of `finish` call it, and the board send copies nothing. The status of the handoff (`.agents/handoffs/tea-architecture.md:312`) still names `Pointer.clip` as one of the last outboxes. |

The second round reviewed 4668633: the diff, `src/core/board_link.rs`, `src/core/app/held.rs`,
`src/core/app/step.rs`, every caller of `Commands::copy` and of `into_vec`, and the callers of the
old `Pointer::copy`. Experiments ran in a separate clone at 4668633 and 6604af5 (not committed).
The comment of `the_commands_keep_the_order_of_their_parts` now names MODEL-2, which does not
state the order either; the comment says that no requirement states it yet (S12-11).

## Follow-up

| Finding | Why it was skipped                                                                                                                  | Where it is tracked                                       |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| S12-13  | `Pointer.clip` went in 4668633. `BoardLink.asks` stays: it is the queue of the asks while a board command runs, and the journal takes one command at a time. QUEUES of `tests/core_source.rs` names it with this reason. | `tests/core_source.rs` (QUEUES); the status line `.agents/handoffs/tea-architecture.md:312` still names `Pointer.clip` and needs an update |
