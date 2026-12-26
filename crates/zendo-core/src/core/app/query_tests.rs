//! The queries of the root (CORE-3) that give a value of their own.
use super::{exit_words, key_problems, upgrades};
use crate::core::app::new::tests;

// CORE-3: a model with no problem of its keymap, no upgrade asked and no word for the exit gives
// none of them.
#[test]
fn a_new_model_has_no_key_problem_no_upgrade_and_no_exit_words() {
    let app = tests::app();
    assert_eq!(key_problems(&app), 0);
    assert!(!upgrades(&app));
    assert_eq!(exit_words(&app), None);
}
