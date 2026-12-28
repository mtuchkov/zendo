//! Sequences of two keys, a component (docs/zendo/panes/code-keys.md, NAV-19; COMP-1): the first key
//! of a sequence waits; the next key ends it, and runs the action of the sequence, or nothing where
//! it is `esc` or ends no sequence. There is no time limit. The root tells which pane gets the key
//! and whether the layer `code` stands over it and takes the key (NAV-18, NAV-27); the keymap
//! names the sequences.
use crate::keys::{Key, Keymap, Pane};
use crate::keys::{KeyCode, KeyEvent};

/// The first key of a sequence that waits, the pane where it came, and whether the layer `code`
/// took that key (NAV-18, NAV-19, NAV-27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Waiting {
    first: Key,
    pane: Pane,
    code: bool,
}

/// The sequences of keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeySeq {
    /// The sequence that waits for its second key.
    waiting: Option<Waiting>,
    /// The sequence that waited when the key that the root handles now came: only that key can end
    /// it.
    came: Option<Waiting>,
}

/// What the status bar draws of the sequences (NAV-19, VIEW-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The first key of the sequence that waits, and the keys that can follow it with their
    /// actions; none while no sequence waits.
    pub waits: Option<(Key, Vec<(Key, &'static str)>)>,
}

/// A message of the sequences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A key came. The sequence that waits goes on only where the key reaches the sequences
    /// (`Key`); a key that an overlay, the hover or another pane takes drops it (NAV-19).
    Came,
    /// The key `key` reached the sequences in `pane`; `served`: the layer `code` stands over the
    /// pane; `takes`: it takes the key there.
    Key {
        pane: Pane,
        served: bool,
        takes: bool,
        key: KeyEvent,
    },
    /// Input that is no key, as the mouse: the sequence that waits drops.
    Drop,
}

/// What a key is for the sequences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seq {
    /// No sequence: the key goes on as a key alone.
    None,
    /// The key started a sequence: it waits.
    Waits,
    /// The key ended the sequence with no action: `esc`, or a key that ends none.
    Dropped,
    /// The key ended the sequence of this action of this pane.
    Act(Pane, &'static str),
}

/// The panes whose keys count, the first first: the layer `code` over `pane` where it takes the
/// key (NAV-18, NAV-27), then `pane`.
fn layers(code: bool, pane: Pane) -> impl Iterator<Item = Pane> {
    code.then_some(Pane::Code).into_iter().chain([pane])
}

impl KeySeq {
    /// The message changes the sequences, with the keymap `keys`; a key tells what it is for them.
    pub fn update(&mut self, msg: Msg, keys: &Keymap) -> Seq {
        match msg {
            Msg::Came => self.came = self.waiting.take(),
            Msg::Drop => (self.waiting, self.came) = (None, None),
            Msg::Key {
                pane,
                served,
                takes,
                key,
            } => {
                let mut waiting = self.came.take();
                let seq = step(keys, &mut waiting, pane, served, takes, &key);
                self.waiting = waiting;
                return seq;
            }
        }
        Seq::None
    }

    /// The key that the root handles now came while a sequence waited in `pane`: it can end that
    /// sequence (NAV-19).
    pub fn waited_in(&self, pane: Pane) -> bool {
        self.came.is_some_and(|w| w.pane == pane)
    }

    /// What the status bar draws of the sequences in `pane` (NAV-19, VIEW-1): the first key of the
    /// sequence that waits there, and the keys that can follow it with their actions, the keys of
    /// `code` first where `served`: the layer `code` stands over the pane.
    pub fn view(&self, keys: &Keymap, pane: Pane, served: bool) -> Shown {
        let waits = self.waiting.filter(|w| w.pane == pane);
        Shown {
            waits: waits.map(|w| (w.first, follows(keys, w, served))),
        }
    }
}

/// The keys that can follow the first key of the sequence `w`, with their actions, each key once:
/// the keys of `code` first where the layer took the first key and is still `served`.
fn follows(keys: &Keymap, w: Waiting, served: bool) -> Vec<(Key, &'static str)> {
    let mut all: Vec<(Key, &'static str)> = Vec::new();
    for (then, name) in layers(w.code && served, w.pane).flat_map(|p| keys.follows(p, w.first)) {
        if !all.iter().any(|(k, _)| *k == then) {
            all.push((then, name));
        }
    }
    all
}

/// A key in `pane` after the sequence `waiting`: it ends that sequence where it waits in `pane`, or
/// starts one where a pane of the layers has a sequence that starts with it and no layer before
/// has the key alone. A sequence that waits in another pane drops. The layer `code` counts at the
/// second key where it took the first key and the document is still served: the document can be
/// another one than at the first key, and in write mode the second key may be one that types
/// (NAV-18, NAV-19, NAV-27).
fn step(
    keys: &Keymap,
    waiting: &mut Option<Waiting>,
    pane: Pane,
    served: bool,
    takes: bool,
    k: &KeyEvent,
) -> Seq {
    if let Some(w) = waiting.take().filter(|w| w.pane == pane) {
        let then = |p: Pane| keys.then(p, w.first, k).map(|name| Seq::Act(p, name));
        return if k.code == KeyCode::Esc {
            Seq::Dropped
        } else {
            layers(w.code && served, pane)
                .find_map(then)
                .unwrap_or(Seq::Dropped)
        };
    }
    let code = served && takes;
    for p in layers(code, pane) {
        if keys.local(p, k).is_some() {
            return Seq::None;
        }
        if keys.starts(p, k) {
            *waiting = Some(Waiting {
                first: Key::from_event(k),
                pane,
                code,
            });
            return Seq::Waits;
        }
    }
    Seq::None
}

#[cfg(test)]
#[path = "key_seq_tests.rs"]
mod tests;
