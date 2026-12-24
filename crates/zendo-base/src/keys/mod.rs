//! The keymap: for each pane, the actions (`Act`) and their keys. The default keys are in
//! resources/keymap-{linux,mac}.toml; a keymap file of the user (`keymap` in the config) changes
//! them, and `[keys.<pane>]` in `~/.zendo/config.toml` changes single keys after the file:
//!
//! ```text
//! [keys.read]
//! add_to_chat = ["+", "m"]
//! ```
//!
//! A key is a name with modifiers (`j`, `J`, `+`, `ctrl-b`, `shift-down`, `enter`, `pageup`, `f1`…)
//! and `Key::parse` lists them; a key of the keymap can be a sequence of two keys with a space,
//! as `g d` (`KeySeq`, NAV-19). The keys of a pane come first, then the global keys. While text is
//! selected where the user writes, the keys of `[selection]` come before both.

mod act;
mod actions;
mod event;
mod free;
mod key;
mod legacy;
mod modifiers;
mod mouse;
mod pane;
mod seq;

pub use act::{
    Act, ChatAct, ChipAct, CodeAct, DateAct, DeltaAct, FieldAct, GlobalAct, Input, ListAct,
    PaneAct, QuestionAct, ReadAct, SelectedAct, SessionAct, ThemeAct, TipAct, ToolsAct,
    TranscriptAct, TreeAct, WriteAct, may_type, plain, typed, types_text,
};
pub use actions::ACTIONS;
pub use event::{KeyCode, KeyEvent, KeyEventKind, MediaKeyCode, ModifierKeyCode};
pub use free::{Clash, begins, checked, clash, frequent, suggest};
pub use key::Key;
pub use modifiers::KeyModifiers;
pub use mouse::{MouseButton, MouseEvent, MouseEventKind};
pub use pane::{Action, Group, Pane};
pub use seq::{KEYS_APART, KeySeq, SEQUENCE_PANES, sequence_in};

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

/// The default keys on Linux.
pub const LINUX_KEYMAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/keymap-linux.toml"
));
/// The default keys on the Mac: alt-} for the previous session, because Apple Terminal sends alt-[
/// as ESC [, the start of a CSI sequence (TERM-49).
pub const MAC_KEYMAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/keymap-mac.toml"
));
/// The default keys of this system, as zendo ships them: `zendo keymap` prints the file.
pub const DEFAULT_KEYMAP: &str = if cfg!(target_os = "macos") {
    MAC_KEYMAP
} else {
    LINUX_KEYMAP
};

/// The default keys, read once.
fn default_keys() -> &'static KeyConfig {
    static KEYS: OnceLock<KeyConfig> = OnceLock::new();
    KEYS.get_or_init(|| toml::from_str(DEFAULT_KEYMAP).expect("the default keymap parses"))
}

/// One key or a list of keys in the config.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KeySpec {
    One(String),
    Many(Vec<String>),
}

impl KeySpec {
    fn list(&self) -> Vec<&str> {
        match self {
            KeySpec::One(s) => vec![s.as_str()],
            KeySpec::Many(v) => v.iter().map(String::as_str).collect(),
        }
    }
}

/// `[keys.<pane>] <action> = "key"` or `["key", "key"]`.
pub type KeyConfig = BTreeMap<String, BTreeMap<String, KeySpec>>;

#[derive(Clone, Debug, Default)]
pub struct Keymap {
    by_key: HashMap<(Pane, KeySeq), &'static str>,
    keys: HashMap<(Pane, &'static str), Vec<KeySeq>>,
    /// The terminal has no kitty keyboard protocol: ctrl-shift-k comes as ctrl-k.
    pub legacy: bool,
}

impl Keymap {
    /// The keys in three layers: the default keymap, the keymap file of the user, and `[keys]` of the
    /// config; a later layer gives an action other keys. Also the problems of the user's layers:
    /// unknown panes, actions and keys. The keys of the layer before stay for those.
    pub fn new(file: Option<&KeyConfig>, cfg: &KeyConfig) -> (Keymap, Vec<String>) {
        let layers: Vec<(&str, &KeyConfig)> = file
            .map(|f| ("keymap", f))
            .into_iter()
            .chain([("keys", cfg)])
            .collect();
        let mut problems: Vec<String> = layers
            .iter()
            .flat_map(|(name, l)| unknown(name, l))
            .collect();
        let mut map = Keymap::default();
        let mut custom = HashSet::new();
        for act in ACTIONS {
            let mut keys =
                parse_keys(default_keys(), act, "default", &mut Vec::new()).unwrap_or_default();
            for (name, l) in &layers {
                if let Some(mine) = parse_keys(l, act, name, &mut problems) {
                    keys = mine;
                    custom.insert((act.pane, act.name));
                }
            }
            map.keys.insert((act.pane, act.name), keys);
        }
        map.by_key = owners(&map, &custom, &mut problems);
        map.over_read(&custom, &mut problems);
        // An action lists only the keys that do it: the help and the hints show no dead key.
        let by_key = &map.by_key;
        map.keys.iter_mut().for_each(|((pane, name), keys)| {
            keys.retain(|k| by_key.get(&(*pane, *k)) == Some(name))
        });
        (map, problems)
    }

    pub fn defaults() -> Keymap {
        Keymap::new(None, &KeyConfig::new()).0
    }

    /// The action of this key in this pane; else the global action.
    pub fn action(&self, pane: Pane, k: &KeyEvent) -> Option<&'static str> {
        let key = Key::from_event(k);
        let exact = self
            .by_key
            .get(&(pane, key.into()))
            .or_else(|| self.by_key.get(&(Pane::Global, key.into())))
            .copied();
        exact
            .or_else(|| self.shifted(pane, key))
            .or_else(|| self.shifted(Pane::Global, key))
    }

    /// The action of this key in this pane only.
    pub fn local(&self, pane: Pane, k: &KeyEvent) -> Option<&'static str> {
        let key = Key::from_event(k);
        self.by_key
            .get(&(pane, key.into()))
            .copied()
            .or_else(|| self.shifted(pane, key))
    }

    /// The keys of an action, for the help: `j · ↓`; a space stands only inside a sequence, as
    /// `g g · home` (NAV-19).
    pub fn label(&self, pane: Pane, name: &str) -> String {
        self.keys
            .iter()
            .find(|((p, n), _)| *p == pane && *n == name)
            .map(|(_, ks)| {
                ks.iter()
                    .map(KeySeq::label)
                    .collect::<Vec<_>>()
                    .join(KEYS_APART)
            })
            .unwrap_or_default()
    }

    /// The first key of an action, for a hint or a message; `None` when the action has no key
    /// (PANES-28, PANES-29).
    pub fn key(&self, pane: Pane, name: &str) -> Option<String> {
        Some(self.first(pane, name)).filter(|k| !k.is_empty())
    }

    /// A hint: the first key of an action and `text`; empty when the action has no key (PANES-29).
    pub fn hint(&self, pane: Pane, name: &str, text: &str) -> String {
        self.key(pane, name)
            .map(|k| format!("{k}{text}"))
            .unwrap_or_default()
    }

    /// The action has the first key that zendo ships for it.
    pub fn has_default_key(&self, pane: Pane, name: &str) -> bool {
        static DEFAULTS: OnceLock<Keymap> = OnceLock::new();
        self.first(pane, name) == DEFAULTS.get_or_init(Keymap::defaults).first(pane, name)
    }

    /// The action of a key in one pane, without the global keys and the legacy keys.
    pub fn owner(&self, pane: Pane, key: KeySeq) -> Option<&'static str> {
        self.by_key.get(&(pane, key)).copied()
    }

    /// The keys of one pane that collide with `key`, with their actions: the same key, a key alone
    /// that is the first key of the sequence `key`, or a sequence that starts with the key `key`
    /// (NAV-19).
    pub fn colliding(&self, pane: Pane, key: KeySeq) -> Vec<(KeySeq, &'static str)> {
        let mut all: Vec<(KeySeq, &'static str)> = self
            .by_key
            .iter()
            .filter(|((p, k), _)| *p == pane && k.collides(&key))
            .map(|((_, k), n)| (*k, *n))
            .collect();
        // The same key first, then in the order of the labels: the same answer each time.
        all.sort_by_key(|(k, _)| (*k != key, k.label()));
        all
    }

    /// All keys of an action, the first first.
    pub fn keys_of(&self, pane: Pane, name: &str) -> Vec<KeySeq> {
        self.keys
            .iter()
            .find(|((p, n), _)| *p == pane && *n == name)
            .map(|(_, ks)| ks.clone())
            .unwrap_or_default()
    }

    /// The first key of an action, for the status bar.
    pub fn first(&self, pane: Pane, name: &str) -> String {
        self.keys
            .iter()
            .find(|((p, n), _)| *p == pane && *n == name)
            .and_then(|(_, ks)| ks.first())
            .map(KeySeq::label)
            .unwrap_or_default()
    }
}

/// Panes that zendo had: their keys in a keymap file do nothing, without a problem. `notes` went
/// into the tree as the Notes view (FILES-69).
const RETIRED_PANES: [&str; 1] = ["notes"];

/// The panes and actions of a layer that zendo does not know.
fn unknown(layer: &str, cfg: &KeyConfig) -> Vec<String> {
    old_sessions(layer, cfg)
        .into_iter()
        .chain(unknown_actions(layer, cfg))
        .collect()
}

/// SESSIONS-23: the agent sessions count from 0 now. A layer with `session_1` and no `session_0` is
/// from before: its keys go to the next session.
fn old_sessions(layer: &str, cfg: &KeyConfig) -> Option<String> {
    let global = cfg.get("global")?;
    let old = global.contains_key("session_5")
        || global.keys().any(|k| k.starts_with("session_")) && !global.contains_key("session_0");
    old.then(|| format!("[{layer}.global]: the agent sessions count from 0 now: session_0 is the main checkout, and session_5 is session_4; check the session_ keys"))
}

/// The panes and actions that zendo does not know.
fn unknown_actions(layer: &str, cfg: &KeyConfig) -> Vec<String> {
    cfg.iter()
        .filter(|(pane, _)| !RETIRED_PANES.contains(&pane.as_str()))
        .flat_map(|(pane, actions)| match Pane::from_name(pane) {
            None => vec![format!(
                "[{layer}.{pane}]: no such pane (panes: {})",
                Pane::ALL.map(Pane::name).join(", ")
            )],
            Some(p) => actions
                .keys()
                .filter(|n| !ACTIONS.iter().any(|a| a.pane == p && a.name == *n))
                .map(|n| format!("[{layer}.{pane}] {n}: no such action"))
                .collect(),
        })
        .collect()
}

/// The keys that a layer gives an action: None when it gives none, or none that parse; an empty
/// list is no key (REKEY-29).
fn parse_keys(
    cfg: &KeyConfig,
    act: &Action,
    layer: &str,
    problems: &mut Vec<String>,
) -> Option<Vec<KeySeq>> {
    let list = cfg
        .get(act.pane.name())
        .and_then(|m| m.get(act.name))?
        .list();
    let keys: Vec<KeySeq> = list
        .iter()
        .filter_map(|s| {
            KeySeq::parse(s)
                .and_then(|k| sequence_in(act.pane, k))
                .map_err(|e| {
                    problems.push(format!("[{layer}.{}] {}: {e}", act.pane.name(), act.name))
                })
                .ok()
        })
        .collect();
    (list.is_empty() || !keys.is_empty()).then_some(keys)
}

/// Which action a key does in each pane. A key goes to the first action that has it; a key that the
/// user set goes to the user's action. Two actions of one layer with one key are a problem, and so
/// are a key alone and a sequence that starts with it (NAV-19).
fn owners(
    map: &Keymap,
    custom: &HashSet<(Pane, &'static str)>,
    problems: &mut Vec<String>,
) -> HashMap<(Pane, KeySeq), &'static str> {
    let mut owner: HashMap<(Pane, KeySeq), (&'static str, bool)> = HashMap::new();
    for act in ACTIONS {
        let mine = custom.contains(&(act.pane, act.name));
        for k in &map.keys[&(act.pane, act.name)] {
            let others: Vec<(KeySeq, &'static str, bool)> = owner
                .iter()
                .filter(|((p, o), _)| *p == act.pane && o.collides(k))
                .map(|((_, o), (n, m))| (*o, *n, *m))
                .collect();
            // The keys of the user win over the defaults; else the first action keeps its key.
            if others.iter().all(|(_, _, other_mine)| mine && !other_mine) {
                for (o, _, _) in &others {
                    owner.remove(&(act.pane, *o));
                }
                owner.insert((act.pane, *k), (act.name, mine));
                continue;
            }
            for (o, other, _) in others
                .iter()
                .filter(|(_, _, other_mine)| *other_mine == mine)
            {
                let why = if o == k {
                    format!("{} is also the key of {other}", k.label())
                } else {
                    format!(
                        "{} and {} of {other} start with the same key",
                        k.label(),
                        o.label()
                    )
                };
                problems.push(format!("[{}] {}: {why}", act.pane.name(), act.name));
            }
        }
    }
    owner.into_iter().map(|(k, (n, _))| (k, n)).collect()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
