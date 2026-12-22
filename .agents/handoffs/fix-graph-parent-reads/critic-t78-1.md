# Critic review: TERM-78 for blocks (commit 38b26af5), round 1

**Verdict: REJECT** (finding 1: a regression of the single-line case of TERM-78).

## What I checked

- Read `src/session/echo.rs`, the diff of `output.rs`, `shells.rs`, `output_tests.rs`, and
  `src/text/shell.rs` (`for_shell`: with bracketed paste `sent` is the block, without it the
  joined form).
- Real captures through a pty on this machine (bash 5.2.26, zsh 5.9, the versions that the
  commit names):
  - Byte-exact matches with the tests: the bash block of three lines, the bash block with a
    wrapped first line at 40 columns, `an_output_equal_to_a_line_of_the_block_stays`, and the zsh
    block of three lines. The wrapped joined form (a character, then a bare `\r`, with no space)
    is also what bash writes.
  - bash with `set enable-active-region off` writes the plain lines form; it matches with any
    prompt.
  - zsh with bracketed paste and the block `echo\necho two`: two echo rows, then the real blank
    line. `[Blank; n]` takes only the echo rows, so the real blank line stays.
  - bash blocks with an empty line and with an indented line match the bash form.
- The new tests fail without the code: the old code compares only the first line with the whole
  block. The exception is `a_c_mark_leaves_the_output_of_a_block_as_it_is`, which guards behavior
  that does not change.
- With a C mark, `echo_len` is not called, so the marks of zendo change nothing. A stale `sent`
  is never read: the C path sets `c_now`.
- Sizes: `output.rs` 281 lines and `echo.rs` 107; the functions are short. The commit message has
  the header, the body and no attribution. `/tmp/s4-check-t78a.log` is green.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
|---|----------|----------|------|---------|---------------|
| 1 | `src/session/echo.rs` `whole` / `Row::Line::shows` | Medium | TERM-78, TERM-27; AGENTS.md Defects | When the prompt does not end with a space (`PS1='~$'`, `\w>`, `%`), a single-line echo now stays in the result. The old `ends_with` removed it. Capture from bash 5.2.26 for `echo hi` with `PS1='~$'`: `\x1b[7mecho hi\x1b[27m\r~$echo hi\r\n\x1b[?2004l\rhi\r\n...`. readline redraws with `\r` and the prompt, so the row is `~$echo hi`. `whole` rejects it because `~$` does not end with whitespace. The wrapped check is true, but `"echo hi".ends_with("~$echo hi")` is false, so the result is `~$echo hi\nhi`. A block with such a prompt also keeps all of its 2n-1 echo rows: row n is `~$echo one`. Short commands are not affected, because readline then moves back with `\b` and reprints no prompt. TERM-78 makes no exception for the shape of the prompt. No test covers the stricter rule in either direction. The reason given for it (`tools` matched `ls`) does not apply to a sent command: the first row after `run` is always the echo, and the rule that every row of a form must match already guards the later rows. | On the row that holds the prompt, accept any text before the command, as `ends_with` did before. That row is row 0 of the lines form and the joined form, and row n-1 of the bash form. Keep `whole` for the continuation rows if needed. Add tests that use the `~$` capture, for a single line and for a block. |
| 2 | `src/session/echo.rs` `forms` (`vec![Row::Blank; block.len()]`) | Low | TERM-27 (the result is the output from the moment the command went into the shell) | zsh without bracketed paste (`unset zle_bracketed_paste`) gets the joined form. Its echo is one blank row. Capture: `e\becho && echo one && echo two\r\r\n\r\none\r\ntwo...`. For a block such as `echo\necho\necho x`, `[Blank; 3]` matches the echo row and two real blank lines of output, so those lines are lost. Bracketed zsh is not affected (see above). | Try `[Blank; n]` only when `sent` holds a newline (a pasted block); for the joined form, `[Blank]` is enough. Add a test from the capture above. |
| 3 | `src/session/output_tests.rs` | Low | AGENTS.md Tests (TDD; tests and requirements agree) | The wrapped check is wider now: visible text, then a bare `\r`, with no space needed. But `a_progress_row_that_is_not_the_end_of_the_command_stays` still feeds `50% \r100%`, which the old check also saw. No test covers a progress row without a space (`50%\r100%`), which is the case that the new check opens. | Add the row without a space to the progress test, or add a second test. |
| 4 | `docs/zendo/terminal/terminal-output.md` lines 86-89 | Low | Tests name requirements; spec references | The paragraph that names the tests of TERM-78 still lists only the four single-line tests. The eight new block tests are not named. | Add the new tests to the paragraph. This is a change of references only. |
| 5 | `Cargo.toml` | Low | AGENTS.md Commits ("Each commit shall increase the package version") | 38b26af5 does not change the version (still 0.165.118). The earlier commits of the branch do not change it either. | Raise the version under VERSION.md, at the latest before the pull request. |
| 6 | `src/session/echo.rs` `forms` | Low | TERM-78 | fish also uses bracketed paste, but the commit has no capture of a fish block, and fish is not installed here. If fish leaves one blank row for a block, as it does for a single line (`\x1b[K\r\x1b[39C\r\n`), then `[Blank; n]` can take real blank lines, and the fix of finding 2 does not cover that. | Capture a fish block and add a test. Until then, record the gap in the handoff. |
| 7 | `src/session/echo.rs` doc of `wrapped` | Low | Clarity | The example ``x\rdone` of `printf done`` is wrong: `printf done` never prints `x\r`. The edge also applies only when the first row is not the echo, because a single-line form reads only row 0. | Use an example that shows the edge, for example ``printf 'x\r'; echo done`` with no echo row, and say that the edge applies only when no echo row comes first. |
