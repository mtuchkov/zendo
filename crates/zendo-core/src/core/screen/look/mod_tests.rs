//! The look group alone: a model and a message, and its model, its commands and its out-messages
//! (COMP-4), with no other component.
use super::{Cmd, Fonts, Look, Msg, Out, SafeCmd, Shown};
use crate::core::screen::look::fonts;
use crate::core::shared::shown::LookShown;
use crate::keys::ThemeAct;

/// The look at the fonts of the place of the tests.
fn look_cmd() -> Cmd {
    Cmd::Look(fonts::Cmd::Look {
        dirs: vec!["/fonts".into()],
        recipes: "/recipes.toml".into(),
        terminal: "kitty".into(),
    })
}

/// A recommended font whose family name is its name in the list.
fn font(name: &str) -> fonts::Font {
    fonts::Font {
        family: name.into(),
        name: name.into(),
    }
}

/// The group of three themes on the machine of the tests, with the picker open and the fonts
/// that the runtime found: two fonts and a working recipe.
fn opened() -> Look {
    let mut look = Look::new(3);
    let place = Msg::place(
        vec!["/fonts".into()],
        "/recipes.toml".into(),
        "kitty".into(),
    );
    assert_eq!(look.update(place), []);
    // The root keeps whether the picker is open (D-R1-2).
    let shown = Out::Shown(LookShown { open: true });
    assert_eq!(look.update(Msg::open()), [Out::Ask(look_cmd()), shown]);
    let seen = fonts::Msg::Seen {
        installed: vec![font("JetBrains Mono"), font("Iosevka Term")],
        missing: false,
        works: true,
        current: None,
    };
    assert_eq!(look.update(seen.into()), []);
    look
}

/// The group with the picker open and its font list open at the first font.
fn fonts_open() -> Look {
    let mut look = opened();
    assert_eq!(look.update(key(Some(ThemeAct::Font))), []);
    look
}

/// A key of the picker with the action `act` of the keymap, not global.
fn key(act: Option<ThemeAct>) -> Msg {
    Msg::key(false, act, false)
}

/// The names of the fonts of the open list, with the selected one.
fn items(look: &Look) -> Vec<(String, bool)> {
    let Fonts {
        items, selected, ..
    } = look.fonts();
    let pair = |(i, name): (usize, String)| (name, Some(i) == selected);
    items.into_iter().enumerate().map(pair).collect()
}

/// The set of the font `name` by the recipe of the place of the tests.
fn set(name: &str) -> Out {
    Out::Ask(Cmd::Set(fonts::Cmd::Set {
        recipes: "/recipes.toml".into(),
        terminal: "kitty".into(),
        family: name.into(),
        name: name.into(),
    }))
}

// COMP-8, FONT-34, PANES-15: the open of the picker makes the font list look at the fonts of the
// place: the group decides the message, and only the command leaves it.
#[test]
fn the_open_of_the_picker_makes_the_font_list_look() {
    let look = opened();
    assert!(look.open(), "the picker is open");
    assert_eq!(
        look.view(),
        Shown {
            theme: 0,
            list: Some(0)
        }
    );
    assert_eq!(look.fonts().button.as_deref(), Some("Font  [ choose ▾ ]"));
}

// COMP-8, FONT-36: the action `font` of the picker opens the font list at the current font.
#[test]
fn the_font_key_of_the_picker_opens_the_font_list() {
    let look = fonts_open();
    let want = [
        ("JetBrains Mono".into(), true),
        ("Iosevka Term".into(), false),
    ];
    assert_eq!(items(&look), want);
}

// COMP-7, COMP-8, PANES-48, FONT-36: the picker offers its key to the open font list first: the
// list moves, and the theme stays; `keep` sets the selected font.
#[test]
fn the_open_font_list_takes_the_keys_of_the_picker_first() {
    let mut look = fonts_open();
    assert_eq!(look.update(key(Some(ThemeAct::Down))), []);
    assert_eq!(look.view().theme, 0, "the theme stays");
    assert_eq!(items(&look)[1], ("Iosevka Term".into(), true));
    assert_eq!(
        look.update(key(Some(ThemeAct::Keep))),
        [set("Iosevka Term")]
    );
    assert!(look.open(), "the picker stays open");
    assert!(items(&look).is_empty(), "the font list closes");
}

// COMP-7, COMP-8, PANES-48, PANES-15: the key that the closed font list gives back goes to the
// picker: it shows the next theme, and `keep` tells the theme to save.
#[test]
fn the_key_that_the_font_list_leaves_goes_back_to_the_picker() {
    let mut look = opened();
    assert_eq!(look.update(key(Some(ThemeAct::Down))), []);
    assert_eq!(look.view().theme, 1, "the next theme shows");
    let closed = Out::Shown(LookShown { open: false });
    assert_eq!(
        look.update(key(Some(ThemeAct::Keep))),
        [Out::Keep(1), closed]
    );
    assert!(!look.open(), "the picker closes");
}

// COMP-8, FONT-35, FONT-36, PANES-15: a click on a font of the open list sets it; a click on a
// font while the font list is closed is held in the picker.
#[test]
fn a_click_on_a_font_goes_to_the_font_list() {
    let mut look = opened();
    assert_eq!(look.update(Msg::click(Some(1), false)), [Out::Held]);
    assert_eq!(look.update(Msg::click(None, true)), [], "the button");
    assert_eq!(items(&look).len(), 2, "the button opens the font list");
    assert_eq!(
        look.update(Msg::click(Some(1), false)),
        [set("Iosevka Term")]
    );
    assert_eq!(look.update(Msg::click(None, false)), [Out::Held]);
}

// COMP-3, KEYMAP-3: a closed picker gives each key and each click back to the parent; an open
// picker leaves a global key to the parent.
#[test]
fn the_group_leaves_a_key_and_a_click_to_the_parent() {
    let mut look = Look::new(3);
    assert_eq!(look.update(key(Some(ThemeAct::Down))), [Out::Unused]);
    assert_eq!(look.update(Msg::click(None, false)), [Out::Unused]);
    let mut look = opened();
    assert_eq!(look.update(Msg::key(false, None, true)), [Out::Pass]);
    let closed = Out::Shown(LookShown { open: false });
    assert_eq!(look.update(Msg::key(true, None, false)), [closed]);
    assert!(!look.open(), "esc closes the picker");
}

// COMP-8, FONT-36, PANES-48: `esc` or the action `font` while the font list is open closes only
// the font list: the picker stays open, and the theme does not change.
#[test]
fn esc_or_font_in_the_open_font_list_closes_only_the_list() {
    for msg in [Msg::key(true, None, false), key(Some(ThemeAct::Font))] {
        let mut look = fonts_open();
        assert_eq!(look.update(msg.clone()), [], "{msg:?}");
        assert!(items(&look).is_empty(), "the font list closes: {msg:?}");
        assert!(look.open(), "the picker stays open: {msg:?}");
        assert_eq!(look.view().theme, 0, "the theme stays: {msg:?}");
    }
}

// FONT-35, FONT-38: the answer of the runtime to a set of a font goes out of the group as a line
// of the flash line and the escape sequence for the terminal.
#[test]
fn the_answer_of_a_set_goes_out_as_a_flash_and_an_escape() {
    let mut look = opened();
    let answer = fonts::Msg::Set {
        family: "Iosevka Term".into(),
        name: "Iosevka Term".into(),
        result: Ok(Some("\x1b]50;x\x07".into())),
    };
    let escape = SafeCmd::Fonts(fonts::SafeCmd::Escape("\x1b]50;x\x07".into()));
    assert_eq!(
        look.update(answer.into()),
        [Out::Flash("Font: Iosevka Term".into()), Out::Safe(escape)]
    );
}

// D-R1-2: the group tells the open of the theme picker once after an update that changed it, and
// nothing after an update that did not.
#[test]
fn the_group_tells_the_open_of_the_picker_once_per_change() {
    let mut look = Look::new(3);
    let shown = |outs: Vec<Out>| {
        outs.into_iter()
            .filter(|o| matches!(o, Out::Shown(_)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shown(look.update(Msg::open())),
        [Out::Shown(LookShown { open: true })]
    );
    assert_eq!(
        shown(look.update(Msg::key(false, None, true))),
        [],
        "no change"
    );
    assert_eq!(
        shown(look.update(Msg::close())),
        [Out::Shown(LookShown { open: false })]
    );
}
