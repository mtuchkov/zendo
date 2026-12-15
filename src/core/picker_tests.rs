//! The theme picker alone (COMP-4).
use super::{Msg, Out, Shown, ThemePicker};

/// The number of the themes that the parent gives in these tests.
const THEMES: usize = 3;

// COMP-4, PANES-15: the picker opens, shows the next theme, and `cancel` brings the one before;
// `keep` closes it and tells the parent the theme to save.
#[test]
fn the_theme_picker_runs_alone() {
    let mut picker = ThemePicker::new(THEMES);
    picker.update(Msg::Show(1));
    assert_eq!(picker.update(Msg::Open), [Out::Opened]);
    picker.update(Msg::Next);
    assert_eq!(picker.index, 2);
    picker.update(Msg::Cancel);
    assert_eq!((picker.open, picker.index), (false, 1));
    picker.update(Msg::Open);
    picker.update(Msg::Prev);
    assert_eq!(picker.update(Msg::Keep), [Out::Keep(0)]);
    assert!(!picker.open);
    picker.update(Msg::Open);
    picker.update(Msg::Next);
    picker.update(Msg::Close);
    assert_eq!(
        (picker.open, picker.index),
        (false, 1),
        "close keeps the theme that shows"
    );
}

// PANES-15: the themes are as many as the parent gives: the list goes round at its ends, and a
// saved theme past the end shows a theme of the list.
#[test]
fn the_list_goes_round_the_themes_that_the_parent_gives() {
    let mut picker = ThemePicker::new(THEMES);
    picker.update(Msg::Show(THEMES + 1));
    assert_eq!(picker.view().theme, 1);
    picker.update(Msg::Open);
    picker.update(Msg::Prev);
    picker.update(Msg::Prev);
    assert_eq!(
        picker.view().theme,
        THEMES - 1,
        "up from the first theme is the last"
    );
    picker.update(Msg::Next);
    assert_eq!(
        picker.view().theme,
        0,
        "down from the last theme is the first"
    );
}

// COMP-1, VIEW-1, PANES-15: the view gives what the screen draws: the theme on the note, and the
// list beside it with the row of that theme while it is open.
#[test]
fn the_view_gives_the_theme_on_the_note_and_the_list() {
    let mut picker = ThemePicker::new(THEMES);
    picker.update(Msg::Show(1));
    assert_eq!(
        picker.view(),
        Shown {
            theme: 1,
            list: None
        }
    );
    picker.update(Msg::Open);
    picker.update(Msg::Next);
    assert_eq!(
        picker.view(),
        Shown {
            theme: 2,
            list: Some(2)
        },
        "the note shows the theme of the row"
    );
    picker.update(Msg::Cancel);
    assert_eq!(
        picker.view(),
        Shown {
            theme: 1,
            list: None
        }
    );
}
