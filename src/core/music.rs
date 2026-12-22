//! The lofi music as a component (COMP-1, COMP-4; docs/zendo/lofi.md): its model `Music`, its
//! messages, which come from the parent that knows the keys, the clicks and the runtime, and what
//! it tells the parent: what to say, what to save, and when its question opens and closes (COMP-3).
//! It asks the player of the runtime with its own command, which its group, the sound, wraps in its
//! own command and the root in `Cmd::Sound` (COMP-5, COMP-6); the player and the synth live in the
//! runtime, which performs it (ADR 0028).
mod model;

pub use model::Music;

use std::path::PathBuf;

/// Where the samples go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// The audio output of this system: CoreAudio on macOS, a player on Linux (LOFI-14).
    System,
    /// An output that takes the commands and plays nothing, for the tests.
    Test,
    /// No output, as over SSH, for the tests (LOFI-3).
    Missing,
}

/// What the music asks of the player of the runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Open the output.
    Start(Output),
    /// The music shall sound, or be silent.
    Play(bool),
    /// One chime in the music (LOFI-13).
    Chime,
}

/// A message of the music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Open the audio output; the music plays where the user wants it (LOFI-11).
    Start(Output),
    /// The runtime told that the output plays, or that it died (LOFI-3).
    Output(bool),
    /// The music button or key: stop or start the music (LOFI-8).
    Toggle,
    /// The answer to the question of the first start: keep the music on, or turn it off (LOFI-12).
    Answer(bool),
    /// Call the user: a chime in the music while it sounds (LOFI-13).
    Call,
    /// The terminal got or lost the focus: the music pauses without it (LOFI-15).
    Focus(bool),
}

/// What the music tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A line for the status bar.
    Flash(String),
    /// Write the setting `music` into the config file `config`, and say `word` (CMD-19); with
    /// `how`, the parent adds how the music starts again, with the key of the keymap (KEYMAP-11).
    Save {
        config: PathBuf,
        on: bool,
        word: String,
        how: bool,
    },
    /// The music does not sound: the call needs the bell (LOFI-13).
    Ring,
    /// The question of the first start opened: it takes the keys and the clicks (LOFI-12,
    /// OVERLAY-1).
    QuestionOpened,
    /// The question of the first start got its answer and closed (LOFI-12, OVERLAY-3).
    QuestionClosed,
    /// What the player of the runtime has to do.
    Ask(Cmd),
}

/// What the user sees of the music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Plays,
    Stopped,
    /// The machine has no audio output (LOFI-3).
    Unavailable,
}

/// What the screen draws of the music (VIEW-1): the music button is lit, in the blue of the
/// theme, while the music plays; gray while it is stopped or not available (LOFI-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub lit: bool,
}

#[cfg(test)]
#[path = "music_tests.rs"]
mod tests;
