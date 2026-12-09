---
status: "completed"
date: "2026-12-08"
scope: "commit 8aa04f96, plan item A7 (W20-1): the button of the question of a backup that asks the light model to explain the lost changes"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 8aa04f96, a button that explains the lost changes

The review checks the button `[ explain the lost changes ]` of the question of a backup: its draw,
its hit, the command to the light model, the ticket of the answer, the fit on small screens, and
the words with no light model. The core flow is correct: the hit maps to the action, a choice and
new versions drop the answer, and both cuts are safe on UTF-8 boundaries. The prompt has no limit
on the list of lost changes, an error is not cut, and three smaller defects and two test gaps
remain.

## Scope

Reviewed: `src/core/app/{conflict,conflicts,conflicts_explain,conflicts_found,conflicts_text,conflicts_view,target}.rs`,
`src/core/ui/{conflict,frame,hits,overlays}.rs`, `src/core/work/names.rs`, `src/agent/api/ask.rs`,
`src/core/app/conflict_tests.rs`, and the path of `Cmd::AskApi` in `src/runtime/driver.rs`,
`src/runtime/perform.rs` and `src/agent/api/cli.rs`. Requirements: the draft requirement of A7 in
the plan, WRITE-18, WRITE-20, TICKET-1, MOUSE-4, OVERLAY-2, CODEXCLI-4.

Not reviewed: the behavior with a real light model (no check with real Claude).

Checked with no finding:

- The hit maps to the action. Mutant: the hit of `conflict_explain` gives `ConflictAnswer(false)`.
  Seven tests of `conflict_tests.rs` fail.
- The button shows only while the list keeps two rows. A probe drew the question with 36 list rows
  at widths 80, 50 and 40 and heights 24 down to 7: the button never showed with fewer than two
  list rows, and the answers row stayed. Mutant: `left > n.min(2)` becomes `left > 0`.
  `the_words_of_the_question_stay_on_a_small_screen` fails. At widths 50 and 40 the answer
  `keep the file` is cut, as before this commit.
- A choice drops a running question. Mutant: no `take_if` in `answer`.
  `a_question_back_after_a_failed_choice_can_ask_again` fails.
- New versions drop the answer. Mutant: no reset of `explain` in `both`.
  `an_answer_about_older_versions_is_dropped` fails.
- A second question that replaces the first (`Msg::Keep`) makes a new `Waiting` with no
  `explain`, so the old answer is dropped. An answer to a question put off with `esc` goes to
  that question only, by its path and its ticket.
- The cuts at 20,000 and 600 chars use `char_indices`. A probe with 30,000 chars of `ж漢` in each
  version and an answer of 700 `ё` does not panic, and the prompt has the cut mark.
- With no light model the words name `zendo doctor` (test `with_no_light_model_the_question_says_so`).
- The words of the core use `{agent}`; the prompt names no agent. `tests/agent_names.rs` and
  `tests/core_source.rs` pass.
- The prompt sends both versions whole, up to 20,000 chars each, also when the lost changes are
  small. The draft requirement asks for both versions, so this is no finding; the user may want to
  know it at the review of the requirement.

## Findings

| ID    | Severity | Location                                   | Finding                                                                                   | Requirement   | Outcome |
| ----- | -------- | ------------------------------------------ | ----------------------------------------------------------------------------------------- | ------------- | ------- |
| A7R-1 | medium   | `src/core/app/conflicts_explain.rs:53,104` | The list of lost changes goes into the prompt with no limit; only the versions are cut.    | A7 (draft)    | fixed (8aa04f96, 0f3dd45c; fix review accepted) |
| A7R-2 | low      | `src/core/app/conflicts_explain.rs:42,72`  | The error of a failed answer is not cut and not put on one line; it pushes the list out.  | WRITE-20      | fixed (0f3dd45c; fix review accepted) |
| A7R-3 | low      | `src/core/app/conflict.rs:113`             | `fill` changes `{agent}` and `{cli}` in the file name and in the answer of the model.     | CODEXCLI-4    | fixed (0f3dd45c; fix review accepted) |
| A7R-4 | low      | `src/core/app/conflict.rs:94`              | While zendo still checks the light model, a click says that there is no light model.      | A7 (draft)    | fixed (0f3dd45c; fix review accepted) |
| A7R-5 | low      | `src/core/app/conflict_tests.rs`           | No test checks the ticket of an answer: an old answer for a new question is not tested.   | TICKET-1      | fixed (0f3dd45c; fix review accepted) |
| A7R-6 | low      | `src/core/app/conflict_tests.rs`           | No test checks the cut of the versions at 20,000 chars or of the answer at 600 chars.     | A7 (draft)    | fixed (0f3dd45c; fix review accepted) |
| A7R-7 | low      | `src/agent/api/cli.rs:10`                  | The system prompt of every question says "You name things" and asks for a few words.      | -             | fixed (0f3dd45c; fix review accepted) |
| A7R-10 | low     | `src/agent/api/ask.rs:30,46`               | No test checks that `api::ask` sends the system prompt of its question, nor the one of `Question::Title`. | WRITE-20, NAMES-21 | fixed |
| A7R-11 | low     | `src/core/app/conflicts_explain.rs:9,64`   | The answer is cut at 600 chars, not at a width: a wide answer pushes the list out at 80×24. | WRITE-20      | fixed |
| A7R-20 | low     | `src/core/app/conflicts_explain.rs:14`, `src/core/ui/conflict.rs:4` | The cut of the answer is fixed at 600 cells, not set by the space of the screen. Probe at 60×20: an answer of 140 ASCII words, and an answer of 700 `漢` cut to 300, leave of the list only the row `line 1`; the rows `− # A mine` and `+ # A theirs` and a hint that more rows exist do not show. Before the answer, all list rows show at 60×20. The comment of `ANSWER_CELLS` says that the list stays. Suggested fix: let `Split` cut the rows of the answer so that the list keeps at least its first lost line, or cut the answer by the cells that the screen has; test it at 60×20. | WRITE-20 | fixed (5fecf53f; fix review accepted) |
| A7R-21 | low     | `src/core/app/conflicts_explain.rs:105-112` | `short` counts a char of no width as 0 cells and cuts per char. Probe: an answer of 100,000 `U+200B` is kept whole (300 KB in the state), and a draw of the question takes 150 ms in the test build (3 ms with 1,105 visible chars). An answer of one letter with 100,000 combining marks puts 200 KB into one cell. The cut can also split a grapheme cluster: a ZWJ emoji keeps a trailing ZWJ, and a flag pair can lose its second half. No panic and no half wide char was found. Suggested fix: cut per grapheme cluster (`unicode-segmentation`) by the width of the cluster, and bound the chars too, for example at 2 × the cells; test a flood of zero-width chars. | WRITE-20 | fixed (39a41226; fix review accepted) |
| A7R-22 | low     | `src/core/app/conflicts_explain.rs:67`, `src/agent/api/cli.rs:31` | An empty answer, or one of only white space, becomes `Told("")`. Probe: the question shows `Claude:` with no text, and the button does not show again, so the user cannot ask again for this question. Suggested fix: an answer with no visible text becomes `Failed` with a short reason, so that the button asks again; test it. | WRITE-20 | fixed (5fecf53f; fix review accepted) |
| A7R-30 | medium  | `src/core/ui/conflict.rs:69-73` | After 39a41226 the explanation gets only the rows left over the first 4 rows of the list, and the button shows with fewer rows. On a screen where the button shows and no row is left, a click hides the button and shows no word: "Claude explains the lost changes…", the answer, the error and "no light model" do not show. Probe: at 60×14 and 60×15 (80×13 and 80×14 by the same count) the button shows; after a click and after the answer the box shows only the words, the list and the two answers. A failed answer at 60×14 brings the button back with no reason. Before the fix these words were part of the words of the question, which get their rows first. Suggested fix: give the explanation at least one row (its first row, cut with "…") before the list gets more than its first two rows, or show the button only when a row of the explanation is free; test it at 60×14 for the states asking, told and failed. | WRITE-20, FAIL-1 | fixed (5fecf53f; fix review accepted) |
| A7R-31 | low     | `src/core/app/conflict_tests.rs:317-329`, `src/core/ui/conflict.rs:125` | No test checks the "…" that ends the last row of a cut explanation. Mutant: `fitted` adds no "…"; all 79 tests of `conflict` pass. Suggested fix: assert in `a_long_answer_leaves_the_first_lost_change_on_a_small_screen` that the last row of the explanation on the screen ends with "…". | WRITE-20 | fixed (5fecf53f; fix review accepted) |
| A7R-32 | low     | `src/text/markdown/wrap.rs:30-42` | The rows of the explanation come from `wrap_with`, which hard-breaks a long word per char and adds the width of each char. A cluster can be split between two rows, and a ZWJ sequence counts 6 cells for the 2 that it takes. Probe at 80×24: an answer of 400 ZWJ families shows cells `👨‍👩‍` at the end of a row and `👧` at the start of the next; each row holds 11 families in 66 cells. The cut of `short` is correct; the wrap is shared code of the markdown view. Suggested fix: break a long word between grapheme clusters, by the width of each cluster; test a ZWJ sequence and a flag pair at a hard break. | WRITE-20 | fixed (5fecf53f; fix review accepted) |
| A7R-40 | low     | `src/core/app/conflicts_explain.rs:111-117` | `told` looks for a visible char in the whole answer, but the screen shows only the cut of 600 cells. An answer whose visible text comes after the cut becomes `Told` with no visible text. Probe at 80×24: 700 `U+200B` and then `The heading` show `Claude: …` and no button; 3,000 `U+FE0F` and then `a` show the same. Suggested fix: look for the visible char in the kept part of the cut, without the "…" of the cut; test both probes. | WRITE-20 | fixed (9608ed2e; fix review accepted) |
| A7R-41 | low     | `src/text/markdown/wrap.rs:25-29`, `src/core/ui/conflict.rs:28` | On the smallest screen with the button the explanation gets one row. `wrap_with` moves a token wider than the rest of the row to a new row, so an answer that starts with a long token shows on that row only `Claude: …`. Probe at 60×16 with a list of 120 rows and an answer of 700 `漢`: the row reads `Claude: …`, and no char of the answer shows. CJK text has no spaces, and the model can answer in the language of the note. Suggested fix: in the explanation, start the hard break of a token wider than a whole row on the row of the name, or break CJK text between ideographs; test 60×16 with a CJK answer. | WRITE-20 | fixed (63916da4; fix review accepted) |
| A7R-60 | low     | `src/text/markdown/wrap.rs:60` (`wide_cut`) | `wrap_filled` breaks between any two wide clusters, also before a closing mark (`，` `。` `、` `）` `」`), before `ー` and small kana, and after an opening bracket (`「` `（`). A row of the explanation then starts with `，` or ends with `「`. UAX #14, which the doc comment of `wrap_filled` names, has no break there (LB13, LB14, LB21). Probe at 40×24: `The heading 标题被改写了，and two paragraphs 删除了。` shows a second row that starts with `，`. Suggested fix: in `wide_cut`, skip a break before a char of the classes CL, CP, EX, IS and NS of UAX #14 (`，。、．：；！？）」』】〉》ー` and small kana) and after a char of the class OP (`（「『【〈《`); test a Chinese sentence with `，` and a Japanese one with `「` at the cut. | WRITE-20 | fixed (0d8b1743; fix review accepted) |
| A7R-70 | low     | `src/text/markdown/wrap.rs:91,93` (`NO_START`, `NO_END`) | The lists miss chars of width 2 that UAX #14 keeps from the start or the end of a row: the iteration marks `ゝ` `ゞ` `ヽ` `ヾ` `〻` and the sound marks `゛` `゜` (NS), the small katakana `ㇰ` to `ㇿ` (CJ, NS in strict breaks), the quotes `〞` `〟` (CL) and `〝` (OP). Probe of `wrap_filled` at width 10: `Name: 漢字ゝ漢` gives the row `ゝ漢`; `ヽ`, `〟` and `ㇰ` give the same; `Name: 漢〝字漢` gives the row `Name: 漢〝`. Suggested fix: add these chars to the lists; test one char of each group. | WRITE-20 | fixed (0d8b1743; fix review accepted) |
| A7R-80 | low     | `src/text/markdown/wrap.rs:75` (`fill`), `src/text/markdown/wrap.rs:113` (`breaks_between`) | Since 0d8b1743 a token wider than a whole row breaks at the last allowed break between any two clusters. It no longer prefers a break between wide clusters, so an English word or a file name inside Chinese text is cut in the middle. UAX #14 has no break between two letters (LB28). Probe at 40×24: the answer `标题被改写了，删除了README.md中的两段，新增了一个列表和三行说明。` shows the rows `Claude: 标题被改写了，删除了READM` and `E.md中的两段，…`; with the wrap of aadd1eb9 the rows are `Claude: 标题被改写了，删除` and `了README.md中的两段，…`. In `wrap_filled` at width 10, `漢字漢字abcdefgh漢字` gives `漢字漢字ab` and `cdefgh漢字`. Suggested fix: in a token wider than a whole row, take the last allowed break where at least one of the two clusters is wide; only with none, take the last allowed break between any two clusters; test the probe at 40×24 and `漢字漢字abcdefgh漢字` at width 10. | WRITE-20 | fixed (9bf10d17; fix review accepted) |
| A7R-81 | low     | `src/text/markdown/wrap.rs:94,96` (`NO_START`, `NO_END`) | The lists still miss chars of width 2 of the classes of UAX #14 that they cover: the brackets `〛` (CL) and `〚` (OP), the white parentheses `｠` (CL) and `｟` (OP), the double hyphen `゠` (NS), and the small comma and full stop `﹐` `﹒` (CL). Probe of `wrap_filled` at width 10: `Name: 漢字〛漢` gives the row `〛漢`; `｠`, `゠`, `﹐` and `﹒` give the same; `Name: 漢〚字漢` gives the row `Name: 漢〚`, and `｟` the same. Suggested fix: add these chars to the lists, or take the lists from the classes CL, CP, EX, IS, NS, CJ and OP of `LineBreak.txt` for every char of width 2; test one char of each group. | WRITE-20 | fixed (9bf10d17; fix review accepted) |
| A7R-90 | low     | `src/text/markdown/wrap.rs:77-78` (`fill`, `narrow`) | Since 9bf10d17 a token wider than a whole row on a row with text cuts at once only when it has no wide cluster at all. A token of a long Latin run and then ideographs moves to the next row, also when the run is wider than a row and is cut there anyway. `wrap_filled` at width 10: `Name: abcdefghijklmnop` gives `Name: abcd`, but `Name: abcdefghijklmnop漢字` gives `Name: `, `abcdefghij`, `klmnop漢字`. At 60×16 the answer `src/core/app/conflict/explain/a_very_long_module_name/file_of_it.rs中的函数被改写了。` shows only `Claude: …`, the symptom of A7R-41; the same path with no Chinese text shows `Claude: src/core/app/conflict/explain/a_very_long_mod…`. Suggested fix: in place of `narrow`, cut at once when a whole row has no break beside a wide cluster (`cut_at(&tok, width - rest, 1)` is `None`) and the rest of the row has an allowed break (`cut_at(&tok, room, 0)` is `Some`); test `Name: abcdefghijklmnop漢字` at width 10. | WRITE-20 | fixed (ed486956; fix review accepted) |
| A7R-100 | low     | `src/text/markdown/wrap_tests.rs:91-96` (`a_filled_wrap_keeps_a_latin_word_inside_chinese_text`) | No test checks the first half of `stuck` in `fill` (ed486956): a Latin word that fits a row, in a token wider than a row, moves whole to the next row. The mutant `let stuck = cut_at(&tok, room, 0).is_some();` passes all tests of `markdown::wrap` and `app::conflict`. With it, `wrap_filled` at width 10 cuts `Name: abcdefgh漢字漢字` into `Name: abcd`, `efgh漢字漢`, `字`; the fix gives `Name: `, `abcdefgh漢`, `字漢字`. Suggested fix: assert `Name: abcdefgh漢字漢字` at width 10 in the test of A7R-80. | WRITE-20 | fixed (5f5705fd; fix review accepted) |

### A7R-1: the list of lost changes has no limit

`explain_ask` joins every row of `rows(&waiting.lost)` into the prompt; `cut` applies only to the
two versions. Probe `probe_prompt_size_of_many_lost_lines`: a backup of 5,000 paragraphs against a
file of one heading gives a prompt of 384,638 chars. A larger note gives a prompt that the model
refuses or that costs much, and the cut at 20,000 chars does not bound the request.

Suggested fix: cut the joined list at a char budget on a char boundary, with a line that counts
the changes that do not show, and test the bound.

### A7R-2: a long error pushes the list out

`Explain::Told` goes through `short` (one line, at most 600 chars); `Explain::Failed(why)` keeps
the whole error. Probe `probe_long_error`: an error of about 1,900 chars at 80×24 leaves only the
row `line 1` of the list; the rows `− # A mine` and `+ # A theirs` do not show. An error of the
`claude` CLI can hold a whole JSON body.

Suggested fix: pass `why` through `short`, or a shorter cut, before it goes into `Failed`.

### A7R-3: the placeholders of the names change user text

`question` now calls `names(app).fill` on the whole text, which holds the file name and the answer
of the model. Probe `probe_braces_in_the_name`: a note `{cli} {agent}.md` shows in the words as
`Claude Code Claude.md`, while the answer button still says `keep {cli} {agent}.md~~`. An answer
that holds `{agent}` changes the same way.

Suggested fix: fill only the fixed template of `explain::words` with the agent name (for example,
the name comes with `Msg::Explain`, or `shown` takes it), and do not fill the joined text.

### A7R-4: "no light model" while the check runs

`explain` reads `app.agent.link().api()`, which is `None` before `FindApi` answers and while
`ApiState::Pending`. Probe `probe_pending_api`: after `StartApi(Some(api))`, a click shows "zendo
has no light model of Claude to explain the changes: `zendo doctor` tells why", and no command
goes. A backup found at the start (WRITE-23) shows its question in that time.

Suggested fix: with `api_pending()` (or before the find answered), say that zendo still checks the
light model and keep the button; test it.

### A7R-5: the ticket of the answer is not tested

Mutant: `explained` accepts any `Explain::Asking(_)` in place of `Explain::Asking(ticket)`. All 209
tests of the conflicts and of `tests/write_conflicts.rs` pass. The tests drop old answers only
because the state is gone, never because the ticket differs.

Suggested fix: a test that asks, changes the versions, asks again, and then sends the answer of
the first ticket: the question still says that the agent explains; the answer of the second ticket
shows.

### A7R-6: the cuts are not tested

Mutant: `VERSION_CHARS` and `ANSWER_CHARS` become `usize::MAX`. All 209 tests pass. The probe
`probe_utf8_cuts` shows that the cuts work and are safe on UTF-8 boundaries, but no test keeps
them.

Suggested fix: unit tests of `cut` and `short` with multi-byte text past the limit.

### A7R-7: the system prompt asks for a few words

`cli::args` always sends `SYSTEM` = "You name things. Answer with the few words that the user asks
for, and nothing else." The prompt of A7 asks for at most three sentences. The two instructions
conflict; the answer can come back as a few words. This needs a check with real Claude to see the
effect.

Suggested fix: let a question give its own system prompt in the agent module, and give
`Question::Lost` one that asks for a short explanation.

### A7R-10: the system prompt of a question is not tested end to end

The fix of A7R-7 has tests for `Question::system` and for `cli::args`, but not for the call
between them. Mutant: `api::ask` passes `Question::Keys(0).system()` in place of
`question.system()`, so that every question, also the explanation, gets the prompt that asks for
a few words. The whole suite passes: 2,900 tests. Mutant: `Question::Title` gets the prompt of the
explanation. The tests of `agent::api` pass; the test of A7R-7 checks `Keys`, `Image` and `Name`,
but not `Title`.

Suggested fix: let the mock `claude` of `cli_tests.rs` write its arguments, and check that
`api::ask` with `Question::Lost` sends the system prompt of the explanation. Add `Title` to the
loop of `the_explanation_of_lost_changes_has_its_own_system_prompt`.

### A7R-11: a wide answer pushes the list out

`short` cuts the answer at 600 chars. A char of CJK text takes two cells. Probe
`probe_errors_and_answers_at_80x24`: an answer of 700 `漢` is cut to 600 chars, fills 17 rows of
the question at 80×24, and the rows `− # A mine` and `+ # A theirs` do not show. An answer of 600
ASCII chars, of 300 `漢`, and an error of 400 `漢` (cut to 200) leave the list on the screen. The
model can answer in the language of the note.

Suggested fix: cut the answer at a display width (for example 600 cells, with
`unicode-width`), or at a smaller number of chars, and test it with wide text at 80×24.

### A7R-30: a click on the button can show nothing

`split` gives the explanation `told.min(spare)` rows, where `spare` is what is left over
`n.min(LIST_FIRST) + 1` rows of the list. The button shows when more than `n.min(2)` rows are left.
With a list of 3 rows, the button shows with 3 or 4 rows left, and the explanation then gets none.
At 60 columns the words take 6 rows, so this happens at 60×14 and 60×15.

Probe `probe_small_screens` (removed after the review) at 60×14: before the click the box shows
`line 1`, `↓ 2 rows more` and the button. After the click it shows the list and the two answers,
and no row says that Claude explains. After the answer it shows the same. After a failed answer the
button comes back with no reason, so the failure does not show (FAIL-1). At 60×15 an empty row is
left in place of the explanation.

Suggested fix: keep one row for the explanation over the list rows past the first two, or show
the button only when the explanation can get a row; test the states asking, told and failed at
60×14.

### A7R-32: the wrap splits a cluster

`wrap_with` breaks a token that is longer than the row per char, with `ch.width()`. A ZWJ
sequence of three emoji counts 6 cells and takes 2. A hard break inside it leaves `👨‍👩‍` at the end
of one row and `👧` at the start of the next. The answer of the model can hold such text; before
39a41226 the answer went through the same wrap.

Suggested fix: hard-break between grapheme clusters and count the width of each cluster, as
`short` does; test a ZWJ sequence and a flag pair at the break.

### A7R-40: visible text after the cut

5fecf53f decides on the whole answer whether it has a char that shows. `short` then keeps 600
cells, and it counts a char of no width as one cell. An answer that starts with 600 or more chars
of no width, or with one cluster over the byte cap, keeps none of its visible text. Probe at
80×24: 700 `U+200B` and then `The heading` give `Claude: …` with no text, and the button does not
come back. This is the symptom of A7R-22 for an answer that has visible text.

Suggested fix: look for the visible char in the text that `short` keeps, without the "…" of the
cut. A check of the whole text of `short` is not enough: its "…" counts as visible.

### A7R-41: the one row of the answer shows only the name

At 60×16 the explanation gets one row (A7R-30). The row starts with `Claude: `. `wrap_with`
moves a token that does not fit the rest of the row to the next row, and hard-breaks it there.
An answer in Chinese or Japanese is one token, so the one row shows `Claude: …`. Probe at 60×16
with a list of 120 rows and an answer of 700 `漢`: the box shows `line 1`, `− b0`, "↓ 118 rows
more" and `Claude: …`. At 60×20 three rows of the answer show.

Suggested fix: let the explanation fill the row of the name when a token is wider than a whole
row, or break CJK text between ideographs (UAX #14). A change of `wrap_with` itself also changes
the chat and the markdown view: a long URL then starts on the row of the text before it.

### A7R-60: a row of the explanation starts with a closing mark

`wide_cut` takes the last break between two clusters of width 2. Fullwidth punctuation has width
2, so a row can start with `，`, `。`, `、`, `）`, `」`, `ー` or a small kana, and a row can end
with `「` or `（`. UAX #14 has no break before CL, CP, EX, IS or NS (LB13, LB21) and none after
OP (LB14); CJK type does not start a row with these marks either. A probe of `wrap_filled` with
the name `Name: ` at widths 8 to 14 gives, for example, `["Name: 标", "题被改写", "，删除了", ...]`
at width 8, `["Name: 漢字", "。漢字、漢", ...]` at width 10, `["Name: 漢字（", "括弧）漢字"]` at
width 12, and `["Name: ラ", "ーメンと", "チャーシ", "ュー"]` at width 8. On the screen at 40×24,
`The heading 标题被改写了，and two paragraphs 删除了。` shows `， and two paragraphs 删除了。` as
its second row. A Chinese answer has a comma about every eight chars, so about one cut in eight
starts a row with a mark. The text stays whole and readable; only the look is wrong.

Suggested fix: in `wide_cut`, take a break only where the cluster after it is not of the classes
CL, CP, EX, IS or NS and the cluster before it is not of the class OP. A short list of the
fullwidth marks, `ー` and the small kana is enough; the break then moves one cluster to the left.
Test a Chinese sentence whose cut falls before `，` and a Japanese one whose cut falls after `「`.

### A7R-70: the lists of the breaks miss some marks

`NO_START` and `NO_END` (aadd1eb9) hold the fullwidth closing and opening marks, `ー`, `・`, `々`,
`〜` and the small kana. They miss chars of width 2 of the same classes of UAX #14: the iteration
marks `ゝ` `ゞ` `ヽ` `ヾ` `〻` and the sound marks `゛` `゜` (NS), the small katakana `ㇰ` to `ㇿ`
(CJ, which strict breaks treat as NS), the quotes `〞` `〟` (CL) and `〝` (OP). A probe of
`wrap_filled` with the name `Name: ` at width 10 gives `["Name: 漢字", "ゝ漢"]` for `漢字ゝ漢`, the
same for `ヽ`, `〟` and `ㇰ`, and `["Name: 漢〝", "字漢"]` for `漢〝字漢`. These chars are rarer than
`，` and `。`, so few answers show the defect.

Suggested fix: add the chars to `NO_START` and `NO_END`, and test one char of each group.

### A7R-80: a word inside Chinese text is cut in the middle

0d8b1743 gives `cut_at` the flag `wide` = `!whole`. A token wider than a whole row now takes the
last break that fits between any two clusters and keeps both lists. The wrap of aadd1eb9 first took
the last break between two wide clusters and cut at any cluster only with none. A Chinese answer
often holds an English word, a file name or a key with no space around it. That word is now cut
where the row ends: `READM` and `E.md`, `ab` and `cdefgh`. UAX #14 keeps two letters together
(LB28) and allows a break between an ideograph and a letter. The text stays whole; only the look is
wrong. An English token wider than a whole row, as a long link is, still breaks at the last cluster
that fits, as before.

Suggested fix: in a token wider than a whole row, take first the last allowed break where at least
one of the two clusters is wide, then the last allowed break between any two clusters. Test the
probe at 40×24 and `漢字漢字abcdefgh漢字` at width 10, which then gives `漢字漢字`, `abcdefgh` and
`漢字`.

### A7R-81: the lists of the breaks miss more brackets

The lists of 0d8b1743 hold every char that A7R-70 names. Other chars of width 2 of the same classes
of UAX #14 are still missing: `〚` and `｟` (OP), `〛`, `｠`, `﹐` and `﹒` (CL), and `゠` (NS). The
probe of A7R-70, `Name: 漢字{mark}漢` and `Name: 漢{mark}字漢` at width 10, shows each of them at
the start or the end of a row. These chars are rare in an answer.

Suggested fix: add the chars to the lists. A list from `LineBreak.txt` of every char of width 2
in the classes CL, CP, EX, IS, NS and CJ (`NO_START`) and OP (`NO_END`) closes the gap for good.

### A7R-90: a long Latin run before Chinese text leaves the row of the name empty

9bf10d17 cuts a token wider than a whole row on a row with text only when every cluster of the
token is narrow (`narrow`). A token with a wide cluster moves to the next row when the rest of the
row has no break beside a wide cluster. The move keeps a Latin word whole only when the word fits a
row. When the Latin run before the first wide cluster is itself wider than a row, the next row cuts
it too, so the move gains nothing and leaves the row of the name with no text. On the smallest
screen with the button the explanation has one row, and it shows `Claude: …`. A Chinese answer
that starts with a long path or a long link with no space before the Chinese text is this case.

Suggested fix: in place of `narrow`, cut on the row that the token comes to when a whole row has
no break beside a wide cluster in the token and the rest of the row has an allowed break:
`cut_at(&tok, width.saturating_sub(self.rest.width()), 1).is_none() && cut_at(&tok, room, 0).is_some()`.
The second part keeps A7R-60: a token of closing marks still moves. The tokens of letters only
keep their wrap, and a Latin word that fits a row still moves. A trial of this rule gives
`Name: abcd`, `efghijklmn` and `op漢字` for `Name: abcdefghijklmnop漢字` at width 10, and the 53
tests of `markdown::wrap` and `app::conflict` pass. Test that probe.

### A7R-100: no test keeps a Latin word that fits a row whole in a long token

ed486956 cuts a token wider than a whole row on the row of the name only when a whole row has no
break beside a wide cluster. This first half of `stuck` keeps a Latin word that fits a row whole:
the token moves to the next row and breaks there beside the first ideograph. No test checks it.
Without it, `Name: abcdefgh漢字漢字` at width 10 gives `Name: abcd`, `efgh漢字漢`, `字`, and every
test passes. A file name inside a Chinese answer on the row of the name is this case.

Suggested fix: in `a_filled_wrap_keeps_a_latin_word_inside_chinese_text`, assert that
`Name: abcdefgh漢字漢字` at width 10 gives `Name: `, `abcdefgh漢`, `字漢字`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| A7R-1 | 0f3dd45c: `cut` bounds the joined list at 20,000 chars on a char, with the line "the rest of the list of the lost changes is not shown" | a critic with a new context that did not write the fix | accepted | Mutant: no cut of the list; `the_prompt_is_cut_at_its_limits` fails. Mutant: `nth(PART_CHARS - 1)`; the same test fails. Probe: a backup of 20,000 rows of `строка 漢字 ё` gives a prompt of 40,776 chars (68,112 bytes) with the mark; one row of 70,000 `ж` gives 40,776 chars; no panic. With a file name of 255 chars the prompt has 62,246 chars: the bound holds, but it is a little above the 62,000 that the commit message states. |
| A7R-2 | 0f3dd45c: `Failed` goes through `short` with `ERROR_CHARS` = 200 | a critic with a new context that did not write the fix | accepted | Mutant: `Failed(why)` with no `short`; `the_answer_and_the_error_are_cut_to_one_line` fails. Mutant: `ERROR_CHARS` = 600; the same test fails. Probe at 80×24: an error of 200 lines and an error of 400 `漢` are on one line, and the list and the answers show. |
| A7R-3 | 0f3dd45c: the agent name comes with `Msg::Explain` and fills only the fixed words of `explain::words`; `question` no longer calls `fill` | a critic with a new context that did not write the fix | accepted | Mutant: `fill` back in `question`; `the_name_of_the_agent_fills_only_the_words_of_zendo` fails. Probe on the drawn screen: the note `{cli} {agent}.md` and an answer with `{agent}` and `{cli}` show as written, and no `Claude Code` shows. |
| A7R-4 | 0f3dd45c: `Light::Checking` while `api_pending()`; the words say that zendo still checks, and the button stays | a critic with a new context that did not write the fix | accepted | Mutants: `(None, true) => Missing`, `Checking => NoModel`, and `Checking` in the rule of `can_explain`; each fails `while_the_light_model_is_checked_the_button_waits`. Probe: after the check finds no model, a second click shows "no light model". Before `FindApi` answers, a click still shows "no light model". `FindApi` is the first command of the start and only looks up `claude` on `PATH`, while the question of a backup comes after a read of the files, so this window is too short for a click: no finding. |
| A7R-5 | 0f3dd45c: test `the_answer_of_an_old_ticket_is_dropped` | a critic with a new context that did not write the fix | accepted | Mutant: `explained` accepts any `Asking(_)`; the test fails. |
| A7R-6 | 0f3dd45c: tests of the cuts at and past their limits, with multi-byte text | a critic with a new context that did not write the fix | accepted | Mutants of `PART_CHARS`, of the cut of the list and of `ERROR_CHARS` fail the tests of A7R-1 and A7R-2. A wide answer is not tested: A7R-11. |
| A7R-7 | 0f3dd45c: `Question::system` gives `Lost` its own system prompt; `api::ask` takes the question | a critic with a new context that did not write the fix | accepted | Mutant: `Lost` gets the prompt of names; `the_explanation_of_lost_changes_has_its_own_system_prompt` fails. The other questions keep the prompt of names. The prompts stay in `src/agent/api`; the core only names `Question::Lost`, and `tests/core_source.rs` passes. The call in `api::ask` is not tested: A7R-10. |
| A7R-10 | - | - | - | Open. |
| A7R-11 | - | - | - | Open. |
| A7R-10 | 04ea9f2b: the mock `claude` writes its arguments; test `each_question_sends_its_own_system_prompt` checks the system prompt of `Lost` and of `Title` through `api::ask`; `Title` is in the loop of `the_explanation_of_lost_changes_has_its_own_system_prompt` | a critic with a new context that did not write the fix | accepted | Mutant: `api::ask` sends `Question::Keys(0).system()` for every question; the new test fails. Mutant: `api::ask` sends `Question::Lost(0).system()` for every question; the new test fails. Mutant: `Title` gets the prompt of the explanation; both tests fail. The mock folder has the tag of its test, and the arguments file is in that folder, so the test runs in parallel. |
| A7R-11 | 04ea9f2b: `short` cuts by the width of each char (600 cells for an answer, 200 for an error); the name in the prompt is cut at 80 chars; tests `a_wide_answer_leaves_the_list_on_the_screen` and `the_prompt_has_a_bound_also_with_a_long_name` | a critic with a new context that did not write the fix | accepted | Mutant: `short` cuts by chars again; the wide-answer test fails. Mutant: `used >= cells`; it and `the_answer_and_the_error_are_cut_to_one_line` fail. Mutant: `ERROR_CELLS` = 600; the second test fails. Mutant: no cut of the name; the prompt has 62,246 chars and the bound test fails. Probes: 599 `a` and then `漢` cut before the wide char (600 cells, no half char); combining marks stay with their letter; no panic. An error with ESC, BEL, BS, NUL, C1 CSI and U+202E puts no control char into a cell of the screen. The prompt is per question with one name: 61,202 chars with a name of 255 chars or of 80 `漢`. Open: A7R-20, A7R-21, A7R-22. |
| A7R-20 | 39a41226: the explanation is a block of its own over the button; `split` gives it only the rows left over the first 4 rows of the list; a cut row ends with "…"; test `a_long_answer_leaves_the_first_lost_change_on_a_small_screen` | a critic with a new context that did not write the fix | rejected | Mutant: `spare = left.saturating_sub(2)` (the list keeps one row); the new test and `a_wide_answer_leaves_the_list_on_the_screen` fail. Mutant: `fitted` adds no "…"; all 79 tests of `conflict` pass, so the "…" of a cut is not tested (A7R-31). Probe at 60×20 and 80×24 with 140 words and 400 `漢`, also with a list of 40 rows scrolled to its end: the list keeps its first rows or its window with "↑ 31 rows above" and "↓ 10 rows more", and the cut row ends with "…". A resize after the answer to 40×12, 20×8, 3×3, 1×1, 200×60 and back to 60×20 gives no panic. Rejected: the explanation can get no row while the button shows, so a click shows nothing (A7R-30, a regression of this fix). |
| A7R-21 | 39a41226: `short` cuts between grapheme clusters; a cluster counts at least one cell, and the cut stops at 4 bytes per cell; tests in `the_cut_of_the_answer_keeps_whole_clusters_and_bounds_chars_of_no_width` | a critic with a new context that did not write the fix | accepted | Mutant: no `.max(1)`; the test fails (799 `U+200B` in place of 599). Mutant: no byte cap; the test fails on the combining marks. Mutant: a cut per char with `.max(1)`; the test fails on the flag pair. Probes at 80×24: 598 and 599 `a` before a ZWJ family keep the family whole or cut before it; 400 ZWJ families give 2,405 bytes; 3,000 `U+00AD` give 1,211 bytes. An answer with ESC, BEL, BS, CR, LF, TAB, NUL, C1 CSI and U+202E puts no control char into a cell; TAB and LF become spaces. Hebrew text wraps and is cut with "…". The rows of the explanation still split a cluster at a wrap: A7R-32, in shared code. |
| A7R-22 | 39a41226: `told` turns an answer of width 0 after the cut into `Failed("it gave no answer")`; test `an_empty_answer_says_so_and_the_button_comes_back` | a critic with a new context that did not write the fix | rejected | Mutant: `text.trim().is_empty()`; the test fails on `U+200B`. Mutant: no check; the test fails. The words match the other failures: "Claude could not explain the changes (it gave no answer): try again." Rejected: two answers with no visible text still show `Claude:` and nothing more. Probe at 80×24: the answer `"\u{1b}\u{7}"` (ESC, BEL) has a width above 0 in `unicode-width`, so it becomes `Told`; the screen shows `Claude:` alone and no button, the symptom of the finding. The answer of 3,000 `U+FE0F` is one cluster over the byte cap, is cut to "…", and shows `Claude: …` with no button. Suggested fix: decide on the whole answer before the cut whether it has a char that is not a control char and has a width above 0, and test ESC alone and a flood of `U+FE0F`. |
| A7R-20 | 5fecf53f with 39a41226: the explanation gets the rows over the first 4 rows of the list; on a small screen it gets its first row before the list gets more than its first row and the row that counts the rest | a critic with a new context that did not write the fix | accepted | Probe with a list of 120 rows and an answer of 700 `漢`: at 60×20 the list keeps `line 1`, `− b0`, `+ a0` and "↓ 117 rows more", and three rows of the answer show, the last with "…"; at 80×24, 40×24 and 200×30 the list keeps 4 rows or more. The test `a_long_answer_leaves_the_first_lost_change_on_a_small_screen` passes. At 60×16 the one row of an answer that starts with a long token shows only `Claude: …`: A7R-41. |
| A7R-22 | 5fecf53f: `told` decides on the whole answer, before the cut: an answer with no char that is no white space and has a width above 0 is `Failed`; test `an_empty_answer_says_so_and_the_button_comes_back` with ESC+BEL, 3,000 `U+FE0F` and ZWJ+WJ+VS16 | a critic with a new context that did not write the fix | accepted | Mutants, each restored: `told` of 39a41226 (width of the cut); no white-space check; width `is_some()` (a char of no width counts); the check on the text of `short` in place of the whole answer (the "…" of the flood counts). Each fails the test. Probes at 80×24: `U+3164`, `U+00AD`, `U+00A0`, `U+3000`, `U+FEFF`, `U+202E U+2066` and tag chars each give "gave no answer" and the button. `U+2800` takes a cell and shows as `Told`: no finding. An answer whose visible text comes after the cut still shows `Claude: …` with no button: A7R-40. Time of the answer step in the test profile: 3.3 million `U+200B` and then text (10 MB) 0.35 s; 10 MB of `U+FE0F` 1.2 s; 10 MB of `a ` also 1.2 s. The cost is linear and comes mostly from `split_whitespace` in `short`, which is older than this fix; the output of the light model has the bound of its output tokens: no finding. |
| A7R-30 | 5fecf53f: `offers` shows the button only where `split`, with one row of explanation and the button, gives both; `split` gives the explanation its first row before the button and before the list gets more than two rows; `conflict_rect` and `split_now` use `offers`; test `each_screen_with_the_button_has_a_row_for_the_explanation` | a critic with a new context that did not write the fix | accepted | Mutants, each restored: `conflict.rs` of 39a41226; `offers` true after `can_explain`; no `first` row; `split_now` with `can_explain` in place of `offers`. Each fails the new test. Survived: the button rule `left > two` (equivalent, since `offers` already asks for two more rows), and `conflict_rect` with `can_explain` (by the count of `want`, only a blank row more in a box with no button). Probe over widths 20, 30, 40, 50, 60, 72, 80, 120 and 200, heights 3 to 60, lists of 2, 3 and 120 rows, and a note name of 123 chars: where the button shows, the states asking, failed (an error of 400 chars) and told each get a row, the button comes back after a failure, and no height above the first one loses the button. The first height is 16 at 60 and 15 at 80, as the test states. At widths 20 and 30 the row shows only `Claude …` or `Claude could not …`: cut, but there. A resize while the answer shows: 60×15 keeps the answer and two rows of the list; 60×14 and smaller hide the answer with no hint, as before a click, and 60×16 and 200×60 show it again; after a failure the button shows only where `offers` holds (40×20, 200×60). A click on the place of a button that a resize removed goes through the hit map of the last frame (MOUSE-1), and the next frame shows the state by the new size: no finding. No key asks for an explanation; the button is for the mouse only since 8aa04f96, outside this fix. |
| A7R-31 | 5fecf53f: an assert in `a_long_answer_leaves_the_first_lost_change_on_a_small_screen` that the last row of the answer ends with "…" | a critic with a new context that did not write the fix | accepted | Mutant: `fitted` adds no "…"; the test fails. The assert finds the row by the first 3 bytes of the answer (`wor`, `漢`), so it reads a row of the answer, not of the list. |
| A7R-32 | 5fecf53f: `wrap_with` hard-breaks a long token between grapheme clusters, by the width of each cluster; test `a_hard_break_keeps_clusters_whole` in the new `wrap_tests.rs` | a critic with a new context that did not write the fix | accepted | Mutants: the loop per char of 39a41226 fails the test; clusters with the width summed per char fail it (1 family in a row in place of 4). Probe against the old wrap at widths 1 to 40, with no prefix and with ` › `: a long URL, CJK text, 50 `á` with two combining marks, a token of only combining marks, Hangul jamo and a ZWJ chain of 40 emoji give the same rows. Changed rows: `❤️` (with VS16) now counts 2 cells, so no row is wider than its width (the old rows held 9 hearts, 18 cells, at width 9); a ZWJ family stays whole; ESC, CR and TAB in a long token now count 1 cell, as `tok.width()` already counted them for the choice of the break, and the draw shows no control char, so no row gets wider. Callers: the messages of the chat (`transcript/lay.rs`, `wrap_rows`), the markdown view (`markdown/mod.rs`, `table.rs`), the diff (`docs/delta.rs`) and the overlays; `front_rows` counts the chars of the rows, and the change keeps each char. |
| A7R-40 | 9608ed2e: `kept` returns the part of the answer that fits 600 cells and whether the rest is cut; `told` looks for a visible char only in that part, without the "…"; `short` uses `kept`; test `an_answer_with_its_text_past_the_cut_is_no_answer` | a critic with a new context that did not write the fix | accepted | Mutants, each restored: `told` checks the whole text (the code of 5fecf53f); `told` checks the kept part with the "…" of a cut. Each fails the new test; the second also fails `an_empty_answer_says_so_and_the_button_comes_back`. Probe at 80×24: 599 `U+200B` and then `The heading.` show `Claude: T…` and no button; 600 `U+200B` and then the text show "Claude could not explain the changes (it gave no answer): try again." and the button. The words say "no answer" for an answer with text after 600 cells of invisible chars. A skip of the leading invisible chars would show that text, but only a broken output of the model starts so, the button asks again, and the words are the words of A7R-22: no finding. The header of the commit says "from its first visible text"; the code does not skip leading invisible chars, it judges the kept part. `short` gives the same text as before for an error. |
| A7R-41 | 9608ed2e: `wrap_filled` starts a token wider than a whole row on the row that it comes to; the explanation in `src/core/ui/conflict.rs` uses it, the words of the question and every other caller keep `wrap_with`; tests `a_filled_wrap_starts_a_long_token_on_the_row_it_comes_to` and `a_long_token_of_the_answer_starts_on_the_row_of_the_name` | a critic with a new context that did not write the fix | rejected | Mutants, each restored: `breaks = false` (both tests fail); the explanation with `wrap_with` (the test of the screen fails); `breaks` for each token wider than the rest of the row (the wrap test fails on `ordinary`); `breaks` with no `fill` (the wrap test fails). Survived: `w >=` in place of `w >` (a token of exactly one row; no test). Probe of `wrap_filled` at widths 0 to 12 with `Claude: ` and a mix of words, CJK, a newline and ZWJ families: every char stays, no panic; at width 0 to 2 each cluster gets a row, as with `wrap_with`. The probe of the finding passes: 700 `漢` at 60×16 show `Claude: 漢 漢 …`. Rejected: a token wider than the rest of the row of the name but not wider than a whole row still moves to the next row. At 60×16 the row has 55 cells, `  Claude: ` takes 10, and a token breaks only above 53 cells, so a token of 46 to 53 cells (23 to 26 ideographs) shows `Claude: …` and no char of the answer. Probe: `标题被改写，删除了两段，新增了一个列表和三行说明。` (25 chars, 50 cells) and 25 `漢` show `Claude: …`; 22 `漢` and a Japanese sentence of 27 chars show text. The system prompt asks for a few words, so a Chinese answer of one short sentence is this case. Suggested fix: in `wrap_filled`, start each token that does not fit the rest of the row on that row when it can break between its chars (CJK ideographs and kana, UAX #14), or with `fill` for each such token; test 60×16 with a Chinese sentence of 25 chars and a token of exactly one row. |
| A7R-41 | 63916da4: `wrap_filled` breaks a token that does not fit the rest of the row between two wide clusters, at the last one that fits (`wide_cut`); a token wider than a whole row starts on the row it comes to; `wrap_with` is unchanged; tests `a_filled_wrap_breaks_between_ideographs_and_keeps_words`, `a_long_token_of_the_answer_starts_on_the_row_of_the_name` (also a sentence of 25 chars at 60×16) and `an_english_answer_breaks_between_its_words` | a critic with a new context that did not write the fix | accepted | Mutants, each restored from a copy: `wide_cut` gives no cut (the wrap test and the screen test fail, the screen test on the sentence of 25 chars); a cut at any cluster (the wrap test fails on `abc漢字`, the English test fails); a cut where only the next cluster is wide (the wrap test fails); `used < room` (the wrap test fails); `whole` with `>=` (the wrap test fails on the token of exactly one row); the explanation with `wrap_with` (the screen test fails). Probes at 60×16: a Chinese and a Japanese sentence, a Korean sentence, a mixed English and Chinese sentence, 26 and 27 `漢` all start on the row of the name and end with `…`; at 60×20, 80×24 and 40×24 every char shows. Probe of `wrap_filled` at widths 8 to 14 with kana, hangul, emoji, fullwidth Latin and mixed text: every char stays, no row is wider than its width. Korean words break between syllables, as UAX #14 allows. A row can start with `，` or `ー`: A7R-60. |
| A7R-60 | aadd1eb9: `wrap_filled` breaks between two wide clusters only where the next cluster is no closing mark, `ー` or small kana (`NO_START`) and the cluster before is no opening bracket (`NO_END`); `fill` applies the rule again to each part of a token, moves a token with no allowed break to the next row, and cuts a token wider than a whole row at any cluster when no allowed break fits; tests `a_filled_wrap_starts_no_row_with_a_closing_mark` and `no_row_of_the_explanation_starts_with_a_closing_mark` | a critic with a new context that did not write the fix | rejected | Mutants, each restored from a copy: `breaks_between` with neither list (both new tests fail); with no `NO_END` check (the wrap test fails, on `「`); with no `NO_START` check (both new tests fail); `fill` with no move to the next row (the new wrap test, the wrap test of A7R-41 and `an_english_answer_breaks_between_its_words` fail); one cut only, then a hard break of the rest (the new wrap test fails); no cut at any cluster for a token wider than a whole row (the wrap test of A7R-41 fails). Probes of `wrap_filled`: `Name: 漢字」。漢字` at width 10 gives `Name: 漢` and `字」。漢字`, so a run of two marks stays whole; 12 `」` at width 10 are cut at any cluster, as no allowed break exists; `漢` at width 1 and `」」」` at width 0 end, with every char kept: the loop ends, as each pass cuts a part of at least one cluster or moves to a row with no text. ASCII text against the `wrap_filled` of 63916da4 at widths 1 to 39, with no prefix, `  ` and `  Claude: `: only a word wider than a row changes; its trailing space now stays at the end of its row, where the old wrap started the next row with a space or made a row of one space. At a width not above the 2 cells of `rest`, a word leaves one empty row more; the box is then at most 7 cells wide: no finding. `wrap.rs` has 194 lines and `fill` 28. Rejected: the cut at any cluster of a token wider than a whole row ignores both lists, also on a row that already holds text. Probe at 40×24 (rows of 35 cells): the answer `The heading changed: 「标」字被改写了，删除了两段，新增了一个列表和三行说明。` shows a row that starts with `」 字 被 改 写 了`, and `The heading changed: a 「标」字被改写了，…` shows a row that ends with `「`. In `wrap_filled` at width 10, `Name: 漢」」漢字漢字漢字` gives the row `」漢字漢字`; at width 35 with `  `, `Claude: The heading changed: abc，标题被改写了，…` gives a row that starts with `，`. The commit message says that the same rule holds inside a token wider than a row. With `first` wider than `rest`, which no caller uses, `hard_break` cuts a token that fits a row: `wrap_filled("漢」」」漢", 10, "Name: ", "")` gives `」」漢`. Suggested fix: in the cut of a token wider than a whole row, take the last break that fits between any two clusters and keeps both lists; with none, move the token to the next row when the row holds more than `start` cells, and cut at any cluster only on a row with no text; test both probes at 40×24 and `Name: 漢」」漢字漢字漢字`. Open: A7R-70. |
| A7R-60 | 0d8b1743: `fill` breaks a token at the last allowed break that fits (`cut_at`: in a token wider than a whole row between any two clusters, in a smaller token only between two wide clusters; both keep `NO_START` and `NO_END`); with none it moves to the next row when the row holds more than `rest`; only on a row with no text a token wider than a whole row is cut at any cluster, else `hard_break`; tests `a_filled_wrap_starts_no_row_with_a_closing_mark` (`Name: 漢」」漢字漢字漢字`, 12 `」`, a token past a wide name) and `no_row_of_the_explanation_starts_with_a_closing_mark` (both answers of the rejection at 40×24) | a critic with a new context that did not write the fix | accepted | Mutants, each restored from a copy: the cut at any cluster also on a row with text (`whole` in place of `whole && !moves`; both new tests fail); no move to the next row (`None if false`; both new tests, the wrap test of A7R-41 and `an_english_answer_breaks_between_its_words` fail); a token wider than a whole row breaks only between wide clusters (the wrap test of A7R-41 fails on `Name: abcdefghijkl`). Probes of `wrap_filled`: `Name: 漢」字` at widths 0 and 1, `」」」漢` and `漢漢漢` at width 1 with `rest` of 2 cells, 12 `「` past `Name: `, ZWJ families at width 3 and `U+200B` at width 0: every probe ends and keeps every char. The loop ends: a cut shortens the token, and a move sets the row to `rest`, so the next pass cuts, pushes or hard-breaks. A width below one wide cluster gives an empty row before the first wide cluster, as `hard_break` did before: no finding. A Latin word wider than a row (`Name: abcd`, `efghijkl`) and a long link after `  Claude: see ` break as with the wrap of aadd1eb9. The screen probes of the rejection at 40×24 and the sentence with `「标」` at 60×16 start no row with a closing mark and end none with an opening bracket. `wrap.rs` has 198 lines. New: a word inside Chinese text is cut in the middle (A7R-80). |
| A7R-70 | 0d8b1743: `NO_START` gains `〞` `〟`, `ゝ` `ゞ` `ヽ` `ヾ` `〻`, `゛` `゜` and `ㇰ` to `ㇿ`; `NO_END` gains `〝`; test `a_filled_wrap_keeps_each_mark_of_cjk_type` | a critic with a new context that did not write the fix | accepted | Mutant: the lists of aadd1eb9; the new test fails. The test checks each new char on its own, so the removal of any one of them fails it. Each probe of the finding now keeps the mark with the char before it. Open: more chars of the same classes (A7R-81). |
| A7R-80 | 9bf10d17: `cut_at` takes the number of wide clusters that a break needs beside it: 2 in a token that fits a row, 1 in a wider token, 0 as the last fallback on a full row or at once for a token of narrow clusters only (`narrow`); tests `a_filled_wrap_keeps_a_latin_word_inside_chinese_text` and `a_file_name_inside_a_chinese_answer_stays_whole` (README.md at 40×24) | a critic with a new context that did not write the fix | accepted | Mutant: `if whole { 0 } else { 2 }` (a token wider than a row breaks between any two clusters, the code of 0d8b1743); both new tests fail. Mutant: no `narrow` in `any`; the wrap test of A7R-41 fails on `Name: abcdefghijkl`. The probe of the finding at 40×24 gives the rows `Claude: 标题被改写了，删除了README.md` and `中的两段，…`. The result `abcdefgh漢` and `字` for `漢字漢字abcdefgh漢字` at width 10 is right, and the row `abcdefgh` and `漢字` that the finding expected was wrong: UAX #14 allows a break between a letter and an ideograph and between two ideographs (LB31; AL and ID are in no rule of no break), the suggested rule takes the last break beside a wide cluster that fits, and that break fills the row. `漢字abcdefghijkl漢字` gives `漢字`, `abcdefghij`, `kl漢字`, as a browser with `overflow-wrap: break-word` does. Probes of `wrap_filled` at widths 0 and 1 with a name, with ideographs, letters and closing marks: every probe ends and keeps every char. Open: a long Latin run before ideographs leaves the row of the name empty (A7R-90). |
| A7R-81 | 9bf10d17: `NO_END` gains `〚` `｟`; `NO_START` gains `〛` `｠` `゠` `﹐` `﹒`; test `a_filled_wrap_keeps_each_mark_of_cjk_type` checks each char on its own | a critic with a new context that did not write the fix | accepted | Mutant: both lists of 0d8b1743; the test fails. Mutant: only `NO_END` of 0d8b1743; the test fails on the loop of the opening brackets. The test checks each new char in its own assert, so the removal of any one of them fails it. Each char is of width 2 and of the class that its list covers. |
| A7R-90 | ed486956: `fill` cuts a token wider than a whole row on the row that it comes to when a whole row has no break beside a wide cluster and the rest of the row has an allowed break (`stuck`, in place of `narrow`); tests `a_filled_wrap_keeps_a_latin_word_inside_chinese_text` (`Name: abcdefghijklmnop漢字` at width 10) and `a_long_path_before_chinese_text_starts_on_the_row_of_the_name` (60×16) | a critic with a new context that did not write the fix | accepted | Mutant: `wrap.rs` of 9bf10d17; both new tests fail, the wrap test with `Name: `, `abcdefghij`, `klmnop漢字`. Mutant: `stuck` with no check of the rest of the row; the test of A7R-60 fails (12 `」`). Survived: `stuck` with no check of a whole row (A7R-100). The 45 tests of `markdown::wrap` and `app::conflict`, with those of A7R-41, A7R-60, A7R-70 and A7R-80, pass. Probes of `wrap_filled` at width 10: `Name: abcdefghij漢字` gives `Name: `, `abcdefghij`, `漢字` (a run of one row moves whole); `Name: abcdefghijk漢字` gives `Name: abcd`, `efghijk漢`, `字`; `Name: abc」」」」」」」漢字` gives `Name: ab`, `c」」」」`, `」」」漢字`, where the code of 9bf10d17 cut `abc` on the next row too; with `rest` of 2 cells the run is cut by the row of 8 cells. Probes at widths 0, 1 and 2, with and without a name and `rest`, with letters, ideographs, closing marks and `U+200B`: every probe ends and keeps every char. `wrap.rs` has 204 lines; clippy gives no warning; `tests/code_size.rs` passes. |
| A7R-100 | 5f5705fd: test `a_filled_wrap_keeps_a_latin_word_inside_chinese_text` also checks `Name: abcdefgh漢字漢字` at width 10: `Name: `, `abcdefgh漢`, `字漢字` | a critic with a new context that did not write the fix | accepted | On 5f5705fd the 5 tests of `markdown::wrap` pass. Mutant: `let stuck = cut_at(&tok, room, 0).is_some();` (no check of a whole row); the test fails with `Name: abcd`, `efgh漢字漢`, `字`; the other 52 tests of `markdown::wrap` and `app::conflict` pass. The change touches only the test file and the version. |

## Checks run

- `cargo nextest run -j 8` on 8aa04f96: 2,876 passed, 1 failed:
  `runtime::terminal::scenario::each_event_becomes_one_message`, a timer test, failed under load
  and passed alone. It does not touch this commit.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- Probes in `src/core/app/conflict_tests.rs` (removed after the review):
  `probe_prompt_size_of_many_lost_lines`, `probe_long_error`, `probe_braces_in_the_name`,
  `probe_pending_api` fail; `probe_utf8_cuts` and `probe_small_screens` pass.
- Mutants, each restored from a copy: the hit of the button (killed), the button rule of `split`
  (killed), the `take_if` of `answer` (killed), the reset of `explain` in `both` (killed), the
  ticket check of `explained` (survived), the two cut limits (survived).
- On 0f3dd45c: `cargo nextest run -j 8 --lib conflict`: 74 passed.
  `cargo clippy --all-targets -- -D warnings`: no warning. The whole suite with the mutant of
  A7R-10, which changes only the system prompt: 2,900 passed.
- Probes on 0f3dd45c in `src/core/app/conflict_tests.rs` (removed after the review):
  `probe_huge_backup_prompt`, `probe_long_name_prompt`, `probe_checking_then_missing` and
  `probe_name_on_screen` pass; `probe_errors_and_answers_at_80x24` shows A7R-11.
- Mutants on 0f3dd45c, each restored from a copy: the cut of the list, `nth(PART_CHARS - 1)`, no
  `short` for an error, `ERROR_CHARS` = 600, the ticket check, `Checking` as `Missing` in
  `explain`, `Checking` as `NoModel` in `Conflicts::explain`, `Checking` in the rule of
  `can_explain`, `fill` back in `question`, and `Lost` with the prompt of names (each killed);
  `api::ask` with the prompt of names for every question (survived the whole suite), and `Title`
  with the prompt of the explanation (survived the tests of `agent::api`).
- On 39a41226: `cargo nextest run -j 8 --lib conflict`: 79 passed. `cargo nextest run --test
  traceability --test code_size`: 6 passed. `cargo clippy --all-targets -- -D warnings`: no
  warning.
- Probes on 39a41226 in `src/core/app/conflict_tests.rs` (removed after the review):
  `probe_small_screens` at 40×12, 20×8, 30×10, 40×9 (no button, as before), 60×14 and 60×15
  (A7R-30), 60×20 and 80×24; `probe_resize_after_answer`; `probe_injection_rtl_zwj` (A7R-22,
  A7R-32); `probe_long_list_and_answer`. None panics.
- The helper `words` now reads only inside the borders of the question. With the old helper only
  `the_answer_of_claude_shows_in_the_question` fails: text of the screen behind the box splits
  "Which version". Every negative assert of the tests that use `words` also holds with the old
  helper, which reads the whole screen, so the change hides no text outside the box.
- Mutants on 39a41226, each restored from a copy: the list keeps one row (killed), no "…" in
  `fitted` (survived, A7R-31), no `.max(1)` (killed), no byte cap (killed), a cut per char
  (killed), `trim().is_empty()` in `told` (killed), no check in `told` (killed).
- On 5fecf53f: `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run -j 8`:
  2,992 passed. `cargo nextest run -j 8 --lib conflict wrap`: 97 passed. `cargo nextest run --test traceability --test code_size`: 6
  passed.
- Probes on 5fecf53f in `src/core/app/conflict_tests.rs` (removed after the review):
  `probe_v60_grid` (A7R-30), `probe_v60_resize`, `probe_v60_told` (A7R-22, A7R-40),
  `probe_v60_wrap` (A7R-32, against a copy of the old wrap) and `probe_v60_a20` (A7R-20, A7R-41).
  None panics.
- Mutants on 5fecf53f, each restored from a copy: `conflict.rs` of 39a41226, `offers` true, no
  `first` row, `split_now` with `can_explain`, no "…" in `fitted`, `told` of 39a41226, no
  white-space check, width `is_some()`, the check on the text of `short`, the wrap per char, and
  the width per char of a cluster (each killed); the button rule `left > two` and `conflict_rect`
  with `can_explain` (survived, equivalent or a blank row only).
- On 9608ed2e: `cargo nextest run -j 8 --lib`: 2,026 passed. `cargo clippy --all-targets -- -D
  warnings`: no warning.
- Probes on 9608ed2e (removed after the review): `probe_v67` in `src/core/app/conflict_tests.rs`
  (CJK answers of 22, 25 and 700 chars, a Chinese and a Japanese sentence, a long Latin token,
  599 and 600 `U+200B` before text) and `probe_v67_wrap` in `src/text/markdown/wrap_tests.rs`
  (`wrap_filled` at widths 0 to 12). None panics.
- Mutants on 9608ed2e, each restored from a copy: `told` on the whole text, `told` with the "…",
  the explanation with `wrap_with`, `breaks = false`, `breaks` for each token over the rest of
  the row, `breaks` with no `fill` (each killed); `w >=` in `breaks` (survived).
- On 63916da4: `cargo nextest run -j 8 --lib --test code_size --test traceability`: 2,053 passed.
  `cargo clippy --all-targets -- -D warnings`: no warning. Probes `probe_v74_screens` in
  `src/core/app/conflict_tests.rs` and `probe_v74_wrap` in `src/text/markdown/wrap_tests.rs`
  (removed after the review); none panics.
  Mutants, each restored from a copy: see the row of A7R-41 (each killed).
- On aadd1eb9: `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run -j 8
  --lib --test code_size --test traceability`: 2,076 passed. Probes `probe_v79_wrap` in
  `src/text/markdown/wrap_tests.rs` (against a copy of the wrap of 63916da4) and
  `probe_v79_screen` in `src/core/app/conflict_tests.rs` at 40×24, 60×20 and 80×24 (removed after
  the review); none panics. Mutants, each restored from a copy: see the row of A7R-60.
- On 0d8b1743: `cargo clippy --all-targets -- -D warnings`: no warning. `cargo nextest run -j 8
  --lib --test code_size --test traceability`: 2,081 passed. Probes `probe_v82_wrap` and
  `probe_v82_marks` in `src/text/markdown/wrap_tests.rs` and `probe_v82_screen` in
  `src/core/app/conflict_tests.rs` at 40×24 and 60×16, also against the wrap of aadd1eb9 (removed
  after the review); none panics. Mutants, each restored from a copy: see the rows of A7R-60 and
  A7R-70.
- On 9bf10d17: `cargo clippy --all-targets -- -D warnings`: no warning. `cargo test --lib`:
  2,086 passed, 3 failed: timer tests of `runtime::terminal`, under a load average of 14; a
  second run failed a different set of them. 9bf10d17 does not touch `src/runtime`. The 53 tests
  of `markdown::wrap` and `app::conflict` pass, also the tests of A7R-41, A7R-60 and A7R-70.
  Probes `zz_probe` in `src/text/markdown/wrap_tests.rs` and `zz_probe_screen` in
  `src/core/app/conflict_tests.rs` at 60×16 (removed after the review); none panics. Mutants,
  each restored from a copy: see the rows of A7R-80 and A7R-81.
