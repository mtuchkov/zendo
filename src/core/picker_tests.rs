//! The theme picker alone (COMP-4).
use super::{Hit, Key, Msg, Out, Shown, ThemePicker};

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

/// A key that the keymap made `key`.
fn key(key: Key) -> Msg {
    Msg::Key { key, global: false }
}

// COMP-3, COMP-4, SIDE-1: a closed list gives each key and each click back to the parent.
#[test]
fn the_closed_list_gives_a_key_and_a_click_back() {
    let mut picker = ThemePicker::new(THEMES);
    for msg in [
        key(Key::Down),
        Msg::Key {
            key: Key::Cancel,
            global: true,
        },
        Msg::Click(Hit::Font(0)),
        Msg::Click(Hit::Button),
        Msg::Click(Hit::Else),
    ] {
        assert_eq!(picker.update(msg), [Out::Unused], "{msg:?}");
    }
    assert!(!picker.open);
}

// PANES-48, FONT-36, COMP-3: the open list offers each key to the font list first; the parent
// sends `Act` for the key that the font list did not take, and the list acts on it.
#[test]
fn the_open_list_offers_its_keys_and_then_acts_on_them() {
    let mut picker = ThemePicker::new(THEMES);
    picker.update(Msg::Show(1));
    picker.update(Msg::Open);
    for k in [
        Key::Down,
        Key::Up,
        Key::Keep,
        Key::Cancel,
        Key::Font,
        Key::Other,
    ] {
        assert_eq!(picker.update(key(k)), [Out::Offer(k)]);
    }
    assert_eq!(picker.index, 1, "an offer changes nothing");
    assert!(picker.update(Msg::Act(Key::Down)).is_empty());
    assert_eq!(picker.index, 2);
    picker.update(Msg::Act(Key::Up));
    assert_eq!(picker.index, 1);
    assert!(picker.update(Msg::Act(Key::Other)).is_empty());
    assert_eq!(picker.update(Msg::Act(Key::Font)), [Out::Font]);
    picker.update(Msg::Act(Key::Down));
    assert!(picker.update(Msg::Act(Key::Cancel)).is_empty());
    assert_eq!(
        (picker.open, picker.index),
        (false, 1),
        "cancel brings the theme before"
    );
    picker.update(Msg::Open);
    assert_eq!(picker.update(Msg::Act(Key::Keep)), [Out::Keep(1)]);
    assert!(!picker.open);
}

// KEYMAP-3, COMP-3: the open list leaves a global key to the parent, with no change.
#[test]
fn the_open_list_leaves_a_global_key_to_the_parent() {
    let mut picker = ThemePicker::new(THEMES);
    picker.update(Msg::Open);
    let before = picker.clone();
    let msg = Msg::Key {
        key: Key::Other,
        global: true,
    };
    assert_eq!(picker.update(msg), [Out::Pass]);
    assert_eq!(picker, before);
}

// FONT-36, PANES-15, COMP-3: a click on a font or on the font button tells the parent; each click
// in the open list holds the focus.
#[test]
fn the_open_list_tells_what_a_click_hits() {
    let mut picker = ThemePicker::new(THEMES);
    picker.update(Msg::Open);
    assert_eq!(picker.update(Msg::Click(Hit::Font(2))), [Out::PickFont(2)]);
    assert_eq!(picker.update(Msg::Click(Hit::Button)), [Out::Font]);
    assert_eq!(picker.update(Msg::Click(Hit::Else)), [Out::Held]);
}
