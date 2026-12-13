//! The messages, the commands and the out-messages of the change of a key (COMP-3, COMP-6).
use super::{FloatButton, KeyTarget};
use crate::agent::api::Api;
use crate::keys::{KeySeq, Keymap};
use ratatui::crossterm::event::KeyEvent;
use std::path::PathBuf;

/// A message of the change of a key. `A` is the active panel of the parent: the component only
/// compares it (REKEY-30).
#[derive(Debug)]
pub enum Msg<A> {
    /// The config file where the keys go.
    Config(PathBuf),
    /// The API of the light model of the hints, with low effort (REKEY-6, ADR 0013).
    Api(Option<Api>),
    /// A click on a key of the screen in the active panel `A`: the first makes it a button, a
    /// click on the button opens the float (REKEY-1).
    Click { target: KeyTarget, active: A },
    /// A click that is not on a key, or a click that takes the button back: the button is text
    /// again (REKEY-1).
    NoButton,
    /// The active panel is this now: when it changed, the button is text again (REKEY-30).
    Follow(A),
    /// The float opens for the key `target` (REKEY-1, REKEY-10).
    Open(KeyTarget),
    /// A click in the float: a choice, `[remove]` or a suggested key (REKEY-12, REKEY-25,
    /// REKEY-29).
    Press(FloatButton),
    /// A key while the float is open: `esc` closes it, any other key is the new key (REKEY-2,
    /// REKEY-14, NAV-19).
    Key(KeyEvent),
    /// The write of the keys ended: the keymap as it is now, or the failure (REKEY-2, REKEY-27).
    Written {
        word: String,
        result: Result<Box<KeysNow>, String>,
    },
    /// The answer of the light model to the question `generation` (`Cmd::Ask`), or none after an
    /// error (REKEY-5, REKEY-7, REKEY-13).
    Answer {
        generation: u64,
        text: Option<String>,
    },
}

/// The keymap after a write of keys, read again from the config.
#[derive(Debug)]
pub struct KeysNow {
    /// The file that got the keys.
    pub path: PathBuf,
    pub keys: Keymap,
    pub problems: Vec<String>,
    /// The keymap file that the config names.
    pub file: Option<String>,
}

/// A command of the change of a key for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Write the keys of one action into `config`, and read the keymap again (REKEY-2,
    /// REKEY-16). `word` says what changed.
    Write {
        config: PathBuf,
        target: KeyTarget,
        keys: Vec<KeySeq>,
        word: String,
    },
    /// Ask the light model of the hints for free keys with `prompt`, as the question
    /// `generation`; the float does not wait for the answer (REKEY-3, REKEY-4, REKEY-6).
    Ask {
        api: Api,
        generation: u64,
        prompt: String,
    },
}

/// What the change of a key tells its parent.
#[derive(Debug)]
pub enum Out {
    /// A command for the runtime (COMP-6): a write of the keys, or a question to the light model.
    Do(Cmd),
    /// The float opened, or closed: the stack of the overlays follows it (OVERLAY-1, OVERLAY-3).
    Opened,
    Closed,
    /// The keymap that the write left applies at once: the hints, the help and the keys show the
    /// change (REKEY-2).
    Keymap {
        keys: Box<Keymap>,
        problems: Vec<String>,
        file: Option<String>,
    },
    /// A line for the status bar.
    Flash(String),
}
