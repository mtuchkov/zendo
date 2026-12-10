//! The help of the keys without an app (ADR 0008).
use super::*;

// ADR 0008, PANES-31: the help keeps the pane that it shows, the keymap file and its problems.
#[test]
fn the_help_keeps_its_pane_and_the_keymap() {
    let mut h = KeyHelp::new(vec!["unknown action".into()], Some("~/.zendo/keymap.toml".into()));
    assert_eq!(h.pane(), Pane::default());
    h.update(Msg::Show(Pane::Write));
    assert_eq!(h.pane(), Pane::Write);
    assert_eq!(h.problems(), ["unknown action".to_string()]);
    assert_eq!(h.file().map(String::as_str), Some("~/.zendo/keymap.toml"));
    assert!(KeyHelp::default().file().is_none());
}

// COMP-4, PANES-31: a new keymap gives the help its problems and its file.
#[test]
fn the_help_runs_alone() {
    let mut h = KeyHelp::default();
    h.update(Msg::Keymap { problems: vec!["x".into()], file: Some("k.toml".into()) });
    h.update(Msg::Show(Pane::Tree));
    assert_eq!((h.pane(), h.problems(), h.file().map(String::as_str)), (Pane::Tree, &["x".to_string()][..], Some("k.toml")));
}
