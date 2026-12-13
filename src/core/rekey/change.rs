//! The new key of the float: it goes to the keymap when it is free, stays out with the reason and
//! suggestions when it clashes, and the write of the keys ends the change (REKEY-2, REKEY-3,
//! REKEY-9, REKEY-25, REKEY-27, REKEY-29, REKEY-31).
use super::{Choice, Cmd, KeyFloat, KeyTarget, KeysNow, Out, Rekey, hints};
use crate::keys::{Clash, Key, KeySeq, Keymap};
use crate::setup::config::Names;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

impl<A: Copy + PartialEq> Rekey<A> {
    /// A key while the float is open: `esc` closes it, any other key is the new key (REKEY-2,
    /// REKEY-3, REKEY-14). A key that starts a sequence where the action works waits for the
    /// second key, and `esc` drops it (NAV-19).
    pub(super) fn key(&mut self, k: &KeyEvent, keys: &Keymap, names: Option<&Names>) -> Vec<Out> {
        let Some(f) = self.float.as_mut() else {
            return Vec::new();
        };
        let (first, t) = (f.first.take(), f.target);
        let key = Key::from_event(k);
        let esc = k.code == KeyCode::Esc;
        match first {
            _ if esc && first.is_some() => Vec::new(),
            _ if esc => self.close(),
            Some(first) => self.take_key(
                KeySeq {
                    first,
                    then: Some(key),
                },
                keys,
                names,
            ),
            None if crate::keys::begins(keys, t.pane, key) => {
                self.float.iter_mut().for_each(|f| f.first = Some(key));
                Vec::new()
            }
            None => self.take_key(key.into(), keys, names),
        }
    }

    /// The new key: a free one goes to the keymap, one that clashes stays out, with the reason
    /// and suggestions.
    pub(super) fn take_key(
        &mut self,
        key: KeySeq,
        keys: &Keymap,
        names: Option<&Names>,
    ) -> Vec<Out> {
        let Some(f) = self.float.as_ref() else {
            return Vec::new();
        };
        let (t, choice) = (f.target, f.choice);
        if choice == Choice::Replace && key == t.key {
            return self.close();
        }
        if let Some(c) = crate::keys::clash(keys, t.pane, t.action, key) {
            return self.clash(key, c, keys, names);
        }
        // The new key once; it takes the place of the old key, or comes first (REKEY-9,
        // REKEY-25). A key of the action that it collides with goes: `g` and `g g` cannot both
        // work (NAV-19).
        let kept = keys.keys_of(t.pane, t.action).into_iter();
        let mut list: Vec<KeySeq> = kept.filter(|k| !k.collides(&key) || *k == t.key).collect();
        let at = list.iter().position(|k| *k == t.key);
        match at.filter(|_| choice == Choice::Replace) {
            Some(i) => list[i] = key,
            None => list.insert(0, key),
        }
        let word = match choice {
            Choice::Add => format!("{}: {} added", t.action, key.label()),
            Choice::Replace => format!("{} → {}", t.key.label(), key.label()),
        };
        vec![self.save(t, list, word)]
    }

    /// The pressed key clashes: the float shows why, and but for `esc` the suggestions of the
    /// rules and a question to the model (REKEY-3, REKEY-11).
    fn clash(&mut self, key: KeySeq, c: Clash, keys: &Keymap, names: Option<&Names>) -> Vec<Out> {
        let Some(t) = self.float.as_ref().map(KeyFloat::target) else {
            return Vec::new();
        };
        let near = [t.key, key];
        let suggestions =
            (c != Clash::Esc).then(|| crate::keys::suggest(keys, t.pane, t.action, &near, 3));
        let asks = suggestions.is_some();
        self.message(c.text(key), suggestions);
        if asks {
            return self.ask(key, names).into_iter().collect();
        }
        Vec::new()
    }

    /// One question to the model for the clash; the float does not wait (REKEY-3, REKEY-4,
    /// REKEY-6). The clash started the question (`message`).
    fn ask(&self, pressed: KeySeq, names: Option<&Names>) -> Option<Out> {
        let (api, f, names) = (self.api.as_ref()?, self.float.as_ref()?, names?);
        let t = f.target;
        let why = f.message.as_deref().unwrap_or_default();
        let help = names.fill(hints::help(t.pane, t.action));
        let prompt = hints::prompt(&self.keymap_text, t, pressed, why, &help);
        Some(Out::Do(Cmd::Ask {
            api: api.clone(),
            generation: self.generation,
            prompt,
        }))
    }

    /// `[remove]`: the key goes, but not the last key of a frequent action (REKEY-29,
    /// REKEY-31).
    pub(super) fn remove_key(&mut self, keys: &Keymap) -> Vec<Out> {
        let Some(t) = self.float.as_ref().map(KeyFloat::target) else {
            return Vec::new();
        };
        let mut list = keys.keys_of(t.pane, t.action);
        list.retain(|k| *k != t.key);
        if list.is_empty() && crate::keys::frequent(t.pane, t.action) {
            let label = t.key.label();
            let text = format!(
                "{label} is the last key of {}: a frequent action keeps a key",
                t.action
            );
            self.message(text, None);
            return Vec::new();
        }
        let word = format!("{}: {} removed", t.action, t.key.label());
        vec![self.save(t, list, word)]
    }

    /// Write the keys; the answer applies the keymap at once and says what changed (REKEY-2,
    /// REKEY-16).
    fn save(&self, target: KeyTarget, keys: Vec<KeySeq>, word: String) -> Out {
        let config = self.config.clone();
        Out::Do(Cmd::Write {
            config,
            target,
            keys,
            word,
        })
    }

    /// The keys are in their file: the keymap that the runtime read again applies at once, so the
    /// hints, the help and the keys show the change. A failed write keeps the float open with the
    /// error (REKEY-2, REKEY-27).
    pub(super) fn written(
        &mut self,
        word: &str,
        result: Result<Box<KeysNow>, String>,
        keys: &Keymap,
    ) -> Vec<Out> {
        let now = match result {
            Ok(now) => *now,
            Err(e) => {
                self.message(e, None);
                return Vec::new();
            }
        };
        let KeysNow {
            path,
            keys: mut map,
            problems,
            file,
        } = now;
        map.legacy = keys.legacy;
        let mut outs = vec![Out::Keymap {
            keys: Box::new(map),
            problems,
            file,
        }];
        outs.extend(self.close());
        outs.push(Out::Flash(format!("{word}, saved in {}", path.display())));
        outs
    }

    /// The answer of the current question gives the checked keys of the model; an answer of an
    /// older question, an empty one, or an error changes nothing (REKEY-5, REKEY-7, REKEY-13).
    pub(super) fn answer(&mut self, generation: u64, text: Option<String>, keys: &Keymap) {
        let text = text.filter(|_| generation == self.generation);
        let Some(f) = self.float.as_mut() else { return };
        let Some(text) = text else { return };
        let t = f.target;
        let words = hints::answer_keys(&text, |first| crate::keys::begins(keys, t.pane, first));
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let checked = crate::keys::checked(keys, t.pane, t.action, &words);
        if !checked.is_empty() {
            (f.suggestions, f.from_model) = (checked.into_iter().take(3).collect(), true);
        }
    }
}
