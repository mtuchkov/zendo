---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture: 93ee738 (code files in the model), dea3c48 (the file of a step opens at the row of its line), 693cbac (the merge of origin/main up to #63), and e28306c (the fixes of D3-1 to D3-4)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 6 part 4 of the move to The Elm Architecture

The review covers the lines of a code file as blocks of the model (DOC-8), the open of the file of
a step at the row of its source line (INTER-9), the port of the agent names of main (CODEXCLI-4)
into the core, and the fixes of the findings of part 3. The fixes of D3-1 to D3-4 hold: each new
test fails under the mutation of its finding, and the recap hash costs no more than a stamp. The
code of the model and the port are correct; the findings are two gaps in the tests and one changed
behavior for a line past the end of a file.

## Scope

Reviewed: 93ee738 (`src/text/markdown/kept.rs`, `kept_tests.rs`, `src/core/editor/geometry.rs`,
`src/core/app/fit.rs`, `tests/layout.rs`); dea3c48 (`src/core/app/steps.rs`, `tests/float.rs`,
`tests/interactivity.rs`, `tests/layout.rs`); 693cbac against main (`git diff c08491a 4149b83`):
`info::names`, the marks `{agent}` and `{cli}` in `src/core/agent.rs` and `src/core/recaps.rs` and
the two places of the root that fill them, `transcript::Msg::ToCli.info`, the texts of
`src/core/app` and `src/core/ui`, `src/keys/actions.rs`, `tests/agent_names.rs`, and the test
changes; e28306c (`src/core/ui/read.rs`, `read_plan_tests.rs`, `geometry_tests.rs`,
`tests/layout.rs`).

Not reviewed: the files of main that the merge took unchanged (`src/setup/exe.rs`,
`src/setup/config/profile.rs`, `docs/zendo/codex-cli.md`, `src/mcp`, `src/session/pty.rs`,
`src/setup/doctor/upgrade.rs`); `git diff 4149b83 693cbac` shows no change of them.

## Findings

| ID   | Severity | Location                              | Finding | Requirement | Outcome |
| ---- | -------- | ------------------------------------- | ------- | ----------- | ------- |
| D4-1 | low      | `src/text/markdown/kept_tests.rs:73`  | No test tells a line from a markdown block in a code file: with the blocks of markdown in `Kept::code` the whole suite passes. | DOC-8 | fixed |
| D4-2 | low      | `src/core/app/events.rs:89`           | No test sees the fill of the marks: without `names(app).fill` in `agent_said` or in `recaps_said`, the flash shows `{cli}` or `{agent}`, and the whole suite passes. | CODEXCLI-4 | fixed |
| D4-3 | low      | `src/core/app/files.rs:36`            | A step whose line is past the end of the file opens at the top now; before dea3c48 it opened at the last row. | INTER-9 | fixed |
| D4-4 | low      | `docs/zendo/interactivity.md:90`      | The fix of D4-3 (f17625d) sets the place for a line past the end of the file, and no requirement states it: INTER-9 names only "its line", and the comment and the test of the fix cite INTER-9. | INTER-15 | fixed |

### D4-1: a block of code is a line, untested

`Kept::update` splits a code file with `src.chunks(1)`. The mutation `if false { src.chunks(1) … }`
splits it into the blocks of markdown and still renders each block with `code::render`, so the rows
are the same, and the whole suite passes: the file of `an_edit_of_code_renders_only_its_line`
(`fn main() {` to `}`) is one markdown block, so the edit renders one block either way. With the
mutation an edit in a long code file without blank lines wraps the whole run of lines again, which
DOC-7 and DOC-8 rule out.

Suggested fix: in `an_edit_of_code_renders_only_its_line`, assert that the first update renders
one block for each line (`k.renders() == 3`), or edit a file of several lines without a blank line
and assert one render.

### D4-2: the fill of the marks has no test

The components say `the turn did not stop within 5 s: {cli} started anyway` (`Agent`, HANDOFF-6)
and `offline: start zendo without --offline to use {agent}` (`Recaps`); the root fills them in
`agent_said` (`events.rs:89`) and `recaps_said` (`work/recap.rs:38`). Mutations, whole suite each:
`flash(app, text)` without the fill, in either place, passes. `tests/agent_names.rs` looks only for
"Claude" in the code, and `recaps_tests.rs` checks the text with the mark. All other flashes of the
agent group (`LinkOut::Flash`) go through the same fill, so the next mark in a component would
also reach the screen unseen.

Suggested fix: a test that brings the recap offline flash (or the late flash of a hold) through
the root and asserts the flash line names the agent of the config and has no `{`.

### D4-3: a line past the end opens at the top

`place_when_open` takes `fit::shown(app).rows.get(line).copied().unwrap_or(0)`. Before dea3c48 the
step gave `Place::Row(line - 1)`, and the jump stopped at the last row. A temporary test (the file
of `the_file_of_a_step_opens_at_the_row_of_its_line`, 28 rows, a step with line 400): row 0 at
dea3c48, row 27 with `Place::Row`. A transcript step names a line of the file as it was then; after
the agent shortened the file, the step now opens at the title instead of near the end.

Suggested fix: take the last line when the line is past the end
(`rows.get(line).or(rows.last())`), which also holds for find, and add the case to the test of
INTER-9.

### D4-4: the place past the end has no requirement

Found in the critic review of f17625d. AGENTS.md ("Failure requirements"): if a fix corrects
behavior that no requirement covers, then the agent adds a requirement to the specification of the
feature. INTER-9 says "open the file at its line"; a line that the file no longer has is not
covered, and the failure default (FAIL-1) would show the failure once, which the fix does not do.
The code of the fix is right; only the requirement is missing.

Suggested fix: propose to the user a detailed requirement of `interactivity.md`, for example "If
the line of a step is past the end of its file, then the system shall open the file at its last
line.", and let the test `a_step_past_the_end_opens_at_the_last_row` name its ID. A new ID needs the
review of the user; until then the finding can be `skipped` with a row in "Follow-up".

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| D4-1 | f17625d | a critic with a new context that did not write the fix | accepted | `an_edit_of_code_renders_only_its_line` asserts `k.renders() == 3` after the first update (DOC-8). Mutation, whole suite: `if false { src.chunks(1) … }` in `Kept::update` (the blocks of markdown) fails this test (1 failure besides `this_checkout_is_the_zendo_repo`). |
| D4-2 | f17625d | a critic with a new context that did not write the fix | accepted | `src/core/app/info_tests.rs` (CODEXCLI-4) sends `Out::Flash("{cli} started anyway")` through `agent_said` and `Out::Flash("use {agent}")` through `recaps_said`, with the agent `claude`. Mutations, whole suite each: `flash(app, text)` without the fill in `events.rs:89`, and the same in `work/recap.rs:38`, each fail `the_root_fills_the_names_in_what_the_components_say` (the second at its second assert). The test builds its own `App` and writes no file. |
| D4-3 | f17625d | a critic with a new context that did not write the fix | accepted | `rows.get(line).or(rows.last()).copied().unwrap_or(0)`. Mutation, whole suite: back to `rows.get(line).copied().unwrap_or(0)` fails `a_step_past_the_end_opens_at_the_last_row` alone. Side effects, temporary test with lines 1, 2, 400 and none: an empty file has no rows and opens at row 0, no panic; a file with only a title (`# A`, with or without a newline) has rows `[3]` for 3 rows of text and opens at row 2 for line 1 and for line 400 alike (the jump clamps, as before the fix); a file of blank lines and a file whose last line wraps open at the row of the start of the last line. Find gives a line of the file it just searched, so it is not past the end unless the file changed. The requirement of the new behavior is missing: D4-4. |
| D4-4 | d5f58bd | a critic with a new context that did not write the fix | rejected | The requirement holds: INTER-15 (Unwanted, "If the line of a step is past the end of its file, then the system shall open the file at its last line and say once that the file has no such line.", User, 2026-12-01) is the choice of the user, the note of the front matter records it, and `a_step_past_the_end_opens_at_the_last_row` names INTER-15 (INTER-9 keeps `the_file_of_a_step_opens_at_the_row_of_its_line`). The prose cuts lose no requirement: "(User, 2026-11-18)" is in the note (revision 2); `ctrl-s` for `steer_now` is in the acceptance test of INTER-1 and the note (revision 3); the stop of one task is in the `Retired` line and `background.md`; "so the agent does not lose its work", "`ctrl-x` is cut, and the keymap has no key pairs" and "as in Claude Code" were reasons and history, not behavior. The code is right: `rows` has one entry for each source line (`markdown/mod_tests.rs:77`), so the flash fires only for a line past the end; find takes a line of the text it searched; an empty file says "no line 1" and opens at row 0, which is true. Mutation, whole suite: without the flash (`if false && …`), the test fails alone. Rejected for the other side of the condition: with the flash for each line (`if true || …`), the whole suite passes, so a false "the file has no line" on each open of a step or a find match goes unseen, and `>` for `>=` (line N+1 of an N-line file) is not tested either. Change: assert in `the_file_of_a_step_opens_at_the_row_of_its_line` that the status bar has no flash with "has no line", and in `a_step_past_the_end_opens_at_the_last_row` use the first line past the end (line 6 of the 5-line file) instead of 400, or add it as a second step. |
| D4-4 | d5f58bd, dbd7da9 | a critic with a new context that did not write the fix | accepted | dbd7da9 does the change of the rejection: `the_file_of_a_step_opens_at_the_row_of_its_line` (INTER-9) asserts that the flash has no "has no line", and `a_step_past_the_end_opens_at_the_last_row` (INTER-15) opens line 6 of the 5-line file and asserts "has no line 6". Mutations of `place_when_open`, whole suite each: `if true || …` fails `the_file_of_a_step_opens_at_the_row_of_its_line` alone; `>` for `>=` fails `a_step_past_the_end_opens_at_the_last_row` alone; `if false && …` fails `a_step_past_the_end_opens_at_the_last_row` alone (each besides `this_checkout_is_the_zendo_repo`). The paragraph "Steer the turn" of `interactivity.md` has the same words as at d5f58bd (a diff of the words of the whole file is empty), now at most 99 characters a line. The version rises by one PATCH (0.139.198 to 0.139.199); the message passes `.githooks/commit-msg` and has no attribution. |

## Checks run

In a copy of HEAD (e28306c) from `git archive`, with its own target directory:

- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo nextest run`: 1608 of 1609 passed (`this_checkout_is_the_zendo_repo` fails because the copy
  is no git checkout). `cargo test --doc`: passed.
- Code rules: the changed files have at most 300 lines (`overlays.rs` 280, `thread.rs` 293,
  `status.rs` 256, `read.rs` 255, `info.rs` 238, `events.rs` 237, `cli.rs` 221, `fit.rs` 167,
  `kept.rs` 110, `read_plan.rs` 103, `geometry.rs` 66); `tests/code_size.rs` and clippy pass. The
  new unit tests are in `*_tests.rs` beside their code and name DOC-2, DOC-7, DOC-8; the new
  integration tests name DOC-2, DOC-8, INTER-9, CODEXCLI-4 and use folders of their own
  (`layout-code-model`, `layout-step-line`, `sessions-codex-names`). The versions rise by one in
  each commit (0.139.193 to 0.139.196).
- Mutations, whole suite each:
  - D3-1: the head text as `text.len()`, the body as `note.body.len()` in `read_key`: each fails
    `each_change_of_the_text_or_the_head_gives_another_key`.
  - D3-3: a new `Kept` for each change, and a `Kept` kept across paths: each fails
    `the_document_keeps_its_blocks_across_changes`.
  - D3-4: the model bypassed in `fit_document`: 3 failures, with the key test; the model updated
    only for a new document: the key test fails alone.
  - 93ee738: `Kept::new(true)` for a code file: `the_rows_of_a_code_file_are_in_the_model` fails;
    the early return for code in `fit_document` back: the same test fails; the blocks of markdown
    in `Kept::code`: all pass (D4-1).
  - dea3c48: `Place::Row` back in `step_read`: 3 failures (`the_file_of_a_step_opens_at_the_row_of_its_line`,
    `a_place_that_came_under_the_float_applies_at_its_close`, `a_click_on_the_file_of_a_step_opens_it`).
  - 693cbac: the fill removed in `agent_said`, or in `recaps_said`: all pass (D4-2).
- Timing with temporary tests (debug build): the D3-2 numbers are in the fix review of part 3. A
  code file of 20,000 lines at width 80: `Kept::code` builds in 0.64 s, a one-line edit takes
  7.6 ms, a resize 0.63 s; `code::render` of the whole file takes 0.42 s with no language and 57 s
  with `rs` (the highlight of the view, which was there before). The model adds a small part to the
  open of a large code file; no finding.
- The port of the merge against main: each text that main changed in `src/app`, `src/ui`,
  `src/agent/work` and `src/keys/actions.rs` has its counterpart in `src/core` with the same words;
  the texts that only the branch had (`term_failed`, the late flash of `Agent`) use the names too.
  No quoted "Claude" is left in `src/core`, `src/keys`, `src/runtime` or `src/tui`. The marks reach
  the screen only through `agent_said` and `recaps_said`, which fill them; the other callers of
  `agent_update` keep only their own outs. `ToCli` of the board sends no line, as before the
  merge.
- The test changes against main: `chat_history.rs`, `handoff.rs` and `note_to_spec.rs` now check
  the name of the mock program (`zendo-mock-cli`) instead of setting the agent to Claude; the
  profile names stay covered by `sessions.rs`, `keymap_hints.rs` and the unit test of the profiles,
  so no check is lost. `the_screen_without_notes_names_its_keys` no longer asserts that the keymap
  has no problems (`remapped`); the other tests of the file still do with the same keymap.

Fix review, in a copy of HEAD (f17625d) from `git archive`:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1610 of 1611 passed (`this_checkout_is_the_zendo_repo`, no git checkout). `cargo test --doc`:
  passed.
- Rules: `files.rs` 286 lines, `info.rs` 242, the new test in `info_tests.rs` beside its code; each
  new test names its requirement (DOC-8, CODEXCLI-4, INTER-9); the new integration test uses its own
  folder `layout-step-past-end`, which `repo` removes first; the version rises by one PATCH
  (0.139.196 to 0.139.197); the message has the header and the Motivation, Modifications and Result
  body, with no attribution.

Fix review of D4-4, in a copy of HEAD (d5f58bd) from `git archive`:

- `cargo nextest run --test layout --test doc_limits --test traceability`: 20 of 20 passed, so
  `interactivity.md` stays within 1,000 words and INTER-15 is in a requirement table.
- Mutations, whole suite each: the flash removed fails `a_step_past_the_end_opens_at_the_last_row`
  alone (besides `this_checkout_is_the_zendo_repo`); the flash for each line passes (the finding of
  the rejection).
- The version rises by one PATCH (0.139.197 to 0.139.198); the message has no attribution.
- Cosmetic, no finding: the shortened paragraph "Steer the turn" has lines longer than 100
  characters; the text of the specification is not wrapped again.

Second fix review of D4-4, in a copy of HEAD (dbd7da9) from `git archive`:

- `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run --no-fail-fast`:
  1610 of 1611 passed (`this_checkout_is_the_zendo_repo`, no git checkout). `cargo test --doc`:
  passed.
- Mutations: in the "Fix review" table, second row of D4-4.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
