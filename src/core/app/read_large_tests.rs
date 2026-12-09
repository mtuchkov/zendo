//! Read mode of a large document with the answers of a fake runtime: the scan and the reads of a
//! text in memory, in blocks of 1 KiB.
use crate::core::app::{App, Cmd, Commands, Focus, Msg};
use crate::core::docs::large::{LargeCmd, LargeMsg, Scan, Stamp};
use crate::text::windows::LineIndex;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;

/// The budget of the windows in these tests: a head and a tail of 8 KiB, a ring of 48 KiB.
const BUDGET: u64 = 64 << 10;

/// `lines` lines of 12 bytes, `line 000000` on.
fn text(lines: usize) -> String {
    (0..lines).map(|n| format!("line {n:06}\n")).collect()
}

fn step(app: &mut App, msg: Msg) -> Vec<Cmd> {
    crate::core::app::step::update(app, msg, crate::testing::now())
}

fn key(app: &mut App, code: KeyCode) -> Vec<Cmd> {
    step(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)))
}

/// The scans and the reads among `cmds`, without the ones that a cancel among them ends.
fn asks(cmds: &[Cmd]) -> Vec<LargeCmd> {
    let cancelled = |ask: &LargeCmd| cmds.iter().any(|cmd| matches!(cmd, Cmd::Cancel(task, ticket) if (*task, *ticket) == ask.task()));
    cmds.iter().filter_map(|cmd| if let Cmd::Large(ask) = cmd { Some(ask.clone()) } else { None }).filter(|ask| !cancelled(ask)).collect()
}

/// The answer of the runtime to `ask` for the file that holds `text`.
fn answer(ask: &LargeCmd, text: &str) -> Msg {
    Msg::Large(match ask.clone() {
        LargeCmd::Index { doc, ticket, .. } => {
            let mut index = LineIndex::new(1024);
            index.push(text.as_bytes());
            let sums = (0..(text.len() as u64).div_ceil(1024)).collect();
            let scan = Scan { index, sums, stamp: Stamp { len: text.len() as u64, ..Stamp::default() } };
            LargeMsg::Indexed { doc, ticket, answer: Ok(Box::new(scan)), grown: false, more: false }
        }
        LargeCmd::Read { doc, part, ticket, read, .. } => {
            let bytes = text.as_bytes()[usize::try_from(read.bytes.start).unwrap()..usize::try_from(read.bytes.end).unwrap()].to_vec();
            LargeMsg::Read { doc, part, ticket, read, answer: Ok(bytes), grown: false }
        }
    })
}

/// Answers each of `asks`, and each ask of the answers, until none is left.
fn answer_all(app: &mut App, text: &str, mut asks_now: Vec<LargeCmd>) {
    while let Some(ask) = asks_now.pop() {
        let more = step(app, answer(&ask, text));
        asks_now.extend(asks(&more));
    }
}

/// The app on a screen of 100 by 30 with the large document `/r/big.log` open, before the answer
/// of its scan: the commands of the open.
fn opened(app: &mut App) -> Vec<Cmd> {
    step(app, Msg::Resize { width: 100, height: 30 });
    let mut cmds = Commands::default();
    let path = PathBuf::from("/r/big.log");
    crate::core::app::files::open_file(app, &mut cmds, path.clone());
    let out = crate::core::app::step::finish(app, cmds);
    let ticket = out.iter().find_map(|cmd| if let Cmd::OpenDocument { ticket, .. } = cmd { Some(*ticket) } else { None }).expect("the open");
    app.focus = Focus::Note;
    step(app, Msg::LargeOpened { ticket, path, budget: BUDGET })
}

/// The rows of the note pane, one string for each row of the screen.
fn screen(app: &mut App) -> Vec<String> {
    let at = crate::testing::now();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).expect("a terminal");
    terminal.draw(|f| drop(crate::core::ui::draw(f, app, at, crate::core::editor::Pass::Screen, crate::text::decor::Decor::none()))).expect("a draw");
    let buffer = terminal.backend().buffer().clone();
    (0..30).map(|y| (0..100).map(|x| buffer[(x, y)].symbol().to_string()).collect::<String>()).collect()
}

/// The screen shows the line `n` of the text.
fn shows(app: &mut App, n: usize) -> bool {
    screen(app).iter().any(|row| row.contains(&format!("line {n:06}")))
}

fn loading(app: &mut App) -> bool {
    screen(app).iter().any(|row| row.contains("loading…"))
}

// DOC-27, DOC-28 (A6b stage 3a): a file larger than the budget of its windows opens from them, not read
// whole: until its scan ends the view is loading; then the head shows when its read ends.
#[test]
fn a_large_document_shows_loading_rows_then_its_text() {
    let mut app = crate::core::app::new::tests::app();
    let text = text(20_000);
    let scan = asks(&opened(&mut app));
    assert!(matches!(&scan[..], [LargeCmd::Index { known: None, .. }]), "one scan: {scan:?}");
    assert!(crate::core::app::info::note(&app).is_none(), "no note holds the text");
    assert!(loading(&mut app) && !shows(&mut app, 0));
    let reads = asks(&step(&mut app, answer(&scan[0], &text)));
    assert!(loading(&mut app), "the reads wait");
    answer_all(&mut app, &text, reads);
    assert!(shows(&mut app, 0) && !loading(&mut app), "{:?}", screen(&mut app));
}

/// The app with the large document of `text` open, its scan and its first reads answered.
fn read(text: &str) -> App {
    let mut app = crate::core::app::new::tests::app();
    let scan = asks(&opened(&mut app));
    answer_all(&mut app, text, scan);
    app
}

// DOC-27 (A6b stage 3a): End shows the last lines from the tail window, with no read; Home the
// first lines from the head.
#[test]
fn end_shows_the_tail_with_no_read() {
    let text = text(20_000);
    let mut app = read(&text);
    assert!(asks(&key(&mut app, KeyCode::End)).is_empty(), "the tail holds the end");
    assert!(shows(&mut app, 19_999) && !shows(&mut app, 0) && !loading(&mut app));
    assert!(asks(&key(&mut app, KeyCode::Home)).is_empty());
    assert!(shows(&mut app, 0) && !shows(&mut app, 19_999));
}

// DOC-28 (A6b stage 3a): a page down far from the head and the tail asks for a read of the place:
// the view is loading until the read ends, then shows its lines. The key does not wait for it.
#[test]
fn a_page_down_reads_the_place_and_shows_loading_then_text() {
    let text = text(20_000);
    let mut app = read(&text);
    for _ in 0..40 {
        let reads = asks(&key(&mut app, KeyCode::PageDown));
        if reads.is_empty() {
            continue;
        }
        assert!(matches!(&reads[..], [LargeCmd::Read { .. }]), "one read: {reads:?}");
        assert!(loading(&mut app), "the lines wait for the read: {:?}", screen(&mut app));
        answer_all(&mut app, &text, reads);
        assert!(!loading(&mut app));
        let top = app.docs.large_view().expect("the view").top();
        assert!(shows(&mut app, top) && shows(&mut app, top + 25));
        return;
    }
    panic!("no page down left the head");
}

// A6b stage 3a, until stage 5 lands: write mode on a large document is refused with a line that says why;
// an action that needs the whole text too.
#[test]
fn write_mode_is_refused_with_its_line() {
    let mut app = read(&text(20_000));
    key(&mut app, KeyCode::Char('i'));
    assert_eq!(app.docs.writer().mode(), crate::core::app::Mode::Read);
    let flash = app.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert!(flash.contains("larger than 64 KB") && flash.contains("does not edit it"), "{flash}");
    key(&mut app, KeyCode::Char('v'));
    let flash = app.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert!(flash.starts_with("select does not work here"), "{flash}");
}

/// The work of `keys` after the open of a document of `lines` lines: the bytes of the windows that
/// the keys and the draws looked at, the commands, and the bytes that the reads asked for.
fn work_of_keys(lines: usize, keys: &[KeyCode]) -> (u64, usize, u64) {
    let text = text(lines);
    let mut app = read(&text);
    key(&mut app, KeyCode::End);
    screen(&mut app);
    let looked = crate::text::windows::looked();
    let (mut cmds, mut bytes) = (0, 0);
    for code in keys {
        let asked = asks(&key(&mut app, *code));
        screen(&mut app);
        cmds += asked.len();
        bytes += asked.iter().map(|ask| if let LargeCmd::Read { read, .. } = ask { read.bytes.end - read.bytes.start } else { 0 }).sum::<u64>();
        answer_all(&mut app, &text, asked);
        screen(&mut app);
    }
    (crate::text::windows::looked() - looked, cmds, bytes)
}

// A6b stage 3a, BUDGET-1: the keys that move in a large document do the same work in a
// document ten times as long: the lines of the screen, not of the file.
#[test]
fn a_key_does_no_work_in_the_size_of_the_file() {
    // Past the tail window, one read of the place; then the cursor, the head and the tail.
    let mut keys = vec![KeyCode::PageUp; 30];
    keys.extend([KeyCode::Up, KeyCode::Down, KeyCode::PageDown, KeyCode::Home, KeyCode::PageDown, KeyCode::End]);
    // Lengths of whole blocks of 256 lines: the lines lie in the blocks the same way at the end.
    let (short, long) = (work_of_keys(20_480, &keys), work_of_keys(204_800, &keys));
    assert!(short.1 > 0 && short.2 < BUDGET, "a read of the place: {short:?}");
    assert!(short.0 > 0 && short.0 < 1 << 20, "the bytes of the screens: {short:?}");
    assert_eq!(short, long, "the same work in a file ten times as long");
}

// A6b stage 3a: the wheel over the note pane moves the view of a large document.
#[test]
fn the_wheel_moves_the_view() {
    let mut app = read(&text(20_000));
    let mut cmds = Commands::default();
    crate::core::app::read::wheel(&mut app, &mut cmds, false, 5);
    assert!(crate::core::app::step::finish(&mut app, cmds).iter().all(|cmd| !matches!(cmd, Cmd::Large(_))), "the head holds the view");
    assert_eq!(app.docs.large_view().map(|view| (view.top(), view.row())), Some((5, 8)));
    assert!(shows(&mut app, 5) && !shows(&mut app, 4));
}
