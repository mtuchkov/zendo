//! The highlight of code is decoration in the cache of the view (DOC-3, DOC-6, TICKET-9): the
//! geometry of a document does not need it, a command makes it away from the loop of the UI
//! (ASYNC-4), and the view shows plain code until it comes.
mod common;
use common::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use zendo::core::app::{Cmd, Focus, Msg};
use zendo::runtime::Driver as App;
use zendo::text::decor::Decor;

const CODE: &str = "src/long.rs";
const NOTE: &str = "docs/notes/2026-11-20-fences.md";

/// A file of `n` lines of rust: functions with comments and strings, and a comment of many lines.
fn long_rust(n: usize) -> String {
    let function = |i: usize| format!("/// The function {i}.\nfn f{i}() -> &'static str {{\n    let s = \"a /* string\"; // a note\n    /* a comment\n       of two lines */ s\n}}\n");
    (0..n.div_ceil(6)).map(function).collect::<String>().lines().take(n).map(|l| format!("{l}\n")).collect()
}

/// A note with front matter and fences of several languages, one of them longer than a block.
fn fences() -> String {
    let long: String = (0..90).map(|i| if i == 40 { "/* a comment\n".to_string() } else if i == 60 { "*/ let z = 1;\n".to_string() } else { format!("let x{i} = \"s\"; // n\n") }).collect();
    format!("---\ntitle: fences\ndescription: \"a long line of front matter that goes on past the width of the column\"\n---\n# Fences\n\nProse.\n\n```rust\nfn main() {{ let s = \"x\"; }}\n```\n\n```python\ndef f(x):\n    return x  # a note\n```\n\n```rust\n{long}```\n\nThe end.\n")
}

/// The app of a repository with `path` holding `body`, open in read mode on a screen of 100 by 50.
fn opened(name: &str, path: &str, body: &str) -> (std::path::PathBuf, App) {
    let root = repo(name, &[(path, body)]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 100, height: 50 });
    a.open_file(root.join(path));
    a.tick();
    a.focus_on(Focus::Note);
    (root, a)
}

/// The cells of a draw of the view alone, with the cache of the view `decor`.
fn cells(a: &App, decor: &Decor) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(100, 50)).unwrap();
    term.draw(|f| drop(zendo::core::app::fit::draw(a, f, zendo::runtime::clock::now(), decor))).unwrap();
    term.backend().buffer().clone()
}

/// The text of each row of `buf`.
fn text(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().to_string()).collect()).collect()
}

/// The geometry of a document: its rows, the start of each row, and its rows and words in all.
type Geometry = (Vec<String>, Vec<Option<(usize, usize)>>, (usize, usize));

/// The geometry of the open document in the model.
fn geometry(a: &App) -> Geometry {
    let seen = a.docs.writer().seen(zendo::core::editor::Pass::Front);
    let d = if seen.mode() == zendo::core::editor::Mode::Write { seen.written_document() } else { seen.document() };
    let d = d.expect("the model keeps the rows");
    (d.kept().text(), d.kept().starts(), d.kept().totals())
}

/// A key: its draw, after which the runtime did the commands, also the highlight of the window.
fn key_drawn(a: &mut App, code: KeyCode) {
    key(a, code);
    draw(a, 100, 50);
}

// DOC-3, MODEL-7: the highlight moves nothing: the rows of the screen of a note with fences and
// front matter and of a code file have the same text with the highlight in the cache and without
// it, and the geometry of the model is the same before the highlight comes and after, in read mode
// and in write mode, at the top, after a page and at the end.
#[test]
fn the_highlight_moves_nothing() {
    for (path, body) in [(NOTE, fences()), (CODE, long_rust(3_000))] {
        let (root, mut a) = opened("decor-moves-nothing", path, &body);
        for code in [KeyCode::Char('g'), KeyCode::PageDown, KeyCode::Char('G'), KeyCode::Char('g'), KeyCode::Char('i'), KeyCode::PageDown] {
            key(&mut a, code);
            let before = geometry(&a);
            let plain = cells(&a, Decor::none());
            draw(&mut a, 100, 50);
            assert_eq!(geometry(&a), before, "{path} after {code:?}: the highlight changes no row of the model");
            let lit = cells(&a, &a.decor().lock().unwrap());
            assert_eq!(text(&lit), text(&plain), "{path} after {code:?}: the same rows with the highlight and without it");
            assert_ne!(lit, plain, "{path} after {code:?}: the highlight colors the code");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

// DOC-6, VIEW-7: while the highlight of the code is not in the cache, the view shows the code plain:
// a code file opens with no kind of code on the screen, and after the answer of the command the
// comments are in their color, with the same rows.
#[test]
fn the_code_is_plain_until_its_highlight_comes() {
    let (root, mut a) = opened("decor-plain-first", CODE, &long_rust(600));
    let italic = |buf: &Buffer| buf.content().iter().filter(|c| c.modifier.contains(ratatui::style::Modifier::ITALIC)).count();
    let plain = cells(&a, &a.decor().lock().unwrap());
    assert_eq!(italic(&plain), 0, "no comment has its color before the answer");
    let frame = a.commands_of(Msg::Frame, zendo::runtime::clock::now());
    assert!(frame.iter().any(|c| matches!(c, Cmd::Highlight(_))), "the frame asks for the highlight: {frame:?}");
    a.perform_now(frame);
    let lit = cells(&a, &a.decor().lock().unwrap());
    assert!(italic(&lit) > 10, "the comments have their color after the answer");
    assert_eq!(text(&lit), text(&plain), "the same rows");
    let _ = std::fs::remove_dir_all(&root);
}

// ASYNC-4, DOC-3, BUDGET-1 (R2C-11): a heavy calculation is a command: the open of a code file of
// 5,000 lines highlights no line, and no key of read mode or write mode (a page, a jump to the end,
// a typed key) highlights a line in `update` or in the draw; the frame after each asks the runtime
// for the highlight of its window, which the command makes.
#[test]
fn a_heavy_calculation_is_a_command() {
    let parsed = zendo::text::highlight::parsed();
    let (root, mut a) = opened("decor-heavy-command", CODE, &long_rust(5_000));
    assert_eq!(zendo::text::highlight::parsed(), parsed, "the open highlights no line");
    for code in [KeyCode::PageDown, KeyCode::Char('G'), KeyCode::Char('i'), KeyCode::Char('{'), KeyCode::Up] {
        let (parsed, now) = (zendo::text::highlight::parsed(), zendo::runtime::clock::now());
        let mut cmds = a.commands_of(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), now);
        let frame = a.commands_of(Msg::Frame, now);
        assert!(frame.iter().any(|c| matches!(c, Cmd::Highlight(_))), "{code:?}: the frame asks for the highlight");
        let _ = cells(&a, &a.decor().lock().unwrap());
        assert_eq!(zendo::text::highlight::parsed(), parsed, "{code:?}: the loop highlights no line");
        cmds.extend(frame);
        a.perform_now(cmds);
        let moved = matches!(code, KeyCode::PageDown | KeyCode::Char('G') | KeyCode::Char('{'));
        assert!(zendo::text::highlight::parsed() > parsed || !moved, "{code:?}: the command highlights the new window");
    }
    let _ = std::fs::remove_dir_all(&root);
}

// DOC-3, TICKET-9: a key in a fence of a note highlights in the command the chunk of its line and
// no line of the other fences; the screen then has the colors of a whole render.
#[test]
fn a_key_in_a_fence_highlights_its_chunk() {
    let (root, mut a) = opened("decor-fence-key", NOTE, &fences());
    key_drawn(&mut a, KeyCode::Char('i'));
    for _ in 0..20 {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, 100, 50);
    let parsed = zendo::text::highlight::parsed();
    key_drawn(&mut a, KeyCode::Char('x'));
    let n = zendo::text::highlight::parsed() - parsed;
    assert!((1..=zendo::text::decor::CHUNK).contains(&n), "the chunk of the line: {n}");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-7, DOC-6: a key in code shows the last kinds of its chunk until the new ones come: at the
// draw after the key, before the answer of its command, each row of code that the key did not
// change has the cells that it had, and no chunk shows plain.
#[test]
fn a_key_in_code_keeps_the_kinds_of_its_chunk_until_the_new_ones_come() {
    let (root, mut a) = opened("decor-old-kinds", CODE, &long_rust(600));
    key_drawn(&mut a, KeyCode::Char('i'));
    key_drawn(&mut a, KeyCode::Down);
    let before = cells(&a, &a.decor().lock().unwrap());
    let now = zendo::runtime::clock::now();
    let mut cmds = a.commands_of(Msg::Key(KeyEvent::new(KeyCode::Char('{'), KeyModifiers::NONE)), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    assert!(cmds.iter().any(|c| matches!(c, Cmd::Highlight(_))), "the key asks for the new kinds");
    let after = cells(&a, &a.decor().lock().unwrap());
    let (was, is) = (text(&before), text(&after));
    let same: Vec<u16> = (0..before.area.height).filter(|y| was[*y as usize] == is[*y as usize]).collect();
    assert!(same.len() < was.len(), "the key changed a row");
    assert!(same.len() > 30, "the other rows stay: {}", same.len());
    let row = |buf: &Buffer, y: u16| (0..buf.area.width).map(|x| buf[(x, y)].clone()).collect::<Vec<_>>();
    for y in same {
        assert_eq!(row(&after, y), row(&before, y), "the row {y} keeps its colors before the answer");
    }
    a.perform_now(cmds);
    let lit = cells(&a, &a.decor().lock().unwrap());
    assert_eq!(text(&lit), is, "the same rows after the answer");
    let _ = std::fs::remove_dir_all(&root);
}

/// A rust file of `n` lines with a comment on every other line.
fn commented(n: usize) -> String {
    (0..n).map(|i| if i % 2 == 0 { format!("// a comment {i}\n") } else { format!("let x{i} = {i};\n") }).collect()
}

// VIEW-7, DOC-6 (D24-4, D25-9): the last kinds of a line are of its document: another code file
// of the same language, before its own kinds come, shows no kind of the file before it, also on
// the lines that the two files share (here inside a raw string, there comments).
#[test]
fn another_file_shows_no_kinds_of_the_file_before() {
    let plain = format!("let s = r#\"\n{}\"#;\n", commented(300));
    let root = repo("decor-other-file", &[(CODE, &commented(300)), ("src/b.rs", &plain)]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 100, height: 50 });
    a.open_file(root.join(CODE));
    a.tick();
    draw(&mut a, 100, 50);
    let italic = |buf: &Buffer| buf.content().iter().filter(|c| c.modifier.contains(ratatui::style::Modifier::ITALIC)).count();
    assert!(italic(&cells(&a, &a.decor().lock().unwrap())) > 20, "the comments of the first file have their color");
    a.open_file(root.join("src/b.rs"));
    a.tick();
    assert_eq!(italic(&cells(&a, &a.decor().lock().unwrap())), 0, "the second file shows no comment of the first before its answer");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-7 (D24-6): a line inserted in code moves the lines below it, and each of them keeps its own
// colors until the new kinds come, not the ones of the line that was at its place.
#[test]
fn an_inserted_line_keeps_the_colors_of_each_line_below() {
    let (root, mut a) = opened("decor-inserted-line", CODE, &commented(600));
    key_drawn(&mut a, KeyCode::Char('i'));
    for _ in 0..10 {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, 100, 50);
    let before = cells(&a, &a.decor().lock().unwrap());
    let now = zendo::runtime::clock::now();
    let mut cmds = a.commands_of(Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    let after = cells(&a, &a.decor().lock().unwrap());
    let (was, is) = (text(&before), text(&after));
    // The text of a row after its line number.
    let tail = |row: &str| row.chars().skip(6).collect::<String>();
    let styles = |buf: &Buffer, y: usize| (6..buf.area.width).map(|x| buf[(x, y as u16)].style()).collect::<Vec<_>>();
    let moved: Vec<usize> = (12..45).filter(|y| tail(&was[*y]).contains("let x") || tail(&was[*y]).contains("comment")).filter(|y| tail(&was[*y]) == tail(&is[y + 1])).collect();
    assert!(moved.len() > 20, "the lines below moved down a row: {}", moved.len());
    for y in moved {
        assert_eq!(styles(&after, y + 1), styles(&before, y), "the line of the row {y} keeps its colors on its new row");
    }
    a.perform_now(cmds);
    let _ = std::fs::remove_dir_all(&root);
}
