# Critic review of c73fa219 and b4c06a2f (TERM-78, issue #216), round 2

Commits on branch `docs/echo-requirement` (not pushed yet):

- `c73fa219` docs(terminal): state the cut of the echo of a command (TERM-78). Files:
  `docs/zendo/terminal/terminal-output.md`, `src/session/output_tests.rs`.
- `b4c06a2f` docs(board): name no author of the closed open points. File: `docs/zendo/board.md`.

They answer the round-1 report `critic-216-1.md`.

## Verdict

**ACCEPT.** Findings 1, 2, 3, 4, 6 and 7 are fixed. Finding 5 stays open on purpose, and I agree
that it needs no change. The new findings are all low. The most important one: the document now has
998 of its 1,000 words, so the answer to the new open point will not fit without a split or a cut.

## Round-1 findings

| # | Round-1 finding | Result | Evidence |
| - | --------------- | ------ | -------- |
| 1 | The note and the commit message said who wrote TERM-78 | fixed | The note of revision 7 now reads "TERM-78 added from the decision of the user of 2026-12-18 that the result of a command that zendo sends holds no echo of that command, also when its line wraps; it waits for the review of the user." The Motivation of `c73fa219` says what the user decided and names no author. `git grep` finds no other phrase that names an author in `docs/` (ADR 0012 and 0013 talk about the agent of the chat as a part of the product, which the policy allows). |
| 2 | TERM-78 claims more than the code does for a block of several lines | fixed (option a) | TERM-78 keeps the scope of the user. The new open point asks the user whether TERM-78 covers a block of several lines or only a command of one line, and "can keep its echo" states the gap correctly. I read the code again: `Recorder::run` stores the whole text, so `short` has newlines, no echo line ends with it, and only the first line can go (`src/session/output.rs:197-207`). The unit test that round 1 suggested before the decision was not added; see N1. |
| 3 | The wording of TERM-78 was hard to read | fixed | The text is the suggested wording, with "(TERM-26, TERM-27)" added. It is Ubiquitous, has no keyword, and has one subject and one "shall". |
| 4 | TERM-26 and TERM-27, read literally, include the echo | fixed | TERM-78 now names "the result of that command (TERM-26, TERM-27)", so a reader sees that it narrows them. The prose of "The limits of a command" got no sentence, which is acceptable because the document has no words to spare (N2). |
| 5 | A result read during the run (TERM-30) keeps the part of the echo that came so far | not fixed, on purpose; I agree | The window lasts milliseconds while the echo arrives. Commands that do not wrap behave the same, and the wrap tests assert only `!done` after each piece. Tell the user about it when they review TERM-78 (N4). |
| 6 | The sentence about the tests said that all four tests verify TERM-78 | fixed | It now says that `a_wrapped_command_leaves_no_tail_in_the_result` and `a_wrapped_command_over_three_rows_and_in_pieces` verify TERM-78, and that the two "stays" tests verify its limit with TERM-27. All four function names are in `src/session/output_tests.rs`, and their comments name TERM-27 and TERM-78. |
| 7 | `docs/zendo/board.md`: "Open points closed by the agent as Design" | fixed | `b4c06a2f` changes it to "Open points closed as Design after the user asked for no more questions", in a commit of its own that names the defect and its cause. Nothing else in the note changed. |

## Other checks

- **ID.** No remote or local branch other than `docs/echo-requirement` holds TERM-78 to TERM-89.
  TERM-78 is still the next free ID.
- **Placement.** The row comes after TERM-33 and before the retired TERM-36, in the detailed table.
  Its source is "User, 2026-12-18".
- **Words.** 998 words after the front matter, counted as `words` in
  `tests/governance/doc_limits.rs` counts them (alphanumeric tokens). That is within the limit
  (see N2).
- **Front matter.** `status: draft`, revision 7, date 2026-12-21. The status is not raised.
- **Commit messages.** `.githooks/commit-msg` accepts both. The headers have 64 and 53 characters.
  `c73fa219` has Motivation, Modifications and Result. Neither commit has a `Co-Authored-By` line or
  names a tool or a model.
- **Code.** The only change in `src/session/output_tests.rs` is to comments, so test behavior is
  the same.

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
| - | -------- | -------- | ---- | ------- | ------------- | ------- |
| N1 | `src/session/output_tests.rs`, open point of TERM-78 | Low | AGENTS.md, Tests (test-driven development) | No test pins the claim of the open point that a block of several lines keeps its echo. The claim comes from reading the code (`output.rs:197-207`, `Recorder::run` keeps the newlines of the block). This is acceptable for a document-only change that waits for a decision. | When the user answers the open point, start with a test such as `r.run("echo a\necho b")` with a two-line echo, and assert the result that the answer asks for. | open; due with the answer of the user |
| N2 | `docs/zendo/terminal/terminal-output.md` | Low | AGENTS.md, two pages (`doc_limits`) | 998 of 1,000 words. Any answer to the open point, or a sentence for finding 4 in the prose, breaks `doc_limits`. | When the open point is answered, remove the open point row and keep its answer short. If more text is needed, split the document by the Keep the Altitude rule, for example by moving the echo rules into a child document. | no change needed now |
| N3 | Open point of TERM-78: "A block of several lines that zendo sends (`F5`)" | Low | Standard technical English, one clear meaning | Elsewhere the document uses "`F5`" for the terminal ("the `F5` terminal"), and its acceptance test runs the block with `alt-F5`. "(`F5`)" could mean either the key or the terminal. | "A block of several lines that zendo sends to the `F5` terminal can keep its echo in the result: …" (+2 words, still within the limit of 1,000 only if 2 words go elsewhere), or leave it as it is. | open; optional |
| N4 | Finding 5 of round 1 | Low | Claims no more than the code | The text does not mention the window in which a running result (TERM-30) holds part of the echo. | Mention it to the user together with the open point when the user reviews TERM-78. No change to the document. | no change needed |
| N5 | Message of `b4c06a2f`: "said that the agent closed open points as Design" | Low | AGENTS.md, No AI attribution | The message quotes the removed phrase to name the defect, so the phrase stays in the history. It names no author of the commit, and the rule's purpose is met. | Optional, before the push: "The note of docs/zendo/board.md named an author of its closed open points (AGENTS.md, No AI attribution). It now says only that they were closed as Design." | open; optional |
