//! A page move, `G` and a move far down count the rows of the whole render: the model renders the
//! rows that the move reaches before the move (DOC-25), so no row is skipped and the cursor lands
//! on the line of the whole render.

use crate::common;
use common::{app, draw, key, open_step, read_view_is, repo, typ};
use std::ops::Range;
use std::path::PathBuf;
use std::{fs, iter};
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, Msg, info};
use zendo::core::docs::editor::{DocumentChange, Msg as EditorMsg, read};
use zendo::core::shared::read_place;
use zendo::core::ui;
use zendo::keys::KeyCode;
use zendo::runtime::platform::Driver;
use zendo::text::markdown;

const NOTE: &str = "docs/notes/2026-11-20-a.md";

/// A note of 300 paragraphs, each with its number on its first and its last row, opened on a
/// screen of 120 by 30, in write mode when `write`: the model renders the screen and the margin,
/// and the rows past them are not rendered, one row for each source line.
fn opened(name: &str, write: bool) -> (PathBuf, Driver) {
    let paragraphs: String = (0..300)
        .map(|i| {
            format!(
                "paragraph {i} {}end {i}\n\n",
                "with words that wrap over the rows of the column ".repeat(4)
            )
        })
        .collect();
    let root = repo(name, &[(NOTE, &format!("# A\n\n{paragraphs}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    if write {
        key(&mut a, KeyCode::Char('i'));
    }
    draw(&mut a, 120, 30);
    assert!(
        query::docs(&a)
            .writer()
            .document()
            .and_then(|d| d.kept().stale())
            .is_some(),
        "the rows past the margin are not current"
    );
    (root, a)
}

/// Page down to the end, or page up to the top: each paragraph shows on the way, by its first or
/// its last row, and the scroll moves by at most a screen.
fn every_line_shows(a: &mut Driver, when: &str) {
    every_line_shows_by(a, when, KeyCode::PageDown);
}

fn every_line_shows_by(a: &mut Driver, when: &str, page: KeyCode) {
    let mut seen = vec![false; 300];
    let mut scroll = query::docs(a).writer().reader().scroll();
    for _ in 0..80 {
        let screen = draw(a, 120, 30);
        for row in &screen {
            // The first row of a paragraph names it, and its last row too.
            let words: Vec<&str> = row.split_whitespace().collect();
            for pair in words
                .windows(2)
                .filter(|w| w[0] == "paragraph" || w[0] == "end")
            {
                if let Ok(n) = pair[1].parse::<usize>() {
                    seen[n] = true;
                }
            }
        }
        key(a, page);
        draw(a, 120, 30);
        let (now, screen) = (
            query::docs(a).writer().reader().scroll(),
            usize::from(ui::layout(a, read_place::Pass::Front).main().height),
        );
        assert!(
            now.abs_diff(scroll) <= screen,
            "{when}: the scroll moves by a screen of {screen} rows at most: {scroll} → {now}"
        );
        scroll = now;
    }
    let missing: Vec<usize> = (0..300).filter(|n| !seen[*n]).collect();
    assert!(
        missing.is_empty(),
        "{when}: the paragraphs that never showed: {missing:?}"
    );
}

// DOC-25 (D19-2a): page down in read mode through a note whose rows past the margin are not
// rendered shows every paragraph.
#[tokio::test]
async fn page_down_in_read_mode_shows_every_line() {
    let (root, mut a) = opened("pages-read", false);
    every_line_shows(&mut a, "read mode");
    let _ = fs::remove_dir_all(&root);
}

// DOC-25 (D19-2a): page down in write mode through a note whose rows past the margin are not
// rendered shows every paragraph.
#[tokio::test]
async fn page_down_in_write_mode_shows_every_line() {
    let (root, mut a) = opened("pages-write", true);
    every_line_shows(&mut a, "write mode");
    let _ = fs::remove_dir_all(&root);
}

// DOC-25 (D16-8): page up from the end after `G` in read mode, whose blocks between the screens
// are skimmed and not rendered, shows every paragraph.
#[tokio::test]
async fn page_up_from_the_end_shows_every_line() {
    let (root, mut a) = opened("pages-up", false);
    key(&mut a, KeyCode::Char('G'));
    draw(&mut a, 120, 30);
    every_line_shows_by(&mut a, "page up", KeyCode::PageUp);
    let _ = fs::remove_dir_all(&root);
}

/// Page downs from the top to the end render every block of the note of `a`: unlike a jump, which
/// skims the blocks between, they leave no gap (DOC-25, D16-8).
fn render_all(a: &mut Driver, (width, height): (u16, u16)) {
    for _ in 0..600 {
        if query::docs(a)
            .writer()
            .document()
            .is_some_and(|d| d.kept().stale().is_none())
        {
            return;
        }
        key(a, KeyCode::PageDown);
        draw(a, width, height);
    }
}

/// The line of the cursor after eight page downs and eight page ups in write mode, from the line
/// `row`, in the note `body`: with a fence typed at the top of it when `fence`, else with every
/// block rendered first.
fn round_trip(name: &str, body: &str, fence: bool, row: usize) -> (usize, Vec<usize>) {
    let root = repo(name, &[(NOTE, body)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    if fence {
        a.editor(EditorMsg::Cursor { row: 3, col: 0 });
        typ(&mut a, "```");
    } else {
        // The whole render: page downs to the end render every block.
        render_all(&mut a, (120, 30));
        assert_eq!(
            query::docs(&a)
                .writer()
                .document()
                .and_then(|d| d.kept().stale()),
            None,
            "every block is current"
        );
    }
    a.editor(EditorMsg::Cursor { row, col: 0 });
    draw(&mut a, 120, 30);
    let mut lines = Vec::new();
    for code in [KeyCode::PageDown; 8]
        .into_iter()
        .chain([KeyCode::PageUp; 8])
    {
        key(&mut a, code);
        draw(&mut a, 120, 30);
        lines.push(query::docs(&a).writer().editor().row);
    }
    let _ = fs::remove_dir_all(&root);
    (query::docs(&a).writer().editor().row, lines)
}

// DOC-25 (D19-2a): after a fence typed at the top, eight page downs and eight page ups land on
// the lines of the whole render: the ones of the same note with the fence in it from the start.
#[tokio::test]
async fn a_page_round_trip_after_a_fence_lands_on_the_lines_of_the_whole() {
    let paragraphs: String = (0..300).map(|i| format!("paragraph {i} has a [link](http://example.com/a/long/path/that/shows/in/code/{i}) and **bold** words\n\n")).collect();
    let body = format!("# A\n\n{paragraphs}");
    let typed = round_trip("pages-fence-typed", &body, true, 116);
    let fenced = body.replacen("words\n\nparagraph 1 ", "words\n```\nparagraph 1 ", 1);
    let whole = round_trip("pages-fence-whole", &fenced, false, 116);
    assert_eq!(typed, whole, "the lines of each page move, and the last");
}

/// The places of the read cursor after `down` moves down and then each of 40 page downs, in a note
/// with code fences on a screen of 100 by 40, and whether one of them is on the label row of a
/// fence; with every block rendered first when `whole`.
fn read_pages(name: &str, whole: bool, down: usize) -> (Vec<(usize, usize)>, bool) {
    let sections: String = (0..120).map(|k| format!("## Section {k}\n\nA paragraph {k} of prose with words that wrap over the rows of the column of the note.\n\n```rust\nfn main() {{ println!(\"{k}\"); }}\n```\n\n")).collect();
    let root = repo(name, &[(NOTE, &format!("# A\n\n{sections}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    if whole {
        render_all(&mut a, (100, 40));
        assert_eq!(
            query::docs(&a)
                .writer()
                .document()
                .and_then(|d| d.kept().stale()),
            None,
            "every block is current"
        );
        a.reader(read::Msg::ToTop);
    }
    draw(&mut a, 100, 40);
    (0..down).for_each(|_| key(&mut a, KeyCode::Char('j')));
    let (mut places, mut label) = (Vec::new(), false);
    for _ in 0..40 {
        key(&mut a, KeyCode::PageDown);
        draw(&mut a, 100, 40);
        let cursor = query::docs(&a).writer().reader().cursor();
        label |= common::shown(&a, read_place::Pass::Front).text[cursor.0].trim() == "rust";
        places.push(cursor);
    }
    let _ = fs::remove_dir_all(&root);
    (places, label)
}

// DOC-4, DOC-25 (D19-4): page downs in read mode through a note with code fences land on the rows
// and the chars of the whole render: a render of the rows that a page reaches leaves the rows
// above the cursor as they were, so the cursor keeps its row, also on the label row of a fence.
#[tokio::test]
async fn page_downs_through_fences_land_on_the_places_of_the_whole() {
    let mut label = false;
    for down in [0, 3, 5, 7] {
        let lazy = read_pages(&format!("pages-fences-lazy-{down}"), false, down);
        assert_eq!(
            lazy,
            read_pages(&format!("pages-fences-whole-{down}"), true, down),
            "after {down} moves down"
        );
        label |= lazy.1;
    }
    assert!(label, "a page lands on the label row of a fence");
}

// DOC-4, DOC-25 (D19-4): a render of rows below the read cursor leaves the rows above it as they
// were: the cursor keeps its row and its char on each row of the first screen, also where the map
// from a row to the text and back moves it (a blank row over a table, a border, a fence label).
#[tokio::test]
async fn a_render_below_keeps_the_place_of_the_cursor() {
    let sections: String = (0..60).map(|k| format!("## Section {k}\n\nA paragraph {k} of prose with words that wrap over the rows of the column, and [a link](http://x.y) and **bold**.\n```rust\nfn main() {{ println!(\"{k}\"); }}\n```\n- an item {k}\n  - [ ] a task\n> a quote\n\n| a | b |\n|---|---|\n| {k} | x |\n\n")).collect();
    let root = repo(
        "pages-place",
        &[(NOTE, &format!("---\ntags: x\n---\n# A\n\n{sections}"))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    draw(&mut a, 100, 40);
    let stale = query::docs(&a)
        .writer()
        .document()
        .and_then(|d| d.kept().stale())
        .expect("rows past the margin are not current");
    let places = (0..30).flat_map(|row| [0, 4, 8].map(|col| (row, col)));
    for (k, (row, col)) in places.enumerate() {
        a.reader(read::Msg::Place { row, col });
        draw(&mut a, 100, 40);
        let before = query::docs(&a).writer().reader().cursor();
        // A render of rows below the screen with the same key, as a page down makes it.
        let note = info::note_facts(&a).expect("the note");
        let area = ui::layout(&a, read_place::Pass::Front)
            .note_area()
            .expect("the note pane");
        let width = usize::from(ui::read_area(&a, area).1.width);
        let (key, head) = ui::read_key(&a, &note, width);
        let src = markdown::plain(&ui::doc_lines(&a, &note).join("\n"));
        let rows = stale + 3 * k..stale + 3 * (k + 1);
        a.editor(EditorMsg::Document(Box::new(DocumentChange {
            key,
            path: note.path.to_path_buf(),
            src,
            body: None,
            width,
            head,
            limit: Some(rows),
            live: None,
        })));
        draw(&mut a, 100, 40);
        assert_eq!(
            query::docs(&a).writer().reader().cursor(),
            before,
            "the cursor keeps its place"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// The rows of read mode of `a` under the same key made current from the rows `rows`, as a page
/// down makes them.
fn render_rows(a: &mut Driver, rows: Range<usize>) {
    let note = info::note_facts(a).expect("the note");
    let area = ui::layout(a, read_place::Pass::Front)
        .note_area()
        .expect("the note pane");
    let width = usize::from(ui::read_area(a, area).1.width);
    let (key, head) = ui::read_key(a, &note, width);
    let src = markdown::plain(&ui::doc_lines(a, &note).join("\n"));
    a.editor(EditorMsg::Document(Box::new(DocumentChange {
        key,
        path: note.path.to_path_buf(),
        src,
        body: None,
        width,
        head,
        limit: Some(rows),
        live: None,
    })));
}

// DOC-25, VIEW-6: a render of a window under the same key that finds its blocks in the spare store,
// with no render and with the same first row that is not current, draws its new rows: the cache of
// the view keys the window by the renders of the window.
#[tokio::test]
async fn a_window_rendered_from_the_spare_store_draws_its_new_rows() {
    let paragraph = "the same paragraph with words that wrap over the rows of a narrow column and a wide one too\n\n";
    let root = repo(
        "pages-spare",
        &[(NOTE, &format!("# A\n\n{}", paragraph.repeat(600)))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 60,
        height: 40,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    render_all(&mut a, (60, 40));
    a.reader(read::Msg::ToTop);
    draw(&mut a, 60, 40);
    // Wide: the blocks of the top window and of a large window in the middle wrap wide, and their
    // narrow blocks go to the spare store.
    a.send(Msg::Resize {
        width: 120,
        height: 40,
    });
    draw(&mut a, 120, 40);
    a.reader(read::Msg::Place { row: 600, col: 0 });
    draw(&mut a, 120, 40);
    let scroll = query::docs(&a).writer().reader().scroll();
    render_rows(&mut a, scroll.saturating_sub(40)..scroll + 160);
    // Narrow again: the window wraps narrow from the store; the rows after it stay wide.
    a.send(Msg::Resize {
        width: 60,
        height: 40,
    });
    draw(&mut a, 60, 40);
    let scroll = query::docs(&a).writer().reader().scroll();
    let model = query::docs(&a).writer().document().expect("the model");
    let (renders, stale) = (model.renders(), model.kept().stale());
    assert!(
        !model.kept().current_in(scroll + 50..scroll + 80),
        "rows of the window below the screen are wide"
    );
    render_rows(&mut a, scroll.saturating_sub(40)..scroll + 120);
    draw(&mut a, 60, 40);
    let model = query::docs(&a).writer().document().expect("the model");
    assert_eq!(
        (
            model.renders(),
            model.kept().stale(),
            query::docs(&a).writer().reader().scroll()
        ),
        (renders, stale, scroll),
        "no render, the same first row that is not current, the same scroll"
    );
    assert!(
        model.kept().current_in(scroll + 50..scroll + 80),
        "the rows of the window are narrow now"
    );
    let rows = common::shown(&a, read_place::Pass::Front).text.to_vec();
    read_view_is(&mut a, &rows, "the window has the new rows");
    let _ = fs::remove_dir_all(&root);
}

/// The rows of the text on the screen of `a` at 120 by 30, write mode or read mode, and the row of
/// the cursor on the screen.
fn text_on_screen(a: &mut Driver) -> (Vec<String>, usize) {
    draw(a, 120, 30);
    let scroll = query::docs(a).writer().reader().scroll();
    let lay = ui::layout(a, read_place::Pass::Front);
    if query::docs(a).writer().mode() == Mode::Write {
        let plan = ui::write_plan(
            a,
            read_place::Pass::Front,
            lay.editor_area().expect("write mode shows"),
        );
        let rows = common::drawn_rows(a, (120, 30), common::write_columns(a));
        return (rows, plan.vrow - scroll);
    }
    let height = usize::from(
        ui::read_area(a, lay.note_area().expect("the note pane"))
            .1
            .height,
    );
    let text = common::shown(a, read_place::Pass::Front).text.to_vec();
    (
        text[scroll..(scroll + height).min(text.len())].to_vec(),
        query::docs(a).writer().reader().row() - scroll,
    )
}

/// How far the text moved down from `before` to `after`, negative when it moved up: the smallest
/// shift under which the rows that both screens show are the same. The rows `at` of each screen do
/// not count: in write mode they are the rows of the cursor, which show the source of their own
/// words, as `write_screen_is_whole` skips it; read mode gives rows past the end (`usize::MAX`).
fn moved(before: &[String], after: &[String], at: (usize, usize)) -> Option<isize> {
    let same = |s: isize| {
        let (b, a, skip) = if s >= 0 {
            let s = (s as usize).min(after.len());
            (before, &after[s..], (at.0, at.1.checked_sub(s)))
        } else {
            let s = s.unsigned_abs().min(before.len());
            (&before[s..], after, (at.0.wrapping_sub(s), Some(at.1)))
        };
        a.iter()
            .zip(b)
            .enumerate()
            .filter(|(k, _)| Some(*k) != skip.1 && *k != skip.0)
            .all(|(_, (x, y))| x == y)
    };
    (0..before.len() as isize)
        .flat_map(|s| [s, -s])
        .find(|&s| same(s))
}

/// `n` keys up from the screen of `a`: each moves the text down by one row at most, and never up,
/// and the cursor goes one row up in the text.
fn up_is_continuous(a: &mut Driver, n: usize, when: &str) {
    let (mut before, mut y) = text_on_screen(a);
    for k in 0..n {
        key(a, KeyCode::Up);
        let (after, now) = text_on_screen(a);
        // Only write mode draws the row of the cursor as its source: read mode compares every row.
        let writes = query::docs(a).writer().mode() == Mode::Write;
        let skip = if writes {
            (y, now)
        } else {
            (usize::MAX, usize::MAX)
        };
        let by = moved(&before, &after, skip);
        assert!(
            matches!(by, Some(0 | 1)),
            "{when}: the key {k} moves the text by {by:?} rows: {before:#?} → {after:#?}"
        );
        let by = by.unwrap_or(0) as usize;
        if y > 0 && now + 1 < after.len() {
            assert_eq!(
                now + 1,
                y + by,
                "{when}: the key {k} moves the cursor one row up in the text: {after:#?}"
            );
        }
        (before, y) = (after, now);
    }
}

/// A note of 300 paragraphs of words that are each once in it, wrapped over some rows, with a table
/// of wrapped cells after each third when `tables`, and a last line of one row, on a screen of 120
/// by 30 after `G` in read mode. Write mode shows the source of the line of the cursor, which in a table is not its rows.
fn at_the_end(name: &str, tables: bool) -> (PathBuf, Driver) {
    let paragraph = |i: usize| {
        (0..40)
            .map(|k| format!("w{i}x{k}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let cell = |i: usize, c: char| {
        (0..30)
            .map(|k| format!("{c}{i}x{k}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let table = |i: usize| {
        if tables && i.is_multiple_of(3) {
            format!(
                "| a{i} | b{i} |\n|---|---|\n| c{i} | {} |\n| {} | f{i} |\n\n",
                cell(i, 'd'),
                cell(i, 'e')
            )
        } else {
            String::new()
        }
    };
    let body: String = (0..300)
        .map(|i| format!("{}\n\n{}", paragraph(i), table(i)))
        .collect();
    let root = repo(name, &[(NOTE, &format!("# A\n\n{body}the end\n"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('G'));
    draw(&mut a, 120, 30);
    (root, a)
}

// DOC-25 (D22-1): in write mode after a jump to the end, each key up moves the text by one row at
// most: the rows of the blocks above the screen that render keep the text where it was.
#[tokio::test]
async fn up_in_write_mode_after_a_jump_keeps_the_text() {
    let (root, mut a) = at_the_end("pages-up-write", false);
    key(&mut a, KeyCode::Char('i'));
    up_is_continuous(&mut a, 500, "write mode");
    let _ = fs::remove_dir_all(&root);
}

// DOC-4, DOC-25 (D22-2): in read mode after a jump to the end, each key up moves the text by one
// row at most and the cursor one row up, also on the rows of a table, while the blocks above the
// screen render.
#[tokio::test]
async fn up_in_read_mode_after_a_jump_keeps_the_text() {
    let (root, mut a) = at_the_end("pages-up-read", true);
    up_is_continuous(&mut a, 500, "read mode");
    let _ = fs::remove_dir_all(&root);
}

/// The line of the cursor and the text on the screen after each of eight page ups in write mode
/// from the end of the note of `at_the_end`, with every block rendered first when `whole`.
fn write_pages_up(name: &str, whole: bool) -> Vec<(usize, Vec<String>)> {
    let (root, mut a) = at_the_end(name, false);
    if whole {
        a.reader(read::Msg::ToTop);
        render_all(&mut a, (120, 30));
        key(&mut a, KeyCode::Char('G'));
    }
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 120, 30);
    if whole {
        assert_eq!(
            query::docs(&a)
                .writer()
                .document()
                .and_then(|d| d.kept().stale()),
            None,
            "every block is current"
        );
    }
    let first = (
        query::docs(&a).writer().editor().row,
        text_on_screen(&mut a).0,
    );
    let pages = iter::once(first).chain((0..8).map(|_| {
        key(&mut a, KeyCode::PageUp);
        (
            query::docs(&a).writer().editor().row,
            text_on_screen(&mut a).0,
        )
    }));
    let pages = pages.collect();
    let _ = fs::remove_dir_all(&root);
    pages
}

// DOC-25 (D22-1): page ups in write mode after a jump to the end show the screens and land on the
// lines of the whole render, while the blocks above the screen render.
#[tokio::test]
async fn page_ups_in_write_mode_after_a_jump_show_the_screens_of_the_whole() {
    let lazy = write_pages_up("pages-write-up-lazy", false);
    assert_eq!(lazy, write_pages_up("pages-write-up-whole", true));
}

/// A note like the project documents: sections with a heading, wrapped paragraphs, nested lists,
/// a quote, a code fence and a table whose cells wrap, about 2,800 lines, and a last line of one
/// row.
fn documents_note() -> String {
    let words = |k: usize, n: usize, c: char| {
        (0..n)
            .map(|i| format!("{c}{k}x{i}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    // The sections differ in their rows, so that the pages start at many places in them.
    let section = |k: usize| {
        let table = format!(
            "| ID | Requirement |\n|----|-------------|\n| R-{k} | {} |\n| S-{k} | {} |\n| T-{k} | short |\n",
            words(k, 10 + k * 7 % 31, 'r'),
            words(k, 5 + k * 5 % 17, 's')
        );
        let list = format!(
            "- {}\n  - {}\n- [ ] a task {k}\n",
            words(k, 8 + k * 3 % 23, 'l'),
            words(k, 8, 'n')
        );
        let fence = format!("```rust\nfn f{k}() {{ let x = {k}; }}\n```\n");
        format!(
            "## Section {k}\n\n{}\n\n{list}\n> {}\n\n{table}\n{fence}\n",
            words(k, 12 + k * 11 % 67, 'p'),
            words(k, 6 + k * 13 % 29, 'q')
        )
    };
    let body: String = (0..160).map(section).collect();
    format!("# A\n\n{body}the end\n")
}

/// Where the page ups start: after `G`, or after a step of the transcript at a source line.
#[derive(Clone, Copy)]
enum Start {
    End,
    Line(u32),
}

/// The line of the cursor, its row on the screen and the text on the screen at the start and after
/// each of `n` page ups in write mode or in read mode, in the note `documents_note`, with every block
/// rendered first when `whole`.
fn documents_pages_up(
    name: &str,
    start: Start,
    whole: bool,
    write: bool,
    n: usize,
) -> Vec<(usize, usize, Vec<String>)> {
    let root = repo(
        name,
        &[
            (NOTE, &documents_note()),
            ("docs/notes/2026-11-20-b.md", "# B\n\nother\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(if whole {
        NOTE
    } else {
        "docs/notes/2026-11-20-b.md"
    }));
    a.tick();
    a.focus_on(Focus::Note);
    draw(&mut a, 120, 30);
    if whole {
        render_all(&mut a, (120, 30));
        assert_eq!(
            query::docs(&a)
                .writer()
                .document()
                .and_then(|d| d.kept().stale()),
            None,
            "every block is current"
        );
        a.reader(read::Msg::ToTop);
        draw(&mut a, 120, 30);
    }
    match start {
        Start::End => {
            if !whole {
                a.open_file(root.join(NOTE));
                a.tick();
                draw(&mut a, 120, 30);
            }
            key(&mut a, KeyCode::Char('G'));
        }
        Start::Line(line) => {
            open_step(&mut a, NOTE, Some(line));
            a.tick();
        }
    }
    draw(&mut a, 120, 30);
    if write {
        key(&mut a, KeyCode::Char('i'));
        draw(&mut a, 120, 30);
    }
    let line = |a: &Driver| {
        if write {
            query::docs(a).writer().editor().row
        } else {
            query::docs(a).writer().reader().row()
        }
    };
    let mut pages = Vec::new();
    for k in 0..=n {
        if k > 0 {
            key(&mut a, KeyCode::PageUp);
        }
        let (rows, y) = text_on_screen(&mut a);
        pages.push((line(&a), y, rows));
    }
    let _ = fs::remove_dir_all(&root);
    pages
}

/// The pages of `documents_pages_up` from `start` are the ones of the whole render, page by page.
fn pages_are_whole(name: &str, start: Start, write: bool) {
    let lazy = documents_pages_up(&format!("{name}-lazy"), start, false, write, 40);
    let whole = documents_pages_up(&format!("{name}-whole"), start, true, write, 40);
    for (k, (l, w)) in lazy.iter().zip(&whole).enumerate() {
        assert_eq!(l, w, "{name}: the page {k} is the page of the whole render");
    }
}

// DOC-25 (D22-1): page ups in write mode through a note with tables, lists and fences, after `G`
// and after a step at a line far down, show the screens and land on the lines of the whole render.
#[tokio::test]
async fn page_ups_in_write_mode_through_tables_show_the_screens_of_the_whole() {
    pages_are_whole("pages-docs-write-end", Start::End, true);
    pages_are_whole("pages-docs-write-step", Start::Line(2000), true);
}

/// The screen of `a` and the place of its cursor: the text on the screen, the row of the cursor on
/// it, its char, and in write mode the line and the char of the editor.
type Landed = (Vec<String>, usize, usize, Option<(usize, usize)>);

fn landed(a: &mut Driver) -> Landed {
    let (rows, y) = text_on_screen(a);
    let e = query::docs(a).writer().editor();
    let write = (query::docs(a).writer().mode() == Mode::Write).then_some((e.row, e.col));
    (rows, y, query::docs(a).writer().reader().cursor().1, write)
}

/// The places of `G` in the note `documents_note` with the last lines `tail`, in read mode and
/// after `i` in write mode: right after the open, or after page downs to the end when `paged`.
fn bottom(name: &str, tail: &str, paged: bool) -> Vec<Landed> {
    let root = repo(name, &[(NOTE, &format!("{}{tail}", documents_note()))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    draw(&mut a, 120, 30);
    if paged {
        let mut before = usize::MAX;
        while query::docs(&a).writer().reader().row() != before {
            before = query::docs(&a).writer().reader().row();
            key(&mut a, KeyCode::PageDown);
            draw(&mut a, 120, 30);
        }
    }
    key(&mut a, KeyCode::Char('G'));
    let read = landed(&mut a);
    key(&mut a, KeyCode::Char('i'));
    let write = landed(&mut a);
    let _ = fs::remove_dir_all(&root);
    vec![read, write]
}

// DOC-4, DOC-25 (C5): `G` right after an open lands on the line and the row of `G` after page downs
// to the end, in read mode and after `i` in write mode, also when the last line wraps, closes a
// fence or holds only tags, which show no row.
#[tokio::test]
async fn g_after_an_open_lands_where_g_after_page_downs_lands() {
    let wrapped = format!(
        "\nthe last line {}wraps\n",
        "with words that wrap over the rows of the column ".repeat(6)
    );
    for (name, tail) in [
        ("wrap", wrapped.as_str()),
        ("fence", "```\ncode at the end\n```\n"),
        ("tags", "last words\n\n#one #two\n"),
    ] {
        let open = bottom(&format!("pages-g-{name}-open"), tail, false);
        let paged = bottom(&format!("pages-g-{name}-paged"), tail, true);
        for (k, (o, p)) in open.iter().zip(&paged).enumerate() {
            assert_eq!(
                o,
                p,
                "{name}: `G` after the open and after page downs, {}",
                ["read mode", "write mode"][k]
            );
        }
    }
}

/// The places of `g` in the note `documents_note`, in read mode and after `i` in write mode, after
/// a step to the line `line` far down: right after the step, or after page ups to the top when
/// `paged`; and the geometries that the key `g` made.
fn top(name: &str, line: u32, paged: bool) -> (Vec<Landed>, usize) {
    let root = repo(
        name,
        &[
            (NOTE, &documents_note()),
            ("docs/notes/2026-11-20-b.md", "# B\n\nother\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join("docs/notes/2026-11-20-b.md"));
    a.tick();
    open_step(&mut a, NOTE, Some(line));
    a.tick();
    a.focus_on(Focus::Note);
    draw(&mut a, 120, 30);
    if paged {
        let mut before = usize::MAX;
        while query::docs(&a).writer().reader().row() != before {
            before = query::docs(&a).writer().reader().row();
            key(&mut a, KeyCode::PageUp);
            draw(&mut a, 120, 30);
        }
    }
    let made = query::docs(&a).writer().geometries();
    key(&mut a, KeyCode::Char('g'));
    key(&mut a, KeyCode::Char('g'));
    let made = query::docs(&a).writer().geometries() - made;
    let read = landed(&mut a);
    key(&mut a, KeyCode::Char('i'));
    let write = landed(&mut a);
    let _ = fs::remove_dir_all(&root);
    (vec![read, write], made)
}

// DOC-4, DOC-25, BUDGET-1 (C5, D27-5): `g g` (HIST-5) right after a step to a line far down makes at most one
// geometry, and lands on the line and the row of `g` after page ups to the top, in read mode and
// after `i` in write mode (A6R-10: the count of geometries is a bound, not an exact number).
#[tokio::test]
async fn g_after_a_step_far_down_lands_where_g_after_page_ups_lands() {
    let (step, made) = top("pages-g-top-step", 2000, false);
    let (paged, _) = top("pages-g-top-paged", 2000, true);
    assert!(
        made <= 1,
        "`g` renders the first screen in one window at most: {made}"
    );
    assert!(step[0].0.len() > 10, "the screen shows: {:?}", step[0].0);
    for (k, (s, p)) in step.iter().zip(&paged).enumerate() {
        assert_eq!(
            s,
            p,
            "`g` after the step and after page ups, {}",
            ["read mode", "write mode"][k]
        );
    }
}
