//! The theme picker alone (COMP-4).
use super::*;

// COMP-4, PANES-15: the picker opens, shows the next theme, and `cancel` brings the one before;
// `keep` closes it and tells the parent the name to save.
#[test]
fn the_theme_picker_runs_alone() {
    let mut picker = ThemePicker::default();
    picker.update(Msg::Show(1));
    assert_eq!(picker.update(Msg::Open), [Out::Opened]);
    picker.update(Msg::Next);
    assert_eq!(picker.index, 2 % THEMES.len());
    picker.update(Msg::Cancel);
    assert_eq!((picker.open, picker.index), (false, 1));
    picker.update(Msg::Open);
    picker.update(Msg::Prev);
    assert_eq!(picker.update(Msg::Keep), [Out::Keep(THEMES[0].name)]);
    assert!(!picker.open);
    picker.update(Msg::Open);
    picker.update(Msg::Next);
    picker.update(Msg::Close);
    assert_eq!((picker.open, picker.index), (false, 1), "close keeps the theme that shows");
}
