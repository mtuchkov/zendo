//! A key of the keymap: one key, or a sequence of two keys written with a space, as `g d`
//! (docs/zendo/panes/code-keys.md, NAV-19).
use super::{ACTIONS, Action, Key, KeyCode, KeyEvent, Keymap, Pane};
use std::collections::HashSet;
use std::iter;

/// What stands between the keys of one action where they are listed: a space stands inside a
/// sequence, as `g d` (NAV-19).
pub const KEYS_APART: &str = " · ";

/// One key, or a sequence of two keys: `then` is the second key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeySeq {
    pub first: Key,
    pub then: Option<Key>,
}

impl From<Key> for KeySeq {
    fn from(first: Key) -> KeySeq {
        KeySeq { first, then: None }
    }
}

impl KeySeq {
    /// The key of the keymap file: one key, or two keys with a space, as `g d` (NAV-19).
    pub fn parse(s: &str) -> Result<KeySeq, String> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        match parts[..] {
            [] => Err("an empty key".into()),
            [one] => Key::parse(one).map(KeySeq::from),
            [first, then] => Ok(KeySeq {
                first: Key::parse(first)?,
                then: Some(Key::parse(then)?),
            }),
            _ => Err(format!("\"{s}\": a sequence has two keys at most")),
        }
    }

    /// A sequence of two keys.
    pub fn is_seq(&self) -> bool {
        self.then.is_some()
    }

    /// The keys one after the other.
    pub fn keys(&self) -> impl Iterator<Item = Key> {
        iter::once(self.first).chain(self.then)
    }

    /// As the keymap file writes it, so that `parse` gives it back: `alt-b`, `g d` (REKEY-16).
    pub fn spec(&self) -> String {
        self.keys().map(|k| k.spec()).collect::<Vec<_>>().join(" ")
    }

    /// A short label for the help and the status bar: `^b`, `g d`.
    pub fn label(&self) -> String {
        self.keys().map(|k| k.label()).collect::<Vec<_>>().join(" ")
    }

    /// Two keys of one pane that cannot both work: the same key, or a key alone that is the first
    /// key of a sequence (NAV-19).
    pub fn collides(&self, other: &KeySeq) -> bool {
        self == other || self.first == other.first && (self.then.is_none() || other.then.is_none())
    }
}

/// The panes whose keys a sequence can be: the panes of the screen and the layer `code`; the
/// global keys, the keys of `[selection]` and those of the boxes and lists over the screen take
/// one key (NAV-19).
pub const SEQUENCE_PANES: [Pane; 8] = [
    Pane::Read,
    Pane::Write,
    Pane::Chat,
    Pane::Transcript,
    Pane::Tree,
    Pane::Delta,
    Pane::Tools,
    Pane::Code,
];

/// The key `key` of an action of `pane`, or why a sequence cannot be a key there: a pane that takes
/// one key, or a first key that types where the user types, which would make each typed char wait
/// (NAV-19, NAV-27).
pub fn sequence_in(pane: Pane, key: KeySeq) -> Result<KeySeq, String> {
    let panes = || SEQUENCE_PANES.map(Pane::name).join(", ");
    let types = |k: Key| !matches!(k.code, KeyCode::F(_)) && !k.ctrl && !k.alt;
    match key {
        k if !k.is_seq() => Ok(k),
        k if !SEQUENCE_PANES.contains(&pane) => Err(format!(
            "{}: a sequence of two keys works only in {}",
            k.label(),
            panes()
        )),
        k if matches!(pane, Pane::Write | Pane::Chat) && types(k.first) => Err(format!(
            "{}: its first key types text in {}; take one with ctrl or alt",
            k.label(),
            pane.name()
        )),
        k => Ok(k),
    }
}

impl Keymap {
    /// The layer `code` over read mode (NAV-18): a key alone of read mode that the user set takes
    /// the place of a sequence of `code` of the defaults that starts with it, as a key of the user
    /// does within a pane; where both are of the user, the sequence of `code` hides the key in a
    /// code file, and that is a problem (NAV-19).
    pub(super) fn over_read(
        &mut self,
        custom: &HashSet<(Pane, &'static str)>,
        problems: &mut Vec<String>,
    ) {
        let seqs: Vec<(KeySeq, &'static str)> = self
            .by_key
            .iter()
            .filter(|((p, k), _)| *p == Pane::Code && k.is_seq())
            .map(|((_, k), n)| (*k, *n))
            .collect();
        for (seq, code) in seqs {
            let Some(read) = self.owner(Pane::Read, seq.first.into()) else {
                continue;
            };
            match (
                custom.contains(&(Pane::Read, read)),
                custom.contains(&(Pane::Code, code)),
            ) {
                (true, false) => drop(self.by_key.remove(&(Pane::Code, seq))),
                (true, true) => problems.push(format!(
                    "[read] {read}: {} of code.{code} hides it in a code file whose server runs",
                    seq.label()
                )),
                _ => {}
            }
        }
    }

    /// The key `k` is the first key of a sequence of `pane` (NAV-19).
    pub fn starts(&self, pane: Pane, k: &KeyEvent) -> bool {
        self.begins(pane, Key::from_event(k))
    }

    /// The key `key` is the first key of a sequence of `pane` (NAV-19).
    pub fn begins(&self, pane: Pane, key: Key) -> bool {
        self.alike(key).any(|first| {
            self.by_key
                .keys()
                .any(|(p, s)| *p == pane && s.first == first && s.is_seq())
        })
    }

    /// The action of the sequence of the key `first` and the key `k` in `pane` (NAV-19).
    pub fn then(&self, pane: Pane, first: Key, k: &KeyEvent) -> Option<&'static str> {
        let then = Key::from_event(k);
        let seqs = self.alike(first).flat_map(|f| {
            self.alike(then).map(move |t| KeySeq {
                first: f,
                then: Some(t),
            })
        });
        seqs.collect::<Vec<_>>()
            .into_iter()
            .find_map(|s| self.owner(pane, s))
    }

    /// The keys that can follow the key `first` in `pane`, with their actions, in the order of the
    /// help: the status bar shows them while the sequence waits (NAV-19).
    pub fn follows(&self, pane: Pane, first: Key) -> Vec<(Key, &'static str)> {
        let firsts: Vec<Key> = self.alike(first).collect();
        let reachable = |s: &KeySeq, name: &str| {
            firsts.contains(&s.first) && self.owner(pane, *s) == Some(name)
        };
        let of = |a: &Action| {
            self.keys_of(pane, a.name)
                .into_iter()
                .filter(|s| reachable(s, a.name))
                .filter_map(|s| s.then.map(|t| (t, a.name)))
                .collect::<Vec<_>>()
        };
        ACTIONS
            .iter()
            .filter(|a| a.pane == pane)
            .flat_map(of)
            .collect()
    }
}
