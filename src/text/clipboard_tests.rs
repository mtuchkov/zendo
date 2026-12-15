//! The tools of the clipboard of the system, with the program of the test as the tool.
use super::{ended_within, spawn};
use crate::testing::waits;
use std::env;
use std::io::{self, IsTerminal};
use std::time::Duration;

/// The test that `a_tool_that_does_not_end_fails_after_its_bound` runs as its tool.
const READS_ITS_INPUT: &str = "text::clipboard::tests::a_tool_reads_its_input_to_its_end";

// FAIL-1, COMMAND-8: a tool of the clipboard that does not end counts as failed after its bound,
// and is stopped, so the next tool and the next copy do not wait for it. The tool is the program
// of this test, which runs the test that reads its input to its end; this test holds the input
// open, so the tool does not end. The test does not sleep.
#[test]
fn a_tool_that_does_not_end_fails_after_its_bound() {
    let exe = env::current_exe().expect("the program of the test");
    let tool = exe.to_str().expect("a path of text");
    let mut child = spawn(tool, &[READS_ITS_INPUT, "--exact"]).expect("the tool starts");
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

// The tool of `a_tool_that_does_not_end_fails_after_its_bound`: it reads its input to its end. In a
// run of the tests its input is empty, or a terminal that it does not read, and it ends at once.
#[test]
fn a_tool_reads_its_input_to_its_end() {
    let input = io::stdin();
    if !input.is_terminal() {
        let _ = io::read_to_string(input);
    }
}
