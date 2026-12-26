//! The sound group, the parent of the attention and the music (COMP-1, COMP-8, COMP-10): the
//! attention calls the user with a chime of the music, and the music gives a call that it cannot
//! chime back to the attention as the bell (LOFI-13). They send each other out-messages, so they
//! have one parent below the root, which decides these messages; the root gets only what goes
//! out of the group: the settings to save, the line of the status bar, the question of the first
//! start, and the commands for the runtime.
pub mod attention;
pub mod music;

use crate::core::shared::shown::SoundShown;
use attention::Attention;
use music::Music;
use std::path::PathBuf;
use std::time::Instant;

/// The models of the sound group.
pub struct Sound {
    /// The bell and the blinking buttons when a turn ends, and the sound button (ATTN-1 to
    /// ATTN-13).
    attention: Attention,
    /// The lofi music, its button, and the question at the first start (LOFI-8 to LOFI-15).
    music: Music,
}

/// A message of the sound group: the message of one child (COMP-5). The root builds it with the
/// functions below and names no type of a child of the group (COMP-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    Attention(attention::Msg),
    Music(music::Msg),
}

impl Msg {
    /// The turn or the command of slot `slot` ended; `seen`: the user sees the slot (ATTN-1,
    /// ATTN-2, ATTN-11).
    pub fn ended(slot: usize, seen: bool, at: Instant) -> Self {
        Msg::Attention(attention::Msg::Ended { slot, seen, at })
    }

    /// A message of the board came to slot `slot`, which the screen shows (`shown`) or not: unless
    /// the user sees it, it blinks from `at`, with no call (BOARD-2, ATTN-11).
    pub fn blink(slot: usize, shown: bool, at: Instant) -> Self {
        Msg::Attention(attention::Msg::Blink { slot, shown, at })
    }

    /// The screen shows these slots now: with the focus, their blinks end (ATTN-4, ATTN-11).
    pub fn seen(slots: Vec<usize>) -> Self {
        Msg::Attention(attention::Msg::Seen(slots))
    }

    /// The screen shows the forks `seen` now, and the forks `open` are open: with the focus, the
    /// blinks of the forks on the screen end; the blink of each fork that closed ends (ATTN-13).
    pub fn forks(seen: Vec<usize>, open: Vec<usize>) -> Self {
        Msg::Attention(attention::Msg::Forks { seen, open })
    }

    /// The fork `fork` of the agent session of slot `parent` calls; unseen (`seen` false), it
    /// blinks from `at`, through that slot (ATTN-13).
    pub fn fork(fork: usize, parent: usize, seen: bool, at: Instant) -> Self {
        Msg::Attention(attention::Msg::Fork {
            fork,
            parent,
            seen,
            at,
        })
    }

    /// The sound button (ATTN-8).
    pub fn toggle_sound() -> Self {
        Msg::Attention(attention::Msg::ToggleSound)
    }

    /// The music button or key (LOFI-8).
    pub fn toggle_music() -> Self {
        Msg::Music(music::Msg::Toggle)
    }

    /// The answer to the question of the first start: keep the music on, or turn it off
    /// (LOFI-12).
    pub fn answer(keep: bool) -> Self {
        Msg::Music(music::Msg::Answer(keep))
    }

    /// The terminal got or lost the focus: the attention marks it (ATTN-11), and then the music
    /// pauses without it (LOFI-15).
    pub fn focus(focused: bool) -> [Self; 2] {
        [
            Msg::Attention(attention::Msg::Focus(focused)),
            Msg::Music(music::Msg::Focus(focused)),
        ]
    }
}

impl From<attention::Msg> for Msg {
    fn from(msg: attention::Msg) -> Self {
        Msg::Attention(msg)
    }
}

impl From<music::Msg> for Msg {
    fn from(msg: music::Msg) -> Self {
        Msg::Music(msg)
    }
}

/// A command of the group for the player of the runtime (COMP-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Music(music::Cmd),
}

/// A command of the group that gets no answer (COMMAND-9, ADR 0042).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeCmd {
    /// The bell of the terminal (ATTN-1, ATTN-12).
    Attention(attention::SafeCmd),
}

/// What the screen draws of the sound group (VIEW-1): the music button is lit while the music
/// plays (LOFI-10), and the sound button while the sound is on (ATTN-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub music: bool,
    pub sound: bool,
}

/// What the sound group tells its parent: what its children tell, but the messages between them,
/// which the group decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Give the safe command to the runtime (COMP-6, COMMAND-9).
    Safe(SafeCmd),
    /// Give the command to the player of the runtime (COMP-6).
    Ask(Cmd),
    /// Save the setting `sound` in the config file (ATTN-8).
    SaveSound { config: PathBuf, on: bool },
    /// Write the setting `music` into the config file `config`, and say `word` (CMD-19); with
    /// `how`, the parent adds how the music starts again, with the key of the keymap (KEYMAP-11).
    SaveMusic {
        config: PathBuf,
        on: bool,
        word: String,
        how: bool,
    },
    /// A line for the status bar.
    Flash(String),
    /// The question of the first start opened: it takes the keys and the clicks (LOFI-12,
    /// OVERLAY-1).
    QuestionOpened,
    /// The question of the first start got its answer and closed (LOFI-12, OVERLAY-3).
    QuestionClosed,
    /// A blink started, or the focus came back: the parent gives what the screen shows at its
    /// next look (ATTN-4, ATTN-11).
    LookAgain,
    /// The terminal got or lost the focus: the fact that chooses the receiver of a move of the
    /// pointer, which the root keeps (D-R1-2).
    Shown(SoundShown),
}

impl Sound {
    /// The group with the settings `sound` and `music` of the config, each on without it (ATTN-9,
    /// LOFI-11), which saves them in the file `config`, for `slots` slots of the sessions and the
    /// terminals, which the parent counts.
    pub fn new(sound: Option<bool>, music: Option<bool>, config: PathBuf, slots: usize) -> Self {
        Sound {
            attention: Attention::new(sound, config.clone(), slots),
            music: Music::new(music, config),
        }
    }

    /// The attention, for the tests.
    pub fn attention(&self) -> &Attention {
        &self.attention
    }

    /// The music, for the tests.
    pub fn music(&self) -> &Music {
        &self.music
    }

    /// What the screen draws of the group (VIEW-1, LOFI-10, ATTN-8).
    pub fn view(&self) -> Shown {
        Shown {
            music: self.music.view().lit,
            sound: self.attention.view().sound,
        }
    }

    /// The terminal has the focus (ATTN-11).
    pub fn focused(&self) -> bool {
        self.attention.focused()
    }

    /// Since when the button of slot `n` blinks for an end of its own (ATTN-2).
    pub fn since(&self, n: usize) -> Option<Instant> {
        self.attention.view().since(n)
    }

    /// A slot or a fork blinks: the screen draws again for the pulse (ATTN-3, VIEW-9).
    pub fn blinking(&self) -> bool {
        self.attention.view().blinking()
    }

    /// The slots that blink for an end of their own, whose blinks end once the user sees them
    /// (ATTN-4).
    pub fn blinks(&self) -> Vec<usize> {
        self.attention.blinks().collect()
    }

    /// The forks that blink, whose blinks end once the user sees them or they close (ATTN-13).
    pub fn forks(&self) -> Vec<usize> {
        self.attention.forks().collect()
    }

    /// Since when the fork `fork` blinks (ATTN-13).
    pub fn fork_since(&self, fork: usize) -> Option<Instant> {
        self.attention.view().fork_since(fork)
    }

    /// Since when the first fork of slot `parent` that blinks blinks (ATTN-13).
    pub fn forks_since(&self, parent: usize) -> Option<Instant> {
        self.attention.view().forks_since(parent)
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let before = self.shown();
        let mut outs = match msg {
            Msg::Attention(msg) => self.attention_msg(msg),
            Msg::Music(msg) => self.music_msg(msg),
        };
        let shown = self.shown();
        if shown != before {
            outs.push(Out::Shown(shown));
        }
        outs
    }

    /// The fact of the group that chooses the receiver of a move of the pointer (D-R1-2).
    fn shown(&self) -> SoundShown {
        SoundShown {
            focused: self.attention.focused(),
        }
    }

    /// A message of the attention: its call goes to the music, which chimes or gives it back as
    /// the bell (LOFI-13).
    fn attention_msg(&mut self, msg: attention::Msg) -> Vec<Out> {
        let outs = self.attention.update(msg).into_iter();
        outs.flat_map(|out| match out {
            attention::Out::Call => self.music_msg(music::Msg::Call),
            attention::Out::Safe(ask) => vec![Out::Safe(SafeCmd::Attention(ask))],
            attention::Out::Save { config, on } => vec![Out::SaveSound { config, on }],
            attention::Out::LookAgain => vec![Out::LookAgain],
        })
        .collect()
    }

    /// A message of the music: a call that it does not chime goes to the attention, which rings
    /// the bell (LOFI-13).
    fn music_msg(&mut self, msg: music::Msg) -> Vec<Out> {
        let outs = self.music.update(msg).into_iter();
        outs.flat_map(|out| match out {
            music::Out::Ring => self.attention_msg(attention::Msg::Ring),
            music::Out::Flash(text) => vec![Out::Flash(text)],
            music::Out::Save {
                config,
                on,
                word,
                how,
            } => vec![Out::SaveMusic {
                config,
                on,
                word,
                how,
            }],
            music::Out::QuestionOpened => vec![Out::QuestionOpened],
            music::Out::QuestionClosed => vec![Out::QuestionClosed],
            music::Out::Ask(ask) => vec![Out::Ask(Cmd::Music(ask))],
        })
        .collect()
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
