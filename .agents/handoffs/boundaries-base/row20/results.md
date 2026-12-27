# Manual pass: results

Tip: `94422777`. Rig: `/data0/tmp-s4/manual-pass`.

## Differences that the user reports

| Scenario | Row | Difference (words of the user) |
|----------|-----|--------------------------------|
| s1 | 3 | The script was not checked against zendo: `/` after `F7` does not open find (the cursor is in the chat input). The script did not say what the scenario checks. |
| s2 | 3–5 | Screenshot: no `x` in the note; two mock lines in plan.md; the chat holds a second message "I propose one line for the note:" that the user did not type, with a second answer. Check mid: 3 FAIL (2 mock lines, 0 x saved, last line without x). |
| s2 | 6–7 | `ctrl-z` does not undo a change from outside (the edit of the agent): no question "external change" shows, and the mock lines stay. |
| s3 | 3 | Screenshot: the arrow `→` stands left of "• reads tabs", not of "Plan"; the queue line "queued › [write here :1] add a requirement" shows. |
| s5 | 3 | Check: FAIL plan.md holds the typed ' more' (saved by the review) (expected >= 1, got 0). |
| s6 | 3 | `ctrl-enter` did not work. |
| s6 | 4–8 | Screenshot: `main.rs` with the cursor on `fn greet() {` (line 5), no typed comment on line 5; the answer to "look at src/main.rs:5" got the file link of `docs/design.md`, not `plan.md`. Check: 5 FAIL (no ' two' in plan.md; no mock line in plan.md; no typed comment in main.rs; design.md changed). The user: rows 6–8 worked. After the check, main.rs holds the comment on the last line: `} // see docs/notes/plan.md:3`, not on line 5. |
| s7 | 1 | Check: FAIL plan.md holds ' One' (typed while the question waited) (expected the text ' One', got no such text). |

## Differences found by the session (s8–s10, walked in tmux)

Checks: s8 mid ALL PASS (INFO fork worktrees: none), s8 After ALL PASS; s9 mid ALL PASS, s9 After
ALL PASS; s10 mid ALL PASS, s10 After ALL PASS. No FAIL line.

| Scenario | Row | Difference |
|----------|-----|------------|
| start | – | After the tips box a second box came that the script does not name: "syntax colors · No syntax colors for `.tag`. Ask the agent to find them? [ yes · y ] [ no · n ]". The session pressed `n`; the config got `[highlight] declined = ["tag"]`. |
| start | – | The new Before snapshot `s8-board-fork-before.2` differs from the tester's `s8-board-fork-before` (00:31, equal to `s7-questions-after`) in plan.md: "See [the design mine](../design.md)." became "See [the design](../design.md).", and the two lines "One x x x …" and "x x x … xx x …" are gone. zendo was not running between the two snapshots except the restart of the session. |
| s8 | 3 | As expected, but the names of the sessions differ from the script: the bottom line says "agent session 4 · f9" for the session that got `to="session:3"`, and "agent session 1 · f6" for session 0. |
| s8 | 4 | After `alt-f` the tabs read "stub   0-0 ×" (the script says "mock" in s10). The fork showed "Ask about this note. / The agent reads the note and the notes it links to, and edits files without a question. / Shell commands are blocked.", not the history of the thread. The history ("resumed the earlier thread", "› first", …) showed only after the first message of the fork (row 5). |
| s9 | 1 | Text as expected, no "loading…" seen. The top line says "main · docs/notes" and the tab row "main.rs" while `big.md` is open. |
| s9 | 2 | The first `pageup` after `G` moved the view by one line only (top "Line 899960 …" to "Line 899959 …", bottom "Line 900000 …" to "Line 899999 …"); each later `pageup` moved 38 lines. Text at once, no "loading…", no key waited. |
| s10 | 1 | The tabs read "stub" and "0-0 edit Note file:… ×", not "mock". The rest as expected. |
| s10 | 3 | The last line of plan.md was already two lines in the file ("The parser ships soon. See [the" / "design](../design.md).xxx…", from the x's of s8), so `G`, `i`, `end`, `enter` put " last words" into the link: the file now holds "See [the" / " last words" / "design](../design.md).xxx…". The screen in write mode showed "The parser ships soon. See [the  last words" / ".xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx": "design](../design.md)" is not drawn at all. |
| s10 | 5 | As expected; the question reads "1 the command line session or terminal command runs: quit again to stop it" (as in the walk of the kit). |
| s10 | 6 | The session could not hold the 5 s window between two of its commands: the first `ctrl-q` and one more `ctrl-q` a few seconds later left zendo running with the same question. A pair `ctrl-q`, `ctrl-q` 0.5 s apart quit zendo (exit status 0). After the quit the terminal showed no line printed by zendo: no "zendo: moved the profile(s) work into …" and nothing about the slow turn. |

## Decisions of the user

- Only one difference needs a fix: `ctrl-z` does not undo a change from outside (s2 rows 6–7).
  The FAILs of s5, s6 and s7 can come from deviations of the user from the script.
- s5 row 2: the keys `]` and `[` (`next_note`, `prev_note`: next and previous note) are to be
  deleted. The user did not know the feature.

## Differences found by the walk of the kit (before the user)

| Scenario | Row | Goal expects | Screen showed |
|----------|-----|--------------|---------------|
| s1 | 3 | The preview of find shows the version of the session | The preview of `a.md` in session 1 shows "body main"; the opened note is right |
| s2 | 4 | The note shows its text | In write mode the long last line shows as "See the design" / "design](../design.md).xxx…": one half drawn, one half raw |
| s3 | 3 | The arrow stands left of "# Plan" | The chip says "write here :1", but the arrow stands on "• reads tabs" |
| s9 | 1 | The top line names the open document | "main · docs/notes" at the top while the tab row says "design.md" with `big.md` open |
| s10 | 5 | The question names the command that runs | "1 the command line session or terminal command runs: quit again to stop it" |

## Defects of the checks

- `check/s8-board-fork-mid.sh` expects `.worktrees/0-N`; zendo does not make the worktree of a
  fork (the agent makes it, the mock does not).
- `check/s4-delete-rename.sh` and `check/s7-questions.sh` look for a whole phrase that the hard
  wrap of the note can split; the rows now say where to type.
