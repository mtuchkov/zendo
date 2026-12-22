# Critic review of 3eb6dae2 (TERM-78, issue #216), round 1

Commit: `3eb6dae2` docs(terminal): word the cut of the echo of a command (TERM-78), branch
`docs/echo-requirement`. Files: `docs/zendo/terminal/terminal-output.md`,
`src/session/output_tests.rs`.

## Verdict

**REJECT.** Two medium findings: the front matter note and the commit message say who wrote the
requirement (No AI attribution), and TERM-78 claims the cut of the echo for every command that
zendo sends, but the code of #373 cuts at most the first line, so a block of several lines keeps
its echo. The ID, the place in the table, the word count, the pattern and the tests named are
correct.

## What holds

- **The ID is new.** `git grep TERM-78 origin/main -- docs src tests` finds nothing. No remote
  branch and no other local branch holds TERM-78 or a higher TERM ID. The highest TERM ID on
  `origin/main` is TERM-77, so TERM-78 is the next free ID. TERM-36 is the only retired ID.
- **Detailed, not architecturally significant: right.** TERM-78 narrows how the output of TERM-26
  and TERM-27 is cut, and unit tests verify it. It needs no acceptance test of the document, and it
  is in the specification of TERM-27, as the user decided on 2026-12-18.
- **The pattern.** Ubiquitous, and the first word is not a keyword. `doc_limits` passes.
- **The words.** 949 words after the front matter, counted as `tests/governance/doc_limits.rs`
  counts them (899 before the commit). The limit is 1,000.
- **The front matter.** `status: draft` is kept, revision 6 → 7, the date 2026-12-21. The note
  records revision 7 with issue #216.
- **The tests named.** The four test names in the document match the functions in
  `src/session/output_tests.rs` (lines 168, 183, 195, 206). Each comment now names TERM-27 and
  TERM-78. The log `/tmp/s4-check-216a.log` was written at the time of the commit and shows 4995
  passed, including these four tests, `doc_limits`, `traceability::the_specifications_and_the_tests_agree`,
  the doc tests and the format check. The document is a draft, so traceability lists it as waiting
  for the review of the user. No baseline changes.
- **The commit message.** `.githooks/commit-msg` accepts it: the header has 63 characters, and the
  body has Motivation, Modifications and Result. It has no `Co-Authored-By` line. The commit is not
  pushed yet, so an amend is still possible.
- **The known edge of #373 (`x \rdone` of `printf done`).** This edge loses a line of real
  output. That breaks TERM-27 ("take as the result the output"), not TERM-78. TERM-78 does not
  claim that every output line stays, so the edge does not make TERM-78 claim more than the code
  does.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
| - | -------- | -------- | ---- | ------- | ------------- | ------- |
| 1 | `terminal-output.md` front matter `note`, revision 7. Also the commit message, Motivation | Medium | AGENTS.md, No AI attribution: no phrase like "written by the agent", and "no other text shall tell who wrote the document" | "…the decision of the user of 2026-12-18 that the agent words the cut of the echo of a command…" says that an agent wrote the requirement. The Motivation says the same: "the user decided … that the agent words … the requirement". | Note: "Revision 7 (2026-12-21, issue #216): TERM-78 added, from the decision of the user of 2026-12-18 that the result of a command that zendo sends holds no echo of that command, also when its line wraps." Amend the commit message in the same way, for example: "The user decided on 2026-12-18 that the result of a command that zendo sends holds no echo of that command, also when its line wraps, and that this requirement stands next to TERM-27 for the review of the user (#216)." | open |
| 2 | TERM-78 compared with `Recorder::output` (`src/session/output.rs:196-208`) and `Shells::write_pending` (`src/session/shells.rs:38-44`) | Medium | Brief: TERM-78 states what the code does and no more. AGENTS.md: one testable statement | TERM-78 promises no echo for every command that zendo sends. The code removes at most the first line, and only when that line is blank, ends with the whole command, or is the tail of a wrapped echo. `F5` also sends shell blocks of several lines (`text::shell::for_shell`). With bracketed paste the shell echoes each line of the block. Without it the shell gets `a && b`, but the recorder holds the text with its newlines. In both cases `short` is the text with newlines, so no echo line matches it, and the result keeps the echo. I found this by reading the code; no test covers a block of several lines. TERM-78 also does not limit the echo to one line. | Pin the case with a unit test first (`r.run("echo a\necho b")`, with an echo of two lines, and assert the result). Then either (a) keep the scope of the user, record the gap in "Open points" (a block of several lines keeps the echo of its lines; fix with #216 or a later issue), and tell the user in the review; or (b) limit TERM-78 to "a command of one line", which is what #373 does. The user decided on the wider scope, so (a) is the better choice. | open |
| 3 | TERM-78, the wording | Low | AGENTS.md: standard technical English, EARS | "shall take into the result of a command … no echo of that command" puts a negative object after a long inverted phrase, and the sentence is hard to read. | "The system shall leave the echo of a command that it sends to the shell out of the result of that command, also when the command line wraps over more than one row of the terminal." | open |
| 4 | TERM-78 compared with TERM-26 and TERM-27 | Low | One testable statement, with no conflict | TERM-26 and TERM-27 say "take the output from the moment when the command went into the shell". Read literally, that includes the echo, so a reader sees two requirements that disagree. The prose of the document never says what the echo is. | Make the link explicit: "In the result of TERM-26 and TERM-27, the system shall leave out the echo …". Or add one sentence to "The limits of a command": "The result holds no echo of the command line that zendo sends (TERM-78)." The document has 51 words to spare. | open |
| 5 | TERM-78 (Ubiquitous) compared with TERM-30 | Low | Claims no more than the code | While the echo still arrives, a result read during the run (TERM-30) holds the part of the echo that came so far. `a_wrapped_command_over_three_rows_and_in_pieces` asserts only `!done` after each piece, and the first piece is a partial echo that stays in the text. Commands that do not wrap behave the same. This window lasts milliseconds. | No change needed if the user accepts the window. Otherwise say "When a command that it sent ends, …", or name the case in the note. | open |
| 6 | Sentence after the detailed table: "… verify TERM-78" | Low | AGENTS.md, Tests: tests name the requirements that they verify | `an_output_equal_to_the_end_of_the_command_stays` and `a_progress_row_that_is_not_the_end_of_the_command_stays` show that real output stays (TERM-27). They check the limit of the cut, not that the echo goes. | Say that the two wrap tests verify TERM-78, and that the two "stays" tests verify its limit with TERM-27. Or accept the wording as it is. | open |
| 7 | `docs/zendo/board.md:10` note, "Open points closed by the agent as Design" (outside this change, older) | Low | AGENTS.md, No AI attribution; Defects that the agent finds | The same kind of attribution as finding 1, already in an older document. | Fix it in a commit of its own that names the defect, for example: "Open points closed as Design after the user asked for no more questions". | open |

## Suggested wording

With option (a) of finding 2, for one-line and several-line commands:

> | TERM-78 | Ubiquitous | The system shall leave the echo of a command that it sends to the shell out of the result of that command (TERM-26, TERM-27), also when the command line wraps over more than one row of the terminal. | User, 2026-12-18 |

Add a line to "Open points": "A block of several lines that `F5` sends keeps the echo of its lines
in the result. Fix it, or limit TERM-78 to a command of one line? | TERM-78 | User".

With option (b), the scope of #373:

> | TERM-78 | Ubiquitous | The system shall leave the echo of a command of one line that it sends to the shell out of the result of that command, also when the command line wraps over more than one row of the terminal. | User, 2026-12-18 |
