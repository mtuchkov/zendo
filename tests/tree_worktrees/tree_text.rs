//! The text view of the file tree, and a code file in the note pane.

use crate::common;
use common::{app, draw, key, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::query;
use zendo::core::app::{Focus, info};
use zendo::core::docs;
use zendo::core::shared::tree::View;
use zendo::keys::KeyCode;
use zendo::text::zendo_dir;

// FILES-20, FILES-21: `v` comes to the text view: it lists code files; a code file opens in the note pane in the colors
// of its language.
#[test]
fn the_text_view_opens_a_code_file_with_its_colors() {
    let root = repo(
        "tree-text",
        &[
            ("docs/notes/2026-11-12-a.md", "# A\n"),
            ("src/main.rs", "fn main() {\n    let x = 42;\n}\n"),
        ],
    );
    let mut a = app(&root);
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_show_view(View::Text));

    a.settle();
    draw(&mut a, 140, 30);
    a.tree(docs::Msg::tree_reveal(PathBuf::from(Path::new(
        "src/main.rs",
    ))));
    key(&mut a, KeyCode::Enter);
    assert!(
        query::docs(&a)
            .library_view()
            .current
            .is_some_and(|p| p.ends_with("src/main.rs")),
        "{:?}",
        query::docs(&a).library_view().current
    );
    let mut term = Terminal::new(TestBackend::new(140, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let cells: Vec<_> = (0..30u16)
        .flat_map(|y| (0..140u16).map(move |x| (x, y)))
        .collect();
    let at = cells
        .windows(2)
        .find(|w| buf[w[0]].symbol() == "f" && buf[w[1]].symbol() == "n")
        .map(|w| w[0])
        .expect("fn on the screen");
    assert_eq!(
        buf[at].fg,
        info::theme(&a).acc,
        "`fn` has the keyword color"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-22, FILES-23: a code file shows 120 chars wide with line numbers; a wrapped line has its
// number on its first row only; write mode shows it the same way.
#[test]
fn a_code_file_has_line_numbers_wraps_and_writes_as_it_reads() {
    let long = format!("    let words = \"{}\";", "word ".repeat(40).trim_end());
    let body = format!("fn main() {{\n{long}\n}}\n");
    let root = repo(
        "code-view",
        &[
            ("docs/notes/2026-11-12-a.md", "# A\n"),
            ("src/main.rs", &body),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join("src/main.rs"));
    let screen = draw(&mut a, 200, 30);
    let row = |s: &[String], text: &str| {
        s.iter()
            .position(|r| r.contains(text))
            .unwrap_or_else(|| panic!("{text}: {s:#?}"))
    };
    let first = row(&screen, "let words");
    assert!(
        screen[first].trim_start().starts_with("2 "),
        "the number of the line: {}",
        screen[first]
    );
    let next = &screen[first + 1];
    assert!(
        next.contains("word") && !next.trim_start().starts_with('3'),
        "a wrapped row has no number: {next}"
    );
    assert!(
        screen[first + 2].trim_start().starts_with("3 }"),
        "the next line has the next number: {}",
        screen[first + 2]
    );
    let width = screen[first].trim_end().len() - screen[first].find("let").unwrap() + 4;
    assert!(
        (110..=120).contains(&width),
        "about 120 chars of code: {width}"
    );
    key(&mut a, KeyCode::Char('i'));
    let written = draw(&mut a, 200, 30);
    let body_of = |s: &[String]| s[row(s, "fn main")..row(s, "3 }") + 1].to_vec();
    assert_eq!(
        body_of(&written),
        body_of(&screen),
        "write mode looks as read mode"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-24: the text view shows each extension in the color of its kind of file, from the theme.
#[test]
fn the_extensions_have_the_colors_of_the_theme() {
    let root = repo(
        "tree-ext",
        &[
            ("docs/notes/2026-11-12-a.md", "# A\n"),
            ("src/main.rs", "fn main() {}\n"),
            ("Cargo.toml", "[package]\n"),
        ],
    );
    let mut a = app(&root);
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    // As a click on its letter: `v` would dim the tree under its hint (FILES-74).
    a.tree(docs::Msg::tree_show_view(View::Text));

    a.settle();
    a.tree(docs::Msg::tree_reveal(PathBuf::from(Path::new(
        "src/main.rs",
    ))));
    let mut term = Terminal::new(TestBackend::new(140, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let color_of = |text: &str| {
        let cells: Vec<_> = (2..30u16)
            .flat_map(|y| (0..60u16).map(move |x| (x, y)))
            .collect();
        let at = cells
            .windows(text.len())
            .find(|w| {
                w.iter()
                    .zip(text.chars())
                    .all(|(c, ch)| buf[*c].symbol() == ch.to_string())
            })
            .map(|w| w[0])
            .unwrap_or_else(|| panic!("{text} in the tree"));
        buf[at].fg
    };
    let ext = info::theme(&a).ext;
    assert_eq!(color_of(".rs"), ext.code);
    assert_eq!(color_of(".toml"), ext.config);
    assert_eq!(color_of(".md"), ext.doc);
    let _ = fs::remove_dir_all(&root);
}

// FILES-22, PANES-22, KEEP-1, KEEP-10: alt-= and alt-- change the code column on a code file for this
// run only, and keep the text column; a width of the code column in `.zendo/db.json` counts no more.
#[test]
fn the_width_keys_change_the_code_column_on_a_code_file() {
    use zendo::keys::{KeyEvent, KeyModifiers};
    let root = repo(
        "code-width",
        &[
            ("docs/notes/2026-11-12-a.md", "# A\n"),
            ("src/main.rs", "fn main() {}\n"),
        ],
    );
    // The widths that an earlier zendo kept for the repository.
    let dir = zendo_dir::dir(&root);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("db.json"), r#"{"column": 50, "code_column": 90}"#).unwrap();
    let mut a = app(&root);
    a.open_file(root.join("src/main.rs"));
    let text = info::column_width(&a);
    assert_eq!(
        (info::code_width(&a), text),
        (120, 76),
        "not the widths of db.json"
    );
    a.on_key(KeyEvent::new(KeyCode::Char('-'), KeyModifiers::ALT));
    assert_eq!((info::code_width(&a), info::column_width(&a)), (116, text));
    assert_eq!(
        info::code_width(&app(&root)),
        120,
        "the next run has the width of the settings"
    );
    let _ = fs::remove_dir_all(&root);
}
