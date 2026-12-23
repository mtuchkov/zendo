//! The commands that the loop does itself: the ones that write to the terminal or read its last
//! frame. The loop is the one writer of the terminal: a sequence that another thread writes
//! lands inside the sequences of a frame.
use std::io::Write;

use super::{shown, sound};
use crate::core::app::{Cmd, SafeCmd};
use crate::core::media::{self, attention};
use crate::core::screen::look::fonts;
use crate::core::screen::{copies, look};
use crate::runtime::platform::{Executor, frames};
use crate::runtime::screen::pointer;
use crate::text::select;
use std::io;
use std::sync::Mutex;

/// The bytes of the loop for the terminal: the writer of the frames takes them between two
/// frames, so that they never land inside a frame (FRAME-1). None before the loop starts.
static OUT: Mutex<Option<frames::Bytes>> = Mutex::new(None);

/// From now on, the bytes of the loop go to `out`.
pub(super) fn send_to(out: frames::Bytes) {
    *OUT.lock().unwrap() = Some(out);
}

/// The commands of one message go to the executor, and the loop goes on (COMMAND-6, ASYNC-1).
pub(super) fn run(executor: &Executor, commands: Vec<Cmd>) {
    let out = OUT.lock().unwrap().clone();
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
            // An escape sequence of the font recipe (FONT-35) and the bell.
            Cmd::Safe(safe @ (SafeCmd::Look(_) | SafeCmd::Sound(_))) => {
                bytes(safe, played).iter().for_each(|bytes| write(bytes));
            }
            // The clipboard of the terminal takes the text here; the tool of the system runs
            // away from the loop.
            Cmd::Copies(copies::Cmd::Copy(text)) => {
                write(select::osc52(&text).as_bytes());
                executor.run(Cmd::Copies(copies::Cmd::Copy(text)));
            }
            // The text of a mouse selection is in the cells of the last frame (MOUSE-2); the
            // read gives the message of the pointer, which the loop wraps once (ADR 0043).
            Cmd::Pointer(ask) => {
                let shown = shown();
                executor.tell(pointer::screen_text(
                    shown.frame.as_ref(),
                    &shown.mouse,
                    ask,
                ));
            }
            other => executor.run(other),
        }
    }
}

/// The bytes of a safe command for the terminal: an escape sequence of the font recipe
/// (FONT-35), or the terminal bell where zendo has no player of its own (ATTN-12); none for each
/// other safe command.
fn bytes(command: SafeCmd, played: fn() -> bool) -> Option<Vec<u8>> {
    match command {
        SafeCmd::Look(look::SafeCmd::Fonts(fonts::SafeCmd::Escape(text))) => {
            Some(text.into_bytes())
        }
        SafeCmd::Sound(media::SafeCmd::Attention(attention::SafeCmd::Ring)) => {
            (!played()).then(|| sound::BELL.to_vec())
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "terminal_effects_tests.rs"]
mod tests;
