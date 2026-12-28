//! The badge of the status bar and its key hints, from the keymap: the first key of each action
//! (PANES-29).
use super::{App, Cache, Color, Theme};
use crate::core::app::query;
use crate::core::app::{info, overlays, side_info};
use crate::keys::Pane;

/// A hint: the key, the text, and the actions of the key.
type Hint = (String, String, Vec<(Pane, &'static str)>);

/// The hints, one for each key of a group.
pub(super) type Hints = Vec<Hint>;

/// The badge, its color, and the hints of the status bar.
type Bar = (&'static str, Color, Hints);

/// What picks the keys of the status bar, read from the model by the status bar.
pub(super) struct KeysOf {
    /// A drag of the mouse selects text.
    pub(super) drag: bool,
    /// The delta has the keys.
    pub(super) delta: bool,
    /// The file tree has the keys.
    pub(super) tree: bool,
    /// The chat pane has the keys.
    pub(super) claude: bool,
    /// A shell in the chat pane has the keys (PANES-33, TERM-38).
    pub(super) shell: bool,
    /// The transcript of the chat has the keys, and no shell; true while its cursor is in a shell
    /// block.
    pub(super) transcript: Option<bool>,
    /// The theme list is open.
    pub(super) themes: bool,
    /// The state of the note pane.
    pub(super) note: NoteKeys,
}

/// The state of the note pane for its keys.
pub(super) enum NoteKeys {
    /// Read mode with a selection.
    Select,
    /// Read mode of a large file that is written.
    WriteLarge,
    Read,
    /// Write mode; `selected`: text is selected.
    Write {
        selected: bool,
    },
}

/// The badge, its color, and the key hints with the key of the help first: it is always on the
/// screen. An action without a key has no hint (PANES-29).
pub(super) fn bar_keys(app: &App, fr: &Cache, t: &Theme, of: &KeysOf) -> Bar {
    let (badge, color, mut keys) = status_keys(app, fr, t, of);
    keys.retain(|(k, v, _)| v != "keys" && !k.is_empty());
    if let Some(help) = query::key(app, Pane::Global, "help") {
        keys.insert(0, (help, "keys".into(), vec![(Pane::Global, "help")]));
    }
    (badge, color, keys)
}

/// The first key of the action `action` of a question.
pub(super) fn question_key(app: &App, action: &str) -> String {
    query::key_text(app, Pane::Question, action)
}

/// The badge of the pane in focus and its key hints, from the keymap: the first key of each action.
fn status_keys(app: &App, fr: &Cache, t: &Theme, of: &KeysOf) -> Bar {
    let with_next = |mut v: Hints| {
        v.push(one(app, Pane::Global, "next_pane", "next pane"));
        v
    };
    if of.drag {
        return mouse_selection(t);
    }
    if query::overlays(app).has(overlays::Overlay::Find) {
        return ("FIND", t.acc, list_keys(app, "open"));
    }
    if let Some(waits) = super::status_seq::sequence(app, t) {
        return waits;
    }
    if of.tree {
        return (
            "FILES",
            t.acc,
            with_next(hints(
                app,
                Pane::Tree,
                &[
                    ("down", "move"),
                    ("open", "open"),
                    ("view", "view"),
                    ("search", "name"),
                    ("add_to_chat", "to chat"),
                    ("rename", "rename"),
                    ("move", "move to"),
                    ("delete", "delete"),
                    ("close", "close"),
                ],
            )),
        );
    }
    if of.delta {
        return (
            "DELTA",
            t.acc2,
            with_next(hints(
                app,
                Pane::Delta,
                &[
                    ("base", "other base"),
                    ("ask", "ask {agent}"),
                    ("recap", "recap"),
                    ("close", "close"),
                ],
            )),
        );
    }
    if of.claude {
        return chat_keys(app, t, of)
            .unwrap_or_else(|| ("CHAT", t.acc, with_next(input_keys(app))));
    }
    if of.themes {
        let mut v = hints(app, Pane::Theme, &[("down", "preview"), ("keep", "keep")]);
        v.push(("esc".into(), "cancel".into(), Vec::new()));
        return ("THEME", t.acc, v);
    }
    note_keys(app, fr, t, &of.note)
}

/// The keys of the chat pane while a shell or the transcript has them; none for the input.
fn chat_keys(app: &App, t: &Theme, of: &KeysOf) -> Option<Bar> {
    if of.shell {
        // A shell in the chat pane gets every other key (PANES-33, TERM-38).
        let v = [
            (Pane::Chat, "handoff", "full screen"),
            (Pane::Session, "leave", "back"),
            (Pane::Global, "next_session", "next session"),
        ];
        return Some((
            "SHELL",
            t.acc,
            v.iter().map(|(p, a, text)| one(app, *p, a, text)).collect(),
        ));
    }
    let block = of.transcript?;
    let mut v = hints(
        app,
        Pane::Transcript,
        &[
            ("down", "move"),
            ("select_down", "select"),
            ("copy", "copy"),
            ("add_to_chat", "to chat"),
            ("input", "input"),
        ],
    );
    if block {
        // The cursor is in a shell block: F5 puts it into a terminal, alt-F5 runs it (TERM-1, TERM-21).
        v.insert(0, one(app, Pane::Global, "terminal_run", "run"));
        v.insert(0, one(app, Pane::Global, "terminal", "to shell"));
    }
    v.push(one(app, Pane::Global, "next_pane", "next pane"));
    Some(("TRANSCRIPT", t.acc2, v))
}

/// The keys of the input of the chat: the keys of `[selection]` first while text is selected
/// there (PANES-37).
fn input_keys(app: &App) -> Hints {
    let on = query::agent(app).input_selected(side_info::input_slot(app));
    let mut v = selected(app, on);
    v.extend(hints(
        app,
        Pane::Chat,
        &[
            ("send", "send"),
            ("newline", "new line"),
            ("new_thread", "new thread"),
            ("handoff", "{cli}"),
            ("back", "back"),
        ],
    ));
    v.push(one(app, Pane::Global, "next_session", "next session"));
    v
}

/// The keys of the note pane in its state `note`.
fn note_keys(app: &App, fr: &Cache, t: &Theme, note: &NoteKeys) -> Bar {
    match note {
        NoteKeys::Select => (
            "SELECT",
            t.acc2,
            hints(
                app,
                Pane::Read,
                &[
                    ("select_down", "extend"),
                    ("ask", "ask {agent}"),
                    ("add_to_chat", "add to chat"),
                    ("copy", "copy"),
                    ("back", "cancel"),
                ],
            ),
        ),
        NoteKeys::WriteLarge => (
            "WRITE",
            t.acc2,
            hints(
                app,
                Pane::Write,
                &[("done", "read"), ("undo", "undo"), ("toggle_tree", "files")],
            ),
        ),
        NoteKeys::Read => ("READ", t.acc, read_hints(app, fr)),
        NoteKeys::Write { selected: on } => {
            let mut v = selected(app, *on);
            v.extend(hints(
                app,
                Pane::Write,
                &[
                    ("done", "read"),
                    // TEXT-22: the key of the line end that arrives in every terminal.
                    ("line_end", "line end"),
                    ("chat", "chat"),
                    ("add_to_chat", "to chat"),
                    ("say", "say here"),
                    ("bold", "bold"),
                    ("italic", "italic"),
                    ("underline", "underline"),
                    ("toggle_tree", "files"),
                    ("delta", "delta"),
                ],
            ));
            ("WRITE", t.acc2, v)
        }
    }
}

/// Text is selected where the user writes, when `on`: the keys of `[selection]` (PANES-37).
fn selected(app: &App, on: bool) -> Hints {
    if on {
        hints(app, Pane::Selected, &[("copy", "copy"), ("cut", "cut")])
    } else {
        Vec::new()
    }
}

/// The hints of the actions of `list` of pane `p` that the agent can do.
fn hints(app: &App, p: Pane, list: &[(&'static str, &str)]) -> Hints {
    list.iter()
        .filter(|(a, _)| info::agent_can(app, a))
        .map(|(a, text)| one(app, p, a, text))
        .collect()
}

/// The hint of one action: its first key and `text`.
fn one(app: &App, p: Pane, a: &'static str, text: &str) -> Hint {
    (
        query::key_text(app, p, a),
        info::names(app).fill(text),
        vec![(p, a)],
    )
}

/// The hints of read mode: the four cursor keys and the four select keys each with one label.
fn read_hints(app: &App, fr: &Cache) -> Hints {
    let mut v = hints(
        app,
        Pane::Read,
        &[
            ("down", "cursor"),
            ("select_down", "select"),
            ("ask", "ask"),
            ("say", "say here"),
            ("add_to_chat", "to chat"),
            ("chat", "chat"),
            ("write", "write"),
            ("search", "search"),
            ("help", "keys"),
        ],
    );
    let four = |names: [&'static str; 4]| {
        let keys = names.map(|n| query::key_text(app, Pane::Read, n));
        let label = if keys.iter().any(String::is_empty) {
            String::new()
        } else {
            group_label(&keys.iter().map(String::as_str).collect::<Vec<_>>())
        };
        (label, names.map(|n| (Pane::Read, n)).to_vec())
    };
    (v[0].0, v[0].2) = four(["left", "down", "up", "right"]);
    (v[1].0, v[1].2) = four(["select_left", "select_down", "select_up", "select_right"]);
    v.insert(5, one(app, Pane::Global, "toggle_tree", "files"));
    if fr.over_limit.is_some() {
        v.insert(
            0,
            one(
                app,
                Pane::Read,
                "split",
                &format!("split: {} words", fr.word_count),
            ),
        );
    }
    v
}

/// A drag of the mouse: what the release does, and the keys that change it (PANES-45).
fn mouse_selection(t: &Theme) -> Bar {
    let v = [
        ("release", "copy"),
        ("alt-release", "to chat"),
        ("ctrl", "whole lines"),
        ("any key", "cancel"),
    ];
    (
        "MOUSE SELECTION",
        t.acc2,
        v.iter()
            .map(|(k, v)| (k.to_string(), v.to_string(), Vec::new()))
            .collect(),
    )
}

/// The keys of the search box and of the find panel, from `[list]`; `esc` is fixed (PANES-48).
fn list_keys(app: &App, open: &str) -> Hints {
    let mut v = hints(app, Pane::List, &[("down", "move"), ("open", open)]);
    v.push(("esc".into(), "back".into(), Vec::new()));
    v
}

/// One label for a group of keys: `h j k l` → `h/j/k/l`, `^⇧h ^⇧j` → `^⇧h/j`.
pub fn group_label(labels: &[&str]) -> String {
    let first: Vec<char> = labels
        .first()
        .map(|l| l.chars().collect())
        .unwrap_or_default();
    let prefix = first.len().saturating_sub(1);
    let same = labels.iter().all(|l| {
        l.chars().count() == first.len()
            && l.chars().take(prefix).eq(first[..prefix].iter().copied())
    });
    if !same {
        return labels.join("/");
    }
    let tails: Vec<String> = labels
        .iter()
        .map(|l| l.chars().skip(prefix).collect())
        .collect();
    format!(
        "{}{}",
        first[..prefix].iter().collect::<String>(),
        tails.join("/")
    )
}
