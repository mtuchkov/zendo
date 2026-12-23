//! Key hints and messages take their keys from the keymap in effect (docs/zendo/panes/keymap.md: PANES-28,
//! PANES-29): with other keys in the config, no hint shows a default key.
use crate::common;
use common::{ask_slow, draw, key, repo, typ};
use ratatui::crossterm::event;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use zendo::core::agent::{hold as core_hold, jobs, reviews};
use zendo::core::app::query;
use zendo::core::app::{ComposerMsg, Focus, hold as app_hold};
use zendo::core::docs::find::FindMode;
use zendo::core::docs::tree as core_tree;
use zendo::core::media::music;
use zendo::core::{agent, app};

use zendo::core::shared::tree::View;
use zendo::keys::{ACTIONS, DEFAULT_KEYMAP, KeyConfig, Keymap, LINUX_KEYMAP, MAC_KEYMAP, Pane};
use zendo::runtime::platform::Driver as App;

/// Other keys than the defaults for the actions that the messages name.
const KEYS: &str = r#"
[global]
help = ["f12"]
[read]
review = ["ctrl-y"]
upgrade = ["ctrl-u"]
new = ["N"]
chat = ["C"]
[write]
review = ["ctrl-y"]
[chat]
send = ["ctrl-s"]
back = ["ctrl-g"]
[tree]
view = ["V"]
new_note = ["N"]
"#;

/// The app of `root` with the keys of `KEYS`, as a start reads them.
fn remapped(root: &Path) -> App {
    let a = common::app_with_keys(root, KEYS);
    assert!(
        query::key_help(&a).problems().is_empty(),
        "{:?}",
        query::key_help(&a).problems()
    );
    a
}

fn with_notes(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-13-a.md", "# A\n\nText.\n")]);
    let a = remapped(&root);
    (root, a)
}

fn without_notes(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("README.txt", "no notes\n")]);
    let a = remapped(&root);
    (root, a)
}

fn flash(a: &App) -> String {
    query::status(a).view().said.unwrap_or_default()
}

fn screen(a: &mut App) -> String {
    draw(a, 160, 30).join("\n")
}

// PANES-28: the review asks for its own key again, not for ctrl-r.
#[test]
fn the_review_names_its_key() {
    let (root, mut a) = with_notes("hints-review");
    // The review key of the keymap, `ctrl-y`.
    a.on_key(event::KeyEvent::new(
        event::KeyCode::Char('y'),
        event::KeyModifiers::CONTROL,
    ));
    let f = flash(&a);
    assert!(f.starts_with("^y again"), "{f}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-28: while the chat answers, the input names the send key and the stop key of the keymap.
#[tokio::test]
async fn the_busy_chat_names_its_keys() {
    let (root, mut a) = with_notes("hints-busy");
    a.open_panel();
    a.focus_on(Focus::Claude);
    ask_slow(&mut a);
    let s = draw(&mut a, 400, 30).join("\n");
    assert!(s.contains("^s queues the next question · ^g stops"), "{s}");
    assert!(
        !s.contains("enter queues") && !s.contains("esc stops"),
        "{s}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-28: a question about a selection names the send key of the keymap.
#[tokio::test]
async fn the_question_about_a_selection_names_the_send_key() {
    let (root, mut a) = with_notes("hints-ask");
    a.open_panel();
    a.focus_on(Focus::Claude);
    a.composer(ComposerMsg::Context("Text.".into()));
    let s = screen(&mut a);
    assert!(s.contains("or press ^s"), "{s}");
    assert!(!s.contains("press enter"), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-28: the screen without notes names the keys of the keymap.
#[test]
fn the_screen_without_notes_names_its_keys() {
    // CODEXCLI-4: the texts name Claude when Claude is the agent; the mock agent is another one.
    let root = repo("hints-empty", &[("README.txt", "no notes\n")]);
    let mut a = common::app_with_keys_of(
        app::Config {
            agent: "claude".into(),
            ..common::config(&root)
        },
        KEYS,
    );
    let s = screen(&mut a);
    assert!(s.contains("Press N to write the first one"), "{s}");
    assert!(
        s.contains("Press C to talk to Claude, f12 for keys."),
        "{s}"
    );
    assert!(!s.contains("alt-?"), "{s}");
    // `o`: the Notes view of the tree.
    key(&mut a, event::KeyCode::Char('o'));
    let s = screen(&mut a);
    assert!(
        s.contains("No notes yet. Press N."),
        "the Notes view of the tree: {s}"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-28: the empty docs view of the tree names the view key of the keymap.
#[test]
fn the_empty_docs_view_names_the_view_key() {
    let (root, mut a) = without_notes("hints-tree");
    if !query::state(&a).tree {
        a.toggle_tree();
    }
    a.tree(core_tree::Msg::ShowView(View::Docs));
    a.focus_on(Focus::Tree);
    let s = screen(&mut a);
    assert!(s.contains("Press V to show all."), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-29: without keys, no hint and no message names a key.
#[test]
fn an_action_without_a_key_has_no_hint() {
    // A keymap file that takes every key away: each action of each pane has none.
    let root = repo("hints-none", &[("README.txt", "no notes\n")]);
    let panes: BTreeMap<&str, Vec<&str>> =
        ACTIONS.iter().fold(Default::default(), |mut panes, act| {
            panes.entry(act.pane.name()).or_default().push(act.name);
            panes
        });
    let keymap: String = panes
        .iter()
        .map(|(pane, names)| {
            format!(
                "[{pane}]\n{}",
                names
                    .iter()
                    .map(|name| format!("{name} = []\n"))
                    .collect::<String>()
            )
        })
        .collect();
    let mut a = common::app_with_keys(&root, &keymap);
    assert!(
        a.keys.keys_of(Pane::Global, "quit").is_empty(),
        "no key: {:?}",
        query::key_help(&a).problems()
    );
    let s = screen(&mut a);
    assert!(!s.contains("Press  ") && !s.contains("Press C"), "{s}");
    assert!(
        !s.contains(" for keys"),
        "no help hint without a help key:\n{s}"
    );
    let status = draw(&mut a, 160, 30)
        .into_iter()
        .nth(28)
        .unwrap_or_default();
    assert!(
        !status.contains(" keys "),
        "the status bar shows no hint without a key: {status}"
    );
    // No key asks for the review: its message, as a key of it would send it.
    a.agent_msg(agent::Msg::Jobs(jobs::Msg::Reviews(reviews::Msg::Key)));
    assert!(!flash(&a).contains(" again"), "{}", flash(&a));

    let _ = fs::remove_dir_all(&root);
}

// PANES-28: the waiting session view and the chat of an open Claude Code session name the
// hand-off key of the keymap.
#[test]
fn the_handoff_hints_name_its_key() {
    let (root, a) = with_notes("hints-handoff");
    drop(a);
    let mut a = common::app_with_keys(&root, "[chat]\nhandoff = [\"ctrl-k\"]\n");
    a.agent_msg(agent::Msg::Hold(core_hold::Msg::Start {
        n: 0,
        at: Instant::now(),
    }));
    assert!(
        app_hold::hold_line(&a).contains("^k again"),
        "{}",
        app_hold::hold_line(&a)
    );
    assert_eq!(a.keys.first(Pane::Chat, "handoff"), "^k");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-35, TERM-48: with other keys than F6 to F10 and F5, the session buttons show 0 to 4, and the
// first terminal shows [>].
#[tokio::test]
async fn other_session_keys_name_the_buttons_0_to_4_and_the_terminal_by_its_mark() {
    let (root, a) = with_notes("session-names");
    drop(a);
    let mut a = common::app_with_keys(
        &root,
        "[global]\nsession_0 = \"alt-1\"\nsession_1 = \"alt-2\"\nsession_2 = \"alt-3\"\nsession_3 = \"alt-4\"\nsession_4 = \"alt-5\"\nterminal = \"alt-0\"\n",
    );
    a.open_panel();
    let screen = draw(&mut a, 160, 30).join("\n");
    for s in [" 0 ", " 2 ", " 4 ", "[>]"] {
        assert!(screen.contains(s), "{s}:\n{screen}");
    }
    for s in ["ALT-", "F6", "F5"] {
        assert!(!screen.contains(s), "{s}:\n{screen}");
    }
    let _ = fs::remove_dir_all(&root);
}

// TERM-41, TERM-49: the Linux keymap gives the next session alt-], the previous session alt-[,
// and leaves alt-n to the new note.
#[test]
fn the_linux_keymap_gives_alt_brackets_to_the_sessions() {
    let keys = keymap_of(LINUX_KEYMAP);
    assert_eq!(keys.local(Pane::Global, &alt(']')), Some("next_session"));
    assert_eq!(keys.local(Pane::Global, &alt('[')), Some("prev_session"));
    assert_ne!(
        keys.local(Pane::Global, &alt('}')),
        Some("prev_session"),
        "alt-}} is the key of the Mac"
    );
    assert_ne!(
        keys.local(Pane::Global, &alt('n')),
        Some("next_session"),
        "alt-n is the new note"
    );
}

// TERM-41, TERM-49: the Mac keymap gives the previous session alt-}, because Apple Terminal sends
// alt-[ as ESC [, the start of a CSI sequence. A legacy terminal sends alt-} as ESC }; the kitty
// keyboard protocol sends `]` with alt and shift, and that must not be alt-], the next session.
#[test]
fn the_mac_keymap_gives_alt_brace_to_the_previous_session() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let keys = keymap_of(MAC_KEYMAP);
    let kitty = KeyEvent::new(KeyCode::Char(']'), KeyModifiers::ALT | KeyModifiers::SHIFT);
    assert_eq!(keys.local(Pane::Global, &alt(']')), Some("next_session"));
    assert_eq!(keys.local(Pane::Global, &alt('}')), Some("prev_session"));
    assert_eq!(keys.local(Pane::Global, &kitty), Some("prev_session"));
    assert_ne!(
        keys.local(Pane::Global, &alt('[')),
        Some("prev_session"),
        "alt-[ does not reach zendo"
    );
}

// PANES-17: the Mac keymap and the Linux keymap differ only in the keys of prev_session.
#[test]
fn the_mac_and_linux_keymaps_differ_only_in_the_previous_session() {
    let without_prev = |text: &str| {
        let mut cfg: KeyConfig = toml::from_str(text).unwrap();
        cfg.values_mut()
            .for_each(|pane| drop(pane.remove("prev_session")));
        cfg
    };
    assert_eq!(without_prev(MAC_KEYMAP), without_prev(LINUX_KEYMAP));
    let default = if cfg!(target_os = "macos") {
        MAC_KEYMAP
    } else {
        LINUX_KEYMAP
    };
    assert_eq!(
        DEFAULT_KEYMAP, default,
        "zendo takes the keymap of its system"
    );
}

/// The keymap of this file, with no problems.
fn keymap_of(text: &str) -> Keymap {
    let file: KeyConfig = toml::from_str(text).unwrap();
    let (keys, problems) = Keymap::new(Some(&file), &KeyConfig::new());
    assert!(problems.is_empty(), "{problems:?}");
    keys
}

fn alt(c: char) -> event::KeyEvent {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)
}

/// Other keys than the defaults for the actions that the questions and the lists name.
const SCREEN_KEYS: &str = r#"
[global]
music = ["f7"]
[question]
yes = ["Y"]
no = ["N"]
ok = ["f9"]
[list]
open = ["f8"]
"#;

// KEYMAP-11: each name of a key on the screen comes from the keymap. With other keys for the
// music, the answers of a question and the open of a list, no question, answer or hint names a
// default key.
#[tokio::test]
async fn the_questions_and_the_lists_name_the_keys_of_the_keymap() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let root = repo(
        "hints-screen-keys",
        &[("docs/notes/2026-11-13-a.md", "# A\n\nText.\n")],
    );
    let mut a = common::app_with_keys(&root, SCREEN_KEYS);
    assert!(
        query::key_help(&a).problems().is_empty(),
        "{:?}",
        query::key_help(&a).problems()
    );
    // The question of the first start of the music, its two answers, and what its answer says.
    a.music_msg(music::Msg::Start(music::Output::Test));
    assert!(
        query::overlays(&a).has(app::overlays::Overlay::MusicQuestion),
        "the question of the music is open"
    );
    let asks = screen(&mut a);
    assert!(
        asks.contains("[ keep on · Y ]") && asks.contains("[ turn off · N ]"),
        "the answers name their keys:\n{asks}"
    );
    assert!(
        asks.contains("f7") && !asks.contains("alt-m"),
        "the question names the key of the music:\n{asks}"
    );
    a.music_msg(music::Msg::Answer(false));
    assert!(
        flash(&a).contains("music off; f7 or [music] plays it"),
        "{}",
        flash(&a)
    );
    // The question before the undo of a change from outside.
    let external = app::external_question(&a);
    assert!(
        external.contains("N keeps it") && !external.contains(" n keeps it"),
        "{external}"
    );
    // The find panel in Notes mode: the key that asks the agent.
    a.on_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::ALT));
    for _ in 0..4 {
        if query::docs(&a).find_view().mode != FindMode::Notes {
            key(&mut a, KeyCode::Tab);
        }
    }
    typ(&mut a, "?");
    let find = screen(&mut a);
    assert!(
        find.contains("f8 asks") && !find.contains("enter asks"),
        "the find panel names the key of `open`:\n{find}"
    );
    let _ = fs::remove_dir_all(&root);
}
