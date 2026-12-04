---
status: "completed"
date: "2026-12-03"
scope: "branch tea-architecture against main at fc32bbb1, the core: src/core/app, src/core/ui, src/core/shared, src/core/transcript*, src/core/editor*, src/core/work"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the core of the branch tea-architecture as a whole (R2, part B)

Each part of the move to the core and the runtime (ADR 0028) had a review of its own commits. This
review reads the result as a whole and looks at the seams between the parts: the window of the
document and the window of the transcript in one `update` and one draw, the rules of the core, the
approved requirements of the internals, and code that the move left behind. The result: one defect
that the user sees (a click in a long transcript takes another row), one cause behind it (a draw
changes rows that the model holds), and six findings on the checks, the tests and the comments.

## Scope

Reviewed: the code of the area at `fc32bbb1`; `tests/core_source.rs`, `tests/core_update.rs`,
`tests/view.rs`, `tests/layout.rs`; the requirement tables of the internals (MSG, CORE, COMMAND,
SUB, VIEW, LAYOUT, MOUSE, COMP, ACTIVE, OVERLAY, KEYMAP, DOC, MODEL); the handoff, sections 5 and 9.
Probes ran in a clone, `/data0/tmp/critic-s0-r2b/zendo`, file `tests/probe_r2b.rs`.

Not reviewed: the runtime (`src/runtime`, `src/tui`), the other components of `src/core`, the
text engine (`src/text`). Not counted as findings, because the plan has them open: DOC-3, DOC-6 and
DOC-19 to DOC-24 (plan 6.4), COMMAND-7 (plan 7.1b), the doors of `App` (S13b).

Seams with no defect found. Six scripts played in two apps, one drawn as the loop draws (no fit
before the draw) and one as the driver of the tests draws (a fit first), gave the same screen in
each frame: a stream of the agent with a view away from the end; write mode with keys between the
events; moves in read mode; a resize, the theme list, the tree and the column width; a float over
the pane with a resize; the keys of the transcript with a tool that runs. A script of 31 actions
(keys, events, frames, a float, the find panel) made no render of the whole document
(`read-rows`, `read-geometry`, `read-cut` stayed at 0). `src/core` names no clock read, no IO, no
handle and no runtime; no `#[allow]` is in `src/core`.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| R2B-1 | high | `src/core/app/chat_view.rs:189`, `:209` | A click or a drag in a transcript whose items still have guessed counts takes a row that is not under the pointer, and the view jumps. | PANES-46, PANES-50, MOUSE-1, LAYOUT-2 | fixed (8e8732a6) |
| R2B-2 | medium | `src/core/ui/thread_rows.rs:208`, `src/core/ui/chat_plan.rs:105`, `src/core/app/transcript.rs:15` | The draw changes the rows that the model of the transcript holds: the model shares the sums of the rows with the cache of the view. | VIEW-1, MSG-4, MODEL-1 | fixed (8e8732a6) |
| R2B-3 | medium | `tests/core_update.rs:28`, `src/core/app/fit.rs:10` | The baselines `model_changers = 5` and `view_takes_mut_app = 0` do not see the models of `src/core/app`: about 25 lines change a model outside its `update`, and the draw takes `&mut App`. | MODEL-3, COMP-11, VIEW-1 | skipped (plan S13b, right after R2) |
| R2B-4 | low | `src/core/ui/overlays.rs:234`, `:249`, `src/core/music.rs:65` and 6 more | Names of keys on the screen are text of the code, not of the keymap. | KEYMAP-11 | fixed (62053327); "enter sends" of the question rows skipped (plan C21) |
| R2B-5 | low | `tests/core_source.rs:236`, `:242`, `:248`, `tests/view.rs:37` | Four checks of stage 4 and 5 can no longer fail for what they name. | VIEW-1, MOUSE-2, KEYMAP-5 | fixed (62053327, 8c582e07) |
| R2B-6 | low | `src/runtime/driver.rs:152` | The driver of the tests runs `fit` before each draw; the loop does not. No test draws a model that skipped the fit, except six with `draw_alone`. | LAYOUT-3 | fixed (62053327) |
| R2B-7 | low | `docs/zendo/internals/*.md` | 18 approved requirements of the area have no test that names them; VIEW-7 has no code. | VIEW-7 and others | fixed in part (62053327: six requirements); twelve skipped, named in the plan (C21) |
| R2B-8 | low | `src/core/app/transcript.rs:9`, `:14`, `src/core/app/chat_view.rs:19`, `src/core/app/frozen.rs:32` | Comments describe a frame cache in the model that is gone; four mutators of the model are used only by tests. | MOUSE-2, MODEL-3 | fixed (62053327); `worktree_mut`, `set_branch` skipped to S13b |
| R2B-9 | low | `src/core/app/tree_keys.rs:202` | The question before a rename or a delete in a worktree of an agent names the key "y" in the code, not the key of `yes` of the keymap; found in the review of the fix of R2B-4. | KEYMAP-11 | fixed (8c582e07) |

### R2B-1: a click in the transcript takes another row

What the user sees: a long thread comes back from the agent (a resumed session), or the terminal
or the chat pane gets a new width. The user scrolls the transcript up and clicks on a row. The
cursor lands some rows away, often tens of rows, and the view jumps there. A drag from that click
starts its selection on the wrong row, so the copy has other text. The defect lasts until each item
of the thread is counted, 16 KB of text for each fit and each draw.

Cause: an item of a thread has a guessed count of rows until it is counted (`Part::lazy`). `fit`
counts a budget and stores `scroll`, the rows between the end of the thread and the bottom of the
view. The draw that follows counts the next budget (`with_rows` to `count_some`,
`thread_rows.rs:208`) in the same sums, so the thread gets longer or shorter below the view. The
draw allows for it (`start_rows`, `chat_view.rs:165`: the scroll moves by the rows that came). The
click does not: `under` (`chat_view.rs:209`) takes `view_start(rows.len(), h)` (`:189`) with the
`scroll` of the last fit and the length of now. `step` runs `fit` before a pointer message only
when `unfit` is set (`step.rs:35`), and a draw sets no flag.

Probes, both fail at `fc32bbb1`:

- `probe_a_click_in_a_long_thread_takes_the_row_under_the_pointer`: 1,200 items come as
  `Event::Replay` in one burst, the view scrolls up, then twelve rounds of draw and click. In the
  first four rounds the row of the cursor is not the row that was clicked, and the next frame shows
  other rows ("clicked item 961 paragraph 4, the cursor is on item 957 paragraph 6").
- `probe_a_click_after_a_new_width_takes_the_row_under_the_pointer`: the thread grows item by item
  (each count sure), then the terminal goes from 140 to 172 columns. The same four rounds fail.

Suggested fix: the click and the drag shall use the first row that the draw chose. Either `under`
calls `start_rows(self.transcript.rows(), h, on)` in place of `view_start`, or `step` runs `fit`
before each pointer message while the rows of the thread hold a guess. The fix of R2B-2 removes the
cause. Add both probes as tests of PANES-46.

### R2B-2: the draw changes rows that the model holds

`Transcript.rows` (`transcript.rs:15`) is a `Shown`, and a `Shown` holds `Rc<RefCell<Laid>>`: the
sums of the rows of the items. The cache of the view (`thread_rows.rs`, `STORE`) holds the same
`Rc`. Each draw calls `with_rows`, which renders the changed items (`follow`), counts a budget
(`count_some`) and corrects the sums; `transcript_plan` also calls `rows.settle` (`chat_plan.rs:105`).
All of it runs behind `&App`, so the compiler check of VIEW-1 does not see it. `update` then reads
the changed sums: `rows.len()`, `place_of`, `row_of`.

Probe `probe_a_frame_changes_the_rows_of_the_transcript_of_the_model` fails: one frame with no
message changes `agent.view.transcript().rows().len()` from 28,817 to 28,904. The click probe gives
another cursor row when one more frame is drawn before the click (run with and without
`R2B_NO_FRAME=1`): the same messages give another model (MSG-4), because a frame is no message
(VIEW-10).

Each interior change that the draw can reach, and whether `update` decides differently after it:

| Where | What changes in a draw | Changes what `update` decides |
| ----- | ---------------------- | ----------------------------- |
| `app/fit.rs:16-20` | `draw(&mut App)` takes the float and the selection of the pointer out of the model and puts them back. | No, while the view does not panic between them. |
| `ui/thread_rows.rs:197-213` (`STORE`) | The slots, the sums (`Laid`) and the counts (`Part.count`, `sure`) of the thread; shared with `Transcript.rows`. | Yes: R2B-1. Frozen rows have sums of their own. |
| `ui/chat_plan.rs:105` | `rows.settle`: the counts and the sums of the window. | Yes, the same sums. |
| `app/shown_part.rs:86-98`, `app/shown_held.rs` (`MEMORY`) | An item renders its rows and keeps them; the limit of memory drops rows. | No: the count stays when the rows go. |
| `ui/memo.rs` (`MEMO`) | Results of `read-rows`, `read-geometry`, `read-window`, `read-cut`, `write-rows`, `delta-rows`, `tags`. | No. |
| `ui/write.rs:119` (`BLOCKS`) | The styled blocks of the note pane and of the float. | No. |
| `editor/geometry.rs:44-48` (`Document.geometry`, `base`, `made`) | The geometry of the document is made at the first read. | No: the same value for each reader. |
| `ui/write_shown.rs:29` (`WriteRows.cursor`) | The span of the last cursor that was asked for. | No. |
| Counters (`MADE`, `COPIED`, `COUNTED`, `FROZEN`, `ITEMS_MADE`, `SLOTS_VISITED`, `WALKED`, `LINES_READ`, `ASKED`) | Numbers for tests. | No. |

Suggested fix: only `update` shall count and settle the sums that the model holds. The draw shall
read them: `with_rows` in a draw renders the rows of its window and counts nothing, and
`transcript_plan` does not call `settle`. The budget of the counts stays in `fit`; while items
still hold a guess, the model asks for a timer message, as VIEW-11 says, so that the counting goes
on with no input. Add the transcript to `places` of `tests/view.rs` (R2B-5).

### R2B-3: model changes that the baselines do not count

`tests/core_update.rs` takes a component to be `src/core/<name>.rs` and its folder
(`components()`, line 28). The models of `src/core/app` are no such files: `ChatView`,
`Transcript`, `Files`, `Work`, the pointer, `Held`, the overlay stack, the key float. They have
about 170 methods with `pub` and `&mut self` besides `update`. The root calls them through the
public fields of the parents, outside the `update` of the component:

- `fit.rs:91`, `:180`, `:299`, `fit_model.rs:78`, `:152`: `writer.view_mut()` (`fit`, `follow`,
  `rows_moved`). The scroll of the reader changes with no message of the reader.
- `fit.rs:16`, `:20`, `:31`, `:36`: `take_float`, `set_float`; `:17`, `:19`: `pointer.set_aside`,
  `bring_back`. Two of them are in the draw.
- `fit.rs:151` `files.follow_current`, `:280` `files.fit_tree`, `:283` `work.fit_delta`, `:288`
  to `:291` `view.release_rows`, `view_rows`, `fit_rows`; `step.rs:41` `release_rows`; three calls
  of `view.selected_text`; `rekey.follow`, `overlays.follow`, `held.back`; `chat.composer_mut`,
  `chat.load`, `chat.due`, `chat.mark_saved`; `link.late`; `files.unknown_branches`,
  `files.folders_wanted`.

`the_draw_functions_that_change_state_are_the_baseline` reads only `src/core/ui`; the draw with
`&mut App` is `src/core/app/fit.rs:10`.

The five `model_changers` that the baseline counts, and what each breaks:

| Function | Breaks |
| -------- | ------ |
| `Writer::take_float`, `Writer::set_float` (`editor/writer.rs:253`, `:257`) | The draw and the fit move the float out of the model: a test of the editor alone (COMP-4) cannot make that state, and VIEW-1 holds only by the pair of calls. |
| `Writer::view_mut` (`editor/writer_active.rs:41`) | The scroll and the cursor of the reader change outside `read::update`: a log of the messages of the reader does not give its state. |
| `Threads::entry` (`transcript/threads.rs:32`) | Any code can make and change a thread; today only the files of the transcript call it, so the door is not used. |
| one entry of `board_link.rs`, a field or a function that is not private | Not traced in this review: the check prints only the count of the file. |

The 16 `parent_doors`: the ten public fields of `Agent` (`link`, `threads`, `view`, `cli`, `chat`,
`board`, `hold`, `names`, `titles`, `jobs`), the five of `Docs` (`files`, `writer`, `writes`,
`logs`, `work`), and `ChatPane::composer_mut`. Each field lets the root call any method of the
child; the calls above are the ones that use them to change a child (COMP-11). The fields
themselves break nothing while every method that takes `&mut self` is `update`.

Suggested fix: make `tests/core_update.rs` read the models of `src/core/app` and `src/core/work`
too, and count the lines that the list above names, so that the baseline is the real number. Let
the scan of `view_takes_mut_app` include `fit::draw`. Then turn the corrections of `fit` into
messages of the components (`read::Msg::Fit`, `ViewMsg::Fit`, `TreeMsg::Fit`), in S13b.

### R2B-4: names of keys in the code

The user can change each of these keys, and the screen then names a key that does nothing:

- `ui/overlays.rs:249` and `music.rs:65`: "alt-m" for the action `music`.
- `ui/overlays.rs:234`: "[ keep on · y ]" for `yes` of a question; `app/undo.rs:10`: "n keeps it".
- `ui/find.rs:24`, `ui/tree.rs:146`: "enter" for `open` of a list; `ui/questions.rs:38`: "enter
  sends"; `app/spec.rs:102`, `background.rs:145`: "enter".

No test names KEYMAP-11.

Suggested fix: take each name from `app.keys.hint` or `first`, as the status bar does, and add a
test that changes the key of `music` and reads the question.

### R2B-5: checks that can no longer fail for what they name

- `the_reads_of_the_last_frame_are_the_baseline` (`core_source.rs:242`) looks for `.frame.`. The
  field is gone, so the check passes for any code. What the model holds of the view today is the
  `Shown` of R2B-2, which the check does not see.
- `the_keys_in_the_code_are_the_baseline` (`:248`) reads `src/core/app` and `src/core/work`. The
  components moved to `src/core/*.rs` and their folders in stage 5: a `KeyCode::Enter` in
  `src/core/editor.rs` or in `src/core/ui` passes. No such line exists today.
- `the_draw_functions_that_change_state_are_the_baseline` (`:236`): see R2B-3.
- `the_view_does_not_change_the_model` (`tests/view.rs:45`) compares `places` (`:37`): the reader,
  the tree and the focus. The transcript is not in it, and its document has no thread.

Suggested fix: scan all of `src/core` for the key codes; replace the frame check with a check that
no type of `src/core/app` holds an `Rc` that `src/core/ui` also holds; add the rows, the scroll
and the cursor of the transcript to `places`, with a thread of guessed counts.

### R2B-6: the driver draws another way than the loop

`Driver::draw_at` (`driver.rs:152`) calls `fit` and then draws. The loop draws what `update` left,
and `update` skips `fit` for an event of the agent that leaves the layout equal (`step.rs:54`).
The differential probes of this review found no screen that differs, so this is a gap of the
tests and no defect of the product.

Suggested fix: keep one differential test (the scripts of `tests/probe_r2b.rs`), or let `draw_at`
fit only when a test changed the model with `arrange`.

### R2B-7: approved requirements that no test names

The internals have the status `approved`, so `tests/traceability.rs` does not check them. In the
area of this review no test names: VIEW-7, DOC-5, KEYMAP-7, KEYMAP-8, KEYMAP-10, KEYMAP-11,
MODEL-1, MODEL-4, MODEL-6, MSG-1, MSG-6, COMMAND-3, COMMAND-4, COMMAND-5, CORE-2, CORE-5,
OVERLAY-4, COMP-10. One test file names each of VIEW-5, VIEW-8, VIEW-9, MSG-2, MSG-5, COMP-8, COMP-9,
COMP-11, CORE-3, CORE-8, OVERLAY-1.

VIEW-7 has no behavior in the code: the cache makes a missing result in the call that asks for it
(`memo_weighed`, `BlockStore::block`), also in a draw, so "no result for the current input" is no
state that the view can show. The plan lists VIEW-4 to VIEW-7 as done in stage 4.

Suggested fix: name the requirement in a test where the behavior exists; move VIEW-7 to plan item
6.4 with DOC-3 and DOC-6, which need the same asynchronous cache.

### R2B-8: comments of code that is gone, and mutators for tests only

- `app/transcript.rs:9`, `:14` ("the rows of the last frame"), `app/chat_view.rs:19` ("at the last
  draw"), `app/frozen.rs:32`, `:42` ("of the last draw"): `fit` sets these, not a draw.
- Handoff, section 5: "each message of the transcript" uses `memo`; the transcript uses
  `thread_rows` and `shown_held`. The paths `src/app/*.rs` and `src/ui/*.rs` are the old ones.
- `Files::worktree_mut`, `peek_mut`, `set_branch` (`app/files_state.rs:152`, `:160`, `:168`) and
  `set_view` (`app/files_tree.rs:111`) have `pub` and only tests call them; `ui::user_lines` and
  `agent_lines` (`ui/thread.rs:196`, `:215`) too.

Suggested fix: correct the comments; give the four mutators `#[cfg(test)]` or replace them with
messages in the tests.

### R2B-9: one more key name in the code

`tree_keys.rs:202` ends its question with "y yes · any other key no". The search of R2B-4 looked
for `enter`, `alt-` and `ctrl-` and did not find it.

Suggested fix: take the name from `app.keys.hint(Pane::Question, "yes", ..)`, as the music question
does since `62053327`, and read it in `the_questions_and_the_lists_name_the_keys_of_the_keymap`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| R2B-1 | 8e8732a6 | a critic with a new context that did not write the fix | accepted | The two click probes of the review pass, with and without a frame before the click. New probes pass: a click after an event of the agent and one to three frames with no fit between; a click after an event and a resize; the wheel moves from the rows of the frame. A click, a drag and the wheel read the rows of the last fit, which a draw no longer changes; a click freezes them before the fit counts (`before_fit`). |
| R2B-2 | 8e8732a6 | a critic with a new context that did not write the fix | accepted | The frame probe passes: a frame with no message leaves the length of the rows of the model. The seven differential scripts (loop draw against driver draw) still give the same screens. The `Rc<RefCell<Laid>>` stays shared; the fix rests on one rule: the items of a thread change only with a fit after them or with `release_rows` before them. `release_rows` does nothing while the transcript is `on` and not frozen; no key path of the probes reached that state with the focus outside the chat, so it stays a rule without a test. The two guards that the implementer names have no failing test. `cargo clippy --all-targets -- -D warnings`: clean. `cargo nextest run`: 1876 passed, 6 skipped. `cargo test --doc`: ok. |
| R2B-3 | - | - | - | Skipped to S13b by the plan. |
| R2B-4 | 62053327 | a critic with a new context that did not write the fix | accepted | Eight of the nine names come from the keymap; `the_questions_and_the_lists_name_the_keys_of_the_keymap` checks the music question, its answers, the undo question and the find panel. Left and acceptable as skipped: "enter sends" and "space" in `ui/questions.rs:38`; no test reads the hint of the tree filter and the message of the spec. One more name that the finding did not list is the new finding R2B-9. |
| R2B-5 | 62053327 | a critic with a new context that did not write the fix | rejected | The three source checks are accepted: a code line with `KeyCode::Enter` in `src/core/editor.rs`, with `.hits()` in `src/core/app/step.rs`, and a `fn draw_again(app: &mut App, ..)` there each fail their check. Rejected for `places` of `tests/view.rs`: with the draw counting again (`of.quiet` taken out of `count_some`, `thread_rows.rs:225`) `the_view_does_not_change_the_model` still passes. The 40 `Down` keys after the burst run 40 fits, which count every item, so no guess is left at the draw. To change: send the burst after the keys, or assert that the rows hold guesses before the frames. `tests/transcript_frames.rs` fails under the same mutation, so the behavior has a test. |
| R2B-6 | 62053327 | a critic with a new context that did not write the fix | accepted | `tests/driver_draw.rs`, six scripts. Mutation: `step` does not release the rows at an event of the agent (`step.rs:41`): five of the six scripts fail. |
| R2B-7 | 62053327 | a critic with a new context that did not write the fix | accepted | Tests name KEYMAP-11, MSG-1, MSG-6, COMMAND-3, COMMAND-4, COMMAND-5. Mutation: an `Rc` in `app/msg.rs` fails `a_message_and_a_command_hold_data_only`. Left and acceptable as skipped, named in the plan (C21): VIEW-7, DOC-5, KEYMAP-7, KEYMAP-8, KEYMAP-10, MODEL-1, MODEL-4, MODEL-6, CORE-2, CORE-5, OVERLAY-4, COMP-10. |
| R2B-8 | 62053327 | a critic with a new context that did not write the fix | accepted | The comments say "the last fit"; `peek_mut` is gone; `set_view`, `user_lines`, `agent_lines` are `#[cfg(test)]`. Left and acceptable as skipped: `worktree_mut` and `set_branch`, which integration tests call through `arrange`; section 5 of the handoff still names `memo` for the transcript and the paths `src/app`, in a file that the last commit deletes. |
| R2B-5 | 8c582e07 | a critic with a new context that did not write the fix | accepted | The burst comes after the keys, with one fit. Mutation: the draw counts again (`of.quiet` out of `count_some`): `the_view_does_not_change_the_model` fails, with `a_frame_leaves_the_rows_of_the_transcript_of_the_model` and `a_draw_with_no_message_leaves_the_sums_of_the_model`. |
| R2B-9 | 8c582e07 | a critic with a new context that did not write the fix | accepted | The popup takes the name of `yes` from the keymap. Mutation: the literal "y" again in `worktree::confirm_text`: `file_actions_in_a_worktree_ask_first_while_the_agent_works` fails. At `8c582e07`: `cargo clippy --all-targets -- -D warnings` clean, `cargo nextest run` 1954 passed and 6 skipped, `cargo test --doc` ok. |

## Checks run

All in the clone `/data0/tmp/critic-s0-r2b/zendo` at `fc32bbb1`, target
`/data0/tmp/critic-s0-r2b/target`; nothing was built or changed in `/data0/src/zendo`.

- `cargo test --no-run`: builds.
- `cargo test --test traceability -- --nocapture`: 5 passed; no specification of the internals is
  in its list, because their status is `approved`.
- `cargo test --test core_update` with both baselines set to 0, to print the lists: 5 changers
  (`board_link.rs` 1, `editor/writer.rs` 2, `editor/writer_active.rs` 1, `transcript/threads.rs`
  1) and 16 doors.
- `R2B_NO_FRAME=1 cargo test --test probe_r2b`: 8 passed, 3 failed. Failed:
  `probe_a_click_in_a_long_thread_takes_the_row_under_the_pointer`,
  `probe_a_click_after_a_new_width_takes_the_row_under_the_pointer` (R2B-1),
  `probe_a_frame_changes_the_rows_of_the_transcript_of_the_model` (R2B-2). Passed: the six
  differential scripts, `probe_which_actions_render_the_whole_document`, `dump_frames`.
- Searches of `src/core` for clock reads, IO, handles, the runtime, `KeyCode::`, `#[allow]`, and
  for functions with one use.
- At `62053327`, after a clean of the target (the disk went under 120 GB free; after the clean
  145 GB): `cargo nextest run`: 1952 passed, 6 skipped. `cargo clippy --all-targets -- -D warnings`:
  clean. `cargo test --doc`: ok. The 15 probes of `tests/probe_r2b.rs` pass, also the ones written
  for `8e8732a6` (the transcript after `f5ed35e0`). The mutations of the "Fix review" table.
