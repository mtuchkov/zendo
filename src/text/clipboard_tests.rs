//! The tools of the clipboard of the system, with the program of the test as the tool.
use super::{ended_within, spawn, took_within};
use crate::testing::waits;
use std::io::{self, IsTerminal, Read};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{env, thread};

/// The test that `a_tool_that_does_not_end_fails_after_its_bound` runs as its tool.
const READS_ITS_INPUT: &str = "text::clipboard::tests::a_tool_reads_its_input_to_its_end";

/// The test that `a_large_text_to_a_tool_that_reads_no_more_fails_after_its_bound` runs as its
/// tool.
const READS_ONE_BYTE: &str = "text::clipboard::tests::a_tool_reads_one_byte_and_waits";

// FAIL-1, COMMAND-8: a tool of the clipboard that does not end counts as failed after its bound,
// and is stopped, so the next tool and the next copy do not wait for it. The tool is the program
// of this test, which runs the test that reads its input to its end; this test holds the input
// open, so the tool does not end. The test does not sleep.
#[test]
fn a_tool_that_does_not_end_fails_after_its_bound() {
    let exe = env::current_exe().expect("the program of the test");
    let tool = exe.to_str().expect("a path of text");
    let mut child =
        spawn(tool, &[READS_ITS_INPUT, "--exact", "--ignored"]).expect("the tool starts");
    let input = child.stdin.take();
    let ended = ended_within(&mut child, Duration::from_millis(100));
    drop(input);
    assert!(!ended, "a tool that does not end counts as failed");
    let status = child.try_wait().expect("the status of the tool");
    assert!(status.is_some(), "the tool is stopped");
}

// FAIL-1, COMMAND-8: a tool that ends well within the bound took the text. The tool is the program
// of this test, which lists its tests and ends.
#[test]
fn a_tool_that_ends_well_took_the_text() {
    let exe = env::current_exe().expect("the program of the test");
    let tool = exe.to_str().expect("a path of text");
    let mut child = spawn(tool, &["--list"]).expect("the tool starts");
    drop(child.stdin.take());
    assert!(ended_within(&mut child, waits::WITHIN));
}

// FAIL-1, COMMAND-8: a text larger than the buffer of a pipe goes to a tool that reads one byte of
// it and then waits: the text goes to the tool on a thread of its own, so the wait for the tool
// keeps its bound, and the copy counts as failed. The test does not sleep.
#[test]
fn a_large_text_to_a_tool_that_reads_no_more_fails_after_its_bound() {
    let exe = env::current_exe().expect("the program of the test");
    let tool = exe.to_str().expect("a path of text").to_owned();
    let (told, took) = mpsc::channel();
    thread::spawn(move || {
        let text = "a".repeat(256 * 1024);
        let args = [READS_ONE_BYTE, "--exact", "--ignored"];
        let took = took_within(&text, &tool, &args, Duration::from_millis(100));
        told.send(took).expect("the test waits for the copy");
    });
    let took = took.recv_timeout(waits::WITHIN);
    let took = took.expect("the copy waited past its bound for a tool that reads no more");
    assert!(!took, "a tool that reads no more counts as failed");
}

// The tool of `a_tool_that_does_not_end_fails_after_its_bound`: it reads its input to its end. Only
// that test runs it, with `--ignored`: a run of the tests does not read the input of its process.
#[test]
#[ignore = "the tool of a_tool_that_does_not_end_fails_after_its_bound"]
fn a_tool_reads_its_input_to_its_end() {
    let input = io::stdin();
    if started_as_the_tool(READS_ITS_INPUT) && !input.is_terminal() {
        let _ = io::read_to_string(input);
    }
}

// The tool of `a_large_text_to_a_tool_that_reads_no_more_fails_after_its_bound`: it reads one byte
// of its input, then waits until the test stops it. Only that test runs it, with `--ignored`; with
// an empty input it ends at once.
#[test]
#[ignore = "the tool of a_large_text_to_a_tool_that_reads_no_more_fails_after_its_bound"]
fn a_tool_reads_one_byte_and_waits() {
    let (mut input, mut byte) = (io::stdin(), [0u8; 1]);
    let tool = started_as_the_tool(READS_ONE_BYTE) && !input.is_terminal();
    if tool && input.read(&mut byte).is_ok_and(|n| n == 1) {
        // Its test stops it at its bound of 100 ms; where a defect keeps it, it ends by itself.
        let end = Instant::now() + 2 * waits::WITHIN;
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            thread::park_timeout(left);
        }
    }
}

/// Whether the test that runs is the tool `name` that its test started: that test gives the full
/// name of the tool to the program, and a run of all the ignored tests gives none, so a helper does
/// nothing there.
fn started_as_the_tool(name: &str) -> bool {
    env::args().any(|arg| arg == name)
}
