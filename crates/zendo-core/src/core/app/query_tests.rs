//! The queries of the root (CORE-3) that give a value of their own.
use super::{exit_words, key_problems, upgrades};
use crate::core::app::new::tests;
use crate::core::app::query;
use crate::keys;
use crate::keys::Pane;

// CORE-3: a model with no problem of its keymap, no upgrade asked and no word for the exit gives
// none of them.
#[test]
fn a_new_model_has_no_key_problem_no_upgrade_and_no_exit_words() {
    let app = tests::app();
    assert_eq!(key_problems(&app), 0);
    assert!(!upgrades(&app));
    assert_eq!(exit_words(&app), None);
}

// KEYMAP-11, COMP-2: the view gets the labels of the keys from the root, and no keymap: the key of
// an action, its hint, its sequences and whether it is the default; the keymap that a write of the
// keys leaves changes each of them.
#[test]
fn the_view_gets_the_labels_of_the_keys_from_the_root() {
    let mut app = tests::app();
    let defaults = keys::Keymap::defaults();
    let shown = defaults
        .key(Pane::Global, "help")
        .expect("a default key for help");
    assert_eq!(query::key(&app, Pane::Global, "help"), Some(shown.clone()));
    assert_eq!(query::key_text(&app, Pane::Global, "help"), shown);
    assert_eq!(
        query::key_hint(&app, Pane::Global, "help", " help"),
        format!("{shown} help")
    );
    assert_eq!(
        query::key_seqs(&app, Pane::Global, "help"),
        defaults.keys_of(Pane::Global, "help")
    );
    assert!(query::default_key(&app, Pane::Global, "help"));
    tests::rekeyed(&mut app, "[global]\nhelp = []\n");
    assert_eq!(query::key(&app, Pane::Global, "help"), None);
    assert_eq!(query::key_text(&app, Pane::Global, "help"), "");
    assert_eq!(query::key_hint(&app, Pane::Global, "help", " help"), "");
    assert!(query::key_seqs(&app, Pane::Global, "help").is_empty());
    assert!(!query::default_key(&app, Pane::Global, "help"));
}
