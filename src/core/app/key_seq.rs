//! Sequences of two keys (docs/zendo/panes/code-keys.md, NAV-19): the first key of a sequence
//! waits; the next key ends it, and runs the action of the sequence, or nothing where it is `esc` or
//! ends no sequence. There is no time limit.
use super::*;
use crate::keys::{Key, Keymap, Pane};

/// The first key of a sequence that waits, the pane where it came, and whether the layer `code`
/// took that key (NAV-18, NAV-19, NAV-27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub first: Key,
    pub pane: Pane,
    pub code: bool,
}

/// What a key is for the sequences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seq {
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
/// key `k` (NAV-18, NAV-27), then `pane`.
fn layers(code: bool, pane: Pane) -> impl Iterator<Item = Pane> {
    code.then_some(Pane::Code).into_iter().chain([pane])
}

/// A key in `pane` after the sequence `waiting`: it ends that sequence where it waits in `pane`, or
/// starts one where a pane of the layers has a sequence that starts with it and no layer before
/// has the key alone. A sequence that waits in another pane drops. The layer `code` counts at the
/// second key where it took the first key and the document is still served: the document can be
/// another one than at the first key, and in write mode the second key may be one that types
/// (NAV-18, NAV-19, NAV-27).
pub(crate) fn take(app: &mut App, pane: Pane, k: &KeyEvent, waiting: Option<Waiting>) -> Seq {
    let served = crate::core::app::code_nav::layer(app, pane);
    let takes = crate::core::app::code_nav::layer_takes(app, pane, k);
    let mut waiting = waiting;
    let seq = step(&app.keys, &mut waiting, pane, served, takes, k);
    app.key_seq = waiting;
    seq
}

/// The step of `take` with the keymap `keys` and the sequence `waiting`; `served`: the layer `code`
/// stands over `pane`; `takes`: it takes the key `k` there.
fn step(keys: &Keymap, waiting: &mut Option<Waiting>, pane: Pane, served: bool, takes: bool, k: &KeyEvent) -> Seq {
    if let Some(w) = waiting.take().filter(|w| w.pane == pane) {
        let then = |p: Pane| keys.then(p, w.first, k).map(|name| Seq::Act(p, name));
        return if k.code == KeyCode::Esc { Seq::Dropped } else { layers(w.code && served, pane).find_map(then).unwrap_or(Seq::Dropped) };
    }
    let code = served && takes;
    for p in layers(code, pane) {
        if keys.local(p, k).is_some() {
            return Seq::None;
        }
        if keys.starts(p, k) {
            *waiting = Some(Waiting { first: Key::from_event(k), pane, code });
            return Seq::Waits;
        }
    }
    Seq::None
}

/// The keys that can follow the first key of the sequence that waits, with their actions, the keys
/// of `code` first: the status bar shows them (NAV-19).
pub fn follows(app: &App) -> Option<(Key, Vec<(Key, &'static str)>)> {
    let w = app.key_seq.filter(|w| w.pane == crate::core::app::input::key_pane(app))?;
    let code = w.code && crate::core::app::code_nav::layer(app, w.pane);
    let mut all: Vec<(Key, &'static str)> = Vec::new();
    for (then, name) in layers(code, w.pane).flat_map(|p| app.keys.follows(p, w.first)) {
        if !all.iter().any(|(k, _)| *k == then) {
            all.push((then, name));
        }
    }
    Some((w.first, all))
}

#[cfg(test)]
#[path = "key_seq_tests.rs"]
mod tests;
