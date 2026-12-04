//! The change of a key in place (docs/zendo/panes/key-change.md): a click on a key of the status
//! bar or of the help makes it a button, a click on the button opens the key float, and the next
//! key replaces the key, joins the keys of the action, or a click removes it.
use super::*;
use crate::keys::{Clash, Key, Pane};
use std::path::PathBuf;

/// A key of an action on the screen: what a click on it changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyTarget {
    pub pane: Pane,
    pub action: &'static str,
    pub key: Key,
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
    Suggestion(Key),
}

/// The open key float.
pub struct KeyFloat {
    target: KeyTarget,
    choice: Choice,
    message: Option<String>,
    suggestions: Vec<Key>,
    /// The suggestions came from the model (REKEY-11).
    from_model: bool,
    opened: Instant,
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
    pub fn suggestions(&self) -> &[Key] {
        &self.suggestions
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
    Message { text: String, suggestions: Option<Vec<Key>> },
    /// The checked keys of the model for the question `generation`; they take the place of the
    /// keys of the rules.
    Suggested { generation: u64, keys: Vec<Key> },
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
                self.float = Some(KeyFloat { target, choice: Choice::Replace, message: None, suggestions: Vec::new(), from_model: false, opened: at });
                self.keymap_text = keymap;
            }
            Msg::Close => {
                self.float = None;
                self.generation += 1;
            }
            Msg::Choice(choice) => self.float.iter_mut().for_each(|f| f.choice = choice),
            Msg::Message { text, suggestions } => self.message(text, suggestions),
            Msg::Suggested { generation, keys } if generation == self.generation && !keys.is_empty() => {
                self.float.iter_mut().for_each(|f| (f.suggestions, f.from_model) = (keys.clone(), true));
            }
            Msg::Suggested { .. } => {}
        }
    }

    /// The float shows the message; suggestions of the rules start a new question to the model.
    fn message(&mut self, text: String, suggestions: Option<Vec<Key>>) {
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
    pub(super) fn question(&self) -> (u64, Option<&crate::agent::api::Api>, &str) {
        (self.generation, self.api.as_ref(), &self.keymap_text)
    }
}

/// A click on a key of the screen: the first makes it a button, the second opens the float
/// (REKEY-1). True when the click was on a key.
pub(super) fn click_key(app: &mut App, p: &Pointed) -> bool {
    let Some(target) = p.find(|t| if let Target::Key(target) = t { Some(*target) } else { None }) else {
        app.rekey.update(Msg::Button(None));
        return false;
    };
    if app.rekey.button() == Some(target) {
        app.rekey.update(Msg::Button(None));
        open_key_float(app, target);
    } else {
        app.rekey.update(Msg::Button(Some((target, (app.focus, app.docs.writer().mode(), app.overlays.top())))));
    }
    true
}

pub(super) fn open_key_float(app: &mut App, target: KeyTarget) {
    app.rekey.update(Msg::Open { target, at: app.now.instant, keymap: crate::core::app::key_hints::keymap_text(&app.keys) });
}

/// A click while the float is open: on a choice, on `[remove]` or on a suggested key.
pub(super) fn click_key_float(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    let Some(b) = p.find(|t| if let Target::KeyFloat(button) = t { Some(*button) } else { None }) else { return };
    match b {
        FloatButton::Choice(c) => app.rekey.update(Msg::Choice(c)),
        FloatButton::Remove => remove_key(app, cmds),
        FloatButton::Suggestion(k) => take_key(app, cmds, k),
    }
}

/// A key while the float is open: `esc` closes it, any other key is the new key (REKEY-2,
/// REKEY-3, REKEY-14).
pub(super) fn key_key_float(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    if k.code == KeyCode::Esc {
        return app.rekey.update(Msg::Close);
    }
    take_key(app, cmds, Key::from_event(&k));
}

/// The keys are in their file: the keymap that the runtime read again applies at once, so
/// the hints, the help and the keys show the change. A failed write keeps the float open.
pub(crate) fn keys_written(app: &mut App, word: String, result: Result<Box<KeysNow>, String>) {
    match result {
        Ok(now) => {
            let KeysNow { path, mut keys, problems, file } = *now;
            keys.legacy = app.keys.legacy;
            app.keys = keys;
            app.key_help.update(crate::core::help::Msg::Keymap { problems, file });
            app.rekey.update(Msg::Close);
            crate::core::app::info::flash(app, format!("{word}, saved in {}", path.display()));
        }
        Err(e) => app.rekey.update(Msg::Message { text: e, suggestions: None }),
    }
}

/// The new key: a free one goes to the keymap, one that clashes stays out, with the reason and
/// suggestions.
fn take_key(app: &mut App, cmds: &mut Commands, key: Key) {
    let Some(f) = app.rekey.float() else { return };
    let (t, choice) = (f.target, f.choice);
    if choice == Choice::Replace && key == t.key {
        return app.rekey.update(Msg::Close);
    }
    if let Some(c) = crate::keys::clash(&app.keys, t.pane, t.action, key) {
        return clash(app, cmds, key, c);
    }
    // The new key once; it takes the place of the old key, or comes first (REKEY-9, REKEY-25).
    let mut keys: Vec<Key> = app.keys.keys_of(t.pane, t.action).into_iter().filter(|k| *k != key).collect();
    match keys.iter().position(|k| *k == t.key).filter(|_| choice == Choice::Replace) {
        Some(i) => keys[i] = key,
        None => keys.insert(0, key),
    }
    let word = match choice {
        Choice::Add => format!("{}: {} added", t.action, key.label()),
        Choice::Replace => format!("{} → {}", t.key.label(), key.label()),
    };
    save_keys(app, cmds, t, &keys, &word);
}

fn clash(app: &mut App, cmds: &mut Commands, key: Key, c: Clash) {
    let Some(t) = app.rekey.float().map(KeyFloat::target) else { return };
    let suggestions = (c != Clash::Esc).then(|| crate::keys::suggest(&app.keys, t.pane, t.action, &[t.key, key], 3));
    let asks = suggestions.is_some();
    app.rekey.update(Msg::Message { text: c.text(key), suggestions });
    if asks {
        crate::core::app::key_hints::hints_ask(app, cmds, key);
    }
}

/// `[remove]`: the key goes, but not the last key of a frequent action (REKEY-29, REKEY-31).
fn remove_key(app: &mut App, cmds: &mut Commands) {
    let Some(t) = app.rekey.float().map(KeyFloat::target) else { return };
    let mut keys = app.keys.keys_of(t.pane, t.action);
    keys.retain(|k| *k != t.key);
    if keys.is_empty() && crate::keys::frequent(t.pane, t.action) {
        let msg = format!("{} is the last key of {}: a frequent action keeps a key", t.key.label(), t.action);
        return app.rekey.update(Msg::Message { text: msg, suggestions: None });
    }
    save_keys(app, cmds, t, &keys, &format!("{}: {} removed", t.action, t.key.label()));
}

/// Write the keys, apply the keymap at once and say what changed; a failed write keeps the
/// float open with the error (REKEY-2, REKEY-16, REKEY-27).
fn save_keys(app: &mut App, cmds: &mut Commands, t: KeyTarget, keys: &[Key], word: &str) {
    cmds.push(Cmd::WriteKeys { config: app.rekey.config().to_path_buf(), profile: app.cfg.agent_env.profile.clone(), target: t, keys: keys.to_vec(), word: word.to_string() });
}
