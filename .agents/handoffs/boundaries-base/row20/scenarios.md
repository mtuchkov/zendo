# Manual pass, condensed: 10 scenarios, 56 user steps

Rig: `S=/data0/tmp-s4/manual-pass`, built by [setup.sh](setup.sh) from the tip of
`origin/boundaries/base`, with the release binaries in `S/zendo/target/release/`. The commands,
the keys of the mock agent and the names of the tests below hold at `3256c18cf` (`git grep 'fn
<name>'` finds each test once). [START.md](START.md) says how a session drives the pass.

Driver tools, all in `S/`:

- `gate.sh close|open|slow|unslow|status`: `close` and `open` hold or let go the edits, titles,
  recaps and reviews of the mock; `slow` ends the turns that say "slow"; `unslow` makes them work
  again. Each call prints both gates.
- `snap.sh <name>`: copies the text files and the config into `snaps/<name>/` and prints the diff
  against the snapshot before it. It changes no file of the pass.
- `check/<id>.sh`: one `PASS …` or `FAIL … (expected …, got …)` line per assertion, then
  `ALL PASS` or `N FAIL`. Each check also takes a snapshot `<id>-after` (or `<id>-mid`).
  A check counts from the snapshot `<id>-before` of its DRIVER-BEFORE, so a failed earlier
  scenario does not make it fail. A `NOTE no snapshot …` line means the driver skipped that step.
- `board.sh`: the board task of flow 6. `big-append.sh`: the change from outside of flow C.

Keys for every scenario: `tab` moves to the next pane (note, chat input, …). `alt-/` opens find
from any pane; in the note `/` works too, but in the chat input it starts a slash command. While
the user types `x`s, "hold `x`" can also mean "type `x` fast, again and again".

Differences between the first guide of the flows and the code at the tip:

- `quit_while_a_command_runs` is no test: it is the helper of
  `the_quit_does_not_wait_for_a_slow_command`, which checks a slow `claude` login check, not
  flow 7. Flow 7 step 3 is `quit_again_stops_background_processes`, and step 4 (a quit within 5 s
  of the question about the terminal) is `a_quit_within_five_seconds_of_the_question_stops_the_sessions`.
- Flow 4.4 names `a_link_under_the_pointer_wins_over_the_server` and
  `a_definition_from_write_mode_saves_the_typed_text`, but its steps click no link in code and type
  nothing in `main.rs`. s6 adds both: a typed comment with a path, then a ctrl-click on `greet`
  from write mode, then a ctrl-click on the path.
- The mock gates also hold the title of a conversation ("Name this conversation") and the recap and
  review answers. Keep the edit gate open everywhere but where a step closes it.
- `first`, `look at …`, `rewrite` and `add a requirement` are no special commands of the mock: each
  one gets the default answer, an edit that puts the mock line after the last `- ` item of the note
  in the prompt. So `first` (s8) and `look at` (s6) also add a mock line to plan.md. The checks
  expect that.
- The fork test sends `/fork go`. The guide uses `alt-f` (chat key `fork`), which the keymap has.
  If `alt-f` does nothing, type `/fork go` and press `enter`.

---

## s1-start: first start, old config and state, worktrees

Covers A1, A2, B1, B2: `an_old_state_file_reads_and_a_broken_one_gives_the_first_start`,
`an_older_profile_moves_into_its_file`, `choosing_a_session_shows_its_version_of_the_document`,
`the_worktree_views_follow_the_agent_session`.

DRIVER-BEFORE: `S/gate.sh open; S/gate.sh unslow; S/snap.sh s1-before`

USER STEPS:
1. Open a new terminal, 160x40 or larger, outside any zendo. Run `/data0/tmp-s4/manual-pass/run.sh`.
2. To "do you trust the files in …? [y/N]" type `y` and press `enter`. If a tip menu shows, press `esc`.
3. Press `F7`, then `/`, type `a.md`, press `enter`.
4. Press `F8`, then `F9`, then `F6`, and read the text after each key.
5. Press `F7`, then `e` (the file tree), then `v` until the tree title says worktree.
6. Press `F8`.

WHAT YOU SHOULD SEE:
- After step 2: the `F8` session (session 2) is active, with no music and no error.
- Steps 3 and 4 show "body one", "body two", "body main", "body main".
- After step 6 the worktree view shows the files of `.worktrees/2`.

DRIVER-AFTER: `S/check/s1-start.sh`

## s2-say-merge: the say arrow, an agent edit merges with unsaved text, the undo asks

Covers flow 1.1 and flow 2.1: `say_marks_the_place_until_the_answer_ends`,
`an_agent_edit_merges_with_unsaved_text_and_its_undo_asks`.

DRIVER-BEFORE: `S/gate.sh close; S/gate.sh unslow; S/snap.sh s2-say-merge-before`

USER STEPS:
1. Press `esc` to close the tree. Press `F6`, then `/`, type `plan`, press `enter`.
2. Move to the line "- writes tabs" with `j`/`k`. Press `alt-s`, type `add a requirement`, press `enter`.
3. Press `tab` to go back to the note. Press `i`, then `down` until the last line, then `end`. Hold `x` down and keep it down. (wait for the driver)
   DRIVER: `S/gate.sh open`
4. When the mock line shows under "- writes tabs", keep `x` down for one more second, then let go and wait 2 s. (wait for the driver)
   DRIVER: `S/check/s2-say-merge-mid.sh` (plan.md holds both)
5. Press `ctrl-z`. Press it again until zendo asks to undo the change from outside, then press `y`.
6. Press `esc`.

WHAT YOU SHOULD SEE:
- Step 2: an arrow left of "- writes tabs", and the chip `write here :4` in the chat input.
- Step 4: one line "Edit plan.md" in the chat. The mock line comes in while the `x`s go on, and no
  question about two versions shows. The arrow goes when the answer ends.
- Step 5: only the second undo asks. After `y` the mock line is gone.

DRIVER-AFTER: `S/check/s2-say-merge.sh` (plan.md is as before; the check also needs the middle snapshot)

## s3-select-queue: say with a selection, and say behind a slow turn

Covers flow 1.2 and flow 1.3: `say_with_a_selection_sends_the_text_around_and_takes_the_edit`,
`say_keeps_the_mark_while_an_earlier_turn_ends`.

DRIVER-BEFORE: `S/gate.sh open; S/gate.sh unslow; S/snap.sh s3-select-queue-before`

USER STEPS:
1. In plan.md (read mode) go to "- reads tabs". Press `v`, `j`, `alt-s`, type `rewrite`, press `enter`. Wait until the answer ends.
2. In the chat input type `slow` and press `enter`.
3. Press `tab` to the note, go to the line "# Plan", press `alt-s`, type `add a requirement`, press `enter`. (wait for the driver)
   DRIVER: `S/gate.sh slow`
4. Watch the arrow until both answers end. (wait for the driver)
   DRIVER: `S/gate.sh unslow`

WHAT YOU SHOULD SEE:
- Step 1: the chip names the selected lines, and the edit lands, so one more mock line shows.
- Step 3: the second question waits behind the slow one ("I start with the parser…").
- Step 4: the slow answer ends with "Done.", but the arrow on "# Plan" stays until the second
  answer has ended.

DRIVER-AFTER: `S/check/s3-select-queue.sh`

## s4-delete-rename: the agent deletes, then renames, the open note

Covers flow 2.3 and flow 2.4: `an_agent_delete_keeps_the_unsaved_text`,
`an_agent_rename_keeps_one_document`.

DRIVER-BEFORE: `S/gate.sh close; S/snap.sh s4-delete-rename-before`

USER STEPS:
1. Press `alt-/`, type `gone`, press `enter`.
2. Press `tab` until the cursor is in the chat input. Type `delete the note` and press `enter`.
3. Press `tab` to the note, press `i`, hold `x` down. (wait for the driver)
   DRIVER: `S/gate.sh open`
4. Let go of `x` and press `esc`. (wait for the driver)
   DRIVER: `S/check/s4-delete-rename-mid.sh; S/gate.sh close`
5. Press `tab` to the chat input, type `rename the note`, press `enter`. Press `tab` to the note, press `i`, hold `x` down. (wait for the driver)
   DRIVER: `S/gate.sh open`
6. Let go of `x` and press `esc`.

WHAT YOU SHOULD SEE:
- Step 3: "rm …gone.md" in the chat. The note stays in write mode with its text.
- Step 5: the tab now says `gone-renamed.md`, and write mode stays.
- Only one document, under the new name.

DRIVER-AFTER: `S/check/s4-delete-rename.sh`

## s5-review-title: review, review in write mode, recap, title while you write

Covers flow 3.1 to 3.4: `ctrl_r_twice_marks_the_confusing_lines`,
`a_review_in_write_mode_saves_the_typed_text_first`, `recaps_on_request_and_when_idle` (the
request part), `the_title_of_the_agent_comes_while_the_user_writes_again`.

DRIVER-BEFORE: `S/gate.sh open; S/snap.sh s5-review-title-before`

USER STEPS:
1. Press `alt-/`, type `plan`, press `enter`. Press `ctrl-r` twice.
2. Press `]` (another note opens), then `[` (back to plan.md).
3. Press `i`, type ` more`, press `ctrl-r` twice.
4. Press `esc`, then `r`. Press `R` to hide the recap, and `R` again to show it. (wait for the driver)
   DRIVER: `S/gate.sh close`
5. Press `alt-/`, type `design`, press `enter`. Press `i`, type ` A line.`, press `esc`. Press `i` again, type ` later`. (wait for the driver)
   DRIVER: `S/gate.sh open`
6. Watch the top of design.md for a moment, then press `esc`.

WHAT YOU SHOULD SEE:
- Step 1: a summary at the top ("REVIEW 1 confusing line", "The mock agent read the file."), and
  "The parser ships soon." marked. After step 2 the marks are gone.
- Step 4: a recap "Decides: Plan.", which `R` hides and shows.
- Step 6: "# Mock title of … lines" and front matter (`status: draft`) come in at the top while
  you write, and ` later` stays.

DRIVER-AFTER: `S/check/s5-review-title.sh`

## s6-links: follow links and names

Covers flow 4.1 to 4.4: `enter_opens_the_link_under_the_cursor`,
`ctrl_enter_writes_the_document_before_the_search`,
`a_link_of_the_agent_opens_from_write_mode_and_keeps_the_text`,
`a_definition_from_write_mode_saves_the_typed_text`, `a_link_under_the_pointer_wins_over_the_server`.

DRIVER-BEFORE: `S/gate.sh open; S/snap.sh s6-links-before`

USER STEPS:
1. Press `alt-/`, type `plan`, press `enter`. Go to the word "design" in the last line, press `enter`. Then press `alt-left`.
2. Press `i`, type ` mine` (it lands in the link text), press `ctrl-enter`.
3. Press `alt-left` (back to plan.md). Press `tab` to the chat input, type `look at src/main.rs:5`, press `enter`. Press `tab` to the note, press `i`, type ` two`.
4. In the answer in the chat, hold `ctrl` and click `src/main.rs:5`.
5. Wait until `rust-analyzer` leaves the right end of the tab row. Press `i`, `end`, type ` // see docs/notes/plan.md:3`. Hold `ctrl` and click `greet` on line 2, then press `alt-left`.
6. Hold `ctrl` and click `docs/notes/plan.md:3` at the end of line 5.

WHAT YOU SHOULD SEE:
- Step 1: design.md opens in a tab, and `alt-left` goes back to the link. Step 2: design.md opens
  again.
- Step 4: main.rs opens at line 5 in a tab.
- Step 5: the cursor goes to `fn greet` and write mode ends; `alt-left` goes back to line 2.
  Step 6: plan.md opens at line 3. With no rust-analyzer, step 5 shows one flash and nothing else
  breaks: tell the driver.

DRIVER-AFTER: `S/check/s6-links.sh`

## s7-questions: questions of the agent while you type

Covers flow 5.1 to 5.3: `a_question_of_the_agent_leaves_the_keys_where_the_user_types`,
`a_question_away_rings_and_blinks`, `a_question_whose_turn_ended_takes_no_answer`.

DRIVER-BEFORE: `S/gate.sh open; S/gate.sh unslow; S/snap.sh s7-questions-before`

USER STEPS:
1. Press `alt-/`, type `plan`, press `enter`. Press `tab` to the chat input, type `ask me`, press `enter`. Press `tab` to the note, press `i`, type ` One`.
2. Press `alt-?`, then `esc`.
3. Press `tab` to the question, then `enter`.
4. Press `esc`, `F9`, then `tab` until the cursor is in the chat input. Type `slow`, press `enter`, type `ask me`, press `enter`. Press `F6`, `tab` to the note if needed, press `i`, type some `x`s. (wait for the driver)
   DRIVER: `S/gate.sh slow`
5. Keep typing `x` until the `F9` button changes. Press `esc`, then `F9`, then `enter` on the question. (wait for the driver)
   DRIVER: `S/gate.sh unslow`
6. Press `F6`, `tab` to the chat input, type `ask me`, press `enter`. When the question shows, press `esc` in the chat.

WHAT YOU SHOULD SEE:
- Step 1: "Shall I go on?" with Yes and No, and the status says it waits for your answer. The
  letters still go into the note. Step 2 closes only the help. After step 3:
  `You answered: {"question_0":"yes"}`.
- Step 5: the `F9` button blinks or shows `!`, and a bell may ring. The letters stay in the note.
- Step 6: the question closes with the turn ("→ no answer").

DRIVER-AFTER: `S/check/s7-questions.sh`

## s8-board-fork: a board task edits your note, and a fork asks for an edit outside

Covers flow 6.1, flow 2.2 and flow 6.2: `a_task_of_the_board_edits_a_note_with_unsaved_text`,
`an_edit_of_another_session_merges_with_unsaved_text` (here the task of the board makes session 3
edit the note that session 0 has unsaved), `a_fork_asks_for_an_edit_outside_its_worktree`.

DRIVER-BEFORE: `S/gate.sh open; S/snap.sh s8-board-fork-before`

USER STEPS:
1. In plan.md (session 0) press `tab` to the note if needed, then `i`, `down` until the last line, `end`. Hold `x` down. (wait for the driver)
   DRIVER: `S/board.sh`
2. When the mock line comes in, let go and press `esc`. Press `F9` and look at its chat, then press `F6`.
3. Press `tab` to the chat input, type `first`, press `enter`. When the answer ends, press `alt-f`.
4. Press `alt-w` until no note tab is left. In the chat input of the fork type `edit`, `ctrl-j`, `Note file: /data0/tmp-s4/manual-pass/repo/a.md`, `ctrl-j`, `Question: add a line`, then press `enter`.
5. Choose `Reject` (arrow keys, then `enter`). (wait for the driver)
   DRIVER: `S/check/s8-board-fork-mid.sh` (a.md has not changed)
6. Press `up` to get the message back, then `enter`. This time choose `Allow`.

WHAT YOU SHOULD SEE:
- Step 2: the mock line came in while the `x`s stayed. `F9` shows the task from the board.
- Step 3: a fork tab opens in the chat.
- Step 4: a question "The fork asks for an edit outside its worktree: Edit a.md". If the fork edits
  with no question, tell the driver which file it named.

DRIVER-AFTER: `S/check/s8-board-fork.sh`

## s9-big: a 50 MB file

Covers flow C: `a_large_document_shows_loading_rows_then_its_text`,
`a_page_down_reads_the_place_and_shows_loading_then_text`,
`a_large_document_saves_its_edits_from_the_file`,
`a_large_document_scans_again_when_the_watch_sees_a_change`.

DRIVER-BEFORE: `S/snap.sh s9-big-before`

USER STEPS:
1. Press `F6`, `alt-/`, type `big`, press `enter`.
2. Press `G`, then `pageup` a few times.
3. Press `g g`, `i`, type `EDIT `, press `esc`. (wait for the driver)
   DRIVER: `S/check/s9-big-mid.sh; S/big-append.sh`
4. Press `G`.

WHAT YOU SHOULD SEE:
- Step 1: "loading" rows, then the text, with no line numbers.
- Step 2: "Line 900000 …", then loading rows and text. No key waits.
- Step 4: the new last line "Line added outside."

DRIVER-AFTER: `S/check/s9-big.sh`

## s10-quit: quit with unsaved text, a busy agent and a terminal (last)

Covers flow 7 and the exit line of A2:
`the_quit_with_unsaved_text_a_process_and_a_turn_keeps_every_text`,
`quit_asks_about_background_processes`, `quit_again_stops_background_processes`,
`a_quit_within_five_seconds_of_the_question_stops_the_sessions`.

DRIVER-BEFORE: `S/gate.sh open; S/gate.sh unslow; S/snap.sh s10-quit-before`

USER STEPS:
1. Press `alt-/`, type `plan`, press `enter`. Press `tab` to the chat input; if the chat still shows the fork tab, press `alt-h` to get to the main thread. Type `background 600`, press `enter`.
2. Press `F5`, type `sleep 700`, press `enter`, then press `alt-q`.
3. Press `tab` to the chat input, type `slow`, press `enter`. Press `tab` to the note, press `i`, type ` last words`.
4. Press `ctrl-q`. (wait for the driver)
   DRIVER: `S/check/s10-quit-mid.sh` (plan.md holds ` last words`)
5. Press `ctrl-q` again.
6. Within 5 s press `ctrl-q` once more.

WHAT YOU SHOULD SEE:
- Step 4: zendo stays and asks about the background process ("1 background process runs: quit
  again or enter stops it, esc leaves it running").
- Step 5: the process stops, and zendo asks about the command that runs in the terminal.
- Step 6: zendo quits. Tell the driver what it said about the slow turn; no requirement covers that
  yet. The terminal shows "zendo: moved the profile(s) work into …", printed at the start and
  visible after the exit.

DRIVER-AFTER: `S/check/s10-quit.sh` (no `sleep 600`, no `sleep 700`, no zendo process of the pass)

## Not walked

D, macOS: not walked (out of scope of this pass). On a Mac the steps would be setup in a
temporary folder, then s1, s2 and s10.

## End

Only after the user confirms the last step: `ps -eo pid,args | grep /data0/tmp-s4/manual-pass`,
stop each listed process by its pid, then `rm -r /data0/tmp-s4/manual-pass`.
