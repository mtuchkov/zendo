//! The view of the editor through the docs group, with no root (COMP-1, COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::docs::editing;
use crate::core::docs::editing::editor::{self, DocumentChange, Pass, read};
use crate::core::shared::paint::Styles;
use crate::core::shared::theme::THEMES;
use crate::core::times::now;
use crate::text::decor::Decor;
use crate::text::markdown;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::path::Path;
use zendo_test_support::testing::screen::{TestTerminal, test_terminal};

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editing(editing::Msg::Editor(msg)), now());
}

/// The group with a document of read mode of the key 1 at `/r/a.md` with the lines `lines`.
fn read_on(lines: &[&str]) -> Docs {
    let mut d = Docs::default();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.md".into(),
        src: lines
            .iter()
            .map(|l| (l.to_string(), markdown::Mark::None))
            .collect(),
        body: None,
        width: 20,
        head: vec![],
        limit: None,
        live: None,
    };
    edit(&mut d, editor::Msg::Document(Box::new(change)));
    d
}

// COMP-1, COMP-5, DOC-10, VIEW-1: the group draws read mode of its editor with the facts that the
// root lends: the rows of the key, and the block cursor where the keys go; rows of another key are
// no rows.
#[test]
fn the_group_draws_read_mode_of_its_editor() {
    let mut d = read_on(&["one two", "", "three"]);
    d.update(
        Msg::Editing(editing::Msg::Reader(read::Msg::Place { row: 2, col: 3 })),
        now(),
    );
    let mut term = test_terminal(20, 4);
    let col = Rect::new(0, 0, 20, 4);
    let draw = |term: &mut TestTerminal, d: &Docs, key: u64| {
        let buf = term
            .draw(|f| {
                let t = &THEMES[0];
                let style = Styles {
                    theme: t,
                    ink: t,
                    decor: Decor::none(),
                };
                let areas = (Rect::default(), col, false);
                d.draw(f, Pass::Front, areas, (key, &[]), style, (true, &[], &[]));
            })
            .unwrap()
            .buffer
            .clone();
        (buf, term.get_cursor_position().unwrap())
    };
    let (buf, cursor) = draw(&mut term, &d, 1);
    let row = |buf: &Buffer, y: u16| -> String { (0..20).map(|x| buf[(x, y)].symbol()).collect() };
    assert_eq!(row(&buf, 2).trim_end(), "three");
    assert_eq!((cursor.x, cursor.y), (3, 2), "the block cursor");
    let (buf, _) = draw(&mut term, &d, 2);
    assert!(row(&buf, 0).trim().is_empty(), "no rows of another key");
}

// COMP-2, COMP-4, DOC-10, DOC-1, BUDGET-1: the group relays the words of the rows of a key, the held
// lines and their version, the tags of the held text and the hash of its lines.
#[test]
fn the_group_gives_the_words_and_the_held_text() {
    let d = read_on(&["one two", "", "three four five"]);
    assert_eq!(d.read_words(1, 0, 0), (5, None));
    assert_eq!(
        d.read_words(1, 2, 3),
        (5, Some(4)),
        "the fourth word under two head rows"
    );
    assert_eq!(d.read_words(2, 0, 3), (0, None), "another key");
    let mut held = Docs::default();
    let hold = editor::Msg::Hold {
        path: "/r/a.md".into(),
        text: "# A\n\n#tea text".into(),
    };
    edit(&mut held, hold);
    let (lines, version) = held
        .held_lines(Path::new("/r/a.md"))
        .expect("the held text");
    assert_eq!(lines, ["# A", "", "#tea text"]);
    assert_eq!(held.held_lines(Path::new("/r/b.md")), None);
    assert_eq!(
        held.held_tags(Path::new("/r/a.md"), version),
        None,
        "no rows of the held text"
    );
    assert!(
        held.held_hash().is_some(),
        "the hash of the lines that it holds"
    );
}

// COMP-1, COMP-5, DOC-7, DOC-10, NOTE-52: the group draws write mode of its editor with the facts
// that the root lends, and relays its rows and its words; the title line is a row of the text.
#[test]
fn the_group_draws_write_mode_and_tells_its_rows() {
    let mut d = Docs::default();
    let start = editor::Msg::StartOn {
        text: "# Title\n\none **two**".into(),
        path: "/r/w.md".into(),
    };
    edit(&mut d, start);
    edit(&mut d, editor::Msg::Cursor { row: 2, col: 0 });
    let change = DocumentChange {
        key: 7,
        path: "/r/w.md".into(),
        src: Vec::new(),
        body: None,
        width: 20,
        head: vec![],
        limit: None,
        live: Some((2, true)),
    };
    edit(&mut d, editor::Msg::Written(Box::new(change)));
    let key = (7, (2, true));
    let rows = d.written_rows_in(Pass::Front, key, 1, 4);
    assert_eq!(rows.line_row(2), Some(rows.total - 1), "the last row");
    assert_eq!(
        d.written_words_in(Pass::Front, key, (1, 0)).0,
        3,
        "the words of the text, the title too"
    );
    let mut term = test_terminal(20, 4);
    let head = [ratatui::text::Line::raw("w.md")];
    let buf = term
        .draw(|f| {
            let area = Rect::new(0, 0, 20, 4);
            let t = &THEMES[0];
            let areas = (area, Rect::default(), area, false);
            let marks = (true, &[][..], &[][..]);
            d.draw_write(
                f,
                Pass::Front,
                areas,
                (key, &head),
                Styles {
                    theme: t,
                    ink: t,
                    decor: Decor::none(),
                },
                marks,
            );
        })
        .unwrap()
        .buffer
        .clone();
    let row = |y: u16| -> String { (0..20).map(|x| buf[(x, y)].symbol()).collect() };
    assert_eq!(row(0).trim_end(), "w.md", "the head");
    assert_eq!(row(1).trim_end(), "Title", "the title line in the text");
    let last = u16::try_from(rows.line_row(2).expect("the row of the text")).unwrap();
    assert_eq!(
        row(last).trim_end(),
        "one **two**",
        "the row of the cursor as its source"
    );
}
