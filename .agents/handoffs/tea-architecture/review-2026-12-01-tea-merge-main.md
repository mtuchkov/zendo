---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, merge commit 34bd9ee (origin/main c08491a into bbdeb3a): the hand port of PR #61 (profile files) and PR #58 (save of a trust record)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: the merge of main into tea-architecture (34bd9ee)

The review checks that the merge ports the changes of main faithfully to the moved code. Main
changed `src/app/*`, `src/agent/work/*`, `src/ui/*` and `src/main.rs`; the branch has these as
free functions in `src/core/app/*`, `src/core/work/*`, `src/core/ui/*`, with commands that the
runtime performs. The diff of main (`git diff 24b2f21 c08491a -- src tests`) was compared hunk by
hunk with the diff of the merge (`git diff bbdeb3a 34bd9ee -- src tests`). Result: every change of
main is in the branch, with the same behaviour; the review found two small defects of the port, one
test gap, and one defect of PROFILE-16 that main has too.

What the review confirmed:

- `src/setup/**`, `src/board/**` and the new test files of main are byte-identical in the branch
  (`git diff c08491a 34bd9ee -- src/setup/config src/board` is empty; the other differences of
  `src/setup` come from the branch before the merge).
- PROFILE-11: every read of the user config in the TUI goes through `layers::load` with the
  profile: the start (`main.rs:231`, `runtime/driver.rs:44`), the tips (`Cmd::LoadTips`,
  `perform.rs:98`) and the keymap after a write (`keys_now`, `perform.rs:192`). Main read the
  same places (`App::new`, `start_tips`, `reload_keys`). No read or write of the config in
  `src/core` or `src/runtime` is left without the profile.
- PROFILE-23: `Cmd::SetConfig` carries the profile; the runtime picks the file with
  `layers::file_for` and `Setting::key()` (`sound`, `music`, `tips`), as main did in `attention`,
  `music` and `tips`. `Cmd::WriteKeys` passes `layers::profile_file` to `write_keys`, as main's
  `save_keys`. The choice of the file is IO and stays in the runtime: the core adds no IO.
- PROFILE-14: `say_offline` (chat and question), `cli_off` (`open_cli`, `start_cli`, also
  through `AgentOut::StartCli`, which was main's `hold.rs` path), `naming_off` in `name_image`,
  `name_tick` and `title_tick`, and `offline` for an error of `env` or `agent` in `main.rs`.
- The light models: main's `light()` filtered the name model, its API and the API of the key
  hints at the start. The branch filters the name model in `new::init` and both APIs in
  `api_found` (`new.rs:101`). The conditions are the same (`light_off` = `agents_error()` or the
  key in `off`). An API that main found with the default model when the name model was cut is
  also found by the branch's `FindApi { names: None }` and cut in `api_found`. A later
  `LinkMsg::Api` comes only from `ApiChecked`, which follows only a `StartApi(Some)`, so it cannot
  bring an API back; even then, the three naming paths check `naming_off` first, as in main. The
  hints with no agent are off through `agents_error()` in `light_off`, as main's `no_agent`.
- PROFILE-16: `Float.error`, the guard in `close_float` and `key_float` (the same match, with
  `WriteAct::Done` and `GlobalAct::Quit`), and the error drawn in red in place of the note.
- PROFILE-19: `App::red`, `flash_red`, the red status text, and the errors flashed first in
  `open_app`.
- Tests: `tests/float.rs` and `tests/user_config.rs` differ from main only in the API of the
  driver (`docs.writer`, `agent.link`, `tips_msg`, `attention_msg`, `LinkMsg::Api` for
  `set_api`). The driver performs `LoadTips` and `SetConfig` at once, so the asserts of
  `the_buttons_write_the_file_that_sets_the_setting` keep their meaning.

## Scope

Reviewed: the merge commit 34bd9ee against bbdeb3a and c08491a, in `src` and `tests`; the
requirements PROFILE-11, PROFILE-14, PROFILE-16, PROFILE-19 and PROFILE-23 in
`docs/zendo/profile-files.md` and `docs/zendo/profile-errors.md`.

Not reviewed: the code of main itself (PR #61, PR #58), except where the port depends on it; the
docs of the merge; commit 22dfda4 (handoff journal only).

## Findings

| ID  | Severity | Location                                               | Finding                                                                                                                                                        | Requirement | Outcome |
| --- | -------- | ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- | ------- |
| R-1 | medium   | `src/core/app/chat.rs:149`, `src/core/app/wake.rs:75`  | A paste goes into the float with the notes off, and the autosave or `[ → spec ]` then writes a note; inherited from main, not caused by the port.              | PROFILE-16  | fixed   |
| R-2 | low      | `src/core/app/float.rs:46`                             | The close of a float with the notes off returns before `place_when_open`, so a place that came under the float does not apply at its close.                    | FLOAT-3     | fixed   |
| R-3 | low      | `src/core/app/new.rs:101`, `tests/float.rs:751`        | No test covers the filters of `api_found`: the test of PROFILE-14 puts the API in with `LinkMsg::Api`, past the filter, and `hint_models` off has no test.     | PROFILE-14  | fixed   |
| R-4 | low      | `src/core/app/info.rs:154`                             | The new functions went between the doc comment of `flash_each` and the function: `agents_off` has the doc of `flash_each`, and `flash_each` has none.          | -           | fixed   |

### R-1: a paste writes a note while the notes are off

`key_float` drops every key of a float with an error, but a paste does not go through it.
`paste_in` (`chat.rs:149`) sees the float as the active panel and sends `TypeStr` to its editor.
The editor is in write mode and dirty, so `settle_times` (`wake.rs:75`) saves it after 1.5 s, and
`write_note` gives it a new path in the notes folder of the run (`data_dir()/notes-off` when the
notes are off). A click on `[ → spec ]` does the same through `float_to_spec`
(`spec.rs:108`), which calls `files::save` before `close_float`. Main has the same paths
(`App::paste_in`, the autosave in `files.rs:120`, `float_to_spec`), so the port kept the defect;
`the_float_shows_the_error_of_the_notes` types keys only and does not see it.

Suggested fix: make the float with an error take no text: in `paste_in`, return when the float has
an error; and let `files::save` (or `write_note`) do nothing for a float with an error, which also
covers the autosave and `float_to_spec` (that one should then close the float and stop). Add a
test that pastes into the float with `notes_off`, waits past the autosave, clicks `[ → spec ]`,
and finds no new note.

### R-2: the place under a float with the notes off

The branch added FLOAT-3's deferred place (`place_when_open` after `CloseFloat`, test
`a_place_that_came_under_the_float_applies_at_its_close`). The port of main's PROFILE-16 guard
returns from `close_float` right after `CloseFloat` and skips it, so a step or a jump that came
while the float showed the error waits until the next open of a document.

Suggested fix: in the error path of `close_float`, call `crate::app::files::place_when_open`
after `CloseFloat`, or restructure `close_float` so that only the save, the title and the recent
file depend on the error.

### R-3: the filters of `api_found` have no test

`a_broken_strict_setting_names_no_note` sends `LinkMsg::Api(Some(..))` directly, as main's test
called `set_api`. The test then holds through the `naming_off` guards of `title_tick` and
`name_tick` alone: removing `names.filter(..)` or `hints.filter(..)` from `api_found` keeps every
test green. With `hint_models` off (or `env` off), a key hint still asking the light model is not
tested in main either.

Suggested fix: add a core test (for example in `tests/core_messages.rs`) that builds the model with
`off` holding `name_models`, then `hint_models`, then `env`, steps `Msg::ApiFound { names:
Some(..), hints: Some(..) }`, and asserts no `Cmd::CheckApi` for the names and `rekey.api ==
None` for the hints, naming PROFILE-14.

### R-4: a doc comment on the wrong function

`info.rs:154-156` reads "Show `messages` one after another ... (ENV-7)." followed by "Why no agent
starts in this run ...", both on `agents_off`; `flash_each` at `info.rs:182` has no doc comment.

Suggested fix: move the two ENV-7 lines down to `flash_each`.

## Checks run

- `git diff 24b2f21 c08491a -- src tests` against `git diff bbdeb3a 34bd9ee -- src tests`, hunk by
  hunk; a diff of the two diffs for each test file of main.
- `git diff c08491a 34bd9ee -- src/setup/config src/board`: empty.
- `CARGO_TARGET_DIR=/data0/tmp/critic-s0-merge/target cargo nextest run --test float --test
  user_config --test core_messages` at 22dfda4: 51 tests run, 51 passed.
- Fix review, at 6604af5 in a separate clone: `cargo clippy --all-targets -- -D warnings` clean;
  `cargo nextest run` 1,570 passed, 3 skipped; `cargo test --doc` ok. Five mutations (the guard of
  `paste_in`, the guard of `write_note`, the `place_when_open` of the error path, the two filters of
  `api_found`): each fails its test.

## Fix review

The fixes are in 6604af5. The critic read the diff, `paste_in`, `write_note`, `float_to_spec`,
`close_float`, `api_found` and the float drawing, and ran each fix with a mutation that undoes it
in a separate clone at 6604af5 (not committed).

| Finding | Fix     | Critic                                                 | Verdict  | Note |
| ------- | ------- | ------------------------------------------------------ | -------- | ---- |
| R-1     | 6604af5 | a critic with a new context that did not write the fix | accepted | `paste_in` returns for the float with the notes off, and `write_note` writes nothing while it is open, which covers the autosave, `files::save` and `float_to_spec`. `the_float_with_the_notes_off_saves_no_paste` fails with the guard of `paste_in` removed (the paste reaches the editor) and with the guard of `write_note` removed (a second note). The clipboard paths cannot reach the float: `key_float` drops the paste key, and `PasteInto::Editor` comes only from write mode, whose answer the held input waits for. The test does not click `[ → spec ]`, but the float with an error does not draw the date line where that button stands, and `float_to_spec` writes only through `write_note`. |
| R-2     | 6604af5 | a critic with a new context that did not write the fix | accepted | The error path of `close_float` calls `place_when_open` after `CloseFloat`. `a_place_that_came_under_the_float_applies_at_its_close` now runs with and without the notes off; with the call removed, it fails. |
| R-3     | 6604af5 | a critic with a new context that did not write the fix | accepted | `a_broken_strict_setting_turns_its_light_model_off` (`src/core/app/new_tests.rs`, PROFILE-14) steps `Msg::ApiFound` with an error in `name_models`, `hint_models`, `env`, and none, and checks `Cmd::CheckApi` and `rekey.api`. The case with no error shows that the asserts are not empty. Removing `names.filter(..)` or `hints.filter(..)` from `api_found` fails it. |
| R-4     | 6604af5 | a critic with a new context that did not write the fix | accepted | The ENV-7 doc comment is on `flash_each` again, and `agents_off` has only its own. |
