---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 5 part 13 (S12 step 3, the test driver without DerefMut): f89e69d, c3d7d4e, dba8e2b, 0b91b6e"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 13 of the move to The Elm Architecture

The review covers S12 step 3 of the plan: the test driver `Driver` drops `DerefMut`, the tests
change the model through messages, the steps of the driver and `Driver::arrange`, and the `pub`
functions of `src/core` that no other file calls become private. The conversions of the tests keep
what the tests check, with one exception: the test of ENV-7 no longer checks the tick of the root
(P13-1). The ratchet `test_arrange` counts only one of the ways in which a test can still write
into the model (P13-2), and `arrange` holds writes for which a message or a key exists (P13-3).

## Scope

Reviewed: f89e69d (`focus_on`), c3d7d4e (`driver_msgs.rs`, the messages of the parts in the
tests), dba8e2b (`DerefMut` goes, `arrange`, `commands_of`, `test_arrange`), 0b91b6e (47 functions
private, 5 deleted). Files: `src/runtime/driver.rs`, `src/runtime/driver_msgs.rs`,
`src/runtime/driver_steps.rs`, `src/core/app/input.rs`, `src/core/app/chat.rs`,
`tests/core_source.rs`, `tests/core-baseline.toml`, and each changed test file.

Not reviewed: 4668633 and 6604af5 (reviewed in other reports), the docs commit 73fa00f, and the
unit tests in `src/**/_tests.rs`, which hold an `App` and do not use the driver.

## Findings

| ID    | Severity | Location | Finding | Requirement | Outcome |
| ----- | -------- | -------- | ------- | ----------- | ------- |
| P13-1 | medium | `tests/agent_env.rs:256` | The test of ENV-7 advances the flash with `status::Msg::Tick` inside `arrange`; it passes when the root no longer gives the tick to the status. | ENV-7 | fixed |
| P13-2 | medium | `tests/core_source.rs:204`, `src/runtime/driver_steps.rs:8`, `src/runtime/driver.rs:68` | `test_arrange` counts only `.arrange(`; writes through `Driver::step` closures, through `Driver::core()` and into a bare `App` are not counted, and the commit claims that no such write is left. | MODEL-3, MSG-2 | fixed |
| P13-3 | medium | `tests/active_panel.rs:52`, `tests/layout.rs:101`, `tests/attention.rs:214` and others | `arrange` holds writes of user interface state that a key or a message makes, against its own contract (the world of a test). | MODEL-3 | fixed |
| P13-4 | low | `src/core/app/input.rs:18`, `src/core/app/mouse.rs:234` | `focus_on` has no caller but the driver, is `pub`, and repeats the body of `focus_pane_at`, which it claims to mirror. | PANES-46 | fixed |
| P13-5 | low | `src/core/app/chat.rs:270` | c3d7d4e widens `chat::input` from `pub(crate)` to `pub`; only code of the crate calls it. | - | fixed |
| P13-6 | low | `tests/core_source.rs:204` | The ratchet names MSG-2 only; the requirement on writes into the model is MODEL-3. A multi-line `arrange` block counts as one line. | MODEL-3 | fixed |
| P13-7 | low | 0b91b6e, dba8e2b (messages); `.agents/handoffs/tea-architecture/progress.md:1531` | The messages and the journal state wrong facts: 52 functions made private (47 were), the five deleted functions unused "since the tests send messages" (two had no caller before), and "no test writes into the model past `update` but through `arrange`". | - | fixed |
| P13-8 | low | `tests/tips.rs:110`, `tests/key_change.rs:115` | `status.flash = None` became a status tick one hour later, which clears the flash only while no message waits in `later`; no assertion guards it. | PANES-49, REKEY-29 | fixed |

### P13-1: the test of ENV-7 skips the tick of the root

Before dba8e2b, `ends` moved the time of the flash back by five seconds, and `a.tick()` sent
`Msg::Tick` through `update`; the root (`src/core/app/wake.rs:80`) gave the tick to the status,
which showed the next message. Now `arrange` calls `app.status.update(Tick(over))` directly, and the
`a.tick()` after it does nothing. Mutation check: with the line of `wake.rs:80` removed,
`the_messages_of_the_start_show_one_after_another` passes at 0b91b6e and fails at 4668633.

Suggested fix: send the tick through the root at the later time,
`a.send_at(Msg::Tick, zendo::runtime::clock::at(over))`, and drop the `arrange` line and the
`a.tick()` (`test_arrange` goes down by one).

### P13-2: the ratchet does not see most of the ways to write

`Driver::step` takes any closure over `&mut App`, so `a.x = y` became `a.step(|app, _| app.x = y)`
in `tests/work.rs:48,52,54` (`app.overlays.open/close(Overlay::Find)`) and `tests/layout.rs:52`
(`app.overlays.close(Overlay::Help)`), uncounted. `Driver::core()` returns `&mut App`:
`tests/float.rs:758` and `tests/user_config.rs:80` take `cfg` out of a model with it. The tests
that hold a bare `App` write fields directly: `tests/core_messages.rs:186` (`core.state.tree`),
`394-402`, `415-416` (`core.agent.cli.open`, `view`, `pane`), `475` (`core.state.recent.push`).
The Result of dba8e2b says "No test writes into the model past `update` but through `arrange`",
which is not true. With these holes the number 143 does not measure the writes of the tests.

Suggested fix: replace the four `step` writes by `a.open_find()` and the key `esc` (or the close
step of the help); let `core()` return `&App`, and use `commands_of` where a test needs the
commands of `update` without the driver (`tests/find.rs:63-70`, `tests/worktree.rs:462-468`,
`tests/rename.rs:94,170`, `tests/core_messages.rs:84-153`); count in the ratchet also the lines
`.step(|app, _| app.` and the field writes of `tests/core_messages.rs`, or move those writes into
a counted helper.

### P13-3: `arrange` holds writes that a key or a message makes

The doc of `arrange` (`src/runtime/driver_msgs.rs:49`) and the baseline comment limit it to the
world of a test: a mock program, a config file, a saved session, the time of a turn. About 20 of
the 143 lines set user interface state that a key or a message of the core makes:

- `app.quit = true` (6 lines, for example `tests/layout.rs:101`, `tests/start.rs:24`): the key of
  `GlobalAct::Quit`.
- `app.docs.files.ask(FilePrompt::Rename(..))` and `Delete(..)` (`tests/active_panel.rs:52,109`,
  `tests/float.rs:632`, `tests/find.rs:203`, `tests/worktree.rs:604`): the same commits send
  `FilesMsg::Tree { act: TreeAct::File(..), works: false }` for the same question in
  `tests/rename.rs` and `tests/find.rs`.
- `app.docs.files.set_view(..)` (`tests/keymap_hints.rs:115`, `tests/worktree.rs:196`): the step
  `tree::show_tree_view`, which other tests call.
- `app.state.tree = true/false` (`tests/active_panel.rs:102,126`, `tests/keymap_hints.rs:114`):
  `toggle_tree`.
- `app.attention.blink_since(..)` (`tests/attention.rs:214,221`, `tests/view.rs:96`):
  `attention::Msg::Blink { slot, at }` through `attention_msg`.

Suggested fix: send the key or the message for each of these lines and lower `test_arrange`;
keep `arrange` for the world of the test only.

### P13-4: `focus_on` is a second copy of the click

`input::focus_on` sets `app.focus` and sends `ViewMsg::Focus(false)`, as `focus_pane_at` of
`mouse.rs` does, but nothing in the program calls it. If the click changes, the step of the tests
stays as it was. A check with the `ViewMsg::Focus(false)` line removed from `focus_on` keeps all
1571 tests green: the conversions of `a.focus = X` changed no result.

Suggested fix: let `focus_pane_at` call `input::focus_on`, and make `focus_on` `pub(crate)`.

### P13-5: `chat::input` is wider than it needs

The driver is in the crate, so `pub(crate)` was enough for `Driver::composer`. The `pub` lets a
test call the mutator of the chat input past the driver, which step 3 closes.

Suggested fix: make `chat::input` `pub(crate)` again.

### P13-6: the ratchet names one requirement

`the_writes_of_the_tests_into_the_model_are_the_baseline` names MSG-2 (one input of the core).
MODEL-3 ("Only `update` shall change the model") is the requirement that a write of a test breaks.
The count is by line: `a.arrange(|app| {` with two or three writes in the block counts once
(3 blocks).

Suggested fix: name MODEL-3 in the comment of the test; count the writes in a block, or write one
`arrange` for each write.

### P13-7: the messages and the journal state wrong facts

0b91b6e removes `pub` from 47 functions and deletes 5 (52 names in total); its message says 52
become private and five go. `without_chips` and `chip_spans` had no caller already at 22dfda4.
The Result of dba8e2b is not true (P13-2). The journal entry repeats the counts.

Suggested fix: correct the journal now and the message of the squash commit at the end of the
work.

### P13-8: the clear of the flash depends on an empty queue

`flash = None` removed the message that showed. `status::Msg::Tick(now + 1h)` shows the next
message of `later` in its place. Today `later` is empty at these lines (an added assertion of
`flash.is_none()` passes), but nothing says so; in `tests/tips.rs:110` a left message would turn
the case "no message" into a second case "message" without a failure.

Suggested fix: assert `a.status.flash.is_none()` after the line, or give the status a message
that clears the flash.

## Fix review

The fixes of the first round are in ac0e071, the fixes of the second round are in b5e49ed, and the
fix of the third round is in f930c07. Each critic is a critic with a new context that did not write
the fix. The critic read the diff and ran the checks in a separate clone at ac0e071, at b5e49ed for
the second round, and at f930c07 for the third round.

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| P13-1 | ac0e071, `tests/agent_env.rs:256` | a critic with a new context that did not write the fix | accepted | `ends` sends `Msg::Tick` through `update` at the end of the flash. With the status tick of `src/core/app/wake.rs:80` removed, `the_messages_of_the_start_show_one_after_another` fails. |
| P13-2 | ac0e071, `src/runtime/driver.rs`, `src/runtime/driver_msgs.rs`, `tests/core_source.rs:205` | a critic with a new context that did not write the fix | rejected | `Driver::core()` is gone, and `commands_of`, `draw_alone` and `asks_now` keep what the converted tests checked. The check still has gaps. A probe line `a.step(\|app, _\| { app.quit = true; });` passes it, and so does `a.alone(\|app, _\| app.quit = true);`: the check rejects the block form of `arrange` but not the block form of `step`, and `Driver::alone` is a third public closure over `&mut App` that the check does not count. The reason to skip `tests/core_messages.rs` holds for lines 394-416 (no public message sets `cli.view` or `cli.pane` in a bare model) and for line 475 (saved state). It does not hold for line 186: `zendo::app::step::run(&mut core, \|app, cmds\| zendo::app::tree::toggle_tree(app, cmds))` replaces `core.state.tree = true`, and the test passes, as line 187 does for the view. Needed: let the check also fail on `step(\|app, _\| {`, `step(\|app, cmds\| {` and on `alone` closures that write (or on every `step` and `alone` closure whose body is not a call of a `zendo::` path); convert line 186. |
| P13-3 | ac0e071, quit, file questions, tree, tree view, `tests/view.rs:96` | a critic with a new context that did not write the fix | rejected | The converted lines keep what their tests check: the rename question takes the file name, as the old literals did in `find.rs` and `worktree.rs`; `toggle_tree` in `active_panel.rs` leaves the focus in the note, and the old write left the tree hidden, so `key_pane` was not `Tree` before either. With `attention::Msg::Blink` a no-op, `an_animation_changes_only_the_style` fails. The reasons for the three lines that stay are wrong. `TreeAct::New { folder: false }` (`f3` in the tree, `src/core/app/tree.rs:85`) makes the `NewFile` question; with `typ(&mut a, "docs/")` after it, `a_file_name_takes_a_paste_in_one_line` passes. In `tests/attention.rs:214,221`, `attention::Msg::Seen(vec![1])` ends the blink, and `Msg::Blink { slot: 1, at }` starts it again at the new time; the test passes with these two messages. Needed: convert these three lines and lower `test_arrange` by 3. |
| P13-4 | ac0e071, `src/core/app/mouse.rs:239`, `src/core/app/input.rs:17` | a critic with a new context that did not write the fix | accepted | `focus_pane_at` calls `focus_on`, which is `pub(crate)`. With `app.focus = pane` removed from `focus_on`, the click tests of `tests/pane_click.rs` fail, so the click and the step have one body. |
| P13-5 | ac0e071, `src/core/app/chat.rs:270` | a critic with a new context that did not write the fix | accepted | `chat::input` is `pub(crate)`; no test calls it. |
| P13-6 | ac0e071, `tests/core_source.rs:206` | a critic with a new context that did not write the fix | rejected | The test names MODEL-3, and a block of `arrange` fails it. The comment of `test_arrange` in `tests/core-baseline.toml:23` still names MSG-2. `tests/note_to_spec.rs:309` writes two fields in one `arrange` line, `(app.agent.cli.view, app.agent.cli.pane) = (Some(0), Some(0))`, so the count is not one write a line, as the message of ac0e071 says. Needed: name MODEL-3 in the baseline comment; write one `arrange` for each of the two fields. |
| P13-7 | ac0e071, `.agents/handoffs/tea-architecture/progress.md:1531` | a critic with a new context that did not write the fix | accepted | The journal says 47 functions became private and that two of the five deleted ones had no caller before. The messages of 0b91b6e and dba8e2b go away in the squash commit of the branch, as for S11-9. The squash message shall not repeat the claim of ac0e071 that a test changes the model only through messages and steps: the writes of `tests/core_messages.rs` into a bare model stay. |
| P13-8 | ac0e071, `tests/tips.rs:111`, `tests/key_change.rs:116`, `tests/session_names.rs:356` | a critic with a new context that did not write the fix | accepted | Each status tick that ends a flash is followed by `assert!(a.status.flash.is_none())`, also in `session_names.rs`, which the finding did not name. |
| P13-2 | b5e49ed, `tests/core_source.rs:212`, `tests/core_messages.rs:186` | a critic with a new context that did not write the fix | rejected | The forms that the second round named now fail the check: in a run of `the_writes_of_the_tests_into_the_model_are_the_baseline` with a probe file `tests/probe/x.rs`, the check lists `a.step(\|app, _\| { app.quit = true; });`, `a.alone(\|app, _\| app.quit = true);` and the tuple in `arrange`. Line 186 calls `toggle_tree`; with that line removed, `the_first_frame_does_not_wait` fails, so the conversion keeps what the test checks. The reasons to skip lines 394-416 and 475 of `tests/core_messages.rs` hold: `events::agent_msg` is `pub(crate)`, and no message sets `cli.view`, `cli.pane` or `state.recent` in a bare model. The check is a list of two forms that it rejects, and the same write in a slightly different syntax passes it. In the same run, these probe lines pass: `a.step(move \|app, _\| app.quit = true);`, `a.step(\|app: &mut App, _\| app.quit = true);`, `a.step(\|app,_\| app.quit = true);`, `a.step(\|app, _\| std::mem::replace(&mut app.quit, true));`, `a.arrange(move \|app\| { app.quit = true; app.state.tree = true });` and `a.step(set_quit);` with a function of the test. The same regex, applied outside the test, also lets pass a closure body on the next line (`a.step(\|app, _\|` at the end of a line), a write through `zendo::app::step::run(&mut core, \|app, _\| app.quit = true)`, and two `arrange` calls on one line, which count as one. Needed: check the forms that are allowed, not the forms that are not: after each `.step(`, `.alone(` and `step::run(&mut <name>, `, the rest of the line shall match `^(\|\w+, \w+\| )?zendo::`; after each `.arrange(`, the rest of the line shall match `^\|app\| app\.`; and a line shall hold at most one `.arrange(`. A prototype of these rules flags each of the 20 probe lines and no line of `tests/` at b5e49ed. |
| P13-3 | b5e49ed, `tests/text_input.rs:182`, `tests/attention.rs:214,222` | a critic with a new context that did not write the fix | accepted | `a_file_name_takes_a_paste_in_one_line` opens the `NewFile` question with `TreeAct::New { folder: false }` and types `docs/`; the expected text `docs/idea xnotes` shows that the field starts empty, so the test checks the paste as before. `Msg::Seen(vec![1])` and `Msg::Blink { slot: 1, at }` do what `blink_since(1, at)` did: `stop` and then `start`, which keeps the start of a running blink only. With the two `Seen` lines removed, `a_blinking_button_fades_to_the_accent_and_back` fails. `test_arrange` is 126: three lines go, and one line of `note_to_spec.rs` comes (P13-6). |
| P13-6 | b5e49ed, `tests/core-baseline.toml:23`, `tests/note_to_spec.rs:309` | a critic with a new context that did not write the fix | accepted | The comment of `test_arrange` names MODEL-3. `tests/note_to_spec.rs` sets `cli.view` and `cli.pane` in two `arrange` lines, and the check rejects a tuple in `arrange`. No line of `tests/` holds two `.arrange(` calls. |
| P13-2 | f930c07, `tests/core_source.rs:212` | a critic with a new context that did not write the fix | accepted | The check allows only the known forms: after each `.step(`, `.alone(` and `step::run(&mut <name>, `, the rest of the line starts with an optional `\|x, y\| ` and then `zendo::`; after each `.arrange(`, the rest starts with `\|app\| app.`; a line holds at most one `.arrange(`. In a run with a probe file `tests/probe/x.rs`, the check lists each of the 20 probe lines of the last round, among them the closure body on the next line, `zendo::app::step::run(&mut core, \|app, _\| app.quit = true)` and two `arrange` calls in one line; it lists also a bare `.arrange(` at the end of a line, and no line of `tests/`. The forms that still pass need a deliberate detour: a write in an argument of a `zendo::` call (`zendo::app::files::start_write({ app.quit = true; app }, ..)`) or in a block of the value in `arrange`, the call syntax `Driver::step(&mut a, ..)` and `Driver::arrange(&mut a, ..)`, `step::run(&mut *core, ..)`, and `run(..)` after a `use` of `step::run`. `\|app\| app.x.method()` in `arrange` passes by design: the method is a function of the model, and the line counts in `test_arrange`. A step that calls a `zendo::` function that writes a field is a step of the core, as a message is. Skipped, with a reason: the writes into a bare model. `tests/core_messages.rs:394-416` (`cli.open`, `cli.view`, `cli.pane`) and `:475` (`state.recent.push`) stay, because `events::agent_msg` is `pub(crate)` and no public message sets these fields in a bare model. The check does not see a write into a bare model: `core.quit = true`, and `zendo::app::step::run(core, \|app, _\| app.quit = true)` with `core: &mut App`, pass it. Only `tests/core_messages.rs` holds a bare model, and a check of these writes needs a parse of the code. |

## Checks of the conversions that hold

- `to_row(r)` became `reader::Msg::Place { row: r, col: 0 }` (sets `col` and `want` to 0), and
  `select_from(p)` became `Place` + `Select`. A check in `Driver::reader` that failed when `col`
  or `want` was not 0 before a `Place { col: 0 }`, or when an anchor existed before `Select`,
  found no such call in all 1571 tests.
- `ViewMsg::Focus(false)` in `focus_on`: no test result depends on it (P13-4).
- The delete of the first image chip with `home`, `delete`, `end` keys: with the chip delete of
  `ChatAct::Delete` removed, `pasted_images_are_numbered_chips` fails, so the key path still
  checks it.
- `clear_text` and `input_mut().take()` became `ComposerMsg::TakeText`: the chips stay, as
  before; the clear action of the chat uses the same message.
- The five chars deleted at (0, 0) became `TakeText` + `TypeStr(text minus five chars)`: the
  chips and the text are the same; only the cursor and the undo history differ, which the test
  does not check.
- `rename.rs`: the file question now opens before `Tick` at(0), through a step at the time of now;
  the autosave still waits for the tick at(3000), which the test asserts.
- `editor_mut().move_to_end()` and `end()` became `editor::Msg::Cursor` with `usize::MAX`, which
  the editor clamps; `want_x` is not reset, which no converted test reads.
- The 52 names of 0b91b6e appear in no document of `docs/book` or `docs/zendo`. ADR 0027 names
  `App::ask_question`, which was a method before S12 step 1; a decision record keeps its history,
  so no change is needed.

## Checks run

- `cargo nextest run --no-fail-fast` at 0b91b6e: 1571 passed, 3 skipped.
- `cargo clippy --all-targets -- -D warnings`: clean. `cargo test --doc`: ok.
- Mutations in a separate clone: the tick of the status removed (P13-1, at 0b91b6e and at
  4668633); the `ViewMsg` line of `focus_on` removed; the chip delete of `ChatAct::Delete`
  removed; assertions of the `to_row` and `select_from` semantics in `Driver::reader`; an
  assertion of `flash.is_none()` after the status ticks of `tips.rs` and `key_change.rs`.
- Versions: 0.139.133, .134, .137, .138 in `Cargo.toml` and `Cargo.lock`, one patch step for each
  commit. Each message passes `.githooks/commit-msg`. `src/runtime/driver.rs` has 294 lines,
  `driver_steps.rs` 165, `driver_msgs.rs` 55.
- Fix review at ac0e071, in a separate clone: `cargo clippy --all-targets -- -D warnings` clean;
  `cargo nextest run --no-fail-fast` 1572 passed, 3 skipped; `cargo test --doc` ok. Mutations:
  the status tick of `wake.rs:80` removed (P13-1); probe lines in `tests/start.rs` for the check
  of `core_source.rs` (P13-2); `attention::Msg::Blink` a no-op, and the message paths for the
  three lines that stay in `arrange` (P13-3); `app.focus = pane` removed from `focus_on` (P13-4).
  The message of ac0e071 passes `.githooks/commit-msg`; version 0.139.143.
  `src/core/app/input.rs` has 300 lines, the limit.
- Fix review at b5e49ed, in a separate clone: `cargo clippy --all-targets -- -D warnings` clean;
  `cargo nextest run --no-fail-fast` 1572 passed, 3 skipped; `cargo test --doc` ok. Probes: a file
  `tests/probe/x.rs` with nine write lines for the check of `core_source.rs` (three fail it, six
  pass), and 20 write lines and 9 allowed lines against the regex and against a prototype of
  allowed forms. Mutations: the `Seen` lines of `tests/attention.rs` removed; the `toggle_tree`
  line of `tests/core_messages.rs:186` removed. The message of b5e49ed passes
  `.githooks/commit-msg`; version 0.139.146. `tests/core_source.rs` has 298 lines.
- Fix review at f930c07, in a separate clone: `cargo clippy --all-targets -- -D warnings` clean;
  `cargo nextest run --no-fail-fast` 1572 passed, 3 skipped; `cargo test --doc` ok;
  `cargo test --test core_source` 13 passed. Probes: a file `tests/probe/x.rs` with the 20 write
  lines of the last round, a bare `.arrange(` at the end of a line, and 13 lines of other forms;
  the check lists the 21 lines and two of the others (a second step in one line, a space before
  `.step(`), and passes the detours named in the fix review. The message of f930c07 passes
  `.githooks/commit-msg`; version 0.139.148. `tests/core_source.rs` has 306 lines; the limit of
  300 lines of `tests/code_size.rs` applies to `src`, not to `tests`.
