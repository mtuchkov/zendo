---
status: "completed"
date: "2026-12-08"
scope: "commit a58c46be, plan items A1 and A2: the approved texts of WRITE-4, WRITE-34 and TRANS-9, the removal of \"not written yet\", seven new tests, and the internals specifications set to implemented"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: a58c46be, the approved texts and the last acceptance tests of the internals

The commit takes the requirement texts that the user approved on 2026-12-08, removes "not written
yet" where the tests exist, adds the acceptance tests of ASYNC-1, ASYNC-2, ASYNC-3, MSG-1/MSG-2,
CORE-3 and MODEL-1 and a test of WRITE-34, and sets every document of the internals to
`implemented`. The review compared the texts with the answers of the user, checked each named test,
and ran hand mutants against each new test. Result: the texts are correct, and five of the seven
tests fail on their mutants. The CORE-3 test cannot see a command that the runtime adds itself
(A12R-1). The tests of MSG-1/MSG-2 and MODEL-1 each let one mutant pass (A12R-2 to A12R-4). One
specification set to `implemented` has a requirement with no acceptance test (A12R-5).

## Scope

Reviewed: every file of `git show a58c46be`; the plan section "Answers of the user, 2026-12-08"
and the proposed text of S74-6 in `.agents/handoffs/tea-architecture-plan.md`; `src/runtime/executor.rs`,
`src/runtime/terminal.rs`, `src/core/app/wake.rs`, `src/core/app/writes.rs`,
`src/core/app/conflict.rs`; each acceptance test that the changed documents name.

Not reviewed: whether the transcript meets TRANS-9 at run time (`transcript.md` stays `approved`;
the brief asks only for the text); the TUI with a real terminal.

Results that need no finding:

- WRITE-4 is word for word the approved text of S76-55. WRITE-34 is word for word the proposed
  text of S74-6 (plan, item 7.2) and has the EARS form "If …, then the system shall …". TRANS-9
  states what the user asked in W4: the frame lays out and draws only the visible items and a
  bounded margin, so its work does not grow with the transcript.
- No other requirement row changed: the diff of every `| ID |` row shows only WRITE-4 changed and
  WRITE-34 and TRANS-9 added. Neither ID occurs before this commit (`git log -S`), in a `Retired`
  line, or in another document.
- The only change of prose is in `file-writes.md` ("stays on the disk if" to "stays if"). It keeps
  the meaning, and the document is at the 1,000-word limit that `tests/doc_limits.rs` checks.
- Each acceptance test in the 15 documents whose "not written yet" went away is a test
  function, and each names the requirements that its document says it verifies. The ten tests
  still marked "not written yet" (`zendo.md`, `claude.md`, `length.md`, `cli/cli.md`) do not exist.
- The test-only hooks are behind `#[cfg(test)]`: the module `scenario`, the record in `send_at`
  and `subscribe`, and the record in `terminal_effects::run`. `subscribe` is the same call as
  before, moved into a function. `cargo check --lib --bins` builds without the hooks. The commit
  changes no code of `src/core`; `tests/core_source.rs` passes. The loop tests that record are
  `#[serial(shown)]`, as each other test that runs the loop.
- Mutants killed: M1 the blocking read as a `tokio::spawn` task (ASYNC-3 test: the read answers
  first); M2 the commands in order run on the loop (ASYNC-1 test); M3 one result for each frame
  (ASYNC-2 test); M4 the runtime sets `app.screen` at a resize (MSG test); M5b the runtime calls
  `executor.run` directly (CORE-3 test); M7 the exit waits for a held write (WRITE-34 test: the
  exit waited 5 s); M8 `saving_shows` without `app.quit` (four tests of `runtime::exit`).

## Findings

| ID     | Severity | Location | Finding | Requirement | Outcome |
| ------ | -------- | -------- | ------- | ----------- | ------- |
| A12R-1 | medium   | `src/runtime/terminal_effects.rs:22`, `src/runtime/terminal_scenario_tests.rs:208` | The CORE-3 test takes as "asked by the core" each command that goes through `terminal_effects::run`, so a command that the runtime adds itself passes. | CORE-3 | fixed (ead57d90, b5b01b8f; fix review accepted) |
| A12R-2 | low      | `src/runtime/terminal_scenario_tests.rs:152` | The MSG test counts the message of each event, but not extra messages: a paste that also sends a key passes. | MSG-1 | fixed (ead57d90; fix review accepted) |
| A12R-3 | low      | `src/runtime/terminal_scenario_tests.rs:54`, `:149` | The check "the model changes only in `update`" compares screens only, behind the music question, and with blank screens after the resize: a change of `app.focus` by the runtime passes. | MSG-2, MODEL-3 | fixed (ead57d90; fix review accepted) |
| A12R-4 | low      | `tests/view.rs:183` | The MODEL-1 test draws the model before it builds the other visits, so a state outside the model that each visit sets again passes. | MODEL-1 | fixed (ead57d90; fix review accepted) |
| A12R-5 | low      | `docs/zendo/internals/core-and-runtime.md:63`, `docs/zendo/internals/file-writes/write-conflicts.md:68` | `core-and-runtime.md` became `implemented` with CORE-8 and no acceptance test for it in the document; older: WRITE-27, WRITE-28 and WRITE-29 in `write-conflicts.md`. | CORE-8, WRITE-27, WRITE-28, WRITE-29 | fixed (ead57d90; fix review accepted) |
| A12R-6 | low      | `docs/zendo/internals/commands.md:64`, `tests/core_messages.rs:807` | The document calls `the_result_of_a_command_comes_back_as_a_message` a scenario test with a fake disk, but the test uses the real disk and a folder with mode `0o555`. | COMMAND-2 | fixed (ead57d90; fix review accepted) |
| A12R-7 | low      | `tests/core_source.rs` (`the_core_does_not_name_the_runtime`), 13 `*_tests.rs` files under `src/core` | CORE-8 says that the core and its tests shall not name the runtime. The check skips `*_tests.rs`, and 13 test files under `src/core` name `crate::runtime` (mostly `clock`, also `test_folder`, `app_identity`, `perform`). The CORE-8 acceptance entry now says "apart from its unit tests". Found while fixing A12R-5. | CORE-8 | fixed (b5b01b8f; fix review accepted) |
| A12R-10 | low     | `tests/view.rs:183` | The MODEL-1 test builds the visit with the selection first, so a state outside the model that a message sets and no message clears shows in each later screen, and the test passes. | MODEL-1 | fixed (b5b01b8f; fix review accepted) |
| A12R-20 | low     | `src/runtime/terminal_start.rs:69` (`begin`), `src/runtime/terminal_scenario_tests.rs:143` (`begin_recorded`) | The CORE-3 test replaces `begin` with `begin_recorded`, so the code of the program that runs the first commands is never in the test: a command that `begin` adds passes. | CORE-3 | fixed (f577ca2f; fix review accepted) |
| A12R-21 | low     | `tests/core_source.rs:237` (`the_core_does_not_name_the_runtime`) | The check looks for the texts `runtime::` and `crate::runtime`. An import with a new name, such as `use super::super::super::runtime as rt;`, names the runtime, and the check passes. | CORE-8 | fixed (f577ca2f; fix review accepted) |
| A12R-30 | low     | `tests/core_source/runtime_paths.rs:35` (`Uses::resolve`), `:47` (`visit_item_use`) | The CORE-8 check resolves the first name of a path by the first `use` of that name in the file, in any scope, and does not read `extern crate self as z;`. An alias of the crate that shares its name with an earlier `use`, or that `extern crate` brings, names the runtime, and the check passes. | CORE-8 | skipped (the source checks guard against an accidental break of the rule; `extern crate self as z` and an alias that shadows another module are deliberate evasions, as B4D-20/21) |

### A12R-1: the CORE-3 test records the commands of the runtime, not of the core

The record `Did::Asked` is made in `terminal_effects::run`, which every path of the runtime uses:
the commands of `update`, of `started`, of `step::finish` in `leaves`, and of `settle_quit`. A
command that the runtime adds before that call is recorded as a command of the core.

Evidence: mutant M5a in `send_at` (`src/runtime/terminal.rs`):

```rust
let mut commands = crate::core::app::step::update(app, msg, at);
if kind == "Key" { commands.push(crate::core::app::Cmd::Copy("a decision of the runtime".into())); }
```

`the_runtime_does_only_what_the_core_asks` passes. The same decision made with a direct
`executor.run` (M5b) fails the test, so only the path through `executor_run` is unseen.

Suggested fix: record the commands that `step::update` returns inside `Did::Update` in `send_at`,
and the commands of `start.first`, and match each call of a service against those lists, not
against `Did::Asked`.

### A12R-2: an extra message of an event passes

The test asserts that exactly one message matches each event (`Char('j')`, the paste, the click,
the resize). It does not assert that no other input message came.

Evidence: mutant M4c in `on_input`: a paste first sends `Msg::Key` of its first character, then
the paste. `each_event_becomes_one_message` passes, though the paste became two messages.

Suggested fix: count all messages of the kinds of the input (`Key`, `Paste`, `Pointer`,
`Resize`) and assert their number: the four inputs and the quit key.

### A12R-3: the check of "only `update` changes the model" sees little

`screen_of` draws at 80 × 24, and `fit::draw` draws nothing when the size is not the size of the
model; after the resize to 100 × 30 each screen is blank. Before it, the music question covers the
screen: the panic text of M4 shows the click on `Backdrop(MusicQuestion)`. The key, the paste and
the click go to the question, not to the panes.

Evidence: mutant M4b in `on_input`: at a paste the runtime sets
`app.focus = Focus::Claude` before `update`. The test passes.

Suggested fix: answer the music question at the start, as `chat()` does; draw `screen_of` at the
size of the model; and compare, besides the screen, the parts of the model that the screen may not
show, such as the focus and the stack of overlays.

### A12R-4: the copy of the model cannot show a state outside the model

The test draws the screen of the first model at once, then builds the model without the selection,
then the copy. A state outside the model that each visit sets in the same way gives the copy the
same screen.

Evidence: mutant M6: a `static` set by the key `v` and cleared by `Resize` in `step::step`, and
drawn as `SEL` at the top left by `fit::draw`. A probe assertion confirmed that the frame shows
`SEL`. `a_copy_of_the_model_gives_the_same_screen` passes. With one more step, "draw the first
model again after `visited(.., false)` and compare with its first screen", the test fails on M6 and
passes on a58c46be.

Suggested fix: build the model without the selection before the copy, and assert that the first
model, drawn again after that visit, gives its first screen.

### A12R-5: an architecturally significant requirement with no acceptance test

AGENTS.md: "Each specification shall split its requirements into architecturally significant
requirements, with acceptance tests in the same document". The section "Acceptance tests" of
`core-and-runtime.md` verifies CORE-1, CORE-2, CORE-3, CORE-4, CORE-6 and CORE-7, not CORE-8. The
test `the_core_does_not_name_the_runtime` (`tests/core_source.rs:227`) exists and names CORE-8, so
`tests/traceability.rs` passes. `write-conflicts.md` (implemented since 8f73963a) has the same gap
for WRITE-27, WRITE-28 and WRITE-29; tests in `tests/write_conflicts.rs` name them.

Suggested fix: add an acceptance test entry for CORE-8 that names
`the_core_does_not_name_the_runtime`, and entries for WRITE-27 to WRITE-29 that name their tests,
for the review of the user.

### A12R-6: the form of a test is not the form that its document states

`commands.md` says: "scenario test with fake services … a fake disk that deletes the first file and
fails for the second". The test deletes a real file, and makes the second delete fail with
`set_permissions(0o555)` on a real folder.

Suggested fix: change the label to "integration test on a real folder", or make the test use a
fake disk as the document says.

### A12R-7: the unit tests of the core name the runtime

Location: `tests/core_source.rs`, 13 `*_tests.rs` files under `src/core`.

Severity: low. Requirement: CORE-8. Found while fixing A12R-5.

Problem: CORE-8 covers the core and its tests. The source check skips the unit tests of the core,
and 13 of them name `crate::runtime` for a clock, a test folder or a call of the runtime.

Suggested fix: give the core tests their own helpers (a test clock and a test folder that live in
the core or in a shared test module that is not the runtime), make the check read `*_tests.rs`
too, and drop "apart from its unit tests" from the acceptance entry.

### A12R-10: a state outside the model that no message clears passes the MODEL-1 test

Location: `tests/view.rs:183` (`a_copy_of_the_model_gives_the_same_screen`).

Severity: low. Requirement: MODEL-1. Found in the fix review of ead57d90.

Problem: the test builds the visit with the selection first. The fix of A12R-4 draws the first
model again after the visit with no selection, so a state that the other visit clears now shows.
A state that a message sets and no message clears is already set when the test builds the other
visits, and each later screen shows it in the same way.

Evidence: mutant M6b, as M6 with no clear at `Resize`: a `static` in `step::step` set by the key
`v`, drawn as `SEL` at the top left by `fit::draw`. A probe assertion confirmed that the screen of
the visit with no selection starts with `SEL`, though that visit has no `v`. Without the probe,
`a_copy_of_the_model_gives_the_same_screen` passes.

Suggested fix: build and draw the visit with no selection first, before any visit with a
selection, and assert that the same visit, built again after the visit with the selection, gives
that first screen.

### A12R-20: the start of the program is not in the CORE-3 test

Location: `src/runtime/terminal_start.rs:69` (`begin`), `src/runtime/terminal_scenario_tests.rs:143`
(`begin_recorded`).

Severity: low. Requirement: CORE-3. Found in the fix review of b5b01b8f.

Problem: `run_on` takes the function that builds the executor and runs the first commands. The
program gives it `begin`; the test gives it `begin_recorded`, which has its own copy of
`executor_run(&executor, std::mem::take(&mut start.first))`. No test calls `begin`.

Evidence: a mutant in `begin` adds `Cmd::Copy("a decision of the runtime")` to `start.first`
before `executor_run`. `the_runtime_does_only_what_the_core_asks` passes. The same push in
`run_on`, after `started`, fails the test.

Suggested fix: split `begin` into the build of the executor and one function that runs the first
commands, and make `begin_recorded` call that function. Then the only code that the test replaces
is the build of the services.

### A12R-21: an import with a new name hides the runtime from the CORE-8 check

Location: `tests/core_source.rs:237` (`the_core_does_not_name_the_runtime`).

Severity: low. Requirement: CORE-8. Found in the fix review of b5b01b8f.

Problem: the check finds the runtime only by the texts `runtime::` and `crate::runtime`. A path
that ends in `runtime` and gets a new name in a `use` has neither text.

Evidence: a mutant adds a test to `src/core/editor_tests.rs` with
`use super::super::super::runtime as rt; let _ = rt::clock::now();`. The library tests compile and
the mutant test runs; `the_core_does_not_name_the_runtime` passes. The same test with
`crate::runtime::clock::now()` fails the check. `use crate::{runtime as rt};` passes too; no CI
step runs `rustfmt`.

Suggested fix: walk the paths and the `use` trees with `syn`, which the test already uses, and
fail on each path segment `runtime` after `crate`, `zendo` or `super`. A text search for the word
`runtime` also finds the strings of the tests, such as "the runtime does it".

### A12R-30: an alias of the crate still hides the runtime from the CORE-8 check

Location: `tests/core_source/runtime_paths.rs:35` (`Uses::resolve`), `:47` (`visit_item_use`).

Severity: low. Requirement: CORE-8. Found in the fix review of f577ca2f.

Problem: `Uses` keeps the names of all `use` items of a file in one list, and `resolve` takes the
first entry with the name, whatever its scope. A second `use` of the same name in another scope is
never used. `Uses` reads only `use` items, so `extern crate self as z;` brings an alias of the
crate that the check does not know.

Evidence: each mutant is appended to `src/core/editor_tests.rs`. Each one compiles, its test runs
and passes, and `the_core_does_not_name_the_runtime` passes:

```rust
mod other { #[allow(unused_imports)] use std as c; }
#[test] fn mutant_collision() { use crate as c; let _ = c::runtime::clock::now(); }
```

```rust
mod z_alias { extern crate self as z; #[test] fn mutant_extern() { let _ = z::runtime::clock::now(); } }
```

The path `c::runtime::clock::now` resolves to `std::runtime::clock::now`, which is not rooted in the
crate. The alias `use crate as c;` without `mod other` fails the check.

Suggested fix: resolve a path by each `use` of its first name, not only the first one, and fail
when any of them reaches the runtime. Read `syn::ItemExternCrate` with a rename as a `use` of its
crate. Add both mutants to `each_way_to_reach_the_runtime_counts`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A12R-1 | ead57d90: `send_at` records the commands of `update` in `Did::Update`; `leaves` and `begin_recorded` record the commands of the quit and of the start in `Did::Asked`; `terminal_effects::run` records nothing | a critic with a new context that did not write the fix | rejected | M5a as the finding states it (the push right after `update`, before `scenario::updated`) passes `the_runtime_does_only_what_the_core_asks`: the record comes after the push. The same push after the record fails ("a call that no command asked for"). Variant: `start.first.push(Cmd::Copy(..))` after `start.first.extend(started(app))` in `run_on` passes, because `begin_recorded` records `start.first` after the runtime changed it; a command added in `started` passes in the same way. Suggested change: record the commands in the same expression that calls `update` (a function that records and returns them), record the commands of `loading` in the test before `run_on`, and record the commands of `started` where `step::run` returns them. The record hooks are `#[cfg(test)]`; `cargo check --lib --bins` builds. |
| A12R-2 | ead57d90: the MSG test asserts six input messages (`Key`, `Paste`, `Pointer`, `Resize`, `Focus`): the first size, the four events and the quit key | a critic with a new context that did not write the fix | accepted | M4c (a paste first sends `Msg::Key` of its first character) fails `each_event_becomes_one_message` at the count of the inputs. Variant: a resize also sends `Msg::Focus(true)`: fails at the same assertion. |
| A12R-3 | ead57d90: the music question is answered at the start; `state_of` draws at the size of the model and adds the focus, the overlays, the saved state, the size and the quit flag | a critic with a new context that did not write the fix | accepted | M4b (the runtime sets `app.focus = Focus::Claude` at a paste) fails: "the model changed between `update` 14 (Key j) and the next one (Paste)". Variant after the resize: `send` sets a status flash at a `Tick` when the width is 100; it fails between `Frame` and `Tick`, so the screen at 100 × 30 is no longer blank. |
| A12R-4 | ead57d90: the MODEL-1 test draws the first model again after the visit with no selection | a critic with a new context that did not write the fix | accepted | M6 (a `static` set by `v`, cleared by `Resize`, drawn as `SEL`) fails at "the model gives its screen also after another visit". A state that no message clears still passes: A12R-10. |
| A12R-5 | ead57d90: acceptance entries for CORE-8 in `core-and-runtime.md` and for WRITE-27 to WRITE-29 in `write-conflicts.md`; the prose of "The later step" now points to WRITE-21 and WRITE-22 | a critic with a new context that did not write the fix | accepted | The three named tests exist (`tests/core_source.rs`, `tests/write_conflicts.rs:122`, `:171`) and do what their entries state; the WRITE-29 entry names the change of the file only, as the test does. The diff of every `\| ID \|` row is empty. WRITE-21 and WRITE-22 state what the removed prose said. Words after the front matter: `write-conflicts.md` 999 (998 before), `core-and-runtime.md` and `commands.md` below 1,000; `doc_limits`, `traceability`, `core_source` and `code_size` pass. |
| A12R-6 | ead57d90: the test is the fake disk: it takes each delete command of the core and sends `Msg::FileDone`, `Ok` for the first and `Refusal::Failed` for the second; no folder with mode `0o555` | a critic with a new context that did not write the fix | accepted | A delete forced to succeed in `files_apply::file_done` fails at "the failure shows". Variant: `file_done` drops each delete that succeeded; it fails at "the answer of the first delete came". The entry still says "Given the runtime with a fake disk"; the test plays the runtime by hand. |
| A12R-10 | - | - | - | New in the fix review of ead57d90. |
| A12R-1 | b5b01b8f: `of_core` and `stepped` in `src/runtime/terminal.rs` record the commands in the call that returns them from `update`, `started`, `step::finish` and `settle_quit`; `recorded` records `start.first` of the test before `run_on`; `Did::Update` has no commands | a critic with a new context that did not write the fix | accepted | Each mutant pushes `Cmd::Copy("a decision of the runtime")`, and `the_runtime_does_only_what_the_core_asks` fails with "a call that no command asked for" on each: M5a (after `of_core(update(..))` in `send_at`, at a key); the push to `start.first` after `started(app)` in `run_on`; the push after `stepped(..)` in `started`; the push after `stepped(settle_quit)` in `leaves`. A push in the `begin` of the program passes, because the test replaces `begin`: A12R-20. |
| A12R-7 | b5b01b8f: `src/testing.rs` (`cfg(test)`) gives the core tests the time and an app identity; `test_folder` moves to `src/test_folder.rs`, with `runtime::test_folder` as a re-export; two seam tests move to `driver_screen_tests.rs` and `writer_tests.rs`; the check reads `*_tests.rs`; the CORE-8 entry has no exception | a critic with a new context that did not write the fix | accepted | `grep -rn runtime src/core` finds only comments and test names. A core test with `crate::runtime::clock::now()` in `editor_tests.rs` fails `the_core_does_not_name_the_runtime`. `testing` is `#[cfg(test)] pub(crate)` in `src/lib.rs`; `cargo check --lib --bins` builds. The integration tests, with 48 uses of `zendo::runtime::test_folder`, build (`cargo clippy --all-targets -- -D warnings` is clean). The moved tests `the_view_calls_no_renderer` and `a_new_note_at_the_old_name_does_not_write_over_the_moved_note` have the same steps and assertions, and pass. An import with a new name passes the check: A12R-21. |
| A12R-10 | b5b01b8f: the MODEL-1 test draws the visit with no selection first, builds it again after the visit with the selection, and asserts the same screen | a critic with a new context that did not write the fix | accepted | M6b (a `static` set by `v` in `step::step`, cleared by no message, drawn as `SEL` at the top left at the end of `fit::draw`) fails at "the visit with no selection gives its screen also after the other visit"; the left screen starts with `SEL`. Variant: `SEL` drawn at the bottom left in `ui::draw` after `draw_into` and before `draw_saving` fails at the same assertion. Drawn before `draw_into`, the screen covers it and nothing shows. |
| A12R-20 | - | - | - | New in the fix review of b5b01b8f. |
| A12R-21 | - | - | - | New in the fix review of b5b01b8f. |
| A12R-20 | f577ca2f: `begin` calls `begin_with` with the services of the disk; `begin_with` sets the telemetry, starts the update check and runs the first commands; `begin_recorded` and `begin_slow_delete` call `begin_with` with fake services | a critic with a new context that did not write the fix | accepted | The mutant of the finding, `start.first.push(Cmd::Copy("a decision of the runtime"))` before `executor_run` in `begin_with`, fails `the_runtime_does_only_what_the_core_asks` with "a call that no command asked for". Variant: the same push in `begin`, before the call of `begin_with`, passes. `begin` is one call and `services` only builds the executor; this is the seam that the suggested fix allows, so no new finding. |
| A12R-21 | f577ca2f: `runtime_paths::of` walks the `use` trees (groups, renames, globs, `self`) and the paths, also in the tokens of a macro, with `syn`, resolves their first name by the `use` items of the file, and fails a path where `runtime` follows `crate`, `zendo`, `super` or `self` | a critic with a new context that did not write the fix | accepted | Each mutant in `src/core/editor_tests.rs` fails `the_core_does_not_name_the_runtime`: `use super::super::super::runtime as rt;` with `rt::clock::now()`; `use crate::{runtime as rt};`; `use crate as c;` with `c::runtime::clock::now()`. `pub use crate::runtime::clock as rclock;` in `src/core/editor.rs` fails. On f577ca2f the check passes on the tree, so its strings and comments give no false hit; `each_way_to_reach_the_runtime_counts` shows the same for `tokio::runtime`. An alias that shares its name with an earlier `use`, and `extern crate self as z;`, pass: A12R-30. A re-export outside the core, such as `pub(crate) use crate::runtime::clock as rclock;` in `src/testing.rs`, passes too; the core then names `crate::testing`, not the runtime, so CORE-8 does not cover it. |
| A12R-30 | - | - | - | New in the fix review of f577ca2f. |

## Checks run

- `cargo nextest run` of the seven new tests, `a_quit_while_a_text_is_in_no_file_stays_once`, and
  the binaries `traceability`, `doc_limits`, `core_source` and `code_size`: 35 passed.
- `cargo test --test traceability -- --nocapture`: no gap of the internals.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo check --lib --bins`: the build without the test hooks compiles.
- Mutants M1 to M8 as listed above, each run on the test that it targets; M8 on 381 tests that
  name a quit, an exit, a write or `saving`. The worktree was restored to a58c46be after each one.
- Fix review of b5b01b8f: `cargo clippy --all-targets -- -D warnings` clean; `cargo check --lib
  --bins` builds; `cargo nextest run`: 2,869 of 2,870 passed. The one failure,
  `a_nohup_child_of_the_program_survives_the_end`, is in a file that the commit does not change,
  and passed when run again alone. Each mutant above ran on the test that it targets; the worktree
  was restored to b5b01b8f after each one.
- Fix review of f577ca2f: `cargo nextest run --test core_source`: 18 passed. Each mutant above ran
  on the test that it targets; the two mutants of A12R-30 also ran as library tests and passed. The
  worktree was restored to f577ca2f after each one.
