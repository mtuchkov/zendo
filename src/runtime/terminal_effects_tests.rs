//! The commands of the loop, with a buffer in the place of the terminal.
use tokio::sync::mpsc::unbounded_channel;

use super::run_to;
use crate::core::app::{Cmd, Msg, Own, SafeCmd};
use crate::runtime::Executor;
use crate::runtime::perform::Context;
use crate::core::{attention, copies, fonts, pointer, status};
use crate::text::select::{Region, Selection};
use ratatui::layout::Rect;
use crate::testing::waits;
use std::fs;
use std::path::{Path, PathBuf};
use tokio::time;

/// Answers with the command that came to a thread of the executor.
fn names(command: Cmd, _: &Context) -> Vec<Msg> {
    vec![Msg::Wrote { file: Own::State, failure: Some(format!("{command:?}")) }]
}

/// The one tool of the clipboard of a test: no such program, so the copy answers its failure.
const NO_TOOLS: [(&str, &[&str]); 1] = [("zendo-no-such-copy-tool", &[])];

/// The context of a test: no tool of the clipboard of the system takes a copy.
fn context() -> Context {
    Context { copy_tools: &NO_TOOLS, ..Context::default() }
}

fn silent() -> bool {
    false
}

// ASYNC-2: the loop is the one writer of the terminal. The sequence of a copy, an escape
// sequence and the bell are written when the loop gives the commands of a step, before its
// next frame; only the tool of the system for the copy runs away from it, on the worker of the
// copies.
#[tokio::test]
async fn the_loop_writes_the_copy_and_the_bell_to_the_terminal_itself() {
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(names, context(), results);
    let mut terminal: Vec<u8> = Vec::new();
    run_to(&executor, vec![Cmd::Safe(SafeCmd::Fonts(fonts::SafeCmd::Escape("\x1b[1m".into()))), Cmd::Copies(copies::Cmd::Copy("hello world".into())), Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring))], &mut terminal, silent);
    assert_eq!(String::from_utf8_lossy(&terminal), "\x1b[1m\x1b]52;c;aGVsbG8gd29ybGQ=\x07\x07", "written before `run_to` returns");
    let answer = time::timeout(waits::WITHIN, answers.recv()).await;
    assert!(matches!(&answer, Ok(Some(Msg::Copies(copies::Msg::Failed { tools }))) if *tools == ["zendo-no-such-copy-tool"]), "the worker of the copies gets the copy: {answer:?}");
    drop(executor);
    assert!(answers.try_recv().is_err(), "no other command went to the executor");
    // Where zendo plays the sound itself, no bell goes to the terminal (ATTN-12).
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(names, context(), results);
    let mut terminal: Vec<u8> = Vec::new();
    run_to(&executor, vec![Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring))], &mut terminal, || true);
    assert!(terminal.is_empty());
}

// COMMAND-10: the bell, which the loop does itself, runs under the guard: a player of the sound
// that panics sends the failure of the guard, named `Attention`, and the commands after it still
// go: the copy is written, and its tool goes to the executor.
#[tokio::test]
async fn a_bell_whose_player_panics_sends_its_failure_and_the_loop_goes_on() {
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(names, context(), results);
    let mut terminal: Vec<u8> = Vec::new();
    let ring = Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring));
    run_to(&executor, vec![ring, Cmd::Copies(copies::Cmd::Copy("after".into()))], &mut terminal, || panic!("a defect in the player"));
    assert_eq!(String::from_utf8_lossy(&terminal), "\x1b]52;c;YWZ0ZXI=\x07", "the copy after the bell is written");
    let failed = time::timeout(waits::WITHIN, answers.recv()).await;
    assert!(matches!(&failed, Ok(Some(Msg::Status(status::Msg::CommandFailed { command, error }))) if command == "Attention" && error.contains("a defect in the player")), "{failed:?}");
    let copied = time::timeout(waits::WITHIN, answers.recv()).await;
    assert!(matches!(&copied, Ok(Some(Msg::Copies(copies::Msg::Failed { tools }))) if *tools == ["zendo-no-such-copy-tool"]), "{copied:?}");
}

// MOUSE-2, COMP-6, ADR 0043: the loop reads the text of a mouse selection in the cells of its
// last frame, and the answer reaches the queue once, as the message of the pointer in the message
// of the root. The text depends on the last frame of the process, so only the shape is checked.
#[tokio::test]
async fn the_read_of_the_screen_answers_the_pointer() {
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(names, context(), results);
    let mut selection = Selection::start(Region::Note, Rect::default(), 0, 0);
    selection.chat = true;
    run_to(&executor, vec![Cmd::Pointer(pointer::Cmd::ReadScreen(selection))], &mut Vec::new(), silent);
    let answer = time::timeout(waits::WITHIN, answers.recv()).await;
    assert!(matches!(&answer, Ok(Some(Msg::Mouse(pointer::Msg::ScreenText { chat: true, .. })))), "the text of the selection: {answer:?}");
    drop(executor);
    assert!(answers.try_recv().is_err(), "one answer, and no command went to the executor");
}

// ASYNC-2: no command thread and no helper of the text writes to the terminal: a sequence from
// another thread lands inside the sequences of a frame that the loop draws.
#[test]
fn only_the_loop_writes_to_the_terminal() {
    fn files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => files(&path, out),
                false => out.push(path),
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = Vec::new();
    ["runtime", "text", "core", "docs", "session", "music"].iter().for_each(|dir| files(&src.join(dir), &mut all));
    // The loop of the terminal writes to it: its modes before and after the loop, and the writer
    // of the frames, which takes stdout from the loop (FRAME-1), or a terminal of its own whose
    // writes the way back stops (FAIL-8).
    let loop_files = ["runtime/terminal.rs", "runtime/terminal_modes.rs", "runtime/tty.rs"];
    let away = |path: &&PathBuf| !loop_files.iter().any(|file| path.ends_with(file)) && !path.to_string_lossy().ends_with("_tests.rs");
    let writers: Vec<String> = all.iter().filter(away).filter(|path| fs::read_to_string(path).is_ok_and(|text| text.contains("stdout()"))).map(|path| path.display().to_string()).collect();
    assert!(writers.is_empty(), "these files write to the terminal away from the loop: {writers:?}");
}
