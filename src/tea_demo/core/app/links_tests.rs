//! The links between the components, through the root (COMP-3, COMP-5, COMP-7).

use ratatui::layout::Size;

use crate::tea_demo::core::app::test_model::{
    BACKUP, BIG, click, conflicted, file, key, keymap, screen, started,
};
use crate::tea_demo::core::app::{Cmd, Config, Model, Msg, init, unsaved, update};
use crate::tea_demo::core::board::{self, test_board};
use crate::tea_demo::core::conflict_dialog::{self, Choice};
use crate::tea_demo::core::file::{FileText, Hash, Stored};
use crate::tea_demo::core::rng::Seed;
use crate::tea_demo::core::status_bar::{self, NOTICE_TIME};
use crate::tea_demo::core::store::{self, Resolution};

fn config(size: Size) -> Config {
    Config {
        size,
        keymap: keymap(),
        backup: BACKUP.to_owned(),
    }
}

/// Gives the answer of the seed service to the request in `cmds`.
fn seed(model: &mut Model, cmds: &[Cmd], seed: u64) -> Vec<Cmd> {
    let Some(Cmd::Board(board::Cmd::NewSeed(ticket))) = cmds
        .iter()
        .find(|cmd| matches!(cmd, Cmd::Board(board::Cmd::NewSeed(_))))
    else {
        panic!("no request for a seed: {cmds:?}")
    };
    update(
        model,
        Msg::Board(board::Msg::Seeded {
            ticket: *ticket,
            seed: Seed(seed),
        }),
    )
}

#[test]
fn the_root_routes_board_changes_to_the_store() {
    // COMP-3, COMP-5, WRITE-9: a click on the board makes a new version to save.
    let mut model = started(BIG, 1, 1);
    assert!(unsaved(&model).is_none());
    update(&mut model, click(3));
    let save = unsaved(&model).expect("a version to save").save();
    assert_eq!((save.version, save.base), (1, Some(Hash([1; 32]))));
    assert_eq!(test_board::order(&save.text), vec![3, 0, 1, 2]);
}

#[test]
fn a_file_from_outside_becomes_the_board() {
    // WRITE-11, COMP-3: the store reports the state, the board takes it, and the status bar says
    // where it came from.
    let mut model = started(BIG, 1, 1);
    let Some(Cmd::Store(store::Cmd::Read(ticket))) =
        update(&mut model, Msg::Store(store::Msg::Changed)).pop()
    else {
        panic!()
    };
    let found = Stored {
        file: Some(file(7, 7)),
        backup: None,
    };
    let cmds = update(
        &mut model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Ok(found),
        }),
    );
    assert_eq!(cmds, vec![Cmd::Status(status_bar::Cmd::Wait(NOTICE_TIME))]);
    assert!(screen(&model).contains("the state file changed outside; the demo loaded it"));
    assert!(unsaved(&model).is_none(), "the board is the file");
    update(&mut model, Msg::Status(status_bar::Msg::TimeOver));
    assert!(screen(&model).contains("seed 0000000000000007"));
}

/// The store sees a change of the file and reads `found`; the commands of the root for it.
fn changed_to(model: &mut Model, found: Stored) -> Vec<Cmd> {
    let Some(Cmd::Store(store::Cmd::Read(ticket))) =
        update(model, Msg::Store(store::Msg::Changed)).pop()
    else {
        panic!("no read after a change")
    };
    update(
        model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Ok(found),
        }),
    )
}

/// WRITE-27, WRITE-26: the start with no valid version beside a backup. The demo draws from a new
/// seed and shows the failure in the line, at once, with the backup and the next step. No dialog
/// opens, because it would offer no choice, and `[ new seed ]` and a click write over neither file.
fn started_without_a_valid_version() -> Model {
    let (mut model, start) = init(config(BIG));
    let [Cmd::Store(store::Cmd::Read(ticket))] = start[..] else {
        panic!()
    };
    let not_valid = FileText {
        text: "seed = 3".into(),
        hash: Hash([1; 32]),
    };
    let found = Stored {
        file: Some(not_valid),
        backup: Some("seed = 4".into()),
    };
    let cmds = update(
        &mut model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Ok(found),
        }),
    );
    assert!(
        matches!(cmds[..], [Cmd::Board(board::Cmd::NewSeed(_))]),
        "{cmds:?}"
    );
    assert!(model.overlays.is_empty());
    assert!(
        screen(&model)
            .contains("no valid state file or backup · repair or remove state.toml~, then restart")
    );
    seed(&mut model, &cmds, 5);
    let cmds = update(&mut model, key('n'));
    seed(&mut model, &cmds, 6);
    update(&mut model, click(0));
    update(&mut model, Msg::Resize(Size::new(150, 90)));
    assert!(
        unsaved(&model).is_none(),
        "the backup waits, so nothing is written"
    );
    model
}

#[test]
fn no_valid_version_beside_a_backup_waits_for_the_user() {
    // WRITE-27, WRITE-26: the demo waits for the user and writes nothing.
    let mut model = started_without_a_valid_version();
    // The file changes and is still not valid: the board keeps what the user sees.
    let found = Stored {
        file: Some(FileText {
            text: "seed = 9".into(),
            hash: Hash([9; 32]),
        }),
        backup: Some("seed = 4".into()),
    };
    assert_eq!(changed_to(&mut model, found), vec![]);
    // TEA-13: the user repairs the file while the demo runs. The conflict shows, with the one
    // version that the user can take, and the board shows that version.
    changed_to(
        &mut model,
        Stored {
            file: Some(file(7, 7)),
            backup: Some("seed = 4".into()),
        },
    );
    let shown = screen(&model);
    assert!(
        shown.contains("[k] keep mine (not valid)") && shown.contains("[t] take disk"),
        "{shown}"
    );
    assert!(
        unsaved(&model).is_none(),
        "the conflict waits for the choice"
    );
    // WRITE-27: the user breaks the file again. The dialog would offer no choice, so it closes,
    // the demo draws from a new seed, and the line names the next step again.
    let broken = FileText {
        text: "seed = 5".into(),
        hash: Hash([2; 32]),
    };
    let cmds = changed_to(
        &mut model,
        Stored {
            file: Some(broken),
            backup: Some("seed = 4".into()),
        },
    );
    assert!(
        matches!(cmds[..], [Cmd::Board(board::Cmd::NewSeed(_))]),
        "{cmds:?}"
    );
    assert!(model.overlays.is_empty(), "a dialog with no choice stays");
    assert!(
        screen(&model)
            .contains("no valid state file or backup · repair or remove state.toml~, then restart")
    );
}

#[test]
fn a_first_read_that_fails_writes_nothing() {
    // WRITE-33, FAIL-6: the screen shows the reason, then says that nothing is saved, and offers
    // no key that writes; a new seed and a click write nothing.
    let (mut model, start) = init(config(BIG));
    let [Cmd::Store(store::Cmd::Read(ticket))] = start[..] else {
        panic!()
    };
    let cmds = update(
        &mut model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Err("state.toml~: no permission".into()),
        }),
    );
    assert!(
        matches!(
            cmds[..],
            [
                Cmd::Status(status_bar::Cmd::Wait(_)),
                Cmd::Board(board::Cmd::NewSeed(_))
            ]
        ),
        "{cmds:?}"
    );
    assert!(screen(&model).contains("the state cannot be read: state.toml~: no permission"));
    seed(&mut model, &cmds, 5);
    let cmds = update(&mut model, key('n'));
    seed(&mut model, &cmds, 6);
    update(&mut model, click(0));
    assert!(unsaved(&model).is_none());
    update(&mut model, Msg::Status(status_bar::Msg::TimeOver));
    let shown = screen(&model);
    assert!(
        shown.contains("the state was not read · nothing is saved · restart to try again")
            && !shown.contains("writes a new one"),
        "{shown}"
    );
}

#[test]
fn a_file_that_is_not_valid_waits_for_the_user() {
    // TEA-12, FAIL-5: the board gets a seed that the user did not ask for, and nothing is written
    // until the user asks for one.
    let (mut model, start) = init(config(BIG));
    let [Cmd::Store(store::Cmd::Read(ticket))] = start[..] else {
        panic!()
    };
    let found = Stored {
        file: Some(FileText {
            text: "seed = 3".into(),
            hash: Hash([1; 32]),
        }),
        backup: None,
    };
    let cmds = update(
        &mut model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Ok(found),
        }),
    );
    assert!(
        matches!(
            cmds[..],
            [
                Cmd::Status(status_bar::Cmd::Wait(_)),
                Cmd::Board(board::Cmd::NewSeed(_))
            ]
        ),
        "{cmds:?}"
    );
    assert!(screen(&model).contains("the state file is not valid: "));
    seed(&mut model, &cmds, 5);
    assert!(unsaved(&model).is_none(), "the file is not written over");

    let cmds = update(&mut model, key('n'));
    seed(&mut model, &cmds, 6);
    assert_eq!(
        unsaved(&model).map(|unsaved| unsaved.save().base),
        Some(Some(Hash([1; 32])))
    );
}

#[test]
fn a_missing_file_gets_the_first_state() {
    // TEA-7, TEA-8: no file, so the root asks the board for a seed, and its tiles are saved.
    let (mut model, start) = init(config(BIG));
    let [Cmd::Store(store::Cmd::Read(ticket))] = start[..] else {
        panic!()
    };
    let found = Stored {
        file: None,
        backup: None,
    };
    let cmds = update(
        &mut model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Ok(found),
        }),
    );
    assert!(
        matches!(cmds[..], [Cmd::Board(board::Cmd::NewSeed(_))]),
        "{cmds:?}"
    );
    seed(&mut model, &cmds, 5);
    assert_eq!(
        unsaved(&model).map(|unsaved| unsaved.save().base),
        Some(None)
    );
}

#[test]
fn a_version_without_tiles_is_not_a_write() {
    // TEA-5, WRITE-9, CORE-3: a seed that came while the screen was too small has nothing to
    // write, and the core says so itself; the tiles of the larger screen are the change to save.
    let mut model = started(BIG, 1, 1);
    update(&mut model, click(0));
    assert!(unsaved(&model).is_some());
    update(&mut model, Msg::Resize(Size::new(60, 40)));
    let cmds = update(&mut model, Msg::Board(board::Msg::NewSeed));
    seed(&mut model, &cmds, 5);
    assert!(unsaved(&model).is_none(), "no text to write");
    update(&mut model, Msg::Resize(BIG));
    let save = unsaved(&model).expect("the tiles of the new seed").save();
    assert!(
        save.text.contains("seed = \"0000000000000005\""),
        "{}",
        save.text
    );
}

#[test]
fn the_choice_of_the_dialog_goes_to_the_store() {
    // TEA-14, COMP-3: the dialog reports the choice; the store knows the text and the base.
    let mut model = conflicted();
    let keep = Resolution::KeepMine {
        text: file(1, 1).text,
        base: Some(Hash([7; 32])),
    };
    assert_eq!(
        update(
            &mut model,
            Msg::Dialog(conflict_dialog::Msg::Choose(Choice::KeepMine))
        ),
        vec![Cmd::Store(store::Cmd::Resolve(keep))]
    );
    assert_eq!(
        update(
            &mut model,
            Msg::Dialog(conflict_dialog::Msg::Choose(Choice::TakeDisk))
        ),
        vec![],
        "one choice at a time"
    );

    let mut model = conflicted();
    assert_eq!(
        update(
            &mut model,
            Msg::Dialog(conflict_dialog::Msg::Choose(Choice::TakeDisk))
        ),
        vec![Cmd::Store(store::Cmd::Resolve(Resolution::TakeDisk {
            mine: file(1, 1).text,
            base: Some(Hash([7; 32]))
        }))]
    );
    update(&mut model, Msg::Store(store::Msg::Resolved(Ok(file(7, 7)))));
    assert!(
        screen(&model).contains("seed 0000000000000007"),
        "the board is the version from outside"
    );
}

#[test]
fn a_file_that_changed_again_asks_once_more() {
    // WRITE-19: "keep mine" met a third version; the open dialog offers it and says why.
    let mut model = conflicted();
    update(
        &mut model,
        Msg::Dialog(conflict_dialog::Msg::Choose(Choice::KeepMine)),
    );
    let third = FileText {
        text: "not toml".into(),
        hash: Hash([9; 32]),
    };
    update(
        &mut model,
        Msg::Store(store::Msg::Conflict {
            mine: file(1, 1).text,
            disk: third,
        }),
    );
    let shown = screen(&model);
    assert!(
        shown.contains("the state file changed again; choose once more"),
        "{shown}"
    );
    assert!(shown.contains("[t] take disk (not valid)"), "{shown}");
    assert!(
        matches!(update(&mut model, key('k'))[..], [Cmd::Store(store::Cmd::Resolve(Resolution::KeepMine { base: Some(Hash(hash)), .. }))] if hash == [9; 32])
    );
}

#[test]
fn a_saved_state_of_a_different_screen_is_not_written_back() {
    // TEA-10, TEA-7, WRITE-9: the tiles of the file do not fit this field, so the board shows the
    // tiles of the seed. That is no change of the user: a second demo on a screen of a different
    // shape would else write the file back, without end.
    let model = started(Size::new(90, 46), 1, 1);
    assert!(screen(&model).contains("seed 0000000000000001 · saved"));
    assert!(
        unsaved(&model).is_none(),
        "the file of the other screen is written over"
    );
}
