//! The commands that the loop does itself: the ones that write to the terminal or read its last
//! frame. The loop is the one writer of the terminal: a sequence that another thread writes
//! lands inside the sequences of a frame. The router names the effect of each command, so that the
//! loop names no command of a pillar (PILLAR-18).
use std::io::Write;

use super::frame::Shown;
use super::{shown, sound};
use crate::core::app::Cmd;
use crate::runtime::perform::keys;
use crate::runtime::platform::{Executor, frames};
use std::io;
use std::sync::Mutex;

/// A read of the last frame `Shown`, which tells its answer to the executor.
pub(in crate::runtime) type Read = Box<dyn FnOnce(&Shown, &Executor)>;

/// What the loop does itself with a command, which the router names.
pub(in crate::runtime) enum Effect {
    /// Bytes for the terminal: an escape sequence of the font recipe (FONT-35).
    Bytes(Vec<u8>),
    /// The sound of a turn that ended: the terminal bell where the player that the loop gets does
    /// not play (ATTN-12).
    Ring,
    /// The bytes of a copy for the clipboard of the terminal; the command then goes to the
    /// executor, whose worker runs the tool of the system away from the loop.
    Copy(Vec<u8>, Cmd),
    /// A read of the last frame, which tells its answer to the executor (MOUSE-2, ADR 0043).
    Read(Read),
    /// The executor runs the command (COMMAND-6).
    Run(Cmd),
}

/// The bytes of the loop for the terminal: the writer of the frames takes them between two
/// frames, so that they never land inside a frame (FRAME-1). None before the loop starts.
static OUT: Mutex<Option<frames::Bytes>> = Mutex::new(None);

/// From now on, the bytes of the loop go to `out`.
pub(super) fn send_to(out: frames::Bytes) {
    *OUT.lock().unwrap() = Some(out);
}

/// The commands of one message go to the executor, and the loop goes on (COMMAND-6, ASYNC-1);
/// `played` plays the sound of a turn that ended, which the caller gives.
pub(super) fn run(executor: &Executor, commands: Vec<Cmd>, played: fn() -> bool) {
    let out = OUT.lock().unwrap().clone();
    match out {
        Some(mut out) => run_to(executor, commands, &mut out, played),
        None => run_to(executor, commands, &mut io::sink(), played),
    }
}

/// As `run`, with the terminal `out` and the player of the sound `played`: each write to the
/// terminal is done here, on the thread of the loop, between two frames.
fn run_to(executor: &Executor, commands: Vec<Cmd>, out: &mut impl Write, played: fn() -> bool) {
    let mut write = |bytes: &[u8]| drop(out.write_all(bytes).and_then(|()| out.flush()));
    for command in commands {
        match keys::effect(command) {
            Effect::Bytes(bytes) => write(&bytes),
            // The terminal bell where zendo has no player of its own (ATTN-12).
            Effect::Ring if !played() => write(sound::BELL),
            Effect::Ring => {}
            // The clipboard of the terminal takes the text here; the tool of the system runs
            // away from the loop.
            Effect::Copy(bytes, command) => {
                write(&bytes);
                executor.run(command);
            }
            // The text of a mouse selection is in the cells of the last frame (MOUSE-2).
            Effect::Read(read) => read(&shown(), executor),
            Effect::Run(command) => executor.run(command),
        }
    }
}

#[cfg(test)]
#[path = "terminal_effects_tests.rs"]
mod tests;
