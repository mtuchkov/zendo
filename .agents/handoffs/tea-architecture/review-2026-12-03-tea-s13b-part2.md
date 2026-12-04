---
status: "completed"
date: "2026-12-03"
scope: "commit bcdba4fb of the branch tea-architecture (plan S13b, second part; findings S13B-1 to S13B-6)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: commit bcdba4fb, the draw takes a shared model

The review covers the refactor of 127 files that gives the view a `Pass` (the note pane or the
float) in place of the swap of the float in the model, so that `fit::draw` takes `&App`, and the
fixes of the findings S13B-1 to S13B-6 of the review of the first part. It was done to find a
screen or a model that differs from the parent with a float open, to probe the counters, and to
compare the start. Result: no change of behavior was found (2,714 frames are equal to the parent,
cell by cell); one counter has a blind spot of the kind of S13B-1, and no test of the repository
guards the pass of `fit` or the selection of the screen behind a float.

## Scope

Reviewed: `git diff bcdba4fb~1 bcdba4fb`. Read line by line: `editor/pass.rs`, `editor.rs`,
`editor/read.rs`, `editor/writer.rs`, `editor/writer_active.rs`, `app/fit.rs`, `fit_model.rs`,
`fit_place.rs`, `pointer.rs`, `new.rs`, `step.rs`, `msg.rs`, `main.rs`, `tui/mod.rs`,
`runtime/driver.rs`, the diff of each file of `src/core/ui`, the root readers that got a pass
(`info.rs`, `branch.rs`, `chip_keys.rs`, `note_tabs.rs`, `terminal.rs`, `work/mod.rs`), the three
counter files of `tests/core_update/`, and every changed test line that is not only a new
`Pass` argument. The six `*_model.rs` files were compared with the files that they left: the code
is moved, and a field read became an accessor.

Not reviewed: the screens `Base::Hold` and the full-screen terminal, a peek, the external
question, the chip window and the worktree popup with a float open were not driven by the probe
(the static search covers their code). No real terminal was started. The speed was not measured:
the commit adds no work to a draw.

What the review found in order:

- The view. `src/core/ui` has one read of the writer that takes no pass, `selection` in
  `mod.rs:107`, which is correct. Each root reader that the view calls and that reads the editor
  takes the pass; the other root readers that the view calls read no editor.
- The screens. A probe (`tests/zz_probe.rs` in the worktree of the review) drives 23 states (read
  and write mode, each with a scroll and a selection, the chat, the tree, the delta, the find
  panel, a code file, tabs, a mouse selection, the help, the theme picker, "say it here") at two
  sizes: a float opens, text, a keyboard selection, 9 clicks, presses and drags behind the float,
  the wheel, a click, the wheel and a drag in the float, 4 resizes, a long float, 6 keys, the
  close, a second float. Each of 59 frames of a run is dumped with its text, its styles, the
  cursor, the hit map and the model in front. The dumps of the commit and of the parent are equal,
  except the version line of the help and one spinner that follows the clock.
- The audit. With a temporary instrument (a flag set around the screen pass of `fit` and of
  `draw` while a float is open, and a record in each front accessor of `Writer`, in `Seen` and in
  `Pointer::sel`), the 2,085 tests and the probe made no front read in a screen pass. The only
  records are `editor.rs:134` and `:138`, where `update` takes the active editor before it
  looks at the message; the messages of the screen pass that come there (`Hold`, `Document`,
  `NoDocument`) change only the note pane.
- `fit`. The order is the one of the parent: the screen with the note pane, the rectangle of the
  float from the layout of the screen, then the editor of the float. `Msg::Screen` takes the float
  out for one update of the editor or of the reader and puts it back.
- The start. The fonts and the board reach the model in `init` in place of after it; the board
  opens with no ask, and the first commands are equal (`init_takes_the_facts_of_the_machine`).
  `keys.legacy` gets the value of the parent before the first key.
- Tests. Besides the new tests, each changed test line differs only by the new argument. One test
  is gone with its messages (`the_selection_goes_aside_and_comes_back`); see S13C-2.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S13C-1 | medium | `tests/core_update.rs:276`, `src/core/agent/reads.rs:6` | The doors scan one file for each parent; `Agent` has a second `impl` in `agent/reads.rs`, and a `pub fn` with `&mut self` there is not counted. | COMP-11 | fixed (2a3972f8) |
| S13C-2 | medium | `tests/float.rs:829`, `src/core/app/fit.rs:32`, `src/core/ui/mod.rs:106` | No test fails when `fit` corrects the screen behind a float with the front pass, or when the screen behind shows the mouse selection of the float. | FLOAT-8, FLOAT-2 | fixed (2a3972f8) |
| S13C-3 | low | `tests/core_update/cells.rs:49`, `tests/core_update/cells.rs:34` | `model_cells` does not count a `pub static` of a thread, a cell in a variant of an enum, or a `Mutex` or an atomic. | MODEL-3 | fixed (2a3972f8) |
| S13C-4 | low | `src/tui/mod.rs:78` | The keyboard protocol comes as a step before the first size: one step with a fit for the default screen of 80 by 24 runs that the parent did not run, and no test covers the line. | MSG-2 | fixed (2a3972f8) |
| S13C-5 | low | `src/core/app/new.rs:114`, `src/core/app/new.rs:116` | `init` takes the fonts and the board out of `app.machine`: the model keeps two fields that are empty after the start. | - | fixed (2a3972f8) |
| S13C-6 | low | `tests/core_update.rs:188` | A free function named `update` is exempt whatever it takes: `pub fn update(p: &mut Pointer)` with no message is not counted. | MODEL-3 | fixed (2a3972f8) |

### S13C-1: the second `impl` of a parent

Mutation: `pub fn m6_door(&mut self) { self.hold = None; }` in the `impl Agent` of
`src/core/agent/reads.rs`: `parent_doors` stayed 27. The same function in `src/core/docs.rs`
(`m1_poke`) is counted, 28. `reads.rs` is a module under `agent.rs` and reaches the private fields
of `Agent`.

Suggested fix: scan the file of the parent and each file of its module tree (`mod` and `#[path]`,
as `root::included` does for the root), or every file of `src/core`, for an `impl` of the parent.

### S13C-2: the pass of `fit` and the selection behind the float have no test

Mutations, each with `cargo nextest run`:

- `fit_screen(app, cmds, Pass::Front)` in `fit.rs:32`: 2,085 passed. The probe sees it in all 46
  runs: the note pane behind the float keeps an old scroll.
- `selection` gives the selection in each pass: 2,085 passed. The probe sees it in all 46 runs:
  the status row behind the float shows the hints of a mouse selection.
- `ui::draw(f, app, at, Pass::Front)` in `fit::draw`: two tests fail
  (`the_float_hides_the_panes_and_the_hints`, `a_draw_with_a_float_open_leaves_the_model_equal`).

The comment of the new test says that the screen behind draws "with no selection of the mouse";
the test asserts only that the model is equal, that the float shows its text, and that the top
line names the file. The test that left with `Aside` and `Back` was the only one of that rule.

Suggested fix: in `a_draw_with_a_float_open_leaves_the_model_equal`, assert that the status row
has no hint of the mouse selection and that no cell outside the float has the colors of the
selection. Add a test of `fit`: a note in read mode with a scroll, a float, a resize; then
`seen(Pass::Screen).view()` has the scroll and the cursor of the same resize without a float.

### S13C-3: cells that the counter does not see

Mutations, all not counted: `pub static M7A: std::cell::Cell<u8>` in a `thread_local!`;
`pub enum M7c { A(std::cell::RefCell<u8>) }`; a struct with a `std::sync::Mutex<u8>` and an
`AtomicU8`. Counted: a `Cell` field of `Pointer` (17).

Suggested fix: take each line of a `thread_local!` that has `static` and `Cell<`, whatever its
`pub`; visit `syn::ItemEnum` as well; add `Mutex`, `RwLock`, `OnceLock`, `LazyLock` and the
`Atomic` types to the names, or state in the baseline that only the cells of a thread count.

### S13C-4: a step before the first size

In the parent, `main.rs` wrote `app.keys.legacy` with no step, and the first step was the size.
Now `Msg::Keyboard` is a whole step: `fit` runs with `sized` false for 80 by 24, and its
commands go to the executor. The model is blank then, so nothing that the user sees differs.
`tui::run` is called only by `main.rs`, so no test runs line 78 (not mutated); the arm of the
message has a test, `the_keyboard_protocol_comes_as_a_message`.

Suggested fix: send `Msg::Keyboard` after the first `Msg::Resize`, so that the first fit has the
size of the terminal as before; no test is asked for the line.

### S13C-5: start input in the model

`place` in `new.rs` empties `app.machine.fonts` and `app.machine.board`; the font list and the
board hold the values from then on. A reader of `app.machine` finds no fonts and no board.

Suggested fix: let `init` take the two values out of the `Machine` before it builds `App`, and
keep in `App.machine` only the version and the date format; or give them to `init` in a type of
their own.

### S13C-6: the name `update` alone

By the new rule, a free function of the module of a model with the name `update` is its update
(`files_field::update`, `files_tree::update`, `files_find::update`). The check does not ask for a
message: `pub fn update(p: &mut Pointer) { p.grab = None; }` at the end of `pointer.rs` is not
counted, beside `Pointer::update`.

Suggested fix: exempt a free `update` only when it takes, besides the model, one parameter whose
type name is `Msg` or ends with `Msg`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S13C-1 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | `doors::of_the_files` reads each file of `src/core` for each parent. The mutation `m6_door` in the `impl Agent` of `agent/reads.rs` and `m1_poke` in `docs.rs` give `parent_doors` 29; the code has 27. |
| S13C-2 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | The three mutations of the pass, each with `cargo nextest run --test float`: `fit_screen(.., Pass::Front)` fails `the_fit_corrects_the_note_pane_behind_a_float`; `selection` in each pass fails `a_draw_with_a_float_open_leaves_the_model_equal`; `ui::draw(.., Pass::Front)` fails that test and `the_float_hides_the_panes_and_the_hints`. |
| S13C-3 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | The mutations give `model_cells` 21: a `Cell` field, a `pub static` of a thread, a `Mutex` and an atomic field, and a `RefCell` in a variant. The code stays at 16. |
| S13C-4 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | `Msg::Keyboard` is sent after the first `Msg::Resize` (read; no test runs `tui::run`). The first fit has the size of the terminal, as in the parent of `bcdba4fb`. |
| S13C-5 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | `App.machine` is `Facts { version, dates }`; `init` takes the `Machine` apart before it builds `App`, and `place` gets the fonts and the board as parameters. The messages and their order are the ones before. |
| S13C-6 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | `pub fn update(p: &mut Pointer)` with no message at the end of `pointer.rs` is counted (`model_changers` 12 with `m2_sneak`); the three free `update` functions of `Files` take a message and stay exempt (10). |

## Checks run

All in the worktree `.worktrees/critic-s0-s13b2` at `bcdba4fb`, with its own target folder
(removed with `cargo clean` at the end).

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 2,085 passed, 6 skipped.
- `cargo test --doc`: ok (0 tests).
- The probe `tests/zz_probe.rs` (left in the worktree, not in the commit), run at `bcdba4fb` and at
  `bcdba4fb~1` in the same worktree: 46 runs, 2,714 frames. After the mask of each `HH:MM` and of
  the version line: 45 files equal; `chat-from-write-160` differs in 6 rows by the spinner of
  "starting zendo-mock-agent", which follows the clock (also with no float). In each frame the
  draw alone gives the buffer of the fit with the draw.
- The audit of front reads in a screen pass (temporary edits of `pass.rs`, `writer.rs`,
  `writer_active.rs`, `pointer.rs`, `fit.rs`; reverted): the whole suite and the probe; records
  only at `ui/mod.rs:107`, `editor.rs:134` and `editor.rs:138`.
- Mutations of the pass (reverted): see S13C-2.
- Mutations of the counters, then `cargo test --test core_update` (reverted). Counted: `pub fn
  m1_poke(&mut self)` on `Docs` (`parent_doors` 28); `pub fn m2_sneak(&mut self, _m: Msg)` on
  `Pointer` (`model_changers` 11); `pub(crate) fn m3_root(app: &mut super::App)` in `pointer.rs`
  (`a_file_of_a_model_of_the_root_holds_no_root_function` fails); a `Cell` field of `Pointer`
  (`model_cells` 17). Not counted: S13C-1, S13C-3, S13C-6.
- The start: `board_link::Msg::Open` gives no out and leaves no ask, so `Msg::Send` at the end of
  `init` sends nothing; `fonts::Msg::Place` is the message of the parent; `kitty()` is read after
  `terminal_on`, as before.
- The commit: the header has 40 characters, the body has `Motivation:`, `Modifications:` and
  `Result:`, the version goes from 0.140.12 to 0.140.13, and no line names a tool.

Checks of the fixes, in the same worktree at `2a3972f8` (target folder removed at the end):
`cargo clippy --all-targets -- -D warnings` with no warning, `cargo nextest run` 2,089 passed and 7
skipped, `cargo test --doc` ok. The mutations of the counters and of the pass were run again and
reverted; the probe of the screens was not run again, since the fix changes no file of the view.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
