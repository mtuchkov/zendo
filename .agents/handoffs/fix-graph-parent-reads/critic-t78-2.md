# Critic review: TERM-78 for blocks, fixes of round 1 (commit a8c8ce84), round 2

**Verdict: ACCEPT.** The fixes of findings 1, 2, 3, 4 and 7 are right and complete. The new
findings are all low.

## What I checked

- Read the diff of `a8c8ce84`, all of `src/session/echo.rs`, and `src/session/output.rs`
  (`start`, `output`, `mark`). I also read `src/session/shells.rs` `write_pending`: `run` is called
  before `c.write(&bytes)`, so the echo of a sent command always lands in `out`. Read
  `src/text/shell.rs` `for_shell` and `tests/governance/doc_limits.rs`.
- Captured these through a pty on this machine (bash 5.2.26, zsh 5.9):
  - bash, `PS1='~$'`, `echo hi`: byte for byte the bytes of `a_prompt_with_no_space_leaves_no_echo`.
  - bash, `PS1='~$'`, block `echo one\necho two`: byte for byte the bytes of
    `a_block_after_a_prompt_with_no_space_leaves_no_echo`.
  - zsh `-f`, `unset zle_bracketed_paste`, `echo && echo && echo x`: the same bytes as
    `the_empty_lines_of_a_joined_block_in_zsh_stay`, apart from the prompt after the output (the
    test uses `$ `).
  - bash with `enable-active-region off`, `PS1='~$'`, with `PS2='>'` and with the default `PS2`:
    `echo one\r\n\recho two\r\n...`. The lines form has no prompt on any row and no continuation
    prompt on the later rows.
  - zsh with bracketed paste, `PS1='~$'`, `PS2='>'`: two rows that are empty after `plain`, then
    the output. `[Blank; 2]` takes only those rows.
- Traced the new tests against `38b26af5`:
  - `a_prompt_with_no_space_leaves_no_echo` fails there. The result is `~$echo hi\nhi`, because
    `whole` rejects `~$`, and `ends` fails because the tail holds the prompt.
  - `a_block_after_a_prompt_with_no_space_leaves_no_echo` fails there: no form matches.
  - `the_empty_lines_of_a_joined_block_in_zsh_stay` fails there: `[Blank; 3]` takes two real
    empty lines, and the result is `x`.
  - `a_progress_row_with_no_space_that_is_not_the_end_of_the_command_stays` passes there too. It
    guards behavior, as finding 3 asked; see below.
- The log `/tmp/s4-check-t78b.log` is green: clippy, 5028 of 5028 tests, the doc tests, and
  format-check. The four new tests and `doc_limits::the_number_of_long_documents_is_the_baseline`
  pass.
- `docs/zendo/terminal/terminal-output.md` has 989 words by the rule of `doc_limits.rs` (967
  before), under the limit of 1,000. Each of the 16 test names in the paragraph is a test function
  in `src/session/output_tests.rs`.
- Sizes and form: `echo.rs` has 118 lines and short functions. The commit header has 60
  characters, the body has Motivation, Modifications and Result, and there is no attribution line.

## The questions of the brief

**Can real output be lost now that the prompt row accepts any text before the command?** Not for
a command that zendo sends.

- With a C mark, `echo_len` is not called (`output.rs`, `if !self.c_now`), so nothing goes.
- Without a C mark, `out` starts at `run`, before zendo writes the bytes, and the shell is at a
  ready prompt. So row 0 is the echo:
  - bash and readline write the command, possibly after the prompt.
  - zsh and fish write an empty row. `Prompted` then fails, because `after_prompt` needs a
    non-empty `want` at the end of the row, and a `Blank` form takes that one row.
- A single-line form reads only row 0. The only way to lose output is a shell that echoes nothing
  at all, as the test `an_output_equal_to_the_end_of_the_command_stays` models. Then a first output
  line that ends with the whole command goes. An example is `history 1`, which prints
  ` 501  history 1`. That was the rule before #216 (`ends_with(&short)`). `whole` would take that
  line too, because the text before the command ends with a space. So this edge does not come from
  the change to "any prompt".
- In a block form, every row has to match from row 0. The looser `Prompted` on row n-1 of the
  bash form can match the echo of a lines-form shell only when the last line of the block ends
  with the first line. Even then, the rows after it must equal real output lines. `whole` already
  allowed this when there is a space before the first line (`make` / `sudo make`). The change adds
  only the case with no space, for example `xmake`.
- For a command that the user types (`enter`), row 0 is the end of the shell's line, which is
  empty, or zsh's redraw of the prompt and command. It is not output.

**Is "a later row needs a continuation prompt that ends with a space" a regression?** No. Before
#216, the later rows of a block were never removed. `38b26af5` already used `whole` for them, and
`a8c8ce84` keeps that rule. In the captures, bash writes no continuation prompt in either form:
the second paint and the lines form with `enable-active-region off` and `PS2='>'` both give bare
rows. zsh clears its rows. Without bracketed paste the echo is one joined row, so `PS2` never shows
in an echo. A shell that writes a continuation prompt with no space before a pasted line would keep
its echo. No captured shell does that. It would be a gap, not a regression.

## Round-1 findings

| # | Outcome | Evidence |
|---|---------|----------|
| 1 | fixed | `Row::Prompted` with `after_prompt` (`trim_end().ends_with(want)`) is used for row 0 of the lines form, the joined form, and row n-1 of the bash form. That restores the rule from before #216 for the row that holds the prompt. The two `~$` tests are exact captures and fail without the fix. |
| 2 | fixed | `blanks = if pasted { block.len() } else { 1 }`. The zsh joined test is a real capture and fails without the fix. Bracketed zsh still gets n blanks, and `a_block_of_three_lines_in_zsh_leaves_no_empty_lines` pins that. |
| 3 | fixed | `a_progress_row_with_no_space_that_is_not_the_end_of_the_command_stays` feeds `50%\r100%`, as asked. It passes on `38b26af5` as well, and its result does not depend on `wrapped`, only on `ends`. It is a guard, not a test of new code, so the TDD rule does not apply to it. |
| 4 | fixed | The paragraph names all the block tests, and every name exists. It is a change of references only, with 989 words. |
| 7 | fixed | Checked the example. In `printf 'x\r'; echo done`, the raw row `x\rdone\r` has a bare `\r` after `x`, and `done` ends the command, so the line goes. The doc now says the edge applies only when no echo row comes first. |
| 5, 6 | no code change (decision of the caller) | Finding 5 is still open for the pull request: `a8c8ce84` does not raise the version either (N3). |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| N1 | `src/session/echo.rs` doc of `Row::Prompted` | Low | Clarity | The doc says "The first line of the command after the prompt, which can end with any character". The variant also holds the whole joined form (`vec![Row::Prompted(joined)]`). Also, "which" can be read as the line, not the prompt. | "The row that holds the prompt: the first line of the command, or its joined form, after a prompt of any form (`~$`); or the tail of a wrapped row." |
| N2 | `src/session/echo.rs` `after_prompt` / `wrapped` doc | Low | Clarity | The doc of `wrapped` names its edge with no echo row. The same edge of `after_prompt` has no note: with no echo row, a first output line that ends with the whole command goes (` 501  history 1` of `history 1`). It is behavior from before #216. | Add one clause to the edge note of `wrapped`, or to `after_prompt`, saying that the same holds for a first output line that ends with the command. Or leave it, since every captured shell writes an echo row. |
| N3 | `Cargo.toml` (`a8c8ce84`) | Low | AGENTS.md Commits ("Each commit shall increase the package version") | The version is still 0.165.118. This carries over finding 5. | Raise the version under VERSION.md before the pull request leaves draft. |
| N4 | `src/session/echo.rs` `forms` | Low (cosmetic) | none | When `pasted` is false, `vec![Row::Blank; blanks]` and `vec![Row::Blank]` are the same form, which is tried twice. | Optional: build the n-blank form only when `pasted`, or leave it as is. The cost is nil. |
