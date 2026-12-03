//! A page move, `G` and a move far down count the rows of the whole render: the model renders the
//! rows that the move reaches before the move (DOC-25), so no row is skipped and the cursor lands
//! on the line of the whole render.

mod common;
use common::*;
use ratatui::crossterm::event::KeyCode;
use zendo::core::app::{Focus, Msg};
use zendo::core::editor::Msg as EditorMsg;

const NOTE: &str = "docs/notes/2026-11-20-a.md";

/// A note of 300 paragraphs, each with its number on its first and its last row, opened on a
/// screen of 120 by 30, in write mode when `write`: the model renders the screen and the margin,
/// and the rows past them are not rendered, one row for each source line.
fn opened(name: &str, write: bool) -> (std::path::PathBuf, zendo::runtime::Driver) {
    let paragraphs: String = (0..300).map(|i| format!("paragraph {i} {}end {i}\n\n", "with words that wrap over the rows of the column ".repeat(4))).collect();
    let root = repo(name, &[(NOTE, &format!("# A\n\n{paragraphs}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 120, height: 30 });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    if write {
        key(&mut a, KeyCode::Char('i'));
    }
    draw(&mut a, 120, 30);
    assert!(a.docs.writer.document().and_then(|d| d.kept().stale()).is_some(), "the rows past the margin are not current");
    (root, a)
}

/// Page down to the end: each paragraph shows on the way, by its first or its last row, and the
/// scroll moves by at most a screen.
fn every_line_shows(a: &mut zendo::runtime::Driver, when: &str) {
    let mut seen = vec![false; 300];
    let mut scroll = a.docs.writer.view().scroll();
    for _ in 0..80 {
        let screen = draw(a, 120, 30);
        for row in &screen {
            // The first row of a paragraph names it, and its last row too.
            let words: Vec<&str> = row.split_whitespace().collect();
            for pair in words.windows(2).filter(|w| w[0] == "paragraph" || w[0] == "end") {
                if let Ok(n) = pair[1].parse::<usize>() {
                    seen[n] = true;
                }
            }
        }
        key(a, KeyCode::PageDown);
        draw(a, 120, 30);
        let (now, screen) = (a.docs.writer.view().scroll(), usize::from(zendo::core::ui::layout(a).main().height));
        assert!(now <= scroll + screen, "{when}: the scroll moves by a screen of {screen} rows at most: {scroll} → {now}");
        scroll = now;
    }
    let missing: Vec<usize> = (0..300).filter(|n| !seen[*n]).collect();
    assert!(missing.is_empty(), "{when}: the paragraphs that never showed: {missing:?}");
}

// DOC-25 (D19-2a): page down in read mode through a note whose rows past the margin are not
// rendered shows every paragraph.
#[tokio::test]
async fn page_down_in_read_mode_shows_every_line() {
    let (root, mut a) = opened("pages-read", false);
    every_line_shows(&mut a, "read mode");
    let _ = std::fs::remove_dir_all(&root);
}

// DOC-25 (D19-2a): page down in write mode through a note whose rows past the margin are not
// rendered shows every paragraph.
#[tokio::test]
async fn page_down_in_write_mode_shows_every_line() {
    let (root, mut a) = opened("pages-write", true);
    every_line_shows(&mut a, "write mode");
    let _ = std::fs::remove_dir_all(&root);
}

/// The line of the cursor after eight page downs and eight page ups in write mode, from the line
/// `row`, in the note `body`: with a fence typed at the top of it when `fence`, else with every
/// block rendered first.
fn round_trip(name: &str, body: &str, fence: bool, row: usize) -> (usize, Vec<usize>) {
    let root = repo(name, &[(NOTE, body)]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 120, height: 30 });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    if fence {
        a.editor(EditorMsg::Cursor { row: 3, col: 0 });
        typ(&mut a, "```");
    } else {
        // The whole render: a jump to the end and back renders every block.
        a.editor(EditorMsg::Cursor { row: a.docs.writer.editor().lines.len() - 1, col: 0 });
        draw(&mut a, 120, 30);
        assert_eq!(a.docs.writer.document().and_then(|d| d.kept().stale()), None, "every block is current");
    }
    a.editor(EditorMsg::Cursor { row, col: 0 });
    draw(&mut a, 120, 30);
    let mut lines = Vec::new();
    for code in [KeyCode::PageDown; 8].into_iter().chain([KeyCode::PageUp; 8]) {
        key(&mut a, code);
        draw(&mut a, 120, 30);
        lines.push(a.docs.writer.editor().row);
    }
    let _ = std::fs::remove_dir_all(&root);
    (a.docs.writer.editor().row, lines)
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
