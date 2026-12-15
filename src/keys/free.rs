//! The free-key rules (WIZARD-10): which keys an action can take. The key float uses them for its
//! clashes and its suggestions, and checks each key of the model with them (REKEY-3, REKEY-7,
//! REKEY-11, REKEY-28, ADR 0013).
use super::{Key, KeyCode, KeySeq, Keymap, Pane, sequence_in};
use std::collections::HashSet;

/// Why a key is not free for an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clash {
    /// Another action has the key, or a key that collides with it: its pane, its name and that key
    /// (NAV-19).
    Taken(Pane, &'static str, KeySeq),
    /// A key without ctrl or alt, where the user types text.
    Text,
    /// `esc` stays fixed (REKEY-28, PANES-48).
    Esc,
    /// A sequence of two keys cannot work in the pane: the pane takes one key, or its first key
    /// types there (NAV-19).
    Sequence(Pane),
}

impl Clash {
    /// What the float says about the clash: `tab: global · next_pane`; for a key alone and a
    /// sequence that starts with it, the key that is there: `g g: read · top` (NAV-19).
    pub fn text(&self, key: KeySeq) -> String {
        match self {
            Clash::Taken(p, n, there) => format!("{}: {} · {n}", there.label(), p.name()),
            Clash::Text => format!(
                "{}: it types text there; take a key with ctrl or alt",
                key.label()
            ),
            Clash::Esc => "esc stays fixed: it leaves a mode, a float or a box".to_string(),
            Clash::Sequence(pane) => sequence_in(*pane, key).err().unwrap_or_default(),
        }
    }
}

/// The panes whose keys count for an action of `pane`: the pane, the panes that come before it or
/// after it, and the global pane; for a global action, every pane.
fn related(pane: Pane) -> Vec<Pane> {
    match pane {
        Pane::Global => Pane::ALL.to_vec(),
        // The layer `code` stands over `read` and `write` (NAV-18): a key of one clashes with the other.
        Pane::Read => vec![pane, Pane::Code, Pane::Global],
        Pane::Write => vec![pane, Pane::Selected, Pane::Code, Pane::Global],
        // A key of `code` hides a key of `read` on purpose (NAV-20); write mode keeps its keys.
        Pane::Code => vec![pane, Pane::Write, Pane::Selected, Pane::Global],
        Pane::Chat => vec![pane, Pane::Selected, Pane::Global],
        Pane::Selected => vec![pane, Pane::Write, Pane::Chat, Pane::Global],
        // The fields take the keys of `[textbox]` and of their box before the global keys.
        Pane::List | Pane::Question => vec![pane, Pane::Field],
        Pane::Field => vec![pane, Pane::List, Pane::Question],
        Pane::Theme => vec![pane],
        p => vec![p, Pane::Global],
    }
}

/// Why `key` is not free for `action` of `pane`, or None when it is free. A key of the action
/// itself is free.
pub fn clash(map: &Keymap, pane: Pane, action: &str, key: KeySeq) -> Option<Clash> {
    if key.keys().any(|k| k.code == KeyCode::Esc) {
        return Some(Clash::Esc);
    }
    if map.keys_of(pane, action).contains(&key) {
        return None;
    }
    if sequence_in(pane, key).is_err() {
        return Some(Clash::Sequence(pane));
    }
    let plain = matches!(key.first.code, KeyCode::Char(_)) && !key.first.ctrl && !key.first.alt;
    if plain
        && matches!(
            pane,
            Pane::Global | Pane::Write | Pane::Chat | Pane::Field | Pane::List | Pane::Question
        )
    {
        return Some(Clash::Text);
    }
    // A key alone and a sequence that starts with it cannot both work (NAV-19).
    let others = |p: Pane| {
        map.colliding(p, key)
            .into_iter()
            .find(|(_, n)| *n != action)
            .map(|(k, n)| Clash::Taken(p, n, k))
    };
    related(pane).into_iter().find_map(others)
}

/// The key `key` starts a sequence in a pane whose keys count for an action of `pane`: the key
/// float waits for the second key (NAV-19).
pub fn begins(map: &Keymap, pane: Pane, key: Key) -> bool {
    let works = sequence_in(
        pane,
        KeySeq {
            first: key,
            then: Some(key),
        },
    )
    .is_ok();
    works && related(pane).into_iter().any(|p| map.begins(p, key))
}

/// A free key that is not a key of the action yet: a new key for it.
fn new_and_free(map: &Keymap, pane: Pane, action: &str, key: KeySeq) -> bool {
    !map.keys_of(pane, action).contains(&key) && clash(map, pane, action, key).is_none()
}

/// The same letter or function key with other modifiers: alt, ctrl, ctrl-shift, alt-shift. Other
/// keys, as `tab`, give none: the OS often takes them with a modifier.
fn variants(k: KeySeq) -> Vec<KeySeq> {
    let name = match k.first.code {
        _ if k.is_seq() => return Vec::new(),
        KeyCode::Char(c) if c.is_ascii_alphanumeric() => c.to_ascii_lowercase().to_string(),
        KeyCode::F(n) => format!("f{n}"),
        _ => return Vec::new(),
    };
    // Through the text of the keymap file: each key comes as a key event gives it (`alt-B`).
    ["alt-", "ctrl-", "ctrl-shift-", "alt-shift-"]
        .iter()
        .filter_map(|m| KeySeq::parse(&format!("{m}{name}")).ok())
        .collect()
}

/// Up to `n` free keys for an action, by the rules: the keys of `near` (the old key, then the
/// pressed key) with other modifiers first, then `alt` and the letters of the action name, then any `alt` letter, then the
/// function keys (REKEY-11).
pub fn suggest(map: &Keymap, pane: Pane, action: &str, near: &[KeySeq], n: usize) -> Vec<KeySeq> {
    let alt = |c: char| {
        KeySeq::from(Key {
            code: KeyCode::Char(c),
            ctrl: false,
            alt: true,
            shift: false,
        })
    };
    let named = action.chars().filter(char::is_ascii_lowercase).map(alt);
    let letters = ('a'..='z').map(alt);
    let fkeys = (1..=12).map(|i| {
        KeySeq::from(Key {
            code: KeyCode::F(i),
            ctrl: false,
            alt: false,
            shift: false,
        })
    });
    let mut seen = HashSet::new();
    near.iter()
        .copied()
        .flat_map(variants)
        .chain(named)
        .chain(letters)
        .chain(fkeys)
        .filter(|k| seen.insert(*k) && new_and_free(map, pane, action, *k))
        .take(n)
        .collect()
}

/// The keys of `specs` that parse and are new and free for the action, each once: the check of
/// the suggestions of the model (REKEY-7).
pub fn checked(map: &Keymap, pane: Pane, action: &str, specs: &[&str]) -> Vec<KeySeq> {
    let mut seen = HashSet::new();
    specs
        .iter()
        .filter_map(|s| KeySeq::parse(s).ok())
        .filter(|k| seen.insert(*k) && new_and_free(map, pane, action, *k))
        .collect()
}

/// The actions that the status bar shows as hints: the frequently used actions, until zendo ships
/// the usage counts from real use (PANES-18). Their last key does not go (REKEY-31).
const FREQUENT: &[(Pane, &[&str])] = &[
    (
        Pane::Global,
        &[
            "next_pane",
            "next_session",
            "help",
            "toggle_tree",
            "terminal",
            "terminal_run",
            "quit",
        ],
    ),
    (
        Pane::Read,
        &[
            "down",
            "up",
            "left",
            "right",
            "select_down",
            "select_up",
            "select_left",
            "select_right",
            "ask",
            "say",
            "add_to_chat",
            "chat",
            "write",
            "help",
            "split",
            "copy",
            "back",
        ],
    ),
    (
        Pane::Write,
        &[
            "done",
            "chat",
            "add_to_chat",
            "say",
            "bold",
            "italic",
            "underline",
            "toggle_tree",
            "delta",
        ],
    ),
    (
        Pane::Chat,
        &["send", "newline", "new_thread", "handoff", "back"],
    ),
    (Pane::Selected, &["copy", "cut"]),
    (
        Pane::Transcript,
        &["down", "select_down", "copy", "add_to_chat", "input"],
    ),
    (
        Pane::Tree,
        &[
            "down",
            "open",
            "view",
            "notes",
            "search",
            "add_to_chat",
            "rename",
            "move",
            "delete",
            "close",
        ],
    ),
    (Pane::Delta, &["base", "ask", "recap", "close"]),
    (Pane::Session, &["leave"]),
    (Pane::List, &["down", "up", "open", "next_mode", "regex"]),
    (Pane::Theme, &["down", "keep"]),
    (Pane::Question, &["ok", "yes"]),
];

/// The action is frequently used: it keeps at least one key (PANES-18, REKEY-31).
pub fn frequent(pane: Pane, action: &str) -> bool {
    FREQUENT
        .iter()
        .any(|(p, names)| *p == pane && names.contains(&action))
}

#[cfg(test)]
#[path = "free_tests.rs"]
mod tests;
