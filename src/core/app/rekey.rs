//! The change of a key in place (docs/zendo/panes/key-change.md): a click on a key of the status
//! bar or of the help makes it a button, a click on the button opens the key float, and the next
//! key replaces the key, joins the keys of the action, or a click removes it.
use super::*;
use crate::keys::{Clash, Key};

#[path = "rekey_model.rs"]
mod model;
pub use model::{Active, Choice, FloatButton, KeyFloat, KeyTarget, Msg, Rekey};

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
    let (t, choice) = (f.target(), f.choice());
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
