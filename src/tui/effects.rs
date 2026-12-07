//! The commands that the loop does itself: the ones that write to the terminal or read its last
//! frame. The loop is the one writer of the terminal: a sequence that another thread writes
//! lands inside the sequences of a frame.
use std::io::Write;

use super::{shown, sound};
use crate::core::app::Cmd;
use crate::runtime::Executor;

/// The commands of one message go to the executor, and the loop goes on (COMMAND-6, ASYNC-1).
pub(super) fn run(executor: &Executor, commands: Vec<Cmd>) {
    run_to(executor, commands, &mut std::io::stdout(), sound::ring);
}

/// As `run`, with the terminal `out` and the player of the sound `played`: each write to the
/// terminal is done here, on the thread of the loop, between two frames.
fn run_to(executor: &Executor, commands: Vec<Cmd>, out: &mut impl Write, played: fn() -> bool) {
    let mut write = |bytes: &[u8]| drop(out.write_all(bytes).and_then(|()| out.flush()));
    for command in commands {
        match command {
            Cmd::Escape(text) => write(text.as_bytes()),
            // The clipboard of the terminal takes the text here; the tool of the system runs
            // away from the loop.
            Cmd::Copy(text) => {
                write(crate::text::select::osc52(&text).as_bytes());
                executor.run(Cmd::Copy(text));
            }
            // The terminal bell rings where zendo has no player of its own (ATTN-12).
            Cmd::Ring if !played() => write(sound::BELL),
            Cmd::Ring => {}
            // The text of a mouse selection is in the cells of the last frame (MOUSE-2).
            Cmd::ReadScreen(selection) => {
                let shown = shown();
                executor.tell(crate::runtime::pointer::screen_text(shown.frame.as_ref(), &shown.mouse, &selection));
            }
            other => executor.run(other),
        }
    }
    // A question waits for the writes of the notes of its own step only (COMMAND-7).
    executor.end_step();
}

#[cfg(test)]
#[path = "effects_tests.rs"]
mod tests;
