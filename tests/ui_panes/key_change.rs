//! The change of a key in place (docs/zendo/panes/key-change.md): a click on a key of the status
//! bar or of the help makes it a button, a click on the button opens the key float, and the next
//! key goes to the keymap file.
use crate::common;
use common::rekey::{app_with, click, find, frame, mods, open_float, press, screen, status_row};
use std::fs;
use std::time::Duration;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};

use zendo::core::app::query;
use zendo::keys::{KeySeq, Pane};

fn key(s: &str) -> KeySeq {
    KeySeq::parse(s).unwrap()
}

/// REKEY-1, REKEY-30: a click makes a button, the focus moves it back, a click on the button opens
/// the float.
#[test]
fn a_click_makes_a_button_and_a_second_click_opens_the_float() {
    let (_root, mut a) = app_with("rekey-open");
    let buf = frame(&mut a);
    let at = find(&buf, "alt-b", Some(status_row(&buf))).expect("alt-b in the status bar");
    click(&mut a, at);
    frame(&mut a);
    assert!(query::rekey(&a).button().is_some(), "the key is a button");
    assert!(query::rekey(&a).float().is_none());
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    frame(&mut a);
    assert!(
        query::rekey(&a).button().is_none(),
        "the help moved the focus: the button is text again"
    );
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    let buf = open_float(&mut a);
    let f = query::rekey(&a).float().expect("the float");
    assert_eq!(
        (f.target().pane, f.target().action, f.target().key),
        (Pane::Global, "toggle_tree", key("alt-b"))
    );
    let s = screen(&buf);
    assert!(
        s.contains("toggle_tree") && s.contains("ctrl-shift-b") || s.contains("^⇧b"),
        "{s}"
    );
    // REKEY-26: the float says which key the hints show.
    assert!(
        s.contains("the hints and the help show the first key"),
        "{s}"
    );
}

/// REKEY-2, REKEY-16: a free key replaces the old one in the keymap file, and the hints show it.
#[test]
fn a_free_key_goes_to_the_keymap_file_and_the_hints() {
    let (root, mut a) = app_with("rekey-free");
    open_float(&mut a);
    press(&mut a, KeyCode::Char('t'), KeyModifiers::ALT);
    assert!(query::rekey(&a).float().is_none(), "the float closes");
    let text = fs::read_to_string(root.join("keymap.toml")).unwrap();
    assert!(
        text.contains("toggle_tree = [\"alt-t\", \"ctrl-shift-b\"]  # file tree"),
        "{text}"
    );
    assert!(text.starts_with("# my keys\n"), "{text}");
    assert_eq!(query::key_text(&a, Pane::Global, "toggle_tree"), "alt-t");
    let buf = frame(&mut a);
    assert!(
        find(&buf, "alt-t", Some(status_row(&buf))).is_some(),
        "{}",
        screen(&buf)
    );
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|m| m.contains("alt-b → alt-t")),
        "{:?}",
        query::status(&a).view().said
    );
}

/// REKEY-3, REKEY-11: a key of another action changes nothing; the float says why and suggests
/// free keys at once.
#[test]
fn a_clash_keeps_the_old_key() {
    let (root, mut a) = app_with("rekey-clash");
    let before = fs::read_to_string(root.join("keymap.toml")).unwrap();
    open_float(&mut a);
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    let f = query::rekey(&a).float().expect("the float stays");
    assert!(
        f.message().is_some_and(|m| m.contains("next_pane")),
        "{:?}",
        f.message()
    );
    assert!(!f.suggestions().is_empty(), "the rules suggest keys");
    assert_eq!(
        fs::read_to_string(root.join("keymap.toml")).unwrap(),
        before
    );
    let s = screen(&frame(&mut a));
    assert!(s.contains("next_pane"), "{s}");
}

/// REKEY-12: a suggested key is a key to press.
#[test]
fn a_suggested_key_is_taken() {
    let (_root, mut a) = app_with("rekey-suggest");
    open_float(&mut a);
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    let k = query::rekey(&a).float().unwrap().suggestions()[0];
    a.on_key(KeyEvent::new(k.first.code, mods(k.first)));
    assert!(query::rekey(&a).float().is_none());
    assert_eq!(query::key_seqs(&a, Pane::Global, "toggle_tree")[0], k);
}

/// REKEY-3, REKEY-12, REKEY-16 (issue #81): after a clash with `read · add_to_chat`, a click on a
/// suggested key writes only the line of the action of the float: no `[read]` table, and every
/// other line of the keymap file stays as it was.
#[test]
fn a_clicked_suggestion_writes_only_the_line_of_the_action() {
    let (root, mut a) = app_with("rekey-suggest-only-its-line");
    let before = fs::read_to_string(root.join("keymap.toml")).unwrap();
    open_float(&mut a);
    press(&mut a, KeyCode::Char('a'), KeyModifiers::ALT);
    let f = query::rekey(&a).float().expect("the float stays");
    assert!(
        f.message()
            .is_some_and(|m| m.contains("read · add_to_chat")),
        "{:?}",
        f.message()
    );
    let k = f.suggestions()[0];
    let buf = frame(&mut a);
    let at = find(&buf, &format!("[{}]", k.label()), None).unwrap_or_else(|| {
        panic!(
            "the suggestion {} in the float: {}",
            k.label(),
            screen(&buf)
        )
    });
    click(&mut a, at);
    assert!(query::rekey(&a).float().is_none(), "the float closes");
    let old = "toggle_tree = [\"alt-b\", \"ctrl-shift-b\"]";
    let new = format!("toggle_tree = [\"{}\", \"ctrl-shift-b\"]", k.spec());
    assert_eq!(
        fs::read_to_string(root.join("keymap.toml")).unwrap(),
        before.replace(old, &new),
        "only the line of toggle_tree changes"
    );
    assert_eq!(
        query::key_seqs(&a, Pane::Read, "add_to_chat"),
        vec![key("alt-a"), key("ctrl-shift-a"), key("+")],
        "the keys of read · add_to_chat stay"
    );
}

/// REKEY-14, REKEY-28: `esc` closes the float and changes nothing; `esc` is never a key to click.
#[test]
fn esc_does_not_change() {
    let (root, mut a) = app_with("rekey-esc");
    let before = fs::read_to_string(root.join("keymap.toml")).unwrap();
    open_float(&mut a);
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(query::rekey(&a).float().is_none());
    assert_eq!(
        fs::read_to_string(root.join("keymap.toml")).unwrap(),
        before
    );
    // `t`: the theme picker.
    press(&mut a, KeyCode::Char('t'), KeyModifiers::NONE);
    frame(&mut a);
    assert!(
        a.screen()
            .key_targets()
            .iter()
            .all(|(_, t)| t.key != key("esc")),
        "no target for esc"
    );
}

/// REKEY-25: `[add]` puts the new key first and keeps the others.
#[test]
fn add_puts_the_new_key_first() {
    let (_root, mut a) = app_with("rekey-add");
    let buf = open_float(&mut a);
    let at = find(&buf, "[add]", None).expect("[add]");
    click(&mut a, at);
    press(&mut a, KeyCode::Char('t'), KeyModifiers::ALT);
    assert_eq!(
        query::key_seqs(&a, Pane::Global, "toggle_tree"),
        vec![key("alt-t"), key("alt-b"), key("ctrl-shift-b")]
    );
}

/// REKEY-29, REKEY-31: `[remove]` removes the key; the last key of a frequent action stays.
#[test]
fn remove_takes_the_key_away_but_not_the_last_of_a_frequent_action() {
    let (_root, mut a) = app_with("rekey-remove");
    let buf = open_float(&mut a);
    click(&mut a, find(&buf, "[remove]", None).expect("[remove]"));
    assert_eq!(
        query::key_seqs(&a, Pane::Global, "toggle_tree"),
        vec![key("ctrl-shift-b")]
    );
    // An hour passes: the message of the status bar is over.
    a.pass(Duration::from_secs(3600));
    assert!(
        query::status(&a).view().said.is_none(),
        "the flash is over, and no other waits"
    );
    let buf = frame(&mut a);
    let at =
        find(&buf, "^⇧b", Some(status_row(&buf))).unwrap_or_else(|| panic!("{}", screen(&buf)));
    click(&mut a, at);
    frame(&mut a);
    click(&mut a, at);
    let buf = frame(&mut a);
    click(&mut a, find(&buf, "[remove]", None).expect("[remove]"));
    assert_eq!(
        query::key_seqs(&a, Pane::Global, "toggle_tree"),
        vec![key("ctrl-shift-b")],
        "the last key stays"
    );
    assert!(
        query::rekey(&a)
            .float()
            .unwrap()
            .message()
            .is_some_and(|m| m.contains("last key"))
    );
}

/// REKEY-1: a key in the help opens the float as well.
#[test]
fn a_key_in_the_help_opens_the_float() {
    let (_root, mut a) = app_with("rekey-help");
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    let buf = frame(&mut a);
    let row = find(&buf, "file tree", None)
        .expect("the row of the tree in the help")
        .1;
    let at = find(&buf, "alt-b", Some(row)).expect("alt-b in the help");
    click(&mut a, at);
    frame(&mut a);
    click(&mut a, at);
    frame(&mut a);
    let f = query::rekey(&a).float().expect("the float");
    assert_eq!(
        (f.target().pane, f.target().action),
        (Pane::Global, "toggle_tree")
    );
}

/// NAV-19, REKEY-2, REKEY-16: the float takes a sequence of two keys: after the first key of a
/// sequence of the pane it waits for the second key, and the keymap file gets both, with a space.
#[test]
fn the_float_takes_a_sequence_of_two_keys() {
    let (root, mut a) = app_with("rekey-sequence");
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    let buf = frame(&mut a);
    let at = find(&buf, "g g", None).unwrap_or_else(|| panic!("g g in the help: {}", screen(&buf)));
    click(&mut a, at);
    frame(&mut a);
    click(&mut a, at);
    frame(&mut a);
    let f = query::rekey(&a).float().expect("the float");
    assert_eq!(
        (f.target().pane, f.target().action, f.target().key),
        (Pane::Read, "top", key("g g"))
    );
    press(&mut a, KeyCode::Char('g'), KeyModifiers::NONE);
    let s = screen(&frame(&mut a));
    assert!(
        query::rekey(&a).float().is_some()
            && s.contains("g … press the second key of the sequence"),
        "{s}"
    );
    press(&mut a, KeyCode::Char('t'), KeyModifiers::NONE);
    assert!(query::rekey(&a).float().is_none(), "the float closes");
    let text = fs::read_to_string(root.join("keymap.toml")).unwrap();
    assert!(text.contains("\"g t\""), "{text}");
    assert_eq!(query::key_text(&a, Pane::Read, "top"), "g t");
}

/// NAV-38, REKEY-3: the float of a global key waits for no second key, though `g` starts sequences
/// of read mode: a sequence is no key of `[global]`, and `g` is one key there, which types text.
#[test]
fn the_float_of_a_global_key_waits_for_no_second_key() {
    let (root, mut a) = app_with("rekey-global-sequence");
    let before = fs::read_to_string(root.join("keymap.toml")).unwrap();
    open_float(&mut a);
    press(&mut a, KeyCode::Char('g'), KeyModifiers::NONE);
    let s = screen(&frame(&mut a));
    let f = query::rekey(&a).float().expect("the float stays");
    assert!(!s.contains("press the second key"), "{s}");
    assert!(
        f.message().is_some_and(|m| m.contains("types text")),
        "{:?}",
        f.message()
    );
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        fs::read_to_string(root.join("keymap.toml")).unwrap(),
        before,
        "no `g d` in the keymap file"
    );
}
