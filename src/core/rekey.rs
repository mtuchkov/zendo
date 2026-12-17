//! The change of a key in place as a component (COMP-1, COMP-4; docs/zendo/panes/key-change.md,
//! docs/zendo/panes/key-hints.md): a click on a key of the status bar or of the help makes it a
//! button, a click on the button opens the key float, and the next key replaces the key, joins
//! the keys of the action, or a click removes it. The component asks the runtime to write the
//! keys, and the light model for free keys; the parent applies the keymap that the write left and
//! follows the float in the stack of the overlays (COMP-3).
use crate::core::shared::agent::api::Api;
use crate::core::shared::profile::Names;
use crate::keys::{Key, KeySeq, Keymap, Pane};
use std::path::{Path, PathBuf};
use std::time::Instant;

mod change;
mod hints;
mod msg;
mod view;
pub use msg::{Cmd, KeysNow, Msg, Out};
pub use view::{Look, Shown};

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

/// The key button, the key float, and the config where the keys go. `A` is the active panel of
/// the parent, which the button follows (REKEY-30).
pub struct Rekey<A> {
    /// The key that a click made a button, and the active panel at that time (REKEY-30).
    button: Option<(KeyTarget, A)>,
    float: Option<KeyFloat>,
    /// The number of the open question to the model; an answer of an older one goes (REKEY-5).
    generation: u64,
    /// The config file; the parent names it at the start (`Config::user_config`).
    config: PathBuf,
    /// The API of the light model of the hints, with low effort (REKEY-6, ADR 0013).
    api: Option<Api>,
    /// The keymap in effect, as text, for the model; it comes when the float opens (REKEY-10).
    keymap_text: String,
}

impl<A> Default for Rekey<A> {
    fn default() -> Self {
        Rekey {
            button: None,
            float: None,
            generation: 0,
            config: PathBuf::new(),
            api: None,
            keymap_text: String::new(),
        }
    }
}

impl<A: Copy + PartialEq> Rekey<A> {
    /// Take one message at the time `at` of the step of the parent (MSG-3), with the keymap in
    /// effect. The parent knows the names of the agent in the help of an action, and gives them
    /// with a key and a click in the float: a clash asks the light model with them (REKEY-3).
    pub fn update(
        &mut self,
        msg: Msg<A>,
        at: Instant,
        keys: &Keymap,
        names: Option<&Names>,
    ) -> Vec<Out> {
        match msg {
            Msg::Config(config) => self.config = config,
            Msg::Api(api) => self.api = api,
            Msg::Click { target, active } => return self.click(target, active, at, keys),
            Msg::NoButton => self.button = None,
            Msg::Follow(active) => self.button = self.button.filter(|(_, then)| *then == active),
            Msg::Press(button) => return self.press(button, keys, names),
            Msg::Key(k) => return self.key(&k, keys, names),
            Msg::Written { word, result } => return self.written(&word, result, keys),
            Msg::Answer { generation, text } => self.answer(generation, text, keys),
        }
        Vec::new()
    }

    /// The first click on a key makes it a button, the second opens the float (REKEY-1).
    fn click(&mut self, target: KeyTarget, active: A, at: Instant, keys: &Keymap) -> Vec<Out> {
        if self.button.is_some_and(|(b, _)| b == target) {
            self.button = None;
            return self.open(target, at, keys);
        }
        self.button = Some((target, active));
        Vec::new()
    }

    /// The float opens with the keymap in effect as text, for the model (REKEY-10).
    fn open(&mut self, target: KeyTarget, at: Instant, keys: &Keymap) -> Vec<Out> {
        self.generation += 1;
        self.float = Some(KeyFloat {
            target,
            choice: Choice::Replace,
            message: None,
            suggestions: Vec::new(),
            from_model: false,
            opened: at,
            first: None,
        });
        self.keymap_text = hints::keymap_text(keys);
        vec![Out::Opened]
    }

    /// The float closes; the open question to the model is cancelled (REKEY-5, REKEY-14).
    fn close(&mut self) -> Vec<Out> {
        self.float = None;
        self.generation += 1;
        vec![Out::Closed]
    }

    /// A click in the float: on a choice, on `[remove]` or on a suggested key.
    fn press(&mut self, button: FloatButton, keys: &Keymap, names: Option<&Names>) -> Vec<Out> {
        match button {
            FloatButton::Choice(c) => {
                self.float.iter_mut().for_each(|f| f.choice = c);
                Vec::new()
            }
            FloatButton::Remove => self.remove_key(keys),
            FloatButton::Suggestion(k) => self.take_key(k, keys, names),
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

    /// The key that a click made a button.
    pub fn button(&self) -> Option<KeyTarget> {
        self.button.map(|(t, _)| t)
    }

    /// The open float.
    pub fn float(&self) -> Option<&KeyFloat> {
        self.float.as_ref()
    }

    /// The config file where the keys go.
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// The light model of the hints asks with this API (REKEY-6).
    pub fn api(&self) -> Option<&Api> {
        self.api.as_ref()
    }
}

#[cfg(test)]
#[path = "rekey_tests.rs"]
mod tests;
