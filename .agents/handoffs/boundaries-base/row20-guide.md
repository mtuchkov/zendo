# Manual pass of the seven flows: the guided script

Part 4 of the plan of real boundaries. The driver reads one step at a time, asks its question, and
records each difference in the user's words, with the test of the step. No file of the scratch
folder changes before the user confirms the step. `S` is `/data0/tmp-s4/manual-pass`.

Gates of the mock agent: an edit or a title waits while `S/gate/edit-go` is missing; a question
that contains "slow" works until `S/gate/slow-go` exists. "Close the gate" is
`rm /data0/tmp-s4/manual-pass/gate/edit-go`, "open the gate" is `touch` of the same path.
"Release slow" is `touch /data0/tmp-s4/manual-pass/gate/slow-go`, then `rm` of that path after the
turn ended.

## Part 0. Build and test data (the driver)

```sh
df -h /data0                                   # 15 GB free or more, else wait
mkdir -p /data0/tmp-s4/manual-pass && cd /data0/tmp-s4/manual-pass
git clone -q /data0/src/zendo/.worktrees/4 zendo && git -C zendo log -1 --oneline   # record the tip
(cd zendo && CARGO_INCREMENTAL=0 cargo build --release)
ls zendo/target/release/zendo zendo/target/release/zendo-mock-agent
mkdir -p home/.zendo gate repo && touch gate/edit-go
# The old config: the fixture of an_older_profile_moves_into_its_file, with music = false.
printf '# mine\nmusic = false\n\n# the work account\n[profiles.work]\n# the folder\nA = "1"\nB = 2\n\n[lsp.rust]\non = ["/data0/tmp-s4/manual-pass/repo"]\n' > home/.zendo/config.toml
cd repo && git init -q -b main && git config user.email t@example.invalid && git config user.name Test
mkdir -p docs/notes src && printf '.worktrees/\n' > .gitignore
printf '# a\n\nbody main\n' > a.md
printf '# Plan\n\n- reads tabs\n- writes tabs\n\nThe parser ships soon. See [the design](../design.md).\n' > docs/notes/plan.md
printf '# Gone\n\n- first\n\nThe paragraph.\n' > docs/notes/gone.md
printf 'The design has no title and no front matter yet.\n' > docs/design.md
printf '[package]\nname = "scratch"\nversion = "0.1.0"\nedition = "2021"\n' > Cargo.toml
printf 'fn main() {\n    greet();\n}\n\nfn greet() {\n    println!("hi");\n}\n' > src/main.rs
git add -A && git commit -qm "test data"
git worktree add -q .worktrees/1 -b s1 && printf '# a\n\nbody one\n' > .worktrees/1/a.md
git worktree add -q .worktrees/2 -b s2 && printf '# a\n\nbody two\n' > .worktrees/2/a.md
# The old state: the fixture of an_old_state_file_reads_and_a_broken_one_gives_the_first_start.
mkdir -p .zendo && printf '{"theme":"old","session":2,"future":1}' > .zendo/state.json
awk 'BEGIN{for(i=1;i<=900000;i++) printf "Line %d of the large file, with words to fill it.\n", i}' > docs/big.md
ls -l docs/big.md                              # about 50 MB
```

Then write two scripts, `chmod +x`:

- `S/run.sh`: `cd /data0/tmp-s4/manual-pass/repo`, then `exec env -i HOME=/data0/tmp-s4/manual-pass/home USER="$USER" PATH="$PATH" TERM="$TERM" COLORTERM="$COLORTERM" LANG="${LANG:-C.UTF-8}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" ZENDO_NO_UPDATE_CHECK=1 ZENDO_MOCK_EDIT_UNTIL=/data0/tmp-s4/manual-pass/gate/edit-go ZENDO_MOCK_SLOW_UNTIL=/data0/tmp-s4/manual-pass/gate/slow-go /data0/tmp-s4/manual-pass/zendo/target/release/zendo --mock`
- `S/board.sh`: in the same folder, with the same `env -i HOME=… USER PATH`, pipe this line into `/data0/tmp-s4/manual-pass/zendo/target/release/zendo mcp --session 4`:
  `{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"assign","arguments":{"to":"session:3","text":"Note file: /data0/tmp-s4/manual-pass/repo/docs/notes/plan.md\nadd a requirement"}}}`

## A. First start with an old config and state

1. The user opens a new terminal, 160x40 or larger, outside any zendo, and runs
   `/data0/tmp-s4/manual-pass/run.sh`. Answer yes to the trust question; close a tip with `esc`.
   See: agent session 2 (`F8`) is active, no music, no error. Ask: "Did zendo open in session 2,
   silent?" Test: `an_old_state_file_reads_and_a_broken_one_gives_the_first_start`.
2. Driver: `cat` the config and `home/.zendo/profiles/work.toml`. See: no `[profiles.work]` in the
   config, every other line stays; `work.toml` has `[env]`, `# the folder`, `A = "1"`, `B = 2`.
   Test: `an_older_profile_moves_into_its_file`.

## B. A repository with worktrees

1. Press `F7`, `/`, type `a.md`, `enter`. Then `F8`, then `F9`, then `F6`. See: "body one", "body
   two", "body main", "body main". Ask: "Did each session show its own version?" Test:
   `choosing_a_session_shows_its_version_of_the_document`.
2. In `F7`, press `e`, then `v` until the worktree view. Press `F8`. See: the view shows the files
   of `.worktrees/2`. Ask: "Did the worktree view follow the session?" Test:
   `the_worktree_views_follow_the_agent_session`.

The flows run in session 0: press `F6` and open `docs/notes/plan.md` with `/`.

## Flow 1. Ask the agent about the text in front of you

1. Cursor on "- writes tabs", `alt-s`. See: an arrow left of the line; the chat opens with the chip
   `write here :4`. Type `add a requirement`, `enter`. See: one line "Edit plan.md", the line of
   the mock under "- writes tabs"; the arrow goes when the turn ends. Ask: "Did the arrow stay until
   the answer ended?" Tests:
   `say_marks_the_place_until_the_answer_ends`,
   `say_with_a_selection_sends_the_text_around_and_takes_the_edit`.
2. `tab` to the note, `v`, `j`, `alt-s`, send `rewrite`. Ask: "Did the chip name the selection, and
   the edit land?" Test: `say_with_a_selection_sends_the_text_around_and_takes_the_edit`.
3. In the chat send `slow`. `tab`, `alt-s` on another line, send `add a requirement`: it queues.
   Driver: release slow. Ask: "Did the arrow stay until the second answer ended?" Test:
   `say_keeps_the_mark_while_an_earlier_turn_ends`.

## Flow 2. The agent changes a file that is open

1. Driver: close the gate. In the chat send `add a requirement`. `tab`, `i`, cursor to the end of
   the last line, hold `x` down. Driver: open the gate. See: the line of the mock comes in while the
   `x`s go on; no question of two versions. Let go, wait 2 s. Driver: `cat` plan.md: both. Then
   `ctrl-z` twice: the second asks to undo the change from outside; `y`. Driver: the line is gone
   from the file. Ask: "Did the edit merge with no question, and its undo ask first?" Test:
   `an_agent_edit_merges_with_unsaved_text_and_its_undo_asks`.
2. `F9`, `c`. Driver: close the gate. Send `add a requirement`. `F6`, `i`, hold `x`. Driver: open
   the gate. Ask: "Did the edit of session 3 merge into session 0?" Test:
   `an_edit_of_another_session_merges_with_unsaved_text`.
3. Open `docs/notes/gone.md`. Driver: close the gate. Send `delete the note`; `tab`, `i`, hold `x`.
   Driver: open the gate. See: "rm …gone.md" in the chat; the note stays in write mode with the
   text. `esc`. Driver: gone.md is back with the `x`s. Ask: "Did the text survive the delete?" Test:
   `an_agent_delete_keeps_the_unsaved_text`.
4. The same with `rename the note`. See: the tab is `gone-renamed.md`, write mode stays. `esc`.
   Driver: only `gone-renamed.md`, with the text. Ask: "Was there one document under the new name?"
   Test: `an_agent_rename_keeps_one_document`.

## Flow 3. The agent works on a note

1. plan.md, read mode, `ctrl-r` twice. See: a summary at the top, "The parser ships soon." marked.
   `]`: the marks go. Ask: "Did the review mark the line until you left?" Test:
   `ctrl_r_twice_marks_the_confusing_lines`.
2. `i`, type ` more`, `ctrl-r` twice. Driver: the file holds ` more`. Ask: "Did the review save
   your text first?" Test: `a_review_in_write_mode_saves_the_typed_text_first`.
3. `esc`, `r`. See: a recap "Decides: Plan." `R` hides and shows it. Test:
   `recaps_on_request_and_when_idle`.
4. Open `docs/design.md`, `i`, type a line. Driver: close the gate. `esc`, `i`, type ` later`.
   Driver: open the gate. See: "# Mock title of …" and front matter (`status: draft`) at the top;
   ` later` stays. Ask: "Did the title come in while you wrote, losing nothing?" Test:
   `the_title_of_the_agent_comes_while_the_user_writes_again`.

## Flow 4. Follow a link or a name

1. plan.md, cursor on "the design", `enter`: design.md opens in a tab. `alt-left`: back at the link.
   Test: `enter_opens_the_link_under_the_cursor`.
2. `i`, type ` mine`, cursor on the link, `ctrl-enter`. Driver: plan.md holds ` mine`. Ask: "Did it
   save, then open?" Test: `ctrl_enter_writes_the_document_before_the_search`.
3. Back in plan.md send `look at src/main.rs:5`; `tab`, `i`, type ` two`; ctrl-click
   `src/main.rs:5` in the answer. See: main.rs at line 5 in a tab; plan.md holds ` two` (the line of
   the mock comes in too). Test: `a_link_of_the_agent_opens_from_write_mode_and_keeps_the_text`.
4. In main.rs wait until `rust-analyzer` leaves the right end of the tab row; ctrl-click `greet` on
   line 2: the cursor goes to `fn greet`; `alt-left` back. Without rust-analyzer: one flash, nothing
   else breaks. Tests: `a_link_under_the_pointer_wins_over_the_server`,
   `a_definition_from_write_mode_saves_the_typed_text`.

## Flow 5. A question while you type elsewhere

1. plan.md, send `ask me`; `tab`, `i`, type ` One`. See: "Shall I go on?" with Yes and No; the
   status says it waits for your answer; the keys stay in the note. `alt-?`, then `esc`: only the
   help closes. `tab`, `enter`: "You answered: yes". Test:
   `a_question_of_the_agent_leaves_the_keys_where_the_user_types`.
2. `F9`, send `slow`, then `ask me`. `F6`, `i`, type. Driver: release slow. See: the `F9` button
   blinks or shows `!`; the keys stay. `F9`, answer. Test: `a_question_away_rings_and_blinks`.
3. `F6`, send `ask me`, `esc` in the chat. Ask: "Did the question close with the turn?" Test:
   `a_question_whose_turn_ended_takes_no_answer`.

## Flow 6. Work moves between sessions

1. plan.md, `i`, hold `x`. Driver: run `/data0/tmp-s4/manual-pass/board.sh`. See: the line of the
   mock comes in, the `x`s stay; `F9` shows the task from the board. Test:
   `a_task_of_the_board_edits_a_note_with_unsaved_text`.
2. `F6`, send `first`, `alt-f`: a fork tab opens. Close the note tabs with `alt-w`. In the fork
   type `edit`, `ctrl-j`, `Note file: /data0/tmp-s4/manual-pass/repo/a.md`, `ctrl-j`,
   `Question: add a line`, `enter`. See: a question to allow the edit outside the worktree. Reject:
   a.md stays (driver checks). Ask again, Allow: a.md gets the line. If the fork edits with no
   question, record which file it named. Test: `a_fork_asks_for_an_edit_outside_its_worktree`.

## C. A 50 MB file

1. `F6`, `/`, `big`, `enter`. See: "loading" rows, then text; no line numbers. Test:
   `a_large_document_shows_loading_rows_then_its_text`.
2. `G`, then `pageup` a few times. See: "Line 900000 …"; loading rows, then text; no key waits.
   Test: `a_page_down_reads_the_place_and_shows_loading_then_text`.
3. `g g`, `i`, type `EDIT `, `esc`. Driver: `head -n 1` and `tail -n 1` of big.md, `ls -l`. Test:
   `a_large_document_saves_its_edits_from_the_file`.
4. Driver: `printf 'Line added outside.\n' >> /data0/tmp-s4/manual-pass/repo/docs/big.md`. `G`.
   See: the new last line. Test: `a_large_document_scans_again_when_the_watch_sees_a_change`.

## Flow 7. Quit with unsaved text, a busy agent and terminals

1. plan.md, send `background 600`. `F5`, run `sleep 700`, `alt-q`. Send `slow`; `tab`, `i`, type
   ` last words`.
2. `ctrl-q`. See: zendo stays and asks about the background processes. Driver: plan.md holds
   ` last words`. Test: `the_quit_with_unsaved_text_a_process_and_a_turn_keeps_every_text`.
3. `ctrl-q` again. See: the processes stop; zendo asks about the running command. Test:
   `quit_asks_about_background_processes`.
4. `ctrl-q` within 5 s. See: zendo quits; note what it said about the slow turn (no requirement
   yet). After the exit the terminal shows "zendo: moved the profile(s) work". Driver: `ps -eo
   pid,args | grep -e 'sleep 600' -e 'sleep 700'` shows only grep. Test:
   `quit_while_a_command_runs`.

## D. macOS

On a Mac: Part 0 in a temporary folder, then A and flows 1, 2 and 7. Else record "not walked".

## End

Only after the user confirms the last step: `ps -eo pid,args | grep manual-pass`, stop each listed
process by its pid, then `rm -r /data0/tmp-s4/manual-pass`.
