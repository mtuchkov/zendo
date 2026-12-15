//! The root with values only (CORE-4): the start, the subscriptions, and the same answer to the
//! same messages.

use super::test_model::{BACKUP, BIG, click, keymap, screen, started};
use super::{Cmd, Config, Msg, Sub, init, subscriptions, unsaved, update};
use crate::tea_demo::core::conflict_dialog::{self, Choice};
use crate::tea_demo::core::store;

fn config() -> Config {
    Config {
        size: BIG,
        keymap: keymap(),
        backup: BACKUP.to_owned(),
    }
}

#[test]
fn the_first_frame_waits_for_nothing() {
    // CORE-7, CORE-6: init only asks for the state; the model can draw at once.
    let (model, cmds) = init(config());
    assert!(matches!(cmds[..], [Cmd::Store(store::Cmd::Read(_))]));
    assert!(
        screen(&model)
            .lines()
            .last()
            .unwrap()
            .starts_with("loading…")
    );
}

#[test]
fn the_root_collects_the_subscriptions_of_its_components() {
    // SUB-1, SUB-5: the store declares the watch once the file is known; the root adds the address.
    let (model, _) = init(config());
    assert_eq!(subscriptions(&model), vec![]);
    assert_eq!(
        subscriptions(&started(BIG, 1, 1)),
        vec![Sub::Store(store::Sub::File)]
    );
}

#[test]
fn the_same_messages_give_the_same_model() {
    // MSG-4
    let run = || {
        let mut model = started(BIG, 1, 1);
        update(&mut model, click(2));
        update(
            &mut model,
            Msg::Dialog(conflict_dialog::Msg::Choose(Choice::KeepMine)),
        );
        (
            unsaved(&model).map(|unsaved| unsaved.save()),
            screen(&model),
        )
    };
    assert_eq!(run(), run());
}
