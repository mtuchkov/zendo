//! The lofi music as a component (COMP-1, COMP-4; docs/zendo/lofi.md). Its model is
//! `crate::music::Music`; its messages come from the parent, which knows the keys, the clicks and
//! the runtime, and it tells the parent what to say and what to save (COMP-3). It asks the player
//! of the runtime with its own command, which the root wraps in `Cmd::Music` (COMP-5, COMP-6).
use crate::music::{Music, State};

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
    /// Write the setting `music` into the config, and say `word` (CMD-19); with `how`, the parent
    /// adds how the music starts again, with the key of the keymap (KEYMAP-11).
    Save { on: bool, word: String, how: bool },
    /// The music does not sound: the call needs the bell (LOFI-13).
    Ring,
    /// What the player of the runtime has to do.
    Ask(Cmd),
}

impl Music {
    /// The music after the message: what it tells, and then what the player has to do.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let mut asks = Vec::new();
        let mut out = self.said(msg, &mut asks);
        out.extend(asks.into_iter().map(Out::Ask));
        out
    }

    fn said(&mut self, msg: Msg, asks: &mut Vec<Cmd>) -> Vec<Out> {
        match msg {
            // Without the setting in the config, the question waits for the output (LOFI-12).
            Msg::Start(output) => {
                self.start(output, asks);
                self.ask_pending = !self.asked;
            }
            Msg::Output(open) => self.output(open),
            // Without an audio output, say so (LOFI-3).
            Msg::Toggle if self.state() == State::Unavailable => {
                return vec![Out::Flash("music: no audio output".into())];
            }
            Msg::Toggle => {
                self.set(!self.on, asks);
                return vec![self.save(if self.on { "music on" } else { "music off" })];
            }
            Msg::Call if self.chime(asks) => {}
            Msg::Call => return vec![Out::Ring],
            Msg::Focus(focused) => self.focus(focused, asks),
            Msg::Answer(keep) => {
                (self.asking, self.asked) = (false, true);
                self.set(keep, asks);
                return vec![Out::Save {
                    on: self.on,
                    word: if keep {
                        "music on at each start"
                    } else {
                        "music off"
                    }
                    .to_string(),
                    how: !keep,
                }];
            }
        }
        // The question of the first start opens once the output plays (LOFI-12).
        if self.ask_pending && self.state() != State::Unavailable {
            (self.ask_pending, self.asking) = (false, true);
        }
        Vec::new()
    }

    fn save(&self, word: &str) -> Out {
        Out::Save {
            on: self.on,
            word: word.to_string(),
            how: false,
        }
    }
}

#[cfg(test)]
#[path = "music_tests.rs"]
mod tests;
