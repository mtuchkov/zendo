# Manual pass: 10 scenarios

Rig: `S=/data0/tmp-s4/manual-pass`, built by [setup.sh](setup.sh) from the tip of
`origin/boundaries/base`. [START.md](START.md) says how a session drives the pass.

How to read a scenario:

- **Goal** says, in the words of a user, what zendo must do and why it matters. Judge the scenario
  by the goal: if the screen does what the goal says, the scenario passes, also when a text
  differs.
- Each row of the table is one action and what you see right after it. A row **Driver** is a
  command of the session: stop there, tell the session where you are, and go on when it says so.
- **Tests** names the automated tests of the same behavior, for the record.

Driver tools, all in `S/`: `gate.sh close|open` holds or lets go the edits, titles, recaps and
reviews of the mock agent; `gate.sh slow|unslow` ends or holds the turns that say "slow";
`snap.sh <name>` takes a snapshot of the files; `check/<id>.sh` prints `PASS`/`FAIL` lines and
counts from the snapshot of its **Before** line; `board.sh` sends the board task of s8;
`big-append.sh` changes the big file from outside (s9).

Where the keys go:

- The first word of the bottom line names the place of the cursor: `READ` or `WRITE` (the note,
  in read or write mode), `CHAT` (the chat input), `TRANSCRIPT` (the chat history), `FILES` (the
  file tree), `FIND`, `SHELL`. In read mode a letter is a command; in `CHAT` and `WRITE` it types.
- `tab` moves to the next pane, in the order `CHAT`, `TRANSCRIPT`, `READ`. In write mode `tab`
  indents: press `esc` first. `F6` to `F9` choose a session and put the cursor into its chat input.
- `alt-/` opens find from any pane (`/` works only where no text is typed). Find opens in the mode
  Docs: `a.md`, `design.md` and `big.md` show there; `plan.md` and `gone.md` are notes, so press
  `shift-tab` once (mode Notes) before you type their name.
- "Hold `x`" can also mean "type `x` fast, again and again". A line wider than the text column
  breaks in two as you type, also in the file; the rows say where to type so that a check does
  not miss a text.

The mock agent: it answers every other message with an edit that adds a mock line ("• WHEN the
mock agent proposes a change, …") after the last `- ` item of the note. It edits only a document
that goes with the question: under the chat input stands "[ ] open document", and each time you
open a document it is off again. To turn it on, put the cursor into the chat input, press `down`
(the cursor goes onto the box), `space` ("[x] open document"), `esc` (back to the input). In the
fork of s8, `alt-f` forks; if it does nothing, type `/fork go` and press `enter`.

---

## s1. First start after an upgrade

**Goal:** you upgrade zendo and keep your old config and state. zendo starts with no error, opens
the session you used last, and each session shows the files of its own branch: session 1 and 2
work in worktrees where `a.md` says "body one" and "body two", `main` says "body main".

**Before:** `S/gate.sh open; S/gate.sh unslow; S/snap.sh s1-before`

| # | Do | You see |
|---|----|---------|
| 1 | In a new terminal of 160x40 or larger, outside zendo, run `/data0/tmp-s4/manual-pass/run.sh`. | "zendo: moved the profile(s) work into …/home/.zendo/profiles", then "zendo: do you trust the files in …/repo?" and "Trust this folder and the folders in it? [y/N]". |
| 2 | Type `y`, press `enter`. A box "tips" shows: press `enter` to close it (`esc` does not close it, and no other key works while it shows). | The top line starts with "s2 · docs/notes/plan.md" (session 2, the one used last) and the note says "worktree 2" at the right. No music, no error. |
| 3 | Press `F7` (session 1; the cursor goes to the chat input). Press `alt-/` (find), type `a.md`, press `enter`. | The top line says "s1 · a.md"; the note says "body one" and "worktree 1". |
| 4 | Press `F8`. Each session keeps its own last document, so session 2 still shows `plan.md`: press `alt-/`, type `a.md`, press `enter`. | "s2 · a.md", "body two". |
| 5 | Press `F9`, `alt-/`, type `a.md`, `enter`. Then press `F6`, `alt-/`, type `a.md`, `enter`. | "main · a.md" and "body main" both times: these sessions have no worktree. |
| 6 | Press `F7`, then `alt-b` (file tree; `e` would type into the chat input). Press `v` until the title of the tree says "worktree · v" (not "worktree Δ"). | "s1 · a.md" at the top; the tree lists `docs/`, `src/`, `Cargo.toml` and `a.md` with a dot `•` (changed in the worktree): the files of `.worktrees/1`. |
| 7 | Press `F8`. | The tree stays in the view "worktree · v" and follows the session: "s2 · a.md" at the top, "body two" in the note. |

**After:** `S/check/s1-start.sh` (also checks that the old profile moved into its own file)

Tests: `an_old_state_file_reads_and_a_broken_one_gives_the_first_start`,
`an_older_profile_moves_into_its_file`, `choosing_a_session_shows_its_version_of_the_document`,
`the_worktree_views_follow_the_agent_session`.

## s2. The agent edits the note while you type

**Goal:** you point the agent at a line and keep writing. Its edit lands in your note while you
type: your unsaved letters stay, and zendo asks no "which version" question. Undo takes back your
own typing first and asks before it takes back the change of the agent.

**Before:** `S/gate.sh close; S/gate.sh unslow; S/snap.sh s2-say-merge-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `alt-b` (closes the tree). Press `F6`, `alt-/`, `shift-tab` (mode Notes), type `plan`, press `enter`. Then press `tab` until the bottom line starts with `CHAT`, press `down` (the cursor goes onto "[ ] open document" under the chat input), `space`, `esc`. | "main · docs/notes/plan.md" at the top; "[x] open document" under the chat input. The mock agent edits only a document that goes with the question; the box turns off again each time you open a document. |
| 2 | Press `tab` until the bottom line starts with `READ`. Press `j`/`k` until the cursor is on "• writes tabs". Press `alt-s`, type `add a requirement`, press `enter`. | An arrow `→` left of "• writes tabs"; the chip `write here :4` in the chat input, then in the chat with your text. |
| 3 | Press `tab` until the bottom line starts with `READ`. Press `i` (the bottom line says `WRITE`), `down` to the last line, `end`. Hold `x`. | `x`s fill the last line. Nothing from the agent yet (the driver holds it); the chat shows "thinking". |
| | **Driver:** `S/gate.sh open` | |
| 4 | Keep holding `x`. | The chat shows "I propose one line for the note:" and "Done. The line is in the note now."; the mock line "• WHEN the mock agent proposes a change, zendo shall show it as a diff before it writes the file." shows under "• writes tabs" while your `x`s go on. No question. The arrow goes when the answer ends. |
| 5 | Hold `x` one more second, let go, wait 2 s. | Both your `x`s and the mock line are in the note. |
| | **Driver:** `S/check/s2-say-merge-mid.sh` | |
| 6 | Press `ctrl-z`, again and again, until a box "external change" shows: "The next undo takes back a change of the file from outside zendo: the agent, git or another editor." | The presses before the box ask nothing: they take back the `x`s typed after the mock line came. |
| 7 | Press `y`. Then press `ctrl-z` until the last line has no `x` left, then `esc`. | `y` takes the mock line away; the next `ctrl-z` takes back the `x`s typed before it. The note is as at the start of the scenario. |

**After:** `S/check/s2-say-merge.sh`

Tests: `say_marks_the_place_until_the_answer_ends`,
`an_agent_edit_merges_with_unsaved_text_and_its_undo_asks`.

## s3. Ask about a selection, and ask while the agent is busy

**Goal:** a selection goes to the agent with your question, and its edit lands. A question asked
while a slow answer runs waits its turn, and its arrow stays until its own answer ends, not when
the first one ends.

**Before:** `S/gate.sh open; S/gate.sh unslow; S/snap.sh s3-select-queue-before`

| # | Do | You see |
|---|----|---------|
| 1 | In `plan.md` (the bottom line says `READ`) press `j`/`k` until the cursor is on "• reads tabs". Press `v`, `j`, `alt-s`, type `rewrite`, press `enter`. Wait for the answer. | The chip `rewrite this :3` in the chat input; the answer ends with "Done. The line is in the note now." and one more mock line lands. |
| 2 | The cursor is still in the chat input: type `slow`, press `enter`. | A slow answer starts: "I start with the parser of the project." and "reading Read src/…". |
| 3 | Press `tab` until the bottom line starts with `READ`. Press `g` `g` (the cursor goes to the title "Plan"), `alt-s`, type `add a requirement`, press `enter`. | The second question waits behind the slow one: "queued › [write here :1] add a requirement" in the chat; an arrow `→` left of "Plan". |
| | **Driver:** `S/gate.sh slow` | |
| 4 | Watch the arrow. | The slow answer ends with "Done."; the queued question runs, and the arrow stays until its answer ends with "Done. The line is in the note now.". |

**After:** `S/check/s3-select-queue.sh`

Tests: `say_with_a_selection_sends_the_text_around_and_takes_the_edit`,
`say_keeps_the_mark_while_an_earlier_turn_ends`.

## s4. The agent deletes, then renames, the note you write in

**Goal:** the agent removes or renames the file under your hands. You lose no typed letter, you
stay in write mode, and after the rename there is one note under the new name, not two.

**Before:** `S/gate.sh close; S/snap.sh s4-delete-rename-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `alt-/`, `shift-tab` (mode Notes), type `gone`, press `enter`. | "main · docs/notes/gone.md" at the top; the bottom line says `READ`. |
| 2 | Press `tab` until the bottom line starts with `CHAT`. Under the chat input it says "[ ] open document": press `down`, `space`, `esc` to make it "[x] open document". Type `delete the note`, press `enter`. | The question shows in the chat, then "thinking": the agent waits (the driver holds it). |
| 3 | Press `tab` until the bottom line starts with `READ`. Press `i`, then `down` until the cursor is on the last line "The paragraph.", then `end`. Type `x` about 20 times (not more: a line wider than the text column breaks in two, and the check looks for "The paragraph." on one line). | `x`s after "The paragraph.". |
| | **Driver:** `S/gate.sh open` | |
| 4 | Type a few more `x`s, wait 2 s, press `esc`. | The chat shows "read · delete · … s" and "Done.". The note keeps its text and your `x`s; the tab still says `gone.md`. |
| | **Driver:** `S/check/s4-delete-rename-mid.sh; S/gate.sh close` | |
| 5 | Press `tab` until the bottom line starts with `CHAT` ("[x] open document" is still on). Type `rename the note`, `enter`. Press `tab` until the bottom line starts with `READ`, press `i` (the cursor is at the end of the last line), type `x` about 10 times. | `x`s fill the line. |
| | **Driver:** `S/gate.sh open` | |
| 6 | Type a few more `x`s, wait 2 s. Look, then press `esc`. | Before `esc`: the top line says "main · docs/notes/gone-renamed.md", the tab says `gone-renamed.md` and there is only one tab, the bottom line still says `WRITE`, your `x`s are there. |

**After:** `S/check/s4-delete-rename.sh`

Tests: `an_agent_delete_keeps_the_unsaved_text`, `an_agent_rename_keeps_one_document`.

## s5. Review, recap and a title that comes while you write

**Goal:** a review marks the lines a reader finds unclear, and the marks go when you leave the
note. A review from write mode saves your text first. A recap shows on request. The title that the
agent writes lands at the top while you type, and your words stay.

**Before:** `S/gate.sh open; S/snap.sh s5-review-title-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `alt-/`, `shift-tab` (mode Notes), type `plan`, `enter`. Press `ctrl-r` twice. | At the top "REVIEW · … · 1 confusing line", "The mock agent read the file." and "line 8: "soon" says no time."; the line "The parser ships soon. …" is marked. |
| 2 | Press `]`, then `[`. | Another note (such as `a.md`), then `plan.md` again with no review and no marks. |
| 3 | Press `G` (last line), `i`, `end`, type ` more`, press `ctrl-r` twice. | The review comes again while the bottom line still says `WRITE`; ` more` is saved. |
| 4 | Press `esc`, then `r`. Press `R`, then `R` again. | A box "RECAP · … · on request" with "• Decides: Plan." above the review; `R` hides it and shows it. |
| | **Driver:** `S/gate.sh close` | |
| 5 | Press `alt-/`, type `design`, `enter`. Press `i`, `end`, type ` A line.`, `esc`. Press `i`, `end`, type ` later`. | "main · docs/design.md" at the top; "The design has no title and no front matter yet. A line. later"; no title yet. |
| | **Driver:** `S/gate.sh open` | |
| 6 | Watch the top of the note, then press `esc`. | Within a few seconds the title "Mock title of 1 lines" (the number counts the lines of the file) and the front matter (`---`, `status: draft`, …) come in at the top; ` later` stays. |

**After:** `S/check/s5-review-title.sh`

Tests: `ctrl_r_twice_marks_the_confusing_lines`,
`a_review_in_write_mode_saves_the_typed_text_first`, `recaps_on_request_and_when_idle`,
`the_title_of_the_agent_comes_while_the_user_writes_again`.

## s6. Follow links and names

**Goal:** `enter` on a link opens it and `alt-left` comes back. A jump from write mode saves what
you typed first. A path in the chat opens the file at its line, and in code a typed path wins over
what the language server says.

**Before:** `S/gate.sh open; S/snap.sh s6-links-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `alt-/`, `shift-tab` (mode Notes), type `plan`, `enter`. Press `G` (the last line, "The parser ships soon. See the design. more"), then `h` until the cursor is on the word "design". Press `enter`. | `design.md` opens in a second tab: the tab row says "plan.md ×   design.md ×". |
| 2 | Press `alt-left`. | Back in `plan.md`, the cursor on the link. |
| 3 | Press `i`, type ` mine` (it lands in the link text), press `ctrl-enter`. | `design.md` opens again; ` mine` is saved. If `ctrl-enter` only breaks the line, your terminal does not send `ctrl-enter` (it needs the kitty keyboard protocol): press `ctrl-z`, `esc`, and tell the session. |
| 4 | Press `alt-left`. Press `tab` until the bottom line starts with `CHAT`; opening a document turned the box off, so press `down`, `space`, `esc` to make it "[x] open document". Type `look at src/main.rs:5`, `enter`, and wait for "Done. The line is in the note now.". Press `tab` until the bottom line starts with `READ`, press `i`, type ` two`. | The answer in the chat holds `src/main.rs:5` ("You asked: "look at src/main.rs:5"…"); one more mock line in the note; ` two` goes into the note. |
| 5 | In the chat answer, hold `ctrl` and click `src/main.rs:5`. | `main.rs` opens at line 5 in a third tab; ` two` is saved in `plan.md`. |
| 6 | If the right end of the tab row shows `rust-analyzer` with a percent, wait until it goes. Press `i`, `end`, type ` // see docs/notes/plan.md:3`. `ctrl`-click `greet` on line 2. | The cursor goes to `fn greet` on line 5; the bottom line says `READ` (write mode ended). With no rust-analyzer: one flash, nothing breaks; tell the session. |
| 7 | Press `alt-left`. | Back at line 2. |
| 8 | `ctrl`-click `docs/notes/plan.md:3` at the end of line 5. | `plan.md` shows with the cursor on line 3, "• reads tabs". |

**After:** `S/check/s6-links.sh`

Tests: `enter_opens_the_link_under_the_cursor`, `ctrl_enter_writes_the_document_before_the_search`,
`a_link_of_the_agent_opens_from_write_mode_and_keeps_the_text`,
`a_definition_from_write_mode_saves_the_typed_text`, `a_link_under_the_pointer_wins_over_the_server`.

## s7. The agent asks while you type

**Goal:** a question of the agent does not take your keys: your letters go on into the note. A
question in another session tells you with a blink or a bell. A question whose turn has ended
takes no answer.

**Before:** `S/gate.sh open; S/gate.sh unslow; S/snap.sh s7-questions-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `alt-/`, `shift-tab` (mode Notes), type `plan`, `enter`. Press `tab` until the bottom line starts with `CHAT`, type `ask me`, `enter`. Press `tab` until the bottom line starts with `READ`, press `G`, `i`, `end`, `enter` (a new line: the last line is long, and a line wider than the text column breaks in two), type ` One`. | "? Shall I go on?" with "● Yes" and "○ No" in the chat, and "waits for your an…" under it. ` One` goes into the note; the bottom line says `WRITE`. |
| 2 | Press `alt-?`, then `esc`. | Help opens; `esc` closes only the help: the bottom line still says `WRITE`, and the question stays. |
| 3 | Press `esc` (the note goes to read mode; `tab` in write mode would indent). Press `tab` until the bottom line starts with `CHAT`, press `enter`. | `You answered: {"question_0":"yes"}`. |
| 4 | Press `esc`, then `F9` (the cursor goes to the chat input of session 3). Type `slow`, `enter`, type `ask me`, `enter`. Press `F6`, `tab` until the bottom line starts with `READ`, press `i`, `end`, type some `x`s. | "queued › ask me" in session 3. Your `x`s go into the note in session 0, after " One". |
| | **Driver:** `S/gate.sh slow` | |
| 5 | Keep typing `x`. | The `F9` button blinks (its color pulses) or shows `!`; a bell may ring. Your `x`s stay. |
| 6 | Press `esc`, `F9`, `enter`. | The question "Shall I go on?" of session 3 takes the answer: `You answered: {"question_0":"yes"}`. |
| | **Driver:** `S/gate.sh unslow` | |
| 7 | Press `F6` (the cursor goes to the chat input), type `ask me`, `enter`. When the question shows, press `esc`. | The question closes with the turn: "→ no answer", then "You answered: Cancel". |

**After:** `S/check/s7-questions.sh`

Tests: `a_question_of_the_agent_leaves_the_keys_where_the_user_types`,
`a_question_away_rings_and_blinks`, `a_question_whose_turn_ended_takes_no_answer`.

## s8. Another session edits your note, and a fork asks first

**Goal:** a task from the board makes another session edit the note you type in: its line lands,
your letters stay. A fork that wants to edit a file outside its own worktree asks you, and
"Reject" leaves the file as it was.

**Before:** `S/gate.sh open; S/snap.sh s8-board-fork-before`

| # | Do | You see |
|---|----|---------|
| 1 | In `plan.md` (session 0, "main · docs/notes/plan.md" at the top), press `tab` until the bottom line starts with `READ`. Press `i`, `down` until the cursor is on the last line, `end`. Hold `x`. | `x`s fill the line. |
| | **Driver:** `S/board.sh` | |
| 2 | When the mock line comes in, let go, press `esc`. | One more line "• WHEN the mock agent proposes a change, …" landed; your `x`s stayed. |
| 3 | Press `F9`, look at its chat, press `F6`. | `F9` shows the task from the board: `<zendo_message … kind="task" … to="session:3"> Note file: …/repo/docs/notes/plan.md add a requirement </zendo_message>`, then "Done. The line is in the note now.". |
| 4 | After `F6` the cursor is in the chat input. Press `down`, `space`, `esc` to make it "[x] open document". Type `first`, `enter`. When the answer ends ("Done. The line is in the note now."), press `alt-f`. | A fork tab "0-0 ×" opens at the top of the chat; it shows the history of the thread. |
| 5 | Press `alt-w` until only one note tab is left (the last tab does not close). Leave "[ ] open document" of the fork off. In the fork chat type `edit`, `ctrl-j`, `Note file: /data0/tmp-s4/manual-pass/repo/a.md`, `ctrl-j`, `Question: add a line`, press `enter`. | "? The fork asks for an edit outside its worktree: Edit a.md" with "● Allow" and "○ Reject". If it edits with no question, tell the session which file it named. |
| 6 | Press `down` (the dot moves to "Reject"), `enter`. | "→ Reject", then "OK, I left the note as it is.". No edit. |
| | **Driver:** `S/check/s8-board-fork-mid.sh` | |
| 7 | Press `up` (the message comes back into the input), `enter`. When the question shows again, press `enter` ("● Allow" is chosen). | "→ Allow", then "Done. The line is in the note now.": the edit goes through. |

**After:** `S/check/s8-board-fork.sh`

Tests: `a_task_of_the_board_edits_a_note_with_unsaved_text`,
`an_edit_of_another_session_merges_with_unsaved_text`, `a_fork_asks_for_an_edit_outside_its_worktree`.

## s9. A 50 MB file

**Goal:** a huge file opens at once and no key waits: zendo shows "loading" rows where it has not
read yet. An edit saves, and a change from outside shows up.

**Before:** `S/snap.sh s9-big-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `F6`, `alt-/`, type `big`, `enter`. | "loading…" rows for a moment (on a fast machine you may not see them), then "Line 1 of the large file, with words to fill it." and on, with no line numbers. |
| 2 | Press `G`, then `pageup` a few times. | "Line 900000 of the large file, with words to fill it." at the bottom; each `pageup` shows the text at once or "loading…" rows, then text. No key waits. |
| 3 | Press `g` `g`, `i`, type `EDIT `, press `esc`. | "EDIT Line 1 of the large file, …" at the top; the bottom line says `READ`. |
| | **Driver:** `S/check/s9-big-mid.sh; S/big-append.sh` | |
| 4 | Press `G`. | The new last line "Line added outside." under "Line 900000 …". |

**After:** `S/check/s9-big.sh`

Tests: `a_large_document_shows_loading_rows_then_its_text`,
`a_page_down_reads_the_place_and_shows_loading_then_text`,
`a_large_document_saves_its_edits_from_the_file`,
`a_large_document_scans_again_when_the_watch_sees_a_change`.

## s10. Quit with everything running (last)

**Goal:** you quit while a note has unsaved text, a background process and a terminal command run,
and the agent is busy. zendo keeps every text, asks before it stops each thing, and a quick third
quit ends it all.

**Before:** `S/gate.sh open; S/gate.sh unslow; S/snap.sh s10-quit-before`

| # | Do | You see |
|---|----|---------|
| 1 | Press `alt-/`, `shift-tab` (mode Notes), type `plan`, `enter`. Press `tab` until the bottom line starts with `CHAT`. The tabs at the top of the chat are "mock" and the fork "0-0 …"; while the fork tab is lit, press `alt-h` until the first tab is lit. Type `background 600`, `enter`. | "It runs in the background." and the line "⏵ 1 running · sleep 600 …" over the chat input. |
| 2 | Press `F5`, type `sleep 700`, `enter`, then `alt-q`. | `F5` opens a shell ("sh-5.2$") in the chat pane, with the bottom line `SHELL`; it runs `sleep 700`; `alt-q` goes back, the bottom line says `CHAT`. |
| 3 | The cursor is in the chat input: type `slow`, `enter`. Press `tab` until the bottom line starts with `READ`, press `G`, `i`, `end`, `enter` (a new line, so that the long last line does not break), type ` last words`. | A slow answer runs ("I start with the parser of the project."); your text is in the note. |
| 4 | Press `ctrl-q`. | zendo stays; the bottom line says "1 background process runs: quit again or enter stops it, esc leaves it running". |
| | **Driver:** `S/check/s10-quit-mid.sh` | |
| 5 | The question holds only 5 s, and the driver step took longer: press `ctrl-q` (the same question comes again), then within 5 s `ctrl-q` again. | The process stops (the line "⏵ 1 running · sleep 600" goes); the bottom line asks about the command in the terminal: "1 … session or terminal command runs: quit again to stop it". |
| 6 | Within 5 s press `ctrl-q`. | zendo quits, with no error. The terminal still shows the lines that zendo printed at its start, "zendo: moved the profile(s) work into …" among them. Tell the session what zendo printed about the slow turn, if anything. |

**After:** `S/check/s10-quit.sh` (no `sleep 600`, no `sleep 700`, no zendo process left)

Tests: `the_quit_with_unsaved_text_a_process_and_a_turn_keeps_every_text`,
`quit_asks_about_background_processes`, `quit_again_stops_background_processes`,
`a_quit_within_five_seconds_of_the_question_stops_the_sessions`.

## Not walked

D, macOS: out of scope of this pass. On a Mac: setup in a temporary folder, then s1, s2 and s10.

## End

After the user confirms the last row of s10: list the processes of the rig, show them to the user,
stop them, then `rm -r /data0/tmp-s4/manual-pass`.
