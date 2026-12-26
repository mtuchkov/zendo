use super::{Recorder, plain};
use std::time::{Duration, Instant};

fn marks(r: &mut Recorder, chunks: &[&[u8]]) {
    chunks.iter().for_each(|c| r.feed(c));
}

// TERM-26, TERM-33: with marks, the result is the output between C and D, and the exit code of D;
// not the prompt, and no ANSI codes.
#[test]
fn marks_give_the_output_and_the_exit_code() {
    let mut r = Recorder::default();
    marks(
        &mut r,
        &[
            b"\x1b]133;A\x07$ \x1b]133;B\x07",
            b"echo hi; false\r\n",
            b"\x1b]133;C\x07\x1b[31mhi\x1b[0m\r\n",
            b"\x1b]133;D;1\x07\x1b]133;A\x07$ ",
        ],
    );
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.exit, o.text.as_str(), o.done),
        ("echo hi; false", Some(1), "hi", true)
    );
}

// TERM-26: a mark that comes in two reads, and the ESC \ end of a mark.
#[test]
fn a_mark_in_two_reads() {
    let mut r = Recorder::default();
    marks(
        &mut r,
        &[
            b"\x1b]133;B\x07ls\r\n\x1b]1",
            b"33;C\x1b\\a\r\nb\r\n\x1b]133;D;0",
            b"\x07",
        ],
    );
    assert_eq!(r.result().unwrap().text, "a\nb");
    assert_eq!(r.result().unwrap().exit, Some(0));
}

// TERM-30: while the command runs, the result is the output so far, not complete.
#[test]
fn a_command_that_runs_gives_what_it_printed() {
    let mut r = Recorder::default();
    marks(&mut r, &[b"\x1b]133;B\x07sleep\r\n\x1b]133;C\x07part\r\n"]);
    let o = r.result().unwrap();
    assert_eq!((o.text.as_str(), o.done), ("part", false));
}

// TERM-27: without marks, the result is from enter to the free terminal: no echo of the command,
// no prompt, and no exit code.
#[test]
fn without_marks_enter_to_free() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.key("$");
    r.enter("$ echo plain");
    r.feed(b"echo plain\r\nplain\r\n$ ");
    assert!(r.waits());
    r.free();
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.exit, o.text.as_str(), o.done),
        ("echo plain", None, "plain", true)
    );
}

// TERM-27, TERM-33: without marks, the prompt of a theme (oh-my-zsh) that does not end with `$ `
// is not a part of the command; only the first key after the prompt tells the prompt (issue #96).
#[test]
fn without_marks_the_command_has_no_prompt() {
    let mut r = Recorder::default();
    r.feed("➜  at-repo git:(x) ✗ ".as_bytes());
    r.key("➜  at-repo git:(x) ✗");
    r.key("➜  at-repo git:(x) ✗ e");
    r.enter("➜  at-repo git:(x) ✗ echo zendo-out; false");
    r.feed("echo zendo-out; false\r\nzendo-out\r\n➜  at-repo git:(x) ✗ ".as_bytes());
    r.free();
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.text.as_str()),
        ("echo zendo-out; false", "zendo-out")
    );
    // The next command: a new prompt, and an empty command line keeps the result.
    r.key("➜  at-repo git:(x) ✗");
    r.enter("➜  at-repo git:(x) ✗");
    r.feed("\r\n➜  at-repo git:(x) ✗ ".as_bytes());
    r.free();
    assert_eq!(r.result().unwrap().command, "echo zendo-out; false");
}

// TERM-27: a key while the command runs goes to the program, and does not tell the prompt.
#[test]
fn a_key_while_the_command_runs_is_not_the_prompt() {
    let mut r = Recorder::default();
    r.key("$");
    r.enter("$ cat");
    r.key("abc");
    r.feed(b"cat\r\n$ ");
    r.free();
    r.key("$ ");
    r.enter("$ ls");
    assert_eq!(r.result().unwrap().command, "ls");
}

// TERM-27, TERM-33: the first key of the next command comes while the free terminal is not quiet
// yet: the cursor line left of it is the new prompt, which can differ from the last one.
#[test]
fn a_key_in_the_quiet_time_after_the_prompt_tells_the_prompt() {
    let mut r = Recorder::default();
    r.key("➜ x ✗");
    r.enter("➜ x ✗ ls");
    r.feed("ls\r\nout\r\n➜ y ✗ ".as_bytes());
    let printed = Instant::now() + Duration::from_secs(1);
    r.poll_free(false, printed, printed);
    assert!(r.waits(), "free, and not quiet yet");
    r.key("➜ y ✗");
    r.poll_free(false, printed, printed + Duration::from_secs(1));
    assert!(!r.waits(), "free and quiet");
    r.key("➜ y ✗ g");
    r.enter("➜ y ✗ git status");
    assert_eq!(r.result().unwrap().command, "git status");
}

// TERM-27, TERM-33: up and enter before the free terminal is known: the key went ahead of the
// prompt, so the prompt of the last command goes, and the recalled command gives its result.
#[test]
fn up_and_enter_before_the_free_terminal_keep_the_recalled_command() {
    let mut r = Recorder::default();
    r.key("$");
    r.enter("$ ls");
    r.feed(b"ls\r\nout\r\n$ ");
    r.key("$");
    r.free();
    r.key("$ ls");
    r.enter("$ ls");
    r.feed(b"ls\r\nnew\r\n$ ");
    r.free();
    let o = r.result().unwrap();
    assert_eq!((o.command.as_str(), o.text.as_str()), ("ls", "new"));
}

// TERM-27, TERM-33: keys typed ahead while a command runs show after the next prompt: they are not
// a part of the prompt.
#[test]
fn keys_typed_ahead_are_not_the_prompt() {
    let mut r = Recorder::default();
    r.key("$");
    r.enter("$ sleep 1");
    r.key("");
    r.key("g");
    r.feed(b"gi\r\n$ gi");
    r.free();
    r.key("$ gi");
    r.enter("$ git status");
    assert_eq!(r.result().unwrap().command, "git status");
}

// TERM-33: a prompt that starts with spaces, as the second line of a prompt of two lines.
#[test]
fn a_prompt_with_leading_spaces_goes() {
    let mut r = Recorder::default();
    r.key("  >");
    r.enter("  > ls");
    assert_eq!(r.result().unwrap().command, "ls");
}

// TERM-78, TERM-33: a typed command that holds `$ ` is the whole command for the echo check: a
// first output line that ends like the text after its `$ ` stays.
#[test]
fn a_typed_command_with_a_dollar_keeps_its_output() {
    let mut r = Recorder::default();
    r.key("$");
    r.enter(r#"$ echo "a b'" # $ b'"#);
    r.feed(b"a b'\r\n$ ");
    r.free();
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.text.as_str()),
        (r#"echo "a b'" # $ b'"#, "a b'")
    );
}

// TERM-27: a command that is quiet for a long time (`sleep 1; echo first`) ends only when the
// terminal is free and quiet: the output that the shell prints just after the free terminal counts.
#[test]
fn without_marks_the_quiet_time_starts_at_the_free_terminal() {
    let mut r = Recorder::default();
    r.enter("sleep 1; echo first");
    // The times count from the enter: a loaded machine can pass a while before it.
    let t0 = r.waits_since().expect("the command waits");
    let ms = |n| t0 + Duration::from_millis(n);
    r.feed(b"sleep 1; echo first\r\n");
    r.poll_free(false, ms(5), ms(10));
    r.poll_free(true, ms(5), ms(500));
    // `sleep` ended: the terminal is free, and its last output is 1 s old.
    r.poll_free(false, ms(5), ms(1000));
    assert!(r.waits(), "the shell did not print the rest yet");
    r.feed(b"first\r\n# ");
    r.poll_free(false, ms(1002), ms(1100));
    assert!(r.waits(), "not quiet for long enough");
    r.poll_free(false, ms(1002), ms(1400));
    let o = r.result().unwrap();
    assert_eq!((o.text.as_str(), o.done), ("first", true));
}

// TERM-27: a command that prints and ends at once ends after the quiet time, and a busy terminal
// does not end it.
#[test]
fn without_marks_a_free_quiet_terminal_ends_the_command() {
    let mut r = Recorder::default();
    r.enter("echo second");
    let t0 = r.waits_since().expect("the command waits");
    let ms = |n| t0 + Duration::from_millis(n);
    r.feed(b"echo second\r\nsecond\r\n# ");
    r.poll_free(true, ms(5), ms(400));
    assert!(r.waits(), "busy");
    r.poll_free(false, ms(5), ms(410));
    r.poll_free(false, ms(5), ms(720));
    assert_eq!(
        r.result().map(|o| (o.text, o.done)),
        Some(("second".to_string(), true))
    );
}

/// The prompt of `sh` with the marks of zendo: the end of the last command, then A and B (TERM-34).
fn sh_prompt(code: i32) -> Vec<u8> {
    format!("\x1b]133;D;{code}\x07\x1b]133;A\x07# \x1b]133;B\x07").into_bytes()
}

// TERM-26, TERM-34: `sh` sends no C mark: the output starts at enter, and D gives the end and the
// exit code. A command that zendo puts in.
#[test]
fn marks_without_c_start_the_output_at_enter() {
    let mut r = Recorder::default();
    r.feed(&sh_prompt(0));
    r.run("echo hi; false", "echo hi; false");
    marks(&mut r, &[b"echo hi; false\r\nhi\r\n", &sh_prompt(1)]);
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.exit, o.text.as_str(), o.done),
        ("echo hi; false", Some(1), "hi", true)
    );
}

// TERM-27, TERM-75: with marks, a command that is quiet and starts no program (a loop of the
// shell) ends when the terminal is free and quiet; a D mark that comes later gives its exit code.
#[test]
fn marks_without_c_end_a_quiet_command_and_a_late_d_gives_the_exit_code() {
    let mut r = Recorder::default();
    r.feed(&sh_prompt(0));
    r.run(
        "while :; do :; done; echo first",
        "while :; do :; done; echo first",
    );
    let t0 = r.waits_since().expect("the command waits");
    let ms = |n| t0 + Duration::from_millis(n);
    r.feed(b"while :; do :; done; echo first\r\nfirst\r\n");
    r.poll_free(false, ms(5), ms(10));
    r.poll_free(false, ms(5), ms(400));
    assert_eq!(
        r.result().map(|o| (o.text, o.exit, o.done)),
        Some(("first".into(), None, true))
    );
    r.feed(&sh_prompt(3));
    assert_eq!(
        r.result().map(|o| (o.text, o.exit)),
        Some(("first".into(), Some(3)))
    );
}

// TERM-27, TERM-34: the user types the command; the command is the text after the B mark, without
// the prompt. An empty command line keeps the last result.
#[test]
fn marks_without_c_take_the_typed_command() {
    let mut r = Recorder::default();
    marks(&mut r, &[&sh_prompt(0), b"echo hi"]);
    r.enter("# echo hi");
    marks(&mut r, &[b"\r\nhi\r\n", &sh_prompt(0)]);
    r.enter("# ");
    marks(&mut r, &[b"\r\n", &sh_prompt(0)]);
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.exit, o.text.as_str()),
        ("echo hi", Some(0), "hi")
    );
}

// TERM-26: bash, the first command after the start: the C mark comes after enter, and the output
// starts at C.
#[test]
fn a_c_mark_after_enter_starts_the_output_again() {
    let mut r = Recorder::default();
    marks(&mut r, &[b"\x1b]133;A\x07$ \x1b]133;B\x07", b"echo hi"]);
    r.enter("$ echo hi");
    marks(&mut r, &[b"\r\n\x1b]133;C\x07hi\r\n\x1b]133;D;0\x07"]);
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.exit, o.text.as_str()),
        ("echo hi", Some(0), "hi")
    );
}

// TERM-32: of a long output, the last 500 lines and the number of the lines dropped.
#[test]
fn a_long_output_keeps_the_last_lines() {
    let mut r = Recorder::default();
    let out: String = (1..=600).map(|n| format!("{n}\r\n")).collect();
    marks(
        &mut r,
        &[
            b"\x1b]133;B\x07seq 1 600\r\n\x1b]133;C\x07",
            out.as_bytes(),
            b"\x1b]133;D;0\x07",
        ],
    );
    let o = r.result().unwrap();
    assert_eq!(
        (o.dropped, o.text.lines().next(), o.text.lines().last()),
        (100, Some("101"), Some("600"))
    );
}

// TERM-33: the text without ANSI codes: colors, OSC titles, carriage returns and backspaces.
#[test]
fn plain_text() {
    assert_eq!(
        plain(b"\x1b[1;32mok\x1b[0m\x1b]0;title\x07 done\r\n10%\r50%\r\nab\x08c"),
        "ok done\n50%\nac"
    );
}

// TERM-27, TERM-78: a command wider than the terminal, in a readline shell without marks: readline
// ends the full row with a space and a carriage return, so the screen line of the echo holds only
// the tail of the command. The result keeps no part of the command line.
#[test]
fn a_wrapped_command_leaves_no_tail_in_the_result() {
    let mut r = Recorder::default();
    let command = format!("echo {}", "a".repeat(60));
    r.feed(b"$ ");
    r.run(&command, &command);
    r.feed(
        format!(
            "{} \r{}\r\n\x1b[?2004l\r{}\r\n$ ",
            &command[..40],
            &command[40..],
            "a".repeat(60)
        )
        .as_bytes(),
    );
    r.free();
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.text.as_str()),
        (command.as_str(), "a".repeat(60).as_str())
    );
}

// TERM-27, TERM-78: the first line of the output is not dropped when it only looks like the end of
// the command: no echo line, and the output `x` of `printf x`.
#[test]
fn an_output_equal_to_the_end_of_the_command_stays() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run("printf x", "printf x");
    r.feed(b"x\r\n$ ");
    r.free();
    assert_eq!(r.result().unwrap().text, "x");
}

// TERM-27, TERM-78: the gate of the wrapped echo: no echo line, and a first row with a space and a
// bare carriage return (`50% \r100%`) whose text is not the end of the command: the line stays.
#[test]
fn a_progress_row_that_is_not_the_end_of_the_command_stays() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run("sleep 1", "sleep 1");
    r.feed(b"50% \r100%\r\n$ ");
    r.free();
    assert_eq!(r.result().unwrap().text, "100%");
}

// TERM-27, TERM-78: a command over 3 rows, and a redraw that comes in pieces: between the space and
// the carriage return, and between the carriage return and the tail.
#[test]
fn a_wrapped_command_over_three_rows_and_in_pieces() {
    let command = format!("echo {}", "b".repeat(90));
    let echo = format!(
        "{} \r{} \r{}\r\n\x1b[?2004l\r{}\r\n$ ",
        &command[..40],
        &command[40..80],
        &command[80..],
        "b".repeat(90)
    );
    let cut = [40, 41, 42, 82, 83].map(|n| n.min(echo.len()));
    let mut pieces = vec![&echo[..cut[0]]];
    pieces.extend(cut.windows(2).map(|w| &echo[w[0]..w[1]]));
    pieces.push(&echo[cut[4]..]);
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run(&command, &command);
    // The result is read after each piece: a half-fed wrap runs and is not done; the whole wrap
    // gives the output only.
    pieces.iter().for_each(|p| {
        r.feed(p.as_bytes());
        assert!(!r.result().unwrap().done);
    });
    r.free();
    assert_eq!(r.result().unwrap().text, "b".repeat(90));
}

// TERM-27: fish without marks redraws its line and ends its prompt with a carriage return; the
// output stays, and only the prompt goes.
#[test]
fn fish_without_marks_keeps_the_output() {
    let mut r = Recorder::default();
    r.feed(b"PROMPT> ");
    r.run("echo rc=$HOME", "echo rc=$HOME");
    r.feed(b"\x1b[K\r\x1b[39C\r\n\x1b[30m\x1b(B\x1b[m\x1b[?2004l\x1b]0;echo rc=$HOME /h/c/zendo\x07\x1b[30m\x1b(B\x1b[m\rrc=/tmp/fh\r\n");
    r.feed("\x1b[2m\u{23ce}\x1b(B\x1b[m      \r\u{23ce} \r\x1b[K\x1b[?2004h\x1b]0;/h/c/zendo\x07\x1b[30m\x1b(B\x1b[mPROMPT> \x1b[K\r\x1b[8C".as_bytes());
    r.free();
    let o = r.result().unwrap();
    assert_eq!((o.text.as_str(), o.exit), ("rc=/tmp/fh", None));
}

/// Feed `bytes`, then a free terminal that is quiet for longer than the quiet time.
fn quiet_end(r: &mut Recorder, bytes: &[u8]) {
    let t0 = Instant::now();
    r.feed(bytes);
    r.poll_free(false, t0, t0 + Duration::from_millis(1));
    r.poll_free(false, t0, t0 + Duration::from_millis(400));
}

// TERM-27, TERM-76: vte.sh sends C from preexec, and a prompt of the user (oh-my-zsh) dropped D:
// the free quiet terminal ends the command, without the prompt.
#[test]
fn a_c_mark_without_d_ends_when_the_terminal_is_quiet() {
    let mut r = Recorder::default();
    r.feed(b"PROMPT> echo hi");
    r.enter("PROMPT> echo hi");
    quiet_end(&mut r, b"\r\n\x1b]133;C\x1b\\\rhi\r\nPROMPT> ");
    let o = r.result().unwrap();
    assert_eq!((o.text.as_str(), o.exit, o.done), ("hi", None, true));
}

// TERM-27: a prompt with B and no C or D: the free quiet terminal ends the command.
#[test]
fn a_b_mark_without_c_ends_when_the_terminal_is_quiet() {
    let mut r = Recorder::default();
    r.feed(b"$ \x1b]133;B\x07echo hi");
    r.enter("$ echo hi");
    quiet_end(&mut r, b"\r\nhi\r\n$ ");
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.text.as_str(), o.exit, o.done),
        ("echo hi", "hi", None, true)
    );
}

// TERM-74: an A mark while the command runs (the D mark got lost) ends the command with its
// output, and the exit code is unknown.
#[test]
fn an_a_mark_in_the_output_ends_the_command() {
    let mut r = Recorder::default();
    marks(
        &mut r,
        &[
            b"\x1b]133;B\x07ls\r\n\x1b]133;C\x07a\r\nb\r\n",
            b"\x1b]133;A\x07$ \x1b]133;B\x07",
        ],
    );
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.text.as_str(), o.exit, o.done),
        ("ls", "a\nb", None, true)
    );
}

// TERM-74: a B mark while the command runs (a prompt with B only) ends the command too.
#[test]
fn a_b_mark_in_the_output_ends_the_command() {
    let mut r = Recorder::default();
    marks(
        &mut r,
        &[
            b"\x1b]133;B\x07ls\r\n\x1b]133;C\x07a\r\n",
            b"$ \x1b]133;B\x07",
        ],
    );
    let o = r.result().unwrap();
    assert_eq!((o.text.as_str(), o.exit, o.done), ("a", None, true));
}

/// Run `block` in a shell without marks as `sent`, feed the bytes of the shell after it, and end the
/// command on the free terminal: the text of the result.
fn block_result((block, sent): (&str, &str), bytes: &str) -> String {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run(block, sent);
    r.feed(bytes.as_bytes());
    r.free();
    r.result().unwrap().text
}

// TERM-27, TERM-78: a block of three lines with bracketed paste, in bash 5.2 without marks: bash
// paints the pasted lines in reverse video, goes up and paints the block again after the prompt. The
// bytes are a capture of bash 5.2.26 at 80 columns. The result keeps no line of the echo.
#[test]
fn a_block_of_three_lines_with_bracketed_paste_leaves_no_echo() {
    let bytes = "\x1b[7mecho one\x1b[27m\r\n\r\x1b[7mecho two\x1b[27m\r\n\r\x1b[7mecho three\x1b[27m\x1b[A\x1b[A\r$ echo one\r\n\recho two\r\n\recho three\r\n\x1b[?2004l\rone\r\ntwo\r\nthree\r\n\x1b[?2004h$ ";
    assert_eq!(
        block_result(
            (
                "echo one\necho two\necho three",
                "echo one\necho two\necho three"
            ),
            bytes
        ),
        "one\ntwo\nthree"
    );
}

// TERM-27, TERM-78: a block of two lines with bracketed paste whose first line wraps, in bash 5.2:
// the first paint keeps only the tail of the wrapped line, the second paint the whole line. The
// bytes are a capture of bash 5.2.26 at 40 columns.
#[test]
fn a_block_with_a_wrapped_line_with_bracketed_paste_leaves_no_echo() {
    let (a7, a33, a40) = ("a".repeat(7), "a".repeat(33), "a".repeat(40));
    let bytes = format!(
        "\x1b[7mecho {a33}\x1b[27m\x1b[7ma\x1b[27m\r\x1b[7m{a7}\x1b[27m\r\n\r\x1b[7mecho two\x1b[27m\x1b[A\x1b[A\r$ echo {a40}\r\n\recho two\r\n\x1b[?2004l\r{a40}\r\ntwo\r\n\x1b[?2004h$ "
    );
    let block = format!("echo {a40}\necho two");
    assert_eq!(
        block_result((&block, &block), &bytes),
        format!("{a40}\ntwo")
    );
}

// TERM-27, TERM-78: a block of three lines with bracketed paste in zsh 5.9: zsh ends each row of
// its echo with a carriage return, so each line of the echo is an empty line in the text. The bytes
// are a capture of zsh 5.9 (`zsh -f`) at 80 columns.
#[test]
fn a_block_of_three_lines_in_zsh_leaves_no_empty_lines() {
    let redraw = |s: &str| {
        s.chars()
            .map(|c| format!("\x1b[27m{c}"))
            .collect::<String>()
    };
    let bytes = format!(
        "\x1b[7mecho one\x1b[27m\r\r\n\x1b[7mecho two\x1b[27m\x1b[K\r\r\n\x1b[7mecho three\x1b[27m\x1b[K\x1b[A\x1b[A\x1b[8D{}\x1b[1B\r{}\x1b[1B\r{}\x1b[?2004l\r\r\none\r\ntwo\r\nthree\r\n\x1b[1m\x1b[7m%\x1b[27m\x1b[1m\x1b[0m{}\r \r\r\x1b[0m\x1b[27m\x1b[24m\x1b[J$ \x1b[K\x1b[?2004h",
        redraw("echo one"),
        redraw("echo two"),
        redraw("echo three"),
        " ".repeat(79)
    );
    assert_eq!(
        block_result(
            (
                "echo one\necho two\necho three",
                "echo one\necho two\necho three"
            ),
            &bytes
        ),
        "one\ntwo\nthree"
    );
}

// TERM-27, TERM-78: a block of three lines without bracketed paste: the shell gets the joined form
// `a && b && c`, and the recorder holds the lines. The bytes are a capture of bash 5.2.26 for the
// typed joined form.
#[test]
fn a_joined_block_of_three_lines_leaves_no_echo() {
    let bytes =
        "echo one && echo two && echo three\r\n\x1b[?2004l\rone\r\ntwo\r\nthree\r\n\x1b[?2004h$ ";
    assert_eq!(
        block_result(
            (
                "echo one\necho two\necho three",
                "echo one && echo two && echo three"
            ),
            bytes
        ),
        "one\ntwo\nthree"
    );
}

// TERM-27, TERM-78: a joined block of two lines that wraps: bash 5.2 writes the first character of
// the next row and a bare carriage return, with no space before it, and paints the row again. The
// bytes are a capture of bash 5.2.26 at 40 columns.
#[test]
fn a_wrapped_joined_block_leaves_no_echo() {
    let (a7, a34, a40) = ("a".repeat(7), "a".repeat(34), "a".repeat(40));
    let bytes =
        format!("echo {a34}\r{a7} && echo two\r\n\x1b[?2004l\r{a40}\r\ntwo\r\n\x1b[?2004h$ ");
    let (block, sent) = (
        format!("echo {a40}\necho two"),
        format!("echo {a40} && echo two"),
    );
    assert_eq!(block_result((&block, &sent), &bytes), format!("{a40}\ntwo"));
}

// TERM-27, TERM-78: a line of output equal to the last line of the block, just after the echo,
// stays: only the rows that the echo of bash 5.2 paints go. The bytes follow the capture of bash
// 5.2.26 for a block of two lines.
#[test]
fn an_output_equal_to_a_line_of_the_block_stays() {
    let bytes = "\x1b[7mecho 'echo b'\x1b[27m\r\n\r\x1b[7mecho b\x1b[27m\x1b[A\r$ echo 'echo b'\r\n\recho b\r\n\x1b[?2004l\recho b\r\nb\r\n\x1b[?2004h$ ";
    assert_eq!(
        block_result(("echo 'echo b'\necho b", "echo 'echo b'\necho b"), bytes),
        "echo b\nb"
    );
}

// TERM-26, TERM-78: `sh` with marks and no C mark gets the joined form of a block: the output starts
// at enter, and the echo of the joined form goes. The bytes are built from the echo of a terminal in
// cooked mode, as `dash` has no line editor.
#[test]
fn marks_without_c_leave_no_echo_of_a_block() {
    let mut r = Recorder::default();
    r.feed(&sh_prompt(0));
    r.run("echo one\necho two", "echo one && echo two");
    marks(
        &mut r,
        &[b"echo one && echo two\r\none\r\ntwo\r\n", &sh_prompt(0)],
    );
    let o = r.result().unwrap();
    assert_eq!(
        (o.command.as_str(), o.exit, o.text.as_str()),
        ("echo one\necho two", Some(0), "one\ntwo")
    );
}

// TERM-26, TERM-78: with a C mark the output starts at C, and the echo of the block before it is not
// read: nothing changes there.
#[test]
fn a_c_mark_leaves_the_output_of_a_block_as_it_is() {
    let mut r = Recorder::default();
    r.feed(b"\x1b]133;A\x07$ \x1b]133;B\x07");
    r.run("echo one\necho two", "echo one\necho two");
    marks(&mut r, &[b"\x1b[7mecho one\x1b[27m\r\n\r\x1b[7mecho two\x1b[27m\x1b[A\r$ echo one\r\n\recho two\r\n", b"\x1b]133;C\x07one\r\ntwo\r\n\x1b]133;D;0\x07\x1b]133;A\x07$ "]);
    let o = r.result().unwrap();
    assert_eq!((o.exit, o.text.as_str()), (Some(0), "one\ntwo"));
}

// TERM-27, TERM-78: a prompt that does not end with a space (`PS1='~$'`): bash 5.2 paints the
// pasted command, then a carriage return, the prompt and the command again, so the row of the echo
// is `~$echo hi`. The bytes are a capture of bash 5.2.26.
#[test]
fn a_prompt_with_no_space_leaves_no_echo() {
    let mut r = Recorder::default();
    r.feed(b"~$");
    r.run("echo hi", "echo hi");
    r.feed(b"\x1b[7mecho hi\x1b[27m\r~$echo hi\r\n\x1b[?2004l\rhi\r\n\x1b[?2004h~$");
    r.free();
    assert_eq!(r.result().unwrap().text, "hi");
}

// TERM-27, TERM-78: a block of two lines with bracketed paste after the prompt `~$`: the row of the
// second paint that holds the prompt is `~$echo one`. The bytes are a capture of bash 5.2.26.
#[test]
fn a_block_after_a_prompt_with_no_space_leaves_no_echo() {
    let mut r = Recorder::default();
    r.feed(b"~$");
    r.run("echo one\necho two", "echo one\necho two");
    r.feed(b"\x1b[7mecho one\x1b[27m\r\n\r\x1b[7mecho two\x1b[27m\x1b[A\r~$echo one\r\n\recho two\r\n\x1b[?2004l\rone\r\ntwo\r\n\x1b[?2004h~$");
    r.free();
    assert_eq!(r.result().unwrap().text, "one\ntwo");
}

// TERM-27, TERM-78: zsh without bracketed paste gets the joined form, and its echo is one empty
// row: the empty lines that the block prints stay. The bytes are a capture of zsh 5.9 (`zsh -f`,
// `unset zle_bracketed_paste`).
#[test]
fn the_empty_lines_of_a_joined_block_in_zsh_stay() {
    let bytes = format!(
        "e\x08echo && echo && echo x\r\r\n\r\n\r\nx\r\n\x1b[1m\x1b[7m%\x1b[27m\x1b[1m\x1b[0m{}\r \r\r\x1b[0m\x1b[27m\x1b[24m\x1b[J$ \x1b[K",
        " ".repeat(79)
    );
    assert_eq!(
        block_result(("echo\necho\necho x", "echo && echo && echo x"), &bytes),
        "\n\nx"
    );
}

// TERM-27, TERM-78: the gate of the wrapped echo without a space: no echo line, and a first row with
// a bare carriage return after text (`50%\r100%`) whose text is not the end of the command: the line
// stays.
#[test]
fn a_progress_row_with_no_space_that_is_not_the_end_of_the_command_stays() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run("sleep 1", "sleep 1");
    r.feed(b"50%\r100%\r\n$ ");
    r.free();
    assert_eq!(r.result().unwrap().text, "100%");
}

/// The command of the macOS probe of #216 with the test folder at `dir`: 144 columns with the
/// link path `/var/folders/…`, 152 with the real path `/private/var/folders/…`.
fn probe_216_command(dir: &str) -> String {
    format!(
        "sh -c 'until [ -e {dir}/T/zendo-ui-out-again-6200852462175836726/go ]; do sleep 0.01; done'; echo first"
    )
}

// TERM-27, TERM-78: bash 3.2.57 (`/bin/sh` of macOS, no bracketed paste) wraps the echo of a
// command of 144 columns after the prompt `sh-3.2$ ` at 80 columns with a space and a bare
// carriage return; the rule before #373 kept the second row, with `echo first` (#216, the macOS
// run 49033008935). The bytes are a capture of the macOS probe of #216 (run 51221874464), the
// same in each of its runs.
#[test]
fn a_command_wrapped_by_bash_3_2_leaves_no_tail_in_the_result() {
    let command = probe_216_command("/var/folders/kl/lhh6k5f533nfshpqxfwsbm7r0000gn");
    let (row, rest) = command.split_at(72);
    let mut r = Recorder::default();
    r.feed(b"sh-3.2$ ");
    r.run(&command, &command);
    r.feed(format!("{row} \r{rest}\r\nfirst\r\nsh-3.2$ ").as_bytes());
    r.free();
    assert_eq!(r.result().unwrap().text, "first");
}

// TERM-27, TERM-78: a command that ends at the last column of its second row: bash 3.2.57 writes
// a space and a bare carriage return at each full row, goes up, right 79 columns, clears the row
// and writes the last character again; the rule before #373 kept the line `t`. The bytes are a
// capture of the macOS probe of #216 (run 51216476152, the same in each of its runs), which read
// the echo in pieces of 1 to 30 bytes: the bytes come here one at a time.
#[test]
fn a_command_that_fills_its_rows_in_bash_3_2_leaves_no_tail() {
    let command = probe_216_command("/private/var/folders/kl/lhh6k5f533nfshpqxfwsbm7r0000gn");
    let (row, rest) = command.split_at(72);
    let echo = format!(
        "{row} \r{rest} \r\x1b[A{}\x1b[Kt\r\nfirst\r\nsh-3.2$ ",
        "\x1b[C".repeat(79)
    );
    let mut r = Recorder::default();
    r.feed(b"sh-3.2$ ");
    r.run(&command, &command);
    echo.as_bytes().iter().for_each(|b| r.feed(&[*b]));
    r.free();
    assert_eq!(r.result().unwrap().text, "first");
}
