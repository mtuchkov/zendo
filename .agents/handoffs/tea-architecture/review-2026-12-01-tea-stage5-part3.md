---
status: "completed"
date: "2026-12-01"
scope: "branch tea-architecture, stage 5 part 3 (slice S9): the commits of 03f436a..54bf24d (8316dea music, 13196ca tips, 10e2a4b theme picker, f70ce2e version, 02395a9 attention, c4524f5 background processes, 6b5f4a2 status line, 608e99e help, 54bf24d handoff)"
reviewer: "a critic with a new context that did not write the code"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: stage 5 part 3 of the move to The Elm Architecture

The review covers the eight leaf components of S9: each has a model, `Msg`, `Out` and `update`
in `src/core/<name>.rs` and a test of the component alone, and the app gives it messages through
`<name>_msg`. The review compared the behaviour at 03f436a and at 54bf24d with the same
experiment tests in a copy of the repository. The music, the tips, the version, the attention,
the background processes, the status line and the help keep their behaviour: the music question
still opens only when the output plays (the state of the output changes only with `Start` and
`Output`, so `settle` loses nothing), the tips still wait for it, the quit question of the
background processes and the scan give the same out-messages in the same order, and the status
line ends at the same time. The theme picker does not keep its behaviour: the sites that left
`Mode::Theme` with `set_mode(Mode::Read)` no longer close it, a file that opens now takes the
preview back, and the sites that test `Mode::Read` now hold behind the picker. Some parent code
still changes the model of a child without a message (COMP-11).

## Scope

Reviewed: the diff of `03f436a..54bf24d` in `src/core`, `src/runtime/driver_steps.rs`,
`src/tui`, and the tests of the range; the claims of the S9 entries of
`.agents/handoffs/tea-architecture/progress.md`.

Not reviewed: the cursor shape of the terminal (`src/tui/modes.rs:42`) in a real terminal, and
the find seed behind the picker with a selection; both are named in S9-3 from the code only.

## Findings

| ID   | Severity | Location | Finding | Requirement | Outcome |
| ---- | -------- | -------- | ------- | ----------- | ------- |
| S9-1 | medium | `src/core/app/chat.rs:20`, `src/core/app/terminal.rs:57`, `src/core/app/find.rs:183` | The sites that left the theme picker with `set_mode(Mode::Read)` no longer close it: `alt-f7` (KEYMAP-3) over the picker keeps the picker and the THEME badge, and the chat of the session, which the model now shows and has the focus, is not on the screen; at 03f436a the picker closed and the chat showed with the CHAT badge. The same holds for `open_terminal` (`alt-f5`) and the `?` question of the find panel. | - (no change that a requirement allows) | fixed |
| S9-2 | low | `src/core/app/files.rs:283` | A file that opens over the picker now sends `Cancel`, so the theme of the preview goes back to the theme before; at 03f436a the preview stayed on the screen (not saved). The journal says "cancels the picker, as before", which is not true. | - | fixed |
| S9-3 | low | `src/core/ui/read.rs:117`, `src/core/app/mouse.rs:137`, `src/core/app/selection.rs:25`, `src/core/app/selection.rs:122`, `src/tui/modes.rs:42` | With the picker open the editor is in `Mode::Read` now (it was `Mode::Theme`), so each check `mode == Read` holds behind the picker: the cursor line of the note is drawn as active, a click in the note moves the read cursor, and by the code the alt-drag context, the find seed and the caret shape take the read case. | - | fixed |
| S9-4 | low | `src/core/app/attention.rs:23`, `src/core/app/attention.rs:70`, `src/core/app/board_deliver.rs:70` | The parent changes a child model with methods, not with a message to its `update`: `self.music.chime()` and `self.music.focus(focused)` (the music `Msg` has no `Chime` and no `Focus`), and `self.attention.start(r, now)` starts a blink outside `Attention::update`. | COMP-11 | fixed |
| S9-5 | low | `src/core/app/chat.rs:20` | Found in the review of the fix abafff8: `open_panel` sends `Close` also while the float is open, so an alt-drag in the float over the picker (PANES-44) closes the picker behind the float; at 03f436a `set_mode(Mode::Read)` did not run with the float open (`mode()` was `Write`), and at 54bf24d the picker stayed open too. | - (no change that a requirement allows) | fixed |

### S9-1: a global key over the theme picker leaves the picker open

Proof: the experiment `x2` (picker open with `t`, then `alt-f7`, then a draw of 160x40). At
03f436a the status bar shows `CHAT … agent session 2 · f7` and the chat pane; at 54bf24d it shows
`THEME … agent session 2 · f7`, the theme list, and no chat. `attention::sees` is false for the
session that the user switched to, so its end rings and blinks.

Suggested fix: give the picker a message that closes it as `set_mode(Mode::Read)` did (for example
`Msg::Close`, which keeps the theme that shows and saves nothing), send it from `open_panel` and
`open_terminal` where they set read mode, and add a test with `alt-f7` over the picker.

### S9-2: a file that opens takes the preview back

Proof: the experiment `x3` (picker, `j` to the preview Daylight, `alt-/`, `bravo`, `enter`).
`App::theme().name` after the file opens is `Daylight` at 03f436a and `Ink` at 54bf24d.

Suggested fix: send the `Close` message of S9-1 in `open_file` to keep the old behaviour, or, if
the return to the theme before is wanted, record it as a change of behaviour in the journal and
add a test for it.

### S9-3: the note behind the picker acts as if it had the keys

Proof: the experiment `x5` (picker, a click on the word `theta` of the note): the read cursor
stays at (0, 0) at 03f436a and moves to (7, 2) at 54bf24d. The experiment `x6` (the cells of the
note area with a background other than the screen or a modifier): at 03f436a only the bold title
`A`; at 54bf24d the 76 cells of the cursor line have the background `Rgb(53, 53, 54)`. The find
seed (`selection.rs:25`), the alt-drag context (`selection.rs:122`) and the caret shape
(`tui/modes.rs:42`) are not proven by a run: the experiment `x4` had no selection, and the caret
needs a real terminal.

Suggested fix: one function for "the note pane has the keys in read mode" (`Mode::Read` and not
`picker.open`), used at these five sites, and a test that a click in the note behind the picker
moves no cursor.

### S9-4: the parent changes the music and the attention without a message

Proof: the code at the locations; the behaviour is right, the defect is the path of the change
that COMP-11 forbids. `on_focus` sends `Focus` to the attention but calls `music.focus` on the
music; `attention_msg` calls `music.chime()`, which changes `chimes` and `asks` of the music.

Suggested fix: add `Msg::Focus(bool)` and `Msg::Chime` to the music (the chime answers whether the
music sounded, as an `Out` or a return of `music_msg`), and let the board send
`attention::Msg::Ended { seen: false, .. }` or a new `Msg::Blink(slot, at)` in place of
`attention.start`.

### S9-5: the chat from the float closes the picker behind it

Proof: the experiment `x10` (picker, `alt-n`, `hello world here`, a drag over `hello` released
with `alt`): a chip comes to the chat at both revisions; the picker is still open at 54bf24d and
closed at abafff8. At 03f436a the same path left `Mode::Theme` because `writer.mode()` was `Write`
with the float open (from the code).

Suggested fix: send `Close` in `open_panel` and `open_terminal` only when the old code set read
mode, that is when no float is open, and add the case to `the_chat_closes_the_theme_picker`.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| S9-1 | abafff8 | a critic with a new context that did not write the fix | accepted | `x2` at abafff8: `alt-f7` over the picker gives the CHAT badge and closes the picker; `open_terminal` and the `?` query send `Close` too. The new test `the_chat_closes_the_theme_picker` passes. The fix brings S9-5. |
| S9-2 | abafff8 | a critic with a new context that did not write the fix | accepted | `x3` at abafff8: the preview Daylight stays after a file opens from the find panel, and the picker is closed. `Close` from `open_file` with no picker open changes nothing (`open = false` only). |
| S9-3 | abafff8 | a critic with a new context that did not write the fix | accepted | `x5`: the click moves no cursor; `x6`: no highlighted cell in the note behind the picker. With `reads` put back to `mode == Read` in mouse.rs, `the_note_behind_the_theme_picker_takes_no_click` fails, so the test hits the note. The find seed is empty while the picker is open, as with `Mode::Theme`. |
| S9-4 | abafff8 | a critic with a new context that did not write the fix | accepted | `x9`: a call without an output rings once (`bells` 1); with the test output that sounds it chimes (`chimes` 0 to 1) and `bells` stays 1; `Toggle` gives no `Ring`. `Out::Ring` comes only from `Msg::Call`. |
| S9-5 | 607c256 | a critic with a new context that did not write the fix | accepted | `x10` at 607c256: an alt-drag in the float over the picker adds the chip and the picker stays open behind the float; after `esc` closes the float the THEME badge is back, as at 54bf24d. `open_terminal` has the same guard; the `?` query of find closes the picker as `set_mode(Mode::Read)` did at 03f436a. The extended `the_chat_closes_the_theme_picker` passes. |

## Checks run

- `cargo nextest run` at 54bf24d in the copy: 1404 passed, 3 skipped.
- The experiment file `tests/critic_s9.rs` (`x1` to `x7`) at 03f436a and at 54bf24d, with the
  output of each revision compared by `diff`. `x1` (the float over the picker), `x4` (find over
  the picker without a selection) and `x7` (the help in the float over the picker) show no
  difference besides the clock and the version.
- At abafff8: `cargo nextest run` 1408 passed, 3 skipped; `cargo clippy --all-targets -- -D
  warnings` clean; `cargo test --doc` ok; the experiments `x2`, `x3`, `x5`, `x6`, `x9` and `x10`
  as above (`x10` also at 54bf24d).
- At 607c256: `cargo nextest run` 1408 passed, 3 skipped; clippy clean; `x10` as in the fix review.
- The version of `Cargo.toml` goes up in each commit of the range (0.137.4 to 0.137.12).
