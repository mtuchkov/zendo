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
    marks(&mut r, &[b"\x1b]133;A\x07$ \x1b]133;B\x07", b"echo hi; false\r\n", b"\x1b]133;C\x07\x1b[31mhi\x1b[0m\r\n", b"\x1b]133;D;1\x07\x1b]133;A\x07$ "]);
    let o = r.result().unwrap();
    assert_eq!((o.command.as_str(), o.exit, o.text.as_str(), o.done), ("echo hi; false", Some(1), "hi", true));
}

// TERM-26: a mark that comes in two reads, and the ESC \ end of a mark.
#[test]
fn a_mark_in_two_reads() {
    let mut r = Recorder::default();
    marks(&mut r, &[b"\x1b]133;B\x07ls\r\n\x1b]1", b"33;C\x1b\\a\r\nb\r\n\x1b]133;D;0", b"\x07"]);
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
    r.enter("$ echo plain");
    r.feed(b"echo plain\r\nplain\r\n$ ");
    assert!(r.waits());
    r.free();
    let o = r.result().unwrap();
    assert_eq!((o.command.as_str(), o.exit, o.text.as_str(), o.done), ("$ echo plain", None, "plain", true));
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
    assert_eq!(r.result().map(|o| (o.text, o.done)), Some(("second".to_string(), true)));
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
    r.run("echo hi; false");
    marks(&mut r, &[b"echo hi; false\r\nhi\r\n", &sh_prompt(1)]);
    let o = r.result().unwrap();
    assert_eq!((o.command.as_str(), o.exit, o.text.as_str(), o.done), ("echo hi; false", Some(1), "hi", true));
}

// TERM-27, TERM-75: with marks, a command that is quiet and starts no program (a loop of the
// shell) ends when the terminal is free and quiet; a D mark that comes later gives its exit code.
#[test]
fn marks_without_c_end_a_quiet_command_and_a_late_d_gives_the_exit_code() {
    let mut r = Recorder::default();
    r.feed(&sh_prompt(0));
    r.run("while :; do :; done; echo first");
    let t0 = r.waits_since().expect("the command waits");
    let ms = |n| t0 + Duration::from_millis(n);
    r.feed(b"while :; do :; done; echo first\r\nfirst\r\n");
    r.poll_free(false, ms(5), ms(10));
    r.poll_free(false, ms(5), ms(400));
    assert_eq!(r.result().map(|o| (o.text, o.exit, o.done)), Some(("first".into(), None, true)));
    r.feed(&sh_prompt(3));
    assert_eq!(r.result().map(|o| (o.text, o.exit)), Some(("first".into(), Some(3))));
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
    assert_eq!((o.command.as_str(), o.exit, o.text.as_str()), ("echo hi", Some(0), "hi"));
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
    assert_eq!((o.command.as_str(), o.exit, o.text.as_str()), ("echo hi", Some(0), "hi"));
}

// TERM-32: of a long output, the last 500 lines and the number of the lines dropped.
#[test]
fn a_long_output_keeps_the_last_lines() {
    let mut r = Recorder::default();
    let out: String = (1..=600).map(|n| format!("{n}\r\n")).collect();
    marks(&mut r, &[b"\x1b]133;B\x07seq 1 600\r\n\x1b]133;C\x07", out.as_bytes(), b"\x1b]133;D;0\x07"]);
    let o = r.result().unwrap();
    assert_eq!((o.dropped, o.text.lines().next(), o.text.lines().last()), (100, Some("101"), Some("600")));
}

// TERM-33: the text without ANSI codes: colors, OSC titles, carriage returns and backspaces.
#[test]
fn plain_text() {
    assert_eq!(plain(b"\x1b[1;32mok\x1b[0m\x1b]0;title\x07 done\r\n10%\r50%\r\nab\x08c"), "ok done\n50%\nac");
}

// TERM-27: a command wider than the terminal, in a readline shell without marks: readline ends the
// full row with a space and a carriage return, so the screen line of the echo holds only the tail
// of the command. The result keeps no part of the command line.
#[test]
fn a_wrapped_command_leaves_no_tail_in_the_result() {
    let mut r = Recorder::default();
    let command = format!("echo {}", "a".repeat(60));
    r.feed(b"$ ");
    r.run(&command);
    r.feed(format!("{} \r{}\r\n\x1b[?2004l\r{}\r\n$ ", &command[..40], &command[40..], "a".repeat(60)).as_bytes());
    r.free();
    let o = r.result().unwrap();
    assert_eq!((o.command.as_str(), o.text.as_str()), (command.as_str(), "a".repeat(60).as_str()));
}

// TERM-27: the first line of the output is not dropped when it only looks like the end of the command:
// no echo line, and the output `x` of `printf x`.
#[test]
fn an_output_equal_to_the_end_of_the_command_stays() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run("printf x");
    r.feed(b"x\r\n$ ");
    r.free();
    assert_eq!(r.result().unwrap().text, "x");
}

// TERM-27: the gate of the wrapped echo: no echo line, and a first row with a space and a bare
// carriage return (`50% \r100%`) whose text is not the end of the command: the line stays.
#[test]
fn a_progress_row_that_is_not_the_end_of_the_command_stays() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run("sleep 1");
    r.feed(b"50% \r100%\r\n$ ");
    r.free();
    assert_eq!(r.result().unwrap().text, "100%");
}

// TERM-27: the remaining edge of the rule: no echo line, a first row with a space and a bare
// carriage return, and the text after the last `\r` is the end of the command (`done` of
// `printf done`). The rule takes it for the tail of a wrapped echo and drops the line.
#[test]
fn a_progress_row_that_ends_like_the_command_is_dropped() {
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run("printf done");
    r.feed(b"x \rdone\r\n$ ");
    r.free();
    assert_eq!(r.result().unwrap().text, "");
}

// TERM-27: a command over 3 rows, and a redraw that comes in pieces: between the space and the
// carriage return, and between the carriage return and the tail.
#[test]
fn a_wrapped_command_over_three_rows_and_in_pieces() {
    let command = format!("echo {}", "b".repeat(90));
    let echo = format!("{} \r{} \r{}\r\n\x1b[?2004l\r{}\r\n$ ", &command[..40], &command[40..80], &command[80..], "b".repeat(90));
    let cut = [40, 41, 42, 82, 83].map(|n| n.min(echo.len()));
    let mut pieces = vec![&echo[..cut[0]]];
    pieces.extend(cut.windows(2).map(|w| &echo[w[0]..w[1]]));
    pieces.push(&echo[cut[4]..]);
    let mut r = Recorder::default();
    r.feed(b"$ ");
    r.run(&command);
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
    r.run("echo rc=$HOME");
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
    assert_eq!((o.command.as_str(), o.text.as_str(), o.exit, o.done), ("echo hi", "hi", None, true));
}

// TERM-74: an A mark while the command runs (the D mark got lost) ends the command with its
// output, and the exit code is unknown.
#[test]
fn an_a_mark_in_the_output_ends_the_command() {
    let mut r = Recorder::default();
    marks(&mut r, &[b"\x1b]133;B\x07ls\r\n\x1b]133;C\x07a\r\nb\r\n", b"\x1b]133;A\x07$ \x1b]133;B\x07"]);
    let o = r.result().unwrap();
    assert_eq!((o.command.as_str(), o.text.as_str(), o.exit, o.done), ("ls", "a\nb", None, true));
}

// TERM-74: a B mark while the command runs (a prompt with B only) ends the command too.
#[test]
fn a_b_mark_in_the_output_ends_the_command() {
    let mut r = Recorder::default();
    marks(&mut r, &[b"\x1b]133;B\x07ls\r\n\x1b]133;C\x07a\r\n", b"$ \x1b]133;B\x07"]);
    let o = r.result().unwrap();
    assert_eq!((o.text.as_str(), o.exit, o.done), ("a", None, true));
}
