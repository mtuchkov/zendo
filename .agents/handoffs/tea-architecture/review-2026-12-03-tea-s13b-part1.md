---
status: "completed"
date: "2026-12-03"
scope: "commit 758a5c62 of the branch tea-architecture (plan S13b, first part; finding R2B-3)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: commit 758a5c62, the models of the root change only by messages

The review covers the refactor of 216 files that puts the mutators of the models of the root
behind messages, makes the fields of `Docs` and `Agent` private, and lets the counters
`model_changers` and `parent_doors` scan `src/core/app` and `src/core/work`. It was done to find a
change of behavior, to check the concerns C25 to C27 of the plan, and to probe the counters. Result:
no change of behavior and no weaker test was found, C25 holds, and the speed is as before; the
counters have three blind spots, and two notes of the plan are not complete.

## Scope

Reviewed: `git diff 758a5c62~1 758a5c62`. Each new message arm was read against the lines that it
replaced in: `fit.rs`, `fit_model.rs`, `fit_place.rs` (float aside and back around the fit and the
draw, the reader `Fit`, `Follow`, `RowsMoved`), `editor.rs`, `editor/read.rs`,
`editor/writer_active.rs`, `chat_view.rs`, `chat_view_msg.rs` (`BeforeFit`, `Fit`, `Release`,
`SettleSelection`), `step.rs`, `held.rs`, `pointer.rs`, `mouse.rs`, `terminal_mouse.rs`,
`selection.rs`, `overlays.rs`, `tab.rs`, `fonts.rs`, `rekey.rs`, `key_hints.rs`, `peek.rs`,
`version.rs`, `worktree.rs` (the recap check), `wake.rs`, `chat_pane.rs`, `chat.rs`, `find.rs`,
`find_msg.rs`, `files_field.rs`, `files_msg.rs`, `tree_msg.rs`, `files.rs`, `at_keys.rs`, `new.rs`,
`docs.rs`, `agent.rs`, `board_link.rs`, `branch.rs`, `main.rs`. The counters
(`tests/core_update.rs`, `tests/core_update/root.rs`) were read and mutated. 24 rewritten tests
were compared with their version of the parent.

Not reviewed: the about 1,700 readers that changed only from a field to an accessor
(`src/core/ui`, most of `tests/`) were not read line by line; the compiler and the tests cover
them. The screen was not compared with a real terminal: no arm that was read gives a reason.

What the review found in order:

- Behavior. No message arm does more, less, or at another moment than the lines before it. The
  float: `FloatAside` and `FloatBack` do what `take_float` and `set_float` did, at the same places
  of `fit` and `draw`; `editor::update` does nothing else for them. The reader: `read::update`
  takes `Fit`, `Follow` and `RowsMoved` before the code that forgets the place of the cursor, so
  the place stays as with the direct call. The chat view: `BeforeFit`, then the live rows, then
  `Fit` (`view_rows` and `fit_rows`), as before. The pointer: both callers read `scroll_step`
  before they send `Scrolled`. The held input, the peek, the rekey generation, the drafts tick,
  the recap check and the start in `main.rs` are equal to the parent.
- C25. At the parent, `Files.branch` is set only by `set_branch`, and `set_branch` is called only
  in `tests/attention.rs:239`, `tests/float.rs:226` and `tests/lofi.rs:24`. The fallback of
  `main_branch` never ran in production: no behavior of the user went with it. The three tests
  now send a real look with the branch and still assert `main` on the screen.
- Tests. 24 tests sampled; all are equal or stronger (list in "Checks run"). The number of tests
  and of `assert` lines is the same at both commits, and no requirement ID was dropped.
- Accessors. No read accessor of `Docs`, `Agent`, `Find`, `Peek`, `FontTip`, `Rekey` or `KeyFloat`
  clones what was borrowed. New allocations of a step: one `Box` for each message
  (`held::Ask::Input`) and three small vectors (`overlays::Msg::Follow`); the probe shows no
  difference.
- Size. No file is over 300 lines (`input.rs` has 300, `files.rs` 299); `tests/code_size.rs`
  passes.

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| S13B-1 | medium | `tests/core_update.rs:278`, `tests/core_update.rs:17` | A function of a parent (`Docs`, `Agent`, `Jobs`) with any `pub` that takes `&mut self` and changes a child, and gives no `&mut` back, is counted by neither counter. | COMP-11 | fixed (bcdba4fb, 2a3972f8) |
| S13B-2 | low | `tests/core_update.rs:188` | A function of a model with any `pub`, any name and one parameter of a type named `Msg` is exempt as "the update of a part", whatever it does. | MODEL-3 | fixed (bcdba4fb, 2a3972f8) |
| S13B-3 | low | `tests/core_update/root.rs:52`, `src/core/app/fonts.rs:109`, `src/core/app/find.rs:258` | C27 is confirmed: a root function in the module of a model reaches its private fields, and the counter does not see it; today such functions only read. | MODEL-3, COMP-2 | fixed (bcdba4fb, 2a3972f8) |
| S13B-4 | low | `src/core/app/shown_held.rs:23`, `src/core/app/shown_part.rs:28` | The counters do not see a change through `&self`: the row cache of the root keeps `Cell` and `RefCell` fields, which change with no `&mut`. | MODEL-3 | fixed (bcdba4fb, 2a3972f8) |
| S13B-5 | low | `src/main.rs:184` | C26 of the plan is not complete: `main.rs` also writes `app.keys.legacy` directly, besides `app.machine` (`:237`) and the two messages outside a step (`:176`, `:239`). | MODEL-3, MSG-2 | fixed (bcdba4fb, 2a3972f8) |
| S13B-6 | low | `src/core/editor/writer.rs:63`, `src/core/app/pointer.rs:24` | The new fields `aside` of `Writer` and `Pointer` hold state that exists only inside one fit or draw; the types allow a float in `float` and in `aside` at once, and no code brings a float back that a panic of the draw left in `aside`. | MODEL-6 | fixed (bcdba4fb, 2a3972f8) |

### S13B-1: a parent function that changes a child

Mutation: `pub fn m6_poke(&mut self) { self.writer = Default::default(); }` in `impl Docs` and
`pub fn m6_agent(&mut self) { self.hold = None; }` in `impl Agent`. Both counters kept their
numbers. `only_update_changes_the_model` leaves the parents out (`NOT_COMPONENTS`), and `Doors`
counts only fields that are not private and functions that give a `&mut` back. No such function
exists today: `update`, `threads_mut` and `board_mut` are the only ones with a `pub` and
`&mut self` in the four parents.

Suggested fix: in `Doors::visit_impl_item_fn`, count each function of the `impl` of a parent that
is not private, takes `&mut self`, and is not `update`; the number of today stays 27.

### S13B-2: the exemption by the name of the parameter type

Mutation: `pub fn m8_sneak(&mut self, _m: Msg) { self.sel = None; }` in `impl Pointer` was not
counted. The exemption is used by `Files::field_update`, `Files::find_update` and
`Files::tree_update`.

Suggested fix: exempt only a function whose name is `update` or ends with `_update`, so that the
exemption is a named convention and a new function with another name is counted.

### S13B-3: a root function in the module of a model (C27)

Mutation: `pub(crate) fn m3_root(app: &mut App) { app.pointer.grab = None; }` at the end of
`pointer.rs` was not counted. A search for a direct write through `app` into a model of the root
found none in the code of today (the writes that exist go to `app.state`, `app.wakes`, `app.red`
and `app.write_failed`, the own state of the root). Root functions read private fields in
`fonts.rs:109`, `:144`, `:146` (`dirs`, `recipes`, `terminal`, `installed`) and in `find.rs` and
`find_list.rs` (`query`, `mode`, `items`, `sel`, `files`, `hits`, `meta`, `regex`), though read
accessors exist for most of them.

Suggested fix: add a count to `tests/core_update/root.rs`: in a file that declares a model of the
root, each free function that takes `&mut App`; lower it by moving these functions to a file of
their own (the model file keeps the type, its `update` and its readers). Until then, name the
blind spot in the comment of `model_changers` in `tests/core-baseline.toml`.

### S13B-4: interior mutability

`HeldRows` (`rows: RefCell`, `used: Cell`) and the counts of `shown_part.rs` (`count`, `sure`,
`counted`) change through `&self`, in a draw too. They belong to the row cache that the plan moves
with 6.4 and 4.4, but the comment of the baseline names only the functions of `Laid` and
`Shown::push_after`.

Suggested fix: name these cells in the comment of `model_changers`, or count the `Cell` and
`RefCell` fields of the types of `src/core/app` and `src/core/work` under a baseline of their own
that goes to 0 with 6.4.

### S13B-5: the note C26 misses a write

Not new in this commit. `app.keys.legacy` is set after `init` and outside a step, like
`app.machine`.

Suggested fix: add `app.keys.legacy` to C26 in the plan; when C26 is done, give the three values
to `init` or to one start message, and send the board and the fonts through a step.

### S13B-6: the `aside` fields

The behavior is the one of the parent: there the float lived in a local of `fit` or `draw` for the
same time, and a panic between the two calls dropped it. The fields are the cost of `fit::draw`
with `&mut App` (`view_takes_mut_app = 1`).

Suggested fix: no change in this part. In the next part of S13b, when the draw of the screen
behind takes the editor as a parameter, remove both fields and the four messages
(`FloatAside`, `FloatBack`, `Aside`, `Back`); record it in the plan entry so that they do not stay.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S13B-1 | `bcdba4fb` | a critic with a new context that did not write the fix | rejected | A `pub fn` with `&mut self` on `Docs` in `docs.rs` is counted (28). The same in the `impl Agent` of `src/core/agent/reads.rs` is not: the doors scan one file for each parent (S13C-1 of the review of the second part). |
| S13B-1 | `2a3972f8` | a critic with a new context that did not write the fix | accepted | The doors read each file of `src/core` for each parent: `m6_door` in the `impl Agent` of `agent/reads.rs` is counted with `m1_poke` in `docs.rs` (`parent_doors` 29; the code has 27). |
| S13B-2 | `bcdba4fb` | a critic with a new context that did not write the fix | accepted | `pub fn m2_sneak(&mut self, _m: Msg)` on `Pointer` is counted (11); the three `*_update` functions of `Files` are free functions named `update`. A free `update` with no message stays exempt (S13C-6, low). |
| S13B-3 | `bcdba4fb` | a critic with a new context that did not write the fix | accepted | `pub(crate) fn m3_root(app: &mut super::App)` in `pointer.rs` fails `a_file_of_a_model_of_the_root_holds_no_root_function`. The six `*_model.rs` files hold the moved code; a field read from a root function is an accessor now. |
| S13B-4 | `bcdba4fb` | a critic with a new context that did not write the fix | accepted | A new `Cell` field of `Pointer` is counted (17), and the baseline names the 16. A `pub static` of a thread, a variant of an enum and a `Mutex` are not counted (S13C-3, low). |
| S13B-5 | `bcdba4fb` | a critic with a new context that did not write the fix | accepted | `init` takes the `Machine` with the fonts and the board, with equal first commands; `main.rs` writes no field after `init`. The keyboard protocol is a step before the first size (S13C-4, low). |
| S13B-6 | `bcdba4fb` | a critic with a new context that did not write the fix | accepted | The two `aside` fields and the four messages are gone; `fit::draw` takes `&App`. 2,714 frames with a float are equal to the parent, cell by cell. |

## Checks run

All in the worktree `.worktrees/critic-s0-s13b` at `758a5c62`, with its own target folder.

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1962 passed, 6 skipped.
- `cargo test --doc`: ok (0 tests).
- `cargo test --release --lib thread_probe -- --ignored --nocapture`, at the commit and at its
  parent on the same machine (commit / parent): first draw 6.09 / 6.43 ms; second draw 1.36 / 1.43
  ms; key + fit + draw 2.60 / 2.63 ms; key after the width back 1.46 / 1.46 ms; rows of the thread
  alone 1.05 / 1.07 ms; the longest counting cycle 2.21 / 2.05 ms; replay of 5,000 items 109.7 /
  108.6 ms. No row is slower than the noise between two runs.
- Mutations of the counters, then `cargo test --test core_update` (the worktree was restored
  after). Counted: `pub fn` and `pub(crate) fn` with `&mut self` on `Pointer`; a `pub(crate)` field
  of `Pointer`; a free `pub fn` that takes `&mut Pointer` or `&mut Option<Pointer>`; a `pub` and a
  `pub(crate)` field of `Docs`; `Docs` functions that give `&mut Files` and `Option<&mut Files>`.
  Not counted: S13B-1, S13B-2, S13B-3.
- C25: `git grep` at `758a5c62~1` for `set_branch`, `.branch()` and `branch:` in `src` and
  `tests`.
- Tests compared with the parent (24): `transcript_rows_tests.rs` (4 tests moved from
  `shown_tests.rs` with the same assertions), `pointer_tests.rs` (4), `commands_tests.rs`
  `held_input_goes_after_the_commands_before_it`, `chat_pane_tests.rs`
  `background_changes_go_to_the_input_of_their_session`, `files_apply_tests.rs`
  `the_parent_routes_an_out_message`, `agent_tests.rs`
  `the_waiting_view_and_the_transcript_talk_in_the_group`, `ui/thread_tests.rs` (3),
  `ui/thread_count_tests.rs` (3), the helper of `version_tests.rs`, `tests/attention.rs`
  `the_sound_button_turns_the_bell_off_and_saves_it`, `tests/float.rs`
  `a_long_path_loses_its_head_to_fit_the_buttons`, the helpers of `tests/lofi.rs`,
  `tests/fonts_tip.rs` and `tests/board.rs`, `tests/document_text.rs` (2). The tests that set
  `busy`, `news` and `turn` still do it through `arrange` and `threads_mut` (`test_arrange` 38,
  `parent_doors`; plan S13a, step 3).
- The commit: the header has 62 characters, the body has `Motivation:`, `Modifications:` and
  `Result:`, the version goes from 0.139.314 to 0.139.315, and no line names a tool.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
