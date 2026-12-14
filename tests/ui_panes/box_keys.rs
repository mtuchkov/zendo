//! The keys of the search box, the find panel, the file name filter of the tree, the theme list and
//! the question of a file come from the keymap; only `esc` stays fixed (docs/zendo/panes/keymap.md,
//! PANES-48).

use crate::common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use zendo::core::app::Mode;
use zendo::runtime::Driver as App;

const KEYS: &str = r#"
[list]
down = ["ctrl-d"]
open = ["ctrl-o"]
[theme]
down = ["ctrl-d"]
keep = ["ctrl-o"]
[question]
complete = ["ctrl-t"]
"#;

fn remapped(name: &str) -> App {
    let root = repo(
        name,
        &[
            ("docs/notes/2026-11-18-a.md", "# A\n\nOne apple.\n"),
            ("docs/notes/2026-11-18-b.md", "# B\n\nTwo apples.\n"),
            ("docs/zendo/x.md", "# X\n"),
        ],
    );
    let a = common::app_with_keys(&root, KEYS);
    assert!(
        a.key_help.problems().is_empty(),
        "{:?}",
        a.key_help.problems()
    );
    a
}

fn press(a: &mut App, code: KeyCode, m: KeyModifiers) {
    a.on_key(KeyEvent::new(code, m));
}

/// PANES-48: in the theme list, the keys of the keymap move and keep; the old keys do not; `esc`
/// still cancels.
#[test]
fn the_theme_list_takes_its_keys_from_the_keymap() {
    let mut a = remapped("box-theme");
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    let first = a.picker.view().theme;
    press(&mut a, KeyCode::Char('j'), KeyModifiers::NONE);
    assert_eq!(a.picker.view().theme, first, "j is not the key any more");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert_ne!(a.picker.view().theme, first);
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(
        (a.picker.open(), a.picker.view().theme),
        (false, first),
        "esc is fixed"
    );
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    press(&mut a, KeyCode::Char('d'), KeyModifiers::CONTROL);
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert!(!a.picker.open());
    assert_ne!(a.picker.view().theme, first, "ctrl-o keeps the theme");
}

/// PANES-48: in the find panel, the keys of the keymap move and open; a plain char types. The
/// search of the notes is the Notes mode of the panel (FILES-69).
#[test]
fn the_search_box_takes_its_keys_from_the_keymap() {
    let mut a = remapped("box-search");
    a.open_find();
    press(&mut a, KeyCode::BackTab, KeyModifiers::SHIFT);
    for c in "apple".chars() {
        press(&mut a, KeyCode::Char(c), KeyModifiers::NONE);
    }
    a.settle_find();
    assert_eq!(a.docs.find_view().rows.len(), 2, "a plain char types");
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(a.docs.find_view().sel, 0, "down is not the key any more");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert_eq!(a.docs.find_view().sel, 1);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert!(
        a.overlays.has(zendo::core::app::overlays::Overlay::Find),
        "enter is not the key any more"
    );
    press(&mut a, KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(a.docs.writer().mode(), Mode::Read);
}

/// PANES-48: in the question of a file, the key of the keymap completes the folder.
#[test]
fn the_question_of_a_file_takes_its_keys_from_the_keymap() {
    let mut a = remapped("box-question");
    a.files(zendo::core::app::FilesMsg::Tree {
        act: zendo::core::app::TreeAct::File(Some("docs/notes/2026-11-18-a.md".into()), 'm'),
        works: false,
        at: String::new(),
    });
    let text = |a: &App| {
        a.docs
            .library_view()
            .prompt
            .and_then(|p| p.field().map(|f| f.text().to_string()))
            .unwrap_or_default()
    };
    assert_eq!(text(&a), "docs/notes");
    for _ in 0..5 {
        press(&mut a, KeyCode::Backspace, KeyModifiers::NONE);
    }
    for c in "zen".chars() {
        press(&mut a, KeyCode::Char(c), KeyModifiers::NONE);
    }
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(text(&a), "docs/zen", "tab is not the key any more");
    press(&mut a, KeyCode::Char('t'), KeyModifiers::CONTROL);
    assert_eq!(text(&a), "docs/zendo/");
}
