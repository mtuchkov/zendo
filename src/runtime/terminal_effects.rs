//! The commands that the loop does itself: the ones that write to the terminal or read its last
//! frame. The loop is the one writer of the terminal: a sequence that another thread writes
//! lands inside the sequences of a frame.
use std::io::Write;

use super::{shown, sound};
use crate::core::app::Cmd;
use crate::runtime::{Executor, frames, pointer};
use crate::core::{attention as core_attention, fonts};
use crate::text::select;
use std::io;
use std::sync::{Mutex, PoisonError};

/// The bytes of the loop for the terminal: the writer of the frames takes them between two
/// frames, so that they never land inside a frame (FRAME-1). None before the loop starts.
static OUT: Mutex<Option<frames::Bytes>> = Mutex::new(None);

/// From now on, the bytes of the loop go to `out`.
pub(super) fn send_to(out: frames::Bytes) {
    *OUT.lock().unwrap_or_else(PoisonError::into_inner) = Some(out);
}

/// The commands of one message go to the executor, and the loop goes on (COMMAND-6, ASYNC-1).
pub(super) fn run(executor: &Executor, commands: Vec<Cmd>) {
    let out = OUT.lock().unwrap_or_else(PoisonError::into_inner).clone();
    match out {
        Some(mut out) => run_to(executor, commands, &mut out, sound::ring),
        None => run_to(executor, commands, &mut io::sink(), sound::ring),
    }
}

/// As `run`, with the terminal `out` and the player of the sound `played`: each write to the
/// terminal is done here, on the thread of the loop, between two frames.
fn run_to(executor: &Executor, commands: Vec<Cmd>, out: &mut impl Write, played: fn() -> bool) {
    let mut write = |bytes: &[u8]| drop(out.write_all(bytes).and_then(|()| out.flush()));
    for command in commands {
        match command {
            // An escape sequence of the font recipe (FONT-35).
            Cmd::Fonts(fonts::Cmd::Escape(text)) => write(text.as_bytes()),
            // The clipboard of the terminal takes the text here; the tool of the system runs
            // away from the loop.
            Cmd::Copy(text) => {
                write(select::osc52(&text).as_bytes());
                executor.run(Cmd::Copy(text));
            }
            Cmd::Attention(ask) => attention(ask, played).into_iter().for_each(&mut write),
            // The text of a mouse selection is in the cells of the last frame (MOUSE-2).
            Cmd::Pointer(ask) => {
                let shown = shown();
                executor.tell(pointer::screen_text(shown.frame.as_ref(), &shown.mouse, ask));
            }
            other => executor.run(other),
        }
    }
}

/// The bytes of a command of the attention: the terminal bell rings where zendo has no player of
/// its own (ATTN-12).
fn attention(ask: core_attention::Cmd, played: fn() -> bool) -> Option<&'static [u8]> {
    match ask {
        core_attention::Cmd::Ring => (!played()).then_some(sound::BELL),
    }
}

#[cfg(test)]
#[path = "terminal_effects_tests.rs"]
mod tests;
