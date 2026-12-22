use super::{Buffer, Color, Rect, Region, Selection, base64, char_at, col_at, dropped_files};
use crate::runtime::test_folder;
use ratatui::crossterm::event::KeyModifiers;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget};
use std::{env, fs, iter};

#[test]
fn dropped_files_are_paths_and_nothing_else() {
    let dir = test_folder::own(env::temp_dir().join(format!("zendo-drop-{}", test_folder::tag())));
    fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("shot 1.png"), dir.join("notes.md"));
    fs::write(&a, b"png").unwrap();
    fs::write(&b, b"# n").unwrap();
    let (sa, sb) = (a.display().to_string(), b.display().to_string());
    assert_eq!(
        dropped_files(&sa),
        Some(vec![a.clone()]),
        "one path with a space"
    );
    assert_eq!(
        dropped_files(&format!("{} {sb}", sa.replace(' ', "\\ "))),
        Some(vec![a.clone(), b.clone()]),
        "escaped space, two files"
    );
    assert_eq!(
        dropped_files(&format!("'{sa}' '{sb}' ")),
        Some(vec![a.clone(), b.clone()]),
        "quoted"
    );
    assert_eq!(
        dropped_files(&format!("file://{}", sa.replace(' ', "%20"))),
        Some(vec![a.clone()])
    );
    assert_eq!(
        dropped_files("look at notes.md please"),
        None,
        "text stays text"
    );
    assert_eq!(
        dropped_files(&format!("{sb} and more")),
        None,
        "a path and words is text"
    );
    assert_eq!(dropped_files("/no/such/file.png"), None);
    let _ = fs::remove_dir_all(&dir);
}

// CLAUDE-16: macOS names a screenshot `Screenshot … at 9.12.18\u{202f}PM.png`. A terminal escapes
// the spaces of a dropped path but not the narrow no-break space, so it is part of the name.
#[test]
fn a_dropped_macos_screenshot_is_one_file() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-drop-nbsp-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let shot = dir.join("Screenshot 2026-11-14 at 9.12.18\u{202f}PM.png");
    fs::write(&shot, b"png").unwrap();
    let escaped = shot.display().to_string().replace(' ', "\\ ");
    assert_eq!(
        dropped_files(&escaped),
        Some(vec![shot.clone()]),
        "escaped spaces, a narrow no-break space"
    );
    assert_eq!(
        dropped_files(&format!("{escaped} ")),
        Some(vec![shot.clone()]),
        "with the space a terminal adds"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn base64_matches_known_values() {
    assert_eq!(base64(b"Man"), "TWFu");
    assert_eq!(base64(b"Ma"), "TWE=");
    assert_eq!(base64(b"M"), "TQ==");
    assert_eq!(base64("кэш".as_bytes()), "0LrRjdGI");
}

#[test]
fn selection_stays_inside_its_panel() {
    let area = Rect::new(0, 0, 40, 3);
    let mut buf = Buffer::empty(area);
    let lines = vec![
        Line::raw("left text one       right side A"),
        Line::raw("left text two       right side B"),
        Line::raw("left three          right side C"),
    ];
    Paragraph::new(lines).render(area, &mut buf);
    // The left panel is columns 0..20.
    let left = Rect::new(0, 0, 20, 3);
    let mut s = Selection::start(Region::Note, left, 5, 0);
    s.drag(35, 1); // dragged into the right panel: clamped to the left one
    assert_eq!(s.text(&buf), "text one\nleft text two");
}

const TABLE: [&str; 6] = [
    "┌──────┬──────────┐",
    "│ Name │ Value    │",
    "├──────┼──────────┤",
    "│ a    │ first    │",
    "│      │ wrapped  │",
    "└──────┴──────────┘",
];

fn table_buffer() -> (Rect, Buffer) {
    let area = Rect::new(0, 0, 30, 7);
    let mut buf = Buffer::empty(area);
    let lines: Vec<Line> = iter::once("text before")
        .chain(TABLE)
        .map(Line::raw)
        .collect();
    Paragraph::new(lines).render(area, &mut buf);
    (area, buf)
}

#[test]
fn a_mouse_selection_in_a_table_keeps_to_the_column() {
    // PANES-34: from "first" down and to the left; the column of the names stays out.
    let (area, mut buf) = table_buffer();
    let mut s = Selection::start(Region::Note, area, 9, 4);
    s.drag(16, 5);
    assert_eq!(s.text(&buf), "first\nwrapped");
    s.paint(&mut buf, Color::Red, Color::Black);
    assert_eq!(buf[(9, 4)].bg, Color::Red);
    assert_ne!(
        buf[(2, 5)].bg,
        Color::Red,
        "the other column is not selected"
    );
    assert_ne!(
        buf[(19, 5)].bg,
        Color::Red,
        "past the table is not selected"
    );
}

#[test]
fn a_mouse_selection_that_starts_before_a_table_goes_line_by_line() {
    // PANES-34
    let (area, buf) = table_buffer();
    let mut s = Selection::start(Region::Note, area, 0, 0);
    s.drag(5, 2);
    assert_eq!(s.text(&buf), "text before\n┌──────┬──────────┐\n│ Name");
}

#[test]
fn ctrl_or_shift_selects_whole_lines_in_a_table() {
    // PANES-43: the modifier breaks the glass of the cell.
    let (area, buf) = table_buffer();
    let mut s = Selection::start(Region::Note, area, 9, 4).with(KeyModifiers::NONE);
    s.drag(12, 5);
    s.hold(KeyModifiers::CONTROL);
    assert!(s.free);
    assert_eq!(s.text(&buf), "first    │\n│      │ wrap");
    let s = Selection::start(Region::Note, area, 9, 4).with(KeyModifiers::SHIFT);
    assert!(s.free && !s.chat);
}

#[test]
fn alt_marks_the_selection_for_the_chat() {
    // PANES-44
    let s = Selection::start(Region::Note, Rect::new(0, 0, 10, 2), 1, 1).with(KeyModifiers::ALT);
    assert!(s.chat && !s.free);
}

#[test]
fn col_at_finds_the_char_under_the_pointer() {
    // PANES-46: the cursor goes to the char under the click, and stays in the text of the row.
    assert_eq!(col_at("hello  ", 0), 0);
    assert_eq!(col_at("hello  ", 2), 2);
    assert_eq!(col_at("hello  ", 40), 4, "past the end: the last char");
    assert_eq!(col_at("日本語", 2), 1, "a wide char takes two columns");
    assert_eq!(col_at("", 3), 0);
}

// NAV-1: the char under a column of a row; none past the end of its text, where `col_at` clamps.
#[test]
fn the_char_at_a_column_is_none_past_the_end() {
    assert_eq!(char_at("ab 漢c  ", 0), Some(0));
    assert_eq!(
        char_at("ab 漢c  ", 4),
        Some(3),
        "a wide char takes two columns"
    );
    assert_eq!(char_at("ab 漢c  ", 5), Some(4));
    assert_eq!(
        char_at("ab 漢c  ", 6),
        None,
        "the spaces at the end are no text"
    );
    assert_eq!(col_at("ab 漢c  ", 9), 4, "`col_at` clamps to the last char");
}
