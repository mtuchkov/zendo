//! The status bar alone (COMP-4): its notices and their time.

use ratatui::layout::Rect;

use super::{Cmd, Line, Msg, NOTICE_TIME, Notice, SaveState, StatusBar, view};
use crate::tea_demo::core::rng::Seed;
use crate::tea_demo::core::ui::Ui;

fn failed() -> Notice {
    Notice::WriteFailed("disk full".into())
}

#[test]
fn a_notice_shows_for_its_time() {
    // FAIL-1, VIEW-11: the bar asks for one wait, and the notice goes with the message of its end.
    let mut bar = StatusBar::default();
    assert_eq!(
        bar.update(Msg::Show(failed())),
        vec![Cmd::Wait(NOTICE_TIME)]
    );
    assert_eq!(bar.notice(), Some(&failed()));
    assert_eq!(bar.update(Msg::TimeOver), vec![]);
    assert_eq!(bar.notice(), None);
}

#[test]
fn a_failure_shows_once() {
    // FAIL-1: the same failure again while it waits or shows is not a second notice.
    let mut bar = StatusBar::default();
    bar.update(Msg::Show(failed()));
    assert_eq!(bar.update(Msg::Show(failed())), vec![]);
    assert_eq!(
        bar.update(Msg::Show(Notice::Reloaded)),
        vec![],
        "it waits for its turn; the wait of the first one runs"
    );
    assert_eq!(
        bar.update(Msg::TimeOver),
        vec![Cmd::Wait(NOTICE_TIME)],
        "the next notice gets its own time"
    );
    assert_eq!(
        bar.notice(),
        Some(&Notice::Reloaded),
        "the next notice, not the same failure again"
    );
    assert_eq!(bar.update(Msg::TimeOver), vec![]);
    assert_eq!(bar.notice(), None);
}

#[test]
fn the_bar_waits_only_while_a_notice_shows() {
    // SUB-3: no timer runs while nothing changes, and an end with no notice asks for nothing.
    let mut bar = StatusBar::default();
    assert_eq!(bar.update(Msg::TimeOver), vec![]);
    assert_eq!(bar.notice(), None);
}

/// The row that the bar draws for `line`.
fn row(bar: &StatusBar, line: &Line) -> String {
    let area = Rect::new(0, 0, 90, 1);
    let mut ui = Ui::new(area);
    view(bar, line, area, &mut ui);
    assert!(ui.hits.is_empty(), "the bar takes no click");
    (0..area.width)
        .map(|x| ui.buffer[(x, 0)].symbol())
        .collect::<String>()
        .trim_end()
        .to_owned()
}

fn line(save: SaveState, new_seed_key: Option<&'static str>) -> Line<'static> {
    Line {
        save,
        seeding: false,
        seed: Some(Seed(7)),
        new_seed_key,
        quit_key: Some("esc"),
        backup: "state.toml~",
    }
}

#[test]
fn the_line_shows_the_keys_that_it_gets() {
    // KEYMAP-5, COMP-4: the bar knows no key. A hint has the name that the parent gives, and an
    // action with no key has no hint.
    let bar = StatusBar::default();
    assert_eq!(
        row(&bar, &line(SaveState::Saved, Some("x"))),
        "seed 0000000000000007 · saved · click a rectangle · [x] new seed · [esc] quit"
    );
    assert_eq!(
        row(&bar, &line(SaveState::Saving, None)),
        "seed 0000000000000007 · saving… · click a rectangle · [esc] quit"
    );
    assert_eq!(
        row(&bar, &line(SaveState::Invalid, Some("x"))),
        "the state file is not valid · [x] writes a new one"
    );
    assert_eq!(
        row(&bar, &line(SaveState::Invalid, None)),
        "the state file is not valid"
    );
}

#[test]
fn a_backup_that_blocks_the_save_is_named_with_the_next_step() {
    // WRITE-27, FAIL-6: no key writes over the two files, so the line offers none. It names the
    // backup that the parent gives and what the user does with it, in the 80 columns of the
    // smallest screen.
    let bar = StatusBar::default();
    let text = row(&bar, &line(SaveState::Blocked, Some("x")));
    assert_eq!(
        text,
        "no valid state file or backup · repair or remove state.toml~, then restart"
    );
    assert!(text.chars().count() <= 80, "{}", text.chars().count());
}

#[test]
fn a_notice_covers_the_line() {
    // FAIL-1, WRITE-3: the failure shows in place of the line, and the line is back after it.
    let mut bar = StatusBar::default();
    bar.update(Msg::Show(failed()));
    assert_eq!(
        row(&bar, &line(SaveState::Unsaved, None)),
        "save failed: disk full"
    );
    bar.update(Msg::TimeOver);
    assert_eq!(
        row(&bar, &line(SaveState::Unsaved, None)),
        "not saved · the next change tries again"
    );
}
