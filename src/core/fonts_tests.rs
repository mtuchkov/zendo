//! The font list of the theme picker alone (COMP-4; docs/zendo/fonts-tip.md).
use super::{Cmd, Font, FontTip, Key, Msg, Out, SafeCmd};

/// A recommended font with its family name and the name of the list.
fn font(family: &str, name: &str) -> Font {
    Font {
        family: family.into(),
        name: name.into(),
    }
}

/// The font list of the machine of a test: its place, and what the runtime found there.
fn seen(installed: Vec<Font>, missing: bool, works: bool, current: Option<&str>) -> FontTip {
    let mut tip = FontTip::default();
    let place = Msg::Place {
        dirs: vec!["/fonts".into()],
        recipes: "/recipes.toml".into(),
        terminal: "kitty".into(),
    };
    assert_eq!(tip.update(place), []);
    let current = current.map(str::to_string);
    let msg = Msg::Seen {
        installed,
        missing,
        works,
        current,
    };
    assert_eq!(tip.update(msg), []);
    tip
}

/// Two fonts on the machine, a working recipe, and no font set yet.
fn two() -> FontTip {
    let fonts = vec![
        font("JetBrains Mono", "JetBrains Mono"),
        font("Iosevka Term", "Iosevka Term"),
    ];
    seen(fonts, true, true, None)
}

// COMP-4, COMP-6, FONT-34: the open of the theme picker closes the list and asks the runtime to
// look at the fonts and the recipe of the place that the start told.
#[test]
fn the_open_of_the_picker_asks_for_the_fonts_of_the_place() {
    let mut tip = two();
    tip.update(Msg::Open);
    let look = Cmd::Look {
        dirs: vec!["/fonts".into()],
        recipes: "/recipes.toml".into(),
        terminal: "kitty".into(),
    };
    assert_eq!(tip.update(Msg::Look), [Out::Do(look)]);
    assert!(tip.view().items.is_empty(), "the list closes");
}

/// The tip and the button of the list that the view shows.
fn tip_and_button(tip: &FontTip) -> (bool, Option<String>) {
    let shown = tip.view();
    (shown.tip, shown.button)
}

// COMP-4, FONT-34, FONT-37: with every recommended font on the machine and a working recipe, the
// picker shows the font list with the font that the recipe set last, and no tip.
#[test]
fn all_fonts_on_the_machine_show_the_list_and_no_tip() {
    let fonts = vec![font("Iosevka Term", "Iosevka Term")];
    let tip = seen(fonts, false, true, Some("Iosevka Term"));
    let list = Some("Font  [ Iosevka Term ▾ ]".to_string());
    assert_eq!(tip_and_button(&tip), (false, list));
}

// COMP-4, FONT-34, FONT-37: with one recommended font missing, another on the machine and a
// working recipe, the picker shows both the tip and the font list (decision of the user on
// 2026-12-13, #263).
#[test]
fn one_missing_font_shows_the_tip_and_the_list() {
    let fonts = vec![font("JetBrains Mono", "JetBrains Mono")];
    let tip = seen(fonts, true, true, None);
    let list = Some("Font  [ choose ▾ ]".to_string());
    assert_eq!(tip_and_button(&tip), (true, list));
}

// COMP-4, FONT-34, FONT-37: with no recommended font on the machine, the picker shows the tip and
// no font list, also with a working recipe.
#[test]
fn no_font_on_the_machine_shows_the_tip_and_no_list() {
    let tip = seen(Vec::new(), true, true, None);
    assert_eq!(tip_and_button(&tip), (true, None));
}

// COMP-4, FONT-34, FONT-37: without a working recipe, the picker shows the tip and no font list,
// also with every recommended font on the machine.
#[test]
fn no_working_recipe_shows_the_tip_and_no_list() {
    let fonts = vec![font("JetBrains Mono", "JetBrains Mono")];
    let tip = seen(fonts, false, false, None);
    assert_eq!(tip_and_button(&tip), (true, None));
}

// COMP-4, FONT-36: the list opens at the font that the recipe set last, and its keys move round
// it; with no list to show, nothing opens.
#[test]
fn the_list_opens_at_the_current_font_and_moves_round() {
    let fonts = vec![
        font("JetBrains Mono", "JetBrains Mono"),
        font("Iosevka Term", "Iosevka Term"),
    ];
    let mut tip = seen(fonts, false, true, Some("Iosevka Term"));
    assert_eq!(tip.update(Msg::Open), []);
    let selected = |tip: &FontTip| tip.view().items.iter().position(|i| i.selected);
    let names: Vec<String> = tip.view().items.into_iter().map(|i| i.name).collect();
    assert_eq!(names, ["JetBrains Mono", "Iosevka Term"]);
    assert_eq!(selected(&tip), Some(1));
    assert_eq!(tip.update(Msg::Key(Key::Down)), []);
    assert_eq!(selected(&tip), Some(0), "down past the end goes to the top");
    assert_eq!(tip.update(Msg::Key(Key::Up)), []);
    assert_eq!(selected(&tip), Some(1), "up past the top goes to the end");
    assert_eq!(
        tip.update(Msg::Key(Key::Other)),
        [],
        "the open list takes each key"
    );
    assert_eq!(tip.update(Msg::Key(Key::Close)), []);
    assert!(tip.view().items.is_empty());
    let mut none = seen(Vec::new(), true, true, None);
    none.update(Msg::Open);
    assert!(none.view().items.is_empty(), "no list to open");
}

// COMP-3, COMP-4: while the list is closed, a key and a click on a font are the parent's.
#[test]
fn a_closed_list_leaves_the_keys_and_the_clicks_to_the_parent() {
    let mut tip = two();
    for key in [Key::Down, Key::Up, Key::Keep, Key::Close, Key::Other] {
        assert_eq!(tip.update(Msg::Key(key)), [Out::Unused], "{key:?}");
    }
    assert_eq!(tip.update(Msg::Pick(0)), [Out::Unused]);
}

// COMP-4, COMP-6, FONT-35: the kept font of the list, and a click on a font, close the list and
// ask the runtime to set it by the recipe of the terminal; a font that is not in the list sets
// nothing.
#[test]
fn a_kept_or_clicked_font_asks_the_recipe_to_set_it() {
    let set = |family: &str| Cmd::Set {
        recipes: "/recipes.toml".into(),
        terminal: "kitty".into(),
        family: family.into(),
        name: family.into(),
    };
    let mut tip = two();
    tip.update(Msg::Open);
    tip.update(Msg::Key(Key::Down));
    assert_eq!(
        tip.update(Msg::Key(Key::Keep)),
        [Out::Do(set("Iosevka Term"))]
    );
    assert!(tip.view().items.is_empty(), "the list closes");
    tip.update(Msg::Open);
    assert_eq!(tip.update(Msg::Pick(0)), [Out::Do(set("JetBrains Mono"))]);
    tip.update(Msg::Open);
    assert_eq!(tip.update(Msg::Pick(5)), []);
    assert!(tip.view().items.is_empty(), "the list closes");
}

// COMP-4, FONT-35, FONT-38: the recipe set the font: the button shows it, the flash line names it,
// and the escape sequence of the recipe goes to the terminal; a failure names the doctor and keeps
// the font.
#[test]
fn the_end_of_a_set_shows_the_font_or_the_failure() {
    let mut tip = two();
    let done = |result| Msg::Set {
        family: "Iosevka Term".into(),
        name: "Iosevka".into(),
        result,
    };
    let failed = tip.update(done(Err("no recipe".into())));
    let flash = "The font recipe failed: no recipe. Run `zendo doctor --fix --agent`.";
    assert_eq!(failed, [Out::Flash(flash.into())]);
    assert_eq!(tip.view().button.as_deref(), Some("Font  [ choose ▾ ]"));
    let escape = SafeCmd::Escape("\x1b]50;Iosevka\x07".into());
    let set = tip.update(done(Ok(Some("\x1b]50;Iosevka\x07".into()))));
    assert_eq!(set, [Out::Flash("Font: Iosevka".into()), Out::Safe(escape)]);
    assert_eq!(
        tip.view().button.as_deref(),
        Some("Font  [ Iosevka Term ▾ ]")
    );
    assert_eq!(
        tip.update(done(Ok(None))),
        [Out::Flash("Font: Iosevka".into())]
    );
}
