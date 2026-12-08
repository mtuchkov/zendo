---
status: "completed"
date: "2026-12-08"
scope: "branch tea-architecture at 3f9d860f, weight on 44ae58ee..3f9d860f: the tests and the rules (part 8.4d)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the tests and the rules of the branch tea-architecture (8.4d)

This review checks the tests and the test rules of the branch before it becomes one commit on
`main`: traceability, the acceptance tests of the specifications set to `implemented` in 8.3b, the
ratchets of `tests/core-baseline.toml`, the test rules of AGENTS.md, and the documents changed
after 44ae58ee. Each finding has a probe, a mutant or a repeated run as evidence. Result: two tests
fail often under load since ba21fe80, and three source checks miss simple patterns; the
specifications, the four `approved` ones and the documents hold.

## Scope

Reviewed: `tests/traceability.rs` and the 16 `implemented` specifications of
`docs/zendo/internals`, with the acceptance tests that they name; the four `approved`
specifications of open item C45; `tests/core_source.rs`, `tests/core_update.rs` and
`tests/core_update/*.rs` with `tests/core-baseline.toml`; inline test modules, environment and
directory changes, shared statics and timing tests in `tests/` and `src/**/*_tests.rs`;
`docs/milestones/tea-architecture.md` and the documents of `docs/` changed in
44ae58ee..3f9d860f, compared with `main`.

Not reviewed: the product code outside what a mutant or a probe needed; the book; terminal checks.

## Findings

| ID    | Severity | Location                                       | Finding                                                                                                            | Requirement      | Outcome |
| ----- | -------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ---------------- | ------- |
| B4D-1 | medium   | `tests/telemetry.rs:23`                        | Two tests send messages at a fixed real-clock time `t0 + 10 ms`; under load the driver check of ba21fe80 panics.   | MSG-3            | fixed (ace6a072; fix review accepted) |
| B4D-2 | medium   | `tests/core_source.rs:208`                     | The ratchet `test_arrange` and the check of the steps miss `Driver::arrange(&mut a, …)` and `a.step::<()>(…)`.     | MODEL-3          | fixed (ace6a072; fix review accepted) |
| B4D-3 | medium   | `tests/core_update/doors.rs:39`                | `parent_doors` misses a free function and a trait `impl` of a parent that give a `&mut` to a child.                | COMP-11          | fixed (ace6a072; fix review accepted) |
| B4D-4 | medium   | `tests/core_update/cells.rs:96`                | `model_cells` scans only types declared in `src/core`; the model holds `Note`, whose `OnceLock` a draw fills.       | MODEL-2, MODEL-3 | fixed (ace6a072; fix review accepted) |
| B4D-5 | low      | `src/core/app/overlays_tests.rs:48`            | The acceptance test of OVERLAY-2 passes when the view draws the overlays from the top of the stack to the bottom.  | OVERLAY-2        | fixed (ace6a072; fix review accepted) |
| B4D-6 | low      | `src/runtime/exit_tests.rs:10`                 | Two tests change the process static `GO` with no `#[serial]`; under `cargo test` one takes the meaning of the other. | WRITE-7          | fixed (ace6a072; fix review accepted) |
| B4D-7 | low      | `.agents/handoffs/tea-architecture-plan.md:1517` | The plan and the commit 8f73963a say 17 of 21 specifications are `implemented`; the tree has 16.                 | -                | fixed (edd21a84; fix review accepted) |
| B4D-10 | low     | `tests/core_update/cells.rs` (`held_outside`)  | A type from outside the core whose name the core also declares is skipped: a cell in `text::markdown::Kept`, which the model holds, is not counted. | MODEL-2, MODEL-3 | fixed (b1b53b00, 30c2747b, c9de623c; fix review accepted) |
| B4D-11 | low     | `tests/core_source.rs:216`                     | `a.step (…)` and `a.arrange (…)`, with a space before the parenthesis, are neither counted nor refused.            | MODEL-3          | fixed (b1b53b00, 30c2747b; fix review accepted) |
| B4D-12 | low     | `tests/core_source.rs:383`                     | `the_view_names_no_renderer` misses a renderer imported with braces; the defect of S81-121 comes back and every test passes. | VIEW-4           | fixed (b1b53b00, 30c2747b; fix review accepted) |
| B4D-13 | low     | `tests/core_update/doors.rs:60`                | An associated function of another type that takes the parent by `&mut` and gives a child is no door.               | COMP-11          | fixed (b1b53b00, 30c2747b; fix review accepted) |
| B4D-20 | low     | `tests/core_update/cells.rs` (`held_outside`)  | A type alias outside the core is not followed: a field of the model whose type is an alias of `Cell<u8>` in `text::markdown` is not counted. | MODEL-2, MODEL-3 | skipped (the source checks guard against an accidental break of the rule; a deliberate evasion such as this one is out of their scope) |
| B4D-21 | low     | `tests/core_update/doors.rs` (`takes_the_parent`) | A wrapper with a public `&mut Docs` field and `DerefMut` to a child, and a function with a bound `D: BorrowMut<Docs>`, are no doors. | COMP-11          | skipped (the source checks guard against an accidental break of the rule; a deliberate evasion such as this one is out of their scope) |

### B4D-1: two tests fail under load since the clock check of the driver

`an_action_becomes_one_event` (`tests/telemetry.rs:16`) and `every_action_gets_a_time`
(`tests/responsiveness.rs`) take `t0 = Instant::now()`, send a key and draw, and then call
`a.drawn_at(t0 + Duration::from_millis(10))`. The draw sends its messages at the real time of the
driver. When the key and the draw take more than 10 ms, `drawn_at` sends a message before the last
one, and the `debug_assert!` of `Driver::went_to` (`src/runtime/driver_steps.rs:17`, added in
ba21fe80) panics: "a message of the test goes before the last one: Some(563.419µs) earlier".

Evidence: three full runs of `cargo nextest run -j 8` beside another full run: 1, 2 and 2
failures, always these two tests. `--stress-count 60` of the telemetry test under load failed at
the first iteration; `--stress-count 40` of `responsiveness`, `usage` and `telemetry` failed at
the first iteration with both tests. The backtrace names `drawn_at` in the test. The same pattern
is in `an_action_waits_for_the_work_that_it_started` (`tests/responsiveness.rs:70-87`).

Suggested fix: take the times of these tests from the clock of the driver: `let t0 = a.now().instant`,
and let the 10 ms pass with `a.pass(…)` or take each later time as
`a.now().instant.max(t0 + 10 ms)`, so that no message of the test goes before an earlier one.
Check each `drawn_at(t0 + …)` and `send_at(…, clock::at(t0 + …))` of `tests/`.

### B4D-2: two forms of a write into the model that the check does not see

`the_writes_of_the_tests_into_the_model_are_the_baseline` counts the lines with `.arrange(` and
refuses a line where `.step(` or `.alone(` is followed by no call of zendo. A call in the form of
a path, `zendo::runtime::Driver::arrange(&mut a, |app| …)`, has no `.arrange(`; a turbofish,
`a.step::<()>(|app, _| …)`, has no `.step(`.

Evidence: a probe added both lines beside `a.arrange(|app| app.state.tree = true)` in
`tests/wakes.rs:128`, each a write of `app.state.tree`. All 21 tests of `core_source` and `wakes`
passed, and `test_arrange` stayed 2. The same probe with the original line replaced made the
count 1: the ratchet then asks to lower the baseline while two writes stay.

Suggested fix: find the calls with `syn` (a method call or a path call whose last segment is
`arrange`, `step` or `alone`, with any generic arguments), or add `::arrange(`, `::step(`,
`::alone(`, `.step::<`, `.alone::<` and `.arrange::<` to the marks.

### B4D-3: a door of a parent outside its own `impl` is not counted

`Doors` counts the fields of a parent that are not private and the functions of its inherent
`impl` blocks. A free function of the module of a parent that takes the parent by `&mut` and gives
a `&mut` to a child, and an `impl AsMut<Child>` or `DerefMut` of the parent, are ways into the
child past its `update`. `only_update_changes_the_model` does not see them either: `docs`,
`agent` and `jobs` are in `NOT_COMPONENTS`.

Evidence: a probe added to `src/core/docs.rs`
`pub fn b4d_door(docs: &mut Docs) -> &mut Writer { &mut docs.writer }` and
`impl AsMut<Writer> for Docs`. All 29 tests of `core_update` and `core_source` passed, and
`parent_doors` stayed 26.

Suggested fix: in `doors.rs`, also count a free function with any `pub` whose parameters name the
parent by `&mut` (in the files of the parents, where root functions are not the design), and a
trait `impl` of the parent whose functions take `&mut self` or give a `&mut`, other than `update`.

### B4D-4: interior mutability in a type from outside the core

`cells::of_the_core` reads only the files of `src/core`. The model holds `Note` of
`src/docs/notes.rs` (`Files.notes: Latest<Vec<Note>>`, `src/core/app/files_state.rs:41`; the
preview of find, `src/core/app/find_model.rs:31`). `Note.hash` is a `std::sync::OnceLock<String>`
that `Note::text_hash` fills through `&self` (`src/docs/notes.rs:20`, `:56`). The view calls it in
a draw (`src/core/ui/read.rs:77`, `src/core/ui/read_plan.rs:63`). The baseline text of
`model_cells` says that the wider scan found no lock in the model; this one is there and is not
counted. The value is a memo of a pure function, so the screen does not change; the defect is
that the check cannot see a cell of this kind, and a cell with state would pass the same way.

Suggested fix: scan the types that the models of the core hold, also when they are declared
outside `src/core`, or scan `src/docs`, `src/text` and `src/setup` for cells in types that
`src/core` names; then count `Note.hash` with its reason, or make the hash at the creation of the
note.

### B4D-5: the acceptance test of the draw order does not check the order

`the_top_overlay_gets_the_keys_and_is_drawn_on_top` asserts that the screen contains
"change a key". The text shows also when the tips are drawn over the window, because the tips do
not cover that text.

Evidence: a mutant drew the layers in the reverse order (`src/core/ui/overlays.rs:211`,
`in lay.layers.iter().rev()`). The four tests of `overlays_tests.rs` passed. A full run killed the
mutant only with `tests/float.rs::the_key_float_shows_over_the_float`. OVERLAY-2 has a working
test, but not the one that the specification names.

Suggested fix: in the named test, check a cell where the two overlays overlap: it shows the symbol
of the window, not of the tips; or name `the_key_float_shows_over_the_float` in the specification
as a second acceptance test (a reference change).

### B4D-6: a shared static of two exit tests

`saving_shows_over_a_message` and `the_exit_waits_for_the_writes` both use the "held" write, which
waits for the static `GO`, and both set `GO` to `true`. Neither has `#[serial]`. Under nextest each
test has its own process; under `cargo test` the first sets `GO` for the whole process.

Evidence: `cargo test --lib runtime::exit::tests -- --test-threads=1` runs
`saving_shows_over_a_message` first; then the "held" write of `the_exit_waits_for_the_writes`
ends at once, and the test still passes: its first part no longer shows that the exit waits.

Suggested fix: give each test its own gate (a static per test, or a gate in the context of the
fake disk), or mark both with `#[serial(exit_go)]` and reset `GO` to `false` at the start.

### B4D-7: the count of the implemented specifications

The tree has 16 `implemented` specifications of the internals and five `approved` (the four of
C45 and `internals.md`, set back by S81-75). The milestone record says 16, which is true. The
plan line "17 of 21 specifications `implemented`" (state of 2026-12-08) and the body of 8f73963a
say 17.

Suggested fix: write 16 in the plan; the commit on `main` takes its text from the milestone.

### B4D-10: a type from outside the core with the name of a type of the core

Location: `tests/core_update/cells.rs` (`held_outside`, the set `own`). New in the fix review of
ace6a072.

Severity: low (test gap; no such type holds a cell today). Requirement: MODEL-2, MODEL-3.

Problem: `held_outside` follows the names of the field types, and skips each name that a type of
the core declares. Many types that the model holds share a name with a type of the core:
`text::markdown::Kept` (the core has `Kept` in `src/core/app/frozen.rs`), `text::ink::Row` (now in
`Work.recaps`), `text::decor::Text`, the `Pass` and `Live` of `text::markdown`. The model holds
`markdown::Kept` in `find_model.rs:34` and `editor.rs:70`. Probe: a field
`probe_cell: std::cell::Cell<u8>` in `text::markdown::Kept`, with the `OnceLock` of `Note.hash`
put back: `the_models_of_the_core_hold_no_cell` counts 3 and lists `Note.hash` only; the cell in
`Kept` is not counted.

Suggested fix: decide a name by its path: a field type whose path leaves the core
(`crate::text::markdown::Kept`) is followed to the type of that module, and a short name is
followed to the type that the `use` items of its file name; or follow every outside type with a
held name and count its cells, so that a clash gives a false hit and not a miss.

### B4D-11: a step or an `arrange` with a space before its parenthesis

Location: `tests/core_source.rs:216-226` (`the_writes_of_the_tests_into_the_model_are_the_baseline`).
New in the fix review of ace6a072.

Severity: low (test gap; rustfmt does not write this form, and CI does not run rustfmt).
Requirement: MODEL-3.

Problem: the regexes need `.step(`, `.alone(` and `.arrange(` with no space, and the new form
`other` needs `::`. Probe in `tests/wakes.rs`: `a.step (|app, _| app.state.tree = true);` and
`a.arrange (|app| { app.state.tree = true; app.state.show_recap = true });`. The test passes, and
`test_arrange` stays 2. The two original forms of B4D-2 are refused.

Suggested fix: find the calls with `syn` (a method call or a path call whose method is `arrange`,
`step` or `alone`), or allow white space in the marks: `\.\s*(?:step|alone)\s*\(` and
`\.\s*arrange\s*\(`.

### B4D-12: a renderer imported with braces passes the source check of the view

Location: `tests/core_source.rs:383` (`the_view_names_no_renderer`, `RENDERERS`). New in the fix
review of ace6a072.

Severity: low (test gap; the view renders nothing today). Requirement: VIEW-4.

Problem: the check looks for the text `markdown::inked` and the like in each line of
`src/core/ui`. A `use` item with braces or a glob does not have that text. Mutant: `recap_lines`
renders the recap at a miss of the memo of the view, as before S81-121, with
`use crate::text::markdown::{inked as lay_md, plain as lay_plain};`. These tests pass:
`the_view_names_no_renderer`, `the_view_calls_no_renderer`,
`the_recap_is_laid_once_for_its_text_and_width`,
`each_change_of_the_text_or_the_head_gives_another_key` and `the_model_lays_the_rows_of_a_recap`.
The counter of `the_view_calls_no_renderer` cannot see a render at a miss of a memo, because the
fit of `update` fills the memo before the draw.

Suggested fix: parse the files of `src/core/ui` with `syn` and refuse each `use` tree and path that
names a renderer of `text::markdown`, `text::code`, `text::highlight` or `docs::delta`, also with
`as`, braces or a glob; or refuse a `use` of these modules in `src/core/ui` other than a named
list of helpers that do not render (`wrap`, `raw_rows`).

### B4D-13: an associated function of another type is no door

Location: `tests/core_update/doors.rs:60` (`visit_impl_item_fn`). New in the fix review of
ace6a072.

Severity: low (test gap; no such function today). Requirement: COMP-11.

Problem: in an `impl` of a type other than the parent, `visit_impl_item_fn` returns at once, and
`visit_item_fn` sees only free functions. Probe in `src/core/docs.rs`:
`impl Writer { pub fn b4d_in(docs: &mut Docs) -> &mut Writer { &mut docs.writer } }`. All 32
tests of `core_update` and `core_source` pass, and `parent_doors` stays 26.

Suggested fix: in `visit_impl_item_fn`, outside an `impl` of the parent, apply the rule of a free
function: a function that is not private and takes the parent by `&mut` is a door.

### B4D-20: a type alias outside the core with a cell

Location: `tests/core_update/cells.rs` (`field_types`, `held_outside`). New in the fix review of
b1b53b00.

Severity: low (test gap; no such alias today). Requirement: MODEL-2, MODEL-3.

Problem: `held_outside` follows only the structs and the enums outside the core. A field of the
model whose type is an alias outside the core is not followed, and `has_a_cell` sees only the name
of the alias. Probe: `pub type ProbeSeen = std::cell::Cell<u8>;` in `src/text/markdown/mod.rs`, and
a field `probe: crate::text::markdown::ProbeSeen` in `Find` of `src/core/app/find_model.rs`.
`the_models_of_the_core_hold_no_cell` passes. An alias in the core is counted.

Suggested fix: in `held_outside`, also follow a held name to a `type` item outside the core, and
count it when its type has a cell or names a held type.

### B4D-21: a door through a wrapper or a generic bound

Location: `tests/core_update/doors.rs` (`takes_the_parent`, `visit_impl_item_fn`). New in the fix
review of b1b53b00.

Severity: low (test gap; no such code today). Requirement: COMP-11.

Problem: the check finds a door only when the type of a parameter names the parent behind `&mut`.
Two forms in `src/core/docs.rs` pass `the_parents_open_no_door_into_their_children`, and the
library builds with them: `pub struct DocsDoor<'a>(pub &'a mut Docs);` with an
`impl DerefMut for DocsDoor<'_>` that gives `&mut Writer` (no function takes the parent; a caller
builds the struct with its public field), and
`pub fn b4d_generic<D: BorrowMut<Docs>>(docs: &mut D) -> &mut Writer`.

Suggested fix: count a struct of the core, not private, with a field, not private, whose type has
`&mut Parent`; count a function whose generic bounds or `where` clause name the parent when it
takes a `&mut` of that type parameter.

## Checks without a finding

- Traceability: `the_specifications_and_the_tests_agree` passes with both gaps at 0. Each
  acceptance test that the 16 specifications name is a `#[test]` or `#[tokio::test]` function. The
  eight tests added in 8.3b test what their names say: `a_decision_is_a_command`,
  `a_key_gives_a_new_model_and_an_order`, `the_result_of_a_command_comes_back_as_a_message`,
  `the_time_comes_in_the_message`, `a_field_takes_only_the_latest_answer`,
  `an_answer_after_a_cancellation_is_discarded`, `the_view_calls_no_renderer`,
  `a_failed_write_keeps_the_text_as_not_saved`.
- VIEW-4: a probe drew a note with a recap after `update`; the draw rendered nothing, because the
  fit of `update` fills the memo first.
- TICKET-1 (3f9d860f): `an_older_answer_of_the_marks_does_not_replace_a_newer_one` covers the
  marks of the tree.
- The four `approved` specifications: their acceptance tests are not written
  (`each_event_becomes_one_message`, `a_copy_of_the_model_gives_the_same_screen`,
  `the_runtime_does_only_what_the_core_asks`, the three of `async-io`), and MODEL-1 is named by no
  test. Their status `approved` is true.
- The numbers of `tests/core-baseline.toml` are the counts of the checks; `frame_reads = 3` are
  the three lines of `src/core/app/fit.rs`.
- No inline test module with a body; no test changes an environment variable or the current
  directory.
- Timing tests run 20 times under load with no failure: `the_writer_writes_only_the_newest_frame`,
  `the_look_of_a_busy_file_does_not_wait`, `the_exit_waits_for_the_writes`,
  `the_loop_keeps_one_deadline_for_one_quit`, `a_slow_terminal_is_not_in_the_budget`,
  `a_blocked_terminal_does_not_stop_the_loop`, `keys_change_the_screen_while_services_are_slow`,
  and the tests of `tests/tab_waits.rs` and `tests/file_watch.rs`.
- Documents: the changes of requirement text after 44ae58ee (ACT-16, INTER-15, MSG-8, MODEL-7,
  `name~~` in WRITE-8, WRITE-19, WRITE-20, WRITE-23, WRITE-24, WRITE-26, WRITE-27) each have a
  recorded approval of the user in the note of the document or in the plan. The documents changed
  after 44ae58ee are within 1,000 words by the count of `tests/doc_limits.rs`; the baseline is
  unchanged. The milestone stays `draft`, and its record says that the user has not reviewed it.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| B4D-1 | ace6a072: `common::ahead` (the clock of the driver plus 60 s) as the first mark of `an_action_becomes_one_event`, `every_action_gets_a_time`, `an_action_waits_for_the_work_that_it_started` and `the_time_starts_at_the_read_of_the_event`; `usage.rs` marks the draw at `a.now()` | a critic with a new context that did not write the fix | accepted | Fix review of ace6a072: accepted. `Driver::now` is the larger of the clock plus the passed time and the last message, so after the first mark each step goes at the mark, and no mark of the test goes back while the test takes less than 60 s. The helper does not make the tests unable to fail: the mutant `input_read` with `Instant::now()` in place of the time of the message fails three of them. `--stress-count 40` of `telemetry`, `responsiveness` and `usage` beside other builds (load 16 to 42): 40 of 40 passed. The other fixed times of `tests/` (`driver_draw`, `core_messages`, `activity`, `agent_env`, `chat_flows`) start after their steps or at the time of the model. |
| B4D-2 | ace6a072: the regex `other` refuses `::arrange(`, `::step(`, `::alone(` and the turbofish forms | a critic with a new context that did not write the fix | accepted, with B4D-11 | Fix review of ace6a072: accepted. The probe of the finding in `tests/wakes.rs` (`zendo::runtime::Driver::arrange(&mut a, …)` and `a.step::<()>(…)`) fails the test, which lists both lines. The same forms with a space before the parenthesis pass (B4D-11). |
| B4D-3 | ace6a072: `Doors` counts a free function that is not private and takes the parent by `&mut` (not `App`, not `update`, a `pub(super)` function of a child module stays inside), and each function of a trait `impl` of the parent that takes `&mut self` or gives a `&mut`; unit test `a_free_function_or_a_trait_of_a_parent_that_gives_a_child_is_a_door` | a critic with a new context that did not write the fix | accepted, with B4D-13 | Fix review of ace6a072: accepted. The probe of the finding in `src/core/docs.rs` (`b4d_door` and `impl AsMut<Writer> for Docs`) fails `the_parents_open_no_door_into_their_children`: 28 against 26. The baseline stays 26 on the tree. An associated function of another type that takes the parent passes (B4D-13). |
| B4D-4 | ace6a072: `cells::of_the_core` also scans the types from outside the core that the model holds (`held_outside`); `Note` makes its hash in `Note::new`, with no `OnceLock`; unit test `a_cell_in_a_type_from_outside_the_core_that_the_model_holds_counts` | a critic with a new context that did not write the fix | accepted, with B4D-10 | Fix review of ace6a072: accepted. With the `OnceLock` put back, `the_models_of_the_core_hold_no_cell` counts 3 and names `src/docs/notes.rs: Note.hash`. `body` is private and `Note::new` is the one constructor (`Note::of` calls it; the move in `files_ops.rs` and each save in `files_text.rs` make a new note), so the hash is always of the text. The cost is one pass over the text in `Note::new`, beside the copy and the count of lines that are there already; before, a note with a recap was hashed at the first draw after each save. A cell in a type whose name the core also declares is missed (B4D-10). |
| B4D-5 | ace6a072: `the_top_overlay_gets_the_keys_and_is_drawn_on_top` compares the cells where the window covers the tips with the cells of the window with no tips | a critic with a new context that did not write the fix | accepted | Fix review of ace6a072: accepted. The mutant of the finding (`lay.layers.iter().rev()` in `draw_overlays`) fails the named test at `overlays_tests.rs:81`. |
| B4D-6 | ace6a072: a held write waits for a gate of its own (`held:<gate>`, the static list `OPEN`); `the_exit_waits_for_the_writes` checks that the exit took at least 200 ms | a critic with a new context that did not write the fix | accepted | Fix review of ace6a072: accepted. Mutant: an open gate opens every gate (the old shared `GO`). Under `cargo test --lib runtime::exit::tests -- --test-threads=1`, `saving_shows_over_a_message` runs first, and `the_exit_waits_for_the_writes` fails: "2 frames in 10.67ms". On the tree, 23 passed. `--stress-count 300` of `the_exit_waits_for_the_writes`: 300 passed, so the new bound of 200 ms does not fail by itself. |
| B4D-7 | edd21a84: the plan says 16 of 21 specifications `implemented`, and names the text of 8f73963a | a critic with a new context that did not write the fix | accepted | Fix review of edd21a84: accepted. `docs/zendo/internals` has 16 specifications with `implemented` and 5 with `approved`. No other document says 17; the line in `progress.md` is a log of that time. |
| B4D-10 | - | - | - | New in the fix review of ace6a072. |
| B4D-11 | - | - | - | New in the fix review of ace6a072. |
| B4D-12 | - | - | - | New in the fix review of ace6a072. |
| B4D-13 | - | - | - | New in the fix review of ace6a072. |
| B4D-10 | b1b53b00: `held_outside` resolves each field type by its path and the `use` items of its file (`uses_of`, `from_crate`); a short name that no `use` names is a type of the core when the core declares it; unit test `a_type_from_outside_the_core_with_the_name_of_a_type_of_the_core_counts` | a critic with a new context that did not write the fix | rejected | Fix review of b1b53b00: rejected. The probe of the finding (a `Cell` in `text::markdown::Kept`) fails `the_models_of_the_core_hold_no_cell`: 3 against 2, with `Kept.probe_cell`. A glob `use` is not resolved, so a short name that the core also declares goes to the type of the core. Probe: `use crate::text::markdown::*;` in place of `use crate::text::markdown::{Kept, Live, Mark};` in `src/core/editor/geometry.rs`, and a `Cell` in `text::markdown::Live` (the core has a `Live` in `src/core/app/frozen.rs`). The glob form builds, and the check passes; with the braced `use`, it counts the cell. Suggested fix: when a file has a glob `use` of a module outside the core, also follow a short name to the type of that module; or count a clash both ways, so that it gives a false hit and not a miss. |
| B4D-11 | b1b53b00: `writes::of` finds the calls of `step`, `alone`, `arrange` and `step::run` in the syntax tree, also in macros; a step is a function of zendo or a closure with one call of zendo and no assignment, block or macro; a path that ends with a step is refused; unit test `each_form_of_a_write_into_the_model_counts` | a critic with a new context that did not write the fix | rejected | Fix review of b1b53b00: rejected. The probe of the finding in `tests/wakes.rs` fails the test, which lists both lines. Two near forms pass all 17 tests of `core_source`, and `tests/wakes.rs` builds with them. (1) `<zendo::runtime::Driver>::arrange(&mut a, \|app\| { app.state.tree = true; app.state.show_recap = true });`: `visit_expr_path` refuses a path of more than one segment, and with a qualified self type the path has one segment; `test_arrange` does not count the call. The regex `other` of ace6a072 matched this line, so the form of B4D-2 comes back. (2) A write through `std::mem`: `a.step(\|app, _\| zendo::runtime::app_identity().max(u64::from(std::mem::replace(&mut app.state.tree, true))))`, the same with `alone` and `std::mem::take`, and `a.arrange(\|app\| app.state.tree = std::mem::replace(&mut app.state.show_recap, true))`, which writes two paths. Suggested fix: also refuse a path with a `qself` that ends with a step; in `plain`, refuse a call of `replace`, `take` or `swap` of `std::mem`. A legitimate step passes `&mut app.docs` to a function of zendo (`tests/document_text.rs:188`), so a `&mut` alone is no mark. A write through a method of a field as an argument (`app.state.files.clear()`) stays outside what the syntax shows. |
| B4D-12 | b1b53b00: `renderers::named` reads the `use` items of each file of the view and of `src/core/ui/mod.rs` (braces, renames, globs, `self`) and resolves the first name of each path, also in macros; unit test `each_way_to_name_a_renderer_counts` | a critic with a new context that did not write the fix | rejected | Fix review of b1b53b00: rejected. The mutant of the finding (`use crate::text::markdown::{inked as lay_md, plain as lay_plain};` at the top of `src/core/ui/read.rs`, with a call) fails `the_view_names_no_renderer`. `Uses::of` reads only the `use` items at the top of a file, and `resolve` knows only `crate` and those names. Three forms in `read.rs` pass, and the library builds with them: the same braced `use` inside the body of the function; `super::super::super::text::markdown::inked(…)`; and `use crate::text::*;` in a function with `highlight::pieces("rs", lines)`. Suggested fix: collect the `use` items at every level (a visitor of `ItemUse`), resolve `self` and `super` from the module of the file, and treat a glob of `crate::text` or `crate::docs` as one that brings the modules of the renderers. |
| B4D-13 | b1b53b00: in an `impl` of another type, a function that is not private, or any function of a trait `impl`, that takes the parent by `&mut` (also inside another type of a parameter) is a door; unit test `a_function_of_another_type_that_takes_the_parent_is_a_door` | a critic with a new context that did not write the fix | rejected | Fix review of b1b53b00: rejected. The probe of the finding in `src/core/docs.rs` (`impl Writer { pub fn b4d_in(docs: &mut Docs) -> &mut Writer … }`) fails `the_parents_open_no_door_into_their_children`: 27 against 26. A trait `impl` for `&mut Docs` passes, and the library builds with it: `impl<'a> OpenWriter<'a> for &'a mut Docs { fn open_writer(self) -> &'a mut Writer { &mut self.writer } }`. `type_name` gives no name for a reference, so the `impl` counts as one of another type, and the receiver `self` is no typed parameter. Suggested fix: in `visit_item_impl`, also take the parent from `&mut Parent`; in such an `impl`, a function with a `self` receiver is a door. Wrappers and generic bounds: B4D-21. |
| B4D-20 | - | - | - | New in the fix review of b1b53b00. |
| B4D-21 | - | - | - | New in the fix review of b1b53b00. |
| B4D-10 | 30c2747b: `uses_of` gives a glob `use` as the name `*` with its module; in `field_types`, a name alone is also a type of each module outside the core whose glob the file has; unit test `a_type_of_a_glob_with_the_name_of_a_type_of_the_core_counts` | a critic with a new context that did not write the fix | rejected | Fix review of 30c2747b: rejected. The probe of the fix review of b1b53b00 is caught: `use crate::text::markdown::*;` in `src/core/editor/geometry.rs` and a `Cell` field in `text::markdown::Live` fail `the_models_of_the_core_hold_no_cell`: 3 against 2, with `src/text/markdown/kept_live.rs: Live.probe`. A glob of the parent module passes, and the library builds with it: `use crate::text::markdown::{Kept, Mark}; use crate::text::*;` and `live: Option<markdown::Live>`. `from_globs` reads only a path of one name, and `resolve` takes a path of more than one name whose first name no `use` brings as a path of another crate. The renderer check resolves this form (`use crate::text::*;` and `highlight::pieces`). Suggested fix: in `from_globs`, also join each glob module with a path of more than one name. |
| B4D-11 | 30c2747b: `visit_expr_path` also refuses a path with a qualified self type (`qself`) that ends with a step; unit test `each_form_of_a_write_into_the_model_counts` | a critic with a new context that did not write the fix | accepted | Fix review of 30c2747b: accepted. In `tests/wakes.rs`, each probe fails `the_writes_of_the_tests_into_the_model_are_the_baseline` and is named by its line: `<zendo::runtime::Driver>::arrange(&mut a, \|app\| { app.state.tree = true; app.state.show_recap = true });`, which builds; `<zendo::runtime::Driver as B4dSteps>::step(&mut a, …)` with a local trait `B4dSteps`, which builds; the same `arrange` inside `assert!`; and `<zendo::runtime::Driver>::arrange` as a value. The tree passes: 17 tests of `core_source`. |
| B4D-12 | 30c2747b: `Uses::of` reads the `use` items at each level with a visitor of `ItemUse`; `resolve` joins a path with the module of each glob when the result names a renderer; unit test `each_way_to_name_a_renderer_counts` | a critic with a new context that did not write the fix | accepted | Fix review of 30c2747b: accepted. Each probe, a function in `src/core/ui/read.rs` that builds, fails `the_view_names_no_renderer`: `use crate::text::markdown::{inked as lay_md};` in the body with `lay_md(t, 8, false)`; `use crate::text::*;` in the body with `highlight::pieces("rs", lines)`; `use crate::text::markdown::*;` in the body with `inked(t, 8, false)`; `use crate::text::*;` with `markdown::inked(…)` and `code::inked(…)`. The tree passes, also with the `use` items in the function bodies of `src/core/ui/mod.rs`. |
| B4D-13 | 30c2747b: an `impl` for `&mut Parent` is an `impl` of the parent, and each of its functions with a `self` receiver changes the parent; unit test `a_trait_for_a_mut_reference_of_the_parent_is_a_door` | a critic with a new context that did not write the fix | accepted | Fix review of 30c2747b: accepted. Each probe in `src/core/docs.rs` builds and fails `the_parents_open_no_door_into_their_children`: 27 against 26. `impl<'a> OpenWriter<'a> for &'a mut Docs { fn open_writer(self) -> &'a mut Writer { &mut self.writer } }` is named `impl OpenWriter fn open_writer`; `impl ClearWriter for &mut Docs { fn clear_writer(self) { self.writes = Default::default(); } }` is named `impl ClearWriter fn clear_writer`. An `impl` for `&Docs` is no door (unit test). The tree stays at the baseline 26. |
| B4D-10 | c9de623c: `from_globs` joins each glob module with all names of the path but the last, for a path of any length; unit test `a_path_through_a_glob_counts` | a critic with a new context that did not write the fix | accepted | Fix review of c9de623c: accepted. The probe of the fix review of 30c2747b is caught: `use crate::text::markdown::{Kept, Mark}; use crate::text::*;` with `live: Option<markdown::Live>` in `src/core/editor/geometry.rs`, and a `Cell` field in `text::markdown::Live`, fail `the_models_of_the_core_hold_no_cell`: 3 against 2, with `src/text/markdown/kept_live.rs: Live.probe`. The library builds with the probe. With `cells.rs` of c9de623c^, the same probe passes the check (the miss). On the tree, `cargo nextest run -j 8 --test core_update` passes 22 tests: no false hit. A deliberate evasion stays out of scope, as in the row of 30c2747b. |

## Checks run

- `cargo nextest run -j 8 --test core_source --test core_update --test traceability`: 34 passed.
- Mutant B4D-5, full `cargo nextest run -j 8 --no-fail-fast`: 2691 passed, 1 failed (the killer).
- Probes B4D-2 and B4D-3: the named tests passed with the probe in place.
- Full runs under concurrent load: 1, 2 and 2 failures (B4D-1).
- `--stress-count 20` and `--stress-count 40/60` runs as named above.
- `cargo test --lib runtime::exit::tests -- --test-threads=1`: 23 passed (B4D-6).
- The worktree was restored to a clean 3f9d860f after each probe; `cargo clean` at the end.

Fix review of edd21a84 and ace6a072, in a worktree at ace6a072:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run -j 8`: 2,696
  passed, 8 skipped.
- Hand mutants, each killed: `input_read` with `Instant::now()` (B4D-1, three timing tests);
  `Note.hash` as a `OnceLock` again (B4D-4); `.rev()` in `draw_overlays` (B4D-5); one open gate
  opens all, under `cargo test --test-threads=1` (B4D-6).
- Probes, each caught: the two forms of B4D-2 in `tests/wakes.rs`; `b4d_door` and
  `impl AsMut<Writer> for Docs` in `src/core/docs.rs` (B4D-3).
- Probes that pass every test: `a.step (…)` and `a.arrange (…)` (B4D-11); a `Cell` in
  `text::markdown::Kept` (B4D-10); the recap rendered in the view at a miss of its memo through
  `use crate::text::markdown::{inked as lay_md, plain as lay_plain}` (B4D-12); `impl Writer` with a
  function that takes `&mut Docs` (B4D-13).
- `--stress-count 40` of `telemetry`, `responsiveness` and `usage` beside other builds: 40 passed.
  `--stress-count 300` of `the_exit_waits_for_the_writes`: 300 passed.
- Each file was restored from a copy in `/tmp`; the worktree is a clean ace6a072.

Fix review of b1b53b00, in a worktree at b1b53b00:

- `cargo test --test core_source --test core_update`: 17 and 19 passed. The counts of the tree are
  the baseline, so the new checks give no false hit on the tree.
- Probes of the findings, each caught: a `Cell` in `text::markdown::Kept` (B4D-10); `a.step (…)`
  and `a.arrange (…)` (B4D-11); the braced `use` with renames in `src/core/ui/read.rs` (B4D-12);
  `impl Writer` with `pub fn b4d_in(docs: &mut Docs)` (B4D-13).
- Probes that pass the checks: a glob `use` in `geometry.rs` with a `Cell` in `markdown::Live`
  (B4D-10); `<Driver>::arrange(&mut a, …)` and writes through `std::mem` in a step and a world
  (B4D-11); a `use` in a function body, a `super` path and a glob of `crate::text` (B4D-12); an
  `impl` for `&mut Docs` (B4D-13); an alias of a `Cell` outside the core (B4D-20); a `DerefMut`
  wrapper and a `BorrowMut<Docs>` bound (B4D-21).
- The probe forms build: `cargo check --lib` for those in `src`, `cargo test --test wakes --no-run`
  for those in `tests/wakes.rs`. The added fields with a cell were checked by the test only.
- Each file was restored from a copy in `/tmp`; the worktree is a clean b1b53b00; `cargo clean` at
  the end.

Fix review of 30c2747b, in a worktree at 77df779d:

- `cargo test --test core_source --test core_update`: 17 and 21 passed on the tree, before and
  after the probes.
- Probes, each caught: `<Driver>::arrange` and `<Driver as B4dSteps>::step` in `tests/wakes.rs`
  (B4D-11); a braced `use` and three globs in function bodies of `src/core/ui/read.rs` (B4D-12);
  `use crate::text::markdown::*;` in `geometry.rs` with a `Cell` in `markdown::Live` (B4D-10); two
  trait `impl` items for `&mut Docs` (B4D-13).
- Probe that passes the check: `use crate::text::*;` in `geometry.rs` with the field type
  `markdown::Live` and a `Cell` in `Live` (B4D-10).
- The probe forms build: `cargo check --lib` for those in `src`, `cargo test --test wakes
  --no-run` for those in `tests/wakes.rs`. The `Cell` in `Live` got an initializer so that the
  library builds.
- Each file was restored from a copy in `/tmp`; the worktree is a clean 77df779d; `cargo clean` at
  the end.
