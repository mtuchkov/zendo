//! The marks of read mode far down in a long note, where the window of the view does not start at
//! the first row (DOC-10): the line numbers of a code file, the confusing rows of a review, the
//! selection in a table and a plain selection over many rows land on the rows of their lines.

use crate::common;
use common::{app, key, repo, until};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use std::fs;
use std::path::PathBuf;
use zendo::core::agent;
use zendo::core::agent::{jobs, reviews};
use zendo::core::app::query;
use zendo::core::app::{Focus, Msg};
use zendo::core::docs::editor;
use zendo::core::docs::editor::read;
use zendo::runtime::platform::Driver;

const NOTE: &str = "docs/notes/2026-11-20-a.md";

/// One frame of `w` by `h`: the text of each row, and the cells with their colors.
fn frame(a: &mut Driver, w: u16, h: u16) -> (Vec<String>, Buffer) {
    let mut term = ratatui::Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let rows = (0..h)
        .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect())
        .collect();
    (rows, buf)
}

/// The note `body` open in read mode on a screen of 100 by 40.
fn open(name: &str, files: &[(&str, &str)], path: &str) -> (PathBuf, Driver) {
    let root = repo(name, files);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.open_file(root.join(path));
    a.tick();
    a.focus_on(Focus::Note);
    (root, a)
}

/// The column of `text` in the row `row` of the screen.
fn x_of(row: &str, text: &str) -> u16 {
    row[..row.find(text).expect("the text on the row")]
        .chars()
        .count() as u16
}

/// Put the read cursor on the row of the model that holds `text`, at its first char.
fn place_on(a: &mut Driver, text: &str) {
    let shown = common::shown(a, editor::Pass::Front);
    let row = shown
        .text
        .iter()
        .position(|r| r.contains(text))
        .expect("the row of the text");
    let col = shown.text[row]
        .find(text)
        .map_or(0, |b| shown.text[row][..b].chars().count());
    a.reader(read::Msg::Place { row, col });
}

// FILES-22, DOC-10 (D19-1): a code file scrolled far down numbers each line on its first row with
// its own number, not from 1 again.
#[tokio::test]
async fn the_line_numbers_of_a_code_file_far_down() {
    let code: String = (0..600).map(|i| format!("fn f{i}() {{}}\n")).collect();
    let (root, mut a) = open("marks-gutter", &[("src/x.rs", &code)], "src/x.rs");
    until(&mut a, "the blocks of the document", |a| {
        query::docs(a)
            .writer()
            .document()
            .is_some_and(|d| d.kept().block_count() > 1)
    })
    .await;
    for _ in 0..10 {
        key(&mut a, KeyCode::PageDown);
    }
    let (rows, _) = frame(&mut a, 100, 40);
    let numbered: Vec<(usize, usize)> = rows
        .iter()
        .filter_map(|row| {
            let at = row.find("fn f")?;
            let n: usize = row[at + 4..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse()
                .ok()?;
            let shown: usize = row[..at].split_whitespace().last()?.parse().ok()?;
            Some((n, shown))
        })
        .collect();
    assert!(
        numbered.len() > 20 && numbered[0].0 > 200,
        "the rows far down: {rows:#?}"
    );
    assert!(
        numbered.iter().all(|(n, shown)| *shown == n + 1),
        "each line has its number: {numbered:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// WORK-13, DOC-10 (D19-1): a confusing line far down in a long note is marked on its own row, and
// the rows of the lines around it are not.
#[tokio::test]
async fn a_confusing_line_far_down_is_marked_on_its_row() {
    let paragraphs: String = (0..300).map(|i| format!("paragraph {i}\n\n")).collect();
    let (root, mut a) = open(
        "marks-confusing",
        &[(NOTE, &format!("# A\n\n{paragraphs}"))],
        NOTE,
    );
    // The line 405 (from 1) is `paragraph 201`.
    let buf = "SUMMARY: one line.\nLINE 405: unclear.\n".to_string();
    let done = reviews::Msg::Done {
        rel: NOTE.to_string(),
        buf,
        failed: None,
    };
    a.agent_msg(agent::Msg::Jobs(jobs::Msg::Reviews(done)));

    place_on(&mut a, "paragraph 210");
    let (rows, buf) = frame(&mut a, 100, 40);
    let y = rows
        .iter()
        .position(|r| r.contains("paragraph 201"))
        .expect("the marked line shows") as u16;
    let other = rows
        .iter()
        .position(|r| r.contains("paragraph 199"))
        .expect("a line before it shows") as u16;
    let (x, xo) = (
        x_of(&rows[y as usize], "paragraph 201"),
        x_of(&rows[other as usize], "paragraph 199"),
    );
    assert_ne!(
        buf[(x, y)].bg,
        buf[(xo, other)].bg,
        "the confusing line is marked, the line before it is not"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A note of 120 paragraphs, then a table of 150 rows with box borders.
fn long_table() -> String {
    let paragraphs: String = (0..120).map(|i| format!("paragraph {i}\n\n")).collect();
    let rows: String = (0..150)
        .map(|i| format!("| row {i} | value {i} |\n"))
        .collect();
    format!("# A\n\n{paragraphs}| Field | Value |\n|---|---|\n{rows}\nAfter.\n")
}

// PANES-34, PANES-35, DOC-10 (D19-1): a selection that starts in a cell of a table far down in a
// note, 40 rows below the top border, keeps to the column on each row: the cell is painted and
// the border is not.
#[tokio::test]
async fn a_selection_in_a_table_far_down_keeps_to_its_column() {
    let (root, mut a) = open("marks-table", &[(NOTE, &long_table())], NOTE);
    place_on(&mut a, "row 40 ");
    key(&mut a, KeyCode::Char('v'));
    for _ in 0..3 {
        key(&mut a, KeyCode::Char('j'));
    }
    let (rows, buf) = frame(&mut a, 100, 40);
    let y = rows
        .iter()
        .position(|r| r.contains("row 41 "))
        .expect("the row of row 41 shows") as u16;
    let x = x_of(&rows[y as usize], "row 41 ");
    let border = x_of(&rows[y as usize], "│");
    let plain = rows
        .iter()
        .position(|r| r.contains("row 38 "))
        .expect("a row out of the selection") as u16;
    let unselected = buf[(x_of(&rows[plain as usize], "row 38 "), plain)].bg;
    assert_ne!(
        buf[(x, y)].bg,
        unselected,
        "the cell of the column is painted: {rows:#?}"
    );
    assert_ne!(
        buf[(border, y)].bg,
        buf[(x, y)].bg,
        "the border of the table is not painted"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-10 (D19-1): a plain selection over many rows far down in a note paints each middle row
// over its whole text.
#[tokio::test]
async fn a_plain_selection_far_down_paints_its_middle_rows() {
    let paragraphs: String = (0..300)
        .map(|i| format!("paragraph {i} with words\n\n"))
        .collect();
    let (root, mut a) = open(
        "marks-plain",
        &[(NOTE, &format!("# A\n\n{paragraphs}"))],
        NOTE,
    );
    place_on(&mut a, "paragraph 200 ");
    key(&mut a, KeyCode::Char('v'));
    for _ in 0..8 {
        key(&mut a, KeyCode::Char('j'));
    }
    let (rows, buf) = frame(&mut a, 100, 40);
    let y = rows
        .iter()
        .position(|r| r.contains("paragraph 202 "))
        .expect("a middle row shows") as u16;
    let end = x_of(&rows[y as usize], "words");
    let out = rows
        .iter()
        .position(|r| r.contains("paragraph 198 "))
        .expect("a row before the selection") as u16;
    let unselected = buf[(x_of(&rows[out as usize], "words"), out)].bg;
    assert_ne!(
        buf[(end, y)].bg,
        unselected,
        "the end of a middle row is painted: {rows:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}
