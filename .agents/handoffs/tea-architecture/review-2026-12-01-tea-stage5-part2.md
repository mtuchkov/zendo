---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 5 part 2 (slice S8): the commits of 846778d..18b1578 (ce05064, 37a19f1, 610f2ed, 46a8fc0, 18b1578) and the spec commit 4b57ea8 (REKEY-2, KEYMAP-3)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 2 of the move to The Elm Architecture

The review covers the typed actions of the key handlers of the core, the new actions of the
editing keys and of the lists and questions, and KEYMAP-3 over the overlays (`global_over`). The
review compared the key behaviour at 846778d and at 18b1578 with tests in a copy of the
repository. The plain keys keep their behaviour, the default keymaps have no new clash, and a
keymap file without the new actions keeps the old keys (the defaults are per action). The review
found six defects, and the review of their fixes one more: the modifier variants of the editing keys stopped working, `alt-enter` in the
`@` suggestions sends the message, `alt-?` no longer closes the help, KEYMAP-3 does not hold in
the float and in the theme picker, and fixed keys stay in the core where the metric does not see
them.

## Scope

Reviewed: the diff of `846778d..18b1578` in `src/core/app`, `src/keys`, `src/session/keys.rs`,
`resources/keymap-*.toml`, the tests of the range, and the text of 4b57ea8.

Not reviewed: what a global key over the question of an external change (UNDO-12) does when it
opens the find panel and the user opens another note there; the question flag is a field of the
active document, so the case looks safe, but it is not proven.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| S8-1 | medium | `src/core/app/write.rs:84`, `src/core/app/chat_keys.rs:118` | A key with a modifier that has no action of its own no longer does the move or the edit of its plain key: `shift-backspace` deletes nothing in write mode and in the chat input, `shift-enter` breaks no line in write mode, `ctrl-up` and `alt-up` do not move in write mode. | - (no change that a requirement allows) | fixed |
| S8-2 | low | `src/core/app/at.rs:136` | With the `@` suggestions open, `alt-enter` (and `ctrl-enter`) sends the message with the half typed `@word`; before, it took the suggestion. | - | fixed |
| S8-3 | low | `src/core/app/input.rs:286` | `alt-?` over the help closes the help and opens it again, so the help stays; before, `alt-?` closed it, and `f1` still does. | KEYMAP-3, PANES-30 | fixed |
| S8-4 | medium | `src/core/app/input.rs:278` | `global_over` skips the whole float, so no global key with `ctrl` or `alt` works there except quit, wider, narrower and help: `alt-m` does nothing, though FLOAT-10 covers only the keys that open a pane or move the focus. | KEYMAP-3 | fixed |
| S8-5 | medium | `src/core/app/input.rs:84` | In the theme picker (a mode) the global keys with `ctrl` or `alt` other than help and quit do nothing: `alt-=` and `alt-b` change nothing. The acceptance test `a_global_action_works_everywhere` has no theme picker, no font list and no float. | KEYMAP-3 | fixed |
| S8-6 | low | `src/core/app/date_keys.rs:57`, `src/core/app/questions.rs:65` | The core still names keys: `h j k l` of the date selector and `space` of an agent question with many answers are char comparisons, which `key_literals` does not count; the claim "key_literals is 0" hides them. | KEYMAP-5 | skipped |
| S8-7 | low | `src/core/app/chat_keys.rs:47` | The fix of S8-1 gives a modified arrow with no action the whole action of the plain key: `ctrl-up` and `alt-up` on the first row of the chat input now recall the message before (HISTORY-1), and `ctrl-down` and `alt-down` on the last row recall the next one; at 846778d a modified arrow only moved the cursor, and only the plain arrows recalled. | - | fixed |

### S8-1: modifier variants of the editing keys

Before S8, `write_key` and `input_key` matched `KeyCode::Enter`, `Backspace`, `Delete`, the arrows
and the page keys with any modifier; now each is an action of the keymap with one plain key, and
`write_key` and `input_key` only type a char. zendo turns on the kitty keyboard protocol
(`src/tui/modes.rs:14`), so kitty, WezTerm, Ghostty and foot send `shift-backspace` and
`shift-enter` with the shift: a user who deletes while shift is down for a capital letter loses
the key. Proof: tests in the copy, each passes at 846778d and fails at 18b1578:
`shift-backspace` in write mode (text stays `"XY…"`), `shift-enter` in write mode, `ctrl-up` in
write mode, `shift-backspace` in the chat input (input stays `"XY"`).

Suggested fix: when a key has no action, look up the action of the same key without `shift`,
`ctrl` and `alt` for the moves and edits of `[write]` and `[chat]` (left, right, up, down, page
keys, newline, backspace, delete), or add `shift-backspace`, `shift-delete`, `shift-enter` to the
defaults; add a test for each variant.

### S8-2: `alt-enter` in the `@` suggestions

`key_at` took a suggestion for `KeyCode::Enter` with any modifier; now only for `send` (plain
`enter`) and the key of `next_pane`. `alt-enter` is `send_now`, so the key goes on to the chat and
sends the text with `@pla`. Proof: a unit test in `composer_tests.rs` that calls `key_at` with
`alt-enter` gives `Taken("docs/plan.md")` at 846778d and `Unused` at 18b1578. The suggestions of
`/` already took only a plain `enter`, so they did not change.

Suggested fix: take a suggestion also for `ChatAct::SendNow` in `key_at`.

### S8-3: `alt-?` over the help

`global_over` closes the help and then runs the global `help`, which opens it again. Proof: a test
that presses `alt-?` twice in read mode: the help is closed at 846778d and open at 18b1578.

Suggested fix: in `global_over`, let the `help` action over the help only close it, as `f1` does;
or ask the user whether the help action shall toggle.

### S8-4: KEYMAP-3 in the float

KEYMAP-3 (revision 3) makes only the key float an exception. The journal says that FLOAT-10
contradicts KEYMAP-3 and waits for the user, but the code skips every global key, also those that
FLOAT-10 does not cover (music, find, the sessions, the pane edges). Proof: a test that opens the
float with `alt-n` and presses `alt-m`: no flash and no change of the music, at both revisions.

Suggested fix: let `global_over` run the global actions in the float except those that open a
pane or move the focus (FLOAT-10); record the open question in the milestone until the user
decides, and add the float to the acceptance test.

### S8-5: KEYMAP-3 in the theme picker

`key_screen` gives every key in `Mode::Theme` to `key_theme`, after help and quit. Proof: a test in
the theme picker: `alt-=` leaves the width at 76, `alt-b` shows no tree, at both revisions. S8
claims KEYMAP-3 for each mode.

Suggested fix: run `global_of` for a key with `ctrl` or `alt` that `[theme]` has no action for,
before `key_theme` and `key_font_list`; add the theme picker and the font list to the places of
`a_global_action_works_everywhere`.

### S8-6: keys that the core still names

`date_move` compares the typed char with `h`, `j`, `k`, `l` (TEXT-16 names them, so the
requirements of TEXT-16 and KEYMAP-5 disagree), and `question_key` compares it with `' '`. The
check in `tests/core_source.rs:137` counts only `KeyCode::`. Proof: `grep` for `Some('` in
`src/core/app` shows both lines at 18b1578.

Suggested fix: make the space of an agent question the action `toggle` of a pane (as the tips
do), and either record TEXT-16 as an exception of KEYMAP-5 in the spec (user decision) or make
`h j k l` actions of the date selector; let the check count char comparisons of typed keys.

### S8-7: a modified arrow recalls the history in the chat input

Found in the review of the fix of S8-1 (c24af20). The fallback calls `input_action(Up)`, and
`input_action` tries `recall` before the move. Proof: a test with one message in the history of
the session, the draft `draft` in the input and `ctrl-up`: the input is `"draft"` at 846778d and
`"old message"` at c24af20. The draft comes back with `down`, so no text is lost.

Suggested fix: in the fallback of `key_panel`, move the cursor for `Up` and `Down`
(`input_mut().vertical`) without the recall, as `input_key` did at 846778d; add the case to
`a_key_with_a_modifier_and_no_action_does_what_the_plain_key_does`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S8-1 | c24af20 | a critic with a new context | accepted | `shift-backspace` (write, float, chat), `shift-enter` and `ctrl-up` (write) work again; `ctrl-alt-<letter>` still edits nothing. The fallback adds the recall of S8-7. |
| S8-2 | c24af20 | a critic with a new context | accepted | `key_at` takes on `send` and `send_now`; the unit test checks `alt-enter`. |
| S8-3 | c24af20 | a critic with a new context | accepted | `alt-?` twice: the help is closed, as at 846778d. |
| S8-4 | c24af20 | a critic with a new context | accepted | The user decided on 2026-12-01 that FLOAT-10 wins in the float; KEYMAP-3 names the exception. `alt-m` in the float gives the music answer and the float stays. |
| S8-5 | c24af20 | a critic with a new context | accepted | `alt-=` and `alt-b` work in the theme picker; `j`, `esc` and `ctrl-q` keep their effect there. The font list uses `[theme]` too, so the same check guards its keys. |
| S8-6 | c24af20 | a critic with a new context | accepted (part) | The space of an agent question is `[question] toggle`. No test covers that space, before or after, and the help of `toggle` still says only "the tips". `h j k l` stay: TEXT-16 names them, and the key names of the requirements are reworked on another branch; the critic accepts `skipped` for that part. |
| S8-7 | c5de3de | a critic with a new context | accepted | `ctrl-up` and `alt-down` around a draft keep `"draft"` with one message in the history, as at 846778d; `ctrl-up` on the second row moves to the first. The date selector is unchanged: it gets the key before the fallback. With the `/` or `@` suggestions open, a modified arrow moves the cursor of the input and not the choice (since 18b1578; at 846778d it moved the choice); not proven by a test, because the test repository gives one hit only. The help of `toggle` now names the question of the agent. |

## Checks run

- In a clone at 18b1578: eight scenario tests and one unit test of the critic; the same tests
  at 846778d (one more build in the same target). Results are in the findings. A ninth scenario,
  `alt-backspace` on the empty tree filter, does not close the filter at both revisions: no
  regression.
- `cargo nextest run` at 18b1578 without the critic tests: 1390 passed, 3 skipped.
- At c24af20, in a new clone: ten re-check tests of the critic (nine pass, the one of S8-7 fails
  and passes at 846778d); `cargo clippy --all-targets -- -D warnings`: clean; `cargo nextest run`:
  1393 passed, 3 skipped; `cargo test --doc`: ok.
- At c5de3de, in a new clone: three re-check tests of the critic for S8-7; clippy clean;
  `cargo nextest run`: 1394 passed, 3 skipped; `cargo test --doc`: ok.

## Follow-up

| Finding | Why it was skipped | Where it is tracked |
| ------- | ------------------ | ------------------- |
| S8-6 | `h j k l` of the date selector are named by TEXT-16; the requirements get action names on another branch. | branch `docs/requirements-name-actions` |
