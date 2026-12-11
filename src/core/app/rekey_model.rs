//! The model of the change of a key in place (docs/zendo/panes/key-change.md): the root follows
//! the clicks and writes the keys with it (`rekey.rs`).
use crate::core::app::*;
use crate::keys::{Key, KeySeq, Pane};
use std::path::PathBuf;

/// A key of an action on the screen: what a click on it changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyTarget {
    pub pane: Pane,
    pub action: &'static str,
    pub key: KeySeq,
}

/// What the next key does in the float: it replaces the key, or joins the keys of the action
/// (REKEY-25).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    Replace,
    Add,
}

/// A click in the float: a choice, `[remove]`, or a suggested key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatButton {
    Choice(Choice),
    Remove,
    Suggestion(KeySeq),
}

/// The open key float.
pub struct KeyFloat {
    target: KeyTarget,
    choice: Choice,
    message: Option<String>,
    suggestions: Vec<KeySeq>,
    /// The suggestions came from the model (REKEY-11).
    from_model: bool,
    opened: Instant,
    /// The first key of a sequence: the float waits for the second key (NAV-19).
    first: Option<Key>,
}

impl KeyFloat {
    pub fn target(&self) -> KeyTarget {
        self.target
    }

    pub fn choice(&self) -> Choice {
        self.choice
    }

    /// The suggestions came from the model (REKEY-11).
    pub fn from_model(&self) -> bool {
        self.from_model
    }

    pub fn opened(&self) -> Instant {
        self.opened
    }

    /// The clash or the error of the last key (REKEY-3, REKEY-27, REKEY-31).
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// The suggested keys: of the rules first, then of the model (REKEY-11).
    pub fn suggestions(&self) -> &[KeySeq] {
        &self.suggestions
    }

    /// The first key of a sequence, while the float waits for the second key (NAV-19).
    pub fn first(&self) -> Option<Key> {
        self.first
    }
}

/// The active panel: the pane in focus, its mode, and the top overlay.
pub type Active = (Focus, Mode, Option<super::overlays::Overlay>);

/// The key button, the key float, and the config where the keys go.
#[derive(smart_default::SmartDefault)]
pub struct Rekey {
    /// The key that a click made a button, and the active panel at that time: the focus, the
    /// mode, and the top overlay (REKEY-30).
    button: Option<(KeyTarget, Active)>,
    float: Option<KeyFloat>,
    /// The number of the open question to the model; an answer of an older one goes (REKEY-5).
    generation: u64,
    /// The config file; `App::new` names it (`Config::user_config`).
    config: PathBuf,
    /// The API of the light model of the hints, with low effort (REKEY-6, ADR 0013).
    api: Option<crate::agent::api::Api>,
    /// The keymap in effect, as text, for the model; it comes when the float opens (REKEY-10).
    keymap_text: String,
}

/// A message of the change of a key.
pub enum Msg {
    /// The config file where the keys go; the API of the light model of the hints.
    Config(PathBuf),
    Api(Option<crate::agent::api::Api>),
    /// A click made the key a button, in this active panel; none: the button is text again.
    Button(Option<(KeyTarget, Active)>),
    /// The active panel is this now: when it changed, the button is text again (REKEY-30).
    Follow(Active),
    /// The float opens for `target` at `at`, with the keymap in effect as text (REKEY-10).
    Open { target: KeyTarget, at: Instant, keymap: String },
    /// The float closes; the open question to the model is cancelled (REKEY-5, REKEY-14).
    Close,
    /// A click on a choice of the float.
    Choice(Choice),
    /// The clash or the error of the last key; with the suggestions of the rules, when a
    /// question to the model follows.
    Message { text: String, suggestions: Option<Vec<KeySeq>> },
    /// The first key of a sequence came, or none: the float waits for the second key (NAV-19).
    First(Option<Key>),
    /// The checked keys of the model for the question `generation`; they take the place of the
    /// keys of the rules.
    Suggested { generation: u64, keys: Vec<KeySeq> },
}

impl Rekey {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Config(config) => self.config = config,
            Msg::Api(api) => self.api = api,
            Msg::Button(button) => self.button = button,
            Msg::Follow(active) => self.button = self.button.filter(|(_, then)| *then == active),
            Msg::Open { target, at, keymap } => {
                self.generation += 1;
                self.float = Some(KeyFloat { target, choice: Choice::Replace, message: None, suggestions: Vec::new(), from_model: false, opened: at, first: None });
                self.keymap_text = keymap;
            }
            Msg::Close => {
                self.float = None;
                self.generation += 1;
            }
            Msg::Choice(choice) => self.float.iter_mut().for_each(|f| f.choice = choice),
            Msg::Message { text, suggestions } => self.message(text, suggestions),
            Msg::First(first) => self.float.iter_mut().for_each(|f| f.first = first),
            Msg::Suggested { generation, keys } if generation == self.generation && !keys.is_empty() => {
                self.float.iter_mut().for_each(|f| (f.suggestions, f.from_model) = (keys.clone(), true));
            }
            Msg::Suggested { .. } => {}
        }
    }

    /// The float shows the message; suggestions of the rules start a new question to the model.
    fn message(&mut self, text: String, suggestions: Option<Vec<KeySeq>>) {
        let Some(f) = self.float.as_mut() else { return };
        f.message = Some(text);
        if let Some(keys) = suggestions {
            (f.suggestions, f.from_model) = (keys, false);
            self.generation += 1;
        }
    }

    pub fn button(&self) -> Option<KeyTarget> {
        self.button.map(|(t, _)| t)
    }

    pub fn float(&self) -> Option<&KeyFloat> {
        self.float.as_ref()
    }

    /// The config file where the keys go.
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// The number of the open question to the model, its API, and the keymap that it reads.
    pub(crate) fn question(&self) -> (u64, Option<&crate::agent::api::Api>, &str) {
        (self.generation, self.api.as_ref(), &self.keymap_text)
    }
}
