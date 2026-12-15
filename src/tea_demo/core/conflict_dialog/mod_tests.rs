//! The dialog alone, with no store, no board and no text of a state (COMP-4).

use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Style};

use super::{Choice, ConflictDialog, Disk, Labels, Msg, Out, Phase, areas, view};
use crate::tea_demo::core::ui::Ui;

const SCREEN: Rect = Rect::new(0, 0, 80, 24);

fn dialog() -> ConflictDialog {
    ConflictDialog::new(true, Disk::Valid)
}

fn draw(dialog: &ConflictDialog, labels: &Labels) -> Ui<Msg> {
    let mut ui = Ui::new(SCREEN);
    view(dialog, &areas(SCREEN), labels, &mut ui);
    ui
}

fn text(ui: &Ui<Msg>) -> String {
    let rows = (0..SCREEN.height).map(|y| {
        (0..SCREEN.width)
            .map(|x| ui.buffer[(x, y)].symbol())
            .collect::<String>()
    });
    rows.collect::<Vec<_>>().join("\n")
}

const LABELS: Labels = Labels {
    keep_key: Some("k"),
    take_key: Some("t"),
    backup: "state.toml~",
};

#[test]
fn a_choice_goes_to_the_parent() {
    // TEA-14: the dialog decides nothing on the disk; it tells its parent what the user chose.
    assert_eq!(
        dialog().update(Msg::Choose(Choice::KeepMine)),
        vec![Out::Chose(Choice::KeepMine)]
    );
    assert_eq!(
        dialog().update(Msg::Choose(Choice::TakeDisk)),
        vec![Out::Chose(Choice::TakeDisk)]
    );
}

#[test]
fn one_choice_at_a_time() {
    // TEA-14: a second key before the answer would undo the first on the disk.
    let mut d = dialog();
    d.update(Msg::Choose(Choice::TakeDisk));
    assert_eq!(d.update(Msg::Choose(Choice::KeepMine)), vec![]);
    d.update(Msg::Failed("busy".into()));
    assert_eq!(d.phase, Phase::Failed("busy".into()));
    assert_eq!(
        d.update(Msg::Choose(Choice::KeepMine)),
        vec![Out::Chose(Choice::KeepMine)],
        "after a failure the user chooses again"
    );
}

#[test]
fn a_version_that_is_not_valid_cannot_be_chosen() {
    // TEA-14
    assert_eq!(
        ConflictDialog::new(true, Disk::NotValid).update(Msg::Choose(Choice::TakeDisk)),
        vec![]
    );
    assert_eq!(
        ConflictDialog::new(true, Disk::Gone).update(Msg::Choose(Choice::TakeDisk)),
        vec![]
    );
    assert_eq!(
        ConflictDialog::new(false, Disk::Valid).update(Msg::Choose(Choice::KeepMine)),
        vec![]
    );
}

#[test]
fn a_new_file_replaces_the_version_from_outside() {
    // WRITE-19: the dialog offers the file as it is now.
    let mut d = dialog();
    d.update(Msg::DiskChanged(Disk::Gone));
    assert_eq!(d.update(Msg::Choose(Choice::TakeDisk)), vec![]);
    assert!(text(&draw(&d, &LABELS)).contains("[t] take disk (no file)"));
    d.update(Msg::DiskChanged(Disk::Valid));
    assert_eq!(
        d.update(Msg::Choose(Choice::TakeDisk)),
        vec![Out::Chose(Choice::TakeDisk)]
    );
}

#[test]
fn the_dialog_shows_the_keys_and_the_backup_that_it_gets() {
    // KEYMAP-5, KEYMAP-1: the dialog knows no key and no file name; a choice with no key shows
    // its name alone and still takes a click.
    let labels = Labels {
        keep_key: Some("f2"),
        take_key: None,
        backup: "notes.md~",
    };
    let ui = draw(&dialog(), &labels);
    let screen = text(&ui);
    assert!(
        screen.contains("The demo keeps its version in notes.md~."),
        "{screen}"
    );
    assert!(screen.contains("[f2] keep mine"), "{screen}");
    assert!(
        screen.contains("│take disk") && !screen.contains("] take disk"),
        "{screen}"
    );
    let take = areas(SCREEN).take;
    let hit = ui
        .hits
        .iter()
        .rev()
        .find(|h| h.area.contains(Position::new(take.x, take.y)))
        .unwrap();
    assert_eq!((hit.click)(Position::ORIGIN), Msg::Choose(Choice::TakeDisk));
}

#[test]
fn the_veil_covers_the_screen_and_takes_the_clicks() {
    // MOUSE-5, VIEW-12: the background writes each cell of the screen and holds a message of its
    // own; that message changes nothing, because the dialog is modal.
    let mut ui = Ui::new(SCREEN);
    ui.buffer.set_style(SCREEN, Style::new().fg(Color::Red));
    SCREEN
        .positions()
        .for_each(|at| _ = ui.buffer[at].set_symbol("x"));
    let lower_layers = ui.buffer.clone();
    view(&dialog(), &areas(SCREEN), &LABELS, &mut ui);
    assert!(
        SCREEN
            .positions()
            .all(|at| ui.buffer[at] != lower_layers[at]),
        "a cell of a lower layer shows as it was"
    );
    let veil = &ui.hits[0];
    assert_eq!(
        (veil.area, (veil.click)(Position::ORIGIN)),
        (SCREEN, Msg::ClickedOutside)
    );

    let mut d = dialog();
    assert_eq!(d.update(Msg::ClickedOutside), vec![]);
    assert_eq!(d.phase, Phase::Open);
}

#[test]
fn a_choice_that_is_not_offered_takes_no_click() {
    // MOUSE-3, TEA-14: the click on it goes to the veil.
    let ui = draw(&ConflictDialog::new(true, Disk::NotValid), &LABELS);
    let take = areas(SCREEN).take;
    let hit = ui
        .hits
        .iter()
        .rev()
        .find(|h| h.area.contains(Position::new(take.x, take.y)))
        .unwrap();
    assert_eq!((hit.click)(Position::ORIGIN), Msg::ClickedOutside);
    assert!(text(&ui).contains("[t] take disk (not valid)"));
}

#[test]
fn a_long_failure_shows_whole() {
    // FAIL-6: the failure of a choice names what to do next, in two lines of the dialog.
    let failure = "state.toml: state.toml~ is the conflict of another demo; settle that one first";
    let mut d = dialog();
    d.update(Msg::Failed(failure.to_owned()));
    let shown: Vec<String> = text(&draw(&d, &LABELS))
        .lines()
        .map(|row| row.trim_matches(|c| c == ' ' || c == '│').to_owned())
        .collect();
    let at = shown
        .iter()
        .position(|row| row.starts_with("state.toml: state.toml~"))
        .expect("the failure shows");
    assert_eq!(format!("{} {}", shown[at], shown[at + 1]), failure);
}
