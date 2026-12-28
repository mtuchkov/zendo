//! The head of a note and the headings of its text, in read mode and write mode: the head names the
//! file and shows no heading; each heading of the text stays in its place (NOTE-31, NOTE-52, #74).
use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Modifier;
use std::fs;
use std::path::PathBuf;
use zendo::core::app::{Focus, Msg, info, query};
use zendo::core::docs;
use zendo::keys::KeyCode;
use zendo::runtime::Driver;

/// A note with front matter, two `# ` lines and a heading of the second level; its date row starts
/// with `FRONT_DAY`.
const FRONT: &str = "docs/notes/2026-11-12-front.md";
const FRONT_TEXT: &str =
    "---\ntitle: x\n---\n# other\n\n# zendo\n\n## part\n\nThe first paragraph.\n";
const FRONT_DAY: &str = "Thu 12 Nov";
/// A note whose first line is its title, with no front matter.
const BARE: &str = "docs/notes/2026-11-13-bare.md";
const BARE_TEXT: &str = "# zendo\n\n## part\n\nThe first paragraph.\n";
const BARE_DAY: &str = "Fri 13 Nov";
const SIZE: (u16, u16) = (100, 30);
const FILL: usize = 40;

/// An app on `rel` of a repository with both notes, drawn once.
fn opened(name: &str, rel: &str) -> (PathBuf, Driver) {
    let root = repo(name, &[(FRONT, FRONT_TEXT), (BARE, BARE_TEXT)]);
    let mut a = app(&root);
    a.open_file(root.join(rel));
    draw(&mut a, SIZE.0, SIZE.1);
    (root, a)
}

/// An app on the note with front matter and 40 paragraphs after its text, more than a screen.
fn long_front(name: &str) -> (PathBuf, Driver) {
    long_note(name, (FRONT, FRONT_TEXT))
}

/// An app on the note `rel` with the text `text` and 40 paragraphs after it.
fn long_note(name: &str, (rel, text): (&str, &str)) -> (PathBuf, Driver) {
    let long = format!(
        "{text}{}",
        "\nA paragraph of filler text, long enough to wrap at a narrow width.\n".repeat(FILL)
    );
    let root = repo(name, &[(rel, &long)]);
    let mut a = app(&root);
    a.open_file(root.join(rel));
    (root, a)
}

/// The head row above the date row that starts with `day`, and the rows of the text under the
/// date row, each trimmed.
fn head_and_text(a: &mut Driver, day: &str) -> (String, Vec<String>) {
    head_and_text_at(a, day, SIZE)
}

/// `head_and_text` on a screen of `(w, h)`.
fn head_and_text_at(a: &mut Driver, day: &str, (w, h): (u16, u16)) -> (String, Vec<String>) {
    let rows: Vec<String> = draw(a, w, h).iter().map(|r| r.trim().to_string()).collect();
    let d = rows
        .iter()
        .position(|r| r.starts_with(day))
        .unwrap_or_else(|| panic!("the date row `{day}` on the screen: {rows:#?}"));
    (rows[d - 1].clone(), rows[d + 1..].to_vec())
}

/// The rows of `text` that are `s`, with the screen in the failure.
fn rows_equal(text: &[String], s: &str) -> Vec<usize> {
    (0..text.len()).filter(|k| text[*k] == s).collect()
}

/// The row of `text` that is `s`, which shows once.
fn once(text: &[String], s: &str) -> usize {
    let found = rows_equal(text, s);
    assert_eq!(found.len(), 1, "one row `{s}`: {text:#?}");
    found[0]
}

/// Whether the first char of the head row, the row above the date row that starts with `day`, is
/// bold.
fn head_bold(a: &mut Driver, day: &str) -> bool {
    let mut term = Terminal::new(TestBackend::new(SIZE.0, SIZE.1)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer();
    let row = |y: u16| -> String { (0..SIZE.0).map(|x| buf[(x, y)].symbol()).collect() };
    let date = (0..SIZE.1)
        .find(|y| row(*y).trim_start().starts_with(day))
        .unwrap_or_else(|| panic!("the date row `{day}`"));
    let head = row(date - 1);
    let x = head.chars().take_while(|c| *c == ' ').count();
    buf[(u16::try_from(x).unwrap(), date - 1)]
        .modifier
        .contains(Modifier::BOLD)
}

/// Write mode with the cursor at `(row, col)`.
fn write_at(a: &mut Driver, (row, col): (usize, usize)) {
    if !query::docs(a).writing() {
        key(a, KeyCode::Char('i'));
    }
    a.editor(docs::Msg::editor_cursor(row, col));
}

// NOTE-31, NOTE-52 (#74): in read mode, the head of a note with front matter names its file as plain
// text; the front matter, both `# ` lines and the heading of the second level show in the text in
// the order of the file, each once.
#[test]
fn read_mode_names_the_file_and_shows_each_heading_in_its_place() {
    let (root, mut a) = opened("head-read-front", FRONT);
    let (head, text) = head_and_text(&mut a, FRONT_DAY);
    assert_eq!(head, "2026-11-12-front.md", "the head names the file");
    assert!(!head_bold(&mut a, FRONT_DAY), "the name is plain text");
    let rows = [
        once(&text, "title: x"),
        once(&text, "other"),
        once(&text, "zendo"),
        once(&text, "part"),
        once(&text, "The first paragraph."),
    ];
    assert!(rows.windows(2).all(|p| p[0] < p[1]), "in order: {text:#?}");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-31, NOTE-52 (#74): without front matter, the head names the file and the title line is the
// first row of the text.
#[test]
fn read_mode_shows_the_title_on_the_first_line_in_the_text() {
    let (root, mut a) = opened("head-read-bare", BARE);
    let (head, text) = head_and_text(&mut a, BARE_DAY);
    assert_eq!(head, "2026-11-13-bare.md");
    let rows = [once(&text, "zendo"), once(&text, "part")];
    assert!(rows[0] < rows[1], "{text:#?}");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-30, NOTE-31, NOTE-52 (#74): in write mode the head stays the name of the file wherever the
// cursor is; the cursor row on a heading shows its source in its place in the text, once, under
// the row above it, and the other headings as read mode shows them.
#[test]
fn write_mode_shows_each_heading_in_its_place() {
    let (root, mut a) = opened("head-write-front", FRONT);
    for (at, source, shown) in [
        ((9, 2), "The first paragraph.", ["other", "zendo", "part"]),
        ((3, 0), "# other", ["zendo", "part", "title: x"]),
        ((5, 3), "# zendo", ["other", "part", "title: x"]),
        ((7, 0), "## part", ["other", "zendo", "title: x"]),
    ] {
        write_at(&mut a, at);
        let (head, text) = head_and_text(&mut a, FRONT_DAY);
        assert_eq!(head, "2026-11-12-front.md", "the head at {at:?}");
        let row = once(&text, source);
        for s in shown {
            once(&text, s);
        }
        if source == "# other" {
            assert_eq!(text[row - 1], "---", "the row above the first heading");
        }
    }
    let (root2, mut b) = opened("head-write-bare", BARE);
    write_at(&mut b, (0, 0));
    let (head, text) = head_and_text(&mut b, BARE_DAY);
    assert_eq!(head, "2026-11-13-bare.md");
    let first = text.iter().position(|r| !r.is_empty());
    assert_eq!(
        first,
        Some(once(&text, "# zendo")),
        "the title is the first row of the text"
    );
    once(&text, "part");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&root2);
}

// NOTE-31 (#74): leaving write mode with the cursor on the first heading after the front matter
// keeps the head on the screen: the text does not move when the mode changes.
#[test]
fn leaving_write_mode_on_a_heading_keeps_the_head_in_sight() {
    let (root, mut a) = long_front("head-esc-front");
    let (_, read) = head_and_text(&mut a, FRONT_DAY);
    write_at(&mut a, (3, 2));
    head_and_text(&mut a, FRONT_DAY);
    key(&mut a, KeyCode::Esc);
    assert!(!query::docs(&a).writing(), "read mode");
    let (_, text) = head_and_text(&mut a, FRONT_DAY);
    assert_eq!(text, read, "the rows of read mode as before write mode");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-28, NOTE-31 (#74): write mode from the read cursor on the head, where a note opens, keeps
// the head on the screen, also on a low screen whose margin is less than the head: the text does
// not move when the mode changes.
#[test]
fn entering_write_mode_from_the_head_keeps_the_head_in_sight() {
    const LOW: (u16, u16) = (100, 12);
    let cases = [
        (
            FRONT,
            FRONT_TEXT,
            FRONT_DAY,
            "2026-11-12-front.md",
            ["", "---", "title: x"],
        ),
        (
            BARE,
            BARE_TEXT,
            BARE_DAY,
            "2026-11-13-bare.md",
            ["", "# zendo", ""],
        ),
    ];
    for ((rel, body, day, name, top), drawn) in cases
        .into_iter()
        .zip([false, true])
        .chain(cases.into_iter().zip([true, false]))
    {
        let (root, mut a) = long_note(&format!("head-enter-{drawn}-{}", top[1].len()), (rel, body));
        a.send(Msg::Resize {
            width: LOW.0,
            height: LOW.1,
        });
        a.focus_on(Focus::Note);
        if drawn {
            head_and_text_at(&mut a, day, LOW);
        }
        key(&mut a, KeyCode::Char('i'));
        assert!(query::docs(&a).writing(), "write mode");
        assert_eq!(
            query::docs(&a).read_scroll(),
            0,
            "the view stays, drawn before: {drawn}"
        );
        let (head, text) = head_and_text_at(&mut a, day, LOW);
        assert_eq!(head, name, "the head stays, drawn before: {drawn}");
        assert_eq!(text[..3], top, "the text stays: {text:#?}");
        let _ = fs::remove_dir_all(&root);
    }
}

// NOTE-10, NOTE-52 (#74): front matter typed above the title of a note keeps its title: the note
// keeps the name `Front test`, not the name of its file, and read mode shows the title line in the
// text under the new front matter.
#[test]
fn a_front_matter_edit_keeps_the_title_of_the_note() {
    const NOTE: &str = "docs/notes/2026-11-14-front.md";
    let root = repo(
        "head-front-edit",
        &[(NOTE, "# Front test\n\nThe first paragraph.\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    draw(&mut a, SIZE.0, SIZE.1);
    write_at(&mut a, (0, 0));
    for line in ["---", "title: x", "---"] {
        typ(&mut a, line);
        key(&mut a, KeyCode::Enter);
    }
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        fs::read_to_string(root.join(NOTE)).unwrap(),
        "---\ntitle: x\n---\n# Front test\n\nThe first paragraph.\n"
    );
    let title = info::note_facts(&a).map(|n| n.title.to_string());
    assert_eq!(
        title.as_deref(),
        Some("Front test"),
        "the title of the note"
    );
    let (head, text) = head_and_text(&mut a, "Sat 14 Nov");
    assert_eq!(head, "2026-11-14-front.md");
    let rows = [once(&text, "title: x"), once(&text, "Front test")];
    assert!(rows[0] < rows[1], "{text:#?}");
    let _ = fs::remove_dir_all(&root);
}
